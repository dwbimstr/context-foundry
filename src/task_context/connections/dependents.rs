//! A feature owns its declaration that a requirement relies on another decision.
//! Reading those declarations needs no reverse index or cross-task write.
use super::*;
use std::ops::Bound;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecisionRef {
    pub task_id: String,
    pub entry_id: String,
    pub token: String,
}

impl DecisionRef {
    pub(in crate::task_context) fn validate(&self, kind: Kind) -> FResult<()> {
        id(&self.task_id)?;
        id(&self.entry_id)?;
        if !kind.protected()
            || self.token.len() != 64
            || !self
                .token
                .bytes()
                .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
        {
            return Err(invalid(
                "relies_on requires a requirement or constraint and a decision_ref token",
            ));
        }
        Ok(())
    }
}

/// `render` quotes this much of the decision that stands now; the reader opens
/// its notebook for the rest.
const STANDING_QUOTE_BYTES: usize = 256;

/// A reference's status now and, unless it changed, its decision and that
/// decision's source links.
pub(super) type Resolved<'a> = (&'static str, Option<(&'a StoredEntry, Vec<Value>)>);

/// The notebook a reference names, if it still exists.
pub(super) fn reference_owner(
    tx: &redb::ReadTransaction,
    workspace: &str,
    reference: &DecisionRef,
) -> FResult<Option<Task>> {
    let table = tx.open_table(TASKS)?;
    table
        .get(reference.task_id.as_str())?
        .map(|row| decode(row.value(), &reference.task_id, workspace))
        .transpose()
}

impl DecisionRef {
    /// One hop from a declaration to its decision as the notebook is now,
    /// computed on read and never stored. A superseded, removed or recreated
    /// decision is `decision_changed`: a recreated same-name decision has a
    /// different token and cannot inherit the old reference.
    pub(super) fn resolve<'a>(
        &self,
        tx: &redb::ReadTransaction,
        owner: Option<&'a Task>,
    ) -> FResult<Resolved<'a>> {
        let changed = ("decision_changed", None);
        let Some(owner) = owner else {
            return Ok(changed);
        };
        let Ok(decision) = owner.current_decision(&self.entry_id) else {
            return Ok(changed);
        };
        if owner.decision_ref(decision)? != *self {
            return Ok(changed);
        }
        let links = source_links(tx, decision)?;
        let status = if links.iter().all(|l| l["status"] == "fresh") {
            "current"
        } else {
            "decision_source_changed"
        };
        Ok((status, Some((decision, links))))
    }
}

/// Mark a rendered entry with what its `relies_on` resolves to now. Each
/// referenced notebook is decoded once per read. When the decision changed and
/// another stands in its place, a bounded quote names it; Foundry does not
/// repoint the declaration.
pub(in crate::task_context) fn relies_on_status(
    tx: &redb::ReadTransaction,
    workspace: &str,
    owners: &mut BTreeMap<String, Option<Task>>,
    reference: &DecisionRef,
    value: &mut Value,
) -> FResult<()> {
    if !owners.contains_key(&reference.task_id) {
        let owner = reference_owner(tx, workspace, reference)?;
        owners.insert(reference.task_id.clone(), owner);
    }
    let owner = owners[&reference.task_id].as_ref();
    let (status, _) = reference.resolve(tx, owner)?;
    value["relies_on_status"] = json!(status);
    if status == "decision_changed"
        && let Some(owner) = owner
        && let Some(now) = owner.standing_decision(&reference.entry_id)
    {
        let text = &now.entry.text;
        let quote = prefix(text, STANDING_QUOTE_BYTES);
        let mut standing = with_role(
            &now.entry,
            json!({"task_id":owner.task_id,"task_revision":owner.revision,
            "feature":owner.title,"entry_id":now.entry.id,"author":now.entry.author,"quote":quote}),
        );
        if quote.len() < text.len() {
            standing["original_bytes"] = json!(text.len());
            standing["quote_complete"] = json!(false);
        }
        value["relies_on_now"] = standing;
    }
    Ok(())
}

