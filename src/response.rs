//! One renderer per boundary for the context-v2 text wire, shared by CLI and
//! MCP. The text is identical at both boundaries — CLI stdout and the MCP
//! result's single text block — and is exactly what is counted, with the
//! locked `o200k_base` tokenizer and no character-per-token fallback; nothing
//! is appended after counting. Each boundary supplies the measure of the
//! bytes it emits for a text, so the 256 KiB cap applies to what it emits.
use crate::error::{FResult, FoundryError};
use crate::graph::ReferencesOutcome;
use crate::store::{
    ANCHOR_LIST, CandidateBatch, DoorGroup, DoorState, HandleRef, OutlineOutcome, RankedItem,
    RenderedForm, RetrieveOutcome, SearchOutcome, SourceHandle,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt::Write as _;

pub const TOKENIZER: &str = "o200k_base";
pub const BYTE_CAP: usize = 256 * 1024;
/// The largest token budget any request may name.
pub const MAX_BUDGET_TOKENS: usize = 32_768;
const RETRIEVE_PREFIX_CAP: usize = 128 * 1024;

/// Maps compact error JSON text to the exact bytes the boundary emits.
pub type FinalRender<'a> = &'a dyn Fn(&str) -> String;

/// The bytes a boundary emits for one success text: the text itself on CLI
/// stdout, the serialized `CallToolResult` carrying it on MCP.
pub type ByteMeasure<'a> = &'a dyn Fn(&str) -> usize;

/// The CLI boundary's measure: stdout is exactly the text.
pub fn stdout_bytes(text: &str) -> usize {
    text.len()
}

/// Freshness metadata every successful context/retrieve response carries.
#[derive(Clone, Debug, Serialize)]
pub struct Freshness {
    pub workspace_id: String,
    pub source_revision: u64,
    pub scan_state: String,
    pub pending_sources: u64,
    pub indexed_snapshot: String,
}

/// A packed v2 result: `text` is exactly what the boundary carries (CLI
/// stdout, or the MCP text block) and `tokens` is its exact count.
#[derive(Debug)]
pub struct PackedText {
    /// Exact source bytes selected by the packer; never inferred from rendered text.
    pub(crate) source_spans: Vec<SourceHandle>,
    pub text: String,
    pub tokens: usize,
    pub omitted: usize,
    pub truncated: bool,
}

/// Count with `encode_ordinary` from the locked o200k tokenizer.
pub fn count_tokens(text: &str) -> usize {
    tiktoken_rs::o200k_base_singleton()
        .encode_ordinary(text)
        .len()
}

/// The one serializer for bounded JSON reports and errors.
pub fn compact_json(value: &Value) -> String {
    serde_json::to_string(value).unwrap_or_default()
}

/// The words that request doors under `auto` (context-v2 § Doors).
const DOOR_WORDS: [&str; 22] = [
    "callers",
    "caller",
    "calls",
    "called",
    "invokes",
    "invoked",
    "invokers",
    "uses",
    "used",
    "usage",
    "usages",
    "references",
    "reference",
    "referenced",
    "dependents",
    "depends",
    "dependency",
    "dependencies",
    "impact",
    "affects",
    "break",
    "breaks",
];

/// The context retrieval strategy: `auto` routes (deterministically, or by
/// the selected 013 policy), `search` and `graph` are explicit.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Strategy {
    Auto,
    Search,
    Graph,
}

impl std::fmt::Display for Strategy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Strategy::Auto => "auto",
            Strategy::Search => "search",
            Strategy::Graph => "graph",
        })
    }
}

/// Deterministic auto routing: ASCII-lowercase the query, tokenize maximal
/// runs of ASCII letters, digits or `_`; any whole token among the doors
/// request words selects graph, which builds doors (context-v2 § Doors).
/// Substring matches such as `preferences` or `calls_tracker` do not.
pub fn strategy_for_query(query: &str) -> Strategy {
    let lowered = query.to_ascii_lowercase();
    let mut token = String::new();
    let mut graph = false;
    let flush = |token: &mut String, graph: &mut bool| {
        if DOOR_WORDS.contains(&token.as_str()) {
            *graph = true;
        }
        token.clear();
    };
    for ch in lowered.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            token.push(ch);
        } else {
            flush(&mut token, &mut graph);
        }
    }
    flush(&mut token, &mut graph);
    if graph {
        Strategy::Graph
    } else {
        Strategy::Search
    }
}

/// Smallest budget whose final rendering fits. The rendered budget field
/// itself contains the budget's digits, so iterate to a fixed point: the
/// returned value `b` satisfies `tokens(render(b)) <= b`.
fn sufficient_budget(requested: usize, tokens_at: &dyn Fn(usize) -> usize) -> usize {
    let mut budget = requested;
    for _ in 0..8 {
        let needed = tokens_at(budget);
        if needed <= budget {
            return budget;
        }
        budget = needed;
    }
    budget
}

/// The retrieve prefix trial lengths: at most 128 KiB of `span` ending on a
/// UTF-8 boundary, then halved (retreating to a boundary) down to the first
/// complete codepoint, at most 19 nonempty trials. An empty span has the
/// single trial 0. Shared by every retrieve renderer.
fn prefix_lengths(span: &str) -> Vec<usize> {
    let first = span.chars().next().map_or(0, char::len_utf8);
    let mut lengths: Vec<usize> = Vec::new();
    if span.is_empty() {
        lengths.push(0);
    } else {
        let mut length = span.len().min(RETRIEVE_PREFIX_CAP);
        while !span.is_char_boundary(length) {
            length -= 1;
        }
        lengths.push(length);
        while length > first {
            length = (length / 2).max(first);
            while !span.is_char_boundary(length) {
                length -= 1;
            }
            length = length.max(first);
            if lengths.last() == Some(&length) {
                break;
            }
            lengths.push(length);
        }
    }
    debug_assert!(lengths.len() <= 19);
    lengths
}

// ---------------------------------------------------------------------------
// context-v2 text wire (001 T004).

/// The bound that produced the effective budget: the header's `budget:` suffix
/// and the refusal label of the adapter economics contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BudgetLimiter {
    /// The request itself, and the CLI; ties report the request.
    Request,
    /// The configured `max_context_tokens` ceiling.
    Ceiling,
    /// The remaining session allowance.
    Session,
}

impl BudgetLimiter {
    pub const ALL: [Self; 3] = [Self::Request, Self::Ceiling, Self::Session];

    /// The refusal vocabulary: `request`, `context_ceiling`, `session_allowance`.
    pub fn label(self) -> &'static str {
        match self {
            Self::Request => "request",
            Self::Ceiling => "context_ceiling",
            Self::Session => "session_allowance",
        }
    }
}

/// The effective token budget of one v2 response and the bound that set it.
#[derive(Clone, Copy, Debug)]
pub struct Budget {
    pub tokens: usize,
    pub limited_by: BudgetLimiter,
}

impl Budget {
    /// A budget set by the request (the CLI, or an unconstrained MCP call).
    pub fn request(tokens: usize) -> Self {
        Self {
            tokens,
            limited_by: BudgetLimiter::Request,
        }
    }
}
/// One admitted root's header segment (007 § Response header and status):
/// `alias(label) r<rev>` plus ` scan:<state>`/` pending:<n>` when not at
/// their default, or `alias(label) <coverage>` for a root that cannot serve.
#[derive(Clone, Debug)]
pub struct RootHeader {
    pub alias: String,
    pub label: String,
    /// `(source revision, scan state, pending sources)` of that root's own
    /// final read; `None` when the root cannot serve.
    pub serving: Option<(u64, String, u64)>,
    /// The coverage word of a root that cannot serve.
    pub coverage: Option<String>,
}

impl RootHeader {
    fn render(&self) -> String {
        match &self.serving {
            Some((revision, scan_state, pending)) => {
                let mut segment = format!(
                    "{}({}) r{revision}",
                    single_line(&self.alias),
                    single_line(&self.label)
                );
                if scan_state != "complete" {
                    segment.push_str(&format!(" scan:{}", single_line(scan_state)));
                }
                if *pending > 0 {
                    segment.push_str(&format!(" pending:{pending}"));
                }
                segment
            }
            None => format!(
                "{}({}) {}",
                single_line(&self.alias),
                single_line(&self.label),
                self.coverage.as_deref().unwrap_or("unavailable")
            ),
        }
    }
}

/// The header segments every v2 header opens with (context-v2 § Header line),
/// joined by ` · `: `foundry <op>`, the single-root `r<rev>` plus `scan:` and
/// `pending:` when not at their default (or, with `roots`, each root's own
/// segment), then `budget:<n>` with its limiter suffix.
fn header_prefix(
    op: &str,
    roots: Option<&[RootHeader]>,
    revision: u64,
    scan_state: &str,
    pending: u64,
    budget: usize,
    limited_by: BudgetLimiter,
) -> String {
    let mut line = format!("foundry {op}");
    match roots {
        None => {
            let _ = write!(line, " · r{revision}");
            if scan_state != "complete" {
                let _ = write!(line, " · scan:{}", single_line(scan_state));
            }
            if pending > 0 {
                let _ = write!(line, " · pending:{pending}");
            }
        }
        Some(roots) => {
            for root in roots {
                line.push_str(" · ");
                line.push_str(&root.render());
            }
        }
    }
    let _ = write!(line, " · budget:{budget}");
    line.push_str(match limited_by {
        BudgetLimiter::Request => "",
        BudgetLimiter::Ceiling => "(ceiling)",
        BudgetLimiter::Session => "(session)",
    });
    line
}

/// Header facts that do not depend on packing; `line` adds the budget and counts.
struct HeaderV2<'a> {
    /// Mandatory experimental task-view line, counted in every packing trial.
    task_view: Option<&'a str>,
    op: &'static str,
    /// The per-root segments of a multi-root owner (007). When present they
    /// replace the single-root `r<rev>`/`scan:`/`pending:` segments; each
    /// root carries its own.
    roots: Option<&'a [RootHeader]>,
    revision: u64,
    scan_state: &'a str,
    pending: u64,
    /// Search and context render `shown:`/`omitted:`; retrieve does not.
    lists: bool,
    /// Hits skipped by the per-file cap (search and context).
    capped: u64,
    stale: u64,
    candidates_full: bool,
    /// The 009 T002 semantic word: `ready`, `partial` or
    /// `fallback:<reason>`; `None` keeps the baseline header byte-for-byte.
    semantic: Option<&'a str>,
    /// The 013 T003 route word: `policy` or `fallback:<reason>`, present
    /// only when a configured policy routed an `auto` context; `None` keeps
    /// the baseline header byte-for-byte.
    route: Option<&'a str>,
    /// `defs:<n>`: an anchored context with an ambiguous anchor, the largest
    /// definition count among its ambiguous anchors (context-v2 § Anchored
    /// context); `None` keeps the header unchanged.
    defs: Option<u64>,
    /// `doors:<state>`: a context that requested doors (context-v2 § Doors);
    /// `None` keeps the header unchanged.
    doors: Option<&'static str>,
    /// The bare `anchored` segment, last: a context packed as the anchored
    /// selection; `false` keeps the header unchanged.
    anchored: bool,
}

impl HeaderV2<'_> {
    fn check_task_capacity(
        &self,
        omitted: usize,
        limited_by: BudgetLimiter,
        boundary: ByteMeasure,
    ) -> FResult<()> {
        if self.task_view.is_some() {
            let minimum = self.line(MAX_BUDGET_TOKENS, limited_by, 0, omitted);
            if boundary(&minimum) > BYTE_CAP || count_tokens(&minimum) > MAX_BUDGET_TOKENS {
                return Err(FoundryError::UnsupportedMode("selected task view and context header exceed delivery capacity; explicitly fold or deselect entries".into()));
            }
        }
        Ok(())
    }

    /// [`header_prefix`], then the remaining segments in contract order, each
    /// after ` · `; optional segments appear only when not at their default.
    fn line(
        &self,
        budget: usize,
        limited_by: BudgetLimiter,
        shown: usize,
        omitted: usize,
    ) -> String {
        let mut line = header_prefix(
            self.op,
            self.roots,
            self.revision,
            self.scan_state,
            self.pending,
            budget,
            limited_by,
        );
        if self.lists {
            let _ = write!(line, " · shown:{shown}");
            if omitted > 0 {
                let _ = write!(line, " · omitted:{omitted}");
            }
        }
        if self.capped > 0 {
            let _ = write!(line, " · capped:{}", self.capped);
        }
        if self.stale > 0 {
            let _ = write!(line, " · stale:{}", self.stale);
        }
        if self.candidates_full {
            line.push_str(" · candidates:full");
        }
        if let Some(semantic) = self.semantic {
            let _ = write!(line, " · semantic:{}", single_line(semantic));
        }
        if let Some(route) = self.route {
            let _ = write!(line, " · route:{}", single_line(route));
        }
        if let Some(defs) = self.defs {
            let _ = write!(line, " · defs:{defs}");
        }
        if let Some(doors) = self.doors {
            let _ = write!(line, " · doors:{doors}");
        }
        if self.anchored {
            line.push_str(" · anchored");
        }
        line.push('\n');
        if let Some(task) = self.task_view {
            line.push_str(task);
        }
        line
    }
}

/// Single-line fields (labels, graph text, excerpts): every control character
/// except TAB becomes `?`, so indexed text cannot forge a header, item or fence.
pub(crate) fn single_line(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_ascii_control() && c != '\t' {
                '?'
            } else {
                c
            }
        })
        .collect()
}

