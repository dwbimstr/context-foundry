//! A notebook-scoped view of recorded dependencies. Passage numbers are local
//! to this reply and index the originals array. Nothing is written on read.
use super::*;

const BRIEF_BYTES: usize = 4096;
/// `omitted` lists at most this many rows within this many bytes, then
/// gives `omitted_count`, so the rows never crowd out a feature.
const OMITTED_ROWS: usize = 8;
const OMITTED_BYTES: usize = 1024;
const TITLE_BYTES: usize = 128;
const REASONS: usize = 4;
/// A copy's approval names its reviewer within these serialized bytes,
/// marked `reviewer_complete:false` when cut. The brief leaves out the
/// approval's provenance: `memory archive_status` returns the whole receipt.
const COPY_REVIEWER_BYTES: usize = 64;
/// The page that carries `copy` keeps this many bytes for `,"copy":{..}`
/// whatever the copy's state, so page boundaries never depend on it: the
/// 8-byte key prefix and the largest copy, 347 bytes (longest accepted ID,
/// largest revisions, cut reviewer).
const COPY_RESERVE: usize = 355;
/// `,"copy_follows":true`: a page before the one that carries `copy` says so.
const COPY_FOLLOWS: usize = 20;

/// The longest prefix of `text` whose JSON string body fits `bytes`, and
/// whether it was cut.
fn json_prefix(text: &str, bytes: usize) -> (&str, bool) {
    let mut used = 0;
    for (at, c) in text.char_indices() {
        used += match c {
            '"' | '\\' | '\n' | '\r' | '\t' | '\u{8}' | '\u{c}' => 2,
            c if c < ' ' => 6,
            c => c.len_utf8(),
        };
        if used > bytes {
            return (&text[..at], true);
        }
    }
    (text, false)
}

/// The archive guard's facts for one named copy: its ID, revision, status
/// and stored approval (revision and reviewer), or `not_live`. A fact for
/// the reader; it names no feature and permits nothing.
fn copy_facts(id: &str, state: Option<Value>) -> Value {
    let Some(state) = state else {
        return json!({"id":id,"status":"not_live"});
    };
    let approval = state["approval"].as_object().map(|stored| {
        let reviewer = stored["reviewer"].as_str().unwrap_or_default();
        let (kept, cut) = json_prefix(reviewer, COPY_REVIEWER_BYTES);
        let mut out = json!({"revision":stored["revision"],"reviewer":kept});
        if cut {
            out["reviewer_complete"] = json!(false);
        }
        out
    });
    json!({"id":id,"revision":state["revision"],"status":state["status"],"approval":approval})
}

/// The action a feature's statuses point to, in delivery order, and one to
/// four `{entry_id, why}` reasons. A derived label: it changes no status and
/// permits nothing. `stale_links` names claims whose own code links are not
/// fresh, which the feature shows only with `include_code`.
fn feature_action(feature: &Value, stale_links: &[String]) -> (&'static str, Vec<Value>) {
    let reason = |entry: &Value, why: &str| json!({"entry_id":entry,"why":why});
    let claims = feature["claims"].as_array().expect("constructed claims");
    let mut reasons = Vec::new();
    for claim in claims.iter().filter(|c| c["status"] == "needs_review") {
        let entry = &claim["entry_id"];
        let supports = claim["supports"].as_array().expect("constructed supports");
        if supports.iter().any(|s| s["status"] != "current") {
            reasons.push(reason(entry, "support_changed"));
        }
        if stale_links.iter().any(|id| *entry == **id) {
            reasons.push(reason(entry, "link_not_fresh"));
        }
        let dependency = claim["dependency"]["status"].as_str();
        if let Some(why @ ("decision_changed" | "decision_source_changed")) = dependency {
            reasons.push(reason(entry, why));
        }
    }
    let action = if !reasons.is_empty() {
        "needs_decision"
    } else {
        let questions = feature["feature_decisions_and_questions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|row| row["kind"] == "question");
        reasons.extend(questions.map(|q| reason(&q["entry_id"], "open_question")));
        if !reasons.is_empty() {
            "needs_person"
        } else {
            // Re-cited supports come first, so the cut to four reasons never
            // drops the passage pair that shows what changed.
            let mut unrevised = Vec::new();
            for claim in claims {
                let entry = &claim["entry_id"];
                let before = reasons.len();
                let supports = claim["supports"].as_array().expect("constructed supports");
                for support in supports {
                    if let Some(previous) = support.get("previous_original") {
                        let mut revised = reason(entry, "support_revised_and_recited");
                        revised["original"] = support["original"].clone();
                        revised["previous_original"] = previous.clone();
                        reasons.push(revised);
                    }
                }
                if reasons.len() == before {
                    unrevised.push(reason(entry, "supports_current"));
                }
            }
            reasons.extend(unrevised);
            "stands"
        }
    };
    reasons.truncate(REASONS);
    (action, reasons)
}

fn action_rank(action: &Value) -> u8 {
    match action.as_str() {
        Some("needs_decision") => 0,
        Some("needs_person") => 1,
        _ => 2,
    }
}

fn fits(page: &Value) -> FResult<bool> {
    fits_with(page, 0)
}

fn fits_with(page: &Value, reserved: usize) -> FResult<bool> {
    Ok(crate::json_len(page)? + reserved < BRIEF_BYTES)
}

/// `{source_revision}.{digest}/{offset}`: a malformed cursor is an invalid
/// argument, one from another snapshot or request a conflict.
fn cursor_offset(cursor: &str, scope: &str) -> FResult<usize> {
    let malformed = || invalid("use the change_brief cursor");
    let (given, position) = cursor.split_once('/').ok_or_else(malformed)?;
    let (revision, digest) = given.split_once('.').ok_or_else(malformed)?;
    if revision.is_empty()
        || !revision.bytes().all(|b| b.is_ascii_digit())
        || !crate::is_lower_hex(digest, 64)
        || position.is_empty()
        || !position.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(malformed());
    }
    let offset = position.parse().map_err(|_| malformed())?;
    if given != scope {
        return Err(FoundryError::Conflict(
            "notebook or sources changed; restart change_brief".into(),
        ));
    }
    Ok(offset)
}

