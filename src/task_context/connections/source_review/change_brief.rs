//! A notebook-scoped view of recorded dependencies. Passage numbers are local
//! to this reply and index the originals array. Nothing is written on read.
use super::*;

const BRIEF_BYTES: usize = 4096;
const TASK_LIMIT: usize = 32;
const CLAIM_LIMIT: usize = 128;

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
        let stale = source_links(tx, &last.entry)?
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
            if source_links(tx, &item.entry)?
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

    pub(in crate::task_context) fn change_brief(
        &self,
        tx: &redb::ReadTransaction,
        include_code: bool,
        include_sha256: bool,
        if_sha256: Option<&str>,
        control: &Control,
    ) -> FResult<Value> {
        if if_sha256.is_some_and(|s| !crate::is_lower_hex(s, 64)) {
            return Err(invalid("if_sha256 must be a lowercase SHA-256 digest"));
        }
        let partial = |reason: &str| {
            json!({
                "task_id": self.task_id, "complete":false, "reason":reason,
                "next":"Use workspace source_review with your question, follow next_after_id, then inspect the linked features for current decisions and open questions."
            })
        };
        let tasks = tx.open_table(TASKS)?;
        let mut originals = Vec::new();
        let mut features = Vec::new();
        let mut examined = 0;
        for (index, row) in tasks.iter()?.enumerate() {
            control.check()?;
            if index == TASK_LIMIT {
                return Ok(partial("workspace exceeds the compact scan limit"));
            }
            let (key, raw) = row?;
            if key.value() == self.task_id {
                continue;
            }
            let task = decode(raw.value(), key.value(), &self.workspace_id)?;
            let active = task.active_citations();
            let mut claims = Vec::new();
            for item in &task.entries {
                control.check()?;
                let id = &item.entry.id;
                if !item.view.selected || task.superseded(id) || task.dismissed.contains(id) {
                    continue;
                }
                if !claim(item) {
                    continue;
                }
                examined += 1;
                if examined > CLAIM_LIMIT {
                    return Ok(partial("workspace exceeds the compact claim limit"));
                }
                let direct: Vec<_> = active
                    .values()
                    .copied()
                    .filter(|link| link.entry_id == *id)
                    .collect();
                let reference = item.entry.relies_on.as_deref();
                let (dependency, inherited) = match reference {
                    Some(reference) => {
                        decision_supports(tx, &self.workspace_id, reference, control)?
                    }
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
                    && !reference.is_some_and(|r| r.task_id == self.task_id)
                    && !inherited
                        .iter()
                        .any(|s| s["origin_task_id"] == self.task_id)
                {
                    continue;
                }
                let mut row = entry_quote(item);
                let links = source_links(tx, &item.entry)?;
                let mut changed = links.iter().any(|link| link["status"] != "fresh");
                if include_code && !links.is_empty() {
                    row["source_links"] = json!(links);
                }
                if let Some(r) = reference {
                    changed |= dependency["status"] != "current";
                    let mut via = json!({"task_id":r.task_id,"entry_id":r.entry_id,"status":dependency["status"]});
                    if let Some(rule) = dependency.get("decision") {
                        via["original"] = json!(passage_id(&mut originals, rule));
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
                for link in direct {
                    let compact = link.brief_support(&task, tx, &mut originals)?;
                    changed |= compact["status"] != "current";
                    supports.push(compact);
                }
                for evidence in inherited {
                    changed |= evidence["status"] != "current";
                    supports.push(compact_support(&mut originals, &evidence));
                }
                row["kind"] = json!(item.entry.kind);
                row["supports"] = json!(supports);
                row["status"] = json!(if changed { "needs_review" } else { "current" });
                claims.push(row);
            }
            if !claims.is_empty() {
                let feature_context = task.brief_decisions_and_questions(tx, control, |id| {
                    claims.iter().any(|c| c["entry_id"] == id)
                })?;
                features.push(json!({"task_id":task.task_id,"feature":task.title,"revision":task.revision,"claims":claims,"feature_decisions_and_questions":feature_context}));
                if crate::json_len(&features)? + crate::json_len(&originals)? > BRIEF_BYTES {
                    return Ok(partial("linked evidence exceeds 4096 bytes"));
                }
            }
        }
        let notebook_context = self.brief_decisions_and_questions(tx, control, |id| {
            originals
                .iter()
                .any(|o| o["task_id"] == self.task_id && o["entry_id"] == id)
        })?;
        let mut brief = json!({"workspace_id":self.workspace_id,"notebook":self.task_id,"revision":self.revision,
            "complete":true,"features":features,"originals":originals});
        if !notebook_context.is_empty() {
            brief["notebook_decisions_and_questions"] = json!(notebook_context);
        }
        if crate::json_len(&brief)? + 1 > BRIEF_BYTES {
            return Ok(partial("linked evidence exceeds 4096 bytes"));
        }
        if include_sha256 || if_sha256.is_some() {
            let digest = crate::digest(&serde_json::to_vec(&brief)?);
            if if_sha256 == Some(digest.as_str()) {
                return Ok(
                    json!({"workspace_id":self.workspace_id,"notebook":self.task_id,"unchanged":true,"sha256":digest}),
                );
            }
            brief["sha256"] = json!(digest);
            if crate::json_len(&brief)? + 1 > BRIEF_BYTES {
                brief
                    .as_object_mut()
                    .expect("constructed brief")
                    .remove("sha256");
            }
        }
        Ok(brief)
    }
}
