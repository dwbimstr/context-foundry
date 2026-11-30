//! A reviewer attestation is separate from the copy's content revision.
//! The archive writer consumes it in the transaction that saves the snapshot.
use super::*;
use redb::WriteTransaction;
use serde_json::json;

const APPROVALS: TableDefinition<&str, &str> = TableDefinition::new("memory_archive_approvals");

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Approval {
    workspace_id: String,
    id: String,
    revision: u64,
    reviewer: String,
    provenance: String,
}

fn approval_for(
    table: &impl ReadableTable<&'static str, &'static str>,
    record: &MemoryRecord,
) -> FResult<Option<Approval>> {
    let Some(raw) = table.get(record.id.as_str())? else {
        return Ok(None);
    };
    let approval: Approval = serde_json::from_str(raw.value())
        .map_err(|_| FoundryError::CorruptStore("unreadable memory archive approval".into()))?;
    if approval.workspace_id != record.workspace_id
        || approval.id != record.id
        || approval.revision > record.revision
        || approval.revision == 0
        || approval.reviewer.len() > MAX_AUTHOR_BYTES
        || approval.provenance.len() > MAX_PROVENANCE_BYTES
        || approval.reviewer.trim().is_empty()
        || approval.provenance.trim().is_empty()
    {
        return Err(FoundryError::CorruptStore(
            "invalid memory archive approval".into(),
        ));
    }
    Ok(Some(approval))
}

fn live_copy(
    table: &impl ReadableTable<&'static str, &'static str>,
    id: &str,
    workspace_id: &str,
) -> FResult<MemoryRecord> {
    let raw = table.get(id)?.ok_or(FoundryError::NotFound)?;
    let record = decode_row(id, raw.value())?;
    if record.workspace_id != workspace_id {
        return Err(FoundryError::CorruptStore(
            "memory archive workspace mismatch".into(),
        ));
    }
    Ok(record)
}

fn status(record: &MemoryRecord, approval: Option<&Approval>) -> Value {
    let approved = approval.is_some_and(|a| a.revision == record.revision);
    json!({"workspace_id":record.workspace_id,"id":record.id,"revision":record.revision,
        "status":if approved {"approved"} else {"approval_required"},"approval":approval})
}

pub(crate) fn clear_approval(tx: &WriteTransaction, id: &str) -> FResult<()> {
    tx.open_table(APPROVALS)?.remove(id)?;
    Ok(())
}

impl Engine {
    pub fn memory_archive_status(&self, workspace_id: &str, id: &str) -> FResult<Value> {
        check_workspace(self, workspace_id)?;
        Self::validate_id(id)?;
        let tx = self.db.begin_read()?;
        let record = live_copy(&tx.open_table(MEMORY)?, id, workspace_id)?;
        let approval = match tx.open_table(APPROVALS) {
            Ok(table) => approval_for(&table, &record)?,
            Err(redb::TableError::TableDoesNotExist(_)) => None,
            Err(err) => return Err(err.into()),
        };
        Ok(status(&record, approval.as_ref()))
    }

    pub fn memory_approve_archive(
        &self,
        workspace_id: &str,
        id: &str,
        revision: u64,
        reviewer: &str,
        provenance: &str,
    ) -> FResult<Value> {
        check_workspace(self, workspace_id)?;
        Self::validate_id(id)?;
        if reviewer.trim().is_empty()
            || reviewer.len() > MAX_AUTHOR_BYTES
            || provenance.trim().is_empty()
            || provenance.len() > MAX_PROVENANCE_BYTES
        {
            return Err(invalid(
                "archive approval requires a bounded reviewer name and source of explicit consent",
            ));
        }
        let tx = self.db.begin_write()?;
        let report = {
            let record = live_copy(&tx.open_table(MEMORY)?, id, workspace_id)?;
            if record.revision != revision {
                return Err(FoundryError::Conflict(
                    "copy changed; review its current revision".into(),
                ));
            }
            let mut table = tx.open_table(APPROVALS)?;
            if let Some(previous) = approval_for(&table, &record)? {
                if previous.reviewer != reviewer {
                    return Err(FoundryError::Conflict(
                        "fresh approval must come from the copy's reviewer".into(),
                    ));
                }
                if previous.revision == revision {
                    return Ok(status(&record, Some(&previous)));
                }
            }
            let approval = Approval {
                workspace_id: workspace_id.into(),
                id: id.into(),
                revision,
                reviewer: reviewer.into(),
                provenance: provenance.into(),
            };
            table.insert(id, serde_json::to_string(&approval)?.as_str())?;
            status(&record, Some(&approval))
        };
        tx.commit()?;
        Ok(report)
    }
}

// The caller adds the returned original to the destination notebook before committing.
pub(crate) fn take_approved_copy(
    tx: &WriteTransaction,
    workspace_id: &str,
    id: &str,
    revision: u64,
) -> FResult<String> {
    Engine::validate_id(id)?;
    let mut memory = tx.open_table(MEMORY)?;
    let record = live_copy(&memory, id, workspace_id)?;
    if record.revision != revision {
        return Err(FoundryError::Conflict(
            "copy changed; review its current revision".into(),
        ));
    }
    let approval = approval_for(&tx.open_table(APPROVALS)?, &record)?
        .filter(|a| a.revision == revision)
        .ok_or_else(|| {
            FoundryError::Conflict("reviewer approval required for this exact copy revision".into())
        })?;
    let snapshot = serde_json::to_string(&json!({"copy":record,"approval":approval}))?;
    remove_live_copy(tx, &mut memory, id)?;
    Ok(snapshot)
}