/// Deliver a feature too large for an empty page with its claims only.
fn claims_only(feature: &mut Value) -> bool {
    let fields = feature.as_object_mut().expect("constructed feature");
    let left_out = fields
        .get("feature_decisions_and_questions")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    if left_out == 0 {
        return false;
    }
    fields.remove("feature_decisions_and_questions");
    fields.insert("claims_only".into(), Value::Bool(true));
    fields.insert("left_out".into(), json!(left_out));
    true
}

/// A feature that cites the notebook, and its `omitted` row.
struct Linked {
    task: Task,
    row: Value,
}

/// A packed page: the features it consumed end at `end`; `oversized` and
/// `shortened` carry over to later pages, which cannot end complete.
struct Page {
    value: Value,
    end: usize,
    oversized: Vec<usize>,
    shortened: bool,
}

struct Brief<'a> {
    tx: &'a redb::ReadTransaction,
    notebook: &'a Task,
    linked: &'a [Linked],
    reader_view: bool,
    include_code: bool,
    scope: &'a str,
    notebook_rows: Vec<Value>,
    /// Bytes page 1 keeps for `copy` when no page has room for it beside
    /// its plain features (0 otherwise).
    copy_reserve: usize,
    /// Bytes every page keeps for `copy_follows` (0 without `memory_id`).
    page_reserve: usize,
    control: &'a Control,
}