/// A fenced body: backticks of length max(3, 1 + the longest backtick run that
/// begins a body line after at most three spaces), the language tag as info
/// string, the exact body bytes, one framing LF when the body does not end
/// with LF, then the closing fence.
fn fenced(body: &str, lang: Option<&str>) -> String {
    let longest = body
        .split('\n')
        .map(|line| {
            let indent = line.bytes().take(3).take_while(|&b| b == b' ').count();
            line[indent..].bytes().take_while(|&b| b == b'`').count()
        })
        .max()
        .unwrap_or(0);
    let fence = "`".repeat((longest + 1).max(3));
    let mut out = String::with_capacity(body.len() + 2 * fence.len() + 16);
    out.push_str(&fence);
    out.push_str(lang.unwrap_or(""));
    out.push('\n');
    out.push_str(body);
    if !body.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&fence);
    out.push('\n');
    out
}

/// First and last 1-based lines a range touches (the line of `start` and the
/// line of `end - 1`); an empty range touches none.
fn touched_lines(start_line: u64, body: &str) -> Option<(u64, u64)> {
    let last = body.len().checked_sub(1)?;
    let newlines = body.as_bytes()[..last]
        .iter()
        .filter(|&&b| b == b'\n')
        .count() as u64;
    Some((start_line, start_line + newlines))
}

/// `<handle>[ L<a>-<b>][ <label>][ <tag>]` then the fenced body.
fn item_text(
    handle: &str,
    lines: Option<(u64, u64)>,
    label: &str,
    tag: Option<&str>,
    lang: Option<&str>,
    body: &str,
) -> String {
    let mut item = item_line(handle, lines, label, tag);
    item.push_str(&fenced(body, lang));
    item
}

/// An item line, `<handle>[ L<a>-<b>][ <label>][ <tag>]` and LF.
fn item_line(handle: &str, lines: Option<(u64, u64)>, label: &str, tag: Option<&str>) -> String {
    let mut item = handle.to_owned();
    if let Some((first, last)) = lines {
        item.push_str(&format!(" L{first}-{last}"));
    }
    if !label.is_empty() {
        item.push(' ');
        item.push_str(&single_line(label));
    }
    if let Some(tag) = tag {
        item.push(' ');
        item.push_str(tag);
    }
    item.push('\n');
    item
}

/// A retrieve item: `<handle>[ L<a>-<b>]` then the fenced verbatim body.
fn source_item(handle: &str, start_line: u64, path: &str, body: &str) -> String {
    let lang = crate::syntax::Lang::from_path(path).map(crate::syntax::Lang::tag);
    item_text(
        handle,
        touched_lines(start_line, body),
        "",
        None,
        lang,
        body,
    )
}

/// The selection tag of a unit dense retrieval placed (009 T004): it sits
/// right after `L<a>-<b>`, before the optional label (context-v2 § Evidence
/// items), so a source-derived label ending in it stays label text.
const SEMANTIC_TAG: &str = "[semantic]";

/// One form of a ranked item, rendered; empty when it cannot render (a
/// source form without a handle).
fn rendered_form(item: &RankedItem, form: &RenderedForm) -> String {
    let handle = item.handle.as_ref();
    let lines = handle
        .filter(|handle| handle.start < handle.end)
        .map(|_| (item.start_line, item.end_line));
    let lang = item.lang.as_deref();
    let label: std::borrow::Cow<'_, str> = match &item.semantic {
        None => std::borrow::Cow::Borrowed(&item.label),
        Some(_) if item.label.is_empty() => std::borrow::Cow::Borrowed(SEMANTIC_TAG),
        Some(_) => std::borrow::Cow::Owned(format!("{SEMANTIC_TAG} {}", item.label)),
    };
    let source = |tag: Option<&str>, body: &str| {
        handle.map_or_else(String::new, |handle| {
            item_text(&handle.to_v2(), lines, &label, tag, lang, body)
        })
    };
    match form {
        RenderedForm::Verbatim(body) => source(None, body),
        RenderedForm::Excerpt {
            start,
            start_line,
            body,
        } => handle.map_or_else(String::new, |handle| {
            let handle = SourceHandle {
                start: *start,
                end: *start + body.len() as u64,
                ..handle.clone()
            };
            item_text(
                &handle.to_v2(),
                touched_lines(*start_line, body),
                &label,
                None,
                lang,
                body,
            )
        }),
        RenderedForm::Signature(body) => source(Some("[signature]"), body),
        RenderedForm::Outline(body) | RenderedForm::OutlineMin(body) => {
            source(Some("[outline]"), body)
        }
        RenderedForm::Address => handle.map_or_else(String::new, |handle| {
            item_line(&handle.to_v2(), lines, &label, Some("[address]"))
        }),
    }
}

/// Every form of a ranked item, rendered in ladder order.
fn ranked_forms(item: &RankedItem) -> Vec<String> {
    item.forms
        .iter()
        .map(|form| rendered_form(item, form))
        .filter(|rendered| !rendered.is_empty())
        .collect()
}

/// Only delivered source bytes establish coverage. Signatures, addresses and
/// outlines cannot cover a body, even when they name its whole-file handle.
fn form_source(item: &RankedItem, form: usize) -> Option<SourceHandle> {
    let handle = item.handle.as_ref()?;
    match item.forms.get(form)? {
        RenderedForm::Verbatim(_) => Some(handle.clone()),
        RenderedForm::Excerpt { start, body, .. } => Some(SourceHandle {
            start: *start,
            end: *start + body.len() as u64,
            ..handle.clone()
        }),
        _ => None,
    }
}

fn source_covers(delivered: &SourceHandle, required: &SourceHandle) -> bool {
    delivered.workspace_id == required.workspace_id
        && delivered.path == required.path
        && delivered.sha256 == required.sha256
        && delivered.start <= required.start
        && delivered.end >= required.end
}

/// The fixed point of the most expensive limiter label's rendering: a budget
/// sufficient under every label.
fn sufficient_under_every_label(
    requested: usize,
    render: &dyn Fn(usize, BudgetLimiter) -> String,
) -> usize {
    let worst = |budget: usize| {
        BudgetLimiter::ALL
            .iter()
            .map(|&limiter| count_tokens(&render(budget, limiter)))
            .max()
            .unwrap_or(0)
    };
    sufficient_budget(requested, &worst)
}

/// `budget_too_small` with a hint sufficient under every limiter label.
fn too_small(requested: usize, render: &dyn Fn(usize, BudgetLimiter) -> String) -> FoundryError {
    FoundryError::BudgetTooSmall {
        minimum_tokens: sufficient_under_every_label(requested, render),
    }
}

/// A sufficient budget for the smallest successful response of `op` when no
/// engine outcome exists: a refused session reservation admits no engine
/// work, yet its `budget_exhausted` must still carry a hint valid under any
/// limiter label. Every variable header segment takes its longest form;
/// retrieve adds one item of one maximal codepoint under `handle`'s path and
/// identities with maximal offsets and lines, plus its `next:` line.
/// Sufficient, not minimal.
pub fn refusal_floor(op: &'static str, handle: Option<&HandleRef>) -> usize {
    refusal_floor_impl(op, handle, None)
}

/// The multi-root form of [`refusal_floor`]: every admitted root renders its
/// worst-case segment (`alias(label) r<max digits> scan:incomplete
/// pending:<max>`), so the hint stays sufficient for this owner's header.
pub fn refusal_floor_roots(
    op: &'static str,
    handle: Option<&HandleRef>,
    roots: &[(String, String)],
) -> usize {
    let worst: Vec<RootHeader> = roots
        .iter()
        .map(|(alias, label)| RootHeader {
            alias: alias.clone(),
            label: label.clone(),
            serving: Some((u64::MAX, "incomplete".to_owned(), u64::MAX)),
            coverage: None,
        })
        .collect();
    refusal_floor_impl(op, handle, Some(&worst))
}

fn refusal_floor_impl(
    op: &'static str,
    handle: Option<&HandleRef>,
    roots: Option<&[RootHeader]>,
) -> usize {
    let longest = u64::MAX;
    let header = HeaderV2 {
        task_view: None,
        op,
        roots,
        revision: longest,
        scan_state: "incomplete",
        pending: longest,
        lists: op != "retrieve",
        capped: longest,
        stale: longest,
        candidates_full: true,
        semantic: None,
        route: None,
        // Like `route:`, the hint reserves no room for `defs:`, `doors:` or
        // `anchored`: the worst-case numbers above dominate them.
        defs: None,
        doors: None,
        anchored: false,
    };
    let item = handle.map_or_else(String::new, |handle| {
        let widest = HandleRef {
            start: longest,
            end: longest,
            ..handle.clone()
        }
        .to_string();
        let mut item = source_item(&widest, longest, &handle.path, "\u{10FFFF}");
        item.push_str("next: ");
        item.push_str(&widest);
        item.push('\n');
        item
    });
    sufficient_under_every_label(1, &|budget, limited_by| {
        let mut text = header.line(budget, limited_by, 0, usize::MAX);
        text.push_str(&item);
        text
    })
}

/// Exact accounting for one packing loop: each trial is a whole response,
/// measured once; the last one that fits is the result, never rendered or
/// counted again. Token counts are not additive, so a trial is never priced
/// from its parts.
struct BudgetedText<'a> {
    budget: Budget,
    boundary: ByteMeasure<'a>,
    text: String,
    tokens: usize,
    /// The refusing bound of the last REJECTED trial (009 T005): `Some(true)`
    /// the serialized-byte cap, `Some(false)` the token budget. A passive
    /// fact of the measurement, never re-derived for tracing alone.
    last_refusal: Option<bool>,
}

impl<'a> BudgetedText<'a> {
    fn new(budget: Budget, boundary: ByteMeasure<'a>) -> Self {
        Self {
            budget,
            boundary,
            text: String::new(),
            tokens: 0,
            last_refusal: None,
        }
    }

    /// Keeps `text` when its emitted bytes fit the byte cap and its tokens
    /// fit the budget.
    fn try_accept(&mut self, text: String) -> bool {
        if (self.boundary)(&text) > BYTE_CAP {
            self.last_refusal = Some(true);
            return false;
        }
        let tokens = count_tokens(&text);
        if tokens > self.budget.tokens {
            self.last_refusal = Some(false);
            return false;
        }
        self.text = text;
        self.tokens = tokens;
        true
    }

    /// The last accepted text with its exact count.
    fn finish(self, omitted: usize, truncated: bool) -> PackedText {
        debug_assert!(!self.text.is_empty(), "no trial was accepted");
        PackedText {
            source_spans: Vec::new(),
            text: self.text,
            tokens: self.tokens,
            omitted,
            truncated,
        }
    }
}

/// What one tail line names, for 009 T005 packing events: a validated
/// memory hit, a generated brief's citation, or one task-evidence proof
/// kind. Borrowed and copyable, so building it never allocates.
#[derive(Clone, Copy)]
enum TailId<'a> {
    Memory { id: &'a str, revision: u64 },
    Brief { citation: &'a str },
    Proof { kind: &'static str },
}

/// The already-rendered non-candidate lines appended after the ladder (008
/// memory, generated briefs), each with the source coverage its citation
/// requires and its diagnostic identity (built only under a trace).
struct TailLines<'a> {
    lines: &'a [String],
    required: &'a [(usize, Option<SourceHandle>)],
    ids: &'a [TailId<'a>],
}

impl<'a> TailLines<'a> {
    fn none() -> Self {
        Self {
            lines: &[],
            required: &[],
            ids: &[],
        }
    }
}

/// The rendered label of one form for a packing event; `none` for an index
/// outside the item's forms.
fn form_kind(form: Option<&RenderedForm>) -> &'static str {
    match form {
        Some(RenderedForm::Verbatim(_)) => "verbatim",
        Some(RenderedForm::Excerpt { .. }) => "excerpt",
        Some(RenderedForm::Signature(_)) => "signature",
        Some(RenderedForm::Outline(_)) => "outline",
        Some(RenderedForm::OutlineMin(_)) => "outline-min",
        Some(RenderedForm::Address) => "address",
        None => "none",
    }
}

/// One settled packing decision over a source candidate (009 T005): rank,
/// the form chosen or denied and its identity, and — for a shortening or a
/// drop — the exact reason with the refusing bound when the failed trial
/// reported it. A candidate whose chosen form is its first is selected as
/// such, never relabeled budget-shortened for arriving as an excerpt. The
/// event's `unit` is the chosen form's DELIVERED identity — an excerpt
/// renders `start..start + len`, not its parent unit's range — with the
/// parent named beside it when the two differ.
fn record_unit(
    trace: &crate::retrieval_trace::RetrievalTrace,
    outcome: &'static str,
    reason: Option<&'static str>,
    refusal: Option<bool>,
    item: &RankedItem,
    form: usize,
) {
    let (unit, parent) = match (item.handle.as_ref(), item.forms.get(form)) {
        (Some(handle), Some(RenderedForm::Excerpt { start, body, .. })) => {
            let delivered = SourceHandle {
                start: *start,
                end: *start + body.len() as u64,
                ..handle.clone()
            };
            let parent = (delivered.start != handle.start || delivered.end != handle.end)
                .then(|| handle.clone());
            (Some(delivered), parent)
        }
        _ => (item.handle.clone(), None),
    };
    let mut event = serde_json::json!({
        "stage": "packing", "outcome": outcome,
        "rank": item.rank, "form": form_kind(item.forms.get(form)), "unit": unit,
    });
    if let Some(parent) = parent {
        event["parent"] = serde_json::to_value(parent).unwrap_or(Value::Null);
    }
    if let Some(reason) = reason {
        event["reason"] = Value::String(reason.into());
    }
    if let Some(byte) = refusal {
        event["limiter"] = Value::String(if byte { "byte" } else { "token" }.into());
    }
    trace.record(event);
}

