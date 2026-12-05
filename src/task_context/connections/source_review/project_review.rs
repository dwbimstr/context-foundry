//! A shared, explicit review mark for this workspace. Keep only fingerprints
//! in metadata. Originals, live questions and implementation receipts remain
//! owned by their tasks and can be forgotten there.
use super::*;

const MARK: &str = "project_review_mark_v1";
const MAX_ITEMS: usize = 1024;
const PAGE_ITEMS: usize = 8;

#[derive(Default, Deserialize, Serialize)]
struct Mark {
    seen: BTreeMap<String, String>,
    accepted: String,
    location: String,
}

fn hash(value: &impl Serialize) -> FResult<String> {
    Ok(crate::digest(&serde_json::to_vec(value)?))
}

// Notebook edits unrelated to a passage change its task_revision. Compare
// the reviewed citation, source version and freshness, not that counter.
fn citation_state(evidence: &Value) -> Value {
    let current = &evidence["current_excerpt"];
    json!({"task_id":evidence["origin_task_id"], "entry_id":evidence["origin_entry_id"],
        "citation_revision":evidence["citation_revision"], "status":evidence["status"],
        "version":current.get("handle").or_else(|| current.get("sha256"))})
}

fn review_row(
    tx: &redb::ReadTransaction,
    task: &Task,
    item: &StoredEntry,
    control: &Control,
) -> FResult<Value> {
    let entry = &item.entry;
    let mut row = json!({"feature":task.title,"task_id":task.task_id,"entry_id":entry.id,
        "kind":entry.kind,"quote":prefix(&entry.text,420),"bytes":entry.text.len(),
        "author":prefix(&entry.author,160),"source":prefix(&entry.provenance,240),"sha256":item.sha256});
    if task.proposal.is_some() && entry.kind == Kind::Question {
        row["kind"] = json!("proposal");
        row["scope_status"] = task.review_proposal_scope(tx, control)?;
    }
    if let Some(old) = &entry.supersedes {
        row["supersedes"] = json!(old);
    }
    let links = source_links(tx, item)?;
    if !links.is_empty() {
        row["source_status"] = json!(if links.iter().all(|l| l["status"] == "fresh") {
            "current"
        } else {
            "needs_review"
        });
        row["source_links_sha256"] = json!(hash(&links)?);
    }
    let mut citations = Vec::new();
    for link in task
        .active_citations()
        .values()
        .filter(|c| c.entry_id == entry.id)
    {
        citations.push(citation_state(&link.evidence(
            tx,
            &task.workspace_id,
            true,
        )?));
    }
    if !citations.is_empty() {
        row["citations"] = json!(citations);
    }
    if let Some(reference) = &entry.relies_on {
        let (via, supports) = decision_supports(tx, &task.workspace_id, reference, control)?;
        row["relies_on"] = json!({"task_id":reference.task_id,"entry_id":reference.entry_id,
            "status":via["status"],"sources":supports.iter().map(|(s, _)| citation_state(s)).collect::<Vec<_>>()});
    }
    Ok(row)
}