impl Brief<'_> {
    fn fits(&self, first: bool, page: &Value) -> FResult<bool> {
        let copy = if first { self.copy_reserve } else { 0 };
        fits_with(page, copy.max(self.page_reserve))
    }

    /// Page 1 alone, or with `all` every page in order; a later page starts
    /// where the one before ended.
    fn pages(&self, all: bool) -> FResult<Vec<Page>> {
        let mut pages = vec![self.pack(true, 0, &[], false)?];
        loop {
            let last = pages.last().expect("page 1");
            if !all || last.end >= self.linked.len() {
                break;
            }
            let next = self.pack(false, last.end, &last.oversized, last.shortened)?;
            // Only page 1 beside a copy reservation may deliver nothing.
            if next.end <= last.end {
                return Err(invalid("change_brief page delivers no feature"));
            }
            pages.push(next);
        }
        Ok(pages)
    }

    /// Whether `feature` alone fits an empty later page starting at `index`.
    fn fits_later(
        &self,
        index: usize,
        feature: &Value,
        originals: &[Value],
        oversized: &[usize],
        shortened: bool,
    ) -> FResult<bool> {
        let page = self.render(
            false,
            0,
            std::slice::from_ref(feature),
            originals,
            index + 1,
            oversized,
            shortened,
        )?;
        self.fits(false, &page)
    }

    /// Pack page 1 (`first`) or the later page starting at feature `start`.
    /// Page 1 also carries the notebook's own decisions and questions; they
    /// are cut, last first, only when they leave room for no feature. A
    /// feature too large for a page without them is marked oversized instead
    /// and cuts nothing.
    fn pack(
        &self,
        first: bool,
        start: usize,
        oversized: &[usize],
        shortened: bool,
    ) -> FResult<Page> {
        let rows = if first { self.notebook_rows.len() } else { 0 };
        for keep in (0..=rows).rev() {
            if let Some(page) = self.fill(first, start, keep, oversized, shortened)? {
                return Ok(page);
            }
        }
        Err(invalid("change_brief page header exceeds 4096 bytes"))
    }

    fn fill(
        &self,
        first: bool,
        start: usize,
        keep: usize,
        oversized: &[usize],
        shortened: bool,
    ) -> FResult<Option<Page>> {
        let mut features = Vec::new();
        let mut originals = Vec::new();
        let mut oversized = oversized.to_vec();
        let mut shortened = shortened;
        let mut end = start;
        let mut value = self.render(
            first, keep, &features, &originals, end, &oversized, shortened,
        )?;
        if !self.fits(first, &value)? {
            return Ok(None);
        }
        // Page 1 with a copy reservation closes before a first feature that
        // fits only a later empty page, so the copy never shortens one.
        let defer = first && self.copy_reserve > 0;
        for index in start..self.linked.len() {
            let mark = originals.len();
            let mut feature = self
                .notebook
                .brief_feature(
                    self.tx,
                    &self.linked[index].task,
                    self.reader_view,
                    self.include_code,
                    &mut originals,
                    &features,
                    self.control,
                )?
                .expect("a linked feature in the same snapshot");
            features.push(feature);
            let page = self.render(
                first,
                keep,
                &features,
                &originals,
                index + 1,
                &oversized,
                shortened,
            )?;
            if self.fits(first, &page)? {
                (value, end) = (page, index + 1);
                continue;
            }
            feature = features.pop().expect("the feature just placed");
            if !features.is_empty()
                || defer && self.fits_later(index, &feature, &originals, &oversized, shortened)?
            {
                break;
            }
            // Nothing is on this page yet: shorten the feature to its claims.
            let shorter = claims_only(&mut feature);
            if shorter {
                features.push(feature);
                let page = self.render(
                    first,
                    keep,
                    &features,
                    &originals,
                    index + 1,
                    &oversized,
                    true,
                )?;
                if self.fits(first, &page)? {
                    (value, end, shortened) = (page, index + 1, true);
                    continue;
                }
                feature = features.pop().expect("the feature just placed");
                if defer && self.fits_later(index, &feature, &originals, &oversized, true)? {
                    break;
                }
            }
            // Cut notebook rows only when that makes room for this feature;
            // one too large even for a page without them is oversized now.
            if keep > 0 {
                features.push(feature);
                let alone = self.render(
                    first,
                    0,
                    &features,
                    &originals,
                    index + 1,
                    &oversized,
                    shortened || shorter,
                )?;
                features.pop();
                if self.fits(first, &alone)? {
                    return Ok(None);
                }
            }
            originals.truncate(mark);
            oversized.push(index);
            let page = self.render(
                first,
                keep,
                &features,
                &originals,
                index + 1,
                &oversized,
                shortened,
            )?;
            if !self.fits(first, &page)? {
                return Ok(None);
            }
            (value, end) = (page, index + 1);
        }
        Ok(Some(Page {
            value,
            end,
            oversized,
            shortened,
        }))
    }

    #[allow(clippy::too_many_arguments)]
    fn render(
        &self,
        first: bool,
        keep: usize,
        features: &[Value],
        originals: &[Value],
        end: usize,
        oversized: &[usize],
        shortened: bool,
    ) -> FResult<Value> {
        let notebook = self.notebook;
        let quoted = |row: &&Value| {
            !originals
                .iter()
                .any(|o| o["task_id"] == notebook.task_id && o["entry_id"] == row["entry_id"])
        };
        let (shown, cut) = if first {
            let (shown, cut) = self.notebook_rows.split_at(keep);
            (
                shown.iter().filter(quoted).cloned().collect::<Vec<_>>(),
                cut.iter().filter(quoted).count(),
            )
        } else {
            (Vec::new(), 0)
        };
        let mut features = features.to_vec();
        let mut originals = originals.to_vec();
        if self.reader_view {
            notebook.reader_brief(&mut features, &mut originals);
        }
        let more = end < self.linked.len();
        let complete = !more && oversized.is_empty() && !shortened;
        let mut brief = json!({"workspace_id":notebook.workspace_id,"notebook":notebook.task_id,
            "revision":notebook.revision,"complete":complete,"features":features,"originals":originals});
        if !shown.is_empty() {
            brief["notebook_decisions_and_questions"] = json!(shown);
        }
        if cut > 0 {
            brief["notebook_questions_complete"] = json!(false);
            brief["notebook_questions_left_out"] = json!(cut);
        }
        if more {
            brief["reason"] = json!("linked evidence exceeds 4096 bytes; the brief continues");
            brief["next_after_id"] = json!(format!("{}/{end}", self.scope));
            brief["next"] = json!(
                "Send the same request with after_id set to next_after_id. omitted names the features still to come."
            );
        } else if !complete {
            brief["reason"] = json!(if oversized.is_empty() {
                "a linked feature was delivered with its claims only"
            } else {
                "a linked feature exceeds 4096 bytes even as claims"
            });
            brief["next"] = json!(
                "Render each feature marked claims_only or oversized for what this brief left out."
            );
        }
        let rows: Vec<Value> = oversized
            .iter()
            .map(|&i| {
                let mut row = self.linked[i].row.clone();
                row["oversized"] = json!(true);
                row
            })
            .chain(self.linked[end..].iter().map(|l| l.row.clone()))
            .collect();
        if !rows.is_empty() {
            let mut listed = Vec::new();
            let mut bytes = 0;
            for row in &rows {
                if listed.len() == OMITTED_ROWS {
                    break;
                }
                // A row with long IDs lists a prefix of its reasons and
                // counts the rest, so the first row always fits the budget.
                let mut row = row.clone();
                let total = row["reasons"].as_array().map_or(0, Vec::len);
                let mut size = crate::json_len(&row)? + 1;
                while bytes + size > OMITTED_BYTES {
                    let Some(kept) = row["reasons"].as_array_mut().filter(|r| !r.is_empty()) else {
                        break;
                    };
                    kept.pop();
                    let cut = total - kept.len();
                    row["reasons_cut"] = json!(cut);
                    size = crate::json_len(&row)? + 1;
                }
                if bytes + size > OMITTED_BYTES {
                    break;
                }
                bytes += size;
                listed.push(row);
            }
            if listed.len() < rows.len() {
                brief["omitted_count"] = json!(rows.len());
            }
            brief["omitted"] = json!(listed);
        }
        if self.reader_view {
            brief["evidence_key"] = json!({
                "in_notebook":"IDs locate records. These passages use the notebook and revision.",
                "current":"Cited support is current.",
                "actions":"needs_decision: a claim needs review; needs_person: an open question is selected; stands: neither. Derived labels; they permit nothing."
            });
        }
        Ok(brief)
    }
}