/// One settled packing decision over a tail line (009 T005): the memory
/// hit, brief citation or proof kind it names, with the reason and refusing
/// bound of a drop. A brief whose citation is not delivered is
/// `unsupported_citation`, never relabeled budget.
fn record_tail(
    trace: &crate::retrieval_trace::RetrievalTrace,
    outcome: &'static str,
    reason: Option<&'static str>,
    refusal: Option<bool>,
    id: TailId<'_>,
) {
    let mut event = match id {
        TailId::Memory { id, revision } => serde_json::json!({
            "stage": "packing", "outcome": outcome, "form": "line",
            "memory": id, "revision": revision,
        }),
        TailId::Brief { citation } => serde_json::json!({
            "stage": "packing", "outcome": outcome, "form": "line", "brief": citation,
        }),
        TailId::Proof { kind } => serde_json::json!({
            "stage": "packing", "outcome": outcome, "form": "line", "proof": kind,
        }),
    };
    if let Some(reason) = reason {
        event["reason"] = Value::String(reason.into());
    }
    if let Some(byte) = refusal {
        event["limiter"] = Value::String(if byte { "byte" } else { "token" }.into());
    }
    trace.record(event);
}

/// Ladder packing (context-v2 § Ladder packing) over an already ordered list
/// of candidates, each given as its rendered forms in ladder order: include
/// the first form whose complete response (header updated for that
/// inclusion) fits the token budget and the byte cap, else omit and count
/// the candidate. Every trial's header carries that trial's counts, so the
/// last fitting trial is final and no item is dropped to repair it. If even
/// the header cannot fit, refuse with a sufficient budget.
///
/// `tail` holds already-rendered lines that are NOT ladder candidates (008
/// memory lines, generated briefs): after the ladder, each tail line that
/// fits the remaining budget is appended and one that does not is skipped —
/// source spans keep priority — counted in `shown` but never in `omitted`.
/// Under a request trace each settled decision — selection, shortening,
/// duplicate coverage, budget drop, unsupported citation — is recorded once
/// from the measurements the loop already made.
fn pack(
    items: &[Vec<String>],
    source_items: &[RankedItem],
    tail: TailLines<'_>,
    header: &HeaderV2,
    budget: Budget,
    boundary: ByteMeasure,
    trace: Option<&crate::retrieval_trace::RetrievalTrace>,
) -> FResult<PackedText> {
    let (tail, required, ids) = (tail.lines, tail.required, tail.ids);
    let render = |included: &[(usize, usize)],
                  tail_kept: &[usize],
                  at_budget: usize,
                  limited_by: BudgetLimiter| {
        let mut text = header.line(
            at_budget,
            limited_by,
            included.len() + tail_kept.len(),
            items.len().saturating_sub(included.len()),
        );
        for &(index, form) in included {
            text.push_str(&items[index][form]);
        }
        for &index in tail_kept {
            text.push_str(&tail[index]);
        }
        text
    };
    header.check_task_capacity(items.len(), budget.limited_by, boundary)?;
    let mut packed = BudgetedText::new(budget, boundary);
    let mut included: Vec<(usize, usize)> = Vec::new();
    'candidate: for (index, forms) in items.iter().enumerate() {
        // The bound that refused the first rung, when the descent began
        // there (009 T005).
        let mut first_refusal = None;
        for form in 0..forms.len() {
            // Check the chosen rung's exact source range. A fitting fallback
            // may duplicate earlier evidence even when its parent does not.
            if let Some(source) = source_items
                .get(index)
                .and_then(|item| form_source(item, form))
                && included.iter().any(|&(i, f)| {
                    source_items
                        .get(i)
                        .and_then(|item| form_source(item, f))
                        .is_some_and(|delivered| source_covers(&delivered, &source))
                })
            {
                if let Some(trace) = trace
                    && let Some(item) = source_items.get(index)
                {
                    record_unit(trace, "dropped", Some("duplicate"), None, item, form);
                }
                continue 'candidate;
            }
            included.push((index, form));
            if packed.try_accept(render(&included, &[], budget.tokens, budget.limited_by)) {
                if let Some(trace) = trace
                    && let Some(item) = source_items.get(index)
                {
                    if form == 0 {
                        record_unit(trace, "selected", None, None, item, form);
                    } else {
                        record_unit(
                            trace,
                            "shortened",
                            Some("budget"),
                            first_refusal,
                            item,
                            form,
                        );
                    }
                }
                break;
            }
            included.pop();
            if first_refusal.is_none() {
                first_refusal = packed.last_refusal;
            }
        }
        // No rung fit: the lowest one is the denied form.
        if !included.iter().any(|&(i, _)| i == index)
            && let Some(trace) = trace
            && let Some(item) = source_items.get(index)
        {
            record_unit(
                trace,
                "dropped",
                Some("budget"),
                packed.last_refusal,
                item,
                forms.len().saturating_sub(1),
            );
        }
    }
    // A rejected trial restores the last accepted `included`, so that trial
    // is already the final rendering. With nothing included, the bare header
    // must fit; memory lines cannot rescue it.
    if included.is_empty() && !packed.try_accept(render(&[], &[], budget.tokens, budget.limited_by))
    {
        return Err(too_small(budget.tokens, &|shown, limited_by| {
            render(&[], &[], shown, limited_by)
        }));
    }
    // 008: fill the remaining budget with memory lines, one fitting line at
    // a time; a line that does not fit is skipped, never traded for a source
    // item and never counted as omitted. Indices arrive once, ascending, so
    // `tail_kept` stays sorted.
    let mut tail_kept: Vec<usize> = Vec::new();
    for index in 0..tail.len() {
        if required.iter().any(|(tail_index, source)| {
            *tail_index == index
                && !source.as_ref().is_some_and(|required| {
                    included.iter().any(|&(i, f)| {
                        source_items
                            .get(i)
                            .and_then(|item| form_source(item, f))
                            .is_some_and(|delivered| source_covers(&delivered, required))
                    })
                })
        }) {
            // The citation is not delivered by any included source form —
            // that is its reason, whatever else the budget refused.
            if let (Some(trace), Some(&id)) = (trace, ids.get(index)) {
                record_tail(trace, "dropped", Some("unsupported_citation"), None, id);
            }
            continue;
        }
        tail_kept.push(index);
        if !packed.try_accept(render(
            &included,
            &tail_kept,
            budget.tokens,
            budget.limited_by,
        )) {
            tail_kept.pop();
            if let (Some(trace), Some(&id)) = (trace, ids.get(index)) {
                record_tail(trace, "dropped", Some("budget"), packed.last_refusal, id);
            }
        } else if let (Some(trace), Some(&id)) = (trace, ids.get(index)) {
            record_tail(trace, "selected", None, None, id);
        }
    }
    let omitted = items.len().saturating_sub(included.len());
    let mut result = packed.finish(omitted, omitted > 0);
    result.source_spans = included
        .iter()
        .filter_map(|&(i, f)| form_source(source_items.get(i)?, f))
        .collect();
    Ok(result)
}

/// v2 retrieve text view: header, one item naming the delivered prefix, and
/// `next: <handle>` while bytes of the requested range remain. The prefix
/// uses a halving bracket followed by bounded exact-fit refinement; `next`
/// starts exactly at its end.
pub fn pack_retrieve(
    out: &RetrieveOutcome,
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    pack_retrieve_impl(out, None, budget, boundary)
}

/// The multi-root form of [`pack_retrieve`]: segment 2 lists every admitted
/// root's revision or coverage (007), so unavailable references stay visible.
pub fn pack_retrieve_roots(
    out: &RetrieveOutcome,
    roots: &[RootHeader],
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    pack_retrieve_impl(out, Some(roots), budget, boundary)
}

fn pack_retrieve_impl(
    out: &RetrieveOutcome,
    roots: Option<&[RootHeader]>,
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    let span = std::str::from_utf8(&out.span)
        .map_err(|e| FoundryError::Internal(anyhow::anyhow!("span is not UTF-8: {e}")))?;
    let f = &out.freshness;
    let header = HeaderV2 {
        task_view: None,
        op: "retrieve",
        roots,
        revision: f.source_revision,
        scan_state: &f.scan_state,
        pending: f.pending_sources,
        lists: false,
        capped: 0,
        stale: 0,
        candidates_full: false,
        semantic: None,
        route: None,
        defs: None,
        doors: None,
        anchored: false,
    };
    let render = |length: usize, shown: usize, limited_by: BudgetLimiter| {
        let split = out.requested.start + length as u64;
        let delivered = SourceHandle {
            end: split,
            ..out.requested.clone()
        };
        let mut text = header.line(shown, limited_by, 0, 0);
        text.push_str(&source_item(
            &delivered.to_v2(),
            out.start_line,
            &out.requested.path,
            &span[..length],
        ));
        if length < span.len() {
            let next = SourceHandle {
                start: split,
                ..out.requested.clone()
            };
            text.push_str("next: ");
            text.push_str(&next.to_v2());
            text.push('\n');
        }
        text
    };
    // First resolve the byte ceiling without repeatedly tokenizing large
    // prefixes. Escaping can bind well before the token allowance; refining
    // both at once used to encode nearly the same text up to 18 times.
    let lengths = prefix_lengths(span);
    let mut byte_failure = None;
    let mut byte_fit = None;
    for &length in &lengths {
        if boundary(&render(length, budget.tokens, budget.limited_by)) <= BYTE_CAP {
            byte_fit = Some(length);
            break;
        }
        byte_failure = Some(length);
    }
    let Some(mut byte_fit) = byte_fit else {
        return Err(too_small(budget.tokens, &|shown, limited_by| {
            render(*lengths.last().unwrap(), shown, limited_by)
        }));
    };
    let mut upper = byte_failure.unwrap_or(byte_fit);
    for _ in 0..18 {
        let mut trial = byte_fit + (upper - byte_fit) / 2;
        while !span.is_char_boundary(trial) {
            trial -= 1;
        }
        if trial <= byte_fit {
            break;
        }
        if boundary(&render(trial, budget.tokens, budget.limited_by)) <= BYTE_CAP {
            byte_fit = trial;
        } else {
            upper = trial;
        }
    }
    // Token fitting still validates the exact rendered text and emitted bytes.
    // It may retreat further because BPE counts need not be monotone.
    let lengths = prefix_lengths(&span[..byte_fit]);
    let mut packed = BudgetedText::new(budget, boundary);
    let mut failed_length = None;
    for &length in &lengths {
        if packed.try_accept(render(length, budget.tokens, budget.limited_by)) {
            // Halving finds a fitting bracket cheaply, but returning that rung
            // can waste half the allowance. Refine within the bracket while
            // retaining only exactly verified fits. BPE counts need not be
            // monotone: this is bounded utilization, not a maximum-fit claim.
            let mut length = length;
            let mut upper = failed_length.unwrap_or(length);
            for _ in 0..18 {
                let mut trial = length + (upper - length) / 2;
                while !span.is_char_boundary(trial) {
                    trial -= 1;
                }
                if trial <= length {
                    break;
                }
                if packed.try_accept(render(trial, budget.tokens, budget.limited_by)) {
                    length = trial;
                } else {
                    upper = trial;
                }
            }
            let mut result = packed.finish(0, length < span.len());
            result.source_spans.push(SourceHandle {
                end: out.requested.start + length as u64,
                ..out.requested.clone()
            });
            return Ok(result);
        }
        failed_length = Some(length);
    }
    let smallest = lengths.last().copied().unwrap_or(0);
    Err(too_small(budget.tokens, &|shown, limited_by| {
        render(smallest, shown, limited_by)
    }))
}

/// `view:"outline"`: the requested range in the `outline` form, else
/// `outline-min`; never paginated, never `next`. If neither fits, refuse with
/// a budget sufficient for `outline-min`; when no budget can deliver even
/// `outline-min` (it exceeds the largest budget or the byte cap under some
/// limiter label), the range is `unsupported_mode` for this view.
pub fn pack_retrieve_outline(
    out: &OutlineOutcome,
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    pack_retrieve_outline_impl(out, None, budget, boundary)
}

/// The multi-root form of [`pack_retrieve_outline`] (007 per-root segments).
pub fn pack_retrieve_outline_roots(
    out: &OutlineOutcome,
    roots: &[RootHeader],
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    pack_retrieve_outline_impl(out, Some(roots), budget, boundary)
}

