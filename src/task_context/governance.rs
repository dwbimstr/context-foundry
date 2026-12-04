//! Reverse lookup of explicit links in the primary workspace's selected entries.
use super::*;
use crate::store::{HandleRef, SourceHandle};

#[derive(Default)]
pub(crate) struct Governance {
    pub rows: Vec<Value>,
    pub partial: bool,
}

impl Engine {
    pub(crate) fn governing_entries(
        &self,
        spans: &[SourceHandle],
        control: &Control,
    ) -> FResult<Governance> {
        let mut result = Governance::default();
        let workspace = self.workspace_id().ok_or(FoundryError::WorkspaceUnbound)?;
        let local: Vec<_> = spans
            .iter()
            .filter(|s| s.workspace_id == workspace && s.start < s.end)
            .collect();
        if local.is_empty() {
            return Ok(result);
        }
        let tx = self.db.begin_read()?;
        let table = tx.open_table(TASKS)?;
        let mut scanned = 0;
        for row in table.iter()? {
            control.check()?;
            let (id, raw) = row?;
            scanned += raw.value().len();
            if scanned > 8 * MAX_REQUEST_BYTES {
                result.partial = true;
                break;
            }
            let task = decode(raw.value(), id.value(), &workspace)?;
            if task.proposal.is_some() {
                continue;
            }
            for stored in &task.entries {
                let entry = &stored.entry;
                if !stored.view.selected
                    || !matches!(
                        entry.kind,
                        Kind::Requirement | Kind::Constraint | Kind::Decision
                    )
                    || task.superseded(&entry.id)
                {
                    continue;
                }
                for link in stored.link_handles() {
                    let anchor = HandleRef::parse(link)?;
                    let Some(span) = local.iter().find(|s| {
                        s.path == anchor.path && s.start < anchor.end && anchor.start < s.end
                    }) else {
                        continue;
                    };
                    if result.rows.len() == 16 {
                        result.partial = true;
                        return Ok(result);
                    }
                    let current = span.sha256.starts_with(&anchor.sha32);
                    let mut row = json!({"task_id":task.task_id,"revision":task.revision,"entry_id":entry.id,
                        "kind":entry.kind,"author":entry.author,"provenance":entry.provenance,"source_link":link,
                        "status":if current {"current"} else {"stale_link"}});
                    if current {
                        let mut end = entry.text.len().min(384);
                        while !entry.text.is_char_boundary(end) {
                            end -= 1;
                        }
                        row["quote"] = json!(&entry.text[..end]);
                        if end < entry.text.len() {
                            row["more"] = json!(true);
                        }
                    }
                    result.rows.push(row);
                    break;
                }
            }
        }
        Ok(result)
    }
}