fn entry_quote(item: &StoredEntry) -> Value {
    json!({"entry_id":item.entry.id,"quote":prefix(&item.entry.text, BRIEF_BYTES),"author":item.entry.author})
}

fn passage_id(originals: &mut Vec<Value>, passage: &Value) -> usize {
    let mut out = json!({});
    for field in [
        "task_id",
        "entry_id",
        "task_revision",
        "author",
        "source",
        "offset",
        "quote",
        "handle",
        "text",
        "role",
        "original_bytes",
        "quote_complete",
    ] {
        if let Some(value) = passage.get(field) {
            out[field] = value.clone();
        }
    }
    if let Some(index) = originals.iter().position(|saved| saved == &out) {
        return index;
    }
    originals.push(out);
    originals.len() - 1
}

/// Locate a decision already quoted as a claim earlier in this reply, as
/// `[feature, claim]` positions, so a dependency on it is not quoted twice.
/// `relies_on` names another feature, so only earlier features can hold it.
fn earlier_claim(features: &[Value], reference: &DecisionRef) -> Option<[usize; 2]> {
    features.iter().enumerate().find_map(|(index, feature)| {
        if feature["task_id"] != reference.task_id {
            return None;
        }
        let claims = feature["claims"].as_array()?;
        let position = claims
            .iter()
            .position(|c| c["entry_id"] == reference.entry_id)?;
        Some([index, position])
    })
}

fn compact_support(originals: &mut Vec<Value>, evidence: &Value) -> Value {
    let mut out = json!({"status":evidence["status"]});
    if let Some(original) = evidence.get("original") {
        out["original"] = json!(passage_id(originals, original));
    } else {
        out["origin_task_id"] = evidence["origin_task_id"].clone();
        out["origin_entry_id"] = evidence["origin_entry_id"].clone();
    }
    if let Some(current) = evidence.get("current_excerpt") {
        out["current_excerpt"] = json!(passage_id(originals, current));
    }
    if evidence.get("via_decision").is_some() {
        out["via_decision"] = json!(true);
    }
    out
}

