//! Plain source capture and workspace-scoped discovery use the existing task record.
use super::*;
use std::ops::Bound;

pub(super) fn excerpt(original: &str) -> Option<&str> {
    const PREVIEW: usize = 1024;
    if original.len() <= PREVIEW {
        return None;
    }
    let mut end = PREVIEW;
    while !original.is_char_boundary(end) {
        end -= 1;
    }
    Some(&original[..end])
}

impl Entry {
    /// Turn identity, role and the answered entry join the identity only when
    /// one is present, so every capture saved before they existed keeps its ID.
    pub(super) fn capture_id(&self) -> String {
        let base = (
            &self.provenance,
            &self.author,
            &self.text,
            &self.supersedes,
            &self.source_links,
        );
        let exchange = (&self.turn_id, &self.role, &self.answers, &self.closes);
        let identity = if exchange == (&None, &None, &None, &None) {
            serde_json::to_vec(&base)
        } else {
            serde_json::to_vec(&(base.0, base.1, base.2, base.3, base.4, exchange))
        }
        .expect("string tuple is serializable");
        format!("capture-{}", crate::digest(&identity))
    }

    pub(crate) fn is_captured_source(&self) -> bool {
        self.kind == Kind::Observation
            && self.id.starts_with("capture-")
            && self.id == self.capture_id()
    }
}

impl StoredEntry {
    pub(super) fn has_source_excerpt(&self) -> bool {
        self.view.summary.is_some()
            && self.entry.is_captured_source()
            && self.view.summary.as_deref() == excerpt(&self.entry.text)
    }
}

impl Engine {
    pub(super) fn capture_original(&self, request: &Request) -> FResult<Option<Entry>> {
        let Command::Capture {
            source,
            text: supplied,
            lines,
            author,
            supersedes,
            turn_id,
            role,
            answers,
            closes,
            ..
        } = &request.command
        else {
            return Ok(None);
        };
        text(source, 1024)?;
        let (original, links) = if let Some(supplied) = supplied {
            if lines.is_some() {
                return Err(invalid(
                    "lines selects indexed source only; omit it for supplied text",
                ));
            }
            (supplied.clone(), Vec::new())
        } else {
            let meta = self.source(source)?.ok_or(FoundryError::NotFound)?;
            let handle = crate::SourceHandle {
                workspace_id: request.workspace_id.clone(),
                path: source.clone(),
                sha256: meta.hash,
                start: 0,
                end: meta.bytes as u64,
            };
            let read = self.retrieve(&handle.to_v2(), lines.as_deref(), 1024)?;
            let body = String::from_utf8(read.span)
                .map_err(|_| FoundryError::CorruptStore("invalid indexed UTF-8".into()))?;
            // These bytes are not in the request, so the door's guard has
            // not seen them.
            let mut scan = crate::content_guard::Scan::default();
            scan.field("indexed_text", &body);
            scan.finish()?;
            (body, vec![read.requested.to_v2()])
        };
        let mut entry = Entry {
            id: String::new(),
            kind: Kind::Observation,
            text: original,
            author: author.as_deref().unwrap_or("unknown").to_owned(),
            provenance: source.clone(),
            supersedes: supersedes.clone(),
            source_links: links,
            assertions: Vec::new(),
            relies_on: None,
            action_key: None,
            turn_id: turn_id.clone(),
            role: *role,
            answers: answers.clone(),
            closes: *closes,
        };
        entry.id = entry.capture_id();
        entry_valid(&entry)?;
        Ok(Some(entry))
    }

    pub(super) fn recent_tasks(&self, workspace_id: &str, control: &Control) -> FResult<Value> {
        const RECENT: usize = 5;
        let tx = self.db.begin_read()?;
        let table = tx.open_table(TASKS)?;
        let mut summaries = Vec::new();
        for row in table.iter()? {
            control.check()?;
            let (id, value) = row?;
            let task = decode(value.value(), id.value(), workspace_id)?;
            summaries.push((task.revision, task.task_id, task.title));
        }
        summaries.sort_by_key(|row| std::cmp::Reverse(row.0));
        let older = summaries.len().saturating_sub(RECENT);
        let tasks: Vec<_> = summaries
            .into_iter()
            .take(RECENT)
            .map(|(revision, id, title)| json!({"task_id":id,"title":title,"revision":revision}))
            .collect();
        Ok(
            json!({"workspace_id":workspace_id,"tasks":tasks,"older_tasks":older,"order":"last_task_edit"}),
        )
    }

    pub(super) fn list_tasks(
        &self,
        workspace_id: &str,
        after_id: Option<&str>,
        control: &Control,
    ) -> FResult<Value> {
        const PAGE: usize = 8;
        if let Some(after) = after_id {
            id(after)?;
        }
        let tx = self.db.begin_read()?;
        let table = tx.open_table(TASKS)?;
        let start = after_id.map_or(Bound::Unbounded, Bound::Excluded);
        let mut rows = table.range::<&str>((start, Bound::Unbounded))?;
        let mut tasks = Vec::new();
        let mut last = None;
        for row in rows.by_ref().take(PAGE) {
            control.check()?;
            let (key, value) = row?;
            let task = decode(value.value(), key.value(), workspace_id)?;
            tasks.push(json!({"task_id":task.task_id,"title":task.title,"revision":task.revision}));
            last = Some(task.task_id);
        }
        let next = if rows.next().transpose()?.is_some() {
            last
        } else {
            None
        };
        Ok(json!({"workspace_id":workspace_id,"tasks":tasks,"next_after_id":next}))
    }
}
