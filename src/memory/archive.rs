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

/// The archive guard's facts for one live copy, or `None` when no live copy
/// has the ID. A store that never recorded an approval has none.
pub(crate) fn archive_state(
    tx: &redb::ReadTransaction,
    workspace_id: &str,
    id: &str,
) -> FResult<Option<Value>> {
    let record = match live_copy(&tx.open_table(MEMORY)?, id, workspace_id) {
        Ok(record) => record,
        Err(FoundryError::NotFound) => return Ok(None),
        Err(err) => return Err(err),
    };
    let approval = match tx.open_table(APPROVALS) {
        Ok(table) => approval_for(&table, &record)?,
        Err(redb::TableError::TableDoesNotExist(_)) => None,
        Err(err) => return Err(err.into()),
    };
    Ok(Some(status(&record, approval.as_ref())))
}

pub(crate) fn clear_approval(tx: &WriteTransaction, id: &str) -> FResult<()> {
    tx.open_table(APPROVALS)?.remove(id)?;
    Ok(())
}

impl Engine {
    pub fn memory_archive_status(&self, workspace_id: &str, id: &str) -> FResult<Value> {
        check_workspace(self, workspace_id)?;
        Self::validate_id(id)?;
        archive_state(&self.db.begin_read()?, workspace_id, id)?.ok_or(FoundryError::NotFound)
    }

    /// The request parser validates the distinct IDs before either host opens the store.
    pub(crate) fn memory_archive_statuses(
        &self,
        workspace_id: &str,
        ids: &[String],
    ) -> FResult<Value> {
        check_workspace(self, workspace_id)?;
        let tx = self.db.begin_read()?;
        let mut copies = Vec::with_capacity(ids.len());
        for id in ids {
            let row = archive_state(&tx, workspace_id, id)?
                .unwrap_or_else(|| json!({"id": id, "status": "not_found"}));
            copies.push(row);
        }
        let reply = json!({"copies": copies});
        if crate::json_len(&reply)? > 16 * 1024 {
            return Err(invalid(
                "archive_status exceeds 16 KiB; request fewer copies",
            ));
        }
        Ok(reply)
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
        let mut scan = crate::content_guard::Scan::default();
        scan.field("id", id);
        scan.field("author", reviewer);
        scan.field("provenance", provenance);
        scan.finish()?;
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

#[cfg(test)]
mod tests {
    use super::*;

    fn copy(revision: u64) -> MemoryRecord {
        MemoryRecord {
            id: "copy".into(),
            workspace_id: "w".into(),
            revision,
            text: "Edited wording.".into(),
            author: "Editor".into(),
            provenance: "test".into(),
            source_links: Vec::new(),
        }
    }

    fn write(db: &redb::Database, record: &MemoryRecord, approved: Option<u64>) {
        let tx = db.begin_write().unwrap();
        let row = serde_json::to_string(record).unwrap();
        tx.open_table(MEMORY)
            .unwrap()
            .insert("copy", row.as_str())
            .unwrap();
        if let Some(revision) = approved {
            let approval = Approval {
                workspace_id: "w".into(),
                id: "copy".into(),
                revision,
                reviewer: "Reviewer".into(),
                provenance: "Explicit approval".into(),
            };
            let row = serde_json::to_string(&approval).unwrap();
            tx.open_table(APPROVALS)
                .unwrap()
                .insert("copy", row.as_str())
                .unwrap();
        }
        tx.commit().unwrap();
    }

    fn state(db: &redb::Database, id: &str) -> Option<Value> {
        archive_state(&db.begin_read().unwrap(), "w", id).unwrap()
    }

    #[test]
    fn archive_state_reports_the_guard_facts_of_one_live_copy() {
        let dir = tempfile::tempdir().unwrap();
        let db = redb::Database::create(dir.path().join("store.redb")).unwrap();
        let tx = db.begin_write().unwrap();
        tx.open_table(MEMORY).unwrap();
        tx.commit().unwrap();
        assert_eq!(state(&db, "copy"), None);

        // No approvals table yet is no approval.
        write(&db, &copy(3), None);
        let unapproved = state(&db, "copy").unwrap();
        assert_eq!(unapproved["status"], "approval_required");
        assert_eq!(unapproved["revision"], 3);
        assert!(unapproved["approval"].is_null());

        write(&db, &copy(3), Some(3));
        let approved = state(&db, "copy").unwrap();
        assert_eq!(approved["status"], "approved");
        assert_eq!(approved["approval"]["revision"], 3);
        assert_eq!(approved["approval"]["reviewer"], "Reviewer");

        // An edit keeps the earlier approval, which no longer names the copy.
        write(&db, &copy(4), None);
        let edited = state(&db, "copy").unwrap();
        assert_eq!(edited["status"], "approval_required");
        assert_eq!(edited["revision"], 4);
        assert_eq!(edited["approval"]["revision"], 3);
        assert_eq!(state(&db, "other"), None);
    }
}