fn pack_retrieve_outline_impl(
    out: &OutlineOutcome,
    roots: Option<&[RootHeader]>,
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    let f = &out.freshness;
    let header = HeaderV2 {
        task_view: None,
        op: "retrieve",
        roots,
        revision: f.source_revision,
        scan_state: &f.scan_state,
        pending: f.pending_sources,
        lists: false,
        capped: 0,
        stale: 0,
        candidates_full: false,
        semantic: None,
        route: None,
        defs: None,
        doors: None,
        anchored: false,
    };
    let handle = out.requested.to_v2();
    let lines = (out.requested.start < out.requested.end).then_some((out.start_line, out.end_line));
    let render = |body: &str, shown: usize, limited_by: BudgetLimiter| {
        let mut text = header.line(shown, limited_by, 0, 0);
        text.push_str(&item_text(
            &handle,
            lines,
            "",
            Some("[outline]"),
            Some(out.lang),
            body,
        ));
        text
    };
    let mut packed = BudgetedText::new(budget, boundary);
    for body in [&out.outline, &out.outline_min] {
        if packed.try_accept(render(body, budget.tokens, budget.limited_by)) {
            return Ok(packed.finish(0, false));
        }
    }
    // The smallest form must fit the largest budget and the byte cap under
    // every limiter label, else no retry can deliver this outline.
    let undeliverable = || {
        FoundryError::UnsupportedMode(format!(
            "view:\"outline\" of this range cannot fit {MAX_BUDGET_TOKENS} tokens and the 256 KiB result cap at any budget; narrow it with `lines` or use view:\"text\""
        ))
    };
    let deliverable = BudgetLimiter::ALL.iter().all(|&limited_by| {
        let text = render(&out.outline_min, MAX_BUDGET_TOKENS, limited_by);
        boundary(&text) <= BYTE_CAP && count_tokens(&text) <= MAX_BUDGET_TOKENS
    });
    if !deliverable {
        return Err(undeliverable());
    }
    match too_small(budget.tokens, &|shown, limited_by| {
        render(&out.outline_min, shown, limited_by)
    }) {
        FoundryError::BudgetTooSmall { minimum_tokens } if minimum_tokens > MAX_BUDGET_TOKENS => {
            Err(undeliverable())
        }
        refusal => Err(refusal),
    }
}

/// The outcome-free sufficient budget for a `view:"outline"` refusal made
/// before any engine work: outline-min is whole-or-nothing and its size
/// depends on the source, so the hint is the largest budget. Any outline that
/// can be delivered at all fits within it; one that cannot is refused as
/// `unsupported_mode`.
pub fn outline_refusal_floor() -> usize {
    MAX_BUDGET_TOKENS
}

/// v2 context: the batch's candidates in order (the first unit, graph items,
/// the remaining units, file outlines), ladder-packed over their forms; an
/// anchored batch packs its anchored selection instead (context-v2
/// § Anchored context). Without memory this is byte-identical to the
/// pre-008 rendering.
pub fn pack_context(
    batch: &CandidateBatch,
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    pack_context_guarded(batch, None, TailLines::none(), None, budget, boundary)
}

/// [`pack_context`] with 008 memory included: after the ladder places the
/// first fitting source item, validated memory hits fill the remaining
/// budget as compact `mem:` lines. Source spans keep priority; a line that
/// does not fit is skipped.
pub fn pack_context_with_memory(
    batch: &CandidateBatch,
    hits: &[crate::memory::MemoryHit],
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    let (tail, ids) = memory_tail(batch.trace.is_some(), hits);
    pack_context_guarded(
        batch,
        None,
        TailLines {
            lines: &tail,
            required: &[],
            ids: &ids,
        },
        None,
        budget,
        boundary,
    )
}

/// The multi-root form of [`pack_context`]: the batch is the 007 merge of
/// several roots' batches (never a merge of packed responses), and segment 2
/// names every listed root's revision or coverage. Memory lines come from
/// the primary root only (008).
pub fn pack_context_roots(
    batch: &CandidateBatch,
    roots: &[RootHeader],
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    pack_context_guarded(
        batch,
        Some(roots),
        TailLines::none(),
        None,
        budget,
        boundary,
    )
}

/// [`pack_context_roots`] with 008 memory from the primary root.
pub fn pack_context_roots_with_memory(
    batch: &CandidateBatch,
    roots: &[RootHeader],
    hits: &[crate::memory::MemoryHit],
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    let (tail, ids) = memory_tail(batch.trace.is_some(), hits);
    pack_context_guarded(
        batch,
        Some(roots),
        TailLines {
            lines: &tail,
            required: &[],
            ids: &ids,
        },
        None,
        budget,
        boundary,
    )
}

/// Compose a selected task view with ordinary source/graph/project-memory
/// context. The mandatory view is inside every render/count, never appended
/// after packing or charged against a separate allowance.
pub fn pack_task_context(
    batch: &CandidateBatch,
    roots: Option<&[RootHeader]>,
    hits: &[crate::memory::MemoryHit],
    task_view: Option<&crate::task_context::ContextView>,
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    let (tail, ids) = memory_tail(batch.trace.is_some(), hits);
    pack_task_tail(
        batch,
        roots,
        TailLines {
            lines: &tail,
            required: &[],
            ids: &ids,
        },
        task_view,
        budget,
        boundary,
    )
}

/// Source-first delivery with derived orientation in the same allowance.
pub fn pack_enriched_context(
    context: &crate::memory::MemoryContext,
    roots: Option<&[RootHeader]>,
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    if context.evidence.is_some() {
        return pack_task_evidence(context, roots, budget, boundary);
    }
    let mut tail: Vec<String> = context
        .briefs
        .iter()
        .map(|brief| serde_json::to_string(brief).map(|json| format!("brief: {json}\n")))
        .collect::<Result<_, _>>()?;
    // 009 T005: the tail's diagnostic identities (brief citations, then
    // memory hits) are borrowed, and built only under a trace.
    let mut ids: Vec<TailId<'_>> = if context.batch.trace.is_some() {
        context
            .briefs
            .iter()
            .map(|brief| TailId::Brief {
                citation: &brief.brief.cited_spans[0],
            })
            .collect()
    } else {
        Vec::new()
    };
    let required: Vec<(usize, Option<SourceHandle>)> = context
        .briefs
        .iter()
        .enumerate()
        .map(|(i, brief)| {
            let span = HandleRef::parse(&brief.brief.cited_spans[0])?;
            // The citation need not occupy a candidate slot: a retrieved body
            // or excerpt may already deliver these exact bytes. Bind its full
            // identity from the validated batch and check actual form coverage
            // below; a matching outline/signature alone is never support.
            let source = context
                .batch
                .items
                .iter()
                .filter_map(|item| item.handle.as_ref())
                .find(|handle| {
                    handle.workspace_id.starts_with(&span.ws16)
                        && handle.path == span.path
                        && handle.sha256.starts_with(&span.sha32)
                })
                .map(|handle| SourceHandle {
                    start: span.start,
                    end: span.end,
                    ..handle.clone()
                });
            Ok((i, source))
        })
        .collect::<FResult<_>>()?;
    // The tail extends directly from the memory-line iterator (no temporary
    // vector, on- or off-trace); only the diagnostic identities are built
    // under the trace gate.
    tail.extend(context.hits.iter().map(memory_line));
    if context.batch.trace.is_some() {
        ids.extend(context.hits.iter().map(|hit| TailId::Memory {
            id: &hit.id,
            revision: hit.revision,
        }));
    }
    pack_task_tail(
        &context.batch,
        roots,
        TailLines {
            lines: &tail,
            required: &required,
            ids: &ids,
        },
        context.task_view.as_ref(),
        budget,
        boundary,
    )
}

fn pack_task_tail(
    batch: &CandidateBatch,
    roots: Option<&[RootHeader]>,
    tail: TailLines<'_>,
    task_view: Option<&crate::task_context::ContextView>,
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    if let Some(task) = task_view {
        // Even the view alone cannot fit; no larger token allowance can
        // repair a byte refusal. Preserve the view and require an explicit edit.
        if boundary(&task.line) >= BYTE_CAP || count_tokens(&task.line) >= MAX_BUDGET_TOKENS {
            return Err(FoundryError::UnsupportedMode(
                "selected task view exceeds delivery capacity; explicitly fold or deselect entries"
                    .into(),
            ));
        }
    }
    pack_context_guarded(
        batch,
        roots,
        tail,
        task_view.map(|v| v.line.as_str()),
        budget,
        boundary,
    )
}

/// The 008 memory tail lines with their diagnostic identities; the ids are
/// built only under a trace, so an off-trace request allocates nothing for
/// diagnostics.
fn memory_tail<'a>(
    trace: bool,
    hits: &'a [crate::memory::MemoryHit],
) -> (Vec<String>, Vec<TailId<'a>>) {
    let lines: Vec<String> = hits.iter().map(memory_line).collect();
    let ids = if trace {
        hits.iter()
            .map(|hit| TailId::Memory {
                id: &hit.id,
                revision: hit.revision,
            })
            .collect()
    } else {
        Vec::new()
    };
    (lines, ids)
}

/// A resolved anchor lists at most this many of its other definitions as
/// directory lines (context-v2 § Anchored context).
const DIRECTORY_LINES: usize = 8;

/// The context header over a batch's facts; `defs` and `anchored` are the
/// anchored selection's last segments, and `doors:<state>` is present when
/// the context requested doors.
fn context_header<'a>(
    batch: &'a CandidateBatch,
    roots: Option<&'a [RootHeader]>,
    defs: Option<u64>,
    anchored: bool,
) -> HeaderV2<'a> {
    let f = &batch.freshness;
    HeaderV2 {
        task_view: None,
        op: "context",
        roots,
        revision: f.source_revision,
        scan_state: &f.scan_state,
        pending: f.pending_sources,
        lists: true,
        capped: batch.counters.capped,
        stale: batch.counters.stale,
        candidates_full: batch.counters.candidates_full,
        semantic: batch.semantic.as_deref(),
        route: batch.route.as_deref(),
        defs,
        doors: batch.doors.as_ref().map(|doors| doors.state.as_str()),
        anchored,
    }
}

fn pack_context_guarded(
    batch: &CandidateBatch,
    roots: Option<&[RootHeader]>,
    tail: TailLines<'_>,
    task_view: Option<&str>,
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    let trace = batch.trace.as_ref();
    if batch.anchored() {
        return pack_anchored(batch, roots, tail, task_view, budget, boundary, trace);
    }
    let items: Vec<Vec<String>> = batch.items.iter().map(ranked_forms).collect();
    let mut header = context_header(batch, roots, None, false);
    header.task_view = task_view;
    pack(&items, &batch.items, tail, &header, budget, boundary, trace)
}

/// One entry of the anchored selection: its renderings in ladder order —
/// verbatim, the signature when it differs, then the `[address]` line
/// ([`RenderedForm::Address`]); or a directory line alone — and the one it
/// shows.
struct Slot {
    sources: Vec<Option<SourceHandle>>,
    forms: Vec<String>,
    /// An ambiguous entry's second-pass form: its signature, else verbatim.
    preferred: usize,
    /// Its first-pass form: the `[address]` line, else its last rung;
    /// `None` when nothing renders.
    address: Option<usize>,
    chosen: Option<usize>,
    /// 009 T005: what a packing event names for this slot — the selection
    /// kind, the unit and the form labels (the last two only under a
    /// trace); the outcome is plain bookkeeping that never feeds a decision.
    kind: &'static str,
    unit: Option<SourceHandle>,
    labels: Option<Vec<&'static str>>,
    outcome: SlotOutcome,
}

/// One anchored slot's settled decision, for its single 009 T005 event.
#[derive(Clone, Copy, PartialEq)]
enum SlotOutcome {
    Pending,
    Selected,
    /// A lower rung or a refused upgrade; `refusal` is the bound that
    /// refused, when the failed trial reported it.
    Shortened {
        refusal: Option<bool>,
    },
    Dropped {
        reason: &'static str,
        refusal: Option<bool>,
    },
}

impl Slot {
    /// An anchored definition's ladder.
    fn ladder(entry: &RankedItem, kind: &'static str, traced: bool) -> Self {
        let mut forms: Vec<String> = Vec::with_capacity(entry.forms.len());
        let mut sources = Vec::new();
        let mut labels = traced.then(Vec::new);
        let (mut preferred, mut address) = (0, None);
        for (index, form) in entry.forms.iter().enumerate() {
            let rendered = rendered_form(entry, form);
            if rendered.is_empty() {
                continue;
            }
            match form {
                RenderedForm::Signature(_) => preferred = forms.len(),
                RenderedForm::Address => address = Some(forms.len()),
                _ => {}
            }
            if let Some(labels) = labels.as_mut() {
                labels.push(form_kind(Some(form)));
            }
            sources.push(form_source(entry, index));
            forms.push(rendered);
        }
        Slot {
            sources,
            address: address.or(forms.len().checked_sub(1)),
            forms,
            preferred,
            chosen: None,
            unit: traced.then(|| entry.handle.clone()).flatten(),
            labels,
            outcome: SlotOutcome::Pending,
            kind,
        }
    }

    /// A directory or door line.
    fn line(line: String, kind: &'static str, unit: Option<SourceHandle>) -> Self {
        Slot {
            sources: Vec::new(),
            forms: vec![line],
            preferred: 0,
            address: Some(0),
            chosen: None,
            unit,
            labels: None,
            outcome: SlotOutcome::Pending,
            kind,
        }
    }

    /// The settled form's label for a packing event; a dropped slot names
    /// its lowest rung, `line` when it has no ladder.
    fn event_form(&self) -> &'static str {
        let labels = self.labels.as_deref().unwrap_or(&[]);
        match self.chosen {
            Some(form) => labels.get(form).copied().unwrap_or("line"),
            None => labels.last().copied().unwrap_or("line"),
        }
    }
}