impl Engine {
    pub(in crate::task_context) fn project_review(
        &self,
        workspace: &str,
        command: &Command,
        control: &Control,
    ) -> FResult<Value> {
        // For an acknowledgment, acquire the writer before observing tasks,
        // sources and the preceding mark so they cannot change before commit.
        let writer = match command {
            Command::MarkReviewed { .. } => Some(self.db.begin_write()?),
            _ => None,
        };
        let tx = self.db.begin_read()?;
        let previous: Option<Mark> = tx
            .open_table(META)?
            .get(MARK)?
            .map(|v| {
                serde_json::from_str(v.value())
                    .map_err(|_| FoundryError::CorruptStore("invalid project review mark".into()))
            })
            .transpose()?;
        let first = previous.is_none();
        let previous = previous.unwrap_or_default();
        let mut seen = BTreeMap::new();
        let mut items = Vec::new();
        for record in tx.open_table(TASKS)?.iter()? {
            control.check()?;
            let (key, raw) = record?;
            let task = decode(raw.value(), key.value(), workspace)?;
            for item in &task.entries {
                control.check()?;
                let entry = &item.entry;
                if !matches!(
                    entry.kind,
                    Kind::Requirement
                        | Kind::Constraint
                        | Kind::Decision
                        | Kind::Work
                        | Kind::Question
                        | Kind::Artifact
                ) || !item.view.selected
                    || task.dismissed.contains(&entry.id)
                    || task.superseded(&entry.id)
                {
                    continue;
                }
                if seen.len() == MAX_ITEMS {
                    return Err(invalid(
                        "project review exceeds 1024 material entries; review individual notebooks",
                    ));
                }
                let mut row = review_row(&tx, &task, item, control)?;
                let key = hash(&(&task.task_id, &entry.id))?;
                let fingerprint = hash(&(&row, &entry, item.decision_revision))?;
                let change = match previous.seen.get(&key) {
                    None if first => "current",
                    None => "added",
                    Some(old) if old != &fingerprint => "changed",
                    Some(_)
                        if row["kind"] == "question"
                            || row["scope_status"] == "needs_clarification"
                            || row["scope_status"] == "support_changed" =>
                    {
                        "still_open"
                    }
                    _ => "",
                };
                seen.insert(key, fingerprint);
                if !change.is_empty() {
                    row["change"] = json!(change);
                    items.push(row);
                }
            }
        }
        // Put changes before older questions that still need an answer.
        items.sort_by_key(|row| row["change"] == "still_open");
        let location = self.store_location_id();
        let snapshot = hash(&(
            "project-review-v1",
            workspace,
            &location,
            first,
            &previous.seen,
            &seen,
        ))?;
        let token = hash(&("reviewed", &snapshot))?;
        match command {
            Command::ReviewBrief { offset, if_sha256 } => {
                if *offset > items.len() || (*offset > 0 && if_sha256.is_none()) {
                    return Err(invalid(
                        "use next_offset and if_sha256 from the previous page",
                    ));
                }
                if if_sha256.as_ref().is_some_and(|v| v != &snapshot) {
                    return Err(FoundryError::Conflict(
                        "brief changed; reopen the first page".into(),
                    ));
                }
                let left = previous
                    .seen
                    .keys()
                    .filter(|k| !seen.contains_key(*k))
                    .count();
                let mut out = json!({"workspace_id":workspace,"first_review":first,"sha256":snapshot,
                    "left_view":left,"total":items.len(),"items":[],"next_offset":null});
                let mut end = *offset;
                for row in items.iter().skip(*offset).take(PAGE_ITEMS) {
                    let page = out["items"].as_array_mut().expect("items is an array");
                    page.push(row.clone());
                    if crate::json_len(&out)? > 7900 {
                        out["items"].as_array_mut().unwrap().pop();
                        break;
                    }
                    end += 1;
                }
                if end == items.len() {
                    out["review_token"] = json!(token);
                } else if end == *offset {
                    return Err(invalid("review item exceeds page budget"));
                } else {
                    out["next_offset"] = json!(end);
                }
                Ok(out)
            }
            Command::MarkReviewed { review_token } => {
                if review_token != &token {
                    if previous.accepted == *review_token
                        && previous.location == location
                        && previous.seen == seen
                    {
                        return Ok(json!({"outcome":"already_reviewed"}));
                    }
                    return Err(FoundryError::Conflict(
                        "review token does not match the current brief; reopen it".into(),
                    ));
                }
                let mark = Mark {
                    seen,
                    accepted: token,
                    location,
                };
                let writer = writer.expect("mark holds the writer");
                writer
                    .open_table(META)?
                    .insert(MARK, serde_json::to_string(&mark)?.as_str())?;
                control.check()?;
                writer.commit()?;
                Ok(json!({"outcome":"reviewed"}))
            }
            _ => unreachable!("workspace review command"),
        }
    }
}