/// An indexed rule can be adopted independently by two features. A link
/// to the same file or a copied sentence without that source is insufficient.
fn exact_rule_sources<'a>(
    tx: &redb::ReadTransaction,
    decision: &'a StoredEntry,
) -> FResult<BTreeSet<&'a str>> {
    let mut exact = BTreeSet::new();
    let text = decision.entry.text.as_str();
    for link in decision.link_handles() {
        let h = store::HandleRef::parse(link)?;
        if h.end - h.start == text.len() as u64
            && let Some((meta, body)) = crate::boundary::source_in(tx, &h.path)?
            && meta.hash.starts_with(&h.sha32)
            && body.get(h.start as usize..h.end as usize) == Some(text)
        {
            exact.insert(link);
        }
    }
    Ok(exact)
}

impl Task {
    pub(in crate::task_context) fn current_decision(
        &self,
        entry_id: &str,
    ) -> FResult<&StoredEntry> {
        id(entry_id)?;
        let item = self
            .entries
            .iter()
            .find(|e| e.entry.id == entry_id)
            .ok_or(FoundryError::NotFound)?;
        if item.entry.kind == Kind::Decision && self.superseded(entry_id) {
            return Err(invalid(
                "decision was superseded. Use peek for its original and workspace source_review with your question to find requirements still linked to it. Use decision_uses on the current decision.",
            ));
        }
        if item.entry.kind != Kind::Decision || !item.view.selected {
            return Err(invalid(
                "select a current decision in the originating feature",
            ));
        }
        Ok(item)
    }

    /// The selected decision that stands where `entry_id` stood: the head of
    /// its `supersedes` chain, or a decision recreated under the same ID.
    pub(in crate::task_context) fn standing_decision(
        &self,
        entry_id: &str,
    ) -> Option<&StoredEntry> {
        let mut id = entry_id;
        for _ in 0..self.entries.len() {
            let Some(next) = self
                .entries
                .iter()
                .find(|e| e.entry.supersedes.as_deref() == Some(id))
            else {
                break;
            };
            id = &next.entry.id;
        }
        self.entries
            .iter()
            .find(|e| e.entry.id == id && e.entry.kind == Kind::Decision && e.view.selected)
    }

    pub(in crate::task_context) fn decision_ref(&self, item: &StoredEntry) -> FResult<DecisionRef> {
        // The workspace counter distinguishes a decision recreated under the
        // same IDs after forget, even when its words and attribution are identical.
        // Decisions from before this field existed retain their legacy identity.
        let identity = serde_json::to_vec(&(
            &self.workspace_id,
            &self.task_id,
            item.decision_revision,
            &item.entry,
        ))?;
        Ok(DecisionRef {
            task_id: self.task_id.clone(),
            entry_id: item.entry.id.clone(),
            token: crate::digest(&identity),
        })
    }