/// A tie-group entry's door group (context-v2 § Doors, `doors:each`): one
/// door line per file, the last carrying the group's `⋯ <m> more files`
/// line, so the group fits or is omitted whole.
fn group_slots(group: &DoorGroup, traced: bool) -> Vec<Slot> {
    let mut lines: Vec<String> = group
        .lines
        .iter()
        .map(|door| door_line(door, false))
        .collect();
    if group.more_files > 0
        && let Some(last) = lines.last_mut()
    {
        last.push_str(&format!("⋯ {} more files\n", group.more_files));
    }
    lines
        .into_iter()
        .zip(&group.lines)
        .map(|(line, door)| Slot::line(line, "door", traced.then(|| door.unit.clone())))
        .collect()
}

/// The anchored selection (context-v2 § Anchored context), per anchor in
/// order: a resolved anchor's first definition through the ladder
/// (verbatim, signature when it differs, `[address]`), then at most
/// [`DIRECTORY_LINES`] of its other definitions as directory lines; an
/// ambiguous anchor's first [`ANCHOR_LIST`] definitions in three passes —
/// each takes its `[address]` line in list order (the first that does not
/// fit is omitted with every entry after it), then in list order each is
/// upgraded to its signature (verbatim when it has none), then to verbatim,
/// when the difference fits. Every decision is a trial of the whole response
/// with the header updated for it; an entry is omitted only when not even
/// its last form fits. Under `doors:each`, each of the first anchor's
/// entries with a door group shows it right after the entry: the groups are
/// tried in list order after the address pass (after the ladder of a first
/// definition the final read left resolved) and before any upgrade, each
/// placed whole or omitted with its lines counted, and an omitted entry's
/// group with it. Otherwise the door lines of § Doors, when the context
/// requested doors and they were built: each placed when it fits, then the
/// `⋯ <m> more files` line when it fits (navigation, not an item). Nothing
/// else is packed by default: every other candidate is counted in `omitted:<n>`.
/// Experimental behavioral support keeps the resolved owner's address and packs
/// its selected methods before spending on directory lines (001 T010).
/// Opt-in 008 memory lines then fill the remaining budget under their
/// existing rule.
fn behavior_support_items(batch: &CandidateBatch) -> Vec<&RankedItem> {
    // 001 T010's opt-in support survives a multi-root merge only when its
    // owner is still the single resolved anchor. Never attach a local root's
    // methods to an ambiguous or differently resolved global name.
    let support_owner = (batch.anchors.len() == 1 && batch.anchors[0].resolved())
        .then(|| {
            batch.anchors[0]
                .entries
                .first()
                .and_then(|i| i.handle.as_ref())
        })
        .flatten();
    batch
        .items
        .iter()
        .filter(|item| {
            item.tier == crate::store::TIER_BEHAVIOR
                && support_owner.is_some_and(|owner| {
                    item.handle.as_ref().is_some_and(|handle| {
                        handle.workspace_id == owner.workspace_id
                            && handle.path == owner.path
                            && handle.sha256 == owner.sha256
                    })
                })
        })
        .take(4)
        .collect()
}

fn pack_anchored(
    batch: &CandidateBatch,
    roots: Option<&[RootHeader]>,
    tail: TailLines<'_>,
    task_view: Option<&str>,
    budget: Budget,
    boundary: ByteMeasure,
    trace: Option<&crate::retrieval_trace::RetrievalTrace>,
) -> FResult<PackedText> {
    let traced = trace.is_some();
    let support = behavior_support_items(batch);
    enum Plan {
        Resolved {
            first: usize,
            group: std::ops::Range<usize>,
            directory: std::ops::Range<usize>,
        },
        /// Each listed entry's slot, then its door group's slots.
        Ambiguous(Vec<(usize, std::ops::Range<usize>)>),
    }
    let doors = batch.doors.as_ref();
    // `doors:each`: the first anchor's entries' own groups.
    let each: &[DoorGroup] = match doors {
        Some(doors) if doors.state == DoorState::Each => &doors.groups,
        _ => &[],
    };
    let mut slots: Vec<Slot> = Vec::new();
    let mut plans: Vec<Plan> = Vec::new();
    let mut selected: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut defs: Option<u64> = None;
    for (index, window) in batch.anchors.iter().enumerate() {
        if window.definitions == 0 {
            continue;
        }
        let resolved = window.resolved();
        if !resolved {
            defs = Some(defs.map_or(window.definitions, |most| most.max(window.definitions)));
        }
        let Some(first) = window.entries.first() else {
            continue;
        };
        let listed = if resolved {
            1 + DIRECTORY_LINES
        } else {
            ANCHOR_LIST
        };
        selected.extend(
            window
                .entries
                .iter()
                .take(listed)
                .filter_map(|entry| entry.handle.as_ref().map(SourceHandle::to_v2)),
        );
        // An entry's slot, then its own door group's slots.
        let entry_slots = |slots: &mut Vec<Slot>, entry: &RankedItem| {
            let at = slots.len();
            slots.push(Slot::ladder(entry, "definition", traced));
            let group = slots.len();
            if let Some(doors) = each
                .iter()
                .find(|group| index == 0 && group.target.is_some() && group.target == entry.handle)
            {
                slots.extend(group_slots(doors, traced));
            }
            (at, group..slots.len())
        };
        if resolved {
            let (at, group) = entry_slots(&mut slots, first);
            let directory = slots.len();
            slots.extend(
                window.entries[1..]
                    .iter()
                    .take(DIRECTORY_LINES)
                    .filter_map(|entry| {
                        locator_line(entry).map(|line| {
                            Slot::line(
                                line,
                                "directory",
                                traced.then(|| entry.handle.clone()).flatten(),
                            )
                        })
                    }),
            );
            plans.push(Plan::Resolved {
                first: at,
                group,
                directory: directory..slots.len(),
            });
        } else {
            let entries = window
                .entries
                .iter()
                .take(ANCHOR_LIST)
                .map(|entry| entry_slots(&mut slots, entry))
                .collect();
            plans.push(Plan::Ambiguous(entries));
        }
    }
    // The door lines (context-v2 § Doors), after every anchor's entries,
    // unless they are the entries' own groups.
    let support_start = slots.len();
    for item in support {
        if let Some(handle) = &item.handle
            && selected.insert(handle.to_v2())
        {
            slots.push(Slot::ladder(item, "support", traced));
        }
    }
    let support_slots = support_start..slots.len();
    let behavior = !support_slots.is_empty();
    let doors = doors.filter(|doors| doors.state != DoorState::Each);
    let group = doors.and_then(|doors| doors.groups.first());
    let door_slots = slots.len();
    if let Some(group) = group {
        let approx = doors.is_some_and(|doors| doors.state == DoorState::Approx);
        slots.extend(group.lines.iter().map(|door| {
            Slot::line(
                door_line(door, approx),
                "door",
                traced.then(|| door.unit.clone()),
            )
        }));
    }
    let door_slots = door_slots..slots.len();
    let more_files = group
        .filter(|group| group.more_files > 0)
        .map(|group| format!("⋯ {} more files\n", group.more_files));
    // Everything outside the selection is omitted from the start.
    let outside = batch
        .items
        .iter()
        .filter(|item| {
            item.handle
                .as_ref()
                .is_none_or(|handle| !selected.contains(&handle.to_v2()))
        })
        .count();
    let mut header = context_header(batch, roots, defs, true);
    header.task_view = task_view;
    header.check_task_capacity(outside + slots.len(), budget.limited_by, boundary)?;
    let render =
        |slots: &[Slot], dropped: usize, more: bool, tail_kept: &[usize], at_budget, limited_by| {
            let shown = slots.iter().filter(|slot| slot.chosen.is_some()).count();
            let mut text = header.line(
                at_budget,
                limited_by,
                shown + tail_kept.len(),
                outside + dropped,
            );
            for slot in slots {
                if let Some(form) = slot.chosen {
                    text.push_str(&slot.forms[form]);
                }
            }
            if more && let Some(line) = &more_files {
                text.push_str(line);
            }
            for &index in tail_kept {
                text.push_str(&tail.lines[index]);
            }
            text
        };
    let mut packed = BudgetedText::new(budget, boundary);
    let trial = |packed: &mut BudgetedText, slots: &[Slot], dropped: usize| {
        packed.try_accept(render(
            slots,
            dropped,
            false,
            &[],
            budget.tokens,
            budget.limited_by,
        ))
    };
    // The first of `order`'s forms that fits, else the entry is omitted.
    // A placement at `order`'s first form is the plan's own choice; a lower
    // one is a budget shortening with the refusing bound of the rung above.
    let place = |packed: &mut BudgetedText,
                 slots: &mut [Slot],
                 index: usize,
                 order: &[usize],
                 dropped: &mut usize| {
        for &form in order {
            slots[index].chosen = Some(form);
            if trial(packed, slots, *dropped) {
                slots[index].outcome = if form == order[0] {
                    SlotOutcome::Selected
                } else {
                    SlotOutcome::Shortened {
                        refusal: packed.last_refusal,
                    }
                };
                return;
            }
        }
        slots[index].chosen = None;
        slots[index].outcome = SlotOutcome::Dropped {
            reason: "budget",
            refusal: packed.last_refusal,
        };
        *dropped += 1;
    };
    // A door group fits whole or is omitted, its lines counted; so is an
    // omitted entry's.
    let place_group = |packed: &mut BudgetedText,
                       slots: &mut [Slot],
                       entry: usize,
                       group: &std::ops::Range<usize>,
                       dropped: &mut usize| {
        let mut refusal = None;
        if !group.is_empty() && slots[entry].chosen.is_some() {
            for index in group.clone() {
                slots[index].chosen = Some(0);
            }
            if trial(packed, slots, *dropped) {
                for index in group.clone() {
                    slots[index].outcome = SlotOutcome::Selected;
                }
                return;
            }
            refusal = packed.last_refusal;
            for index in group.clone() {
                slots[index].chosen = None;
            }
        }
        for index in group.clone() {
            slots[index].outcome = SlotOutcome::Dropped {
                reason: "budget",
                refusal,
            };
        }
        *dropped += group.len();
    };
    let mut dropped = 0usize;
    for plan in &plans {
        match plan {
            Plan::Resolved {
                first,
                group,
                directory,
            } => {
                let ladder: Vec<usize> = if behavior {
                    slots[*first].address.into_iter().collect()
                } else {
                    (0..slots[*first].forms.len()).collect()
                };
                place(&mut packed, &mut slots, *first, &ladder, &mut dropped);
                place_group(&mut packed, &mut slots, *first, group, &mut dropped);
                if !behavior {
                    for index in directory.clone() {
                        place(&mut packed, &mut slots, index, &[0], &mut dropped);
                    }
                }
            }
            Plan::Ambiguous(entries) => {
                // Pass 1: every listed entry's address line, in list order.
                // The first that does not fit is omitted with every entry
                // after it.
                let before = dropped;
                for &(index, _) in entries {
                    if dropped > before {
                        dropped += 1;
                        continue;
                    }
                    let address = slots[index].address;
                    place(
                        &mut packed,
                        &mut slots,
                        index,
                        address.as_slice(),
                        &mut dropped,
                    );
                }
                // `doors:each`: the entries' groups, in list order, before
                // any upgrade.
                for (index, group) in entries {
                    place_group(&mut packed, &mut slots, *index, group, &mut dropped);
                }
                // Pass 2 upgrades to the signature (verbatim when there is
                // none), pass 3 to verbatim: each in list order when the
                // difference fits; one that does not keeps its form.
                for verbatim in [false, true] {
                    for &(index, _) in entries {
                        let Some(previous) = slots[index].chosen else {
                            continue;
                        };
                        let form = if verbatim { 0 } else { slots[index].preferred };
                        if form < previous {
                            slots[index].chosen = Some(form);
                            if !trial(&mut packed, &slots, dropped) {
                                slots[index].chosen = Some(previous);
                                // 009 T005: a refused upgrade shortened an
                                // entry that otherwise sat at its base form.
                                if slots[index].outcome == SlotOutcome::Selected {
                                    slots[index].outcome = SlotOutcome::Shortened {
                                        refusal: packed.last_refusal,
                                    };
                                }
                            } else {
                                slots[index].outcome = SlotOutcome::Selected;
                            }
                        }
                    }
                }
            }
        }
    }
    for index in support_slots {
        let ladder: Vec<usize> = (0..slots[index].forms.len()).collect();
        place(&mut packed, &mut slots, index, &ladder, &mut dropped);
    }
    if behavior {
        for plan in &plans {
            if let Plan::Resolved { directory, .. } = plan {
                for index in directory.clone() {
                    place(&mut packed, &mut slots, index, &[0], &mut dropped);
                }
            }
        }
    }
    for index in door_slots {
        place(&mut packed, &mut slots, index, &[0], &mut dropped);
    }
    // The final header carries the final counts: drop the last shown entry
    // until the whole response fits. A door group goes whole, every line
    // counted; it follows its entry, so an entry goes only after its group.
    // `dropped` may have grown since the last accepted trial, so the final
    // rendering is always measured afresh.
    let mut group_of: Vec<Option<std::ops::Range<usize>>> = vec![None; slots.len()];
    let mut mark = |group: &std::ops::Range<usize>| {
        for index in group.clone() {
            group_of[index] = Some(group.clone());
        }
    };
    for plan in &plans {
        match plan {
            Plan::Resolved { group, .. } => mark(group),
            Plan::Ambiguous(entries) => entries.iter().for_each(|(_, group)| mark(group)),
        }
    }
    let base_fits = loop {
        if trial(&mut packed, &slots, dropped) {
            break true;
        }
        let refusal = packed.last_refusal;
        match slots.iter().rposition(|slot| slot.chosen.is_some()) {
            Some(last) => {
                let shown = group_of[last].clone().unwrap_or(last..last + 1);
                for index in shown.clone() {
                    slots[index].chosen = None;
                    slots[index].outcome = SlotOutcome::Dropped {
                        reason: "budget",
                        refusal,
                    };
                }
                dropped += shown.len();
            }
            None => break false,
        }
    };
    if !base_fits {
        return Err(too_small(budget.tokens, &|at_budget, limited_by| {
            header.line(at_budget, limited_by, 0, outside + slots.len())
        }));
    }
    // The `⋯ <m> more files` line follows the door lines when it fits.
    let more = more_files.is_some()
        && packed.try_accept(render(
            &slots,
            dropped,
            true,
            &[],
            budget.tokens,
            budget.limited_by,
        ));
    // 008: memory lines fill the remaining budget, as after the ladder.
    let mut tail_kept: Vec<usize> = Vec::new();
    for index in 0..tail.lines.len() {
        tail_kept.push(index);
        if !packed.try_accept(render(
            &slots,
            dropped,
            more,
            &tail_kept,
            budget.tokens,
            budget.limited_by,
        )) {
            tail_kept.pop();
            if let (Some(trace), Some(&id)) = (trace, tail.ids.get(index)) {
                record_tail(trace, "dropped", Some("budget"), packed.last_refusal, id);
            }
        } else if let (Some(trace), Some(&id)) = (trace, tail.ids.get(index)) {
            record_tail(trace, "selected", None, None, id);
        }
    }
    // 009 T005: one settled event per slot, for every candidate the anchored
    // selection itself excluded — an `anchored_selection` reason, never a
    // budget claim — and for each tail line above. A `Pending` slot is an
    // ambiguous pass that stopped at an earlier entry; no limiter is claimed
    // for a trial that never ran.
    if let Some(trace) = trace {
        for slot in &slots {
            let (outcome, reason, refusal) = match slot.outcome {
                SlotOutcome::Selected => ("selected", None, None),
                SlotOutcome::Shortened { refusal } => ("shortened", Some("budget"), refusal),
                SlotOutcome::Dropped { reason, refusal } => ("dropped", Some(reason), refusal),
                SlotOutcome::Pending => ("dropped", Some("budget"), None),
            };
            let mut event = serde_json::json!({
                "stage": "packing", "outcome": outcome, "kind": slot.kind,
                "form": slot.event_form(), "unit": slot.unit,
            });
            if let Some(reason) = reason {
                event["reason"] = Value::String(reason.into());
            }
            if let Some(byte) = refusal {
                event["limiter"] = Value::String(if byte { "byte" } else { "token" }.into());
            }
            trace.record(event);
        }
        for item in batch.items.iter().filter(|item| {
            item.handle
                .as_ref()
                .is_none_or(|handle| !selected.contains(&handle.to_v2()))
        }) {
            record_unit(trace, "dropped", Some("anchored_selection"), None, item, 0);
        }
    }
    let omitted = outside + dropped;
    let mut result = packed.finish(omitted, omitted > 0);
    result.source_spans = slots
        .iter()
        .filter_map(|slot| slot.sources.get(slot.chosen?)?.clone())
        .collect();
    Ok(result)
}

