//! Reverse lookup of explicit links in the primary workspace's selected entries.
//! A link whose file changed is followed to its anchored bytes when they occur
//! exactly once, or to its code when that occurs exactly once with only its
//! comments changed; it stays not fresh, and nothing here re-confirms it.
use super::*;
use crate::store::{HandleRef, SourceHandle};
use std::ops::ControlFlow;

#[derive(Default)]
pub(crate) struct Governance {
    pub rows: Vec<Value>,
    /// The 8 MiB record scan stopped before the last notebook.
    pub scan_limit: bool,
    /// A seventeenth row was found after sixteen.
    pub row_limit: bool,
}

impl Governance {
    pub(crate) fn partial(&self) -> bool {
        self.scan_limit || self.row_limit
    }
}

/// Visit the workspace's current rules: each selected requirement, constraint
/// or decision that nothing supersedes, outside proposals. Returns false when
/// the 8 MiB record scan stopped before the last notebook.
pub(super) fn visit_rules(
    tx: &redb::ReadTransaction,
    workspace: &str,
    control: &Control,
    mut visit: impl FnMut(&Task, &StoredEntry) -> FResult<ControlFlow<()>>,
) -> FResult<bool> {
    let table = tx.open_table(TASKS)?;
    let mut scanned = 0;
    for row in table.iter()? {
        control.check()?;
        let (id, raw) = row?;
        scanned += raw.value().len();
        if scanned > 8 * MAX_REQUEST_BYTES {
            return Ok(false);
        }
        let task = decode(raw.value(), id.value(), workspace)?;
        if task.proposal.is_some() {
            continue;
        }
        for stored in &task.entries {
            if !stored.view.selected
                || !matches!(
                    stored.entry.kind,
                    Kind::Requirement | Kind::Constraint | Kind::Decision
                )
                || task.superseded(&stored.entry.id)
            {
                continue;
            }
            if visit(&task, stored)?.is_break() {
                return Ok(true);
            }
        }
    }
    Ok(true)
}

/// A rule's first 384 bytes, and whether that leaves any out.
pub(super) fn bounded_quote(text: &str) -> (&str, bool) {
    let mut end = text.len().min(384);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    (&text[..end], end < text.len())
}

impl Engine {
    /// The current rules whose links cover `spans`. With `working`, the
    /// files `diff_impact` found changed in the working tree, an outcome is
    /// judged by their working bytes, and a rule whose latest check read a
    /// changed file is listed even when no link of it covers a span.
    pub(crate) fn governing_entries(
        &self,
        spans: &[SourceHandle],
        working: Option<&WorkingFiles>,
        control: &Control,
    ) -> FResult<Governance> {
        let mut result = Governance::default();
        let workspace = self.workspace_id().ok_or(FoundryError::WorkspaceUnbound)?;
        let local: Vec<_> = spans
            .iter()
            .filter(|s| s.workspace_id == workspace && s.start < s.end)
            .collect();
        if local.is_empty() && working.is_none_or(|w| w.is_empty()) {
            return Ok(result);
        }
        let tx = self.db.begin_read()?;
        let mut sources = LinkSources::default();
        let complete = visit_rules(&tx, &workspace, control, |task, stored| {
            let entry = &stored.entry;
            for (i, link) in stored.link_handles().enumerate() {
                let cited = HandleRef::parse(link)?;
                let mut located = None;
                let mut found = None;
                for span in local.iter().filter(|s| s.path == cited.path) {
                    let overlaps = |start: u64, end: u64| span.start < end && start < span.end;
                    let at_cited = overlaps(cited.start, cited.end);
                    if span.sha256.starts_with(&cited.sha32) {
                        if at_cited {
                            found = Some(("current", None));
                            break;
                        }
                        continue;
                    }
                    // Anchored bytes are looked for only in the file the span was read from.
                    if let Some(anchor) = stored.link_anchor(i)
                        && let Some(source) = sources.body(&tx, &cited.path)?
                        && source.meta.hash == span.sha256
                    {
                        if located.is_none() {
                            control.check()?;
                            located = Some(source.locate(&cited.path, anchor));
                        }
                        // Followed code governs where it is now, not what took its place.
                        if let Some((bytes, range)) =
                            located.as_ref().and_then(|found| found.place(anchor))
                        {
                            if overlaps(range.start as u64, range.end as u64) {
                                let status = match bytes {
                                    "moved" => "moved_link",
                                    _ => "comment_only_link",
                                };
                                let now = relocated(&cited, &source.meta, &source.body, range);
                                found = Some((status, Some(now)));
                                break;
                            }
                            continue;
                        }
                    }
                    if at_cited {
                        found = Some(("stale_link", None));
                        break;
                    }
                }
                let Some((status, moved)) = found else {
                    continue;
                };
                if result.rows.len() == 16 {
                    result.row_limit = true;
                    return Ok(ControlFlow::Break(()));
                }
                let mut row = json!({"task_id":task.task_id,"revision":task.revision,"entry_id":entry.id,
                        "kind":entry.kind,"author":entry.author,"provenance":entry.provenance,"source_link":link,
                        "status":status});
                if let Some((current, lines)) = moved {
                    row["current_handle"] = json!(current);
                    row["lines"] = lines;
                }
                if status != "stale_link" {
                    let (quote, more) = bounded_quote(&entry.text);
                    row["quote"] = json!(quote);
                    if more {
                        row["more"] = json!(true);
                    }
                }
                // An annotation: the row's status depends only on the rule's links.
                if let Some(outcome) = check_outcome(&tx, stored, &mut sources, working)? {
                    row["check_outcome"] = outcome;
                }
                result.rows.push(row);
                return Ok(ControlFlow::Continue(()));
            }
            // No link covers a span, but the latest check read a file that changed.
            let Some(working) = working.filter(|w| !w.is_empty()) else {
                return Ok(ControlFlow::Continue(()));
            };
            let Some(outcome) = check_outcome(&tx, stored, &mut sources, Some(working))? else {
                return Ok(ControlFlow::Continue(()));
            };
            if !matches!(
                outcome["bytes"].as_str(),
                Some("changed_in_working_tree" | "deleted_in_working_tree")
            ) {
                return Ok(ControlFlow::Continue(()));
            }
            if result.rows.len() == 16 {
                result.row_limit = true;
                return Ok(ControlFlow::Break(()));
            }
            let checked = outcome
                .get("changed_handle")
                .unwrap_or(&outcome["handle"])
                .clone();
            let (quote, more) = bounded_quote(&entry.text);
            let mut row = json!({"task_id":task.task_id,"revision":task.revision,"entry_id":entry.id,
                "kind":entry.kind,"author":entry.author,"provenance":entry.provenance,
                "status":"checked_code_changed","checked_handle":checked,"quote":quote});
            if more {
                row["more"] = json!(true);
            }
            row["check_outcome"] = outcome;
            result.rows.push(row);
            Ok(ControlFlow::Continue(()))
        })?;
        result.scan_limit = !complete;
        Ok(result)
    }
}