// A retired relationship may still lead to the notebook through its old
// decision's citations. Never follow a reused entry ID with a different token.
fn retired_rule(
    tx: &redb::ReadTransaction,
    notebook: &Task,
    reference: &DecisionRef,
    control: &Control,
) -> FResult<Option<Value>> {
    let table = tx.open_table(TASKS)?;
    let Some(raw) = table.get(reference.task_id.as_str())? else {
        return Ok(None);
    };
    let owner = decode(raw.value(), &reference.task_id, &notebook.workspace_id)?;
    let Some(old) = owner
        .entries
        .iter()
        .find(|e| e.entry.id == reference.entry_id)
    else {
        return Ok(None);
    };
    if owner.decision_ref(old)? != *reference
        || (owner.task_id != notebook.task_id
            && !owner
                .active_citations()
                .values()
                .any(|c| c.entry_id == reference.entry_id && c.origin_task_id == notebook.task_id))
    {
        return Ok(None);
    }
    let mut out = json!({"historical":entry_quote(old)});
    let mut last = old;
    while let Some(next) = owner
        .entries
        .iter()
        .find(|e| e.entry.supersedes.as_ref() == Some(&last.entry.id))
    {
        control.check()?;
        last = next;
    }
    if last.entry.id != reference.entry_id && owner.current_decision(&last.entry.id).is_ok() {
        let mut successor = entry_quote(last);
        let stale = source_links(tx, last)?
            .iter()
            .any(|s| s["status"] != "fresh");
        owner.describe_cited_originals(tx, &mut successor, SourceExamples::StatusOnly, control)?;
        if stale {
            successor["source_status"] = json!("needs_review");
        }
        out["successor"] = successor;
    }
    Ok(Some(out))
}

impl SourceCitation {
    fn brief_support(
        &self,
        task: &Task,
        tx: &redb::ReadTransaction,
        originals: &mut Vec<Value>,
    ) -> FResult<Value> {
        let evidence = self.evidence(tx, &task.workspace_id, true)?;
        let mut support = compact_support(originals, &evidence);
        // A withdrawal ends the comparison with previously adopted passages.
        let prior = task
            .source_citations
            .iter()
            .rev()
            .filter(|c| c.revision < self.revision && c.key() == self.key())
            .take_while(|c| c.withdraws.is_none())
            .find(|c| {
                c.origin_entry_id != self.origin_entry_id
                    || c.capture_revision != self.capture_revision
            });
        if let Some(prior) = prior
            && let Some(original) = prior
                .evidence(tx, &task.workspace_id, false)?
                .get("original")
        {
            support["previous_original"] = json!(passage_id(originals, original));
        }
        Ok(support)
    }
}

impl Task {
    fn brief_decisions_and_questions(
        &self,
        tx: &redb::ReadTransaction,
        control: &Control,
        already_quoted: impl Fn(&str) -> bool,
    ) -> FResult<Vec<Value>> {
        let mut entries = Vec::new();
        for item in &self.entries {
            control.check()?;
            let id = &item.entry.id;
            if !matches!(item.entry.kind, Kind::Question | Kind::Decision)
                || !item.view.selected
                || self.superseded(id)
                || self.dismissed.contains(id)
                || already_quoted(id)
            {
                continue;
            }
            let mut row = entry_quote(item);
            row["kind"] = json!(item.entry.kind);
            if source_links(tx, item)?
                .iter()
                .any(|s| s["status"] != "fresh")
            {
                row["source_status"] = json!("needs_review");
            }
            if item.entry.kind == Kind::Decision {
                self.describe_cited_originals(tx, &mut row, SourceExamples::StatusOnly, control)?;
            }
            entries.push(row);
        }
        Ok(entries)
    }

    // In a handoff the notebook is an address. Quote a saved constraint beside
    // its feature, and spend the byte budget on evidence rather than repeated
    // record addresses. Passage indices, offsets and quoted bytes stay stable.
    fn reader_brief(&self, features: &mut [Value], originals: &mut [Value]) {
        for feature in features {
            if feature["feature_decisions_and_questions"]
                .as_array()
                .is_some_and(Vec::is_empty)
            {
                feature
                    .as_object_mut()
                    .expect("constructed feature")
                    .remove("feature_decisions_and_questions");
            }
            let claims = feature["claims"]
                .as_array_mut()
                .expect("constructed claims");
            for claim in claims {
                if let Some(dependency) = claim.get_mut("dependency").and_then(Value::as_object_mut)
                    && dependency.contains_key("original")
                {
                    dependency.remove("task_id");
                    dependency.remove("entry_id");
                }
            }
        }
        let mut first_passage = BTreeMap::new();
        for (index, passage) in originals.iter_mut().enumerate() {
            if passage["task_id"] != self.task_id || passage["task_revision"] != self.revision {
                continue;
            }
            let Some(id) = passage["entry_id"].as_str().map(str::to_owned) else {
                continue;
            };
            let fields = passage.as_object_mut().expect("constructed passage");
            fields.remove("task_id");
            fields.remove("task_revision");
            if let Some(first) = first_passage.get(&id) {
                fields.remove("author");
                fields.remove("source");
                fields.remove("entry_id");
                fields.insert("same_source_as".into(), json!(first));
            } else {
                first_passage.insert(id, index);
                fields.insert("in_notebook".into(), Value::Bool(true));
            }
        }
    }