/// A source item's search locator line (context-v2 § Search locator lines):
/// an anchored context's directory line. `None` without verbatim bytes.
fn locator_line(item: &RankedItem) -> Option<String> {
    let handle = item.handle.as_ref()?;
    let text = item.forms.iter().find_map(|form| match form {
        RenderedForm::Verbatim(text) => Some(text.as_str()),
        _ => None,
    })?;
    let quote = excerpt(text, item.start_line, item.line);
    Some(locator(handle, item.line, &item.label, &quote))
}

/// v2 search: one locator line per hit, `<handle> L<line> <label>:
/// <excerpt>`, packed in hit order; the best line comes from hit
/// materialization.
pub fn pack_search(
    outcome: &SearchOutcome,
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    pack_search_impl(outcome, None, budget, boundary)
}

/// The multi-root form of [`pack_search`] (007 per-root segments).
pub fn pack_search_roots(
    outcome: &SearchOutcome,
    roots: &[RootHeader],
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    pack_search_impl(outcome, Some(roots), budget, boundary)
}

fn pack_search_impl(
    outcome: &SearchOutcome,
    roots: Option<&[RootHeader]>,
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    let items: Vec<Vec<String>> = outcome
        .hits
        .iter()
        .map(|hit| {
            let quote = excerpt(&hit.text, hit.start_line, hit.line);
            vec![locator(&hit.handle, hit.line, &hit.label, &quote)]
        })
        .collect();
    let header = HeaderV2 {
        task_view: None,
        op: "search",
        roots,
        revision: outcome.source_revision,
        scan_state: &outcome.scan_state,
        pending: outcome.pending_sources,
        lists: true,
        capped: outcome.capped,
        stale: outcome.stale_candidates,
        candidates_full: outcome.candidate_limit_reached,
        semantic: outcome.semantic.as_deref(),
        route: None,
        defs: None,
        doors: None,
        anchored: false,
    };
    pack(
        &items,
        &[],
        TailLines::none(),
        &header,
        budget,
        boundary,
        // A search outcome carries no batch, so no packing trace reaches it.
        None,
    )
}

/// A definition of at most this many lines is shown whole.
const FIND_BODY_WHOLE: usize = 40;
/// The first lines shown of a longer definition, and the fewer a small
/// budget leaves before the card gives up callers.
const FIND_BODY_HEAD: usize = 12;
const FIND_BODY_SHORT: usize = 6;

/// `find`'s card (cheaper-than-plain-tools M2): the header, then `def
/// <path>:<first>-<last> <label>` with its fenced code, one `caller` and one
/// `test` line per using unit (`<path>:<line> in <label>: <line text>`; `use`
/// in place of `caller` for an identifier no definition carries),
/// `rule <file>:<line>: <text>` for each ownership line and `also
/// <path>:<line> <label>: <line text>` for the other hits. The header counts
/// every caller and test found, listed or not. The second line is the scope:
/// `scope: <relation>[ · <row>] · <n> indexed files[, <m> unindexed read] ·
/// complete:true`, or `complete:false - <reason>` with the count of further
/// reasons; `absent:` follows when a certified card found no caller. A
/// definition longer than
/// [`FIND_BODY_WHOLE`] lines shows its first lines, then `(+<n> more lines)`.
/// Under a small budget the code gives way first, then the other hits, then
/// the lists are shortened; the header alone must fit.
pub fn pack_find(
    outcome: &crate::store::FindOutcome,
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    let f = &outcome.freshness;
    let site = |kind: &str, site: &crate::store::FindSite, inside: bool| {
        format!(
            "{kind} {}:{} {}{}: {}\n",
            single_line(&site.path),
            site.line,
            if inside { "in " } else { "" },
            single_line(&site.label),
            single_line(&site.text)
        )
    };
    // The word for a non-test site: a caller of the named definition, or a
    // use of an identifier no definition carries.
    let kind = match outcome.sites {
        crate::store::FindSites::None => None,
        crate::store::FindSites::Callers => Some("caller"),
        crate::store::FindSites::Uses => Some("use"),
    };
    let body_lines = outcome
        .def
        .as_ref()
        .map_or(0, |def| def.body.split_inclusive('\n').count());
    // (body lines, callers, tests, rules, other hits) of one trial.
    let render = |shape: (usize, usize, usize, usize, usize),
                  at_budget: usize,
                  limited_by: BudgetLimiter|
     -> (String, Option<SourceHandle>) {
        let (body, callers, tests, rules, also) = shape;
        let mut text = header_prefix(
            "find",
            None,
            f.source_revision,
            &f.scan_state,
            f.pending_sources,
            at_budget,
            limited_by,
        );
        if let Some(kind) = kind {
            let _ = write!(
                text,
                " · {kind}s:{} · tests:{}",
                outcome.callers.len() + outcome.more_callers,
                outcome.tests.len() + outcome.more_tests
            );
        }
        if outcome.stale > 0 {
            let _ = write!(text, " · stale:{}", outcome.stale);
        }
        if outcome.candidates_full {
            text.push_str(" · candidates:full");
        }
        text.push('\n');
        // The scope line: complete only when nothing found is left off this
        // shape of the card.
        let scope = &outcome.scope;
        let hidden = (outcome.callers.len() - callers)
            + outcome.more_callers
            + (outcome.tests.len() - tests)
            + outcome.more_tests;
        let mut gaps: Vec<String> = scope.gaps.clone();
        if hidden > 0 && scope.name.is_some() {
            gaps.push(format!("{hidden} more are not shown"));
        }
        let _ = write!(text, "scope: {}", scope.relation);
        if let Some(row) = scope.row {
            let _ = write!(text, " · {row}");
        }
        let _ = write!(text, " · {} indexed files", scope.indexed);
        if let Some(unindexed) = scope.unindexed {
            let _ = write!(text, ", {unindexed} unindexed read");
        }
        match gaps.split_first() {
            None => text.push_str(" · complete:true\n"),
            Some((first, rest)) => {
                let _ = write!(text, " · complete:false - {}", single_line(first));
                if !rest.is_empty() {
                    let _ = write!(text, " (+{} more reasons)", rest.len());
                }
                text.push('\n');
            }
        }
        let mut span = None;
        if let Some(def) = &outcome.def {
            let _ = writeln!(
                text,
                "def {}:{}-{} {}",
                single_line(&def.handle.path),
                def.start_line,
                def.end_line,
                single_line(&def.label)
            );
            if body > 0 {
                let shown: usize = def
                    .body
                    .split_inclusive('\n')
                    .take(body)
                    .map(str::len)
                    .sum();
                text.push_str(&fenced(&def.body[..shown], None));
                if body < body_lines {
                    let _ = writeln!(text, "(+{} more lines)", body_lines - body);
                }
                span = Some(SourceHandle {
                    end: def.handle.start + shown as u64,
                    ..def.handle.clone()
                });
            }
        }
        let list = |text: &mut String,
                    kind: &str,
                    sites: &[crate::store::FindSite],
                    shown: usize,
                    more: usize| {
            for entry in sites.iter().take(shown) {
                text.push_str(&site(kind, entry, true));
            }
            let rest = sites.len().saturating_sub(shown) + more;
            if rest > 0 {
                let _ = writeln!(text, "(+{rest} more {kind}s)");
            }
        };
        if gaps.is_empty()
            && outcome.sites == crate::store::FindSites::Callers
            && outcome.callers.is_empty()
            && outcome.tests.is_empty()
            && let Some(name) = &scope.name
        {
            let _ = writeln!(
                text,
                "absent: no walked file writes `{}` outside its definition",
                single_line(name)
            );
        }
        list(
            &mut text,
            kind.unwrap_or("caller"),
            &outcome.callers,
            callers,
            outcome.more_callers,
        );
        list(&mut text, "test", &outcome.tests, tests, outcome.more_tests);
        for rule in outcome.rules.iter().take(rules) {
            let _ = writeln!(
                text,
                "rule {}:{}: {}",
                single_line(&rule.path),
                rule.line,
                single_line(&rule.text)
            );
        }
        for entry in outcome.also.iter().take(also) {
            text.push_str(&site("also", entry, false));
        }
        (text, span)
    };
    let (callers, tests, rules, also) = (
        outcome.callers.len(),
        outcome.tests.len(),
        outcome.rules.len(),
        outcome.also.len(),
    );
    let whole = if body_lines <= FIND_BODY_WHOLE {
        body_lines
    } else {
        FIND_BODY_HEAD
    };
    let short = FIND_BODY_SHORT.min(body_lines);
    let mut shapes = vec![
        (whole, callers, tests, rules, also),
        (FIND_BODY_HEAD.min(body_lines), callers, tests, rules, also),
        (short, callers, tests, rules, also),
        (short, callers, tests, rules, 0),
        (short, callers.min(6), tests.min(2), rules.min(4), 0),
        (
            3.min(body_lines),
            callers.min(3),
            tests.min(1),
            rules.min(2),
            0,
        ),
        (
            1.min(body_lines),
            callers.min(1),
            tests.min(1),
            rules.min(1),
            0,
        ),
        (0, 0, 0, 0, 0),
    ];
    shapes.dedup();
    let mut packed = BudgetedText::new(budget, boundary);
    for shape in shapes {
        let (text, span) = render(shape, budget.tokens, budget.limited_by);
        if packed.try_accept(text) {
            let (body, c, t, r, a) = shape;
            let omitted = (callers - c) + (tests - t) + (rules - r) + (also - a);
            let mut result = packed.finish(omitted, omitted > 0 || body < body_lines);
            result.source_spans = span.into_iter().collect();
            return Ok(result);
        }
    }
    Err(too_small(budget.tokens, &|shown, limited_by| {
        render((0, 0, 0, 0, 0), shown, limited_by).0
    }))
}

