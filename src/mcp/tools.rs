//! The MCP tool layer: the `FoundryMcp` router and its tools, delivery
//! economics and multi-root fan-out, and the `ServerHandler`. Owner state,
//! admission, transports and startup stay in the parent module.
use super::*;

/// Build the header segments for the roots a response lists (007): facts for
/// the roots that served, coverage for the others.
fn root_headers(meta: &[RootMeta], listed: &[usize], facts: &RootFacts) -> Vec<RootHeader> {
    listed
        .iter()
        .map(|&index| {
            let root = &meta[index];
            match facts.iter().find(|(served, ..)| *served == index) {
                Some((_, revision, scan_state, pending)) => RootHeader {
                    alias: root.alias.clone(),
                    label: root.label.clone(),
                    serving: Some((*revision, scan_state.clone(), *pending)),
                    coverage: None,
                },
                None => RootHeader {
                    alias: root.alias.clone(),
                    label: root.label.clone(),
                    serving: None,
                    coverage: Some(root.coverage.as_str().to_owned()),
                },
            }
        })
        .collect()
}

/// `(meta index, revision, scan state, pending)` of every root that has an
/// open engine, read live for a retrieve response's header.
fn root_facts(engines: &[Option<Engine>]) -> FResult<RootFacts> {
    let mut facts = Vec::new();
    for (index, engine) in engines.iter().enumerate() {
        let Some(engine) = engine else { continue };
        let status = engine.status()?;
        facts.push((
            index,
            status.source_revision,
            status.scan_state,
            // 008: the per-root header segment counts source work only.
            engine.pending_source_work()?,
        ));
    }
    Ok(facts)
}

/// Run one candidate selection per selected serving root, sequentially inside
/// the shared read deadline (007 § Combined search and context). The query's
/// anchors are chosen first, once over every serving root
/// ([`roots::select_anchors`], `path` as the search's path filter), and every
/// root's selection receives them. Then a cooperative deadline/cancellation
/// check and the `roots.before_root` test-faults point precede each root's
/// call, so a stall in one root holds the single engine slot until it
/// returns and the deadline fails the whole request. Returns each root's
/// batch with its own final-read facts.
fn collect_root_batches<F>(
    engines: &[Option<Engine>],
    control: &Control,
    meta: &[RootMeta],
    serving: &[usize],
    query: &str,
    path: Option<&str>,
    mut select: F,
) -> FResult<(Vec<roots::RootBatch>, RootFacts)>
where
    // FnMut: the 008 multi-root path lets the primary's call stash its
    // validated memory hits beside the batch it returns.
    F: FnMut(
        &Engine,
        &Control,
        &[crate::store::AnchorCandidate],
    ) -> FResult<crate::store::CandidateBatch>,
{
    let serving_engines: Vec<&Engine> = serving
        .iter()
        .map(|&index| {
            engines[index]
                .as_ref()
                .expect("a serving root holds an engine")
        })
        .collect();
    let anchors = roots::select_anchors(&serving_engines, query, path, control)?;
    let mut batches = Vec::new();
    let mut facts = Vec::new();
    for (&index, engine) in serving.iter().zip(serving_engines) {
        control.check()?;
        fault!(
            ROOTS_BEFORE_ROOT,
            Some(engine),
            Some(control),
            &meta[index].alias
        )?;
        let batch = select(engine, control, &anchors)?;
        facts.push((
            index,
            batch.freshness.source_revision,
            batch.freshness.scan_state.clone(),
            batch.freshness.pending_sources,
        ));
        batches.push(roots::RootBatch {
            alias: meta[index].alias.clone(),
            batch,
        });
    }
    Ok((batches, facts))
}

// ---------------------------------------------------------------------------
// The server: exactly five tools
// ---------------------------------------------------------------------------

pub struct FoundryMcp {
    tool_router: ToolRouter<Self>,
    state: Arc<Shared>,
    desktop: Option<Arc<desktop::Stores>>,
}

impl Clone for FoundryMcp {
    fn clone(&self) -> Self {
        Self {
            tool_router: self.tool_router.clone(),
            state: Arc::clone(&self.state),
            desktop: self.desktop.clone(),
        }
    }
}

/// Refusal for any memory or notebook write on a `--memory-read-only` owner.
const READ_ONLY_REFUSAL: &str = "memory is read-only on this owner (--memory-read-only)";

/// `memory` on a read-only owner: the three reading operations and no write.
const READ_ONLY_MEMORY: &str = "Project memory is read-only. Use get for a known id, search with query to locate one, and archive_status for current guard facts and full receipts, including earlier revisions. Check all relevant ids together (up to eight distinct copies) before acting. Eligibility or an earlier receipt grants no new approval.";

/// Additional evidence available when the same owner also serves notebooks.
const READ_ONLY_NOTEBOOK_EVIDENCE: &str = r#"An action needs its governing rule as well as the receipt. With workspace_id from status, first call task_context {"workspace_id":"WORKSPACE","command":{"op":"find_decisions","text":"requested actions, objects and destination in workspace terms"}}. Omit task_id. If the rule depends on whether a promoted copy was edited, inspect its source notebook: promotions[id].memory_revision gives its revision at promotion. A larger current revision from archive_status proves it changed since. Before applying a correction, recheck the current notebook and signed receipts together. Use an action the target artifact accepts."#;

/// Reader guidance lives on its owning tool so clients can discover it once.
const READ_ONLY_TASK_CONTEXT: &str = r#"Project notebooks are read-only; every write is refused. Supply workspace_id from status alongside command. For rules governing an action use {"op":"find_decisions","text":"<requested actions and affected objects>"}; omit task_id. Add task_id only for notebook reads such as render or inspect. Check action, object and changed_support. Cite each applicable current quote and its author; peek for missing text. Ask if only wording matches. A preview, withheld rule or stale link is not authority.
For a named meeting or spec add its task_id and use {"op":"change_brief","reader_view":true}; memory_id adds a named copy. Answer from a complete brief with attributed sources. If next_after_id is present pass it as after_id; otherwise follow next. A page conflict requires a fresh brief. For review_brief use next_offset as offset with if_sha256=sha256. Use list with recent:true for general catch-up.
Resume the active notebook with {"op":"render","max_bytes":8192}. For an unsettled entry quote relies_on_now and wait for the operator before acting on it. Show each disagreement without choosing a side; unrelated entries can proceed. For missing evidence use {"op":"inspect"} then {"op":"peek","entry_id":"<id>","offset":0,"bytes":4096}; follow next_offset. Use decision_uses for dependencies and source_review for changed support."#;

/// The tool `_meta` key that asks a host which defers tool schemas (Claude
/// Code since 2.1.285) to load this tool at session start.
const ALWAYS_LOAD: &str = "anthropic/alwaysLoad";
/// Search hits a `find` card is built from.
const FIND_HITS: usize = 12;
/// A `--tools` catalog holds at most this many tools: few enough that
/// loading them up front costs less than the request that would fetch them.
const SMALL_CATALOG: usize = 2;

impl FoundryMcp {
    /// `--tools NAME[,NAME]`: the tools of a small catalog, checked against
    /// what the other launch flags offer, before any store is opened.
    pub fn small_catalog(
        raw: Option<&str>,
        no_memory: bool,
        task_context: bool,
        desktop: bool,
    ) -> Result<Option<Vec<String>>, FoundryError> {
        let Some(raw) = raw else {
            return Ok(None);
        };
        let invalid = |reason: String| FoundryError::InvalidArgument(format!("--tools {reason}"));
        let names: Vec<String> = raw
            .split(',')
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .collect();
        if names.is_empty() {
            return Err(invalid("needs at least one tool name".into()));
        }
        if names.len() > SMALL_CATALOG {
            return Err(invalid("names at most two tools".into()));
        }
        let mut offered: Vec<String> = Self::tool_router()
            .map
            .keys()
            .map(|name| name.to_string())
            .filter(|name| match name.as_str() {
                "desktop_store" => desktop,
                "task_context" | "diff_impact" => task_context,
                "memory" => !no_memory,
                _ => true,
            })
            .collect();
        offered.sort();
        for (index, name) in names.iter().enumerate() {
            if names[..index].contains(name) {
                return Err(invalid(format!("names `{name}` twice")));
            }
            if !offered.contains(name) {
                return Err(invalid(format!(
                    "names `{name}`, which this launch does not offer ({})",
                    offered.join(", ")
                )));
            }
        }
        Ok(Some(names))
    }
}

#[tool_router]
impl FoundryMcp {
    pub(crate) fn new(state: Arc<Shared>) -> Self {
        Self::for_session(state, None)
    }

    /// The `status` `capabilities` object: fixed at launch and derived from
    /// the same fields as the session's tool list, never from the router, so
    /// a test comparing the two catches a drift in either.
    fn capabilities(&self) -> serde_json::Value {
        let on_off = |on: bool| if on { "on" } else { "off" };
        let memory = if self.state.no_memory {
            serde_json::json!({"state": "off", "reason": "no_memory_flag"})
        } else {
            serde_json::json!({"state": "on"})
        };
        serde_json::json!({
            "code_context": "on",
            "notebooks": on_off(self.state.experimental_task_context),
            "memory": memory,
            "desktop_store": on_off(self.desktop.is_some()),
            "transport": self.state.transport,
            "capture": "explicit_submission_only",
        })
    }

    pub(super) fn for_session(
        original: Arc<Shared>,
        desktop: Option<Arc<desktop::Stores>>,
    ) -> Self {
        let state = desktop
            .as_ref()
            .filter(|d| d.restored_selected())
            .and_then(|d| d.restored.as_ref().ok())
            .cloned()
            .unwrap_or(original);
        let mut tool_router = Self::tool_router();
        if desktop.is_none() {
            tool_router.remove_route("desktop_store");
        }
        if !state.experimental_task_context {
            tool_router.remove_route("task_context");
            tool_router.remove_route("diff_impact");
        }
        if !state.no_memory && (state.experimental_task_context || state.memory_read_only) {
            let route = tool_router.map.get_mut("memory").expect("memory route");
            let schema = Arc::make_mut(&mut route.attr.input_schema);
            schema.get_mut("properties").and_then(serde_json::Value::as_object_mut)
                .expect("memory properties").insert("ids".into(), serde_json::json!(
                    {"type":"array","minItems":1,"maxItems":8,"uniqueItems":true,
                     "items":{"type":"string","pattern":"^[A-Za-z0-9_-]{1,128}$"},
                     "description":"archive_status only. Supply instead of id for full receipts in request order."}
                ));
        }
        if state.experimental_task_context && !state.no_memory {
            let route = tool_router.map.get_mut("memory").expect("memory route");
            route.attr.description = Some("Explicit project memory records. Use archive_status with workspace_id and either id or ids (up to 8 distinct copies) to read current approval status and full receipts in one snapshot. Only after explicit reviewer consent, approve_archive records id, workspace_id, expected_revision, author (reviewer) and provenance (source of their consent). A request to check eligibility grants no approval. To archive an approved copy use task_context archive_copy on the destination notebook.".into());
        }
        if state.experimental_task_context {
            for name in ["context", "retrieve"] {
                let route = tool_router.map.get_mut(name).expect("source read route");
                let schema = Arc::make_mut(&mut route.attr.input_schema);
                schema.get_mut("properties").expect("read properties").as_object_mut().expect("read properties").insert(
                    "no_governance".into(), serde_json::json!({"type":"boolean","description":"Omit the attributed notebook rules linked to the delivered source bytes."}));
            }
        }
        if state.experimental_task_context {
            let route = tool_router
                .map
                .get_mut("context")
                .expect("context route exists");
            let schema = Arc::make_mut(&mut route.attr.input_schema);
            let properties = schema
                .get_mut("properties")
                .and_then(serde_json::Value::as_object_mut)
                .expect("context properties");
            properties.insert("task_id".into(), serde_json::json!({"type":"string","minLength":1,"maxLength":128,"description":"Primary task ID; requires task_revision."}));
            properties.insert("compose_evidence".into(), serde_json::json!({"type":"boolean","description":"Compose evidence for a feature question using task_id and task_revision. Source handles can be retrieved. A text_match is a lead; check the cited source before asserting a dependency."}));
            properties.insert("compact_evidence".into(), serde_json::json!({"type":"boolean","description":"Compact evidence accounting; requires compose_evidence. Source citations and task constraints are retained."}));
            properties.insert("boundary_config".into(), serde_json::json!({"type":"string","description":"Indexed boundary configuration path; requires compose_evidence."}));
            properties.insert("task_revision".into(), serde_json::json!({"type":"integer","minimum":1,"description":"Expected task revision; requires task_id."}));
        }
        if state.experimental_task_context {
            let route = tool_router
                .map
                .get_mut("index")
                .expect("index route exists");
            let schema = Arc::make_mut(&mut route.attr.input_schema);
            schema.get_mut("properties").and_then(serde_json::Value::as_object_mut).expect("index properties").insert("boundary".into(), serde_json::json!({"type":"object","additionalProperties":false,"required":["config"],"properties":{"maintain":{"type":"boolean","description":"Enable or pause one boundary configuration on the existing --watch owner."},"config":{"type":"string","maxLength":4096},"paths":{"type":"array","maxItems":64,"items":{"type":"string","maxLength":4096}}}}));
        }
        if state.knowledge.is_some() {
            for (tool, key, field) in [
                (
                    "index",
                    "knowledge",
                    serde_json::json!({"enum":["prepare","maintain","pause"]}),
                ),
                (
                    "context",
                    "include_briefs",
                    serde_json::json!({"type":"boolean","description":"Include derived primary-root knowledge with exact source evidence."}),
                ),
            ] {
                let route = tool_router.map.get_mut(tool).expect("tool exists");
                if tool == "index" {
                    route.attr.description = Some("Index an admitted root or control configured semantic/knowledge maintenance.".into());
                    if let Some(annotations) = &mut route.attr.annotations {
                        annotations.open_world_hint = Some(true);
                        annotations.idempotent_hint = Some(false);
                    }
                }
                let schema = Arc::make_mut(&mut route.attr.input_schema);
                schema
                    .get_mut("properties")
                    .and_then(serde_json::Value::as_object_mut)
                    .expect("properties")
                    .insert(key.into(), field);
            }
        }
        if state.no_memory {
            tool_router.remove_route("memory");
        }
        if state.memory_read_only {
            // Reads and writes share a tool name, so the tools stay listed;
            // their descriptions name no write and say why one is refused.
            let memory_description = if state.experimental_task_context {
                format!("{READ_ONLY_MEMORY} {READ_ONLY_NOTEBOOK_EVIDENCE}").into()
            } else {
                READ_ONLY_MEMORY.into()
            };
            for (name, description) in [
                ("memory", memory_description),
                ("task_context", READ_ONLY_TASK_CONTEXT.into()),
            ] {
                if let Some(route) = tool_router.map.get_mut(name) {
                    route.attr.description = Some(description);
                    let schema = Arc::make_mut(&mut route.attr.input_schema);
                    if name == "task_context" {
                        read_only::task_schema(schema);
                    } else {
                        read_only::memory_schema(schema);
                    }
                    if let Some(annotations) = &mut route.attr.annotations {
                        annotations.read_only_hint = Some(true);
                    }
                }
            }
        }
        // `find` exists only in a small catalog that names it.
        if !state
            .tools
            .as_ref()
            .is_some_and(|tools| tools.iter().any(|tool| tool == "find"))
        {
            tool_router.remove_route("find");
        }
        if let Some(tools) = &state.tools {
            let listed = |name: &str| tools.iter().any(|tool| tool == name);
            let unlisted: Vec<String> = tool_router
                .map
                .keys()
                .filter(|name| !listed(name))
                .map(|name| name.to_string())
                .collect();
            for name in &unlisted {
                tool_router.remove_route(name);
            }
            // The search entry points at `retrieve` only when it is offered.
            if !listed("retrieve")
                && let Some(route) = tool_router.map.get_mut("search")
                && let Some(description) = &route.attr.description
            {
                route.attr.description = Some(
                    description
                        .replace(" Follow handles with retrieve.", "")
                        .into(),
                );
            }
            for route in tool_router.map.values_mut() {
                route.attr.meta = Some(rmcp::model::MetaObject(serde_json::Map::from_iter([(
                    ALWAYS_LOAD.to_owned(),
                    serde_json::Value::Bool(true),
                )])));
            }
        }
        Self {
            tool_router,
            state,
            desktop,
        }
    }