    /// One linked feature of this notebook as a brief row, or `None` when
    /// none of its claims cites the notebook. Passages are appended to
    /// `originals` only, so a caller rolls a feature back by truncation.
    /// `on_page` holds the features already placed on the same page.
    #[allow(clippy::too_many_arguments)]
    fn brief_feature(
        &self,
        tx: &redb::ReadTransaction,
        task: &Task,
        reader_view: bool,
        include_code: bool,
        originals: &mut Vec<Value>,
        on_page: &[Value],
        control: &Control,
    ) -> FResult<Option<Value>> {
        let active = task.active_citations();
        let mut claims = Vec::new();
        let mut stale_links = Vec::new();
        for item in &task.entries {
            control.check()?;
            let id = &item.entry.id;
            if !item.view.selected || task.superseded(id) || task.dismissed.contains(id) {
                continue;
            }
            if !claim(item) {
                continue;
            }
            let direct: Vec<_> = active
                .values()
                .copied()
                .filter(|link| link.entry_id == *id)
                .collect();
            let reference = item.entry.relies_on.as_deref();
            let (dependency, inherited) = match reference {
                Some(reference) => decision_supports(tx, &self.workspace_id, reference, control)?,
                None => (Value::Null, Vec::new()),
            };
            let retired = match reference {
                Some(r) if dependency["status"] == "decision_changed" => {
                    retired_rule(tx, self, r, control)?
                }
                _ => None,
            };
            if !direct
                .iter()
                .any(|link| link.origin_task_id == self.task_id)
                && retired.is_none()
                && reference.is_none_or(|r| r.task_id != self.task_id)
                && !inherited
                    .iter()
                    .any(|(s, _)| s["origin_task_id"] == self.task_id)
            {
                continue;
            }
            let mut row = entry_quote(item);
            if reader_view {
                for assertion in &item.entry.assertions {
                    let relation = match assertion.relation {
                        Relation::Equals => "equals",
                        Relation::NotEquals => "not_equals",
                    };
                    row["asserted"][relation][&assertion.key] = json!(assertion.value);
                }
            }
            let links = source_links(tx, item)?;
            let mut changed = links.iter().any(|link| link["status"] != "fresh");
            if changed {
                stale_links.push(id.clone());
            }
            if include_code && !links.is_empty() {
                row["source_links"] = json!(links);
            }
            if let Some(r) = reference {
                changed |= dependency["status"] != "current";
                let mut via = json!({"task_id":r.task_id,"entry_id":r.entry_id,"status":dependency["status"]});
                if let Some(rule) = dependency.get("decision") {
                    match earlier_claim(on_page, r) {
                        Some(position) => via["claim"] = json!(position),
                        None => via["original"] = json!(passage_id(originals, rule)),
                    }
                    if include_code
                        && let Some(links) =
                            rule["source_links"].as_array().filter(|v| !v.is_empty())
                    {
                        via["source_links"] = json!(links);
                    }
                } else if let Some(history) = retired {
                    via["history"] = history;
                }
                row["dependency"] = via;
            }
            let mut supports = Vec::new();
            let mut lineages = Vec::new();
            for link in direct {
                let compact = link.brief_support(task, tx, originals)?;
                changed |= compact["status"] != "current";
                supports.push(compact);
                lineages.push(link.lineage());
            }
            for (evidence, lineage) in inherited {
                changed |= evidence["status"] != "current";
                supports.push(compact_support(originals, &evidence));
                lineages.push(lineage);
            }
            if changed {
                // A compact support keeps `original` only when verified.
                let current = supports
                    .iter()
                    .zip(&lineages)
                    .map(|(s, l)| (s["status"] == "current", s.get("original").is_some(), l));
                row["surviving_support"] = surviving_support(current);
            }
            row["kind"] = json!(item.entry.kind);
            row["supports"] = json!(supports);
            row["status"] = json!(if changed { "needs_review" } else { "current" });
            claims.push(row);
        }
        if claims.is_empty() {
            return Ok(None);
        }
        let feature_context = task.brief_decisions_and_questions(tx, control, |id| {
            claims.iter().any(|c| c["entry_id"] == id)
        })?;
        let mut feature = json!({"task_id":task.task_id,"feature":task.title,"revision":task.revision,
            "claims":claims,"feature_decisions_and_questions":feature_context});
        let (action, reasons) = feature_action(&feature, &stale_links);
        feature["action"] = json!(action);
        feature["reasons"] = json!(reasons);
        Ok(Some(feature))
    }