/// 008 memory search: the v2 header exactly as `search` builds it (from the
/// same final read) except segment 1 names `foundry memory`, then one
/// compact `mem:` line per validated hit, ladder-packed like search's
/// locator lines. No hits → header only.
pub fn pack_memory_search(
    outcome: &crate::memory::MemorySearchOutcome,
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    let items: Vec<Vec<String>> = outcome
        .hits
        .iter()
        .map(|hit| vec![memory_line(hit)])
        .collect();
    let f = &outcome.freshness;
    let header = HeaderV2 {
        task_view: None,
        op: "memory",
        roots: None,
        revision: f.source_revision,
        scan_state: &f.scan_state,
        pending: f.pending_sources,
        lists: true,
        capped: 0,
        stale: outcome.stale_candidates,
        candidates_full: outcome.candidates_full,
        semantic: None,
        route: None,
        defs: None,
        doors: None,
        anchored: false,
    };
    pack(
        &items,
        &[],
        TailLines::none(),
        &header,
        budget,
        boundary,
        None,
    )
}

/// One compact memory line (008): `mem:<id>@r<revision> [links:<status>]
/// <author>: <first line>`. The status marker is always present — `none`
/// for an unlinked record — naming the link statuses of the snapshot the
/// hit was validated in (no revalidation happened for the statement
/// itself). The first line is the record text's first line cut at a UTF-8
/// boundary to at most 120 bytes; author and first line are single-line
/// fields, so stored text cannot forge headers, items or fences. The whole
/// line is one unit: no status can be clipped off independently of it.
pub fn memory_line(hit: &crate::memory::MemoryHit) -> String {
    let first = hit.text.split('\n').next().unwrap_or("");
    let first = first.strip_suffix('\r').unwrap_or(first);
    let mut cut = first.len().min(crate::memory::MEM_FIRST_LINE_BYTES);
    while !first.is_char_boundary(cut) {
        cut -= 1;
    }
    format!(
        "mem:{}@r{} [links:{}] {}: {}\n",
        hit.id,
        hit.revision,
        hit.links_status(),
        single_line(&hit.author),
        single_line(&first[..cut])
    )
}

const EXCERPT_BYTES: usize = 160;

/// One search locator line (context-v2 § Search locator lines),
/// `<handle> L<best> <label>: <excerpt>`, where `best` is the delivery
/// unit's best line and `quote` its [`excerpt`]. Search hits and an
/// anchored context's directory lines share it.
fn locator(handle: &SourceHandle, best: u64, label: &str, quote: &str) -> String {
    let label = single_line(label);
    format!("{} L{best} {label}: {quote}\n", handle.to_v2())
}

/// One door line (context-v2 § Doors): `<handle> L<line> in <label>:
/// <excerpt>` for a file's first site - the enclosing unit's handle, the
/// site's line and at most 160 bytes of it under the locator excerpt rules -
/// suffixed ` (+<n>)` when the file has `n` more sites and ` [approx]` for an
/// approximate door.
fn door_line(door: &crate::store::DoorLine, approx: bool) -> String {
    let mut line = format!(
        "{} L{} in {}: {}",
        door.unit.to_v2(),
        door.line,
        single_line(&door.label),
        excerpt(&door.text, door.line, door.line)
    );
    if door.more > 0 {
        line.push_str(&format!(" (+{})", door.more));
    }
    if approx {
        line.push_str(" [approx]");
    }
    line.push('\n');
    line
}

/// The best line of a delivery unit's `text`, whose first line is
/// `start_line`, without its LF or CRLF terminator and leading whitespace,
/// cut at a UTF-8 boundary to at most 160 bytes with `…` appended when cut,
/// single-line.
fn excerpt(text: &str, start_line: u64, best: u64) -> String {
    let index = best.saturating_sub(start_line) as usize;
    let line = text.split_inclusive('\n').nth(index).unwrap_or("");
    let line = line
        .strip_suffix('\n')
        .map_or(line, |l| l.strip_suffix('\r').unwrap_or(l))
        .trim_start();
    if line.len() <= EXCERPT_BYTES {
        single_line(line)
    } else {
        let mut cut = EXCERPT_BYTES;
        while !line.is_char_boundary(cut) {
            cut -= 1;
        }
        format!("{}…", single_line(&line[..cut]))
    }
}

/// The `foundry references` header (context-v2 § Header line): segments 1-5,
/// 7, 9 and 10 keep their meanings; 12 `examined`, 13 `unresolved` (only when
/// positive) and 14 `coverage` are references-only. There is no `shown`,
/// `capped` or `graph` segment.
struct ReferencesHeader<'a> {
    /// The per-root segments of a multi-root owner (007); they replace the
    /// single-root `r<rev>`/`scan:`/`pending:` segments.
    roots: Option<&'a [RootHeader]>,
    revision: u64,
    scan_state: &'a str,
    pending: u64,
    stale: usize,
    candidates_full: bool,
    examined: usize,
    unresolved: usize,
    coverage: &'static str,
}

impl ReferencesHeader<'_> {
    fn line(&self, budget: usize, limited_by: BudgetLimiter, omitted: usize) -> String {
        let mut line = header_prefix(
            "references",
            self.roots,
            self.revision,
            self.scan_state,
            self.pending,
            budget,
            limited_by,
        );
        if omitted > 0 {
            let _ = write!(line, " · omitted:{omitted}");
        }
        if self.stale > 0 {
            let _ = write!(line, " · stale:{}", self.stale);
        }
        if self.candidates_full {
            line.push_str(" · candidates:full");
        }
        let _ = write!(line, " · examined:{}", self.examined);
        if self.unresolved > 0 {
            let _ = write!(line, " · unresolved:{}", self.unresolved);
        }
        let _ = writeln!(line, " · coverage:{}", self.coverage);
        line
    }
}

/// 005 `references` text: the header, one line per reference in
/// `(path, start, end)` order, `<handle> L<line> in <kind> <qualified name>`,
/// then `next: after=<path>#<start>-<end>` while references remain. The
/// delivered lines are always a bounded PREFIX of the outcome's lines: every
/// record is its own page unit, so a prefix may end anywhere (including
/// between references sharing one `(path, start)` — the cursor's `end`
/// disambiguates) and no undelivered record is ever skipped. If lines exist
/// but not even the first fits, the answer is `budget_too_small` with a
/// sufficient budget - never an unchanged continuation.
pub fn pack_references(
    outcome: &ReferencesOutcome,
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    pack_references_impl(outcome, None, budget, boundary)
}

/// The multi-root form of [`pack_references`] (007): the header names every
/// listed root's own revision, or the coverage of a root that cannot serve,
/// exactly as `retrieve` does; the references and the cursor are unchanged.
pub fn pack_references_roots(
    outcome: &ReferencesOutcome,
    roots: &[RootHeader],
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    pack_references_impl(outcome, Some(roots), budget, boundary)
}

fn pack_references_impl(
    outcome: &ReferencesOutcome,
    roots: Option<&[RootHeader]>,
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    let f = &outcome.freshness;
    let header = ReferencesHeader {
        roots,
        revision: f.source_revision,
        scan_state: &f.scan_state,
        pending: f.pending_sources,
        stale: outcome.stale,
        candidates_full: outcome.candidates_full,
        examined: outcome.examined,
        unresolved: outcome.unresolved,
        coverage: outcome.coverage.as_str(),
    };
    let items = &outcome.items;
    let total = items.len();
    let lines: Vec<String> = items
        .iter()
        .map(|item| {
            format!(
                "{} L{} in {}\n",
                item.unit.to_v2(),
                item.line,
                single_line(&item.label)
            )
        })
        .collect();
    let continuation = |n: usize| -> Option<String> {
        match n {
            0 if total > 0 => None,
            n if n < total => Some(items[n - 1].cursor()),
            _ => outcome.more.then(|| outcome.resume.clone()).flatten(),
        }
    };
    let render = |n: usize, at_budget: usize, limited_by: BudgetLimiter| {
        let mut text = header.line(at_budget, limited_by, total - n);
        for line in &lines[..n] {
            text.push_str(line);
        }
        if let Some(cursor) = continuation(n) {
            text.push_str(&format!("next: after={cursor}\n"));
        }
        text
    };
    let mut packed = BudgetedText::new(budget, boundary);
    let mut included = 0usize;
    for n in 1..=total {
        if !packed.try_accept(render(n, budget.tokens, budget.limited_by)) {
            break;
        }
        included = n;
    }
    // A rejected trial leaves the last accepted prefix, which is final; with
    // no references, the empty page must fit.
    if included == 0 {
        let hint = total.min(1);
        if total > 0 || !packed.try_accept(render(0, budget.tokens, budget.limited_by)) {
            return Err(too_small(budget.tokens, &|b, limited_by| {
                render(hint, b, limited_by)
            }));
        }
    }
    Ok(packed.finish(total - included, included < total || outcome.more))
}

/// The outcome-free sufficient budget for a `references` refusal made before
/// any engine work (a refused session reservation admits no engine work, yet
/// its `budget_exhausted` must carry a hint valid under every limiter label).
/// The size of the first reference line cannot be bounded below the largest
/// budget: its handle carries a source path of up to 4096 bytes - whose
/// token count depends on the characters - the label is a source-derived
/// qualified name, the `next:` cursor repeats the path, and a multi-root
/// owner's header adds one segment per root. So, like the whole-or-nothing
/// outline view, the hint is the largest budget; a reference that cannot fit
/// even that is refused by the packer itself with its real minimum.
pub fn references_refusal_floor() -> usize {
    MAX_BUDGET_TOKENS
}

/// Boundary metadata and endpoint evidence consume the same final allowance.
pub fn pack_boundaries(
    report: &crate::boundary::Relations,
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    let mut report = report.clone();
    let total = report.relations.len();
    loop {
        let text = format!("{}\n", serde_json::to_string(&report)?);
        if count_tokens(&text) <= budget.tokens && boundary(&text) <= BYTE_CAP {
            return Ok(PackedText {
                source_spans: Vec::new(),
                tokens: count_tokens(&text),
                omitted: total - report.relations.len(),
                truncated: report.truncated,
                text,
            });
        }
        if report.relations.pop().is_none() {
            if boundary(&text) > BYTE_CAP {
                return Err(FoundryError::UnsupportedMode(
                    "boundary scope metadata exceeds delivery byte capacity".into(),
                ));
            }
            return Err(FoundryError::BudgetTooSmall {
                minimum_tokens: count_tokens(&text),
            });
        }
        report.truncated = true;
    }
}