    /// stdio carries the guard directly in the request extensions; HTTP
    /// carries it inside the propagated `http::request::Parts` extensions.
    fn admission_guard(ctx: &RequestContext<RoleServer>) -> Option<Arc<AdmissionGuard>> {
        ctx.extensions
            .get::<Arc<AdmissionGuard>>()
            .or_else(|| {
                ctx.extensions
                    .get::<http::request::Parts>()
                    .and_then(|parts| parts.extensions.get::<Arc<AdmissionGuard>>())
            })
            .cloned()
    }

    /// Whether this request arrived on the terminal's shared route. Only an
    /// HTTP request carries headers; `shared_owner::read` sets this one.
    fn terminal_route(ctx: &RequestContext<RoleServer>) -> bool {
        ctx.extensions
            .get::<http::request::Parts>()
            .and_then(|parts| parts.headers.get(crate::shared_owner::ROUTE_HEADER))
            .is_some_and(|route| route == crate::shared_owner::TERMINAL_ROUTE)
    }

    #[tool(
        name = "desktop_store",
        description = "Describe this session and the store new chats will open. Only on explicit operator request, select restored or original for new chats using the expected and target location IDs from describe. Existing sessions stay pinned. Selecting restored verifies the admitted saved decision. Open a fresh chat and check status after selecting.",
        input_schema = schema(r#"{"type":"object","required":["op"],"additionalProperties":false,"properties":{"op":{"enum":["describe","select"]},"expected_location_id":{"type":"string","pattern":"^[0-9a-f]{64}$"},"target_location_id":{"type":"string","pattern":"^[0-9a-f]{64}$"}},"if":{"properties":{"op":{"const":"select"}}},"then":{"required":["expected_location_id","target_location_id"]},"else":{"maxProperties":1}}"#),
        annotations(read_only_hint = false, open_world_hint = false)
    )]
    async fn desktop_store(
        &self,
        ctx: RequestContext<RoleServer>,
        arguments: JsonObject,
    ) -> Result<CallToolResult, ErrorData> {
        let Some(stores) = self.desktop.clone() else {
            return Ok(error_result(
                "unsupported_mode",
                "no restored store is admitted",
                false,
            ));
        };
        let request = match serde_json::from_value::<desktop::Request>(serde_json::Value::Object(
            arguments,
        )) {
            Ok(request) => request,
            Err(_) => {
                return Ok(error_result(
                    "invalid_argument",
                    "use describe or select with expected_location_id and target_location_id",
                    false,
                ));
            }
        };
        let restored_session = stores
            .restored
            .as_ref()
            .is_ok_and(|s| Arc::ptr_eq(&self.state, s));
        Ok(stores
            .handle(request, restored_session, &ctx, Self::admission_guard(&ctx))
            .await)
    }

    #[tool(
        name = "search",
        description = "Use BEFORE grep/rg for indexed code: one line per hit with handle, line, symbol and match. Follow handles with retrieve. Indexed snapshot, not live disk.",
        input_schema = schema(r#"{"type":"object","additionalProperties":false,"required":["query"],"properties":{"query":{"type":"string","minLength":1,"maxLength":4096},"limit":{"type":"integer","minimum":1,"maximum":64,"default":10},"tokens":{"type":"integer","minimum":1,"maximum":32768,"default":1024},"path":{"type":"string","minLength":1},"roots":{"type":"array","items":{"type":"string"},"minItems":1,"maxItems":9,"uniqueItems":true}}}"#),
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn search(
        &self,
        ctx: RequestContext<RoleServer>,
        arguments: JsonObject,
    ) -> Result<CallToolResult, ErrorData> {
        if let Err(e) = unknown_fields(&arguments, &["query", "limit", "tokens", "path", "roots"]) {
            return Ok(foundry_error_result(&e));
        }
        let query = match required_str(&arguments, "query") {
            Ok(query) => query,
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        if query.trim().is_empty() || query.len() > 4096 {
            return Ok(error_result(
                "invalid_argument",
                "query must contain 1..4096 bytes and be nonblank",
                false,
            ));
        }
        let limit = match optional_u64(&arguments, "limit", 10, 1, 64) {
            Ok(limit) => limit as usize,
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        let tokens = match optional_u64(&arguments, "tokens", 1024, 1, 32768) {
            Ok(tokens) => tokens,
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        // Normalized and validated before engine admission.
        let path = match optional_str(&arguments, "path") {
            Ok(path) => match path.map(crate::store::path_filter).transpose() {
                Ok(path) => path,
                Err(e) => return Ok(foundry_error_result(&e)),
            },
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        // `roots` selects already admitted aliases, validated before dispatch.
        let roots = match roots_argument(&arguments) {
            Ok(roots) => roots,
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        // Validated in BOTH owner modes: an unknown alias never silently
        // falls back to the primary on a no-reference owner.
        if let Err(e) = self.state.validate_aliases(roots.as_deref()) {
            return Ok(foundry_error_result(&e));
        }
        let query = query.to_owned();
        if self.state.meta.len() > 1 {
            return Ok(self
                .search_roots(&ctx, tokens, query, path, limit, roots)
                .await);
        }
        let semantic = self.state.semantic.clone();
        let behavior = self.state.experimental_behavior_context;
        Ok(self
            .deliver(
                &ctx,
                tokens,
                ("search", false),
                || response::refusal_floor("search", None),
                move |engines, control, _budget| {
                    let engine = engines[0].as_ref().expect("the primary engine is open");
                    if !semantic_on(&semantic) {
                        return engine.search_in_with(&query, path.as_deref(), limit, behavior);
                    }
                    Ok(Engine::search_outcome(search_primary(
                        &semantic,
                        engine,
                        &query,
                        path.as_deref(),
                        limit,
                        control,
                        None,
                        behavior,
                    )?))
                },
                response::pack_search,
            )
            .await)
    }

    #[tool(
        name = "find",
        description = "One call instead of grep plus file reads: the definition of a name in `query` with its code, each caller, its tests and the ownership rules for its path, then other hits, as `path:line`. `query` is a name, a few words or a path. A `scope:` line ending in `complete:true` means the caller and test lists are all there is; otherwise it says what may be missing. Read from the indexed snapshot the header names; `pending:` there means files changed since.",
        input_schema = schema(r#"{"type":"object","additionalProperties":false,"required":["query"],"properties":{"query":{"type":"string","minLength":1,"maxLength":4096},"tokens":{"type":"integer","minimum":1,"maximum":32768,"default":2048},"path":{"type":"string","minLength":1}}}"#),
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn find(
        &self,
        ctx: RequestContext<RoleServer>,
        arguments: JsonObject,
    ) -> Result<CallToolResult, ErrorData> {
        if let Err(e) = unknown_fields(&arguments, &["query", "tokens", "path"]) {
            return Ok(foundry_error_result(&e));
        }
        let query = match required_str(&arguments, "query") {
            Ok(query) => query,
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        if query.trim().is_empty() || query.len() > 4096 {
            return Ok(error_result(
                "invalid_argument",
                "query must contain 1..4096 bytes and be nonblank",
                false,
            ));
        }
        let tokens = match optional_u64(&arguments, "tokens", 2048, 1, 32768) {
            Ok(tokens) => tokens,
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        let path = match optional_str(&arguments, "path") {
            Ok(path) => match path.map(crate::store::path_filter).transpose() {
                Ok(path) => path,
                Err(e) => return Ok(foundry_error_result(&e)),
            },
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        // The card reads one root: its callers and rules are that root's.
        if self.state.meta.len() > 1 {
            return Ok(error_result(
                "unsupported_mode",
                "find serves an owner with one root",
                false,
            ));
        }
        let query = query.to_owned();
        let semantic = self.state.semantic.clone();
        let behavior = self.state.experimental_behavior_context;
        // Notebook rules linked to the delivered code follow it as `gov:`
        // lines, as on a source read.
        let governance = self.state.experimental_task_context && !self.state.no_memory;
        Ok(self
            .deliver(
                &ctx,
                tokens,
                ("find", governance),
                || response::refusal_floor("find", None),
                move |engines, control, _budget| {
                    let engine = engines[0].as_ref().expect("the primary engine is open");
                    let batch = if semantic_on(&semantic) {
                        search_primary(
                            &semantic,
                            engine,
                            &query,
                            path.as_deref(),
                            FIND_HITS,
                            control,
                            None,
                            behavior,
                        )?
                    } else {
                        engine.search_candidates_for_search(
                            &query,
                            path.as_deref(),
                            FIND_HITS,
                            control,
                            None,
                            behavior,
                        )?
                    };
                    engine.find(batch, &query, control)
                },
                response::pack_find,
            )
            .await)
    }

    #[tool(
        name = "context",
        description = "Use INSTEAD of exploratory file reads: budgeted, cited symbols (verbatim or signatures when large), graph edges and outlines.",
        input_schema = schema(r#"{"type":"object","additionalProperties":false,"required":["query"],"properties":{"query":{"type":"string","minLength":1,"maxLength":4096},"tokens":{"type":"integer","minimum":1,"maximum":32768,"default":2048},"strategy":{"type":"string","enum":["auto","search","graph"],"default":"auto"},"roots":{"type":"array","items":{"type":"string"},"minItems":1,"maxItems":9,"uniqueItems":true},"include_memory":{"type":"boolean"}}}"#),
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn context(
        &self,
        ctx: RequestContext<RoleServer>,
        arguments: JsonObject,
    ) -> Result<CallToolResult, ErrorData> {
        if let Err(e) = unknown_fields(
            &arguments,
            &[
                "query",
                "tokens",
                "strategy",
                "roots",
                "include_memory",
                "include_briefs",
                "no_governance",
                "task_id",
                "task_revision",
                "compose_evidence",
                "compact_evidence",
                "boundary_config",
            ],
        ) {
            return Ok(foundry_error_result(&e));
        }
        let governance = match self.read_governance(&arguments) {
            Ok(enabled) => enabled,
            Err(error) => return Ok(foundry_error_result(&error)),
        };
        let compose_evidence = match arguments.get("compose_evidence") {
            None => false,
            Some(serde_json::Value::Bool(v)) => *v,
            _ => {
                return Ok(error_result(
                    "invalid_argument",
                    "compose_evidence must be boolean",
                    false,
                ));
            }
        };
        let compact_evidence = match arguments.get("compact_evidence") {
            None => false,
            Some(serde_json::Value::Bool(v)) if !*v || compose_evidence => *v,
            _ => {
                return Ok(error_result(
                    "invalid_argument",
                    "compact_evidence must be boolean and requires compose_evidence",
                    false,
                ));
            }
        };
        let boundary_config = match arguments.get("boundary_config") {
            None => None,
            Some(serde_json::Value::String(v)) if !v.is_empty() && v.len() <= 4096 => {
                Some(v.clone())
            }
            _ => {
                return Ok(error_result(
                    "invalid_argument",
                    "boundary_config must be a bounded indexed path",
                    false,
                ));
            }
        };
        if boundary_config.is_some() && !compose_evidence {
            return Ok(error_result(
                "invalid_argument",
                "boundary_config requires compose_evidence",
                false,
            ));
        }
        let task = match (arguments.get("task_id"), arguments.get("task_revision")) {
            (None, None) => None,
            (Some(serde_json::Value::String(id)), Some(revision))
                if !id.is_empty()
                    && id.len() <= 128
                    && id
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
                    && revision.as_u64().is_some_and(|r| r > 0) =>
            {
                Some((id.clone(), revision.as_u64().expect("validated revision")))
            }
            _ => {
                return Ok(error_result(
                    "invalid_argument",
                    "task_id and positive task_revision must be supplied together",
                    false,
                ));
            }
        };
        if compose_evidence && task.is_none() {
            return Ok(error_result(
                "invalid_argument",
                "compose_evidence requires task_id and task_revision",
                false,
            ));
        }
        if task.is_some() && !self.state.experimental_task_context {
            return Ok(error_result(
                "unsupported_mode",
                "task-aware context requires --experimental-task-context",
                false,
            ));
        }
        let query = match required_str(&arguments, "query") {
            Ok(query) => query,
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        if query.trim().is_empty() || query.len() > 4096 {
            return Ok(error_result(
                "invalid_argument",
                "query must contain 1..4096 bytes and be nonblank",
                false,
            ));
        }
        let tokens = match optional_u64(&arguments, "tokens", 2048, 1, 32768) {
            Ok(tokens) => tokens,
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        let strategy = match arguments.get("strategy") {
            None => Strategy::Auto,
            Some(serde_json::Value::Null) => {
                return Ok(error_result(
                    "invalid_argument",
                    "optional argument `strategy` must be omitted, not null",
                    false,
                ));
            }
            Some(serde_json::Value::String(s)) if s == "auto" => Strategy::Auto,
            Some(serde_json::Value::String(s)) if s == "search" => Strategy::Search,
            Some(serde_json::Value::String(s)) if s == "graph" => Strategy::Graph,
            Some(_) => {
                return Ok(error_result(
                    "invalid_argument",
                    "argument `strategy` must be one of auto|search|graph",
                    false,
                ));
            }
        };
        let include_briefs = match arguments.get("include_briefs") {
            None => false,
            Some(serde_json::Value::Bool(value)) => *value,
            _ => {
                return Ok(error_result(
                    "invalid_argument",
                    "include_briefs must be boolean",
                    false,
                ));
            }
        };
        if include_briefs && self.state.knowledge.is_none() {
            return Ok(error_result(
                "unsupported_mode",
                "derived context requires --knowledge-profile",
                false,
            ));
        }
        let include_memory = match arguments.get("include_memory") {
            None => false,
            Some(serde_json::Value::Bool(include)) => *include,
            Some(_) => {
                return Ok(error_result(
                    "invalid_argument",
                    "optional argument `include_memory` must be a boolean, omitted or not null",
                    false,
                ));
            }
        };
        if include_memory && self.state.no_memory {
            return Ok(error_result(
                "unsupported_mode",
                "memory is disabled on this owner (--no-memory)",
                false,
            ));
        }
        // `roots` selects already admitted aliases, validated before dispatch.
        let roots = match roots_argument(&arguments) {
            Ok(roots) => roots,
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        // Validated in BOTH owner modes: an unknown alias never silently
        // falls back to the primary on a no-reference owner.
        if let Err(e) = self.state.validate_aliases(roots.as_deref()) {
            return Ok(foundry_error_result(&e));
        }
        let query = query.to_owned();
        if self.state.meta.len() > 1 {
            return Ok(self
                .context_roots(
                    &ctx,
                    tokens,
                    query,
                    strategy,
                    roots,
                    include_memory,
                    task,
                    include_briefs,
                    compose_evidence,
                    compact_evidence,
                    boundary_config,
                    governance,
                )
                .await);
        }
        let task_requested = task.is_some();
        let semantic = self.state.semantic.clone();
        let policy = Arc::clone(&self.state.policy);
        let experimental_behavior = self.state.experimental_behavior_context;
        Ok(self
            .deliver(
                &ctx,
                tokens,
                ("context", governance),
                move || {
                    if task_requested {
                        response::MAX_BUDGET_TOKENS
                    } else {
                        response::refusal_floor("context", None)
                    }
                },
                move |engines, control, _budget| {
                    let engine = engines[0].as_ref().expect("the primary engine is open");
                    // 013 T003: a configured policy routes `auto`; without
                    // one this is exactly the baseline path.
                    let routed = policy.routes().then_some(&*policy);
                    let workspace_id = engine
                        .workspace_id()
                        .ok_or(FoundryError::WorkspaceUnbound)?;
                    let task_scope =
                        task.as_ref()
                            .map(|(id, revision)| crate::task_context::Scope {
                                workspace_id: &workspace_id,
                                task_id: id,
                                expected_revision: *revision,
                            });
                    let combined = context_primary_with_options(
                        &semantic,
                        engine,
                        &query,
                        strategy,
                        control,
                        crate::store::ContextOptions {
                            task: task_scope,
                            compose_evidence,
                            compact_evidence,
                            boundary_config: boundary_config.as_deref(),
                            memory: include_memory,
                            briefs: include_briefs,
                            policy: routed,
                            experimental_behavior,
                            ..crate::store::ContextOptions::default()
                        },
                    )?;
                    Ok(combined)
                },
                |outcome: &memory::MemoryContext,
                 budget: response::Budget,
                 boundary: response::ByteMeasure| {
                    response::pack_enriched_context(outcome, None, budget, boundary)
                },
            )
            .await)
    }

    #[tool(
        name = "retrieve",
        description = r#"Read exact indexed source by handle; stale handles rejected. `lines`: line range; `view:"outline"`: skeleton with elided line ranges."#,
        input_schema = schema(r#"{"type":"object","additionalProperties":false,"required":["handle"],"properties":{"handle":{"type":"string","maxLength":4200},"tokens":{"type":"integer","minimum":1,"maximum":32768,"default":2048},"lines":{"type":["string","array"],"pattern":"^[1-9][0-9]*(-[1-9][0-9]*)?$","items":{"type":"integer"}},"view":{"type":"string","enum":["text","outline"],"default":"text"}}}"#),
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn retrieve(
        &self,
        ctx: RequestContext<RoleServer>,
        arguments: JsonObject,
    ) -> Result<CallToolResult, ErrorData> {
        if let Err(e) = unknown_fields(
            &arguments,
            &["handle", "tokens", "lines", "view", "no_governance"],
        ) {
            return Ok(foundry_error_result(&e));
        }
        let governance = match self.read_governance(&arguments) {
            Ok(enabled) => enabled,
            Err(error) => return Ok(foundry_error_result(&error)),
        };
        let handle = match arguments.get("handle") {
            Some(serde_json::Value::String(handle)) => handle.as_str(),
            None | Some(serde_json::Value::Null) => {
                return Ok(error_result(
                    "invalid_argument",
                    "missing required string argument `handle`",
                    false,
                ));
            }
            // A v1 handle object (or any other non-string) names the grammar.
            Some(_) => {
                return Ok(error_result(
                    "invalid_argument",
                    crate::store::HANDLE_V2_GRAMMAR,
                    false,
                ));
            }
        };
        let lines = match optional_lines(&arguments) {
            Ok(lines) => lines,
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        // Field-stage validation before any reservation or engine admission:
        // a malformed handle or `lines` is `invalid_argument` even while the
        // single engine slot is held by another request. Workspace,
        // existence, digest and range stay in the authoritative read.
        let parsed = match HandleRef::parse(handle).and_then(|parsed| {
            lines
                .as_deref()
                .map(LineSelection::parse)
                .transpose()
                .map(|_| parsed)
        }) {
            Ok(parsed) => parsed,
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        let tokens = match optional_u64(&arguments, "tokens", 2048, 1, 32768) {
            Ok(tokens) => tokens,
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        let outline = match optional_str(&arguments, "view") {
            Ok(None | Some("text")) => false,
            Ok(Some("outline")) => true,
            Ok(Some(_)) => {
                return Ok(error_result(
                    "invalid_argument",
                    "argument `view` must be text or outline",
                    false,
                ));
            }
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        let handle = handle.to_owned();
        // A multi-root owner resolves the root by the handle's `ws16` before
        // dispatch (007 § Multi-root identity): unknown is `wrong_workspace`,
        // a known root without an open engine is `root_unavailable`.
        let root = if self.state.meta.len() > 1 {
            match self.root_of_handle(&parsed.ws16) {
                Ok(root) => Some(root),
                Err(result) => return Ok(result),
            }
        } else {
            None
        };
        if outline {
            if let Some(root) = root {
                return Ok(self
                    .retrieve_outline_roots(&ctx, tokens, handle, lines, root)
                    .await);
            }
            return Ok(self
                .deliver(
                    &ctx,
                    tokens,
                    ("retrieve", false),
                    response::outline_refusal_floor,
                    move |engines, _control, budget| {
                        engines[0]
                            .as_ref()
                            .expect("the primary engine is open")
                            .retrieve_outline(&handle, lines.as_deref(), budget)
                    },
                    response::pack_retrieve_outline,
                )
                .await);
        }
        if let Some(root) = root {
            return Ok(self
                .retrieve_roots(&ctx, tokens, lines, parsed, root, governance)
                .await);
        }
        Ok(self
            .deliver(
                &ctx,
                tokens,
                ("retrieve", governance),
                move || response::refusal_floor("retrieve", Some(&parsed)),
                move |engines, _control, budget| {
                    engines[0]
                        .as_ref()
                        .expect("the primary engine is open")
                        .retrieve(&handle, lines.as_deref(), budget)
                },
                response::pack_retrieve,
            )
            .await)
    }

    #[tool(
        name = "index",
        description = "Index an admitted root or control semantic preparation.",
        input_schema = schema(r#"{"type":"object","additionalProperties":false,"properties":{"timeout_ms":{"type":"integer","minimum":1,"maximum":1200000,"default":30000},"root":{"type":"string"},"scip":{"type":"object","additionalProperties":false,"required":["index_file","snapshot_file"],"properties":{"index_file":{"type":"string"},"snapshot_file":{"type":"string"}}},"semantic":{"enum":["prepare","maintain","pause"]},"priority_paths":{"type":"array","maxItems":16,"items":{"type":"string","maxLength":4096}}}}"#),
        // `index` writes only Foundry's own store for the bound root; it
        // never modifies workspace files, and re-indexing converges.
        annotations(read_only_hint = false, destructive_hint = false, idempotent_hint = true, open_world_hint = false)
    )]
    async fn index(
        &self,
        ctx: RequestContext<RoleServer>,
        arguments: JsonObject,
    ) -> Result<CallToolResult, ErrorData> {
        if let Err(e) = unknown_fields(
            &arguments,
            &[
                "timeout_ms",
                "root",
                "scip",
                "semantic",
                "priority_paths",
                "knowledge",
                "boundary",
            ],
        ) {
            return Ok(foundry_error_result(&e));
        }
        if let Some(value) = arguments.get("boundary") {
            if !self.state.experimental_task_context {
                return Ok(error_result(
                    "unsupported_mode",
                    "boundary publication requires --experimental-task-context",
                    false,
                ));
            }
            if arguments
                .keys()
                .any(|k| !["boundary", "timeout_ms"].contains(&k.as_str()))
            {
                return Ok(error_result(
                    "invalid_argument",
                    "boundary publication is a separate primary-store index operation",
                    false,
                ));
            }
            let request =
                match serde_json::from_value::<crate::boundary::IndexRequest>(value.clone()) {
                    Ok(r) => r,
                    Err(_) => {
                        return Ok(error_result(
                            "invalid_argument",
                            "boundary requires config and optional paths",
                            false,
                        ));
                    }
                };
            let watch = self.state.watch.clone();
            if request.maintain.is_some() && watch.is_none() {
                return Ok(error_result(
                    "unsupported_mode",
                    "boundary maintenance requires --watch",
                    false,
                ));
            }
            if request.config.is_empty()
                || request.config.len() > 4096
                || request.maintain == Some(false) && !request.paths.is_empty()
            {
                return Ok(error_result(
                    "invalid_argument",
                    "boundary config must be bounded; pause accepts no paths",
                    false,
                ));
            }
            let timeout_ms = match optional_u64(
                &arguments,
                "timeout_ms",
                INDEX_TIMEOUT_MS,
                INDEX_TIMEOUT_RANGE.0,
                INDEX_TIMEOUT_RANGE.1,
            ) {
                Ok(v) => v,
                Err(e) => return Ok(foundry_error_result(&e)),
            };
            let result = run_op(
                &self.state,
                Instant::now() + Duration::from_millis(timeout_ms),
                Some(ctx.ct.clone()),
                Self::admission_guard(&ctx),
                false,
                move |engines, control| {
                    if request.maintain == Some(false) {
                        watch
                            .as_ref()
                            .expect("validated watcher")
                            .boundary_maintenance(request.config, false)?;
                        return Ok(serde_json::json!({"boundary_maintenance":"paused"}));
                    }
                    let report = engines[0]
                        .as_ref()
                        .expect("primary store")
                        .index_boundaries(&request.config, &request.paths, control)?;
                    if request.maintain == Some(true) {
                        watch
                            .as_ref()
                            .expect("validated watcher")
                            .boundary_maintenance(request.config, true)?;
                    }
                    Ok(serde_json::to_value(report).expect("publication serializes"))
                },
            )
            .await;
            return Ok(match result {
                Ok(report) => text_result(response::compact_json(
                    &serde_json::to_value(report).expect("publication serializes"),
                )),
                Err(e) => foundry_error_result(&e),
            });
        }
        if let Some(action) = arguments.get("knowledge") {
            if arguments.len() != 1 {
                return Ok(error_result(
                    "invalid_argument",
                    "knowledge control cannot be combined with indexing or semantic arguments",
                    false,
                ));
            }
            let Some(knowledge) = &self.state.knowledge else {
                return Ok(error_result(
                    "unsupported_mode",
                    "knowledge requires --knowledge-profile",
                    false,
                ));
            };
            match action.as_str() {
                Some("prepare" | "maintain") => {
                    if let Err(error) = knowledge.start(self.state.clone(), action == "maintain") {
                        return Ok(foundry_error_result(&error));
                    }
                }
                Some("pause") => knowledge.pause(),
                _ => {
                    return Ok(error_result(
                        "invalid_argument",
                        "knowledge must be prepare, maintain or pause",
                        false,
                    ));
                }
            }
            return Ok(text_result(response::compact_json(&knowledge.status())));
        }
        // 009 T003: `semantic` starts/resumes or pauses the owner's
        // progressive preparation, and `index` then does ONLY that.
        match arguments.get("semantic") {
            None => {}
            Some(serde_json::Value::String(action))
                if matches!(action.as_str(), "prepare" | "maintain" | "pause") =>
            {
                if arguments.contains_key("root") || arguments.contains_key("scip") {
                    return Ok(error_result(
                        "invalid_argument",
                        "`semantic` cannot be combined with `root` or `scip`",
                        false,
                    ));
                }
                if let Err(e) = optional_u64(
                    &arguments,
                    "timeout_ms",
                    INDEX_TIMEOUT_MS,
                    INDEX_TIMEOUT_RANGE.0,
                    INDEX_TIMEOUT_RANGE.1,
                ) {
                    return Ok(foundry_error_result(&e));
                }
                let priorities = match arguments.get("priority_paths") {
                    Some(value) if action != "pause" => {
                        match serde_json::from_value::<Vec<String>>(value.clone()) {
                            Ok(paths) => Some(paths),
                            Err(_) => {
                                return Ok(error_result(
                                    "invalid_argument",
                                    "priority_paths must be an array of relative paths",
                                    false,
                                ));
                            }
                        }
                    }
                    Some(_) => {
                        return Ok(error_result(
                            "invalid_argument",
                            "priority_paths requires semantic prepare or maintain",
                            false,
                        ));
                    }
                    None => None,
                };
                return Ok(self.index_semantic(&ctx, action, priorities).await);
            }
            Some(serde_json::Value::Null) => {
                return Ok(error_result(
                    "invalid_argument",
                    "optional argument `semantic` must be omitted, not null",
                    false,
                ));
            }
            Some(_) => {
                return Ok(error_result(
                    "invalid_argument",
                    "argument `semantic` must be prepare, maintain or pause",
                    false,
                ));
            }
        }
        if arguments.contains_key("priority_paths") {
            return Ok(error_result(
                "invalid_argument",
                "priority_paths requires semantic prepare",
                false,
            ));
        }
        // `root` re-indexes one admitted alias through its own store
        // (default `primary`), validated before dispatch: a root whose
        // coverage is not `ok` is `root_unavailable`.
        let root = match optional_str(&arguments, "root") {
            Ok(None) => "primary".to_owned(),
            Ok(Some(alias)) => alias.to_owned(),
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        let index = match self.state.alias_index(&root) {
            Some(index) => index,
            None => {
                return Ok(error_result(
                    "invalid_argument",
                    &format!("unknown root alias `{root}`; roots are admitted only at launch"),
                    false,
                ));
            }
        };
        if !self.state.meta[index].coverage.serves_search() {
            return Ok(error_result(
                "root_unavailable",
                &format!(
                    "root `{}` cannot serve: {}",
                    root,
                    self.state.meta[index].coverage.as_str()
                ),
                false,
            ));
        }
        let timeout_ms = match optional_u64(
            &arguments,
            "timeout_ms",
            INDEX_TIMEOUT_MS,
            INDEX_TIMEOUT_RANGE.0,
            INDEX_TIMEOUT_RANGE.1,
        ) {
            Ok(timeout_ms) => timeout_ms,
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        // 005 T003: with `scip`, `index` imports the staged artifact and
        // manifest INSTEAD of refreshing sources.
        let scip = match arguments.get("scip") {
            None => None,
            Some(serde_json::Value::Null) => {
                return Ok(error_result(
                    "invalid_argument",
                    "optional argument `scip` must be omitted, not null",
                    false,
                ));
            }
            Some(value @ serde_json::Value::Object(_)) => Some(value),
            Some(_) => {
                return Ok(error_result(
                    "invalid_argument",
                    "argument `scip` must be an object naming `index_file` and `snapshot_file`",
                    false,
                ));
            }
        };
        if let Some(scip) = scip {
            return Ok(self.index_scip(&ctx, index, scip, timeout_ms).await);
        }
        let deadline = Instant::now() + Duration::from_millis(timeout_ms);
        let meta = Arc::clone(&self.state.meta);
        let attempt = run_op(
            &self.state,
            deadline,
            Some(ctx.ct.clone()),
            Self::admission_guard(&ctx),
            false,
            move |engines, control| {
                engines[index]
                    .as_mut()
                    .expect("a serving root holds an engine")
                    .index(&meta[index].root, control)
            },
        )
        .await;
        let report = match attempt {
            Ok(report) => report,
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        // The core builds the bounded counts-only partial error (fixed
        // ASCII message, "partial" embedded, <=1024 bytes serialized).
        if let Some(error) = report.index_error() {
            for sample in report.failure_samples.iter().take(20) {
                eprintln!("foundry-mcp: index failure sample: {sample}");
            }
            return Ok(foundry_error_result(&error));
        }
        let report_value = serde_json::to_value(&report).unwrap_or(serde_json::Value::Null);
        let result = text_result(response::compact_json(&report_value));
        if serialize_result(&result).len() > OUTPUT_BYTE_CAP {
            return Ok(error_result(
                "budget_too_small",
                "serialized index report exceeds the 256 KiB output cap",
                false,
            ));
        }
        Ok(result)
    }

    /// 005 T003: `index {scip}` — import a staged artifact and manifest for
    /// the selected root's store instead of refreshing sources. Inside the
    /// one engine slot, the engine's canonical store directory is opened,
    /// its `imports` directory below it and each named entry below that,
    /// all without following links and relative to the descriptor above;
    /// each entry is `fstat`ed as a regular file, and the importer copies
    /// THOSE descriptors (never a re-resolved name), so a swap after the
    /// check cannot change what is imported. The caller's staged files are
    /// only read, never modified or removed. A controlled partial or
    /// cancelled import is the report with `complete:false` and its
    /// committed counts; preflight refusals keep their bounded errors, and a
    /// competing owner is `store_busy`.
    async fn index_scip(
        &self,
        ctx: &RequestContext<RoleServer>,
        index: usize,
        scip: &serde_json::Value,
        timeout_ms: u64,
    ) -> CallToolResult {
        let invalid = |detail: &str| error_result("invalid_argument", detail, false);
        let names = ["index_file", "snapshot_file"];
        let staged: Vec<String> = match names
            .iter()
            .map(|field| scip.get(*field).and_then(serde_json::Value::as_str))
            .collect::<Option<Vec<&str>>>()
        {
            Some(values) if scip.as_object().is_some_and(|map| map.len() == names.len()) => {
                values.into_iter().map(str::to_owned).collect()
            }
            _ => {
                return invalid(
                    "argument `scip` must name exactly `index_file` and `snapshot_file` strings",
                );
            }
        };
        for name in &staged {
            if !valid_staged_name(name) {
                return invalid(&format!(
                    "`{name}` is not a staged import name: 1..128 ASCII letters, digits, `.`, `_` or `-`"
                ));
            }
        }
        let (index_name, snapshot_name) = (staged[0].clone(), staged[1].clone());
        let deadline = Instant::now() + Duration::from_millis(timeout_ms);
        let attempt = run_op(
            &self.state,
            deadline,
            Some(ctx.ct.clone()),
            Self::admission_guard(ctx),
            false,
            move |engines, control| {
                let engine = engines[index]
                    .as_mut()
                    .expect("a serving root holds an engine");
                let (index_file, snapshot_file) =
                    open_staged_pair(engine.directory(), [&index_name, &snapshot_name])?;
                engine.import_scip_inputs(
                    ImportInput::Open(index_file),
                    ImportInput::Open(snapshot_file),
                    control,
                    &ImportLimits::default(),
                )
            },
        )
        .await;
        let report = match attempt {
            Ok(report) => report,
            Err(e) => return foundry_error_result(&e),
        };
        let report_value = serde_json::to_value(&report).unwrap_or(serde_json::Value::Null);
        let result = text_result(response::compact_json(&report_value));
        if serialize_result(&result).len() > OUTPUT_BYTE_CAP {
            return error_result(
                "budget_too_small",
                "serialized import report exceeds the 256 KiB output cap",
                false,
            );
        }
        result
    }

    #[tool(
        name = "references",
        description = "Compiler references to one symbol from imported SCIP: `symbol_id`, or `handle` + `byte_offset`. Page with `after`.",
        input_schema = schema(r#"{"type":"object","additionalProperties":false,"properties":{"symbol_id":{"type":"string"},"handle":{"type":"string","maxLength":4200},"byte_offset":{"type":"integer","minimum":0},"limit":{"type":"integer","minimum":1,"maximum":256,"default":64},"tokens":{"type":"integer","minimum":1,"maximum":32768,"default":1024},"after":{"type":"string"}}}"#),
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn references(
        &self,
        ctx: RequestContext<RoleServer>,
        arguments: JsonObject,
    ) -> Result<CallToolResult, ErrorData> {
        if let Err(e) = unknown_fields(
            &arguments,
            &[
                "symbol_id",
                "handle",
                "byte_offset",
                "limit",
                "tokens",
                "after",
            ],
        ) {
            return Ok(foundry_error_result(&e));
        }
        let symbol_id = match optional_str(&arguments, "symbol_id") {
            Ok(symbol_id) => symbol_id,
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        let handle = match optional_str(&arguments, "handle") {
            Ok(handle) => handle,
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        let byte_offset = match arguments.get("byte_offset") {
            None => None,
            Some(serde_json::Value::Null) => {
                return Ok(error_result(
                    "invalid_argument",
                    "optional argument `byte_offset` must be omitted, not null",
                    false,
                ));
            }
            Some(value) => match value.as_u64() {
                Some(offset) => Some(offset),
                None => {
                    return Ok(error_result(
                        "invalid_argument",
                        "argument `byte_offset` must be a nonnegative integer",
                        false,
                    ));
                }
            },
        };
        // Exactly one seed form: `symbol_id`, `handle` with `byte_offset`,
        // or `handle` alone (its definition unit's symbols, context-v2
        // § Doors).
        let seed = match (symbol_id, handle, byte_offset) {
            (Some(_), Some(_), _) | (Some(_), None, Some(_)) | (None, None, _) => {
                return Ok(error_result(
                    "invalid_argument",
                    "exactly one seed form is required: `symbol_id`, or `handle` with an optional `byte_offset`",
                    false,
                ));
            }
            (Some(symbol_id), None, None) => ReferencesSeed::SymbolId(symbol_id.to_owned()),
            (None, Some(handle), Some(byte_offset)) => ReferencesSeed::Position {
                handle: handle.to_owned(),
                byte_offset,
            },
            (None, Some(handle), None) => ReferencesSeed::Handle(handle.to_owned()),
        };
        let limit = match optional_u64(
            &arguments,
            "limit",
            REFERENCES_DEFAULT_LIMIT as u64,
            1,
            REFERENCES_MAX_LIMIT as u64,
        ) {
            Ok(limit) => limit as usize,
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        let tokens = match optional_u64(&arguments, "tokens", 1024, 1, 32768) {
            Ok(tokens) => tokens,
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        let after = match optional_str(&arguments, "after") {
            Ok(after) => after.map(str::to_owned),
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        let request = ReferencesRequest { seed, limit, after };
        // Field-stage validation of EVERY field - types, bounds, nulls, the
        // symbol-id and handle grammars and the cursor grammar - before any
        // root routing, reservation or engine admission, exactly like
        // `retrieve`: a malformed field is `invalid_argument` even for a
        // foreign handle, an unavailable root or a busy slot. Existence,
        // digest and range stay in the authoritative read.
        if let Err(e) = request.validate() {
            return Ok(foundry_error_result(&e));
        }
        // A multi-root owner routes a handle seed by its `ws16` exactly
        // like `retrieve`; a symbol seed queries the primary root.
        if self.state.meta.len() > 1 {
            let root = match &request.seed {
                ReferencesSeed::Position { handle, .. } | ReferencesSeed::Handle(handle) => {
                    let parsed = match HandleRef::parse(handle) {
                        Ok(parsed) => parsed,
                        Err(e) => return Ok(foundry_error_result(&e)),
                    };
                    match self.root_of_handle(&parsed.ws16) {
                        Ok(root) => root,
                        Err(result) => return Ok(result),
                    }
                }
                ReferencesSeed::SymbolId(_) => 0,
            };
            return Ok(self.references_roots(&ctx, tokens, request, root).await);
        }
        Ok(self
            .deliver(
                &ctx,
                tokens,
                ("references", false),
                response::references_refusal_floor,
                move |engines, _control, _budget| {
                    engines[0]
                        .as_ref()
                        .expect("the primary engine is open")
                        .references(&request)
                },
                response::pack_references,
            )
            .await)
    }

    #[tool(
        name = "diff_impact",
        description = "Compare named working files to their admitted index snapshot before reindexing. Returns affected units, caller/test evidence and linked rules to review.",
        input_schema = schema(r#"{"type":"object","additionalProperties":false,"required":["paths"],"properties":{"paths":{"type":"array","minItems":1,"maxItems":8,"items":{"type":"string"}},"boundary_config":{"type":"string"},"tokens":{"type":"integer","minimum":1,"maximum":32768}}}"#),
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn diff_impact(
        &self,
        ctx: RequestContext<RoleServer>,
        arguments: JsonObject,
    ) -> Result<CallToolResult, ErrorData> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Input {
            paths: Vec<String>,
            boundary_config: Option<String>,
            tokens: Option<u64>,
        }
        let input: Input = match serde_json::from_value(serde_json::Value::Object(arguments)) {
            Ok(i) => i,
            Err(e) => return Ok(error_result("invalid_argument", &e.to_string(), false)),
        };
        let tokens = input.tokens.unwrap_or(4096);
        if !(1..=32768).contains(&tokens) {
            return Ok(error_result(
                "invalid_argument",
                "tokens must be 1..32768",
                false,
            ));
        }
        let memory = !self.state.no_memory;
        Ok(self
            .deliver(
                &ctx,
                tokens,
                ("diff_impact", false),
                || 1,
                move |engines, control, _| {
                    engines[0].as_ref().expect("primary owner").diff_impact(
                        &input.paths,
                        input.boundary_config.as_deref(),
                        memory,
                        control,
                    )
                },
                crate::diff_impact::pack,
            )
            .await)
    }

    #[tool(
        name = "status",
        description = "Progress and coverage for admitted roots; optional semantic audit.",
        input_schema = schema(r#"{"type":"object","additionalProperties":false,"properties":{"semantic_audit":{"type":"boolean","default":false}}}"#),
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn status(
        &self,
        ctx: RequestContext<RoleServer>,
        arguments: JsonObject,
    ) -> Result<CallToolResult, ErrorData> {
        if let Err(e) = unknown_fields(&arguments, &["semantic_audit"]) {
            return Ok(foundry_error_result(&e));
        }
        let semantic_audit = match arguments.get("semantic_audit") {
            None => false,
            Some(serde_json::Value::Bool(audit)) => *audit,
            _ => {
                return Ok(error_result(
                    "invalid_argument",
                    "semantic_audit must be boolean",
                    false,
                ));
            }
        };
        let meta = Arc::clone(&self.state.meta);
        let multi = meta.len() > 1;
        // 009 T003: an owner serving a semantic profile adds the `semantic`
        // object (committed metadata plus its live driver state); without a
        // profile the status is unchanged.
        let semantic = self.state.semantic.clone();
        let watch = self.state.watch.clone();
        let knowledge = self.state.knowledge.clone();
        #[cfg(feature = "semantic")]
        let preparation = Arc::clone(&self.state.preparation);
        let mut outcome = match run_engine_op(
            &self.state,
            Instant::now() + READ_DEADLINE,
            Some(ctx.ct.clone()),
            Self::admission_guard(&ctx),
            move |engines, control| {
                let primary = engines[0].as_ref().expect("the primary engine is open");
                let status = primary.status()?;
                let mut value = serde_json::to_value(&status).unwrap_or(serde_json::Value::Null);
                #[cfg(feature = "semantic")]
                if let Some(slot) = &semantic {
                    // The resident runtime's word, from its last observed
                    // call outcome; status never calls the model.
                    let runtime = match slot {
                        Ok(runtime) => runtime.status_word(),
                        Err(word) => word.clone(),
                    };
                    value["semantic"] =
                        (if semantic_audit {
                            crate::neural::driver::status_audit_object
                        } else {
                            crate::neural::driver::status_object
                        })(primary, preparation.live(), &runtime, control)?;
                    if let Some(progress) = preparation.progress() {
                        value["semantic"]["bootstrap"] = serde_json::to_value(progress)?;
                    }
                }
                #[cfg(not(feature = "semantic"))]
                let _ = (&semantic, control, semantic_audit);
                if let Some(knowledge) = &knowledge {
                    let mut observed = primary.knowledge_status()?;
                    observed["maintenance"] = knowledge.status();
                    value["knowledge"] = observed;
                }
                if let Some(watch) = &watch {
                    value["watch"] = watch.status(primary.pending()?);
                }
                if multi {
                    // 007: every admitted root, with nulls where a store
                    // could not be opened.
                    let mut roots = Vec::with_capacity(meta.len());
                    for (index, root) in meta.iter().enumerate() {
                        let mut entry = serde_json::json!({
                            "alias": root.alias,
                            "label": root.label,
                            "root": root.root.display().to_string(),
                            "workspace_id": serde_json::Value::Null,
                            "coverage": root.coverage.as_str(),
                            "source_revision": serde_json::Value::Null,
                            "pending_sources": serde_json::Value::Null,
                            "scan_state": serde_json::Value::Null,
                            "index_state": serde_json::Value::Null,
                        });
                        if let Some(engine) = engines[index].as_ref() {
                            let status = engine.status()?;
                            entry["workspace_id"] = serde_json::json!(engine.workspace_id());
                            entry["source_revision"] = serde_json::json!(status.source_revision);
                            entry["pending_sources"] =
                                serde_json::json!(engine.pending_source_work()?);
                            entry["scan_state"] = serde_json::json!(status.scan_state);
                            entry["index_state"] = serde_json::json!(status.index_state);
                        }
                        roots.push(entry);
                    }
                    value["roots"] = serde_json::Value::Array(roots);
                }
                Ok(value)
            },
        )
        .await
        {
            Ok(outcome) => outcome,
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        // 013 T003: the policy state (no engine work).
        outcome["policy"] = self.state.policy.status();
        // What this owner offers, from the same launch facts `for_session`
        // reads to build the tool list (no store or model work).
        outcome["capabilities"] = self.capabilities();
        if self.state.memory_read_only {
            outcome["memory_access"] = serde_json::json!("read_only");
        }
        #[cfg(feature = "semantic")]
        if let Some(slot) = &self.state.decision_semantic {
            outcome["decision_semantic"] = serde_json::json!(match slot {
                Ok(runtime) => runtime.status_word(),
                Err(reason) => reason.clone(),
            });
        }
        if let Some(resources) = &self.state.model_resources {
            outcome["model_resources"] = resources.status();
        }
        Ok(text_result(response::compact_json(&outcome)))
    }

    #[tool(
        name = "task_context",
        description = r#"Project notebooks. Supply workspace_id and task_id at the top level, alongside command. Copy the appropriate request shape, replacing the placeholders. Get the workspace ID from status.
Notebook reader handoff: {"workspace_id":"WORKSPACE","task_id":"NOTEBOOK","command":{"op":"change_brief","reader_view":true}}
Workspace catch-up: {"workspace_id":"WORKSPACE","command":{"op":"list","recent":true}}
Other examples below show the inner command only.
Decision recall: {"op":"find_decisions","text":"<operator's words>"}. Read candidates and semantic_leads. Cite the current decision and attribution; check both action and object. code names the callers of a rule's linked definitions (a syntax_candidate is an unresolved name match) or says unlinked; retrieve a caller before editing the rule's code. Ask if only wording matches or no decision fits. For truncated quotes peek before acting. Follow via_requirement and changed_support. A position preview is not a verified match. For a feature_title retry use the operator's title; ask them to choose any returned feature_title_options. core_only skips semantic ranking. Withheld rules are not authority; reconfirm_link (expected_revision, entry_id, handle, author; to unless moved) only on operator request. record_outcome (expected_revision, entry_id, handle, check, result passed|failed|not_run, author; output_sha256 of the check's output unless not_run) only for a check that ran or could not run, never from your own account of an edit. check_outcome is a caller report; Foundry runs no check.
Single meeting/spec handoff (what changed, what can proceed or needs approval, why): find the notebook with find_decisions in the operator's words (more_matches names it), then on it send {"op":"change_brief","reader_view":true}; add memory_id for a copy the operator names (find it with memory op search); copy_follows means its facts are on a later page. Report each feature's action, reasons, attributed quote, revision and surviving_support; cite originals (supports use zero-based indices). Actions are derived labels. copy gives guard status, approval revision and reviewer as facts, never permission (the full approval receipt, with provenance, is in the read-only memory archive_status); archive_copy is a separate write the guard checks. Answer from a complete brief. On complete:false with next_after_id, send the same request once with after_id=next_after_id and name what omitted still lists (a conflict means restart without after_id); otherwise follow next (render a claims_only or oversized feature; on the scan budget, use source_review). Reopen a quoted original by task_id and entry_id with peek. include_code adds handles for retrieval; include_sha256 then if_sha256 refreshes a saved handoff.
Since last review: workspace {"op":"review_brief"}. Page with offset=next_offset and if_sha256=sha256. Only mark_reviewed on explicit request using the final review_token. General catch-up: workspace {"op":"list","recent":true}, then reopen recent work and its originals. Resume: {"op":"render","max_bytes":8192}. An entry whose relies_on_status is not current is unsettled: name it and quote relies_on_now (the decision that stands now) before acting on it; put each disagreements row to the operator; other entries can proceed. Cite current entry IDs. supersedes identifies historical words. For missing detail or history: {"op":"inspect"} then {"op":"peek","entry_id":"<id>","offset":0,"bytes":4096}; follow next_offset.
Checkpoint in one call: handoff takes title, expected_revision (0 creates), decision, author, source; optional question, hypothesis (an unverified lead), original and source_links. Reopen with render.
Save: choose task_id for create, then use the revision from create or inspect. Nest each add inside command.edits and its fields inside entry. Example:
{"workspace_id":"<workspace_id from status>","task_id":"retry-policy","command":{"op":"apply","expected_revision":1,"edits":[{"op":"add","entry":{"id":"retry-limit","kind":"decision","text":"Keep the retry limit at three.","author":"Project owner","provenance":"Planning meeting","source_links":[]}}]}}
Capture an original once. cite_source links its capture_revision and exact quote. On its notebook, {"op":"decision_uses","entry_id":"<decision>","expected_revision":7} uses the current notebook revision and returns decision_ref for a confirmed relies_on requirement. For a question across notebooks, workspace {"op":"source_review","text":"<question>"} quotes changed and surviving support; follow next_after_id. After capture, connections finds earlier promises. Ask on ambiguity; review_connection records an explicit choice. Add supersedes for a correction.
For a proposed change use workspace propose_change with verbatim text, author and source. Reopen proposal_impact by returned task_id. Show dependency and guard, ask before clarifying scope. Only accept with the offered scope_token. archive_copy requires recorded reviewer approval for the exact memory_revision. Export uses CLI. For a decision card the operator supplies, {"op":"recheck_card","card":{...},"card_sha256":"..."} on its notebook reports whether its decision still stands and where each link is now; it returns no rule text."#,
        input_schema = schema(include_str!("task_context.schema.json")),
        annotations(read_only_hint = false, open_world_hint = false)
    )]
    async fn task_context(
        &self,
        ctx: RequestContext<RoleServer>,
        arguments: JsonObject,
    ) -> Result<CallToolResult, ErrorData> {
        let request = match crate::task_context::parse(serde_json::Value::Object(arguments)) {
            Ok(request) => request,
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        if self.state.no_memory
            && matches!(
                request.command,
                crate::task_context::Command::Promote { .. }
                    | crate::task_context::Command::ArchiveCopy { .. }
            )
        {
            return Ok(foundry_error_result(&FoundryError::UnsupportedMode(
                "project memory is disabled on this owner".into(),
            )));
        }
        // A card is cut for the operator's terminal, never for a chat: the
        // direct command line, or its shared route, which marks each request.
        let card_for_chat = matches!(
            request.command,
            crate::task_context::Command::DecisionCard { .. }
        ) && !Self::terminal_route(&ctx);
        if card_for_chat
            || matches!(
                request.command,
                crate::task_context::Command::Export {}
                    | crate::task_context::Command::ExportHost { .. }
            )
        {
            return Ok(foundry_error_result(&FoundryError::UnsupportedMode(
                "task export uses CLI".into(),
            )));
        }
        // Edit advice is the hook's read, on the same route; a chat has the
        // listed operations.
        if matches!(
            request.command,
            crate::task_context::Command::EditAdvice { .. }
        ) && !Self::terminal_route(&ctx)
        {
            return Ok(foundry_error_result(&FoundryError::UnsupportedMode(
                "edit_advice is read by `foundry edit-hook`".into(),
            )));
        }
        // One classification (`Command::writes`) decides the engine slot
        // here, the read-only refusal and the content guard.
        let read = !request.command.writes();
        if self.state.memory_read_only && !read {
            return Ok(foundry_error_result(&FoundryError::UnsupportedMode(
                READ_ONLY_REFUSAL.into(),
            )));
        }
        #[cfg(feature = "semantic")]
        let fallback = self.state.decision_semantic.clone();
        Ok(self
            .memory_op(&ctx, read, move |engine, control| {
                let result = engine.task_context(&request, control)?;
                #[cfg(feature = "semantic")]
                let result = if let Some(slot) = fallback.as_ref()
                    && let crate::task_context::Command::FindDecisions {
                        text,
                        feature_title: None,
                        core_only: false,
                    } = &request.command
                {
                    engine.semantic_decision_leads(
                        &request.workspace_id,
                        result,
                        control,
                        |passages| match slot {
                            Ok(runtime) => runtime
                                .score_decisions(text, passages, control)
                                .map_err(|e| e.code().to_owned()),
                            Err(reason) => Err(reason.clone()),
                        },
                    )?
                } else {
                    result
                };
                engine.drain_task_memory(&result);
                Ok(result)
            })
            .await)
    }

    #[tool(
        name = "memory",
        description = "Explicit project memory records.",
        input_schema = schema(r#"{"type":"object","additionalProperties":false,"required":["op","workspace_id"],"properties":{"op":{"type":"string"},"id":{"type":"string"},"text":{"type":"string"},"author":{"type":"string"},"provenance":{"type":"string"},"source_links":{"type":"array","items":{"type":"string"}},"workspace_id":{"type":"string"},"expected_revision":{"type":"integer"},"query":{"type":"string"}}}"#),
        annotations(read_only_hint = false, open_world_hint = false)
    )]
    async fn memory(
        &self,
        ctx: RequestContext<RoleServer>,
        arguments: JsonObject,
    ) -> Result<CallToolResult, ErrorData> {
        // `limit` and `tokens` are deliberately not part of this tool: search
        // uses the default hit limit and the same effective budget as `search`.
        if let Err(e) = unknown_fields(
            &arguments,
            &[
                "op",
                "id",
                "ids",
                "text",
                "author",
                "provenance",
                "source_links",
                "workspace_id",
                "expected_revision",
                "query",
            ],
        ) {
            return Ok(foundry_error_result(&e));
        }
        if arguments.contains_key("ids")
            && !self.state.experimental_task_context
            && !self.state.memory_read_only
        {
            return Ok(foundry_error_result(&FoundryError::InvalidArgument(
                "grouped archive_status requires a task-context or read-only memory owner; use id for one copy".into(),
            )));
        }
        let request = match memory::parse_request(&arguments) {
            Ok(request) => request,
            Err(e) => return Ok(foundry_error_result(&e)),
        };
        if self.state.memory_read_only && request.writes() {
            return Ok(foundry_error_result(&FoundryError::UnsupportedMode(
                READ_ONLY_REFUSAL.into(),
            )));
        }
        // Memory lives only in the primary (writable) store (007): every
        // operation runs on engine 0, and a reference root's workspace ID is
        // `wrong_workspace` at the engine's scope check.
        Ok(match request {
            MemoryRequest::ApproveArchive {
                workspace_id,
                id,
                expected_revision,
                reviewer,
                provenance,
            } => {
                self.memory_op(&ctx, false, move |engine, _| {
                    engine.memory_approve_archive(
                        &workspace_id,
                        &id,
                        expected_revision,
                        &reviewer,
                        &provenance,
                    )
                })
                .await
            }
            MemoryRequest::ArchiveStatus { workspace_id, id } => {
                self.memory_op(&ctx, true, move |engine, _| {
                    engine.memory_archive_status(&workspace_id, &id)
                })
                .await
            }
            MemoryRequest::ArchiveStatuses { workspace_id, ids } => {
                self.memory_op(&ctx, true, move |engine, _| {
                    engine.memory_archive_statuses(&workspace_id, &ids)
                })
                .await
            }
            MemoryRequest::Put(input) => {
                self.memory_op(&ctx, false, move |engine, _| {
                    let report = engine.memory_put(&input)?;
                    engine.drain_memory_key(&report.id);
                    Ok(serde_json::to_value(&report)?)
                })
                .await
            }
            MemoryRequest::Update(input) => {
                self.memory_op(&ctx, false, move |engine, _| {
                    let report = engine.memory_update(&input)?;
                    engine.drain_memory_key(&report.id);
                    Ok(serde_json::to_value(&report)?)
                })
                .await
            }
            MemoryRequest::Forget(input) => {
                self.memory_op(&ctx, false, move |engine, control| {
                    let report = engine.memory_forget(&input, control)?;
                    engine.drain_memory_key(&report.id);
                    Ok(serde_json::to_value(&report)?)
                })
                .await
            }
            MemoryRequest::Get { id, workspace_id } => {
                self.memory_op(&ctx, true, move |engine, _| {
                    Ok(serde_json::to_value(
                        engine.memory_get(&id, &workspace_id)?,
                    )?)
                })
                .await
            }
            MemoryRequest::Search(input) => {
                let tokens = input.tokens as u64;
                self.deliver(
                    &ctx,
                    tokens,
                    ("memory", false),
                    || response::refusal_floor("search", None),
                    move |engines, _control, _budget| {
                        engines[0]
                            .as_ref()
                            .expect("the primary engine is open")
                            .memory_search(&input)
                    },
                    response::pack_memory_search,
                )
                .await
            }
        })
    }
}

impl FoundryMcp {
    /// One `memory` operation on the primary engine under the single engine
    /// slot. A write opts out of the post-call deadline check (`check_after`
    /// false): a committed mutation is never turned into an error. The result
    /// is the content-free JSON report or the exact record of `get`.
    async fn memory_op<F>(
        &self,
        ctx: &RequestContext<RoleServer>,
        read: bool,
        f: F,
    ) -> CallToolResult
    where
        F: FnOnce(&mut Engine, &Control) -> FResult<serde_json::Value> + Send + 'static,
    {
        let outcome = run_op(
            &self.state,
            Instant::now() + READ_DEADLINE,
            Some(ctx.ct.clone()),
            Self::admission_guard(ctx),
            read,
            move |engines, control| {
                f(
                    engines[0].as_mut().expect("the primary engine is open"),
                    control,
                )
            },
        )
        .await;
        match outcome {
            Ok(value) => {
                let result = text_result(response::compact_json(&value));
                if serialize_result(&result).len() > OUTPUT_BYTE_CAP {
                    return error_result(
                        "budget_too_small",
                        "serialized memory result exceeds the 256 KiB output cap",
                        false,
                    );
                }
                result
            }
            Err(e) => foundry_error_result(&e),
        }
    }

    /// 009 T003: `index {semantic: "prepare" | "pause"}` controls the owner's
    /// progressive preparation of the primary root and returns at once with
    /// the resulting state and reason. `prepare` starts or resumes the
    /// driver; while an earlier model call still occupies the runtime slot it
    /// is refused `provider_busy` before anything is allocated. `pause`
    /// admits no new batch. Without a semantic profile, or after a refused
    /// start, the answer is `semantic_unavailable` with the fallback reason.
    async fn index_semantic(
        &self,
        ctx: &RequestContext<RoleServer>,
        action: &str,
        priority_paths: Option<Vec<String>>,
    ) -> CallToolResult {
        #[cfg(feature = "semantic")]
        {
            let unavailable = |message: String| {
                foundry_error_result(&FoundryError::Semantic {
                    code: "semantic_unavailable",
                    message,
                })
            };
            let runtime = match &self.state.semantic {
                Some(Ok(runtime)) => Arc::clone(runtime),
                Some(Err(word)) => {
                    return unavailable(format!("the semantic runtime did not start ({word})"));
                }
                None => {
                    return unavailable(
                        "this owner serves no semantic profile; start it with --semantic-profile"
                            .into(),
                    );
                }
            };
            let preparation = Arc::clone(&self.state.preparation);
            if action != "pause" {
                let owner: Arc<dyn crate::neural::driver::Owner> = self.state.clone();
                let result = if action == "maintain" {
                    preparation.maintain(owner, runtime, priority_paths)
                } else {
                    preparation.prepare_with_priorities(owner, runtime, priority_paths)
                };
                if let Err(e) = result {
                    return foundry_error_result(&e);
                }
            } else {
                preparation.pause();
            }
            let value = match preparation.live() {
                Some(live) => crate::neural::driver::brief(Some(live), None),
                // No driver: the committed row, read like any other status.
                None => match run_engine_op(
                    &self.state,
                    Instant::now() + READ_DEADLINE,
                    Some(ctx.ct.clone()),
                    Self::admission_guard(ctx),
                    |engines, _| {
                        let row = engines[0]
                            .as_ref()
                            .expect("the primary engine is open")
                            .semantic_state()?;
                        Ok(crate::neural::driver::brief(None, row.as_ref()))
                    },
                )
                .await
                {
                    Ok(value) => value,
                    Err(e) => return foundry_error_result(&e),
                },
            };
            text_result(response::compact_json(&value))
        }
        #[cfg(not(feature = "semantic"))]
        {
            let _ = (ctx, action, priority_paths);
            foundry_error_result(&refuse_unsupported_semantic())
        }
    }
}

/// Fit notebook metadata only against source bytes the packer actually selected.
/// A second pass can shorten the source; its links must be resolved again.
fn governed_read(
    engine: &Engine,
    control: &Control,
    budget: response::Budget,
    pack: impl Fn(response::Budget) -> FResult<response::PackedText>,
) -> FResult<response::PackedText> {
    let mut source_budget = budget;
    for pass in 0..2 {
        let mut result = pack(source_budget)?;
        if source_budget.tokens != budget.tokens
            && let Some(end) = result.text.find('\n')
        {
            let header = &result.text[..end];
            if let Some(at) = header.rfind(&format!(" · budget:{}", source_budget.tokens)) {
                let from = at + " · budget:".len();
                result.text.replace_range(
                    from..from + source_budget.tokens.to_string().len(),
                    &budget.tokens.to_string(),
                );
                result.tokens = response::count_tokens(&result.text);
            }
        }
        let matches = engine.governing_entries(&result.source_spans, control)?;
        if matches.rows.is_empty() && !matches.partial() {
            return Ok(result);
        }
        let found = matches.rows.len();
        // The closing line names the bounds that cut rows. Each row keeps room
        // for the longest closing line this read could print.
        let notice = |reasons: &[&str], shown: usize| -> FResult<String> {
            Ok(format!(
                "gov: partial {{\"reasons\":{},\"shown\":{shown},\"found\":{found}}}\n",
                serde_json::to_string(reasons)?
            ))
        };
        let reserve =
            response::count_tokens(&notice(&["scan_limit", "row_limit", "token_limit"], found)?);
        let mut footer = String::new();
        let cap = (budget.tokens / 2).min(1024);
        let mut token_limit = false;
        let mut shown = 0;
        let mut spent = 0;
        for row in &matches.rows {
            let line = format!("gov: {}\n", serde_json::to_string(row)?);
            let cost = response::count_tokens(&line);
            if spent + cost + reserve > cap {
                token_limit = true;
                break;
            }
            spent += cost;
            shown += 1;
            footer.push_str(&line);
        }
        let reasons: Vec<_> = [
            (matches.scan_limit, "scan_limit"),
            (matches.row_limit, "row_limit"),
            (token_limit, "token_limit"),
        ]
        .into_iter()
        .filter_map(|(cut, reason)| cut.then_some(reason))
        .collect();
        if !reasons.is_empty() {
            footer.push_str(&notice(&reasons, shown)?);
        }
        let cost = response::count_tokens(&footer);
        result.text.push_str(&footer);
        result.tokens = response::count_tokens(&result.text);
        if result.tokens <= budget.tokens && emitted_bytes(&result.text) <= response::BYTE_CAP {
            return Ok(result);
        }
        if pass == 0 && cost + 1 < budget.tokens {
            source_budget.tokens = budget.tokens - cost - 1;
            continue;
        }
        return Err(FoundryError::BudgetTooSmall {
            minimum_tokens: result.tokens.max(budget.tokens + 1),
        });
    }
    unreachable!()
}

/// `Some` when the shared read deadline passed or the request was cancelled:
/// never a successful delivery after either.
fn expired(deadline: Instant, ct: &CancellationToken) -> Option<FoundryError> {
    if ct.is_cancelled() {
        Some(FoundryError::Cancelled(None))
    } else if Instant::now() >= deadline {
        Some(FoundryError::DeadlineExceeded(None))
    } else {
        None
    }
}

impl FoundryMcp {
    fn read_governance(&self, args: &JsonObject) -> FResult<bool> {
        match args.get("no_governance") {
            None => Ok(self.state.experimental_task_context && !self.state.no_memory),
            Some(serde_json::Value::Bool(skip)) if self.state.experimental_task_context => {
                Ok(!skip && !self.state.no_memory)
            }
            Some(serde_json::Value::Bool(_)) => Err(FoundryError::UnsupportedMode(
                "linked decisions require --experimental-task-context".into(),
            )),
            Some(_) => Err(FoundryError::InvalidArgument(
                "no_governance must be boolean".into(),
            )),
        }
    }

    /// The shared delivery flow for `search`, `context` and `retrieve`: ONE
    /// atomic reservation against the connection-local allowance, ONE engine
    /// call under ONE read deadline with the effective budget as the core
    /// budget, packing through the MCP byte measure (tokens counted on the
    /// emitted text block, the 256 KiB cap on the serialized result), a final
    /// deadline and cancellation check, and settlement by the counted tokens.
    async fn deliver<T, F, P, R>(
        &self,
        ctx: &RequestContext<RoleServer>,
        tokens: u64,
        operation: (&'static str, bool),
        floor: R,
        run: F,
        pack: P,
    ) -> CallToolResult
    where
        F: FnOnce(&mut Vec<Option<Engine>>, &Control, usize) -> FResult<T> + Send + 'static,
        T: Send + 'static,
        P: Fn(&T, response::Budget, response::ByteMeasure) -> FResult<response::PackedText>
            + Send
            + 'static,
        R: FnOnce() -> usize,
    {
        let (what, _) = operation;
        let trace = self
            .state
            .trace_sink
            .as_ref()
            .map(|_| crate::retrieval_trace::RetrievalTrace::default());
        if let Some(trace) = &trace {
            trace.record(serde_json::json!({"stage":"request", "request_id":ctx.id,
                "session_id":Shared::session_key(ctx), "requested_tokens":tokens}));
        }
        let run_trace = trace.clone();
        let result = self
            .deliver_inner(
                ctx,
                tokens,
                operation,
                floor,
                move |engines, control, budget| {
                    let control = control
                        .bounded_by(control.deadline().expect("delivery deadline"))
                        .with_trace(run_trace);
                    run(engines, &control, budget)
                },
                pack,
            )
            .await;
        if let (Some(sink), Some(trace)) = (&self.state.trace_sink, trace) {
            // This is the server's result, not a client/provider receipt. A write
            // failure cannot change an already settled delivery allowance.
            if sink
                .save(
                    what,
                    &trace,
                    serde_json::to_value(&result).unwrap_or(serde_json::Value::Null),
                )
                .is_err()
            {
                eprintln!("retrieval_trace_unavailable: run is incomplete");
            }
        }
        result
    }

    #[allow(clippy::too_many_arguments)]
    async fn deliver_inner<T, F, P, R>(
        &self,
        ctx: &RequestContext<RoleServer>,
        tokens: u64,
        operation: (&'static str, bool),
        floor: R,
        run: F,
        pack: P,
    ) -> CallToolResult
    where
        F: FnOnce(&mut Vec<Option<Engine>>, &Control, usize) -> FResult<T> + Send + 'static,
        T: Send + 'static,
        P: Fn(&T, response::Budget, response::ByteMeasure) -> FResult<response::PackedText>
            + Send
            + 'static,
        R: FnOnce() -> usize,
    {
        let (what, governance) = operation;
        let deadline = Instant::now() + READ_DEADLINE;
        let session = Shared::session_key(ctx);
        let (effective, limiter) = match self.state.reserve_effective(&session, tokens) {
            Ok(reserved) => reserved,
            // No engine work is admitted, so the sufficient hint comes from
            // the outcome-free floor; it is valid under every limiter label.
            Err(refusal) => {
                let floor = floor();
                return error_result(
                    "budget_exhausted",
                    &format!(
                        "{what} cannot fit within 0 tokens (limited by {}); minimum {floor} tokens",
                        refusal.limited_by.label()
                    ),
                    false,
                );
            }
        };
        // Every path below settles this one reservation exactly once:
        // `refund` on each refusal (busy, engine error, packing failure,
        // deadline, cancellation), `charge` on the delivery.
        let refund = || self.state.refund(&session, effective);
        let budget = response::Budget {
            tokens: effective as usize,
            limited_by: limiter,
        };
        let admission = Self::admission_guard(ctx);
        let outcome = if governance {
            run_engine_op(
                &self.state,
                deadline,
                Some(ctx.ct.clone()),
                admission,
                move |engines, control| {
                    let value = run(engines, control, effective as usize)?;
                    let engine = engines[0].as_ref().expect("primary owner");
                    Ok(governed_read(engine, control, budget, |b| {
                        pack(&value, b, &emitted_bytes)
                    }))
                },
            )
            .await
        } else {
            run_engine_op(
                &self.state,
                deadline,
                Some(ctx.ct.clone()),
                admission,
                move |engines, control| run(engines, control, effective as usize),
            )
            .await
            .map(|value| pack(&value, budget, &emitted_bytes))
        };
        let outcome = match outcome {
            Ok(outcome) => outcome,
            Err(error) => {
                refund();
                return foundry_error_result(&error);
            }
        };
        match outcome {
            Ok(packed) => {
                if let Some(error) = expired(deadline, &ctx.ct) {
                    refund();
                    return foundry_error_result(&error);
                }
                self.state.charge(&session, effective, packed.tokens as u64);
                text_result(packed.text)
            }
            Err(FoundryError::BudgetTooSmall { minimum_tokens }) => {
                refund();
                // The core's hint is sufficient under every limiter label.
                // When the session allowance (not the request or the
                // configured ceiling) is the bound that cannot fit even the
                // header, the refusal is allowance exhaustion.
                let code = if limiter == BudgetLimiter::Session {
                    "budget_exhausted"
                } else {
                    "budget_too_small"
                };
                error_result(
                    code,
                    &format!(
                        "{what} cannot fit within {effective} tokens (limited by {}); minimum {minimum_tokens} tokens",
                        limiter.label()
                    ),
                    false,
                )
            }
            Err(error) => {
                refund();
                foundry_error_result(&error)
            }
        }
    }

    /// The meta index of the root a handle's `ws16` names, or the bounded
    /// refusal: unknown `ws16` is `wrong_workspace`; a known root without an
    /// open engine (busy, missing, corrupt, wrong workspace) cannot serve
    /// reads and is `root_unavailable`.
    fn root_of_handle(&self, ws16: &str) -> Result<usize, CallToolResult> {
        match self
            .state
            .meta
            .iter()
            .position(|meta| meta.workspace_id.starts_with(ws16))
        {
            Some(index) if self.state.meta[index].coverage.serves_reads() => Ok(index),
            Some(index) => Err(error_result(
                "root_unavailable",
                &format!(
                    "root `{}` cannot serve reads: {}",
                    self.state.meta[index].alias,
                    self.state.meta[index].coverage.as_str()
                ),
                false,
            )),
            None => Err(error_result(
                "wrong_workspace",
                "handle names no admitted root",
                false,
            )),
        }
    }

    /// The root indices a response's header lists (007): every admitted root
    /// without a `roots` selection — so unavailable references stay visible —
    /// or the selected roots with one.
    fn listed_roots(&self, selected: Option<&[String]>, selection: &[usize]) -> Vec<usize> {
        match selected {
            None => (0..self.state.meta.len()).collect(),
            Some(_) => selection.to_vec(),
        }
    }

    /// The aliases and labels of every admitted root, for the multi-root
    /// refusal floor.
    fn meta_labels(meta: &[RootMeta]) -> Vec<(String, String)> {
        meta.iter()
            .map(|meta| (meta.alias.clone(), meta.label.clone()))
            .collect()
    }

    /// 007 combined search: the selected serving roots run sequentially
    /// inside the one read deadline, their batches merge on the candidate
    async fn search_roots(
        &self,
        ctx: &RequestContext<RoleServer>,
        tokens: u64,
        query: String,
        path: Option<String>,
        limit: usize,
        selected: Option<Vec<String>>,
    ) -> CallToolResult {
        let selection = match self.state.resolve_roots(selected.as_deref()) {
            Ok(selection) => selection,
            Err(e) => return foundry_error_result(&e),
        };
        let serving: Vec<usize> = selection
            .iter()
            .copied()
            .filter(|&index| self.state.meta[index].coverage.serves_search())
            .collect();
        if serving.is_empty() {
            // The refusal names every root the response would have listed:
            // all admitted roots when `roots` was omitted, the selected ones
            // otherwise (007 § Combined search and context).
            return self
                .state
                .unavailable_error(&self.listed_roots(selected.as_deref(), &selection));
        }
        let listed = self.listed_roots(selected.as_deref(), &selection);
        let meta = Arc::clone(&self.state.meta);
        let run_meta = Arc::clone(&meta);
        let pack_meta = Arc::clone(&meta);
        let semantic = self.state.semantic.clone();
        let behavior = self.state.experimental_behavior_context;
        self.deliver(
            ctx,
            tokens,
            ("search", false),
            move || response::refusal_floor_roots("search", None, &Self::meta_labels(&meta)),
            move |engines, control, _budget| {
                let engines = &*engines;
                let (batches, facts) = collect_root_batches(
                    engines,
                    control,
                    &run_meta,
                    &serving,
                    &query,
                    path.as_deref(),
                    |engine, control, anchors| {
                        let is_primary = std::ptr::eq(
                            engine,
                            engines[0].as_ref().expect("the primary engine is open"),
                        );
                        if is_primary && semantic_on(&semantic) {
                            search_primary(
                                &semantic,
                                engine,
                                &query,
                                path.as_deref(),
                                limit,
                                control,
                                Some(anchors),
                                behavior,
                            )
                        } else {
                            engine.search_candidates_for_search(
                                &query,
                                path.as_deref(),
                                limit,
                                control,
                                Some(anchors),
                                behavior,
                            )
                        }
                    },
                )?;
                Ok(MultiOutcome {
                    served: roots::merge_search(&batches, limit),
                    root_facts: facts,
                })
            },
            move |outcome: &MultiOutcome<crate::store::SearchOutcome>,
                  budget: response::Budget,
                  boundary: response::ByteMeasure| {
                let headers = root_headers(&pack_meta, &listed, &outcome.root_facts);
                response::pack_search_roots(&outcome.served, &headers, budget, boundary)
            },
        )
        .await
    }

    /// 007 combined context: same flow as [`Self::search_roots`] over
    /// `context_candidates`; graph items keep their seed root's alias and
    /// identity, freshness and graph evidence stay inside each root.
    #[allow(clippy::too_many_arguments)]
    async fn context_roots(
        &self,
        ctx: &RequestContext<RoleServer>,
        tokens: u64,
        query: String,
        strategy: Strategy,
        selected: Option<Vec<String>>,
        include_memory: bool,
        task: Option<(String, u64)>,
        include_briefs: bool,
        compose_evidence: bool,
        compact_evidence: bool,
        boundary_config: Option<String>,
        governance: bool,
    ) -> CallToolResult {
        let selection = match self.state.resolve_roots(selected.as_deref()) {
            Ok(selection) => selection,
            Err(e) => return foundry_error_result(&e),
        };
        let serving: Vec<usize> = selection
            .iter()
            .copied()
            .filter(|&index| self.state.meta[index].coverage.serves_search())
            .collect();
        if (task.is_some() || include_briefs) && !serving.contains(&0) {
            return error_result(
                "unsupported_mode",
                "task/derived context requires the primary root to be selected and serving",
                false,
            );
        }
        if serving.is_empty() {
            // The refusal names every root the response would have listed:
            // all admitted roots when `roots` was omitted, the selected ones
            // otherwise (007 § Combined search and context).
            return self
                .state
                .unavailable_error(&self.listed_roots(selected.as_deref(), &selection));
        }
        let listed = self.listed_roots(selected.as_deref(), &selection);
        let meta = Arc::clone(&self.state.meta);
        let run_meta = Arc::clone(&meta);
        let pack_meta = Arc::clone(&meta);
        let task_requested = task.is_some();
        let semantic = self.state.semantic.clone();
        let policy = Arc::clone(&self.state.policy);
        let experimental_behavior = self.state.experimental_behavior_context;
        self.deliver(
            ctx,
            tokens,
            ("context", governance),
            move || {
                if task_requested {
                    response::MAX_BUDGET_TOKENS
                } else {
                    response::refusal_floor_roots("context", None, &Self::meta_labels(&meta))
                }
            },
            move |engines, control, _budget| {
                // 008: memory lives only in the primary store, and only when
                // the primary is selected AND serving. The primary's memory
                // validates inside its own final read (context_candidates_
                // memory); any memory trouble degrades to no lines — a
                // multi-root response never fails because of memory.
                let primary_memory = include_memory && serving.contains(&0);
                let mut hits: Vec<memory::MemoryHit> = Vec::new();
                let hits_ref = &mut hits;
                let mut task_view = None;
                let mut briefs = Vec::new();
                let mut evidence_plans = Vec::new();
                let task_entries = if compose_evidence {
                    use redb::ReadableDatabase;
                    let primary = engines[0].as_ref().expect("primary store");
                    let (id, revision) = task.as_ref().expect("validated composition task");
                    primary.task_entries_in(
                        &primary.db.begin_read()?,
                        crate::task_context::Scope {
                            workspace_id: &run_meta[0].workspace_id,
                            task_id: id,
                            expected_revision: *revision,
                        },
                    )?
                } else {
                    Vec::new()
                };
                let engines = &*engines;
                // 005 T004: the first serving root's resolved doors request
                // (a policy may have made it) governs every later root, so
                // the root holding the merged first anchor's definition builds
                // its doors; the policy is consulted once.
                let mut decided: Option<Strategy> = None;
                let (batches, facts) = collect_root_batches(
                    engines,
                    control,
                    &run_meta,
                    &serving,
                    &query,
                    None,
                    |engine, control, anchors| {
                        let strategy = decided.unwrap_or(strategy);
                        let is_primary = std::ptr::eq(
                            engine,
                            engines[0].as_ref().expect("the primary engine is open"),
                        );
                        let task_scope =
                            task.as_ref().filter(|_| is_primary).map(|(id, revision)| {
                                crate::task_context::Scope {
                                    workspace_id: &run_meta[0].workspace_id,
                                    task_id: id,
                                    expected_revision: *revision,
                                }
                            });
                        // 009 T002: semantic evidence belongs to the PRIMARY
                        // root's store only (the merged header says so); so
                        // does 013 T003 routing, whose state the primary
                        // store composes.
                        let routed = policy.routes().then_some(&*policy);
                        let options = crate::store::ContextOptions {
                            task: task_scope,
                            compose_evidence,
                            compact_evidence,
                            boundary_config: boundary_config.as_deref().filter(|_| is_primary),
                            memory: primary_memory && is_primary,
                            briefs: include_briefs && is_primary,
                            policy: routed.filter(|_| is_primary),
                            anchors: Some(anchors),
                            experimental_behavior,
                            #[cfg(feature = "semantic")]
                            dense: None,
                        };
                        let mut combined = if is_primary
                            && (semantic_on(&semantic) || routed.is_some())
                        {
                            context_primary_with_options(
                                &semantic, engine, &query, strategy, control, options,
                            )?
                        } else if compose_evidence && !is_primary {
                            engine.compose_evidence_for_entries(
                                &query,
                                strategy,
                                control,
                                &options,
                                &task_entries,
                            )?
                        } else {
                            engine.context_candidates_with(&query, strategy, control, &options)?
                        };
                        if is_primary {
                            *hits_ref = combined.hits;
                            task_view = combined.task_view;
                            briefs = combined.briefs;
                        }
                        if let Some(plan) = combined.evidence.take() {
                            evidence_plans.push(plan);
                        }
                        let batch = combined.batch;
                        decided.get_or_insert(if batch.doors.is_some() {
                            Strategy::Graph
                        } else {
                            Strategy::Search
                        });
                        Ok(batch)
                    },
                )?;
                let batch = roots::merge_context(&batches);
                let evidence = compose_evidence
                    .then(|| crate::task_evidence::Plan::merge(evidence_plans, &batches, &batch));
                Ok(MultiOutcome {
                    served: memory::MemoryContext {
                        evidence,
                        batch,
                        hits,
                        task_view,
                        briefs,
                    },
                    root_facts: facts,
                })
            },
            move |outcome: &MultiOutcome<memory::MemoryContext>,
                  budget: response::Budget,
                  boundary: response::ByteMeasure| {
                let headers = root_headers(&pack_meta, &listed, &outcome.root_facts);
                response::pack_enriched_context(&outcome.served, Some(&headers), budget, boundary)
            },
        )
        .await
    }

    /// 007 retrieve routed by the handle's root; the header lists every
    /// admitted root's live revision or coverage.
    async fn retrieve_roots(
        &self,
        ctx: &RequestContext<RoleServer>,
        tokens: u64,
        lines: Option<String>,
        parsed: HandleRef,
        root: usize,
        governance: bool,
    ) -> CallToolResult {
        let handle = parsed.to_string();
        let meta = Arc::clone(&self.state.meta);
        let floor_meta = Arc::clone(&meta);
        let pack_meta = Arc::clone(&meta);
        self.deliver(
            ctx,
            tokens,
            ("retrieve", governance),
            move || {
                response::refusal_floor_roots(
                    "retrieve",
                    Some(&parsed),
                    &Self::meta_labels(&floor_meta),
                )
            },
            move |engines, _control, budget| {
                let outcome = engines[root]
                    .as_ref()
                    .expect("a read-serving root holds an engine")
                    .retrieve(&handle, lines.as_deref(), budget)?;
                Ok(MultiOutcome {
                    served: outcome,
                    root_facts: root_facts(engines)?,
                })
            },
            move |outcome: &MultiOutcome<crate::store::RetrieveOutcome>,
                  budget: response::Budget,
                  boundary: response::ByteMeasure| {
                let listed: Vec<usize> = (0..pack_meta.len()).collect();
                let headers = root_headers(&pack_meta, &listed, &outcome.root_facts);
                response::pack_retrieve_roots(&outcome.served, &headers, budget, boundary)
            },
        )
        .await
    }

    /// 007 `view:"outline"` retrieve routed by the handle's root.
    async fn retrieve_outline_roots(
        &self,
        ctx: &RequestContext<RoleServer>,
        tokens: u64,
        handle: String,
        lines: Option<String>,
        root: usize,
    ) -> CallToolResult {
        let meta = Arc::clone(&self.state.meta);
        let pack_meta = Arc::clone(&meta);
        self.deliver(
            ctx,
            tokens,
            ("retrieve", false),
            response::outline_refusal_floor,
            move |engines, _control, budget| {
                let outcome = engines[root]
                    .as_ref()
                    .expect("a read-serving root holds an engine")
                    .retrieve_outline(&handle, lines.as_deref(), budget)?;
                Ok(MultiOutcome {
                    served: outcome,
                    root_facts: root_facts(engines)?,
                })
            },
            move |outcome: &MultiOutcome<crate::store::OutlineOutcome>,
                  budget: response::Budget,
                  boundary: response::ByteMeasure| {
                let listed: Vec<usize> = (0..pack_meta.len()).collect();
                let headers = root_headers(&pack_meta, &listed, &outcome.root_facts);
                response::pack_retrieve_outline_roots(&outcome.served, &headers, budget, boundary)
            },
        )
        .await
    }

    /// 005 `references` on a multi-root owner (007): the request runs in the
    /// selected root (the handle's root, or the primary for a symbol seed)
    /// and the header lists every admitted root's own live revision or
    /// coverage, exactly as `retrieve` does - with one reservation and one
    /// charge.
    async fn references_roots(
        &self,
        ctx: &RequestContext<RoleServer>,
        tokens: u64,
        request: ReferencesRequest,
        root: usize,
    ) -> CallToolResult {
        let pack_meta = Arc::clone(&self.state.meta);
        self.deliver(
            ctx,
            tokens,
            ("references", false),
            response::references_refusal_floor,
            move |engines, _control, _budget| {
                let outcome = engines[root]
                    .as_ref()
                    .expect("a read-serving root holds an engine")
                    .references(&request)?;
                Ok(MultiOutcome {
                    served: outcome,
                    root_facts: root_facts(engines)?,
                })
            },
            move |outcome: &MultiOutcome<crate::graph::ReferencesOutcome>,
                  budget: response::Budget,
                  boundary: response::ByteMeasure| {
                let listed: Vec<usize> = (0..pack_meta.len()).collect();
                let headers = root_headers(&pack_meta, &listed, &outcome.root_facts);
                response::pack_references_roots(&outcome.served, &headers, budget, boundary)
            },
        )
        .await
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for FoundryMcp {
    /// Foreground work bounds document batches. Status observation uses the
    /// ordinary request slot but does not renew the 60-second batch throttle.
    async fn call_tool(
        &self,
        request: rmcp::model::CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<rmcp::model::CallToolResponse, ErrorData> {
        #[cfg(feature = "semantic")]
        if request.name != "status" {
            self.state.preparation.foreground();
        }
        if request.name != "status"
            && let Some(knowledge) = &self.state.knowledge
        {
            knowledge.foreground();
        }
        let tcc = rmcp::handler::server::tool::ToolCallContext::new(self, request, context);
        self.tool_router.call(tcc).await
    }

    fn get_info(&self) -> ServerConfig {
        // A small catalog names only its own tools; the notebook guidance
        // goes with the notebook tool.
        let notebook = self.state.experimental_task_context
            && self
                .state
                .tools
                .as_ref()
                .is_none_or(|tools| tools.iter().any(|tool| tool == "task_context"));
        let base = match &self.state.tools {
            Some(tools) => small_catalog_instructions(tools),
            None => INIT_INSTRUCTIONS.to_owned(),
        };
        let instructions = crate::bootstrap::task_aware_instructions(
            base,
            notebook && !self.state.memory_read_only,
        );
        let instructions = if self.state.memory_read_only && notebook {
            format!(
                "{instructions} For work on a native artifact, read the artifact's own instructions (README or schema) and referenced records first. Use its supported actions and workspace terms for the affected objects and destination to express the operator's intent. For a new action, the first notebook call is workspace find_decisions: use workspace_id from status and omit task_id. Verify the current rules there and read relevant receipts in parallel. Local notes alone cannot establish authority. On resume or after compaction, reuse the workspace_id, task_id and copy ids to reopen the current notebook. List or search only when resuming unidentified work. When applying a corrected plan, even on a bare ‘continue’, render the current notebook and refresh relevant signed receipts in parallel with grouped archive_status in that turn before the first write. Check the correction against the returned rule and use only action values the artifact accepts. If the decision is unavailable, say what you could not verify. For an open or conflicting rule, quote it, cite the guard and ask the operator."
            )
        } else {
            instructions
        };
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_instructions(instructions)
    }

    /// Pin both transports to the session-bearing protocol shape through
    /// 2025-11-25; the stateless session-less 2026-07-28 shape is refused
    /// (session caps, connection-local allowances and DELETE-based
    /// cancellation all depend on sessions).
    fn supported_protocol_versions(&self) -> std::borrow::Cow<'static, [ProtocolVersion]> {
        std::borrow::Cow::Borrowed(ProtocolVersion::known_up_to(&ProtocolVersion::V_2025_11_25))
    }
}