    pub(in crate::task_context) fn decision_uses(
        &self,
        tx: &redb::ReadTransaction,
        entry_id: &str,
        after: Option<&str>,
        include_source_review: bool,
        control: &Control,
    ) -> FResult<Value> {
        let decision = self.current_decision(entry_id)?;
        let links = source_links(tx, decision)?;
        if links.iter().any(|l| l["status"] != "fresh") {
            return Err(FoundryError::StaleHandle);
        }
        let quote = prefix(&decision.entry.text, PASSAGE_BYTES);
        let mut original = citation(self, decision, 0, quote, links);
        original["original_bytes"] = json!(decision.entry.text.len());
        let decision_sources = if include_source_review {
            Some(self.describe_cited_originals(
                tx,
                &mut original,
                source_review::SourceExamples::DecisionAndLineages,
                control,
            )?)
        } else {
            None
        };
        let reference = self.decision_ref(decision)?;
        let words = NoteWords::new(&decision.entry.text);
        let exact = exact_rule_sources(tx, decision)?;
        if let Some(cursor) = after {
            id(cursor)?;
        }
        let tasks = tx.open_table(TASKS)?;
        let rows = tasks.range::<&str>((
            after.map_or(Bound::Unbounded, Bound::Excluded),
            Bound::Unbounded,
        ))?;
        let mut dependents = Vec::new();
        let mut possible = Vec::new();
        let mut last = None;
        let mut stale = 0;
        let mut scanned = 0;
        let mut next = None;
        for row in rows {
            control.check()?;
            let (key, raw) = row?;
            if !charge_scan_record(&mut scanned, key.value(), raw.value().len())? {
                next = last;
                break;
            }
            if key.value() == self.task_id {
                last = Some(key.value().to_owned());
                continue;
            }
            let other = decode(raw.value(), key.value(), &self.workspace_id)?;
            if other.proposal.is_some() {
                last = Some(key.value().to_owned());
                continue;
            }
            let mut skipped_stale = 0;
            if let Some((confirmed, mut reason)) = other.reason_for_decision(
                tx,
                &reference,
                &exact,
                &words,
                control,
                &mut skipped_stale,
            )? {
                if dependents.len() + possible.len() == 8 {
                    next = last;
                    break;
                }
                reason["feature"] = json!(other.title);
                if confirmed {
                    if let Some(owner_sources) = &decision_sources {
                        other.describe_cited_originals(
                            tx,
                            &mut reason,
                            source_review::SourceExamples::CurrentForDependent(owner_sources),
                            control,
                        )?;
                        reason["needs_source_review"] = json!(
                            original["directly_cited_originals"] == "needs_review"
                                || reason["directly_cited_originals"] == "needs_review"
                        );
                    }
                    dependents.push(reason);
                } else {
                    reason["clarification"] = json!(format!(
                        "Does “{}” rely on this decision from “{}”, or do the passages only use similar wording?",
                        other.title, self.title
                    ));
                    possible.push(reason);
                }
            }
            last = Some(key.value().to_owned());
            stale += skipped_stale;
        }
        Ok(
            json!({"workspace_id":self.workspace_id,"feature":self.title,"decision":original,
            "decision_ref":reference,"dependents":dependents,"wording_matches":possible,"stale_evidence_omitted":stale,"next_after_id":next}),
        )
    }

    /// Prefer a declared, fresh requirement regardless of entry order. A
    /// wording match has its own output lane and never becomes a declaration.
    fn reason_for_decision(
        &self,
        tx: &redb::ReadTransaction,
        reference: &DecisionRef,
        exact: &BTreeSet<&str>,
        words: &NoteWords,
        control: &Control,
        stale: &mut usize,
    ) -> FResult<Option<(bool, Value)>> {
        let mut adopted = None;
        let mut suggestion = None;
        let mut best_words = 0;
        for item in &self.entries {
            control.check()?;
            let e = &item.entry;
            if !item.view.selected || self.superseded(&e.id) {
                continue;
            }
            let declared = e.relies_on.as_deref() == Some(reference);
            if !declared && (e.relies_on.is_some() || prior_kind(e).is_none()) {
                continue;
            }
            let shared_source = item
                .link_handles()
                .find(|link| exact.contains(link))
                .filter(|_| e.kind.protected() && item.sha256 == words.digest);
            let (offset, quote, score) = if declared || shared_source.is_some() {
                (0, prefix(&e.text, PASSAGE_BYTES), 0)
            } else {
                let Some((offset, quote, shared)) =
                    words.best_passage(prefix(&e.text, QUERY_BYTES))
                else {
                    continue;
                };
                if shared.len() <= best_words {
                    continue;
                }
                (offset, quote, shared.len())
            };
            let links = source_links(tx, item)?;
            if links.iter().any(|l| l["status"] != "fresh") {
                *stale += 1;
                continue;
            }
            let mut reason = citation(self, item, offset, quote, links);
            reason["original_bytes"] = json!(e.text.len());
            reason["kind"] = json!(e.kind);
            if declared {
                reason["basis"] = json!("declared_dependency");
                return Ok(Some((true, reason)));
            }
            if let Some(link) = shared_source {
                reason["basis"] = json!("same_required_source_passage");
                reason["shared_source"] = json!(link);
                adopted.get_or_insert((true, reason));
                continue;
            }
            best_words = score;
            suggestion = Some((false, reason));
        }
        Ok(adopted.or(suggestion))
    }
}