fn pack_task_evidence(
    context: &crate::memory::MemoryContext,
    roots: Option<&[RootHeader]>,
    budget: Budget,
    boundary: ByteMeasure,
) -> FResult<PackedText> {
    let plan = context.evidence.as_ref().expect("composition plan");
    let items = &context.batch.items;
    let trace = context.batch.trace.as_ref();
    let forms: Vec<Vec<String>> = items.iter().map(ranked_forms).collect();
    let mut header = context_header(&context.batch, roots, None, false);
    header.task_view = context.task_view.as_ref().map(|v| v.line.as_str());
    header.check_task_capacity(items.len(), budget.limited_by, boundary)?;
    let covers = |selected: &[(usize, usize)], wanted: &SourceHandle| {
        selected.iter().any(|&(i, f)| {
            f == 0
                && items[i].handle.as_ref().is_some_and(|h| {
                    h.workspace_id == wanted.workspace_id
                        && h.sha256 == wanted.sha256
                        && h.path == wanted.path
                        && h.start <= wanted.start
                        && h.end >= wanted.end
                })
        })
    };
    // 009 T005: every tail entry carries its diagnostic identity up front;
    // the enum is borrowed and copyable, so this never allocates off-trace.
    struct ProofTail<'a> {
        line: String,
        required: Vec<SourceHandle>,
        brief: bool,
        id: TailId<'a>,
    }

    /// One proof's final disposition, for its single deferred 009 T005
    /// event: the atomic trial records it, the tail retry may overturn a
    /// refusal, and only then is it emitted.
    #[derive(Clone, Copy)]
    struct ProofVerdict {
        outcome: &'static str,
        reason: Option<&'static str>,
        refusal: Option<bool>,
    }
    let mut tail = Vec::<ProofTail<'_>>::new();
    if let Some(b) = &plan.boundaries {
        for r in &b.relations {
            let consumer = r.consumer.evidence.handle(&b.workspace_id);
            let providers: Vec<_> = r
                .providers
                .iter()
                .map(|p| p.evidence.handle(&b.workspace_id))
                .collect();
            let dependencies: Vec<_> = r
                .providers
                .iter()
                .flat_map(|p| &p.dependencies)
                .map(|s| s.handle(&b.workspace_id))
                .collect();
            let config = b.config.handle(&b.workspace_id);
            let line = format!(
                "task-relationship: {}\n",
                serde_json::json!({"recipe":b.recipe,"evidence":"syntactic","kind":r.kind,"resolution":r.resolution,"key":r.consumer.key,"consumer":consumer.to_v2(),"providers":providers.iter().map(SourceHandle::to_v2).collect::<Vec<_>>(),"dependencies":dependencies.iter().map(SourceHandle::to_v2).collect::<Vec<_>>(),"config":config.to_v2()})
            );
            let mut required = vec![consumer, config];
            required.extend(providers);
            required.extend(dependencies);
            tail.push(ProofTail {
                line,
                required,
                brief: false,
                id: TailId::Proof {
                    kind: "relationship",
                },
            });
        }
    }
    let relationship_count = tail.len();
    for window in &plan.compiler {
        if window.target != Some(crate::graph::TargetResolution::Unique) {
            continue;
        }
        let Some(d) = window.definitions.first() else {
            continue;
        };
        let definition = SourceHandle {
            workspace_id: window.freshness.workspace_id.clone(),
            path: d.path.clone(),
            sha256: d.sha256.clone(),
            start: d.start,
            end: d.end,
        };
        for r in &window.items {
            let Some(edge) = &r.edge_id else {
                continue;
            };
            let occurrence = SourceHandle {
                start: r.start,
                end: r.end,
                ..r.unit.clone()
            };
            let usage = plan
                .reference_uses
                .get(&crate::task_evidence::reference::key(r));
            let call = usage.and_then(|u| u.call.as_ref());
            let test = usage.and_then(|u| u.test.as_ref());
            let line = format!(
                "task-reference: {}\n",
                serde_json::json!({"evidence":"compiler","kind":"references",
                "producer":window.producer,"snapshot":window.snapshot,"edge_id":edge,"occurrence_id":r.occurrence_id,
                "definition":definition.to_v2(),"reference":occurrence.to_v2(),"target":"unique",
                "syntax":{"call":call.map(SourceHandle::to_v2),"test_attribute":test.map(SourceHandle::to_v2),"runtime_call":"unverified","test_execution":"not_observed"}})
            );
            if !tail.iter().any(|existing| existing.line == line) {
                let mut required = vec![definition.clone(), occurrence];
                required.extend(call.cloned());
                required.extend(test.cloned());
                tail.push(ProofTail {
                    line,
                    required,
                    brief: false,
                    id: TailId::Proof { kind: "reference" },
                });
            }
        }
    }
    let compiler_end = tail.len();
    for observed in &plan.observed {
        tail.push(ProofTail {
            line: format!("task-execution: {}\n", serde_json::json!({
                "evidence":"observed_by_producer","kind":observed.observation.edge.kind,
                "provider":observed.observation.provider,"execution":observed.observation.execution,
                "from":observed.from.to_v2(),"to":observed.to.to_v2(),"test":observed.test.to_v2(),
                "requirements":{"ids":plan.observed_requirements(observed),"basis":"explicit_source_link_overlap","satisfied":"not_established"},
                "complete_coverage":false
            })),
            required: vec![observed.from.clone(), observed.to.clone(), observed.test.clone()],
            brief: false,
            id: TailId::Proof {
                kind: "execution",
            },
        });
    }
    let observed_end = tail.len();
    for (definition, alias) in &plan.import_alias_calls {
        tail.push(ProofTail {
            line: format!(
                "task-syntax: {}\n",
                serde_json::json!({
                    "evidence":"syntactic","kind":"import_alias_call_candidate",
                    "resolution":"unresolved","runtime_call":"unverified",
                    "name":alias.name,"alias":alias.alias,
                    "definition":definition.to_v2(),
                    "import":alias.declaration.to_v2(),"call":alias.call.to_v2()
                })
            ),
            required: vec![
                definition.clone(),
                alias.declaration.clone(),
                alias.call.clone(),
            ],
            brief: false,
            id: TailId::Proof { kind: "syntax" },
        });
    }

    let proof_end = tail.len();
    for b in &context.briefs {
        let p = HandleRef::parse(&b.brief.cited_spans[0])?;
        let Some(h) = items.iter().filter_map(|i| i.handle.as_ref()).find(|h| {
            h.workspace_id.starts_with(&p.ws16)
                && h.path == p.path
                && h.sha256.starts_with(&p.sha32)
                && h.start <= p.start
                && h.end >= p.end
        }) else {
            // No composed item covers the citation (composition may have
            // had to truncate the span it cites). The brief never reaches
            // the tail, so its single event is emitted here — trace-gated,
            // with no change to admission or packing.
            if let Some(trace) = trace {
                record_tail(
                    trace,
                    "dropped",
                    Some("unsupported_citation"),
                    None,
                    TailId::Brief {
                        citation: &b.brief.cited_spans[0],
                    },
                );
            }
            continue;
        };
        tail.push(ProofTail {
            line: format!("brief: {}\n", serde_json::to_string(b)?),
            required: vec![SourceHandle {
                start: p.start,
                end: p.end,
                ..h.clone()
            }],
            brief: true,
            id: TailId::Brief {
                citation: &b.brief.cited_spans[0],
            },
        });
    }
    tail.extend(context.hits.iter().map(|h| ProofTail {
        line: memory_line(h),
        required: Vec::new(),
        brief: false,
        id: TailId::Memory {
            id: &h.id,
            revision: h.revision,
        },
    }));
    let render = |selected: &[(usize, usize)], kept: &[usize], tokens, limiter| {
        let mut text = header.line(
            tokens,
            limiter,
            selected.len() + kept.len(),
            items.len() - selected.len(),
        );
        text.push_str(&format!(
            "task-evidence: {}\n",
            plan.report(
                items,
                selected,
                kept.iter().filter(|&&i| tail[i].brief).count(),
                kept.iter().filter(|&&i| i < relationship_count).count(),
                kept.iter()
                    .filter(|&&i| i >= relationship_count && i < compiler_end)
                    .count(),
                kept.iter()
                    .filter(|&&i| i >= compiler_end && i < observed_end)
                    .count()
            )
        ));
        for &(i, f) in selected {
            text.push_str(&forms[i][f]);
        }
        for &i in kept {
            text.push_str(&tail[i].line);
        }
        text
    };
    let base = render(&[], &[], MAX_BUDGET_TOKENS, budget.limited_by);
    if boundary(&base) > BYTE_CAP || count_tokens(&base) > MAX_BUDGET_TOKENS {
        return Err(FoundryError::UnsupportedMode("selected task and evidence metadata exceed delivery capacity; explicitly fold or deselect task entries".into()));
    }
    let mut packed = BudgetedText::new(budget, boundary);
    let mut selected = Vec::new();
    let mut kept = Vec::new();
    // 009 T005: one FINAL verdict per proof, emitted once after every
    // retry below — the intermediate atomic trials all still run. The vec
    // exists only under a trace; off-trace the packing is unchanged.
    let mut verdicts: Vec<Option<ProofVerdict>> = if trace.is_some() {
        vec![None; proof_end]
    } else {
        Vec::new()
    };
    // A proof and the source bodies it depends on are one delivery decision.
    // Otherwise unrelated bodies can spend the allowance before the connecting
    // relationship is considered. Only source-backed proofs get this priority;
    // generated briefs and memory still use remaining capacity below.
    for (proof, entry) in tail[..proof_end].iter().enumerate() {
        let required = &entry.required;
        let mut trial = selected.clone();
        let mut supported = true;
        // The bodies this proof alone admits (009 T005); the vec stays empty
        // off-trace.
        let mut admitted: Vec<usize> = Vec::new();
        for handle in required {
            if covers(&trial, handle) {
                continue;
            }
            let body = items
                .iter()
                .enumerate()
                .filter(|(_, item)| matches!(item.forms.first(), Some(RenderedForm::Verbatim(_))))
                .filter(|(_, item)| {
                    item.handle
                        .as_ref()
                        .is_some_and(|h| source_covers(h, handle))
                })
                .min_by_key(|(index, item)| {
                    let h = item.handle.as_ref().expect("covering source");
                    (h.end - h.start, *index)
                });
            let Some((index, _)) = body else {
                supported = false;
                break;
            };
            trial.push((index, 0));
            // 009 T005: only a traced request ever fills this.
            if trace.is_some() {
                admitted.push(index);
            }
        }
        // The proof's verdict is DEFERRED (009 T005): the atomic trial
        // records it, the tail retry below may still overturn a refusal,
        // and only the final disposition is emitted once.
        let verdict = if !supported {
            // No source in the response can cover the proof's requirement;
            // that is an unsupported citation, whatever the budget did.
            ProofVerdict {
                outcome: "dropped",
                reason: Some("unsupported_citation"),
                refusal: None,
            }
        } else {
            trial.sort_unstable();
            kept.push(proof);
            if packed.try_accept(render(&trial, &kept, budget.tokens, budget.limited_by)) {
                selected = trial;
                // The bodies this proof admitted are settled with it.
                if let Some(trace) = trace {
                    for &index in &admitted {
                        record_unit(trace, "selected", None, None, &items[index], 0);
                    }
                }
                ProofVerdict {
                    outcome: "selected",
                    reason: None,
                    refusal: None,
                }
            } else {
                kept.pop();
                ProofVerdict {
                    outcome: "dropped",
                    reason: Some("budget"),
                    refusal: packed.last_refusal,
                }
            }
        };
        if let Some(slot) = verdicts.get_mut(proof) {
            *slot = Some(verdict);
        }
    }
    for (i, forms) in forms.iter().enumerate() {
        if selected.iter().any(|&(index, _)| index == i) {
            continue;
        }
        // The bound that refused the first rung, when the descent began
        // there (009 T005).
        let mut first_refusal = None;
        let mut accepted = None;
        for f in 0..forms.len() {
            let position = selected.partition_point(|&(index, _)| index < i);
            selected.insert(position, (i, f));
            if packed.try_accept(render(&selected, &kept, budget.tokens, budget.limited_by)) {
                accepted = Some(f);
                break;
            }
            selected.remove(position);
            if first_refusal.is_none() {
                first_refusal = packed.last_refusal;
            }
        }
        if let Some(trace) = trace {
            match accepted {
                Some(0) => record_unit(trace, "selected", None, None, &items[i], 0),
                Some(f) => record_unit(
                    trace,
                    "shortened",
                    Some("budget"),
                    first_refusal,
                    &items[i],
                    f,
                ),
                None => record_unit(
                    trace,
                    "dropped",
                    Some("budget"),
                    packed.last_refusal,
                    &items[i],
                    forms.len().saturating_sub(1),
                ),
            }
        }
    }
    // Each admission used the full renderer, including proof metadata, and a
    // rejected one restores the last accepted state (`selected` stays sorted:
    // proof trials are sorted, bodies insert at their position), so that
    // rendering is final. Never drop a required body to repair an overfull
    // header after the fact. With nothing admitted, the bare response must fit.
    if selected.is_empty()
        && kept.is_empty()
        && !packed.try_accept(render(&[], &[], budget.tokens, budget.limited_by))
    {
        return Err(too_small(budget.tokens, &|t, l| render(&[], &[], t, l)));
    }
    for (i, entry) in tail.iter().enumerate() {
        if kept.contains(&i) || !entry.required.iter().all(|h| covers(&selected, h)) {
            // 009 T005: a tail entry whose citation is not delivered is an
            // unsupported citation — never relabeled budget. Proofs already
            // carry their deferred verdict; briefs and memory report here.
            if i >= proof_end
                && !kept.contains(&i)
                && let Some(trace) = trace
            {
                record_tail(
                    trace,
                    "dropped",
                    Some("unsupported_citation"),
                    None,
                    entry.id,
                );
            }
            continue;
        }
        kept.push(i);
        if !packed.try_accept(render(&selected, &kept, budget.tokens, budget.limited_by)) {
            kept.pop();
            if i < proof_end {
                // The retried proof was refused again: this, not the
                // atomic trial above, is its settled refusal.
                if let Some(verdict) = verdicts.get_mut(i) {
                    *verdict = Some(ProofVerdict {
                        outcome: "dropped",
                        reason: Some("budget"),
                        refusal: packed.last_refusal,
                    });
                }
            } else if let Some(trace) = trace {
                record_tail(
                    trace,
                    "dropped",
                    Some("budget"),
                    packed.last_refusal,
                    entry.id,
                );
            }
        } else if i < proof_end {
            // A refused proof whose bodies the ladder later admitted: the
            // retry settled it as selected.
            if let Some(verdict) = verdicts.get_mut(i) {
                *verdict = Some(ProofVerdict {
                    outcome: "selected",
                    reason: None,
                    refusal: None,
                });
            }
        } else if let Some(trace) = trace {
            record_tail(trace, "selected", None, None, entry.id);
        }
    }
    // 009 T005: exactly one settled verdict per identified proof, after
    // every retry: its kind, a stable key over its already-built record and
    // the source citations it requires. No rendered response is parsed.
    if let Some(trace) = trace {
        for (entry, verdict) in tail[..proof_end].iter().zip(&verdicts) {
            let Some(verdict) = *verdict else { continue };
            let mut event = serde_json::json!({
                "stage": "packing", "outcome": verdict.outcome, "form": "line",
                "proof": match entry.id {
                    TailId::Proof { kind } => kind,
                    _ => "proof",
                },
                "proof_key": crate::digest(entry.line.as_bytes()),
                "requires": entry.required,
            });
            if let Some(reason) = verdict.reason {
                event["reason"] = Value::String(reason.into());
            }
            if let Some(byte) = verdict.refusal {
                event["limiter"] = Value::String(if byte { "byte" } else { "token" }.into());
            }
            trace.record(event);
        }
    }
    let omitted = items.len() - selected.len();
    let truncated = omitted > 0 || selected.iter().any(|&(_, f)| f > 0) || plan.discovery_limited;
    let mut result = packed.finish(omitted, truncated);
    result.source_spans = selected
        .iter()
        .filter_map(|&(i, f)| form_source(&items[i], f))
        .collect();
    Ok(result)
}