    /// Pages of whole features, each at most 4,096 bytes. Pass 1 finds the
    /// linked features in one snapshot; pass 2 packs them from the first page
    /// up to the requested one, so a cursor names an exact feature offset.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::task_context) fn change_brief(
        &self,
        tx: &redb::ReadTransaction,
        reader_view: bool,
        include_code: bool,
        include_sha256: bool,
        if_sha256: Option<&str>,
        after_id: Option<&str>,
        memory_id: Option<&str>,
        control: &Control,
    ) -> FResult<Value> {
        if if_sha256.is_some_and(|s| !crate::is_lower_hex(s, 64)) {
            return Err(invalid("if_sha256 must be a lowercase SHA-256 digest"));
        }
        let copy = match memory_id {
            Some(id) => Some(copy_facts(
                id,
                crate::memory::archive::archive_state(tx, &self.workspace_id, id)?,
            )),
            None => None,
        };
        let tasks = tx.open_table(TASKS)?;
        let mut linked = Vec::new();
        let mut scanned_bytes = 0;
        for row in tasks.iter()? {
            control.check()?;
            let (key, raw) = row?;
            scanned_bytes += raw.value().len();
            if scanned_bytes > MAX_REQUEST_BYTES {
                let mut reply = json!({
                    "task_id": self.task_id, "complete":false,
                    "reason":"notebook records exceed the 1 MiB scan budget",
                    "next":"Use workspace source_review with your question, follow next_after_id, then inspect the linked features for current decisions and open questions."
                });
                if let Some(copy) = copy {
                    reply["copy"] = copy;
                }
                return Ok(reply);
            }
            if key.value() == self.task_id {
                continue;
            }
            let task = decode(raw.value(), key.value(), &self.workspace_id)?;
            let mut scratch = Vec::new();
            let Some(feature) = self.brief_feature(
                tx,
                &task,
                reader_view,
                include_code,
                &mut scratch,
                &[],
                control,
            )?
            else {
                continue;
            };
            // Passage indices are local to a page, so a row keeps only the
            // entry ID and why of each reason.
            let reasons: Vec<Value> = feature["reasons"]
                .as_array()
                .expect("constructed reasons")
                .iter()
                .map(|r| json!({"entry_id":r["entry_id"],"why":r["why"]}))
                .collect();
            let title = prefix(&task.title, TITLE_BYTES);
            let mut row = json!({"task_id":task.task_id,"feature":title,"revision":task.revision,
                "action":feature["action"],"reasons":reasons});
            if title.len() < task.title.len() {
                row["feature_complete"] = json!(false);
            }
            linked.push(Linked { task, row });
        }
        // Features that need a decision come first, then those that need a
        // person, then those that stand; task IDs break ties.
        linked.sort_by(|a, b| {
            (action_rank(&a.row["action"]), &a.task.task_id)
                .cmp(&(action_rank(&b.row["action"]), &b.task.task_id))
        });
        let meta = tx.open_table(META)?;
        let source_revision = store::read_counter(&meta, "source_revision")?;
        // The cursor covers the notebook, each linked feature's revision and
        // action in delivery order, the source revision and the view options,
        // so a write to an unlinked notebook does not restart the brief unless
        // it changes a linked feature's action, and so its place in the order.
        let pairs: Vec<_> = linked
            .iter()
            .map(|l| (l.task.task_id.as_str(), l.task.revision, &l.row["action"]))
            .collect();
        let mut scoped = json!([
            self.task_id,
            self.revision,
            pairs,
            reader_view,
            include_code
        ]);
        // With a copy, its revision and approval enter the scope too.
        if let Some(copy) = &copy {
            scoped
                .as_array_mut()
                .expect("constructed scope")
                .push(json!([
                    copy["id"],
                    copy["revision"],
                    copy["approval"]["revision"]
                ]));
        }
        let scope = format!(
            "{source_revision}.{}",
            crate::digest(&serde_json::to_vec(&scoped)?)
        );
        let offset = match after_id {
            None => 0,
            Some(cursor) => cursor_offset(cursor, &scope)?,
        };
        if after_id.is_some() && offset >= linked.len() {
            return Err(invalid("use the change_brief cursor"));
        }
        let mut brief = Brief {
            tx,
            notebook: self,
            linked: &linked,
            reader_view,
            include_code,
            scope: &scope,
            notebook_rows: self.brief_decisions_and_questions(tx, control, |_| false)?,
            copy_reserve: 0,
            page_reserve: if copy.is_some() { COPY_FOLLOWS } else { 0 },
            control,
        };
        // A named copy rides on the first page with room for its reservation
        // beside that page's plain features, and each page before it says
        // `copy_follows`, so naming a copy adds no page. When no page has the
        // room, page 1 reserves it and passes on what no longer fits.
        // An unnamed first page needs no later page packed.
        let all = after_id.is_some() || copy.is_some();
        let mut pages = brief.pages(all)?;
        let mut carrier = None;
        if copy.is_some() {
            for (index, page) in pages.iter().enumerate() {
                if fits_with(&page.value, COPY_RESERVE)? {
                    carrier = Some(index);
                    break;
                }
            }
            if carrier.is_none() {
                (brief.copy_reserve, brief.page_reserve) = (COPY_RESERVE, 0);
                pages = brief.pages(all)?;
                carrier = Some(0);
            }
        }
        // A cursor names a later page by its first feature; page 1 can end
        // before feature 0 when it defers that feature past its reservation.
        let index = match after_id {
            None => 0,
            Some(_) => pages
                .iter()
                .position(|p| p.end == offset && p.end < linked.len())
                .map(|before| before + 1)
                // Evidence outside the cursor's scope moved a page boundary.
                .ok_or_else(|| {
                    FoundryError::Conflict(
                        "notebook or sources changed; restart change_brief".into(),
                    )
                })?,
        };
        let mut page = pages.swap_remove(index).value;
        if let (Some(copy), Some(carrier)) = (copy, carrier) {
            if index == carrier {
                page["copy"] = copy;
            } else if index < carrier {
                page["copy_follows"] = json!(true);
            }
        }
        // A digest names one complete brief; an incomplete page never answers unchanged.
        if after_id.is_none() && page["complete"] == true && (include_sha256 || if_sha256.is_some())
        {
            let digest = crate::digest(&serde_json::to_vec(&page)?);
            if if_sha256 == Some(digest.as_str()) {
                return Ok(
                    json!({"workspace_id":self.workspace_id,"notebook":self.task_id,"unchanged":true,"sha256":digest}),
                );
            }
            page["sha256"] = json!(digest);
            if !fits(&page)? {
                page.as_object_mut()
                    .expect("constructed brief")
                    .remove("sha256");
            }
        }
        Ok(page)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bytes `copy` adds to a non-empty page object: `,"copy":` and its value.
    fn added(copy: &Value) -> usize {
        crate::json_len(&json!({ "copy": copy })).unwrap() - 1
    }

    fn state(revision: u64, approval: Option<(u64, &str, &str)>) -> Option<Value> {
        let approval = approval.map(|(revision, reviewer, provenance)| {
            json!({"workspace_id":"w","id":"c","revision":revision,"reviewer":reviewer,"provenance":provenance})
        });
        let status = match approval.as_ref() {
            Some(a) if a["revision"] == revision => "approved",
            _ => "approval_required",
        };
        Some(
            json!({"workspace_id":"w","id":"c","revision":revision,"status":status,"approval":approval}),
        )
    }

    #[test]
    fn every_copy_state_serializes_within_the_fixed_reservation() {
        let id = "x".repeat(crate::memory::MAX_ID_BYTES);
        let quoted = "\"".repeat(crate::memory::MAX_AUTHOR_BYTES);
        let plain = "p".repeat(crate::memory::MAX_PROVENANCE_BYTES);
        let worst = copy_facts(&id, state(u64::MAX, Some((u64::MAX - 1, &quoted, &plain))));
        assert_eq!(added(&worst), COPY_RESERVE, "{worst}");
        // The documented largest copy: the reserve adds the 8-byte `,"copy":`.
        assert_eq!(crate::json_len(&worst).unwrap(), 347, "{worst}");
        assert_eq!(worst["approval"]["reviewer_complete"], false);
        assert_eq!(worst["status"], "approval_required");
        let len = crate::json_len(&worst["approval"]["reviewer"]).unwrap();
        assert_eq!(len, COPY_REVIEWER_BYTES + 2, "{worst}");
        let mut approval_keys: Vec<_> = worst["approval"].as_object().unwrap().keys().collect();
        approval_keys.sort();
        assert_eq!(
            approval_keys,
            ["reviewer", "reviewer_complete", "revision"],
            "{worst}"
        );
        let long = "é".repeat(200);
        let control = "\u{1}".repeat(crate::memory::MAX_PROVENANCE_BYTES);
        let states = [
            copy_facts(&id, None),
            copy_facts(&id, state(u64::MAX, None)),
            copy_facts(&id, state(7, Some((7, "Reviewer", "Explicit approval")))),
            copy_facts(&id, state(8, Some((7, "Reviewer", "Explicit approval")))),
            copy_facts(&id, state(u64::MAX, Some((u64::MAX, &long, &long)))),
            copy_facts(&id, state(u64::MAX, Some((u64::MAX, &control, &control)))),
        ];
        assert_eq!(states[0], json!({"id":id,"status":"not_live"}));
        assert_eq!(states[2]["status"], "approved");
        assert!(states[2]["approval"].get("reviewer_complete").is_none());
        assert_eq!(states[3]["status"], "approval_required");
        assert_eq!(states[3]["approval"]["revision"], 7);
        assert_eq!(states[4]["approval"]["reviewer_complete"], false);
        assert!(states[4]["approval"].get("provenance").is_none());
        for copy in &states {
            assert!(added(copy) <= COPY_RESERVE, "{copy}");
            assert!(copy.get("workspace_id").is_none());
            for key in copy.as_object().unwrap().keys() {
                assert!(["id", "revision", "status", "approval"].contains(&key.as_str()));
            }
        }
    }
}
