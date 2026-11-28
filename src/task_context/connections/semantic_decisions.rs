//! Title-blind recovery on a small workspace. A model ranks quotations;
//! only the original saved record supplies a decision and its provenance.
use super::*;

const TASK_LIMIT: usize = 32;
const DECISION_LIMIT: usize = 8;
const LEAD_LIMIT: usize = 2;

struct Passage {
    reference: DecisionRef,
    revision: u64,
    quote: String,
    wording: Option<String>,
}

impl Engine {
    pub(crate) fn semantic_decision_leads(
        &self,
        workspace: &str,
        mut lookup: Value,
        control: &Control,
        score: impl FnOnce(&[&str]) -> Result<Vec<f64>, String>,
    ) -> FResult<Value> {
        let Some(candidates) = lookup["candidates"].as_array() else {
            return Ok(lookup);
        };
        let needs_decision = if candidates.is_empty() {
            lookup["recovery_question"].is_string() || lookup["clarification"].is_string()
        } else {
            candidates.iter().all(|c| c["kind"] == "attributed_account")
        };
        if !needs_decision {
            return Ok(lookup);
        }
        let mut passages = Vec::new();
        {
            let tx = self.db.begin_read()?;
            let table = tx.open_table(TASKS)?;
            for (i, row) in table.iter()?.enumerate() {
                control.check()?;
                if i == TASK_LIMIT {
                    lookup["semantic_fallback"] = json!("workspace_limit");
                    return Ok(lookup);
                }
                let (key, raw) = row?;
                let task = decode(raw.value(), key.value(), workspace)?;
                if task.proposal.is_some() {
                    continue;
                }
                for item in &task.entries {
                    let entry = &item.entry;
                    if entry.kind != Kind::Decision
                        || !item.view.selected
                        || task.superseded(&entry.id)
                    {
                        continue;
                    }
                    if source_links(&tx, entry)?
                        .iter()
                        .any(|link| link["status"] != "fresh")
                    {
                        continue;
                    }
                    if passages.len() == DECISION_LIMIT {
                        lookup["semantic_fallback"] = json!("decision_limit");
                        return Ok(lookup);
                    }
                    passages.push(Passage {
                        reference: task.decision_ref(item)?,
                        revision: task.revision,
                        quote: prefix(&entry.text, PASSAGE_BYTES).to_owned(),
                        wording: task.decision_wording(&tx, &entry.id)?.map(str::to_owned),
                    });
                }
            }
        }
        if passages.is_empty() {
            return Ok(lookup);
        }
        control.check()?;
        let mut texts: Vec<_> = passages.iter().map(|p| p.quote.as_str()).collect();
        texts.extend(passages.iter().filter_map(|p| p.wording.as_deref()));
        let scores = score(&texts);
        control.check()?;
        let scores = match scores {
            Ok(scores) if scores.len() == texts.len() && scores.iter().all(|s| s.is_finite()) => {
                scores
            }
            Ok(_) => {
                lookup["semantic_fallback"] = json!("invalid_scores");
                return Ok(lookup);
            }
            Err(reason) => {
                lookup["semantic_fallback"] = json!(reason);
                return Ok(lookup);
            }
        };
        let (quotes, wordings) = scores.split_at(passages.len());
        let mut wordings = wordings.iter();
        let mut ranked = Vec::with_capacity(passages.len());
        for (passage, &quote_score) in passages.into_iter().zip(quotes) {
            let wording_score = passage
                .wording
                .as_ref()
                .and_then(|_| wordings.next())
                .copied();
            ranked.push((
                wording_score.unwrap_or(quote_score).max(quote_score),
                wording_score.is_some_and(|s| s > quote_score),
                passage,
            ));
        }
        ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
        // Validate the returned identity, view and linked sources after inference.
        let tx = self.db.begin_read()?;
        let table = tx.open_table(TASKS)?;
        let mut leads = Vec::new();
        for (_, ranked_by_wording, passage) in ranked {
            control.check()?;
            let reference = &passage.reference;
            let Some(raw) = table.get(reference.task_id.as_str())? else {
                continue;
            };
            let task = decode(raw.value(), &reference.task_id, workspace)?;
            if task.revision != passage.revision {
                continue;
            }
            if ranked_by_wording
                && task.decision_wording(&tx, &reference.entry_id)? != passage.wording.as_deref()
            {
                continue;
            }
            let Ok(item) = task.current_decision(&reference.entry_id) else {
                continue;
            };
            if task.decision_ref(item)? != *reference {
                continue;
            }
            let links = source_links(&tx, &item.entry)?;
            if links.iter().any(|link| link["status"] != "fresh") {
                continue;
            }
            let mut lead = citation(&task, item, 0, &passage.quote, links);
            lead["feature"] = json!(task.title);
            lead["kind"] = json!(PriorKind::Decision);
            lead["original_bytes"] = json!(item.entry.text.len());
            task.describe_cited_originals(
                &tx,
                &mut lead,
                source_review::SourceExamples::Changed,
                control,
            )?;
            leads.push(lead);
            if leads.len() == LEAD_LIMIT {
                break;
            }
        }
        lookup["semantic_fallback"] = json!("local_decision_passages");
        lookup["semantic_leads"] = json!(leads);
        Ok(lookup)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confirmed_wording_can_recover_the_saved_quote_until_withdrawn() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("root");
        std::fs::create_dir(&root).unwrap();
        let engine = Engine::initialize(&dir.path().join("store"), &root).unwrap();
        let workspace = engine.workspace_id().unwrap();
        let ctl = Control::unbounded();
        let cmd = |task: &str, command| {
            let request = crate::task_context::parse(
                json!({"workspace_id":workspace,"task_id":task,"command":command}),
            )
            .unwrap();
            engine.task_context(&request, &ctl).unwrap()
        };
        let n = cmd("minutes", json!({"op":"create","title":"Minutes"}));
        let n = cmd(
            "minutes",
            json!({"op":"capture","source":"review","author":"Mo","text":"Keep a separate draft.","expected_revision":n["revision"]}),
        );
        let f = cmd("editing", json!({"op":"create","title":"Editing"}));
        let quote = "Preserve the redline.";
        let wording = "Can the reviewer hang on to their work?";
        let f = cmd(
            "editing",
            json!({"op":"apply","expected_revision":f["revision"],"edits":[{"op":"add","entry":{"id":"retain","kind":"decision","author":"Mo","text":quote,"provenance":"review","source_links":[]}}]}),
        );
        let link = cmd(
            "editing",
            json!({"op":"cite_source","expected_revision":f["revision"],"entry_id":"retain","origin_task_id":"minutes","origin_entry_id":n["entry_id"],"capture_revision":n["capture_revision"],"quote":"Keep a separate draft.","author":"Mo","wording":wording}),
        );
        let lookup = json!({"candidates":[],"recovery_question":"Which rule?"});
        let result = engine
            .semantic_decision_leads(&workspace, lookup.clone(), &ctl, |texts| {
                assert_eq!(texts, &[quote, wording]);
                Ok(vec![0.1, 0.9])
            })
            .unwrap();
        assert_eq!(result["semantic_leads"][0]["quote"], quote);
        assert_eq!(result["semantic_leads"][0]["entry_id"], "retain");
        assert_eq!(result["semantic_leads"].as_array().unwrap().len(), 1);
        // The original belongs to another task. Its selection can change
        // during scoring without advancing the decision's own revision.
        let select_source = |revision: &Value, selected| {
            cmd(
                "minutes",
                json!({
                    "op":"apply","expected_revision":revision,"edits":[{
                        "op":"select","entry_id":n["entry_id"],"selected":selected
                    }]
                }),
            )
        };
        let mut source_revision = n["revision"].clone();
        let raced = engine
            .semantic_decision_leads(&workspace, lookup.clone(), &ctl, |_| {
                source_revision = select_source(&source_revision, false)["revision"].clone();
                Ok(vec![0.1, 0.9])
            })
            .unwrap();
        assert_eq!(raced["semantic_leads"], json!([]));
        select_source(&source_revision, true);
        cmd(
            "editing",
            json!({"op":"withdraw_citation","expected_revision":link["revision"],"citation_revision":link["citation_revision"],"author":"Mo"}),
        );
        engine
            .semantic_decision_leads(&workspace, lookup, &ctl, |texts| {
                assert_eq!(texts, &[quote]);
                Ok(vec![0.1])
            })
            .unwrap();
    }

    #[test]
    fn ranks_only_current_decisions_and_rechecks_after_scoring() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("root");
        std::fs::create_dir(&root).unwrap();
        let engine = Engine::initialize(&dir.path().join("store"), &root).unwrap();
        let workspace = engine.workspace_id().unwrap();
        let ctl = Control::unbounded();
        let cmd = |command| {
            let r = crate::task_context::parse(
                json!({"workspace_id":workspace,"task_id":"fixture","command":command}),
            )
            .unwrap();
            engine.task_context(&r, &ctl).unwrap()
        };
        let add = |id: &str, kind: &str, words: &str| json!({"op":"add","entry":{"id":id,"kind":kind,"text":words,"author":"owner","provenance":"meeting","source_links":[]}});
        let rev = cmd(json!({"op":"create","title":"Samples"}))["revision"].clone();
        let rev = cmd(json!({"op":"apply","expected_revision":rev,"edits":[add("first","decision","Keep the paper trail"),add("second","decision","Send a weekly report"),add("note","observation","A note")]}))["revision"].clone();
        let lookup = json!({"candidates":[],"matching":0,"recovery_question":"Which feature?"});
        let result = engine
            .semantic_decision_leads(&workspace, lookup.clone(), &ctl, |texts| {
                assert_eq!(texts, &["Keep the paper trail", "Send a weekly report"]);
                Ok(vec![0.1, 0.9])
            })
            .unwrap();
        assert_eq!(result["semantic_leads"][0]["entry_id"], "second");
        assert_eq!(result["semantic_leads"][0]["task_revision"], rev);
        assert_eq!(result["candidates"], json!([]));
        assert_eq!(result["recovery_question"], "Which feature?");
        for ordinary in [
            json!({"candidates": [], "clarification":"Which rule?"}),
            json!({"candidates":[{"kind":"attributed_account","quote":"The meeting account."}], "clarification":null}),
        ] {
            let recovered = engine
                .semantic_decision_leads(&workspace, ordinary.clone(), &ctl, |_| Ok(vec![0.1, 0.9]))
                .unwrap();
            assert_eq!(recovered["semantic_leads"][0]["entry_id"], "second");
            assert_eq!(recovered["candidates"], ordinary["candidates"]);
            assert_eq!(recovered["clarification"], ordinary["clarification"]);
        }
        for kind in ["decision", "indexed_passage", "explicit_promise"] {
            let ordinary = json!({"candidates":[{"kind":"attributed_account"},{"kind":kind}]});
            let unchanged = engine
                .semantic_decision_leads(&workspace, ordinary.clone(), &ctl, |_| {
                    panic!("a grounded result keeps its ordinary route")
                })
                .unwrap();
            assert_eq!(unchanged, ordinary);
        }
        let unavailable = engine
            .semantic_decision_leads(&workspace, lookup.clone(), &ctl, |_| {
                Err("provider_busy".into())
            })
            .unwrap();
        assert_eq!(unavailable["semantic_fallback"], "provider_busy");
        assert!(unavailable.get("semantic_leads").is_none());
        let changed = engine
            .semantic_decision_leads(&workspace, lookup.clone(), &ctl, |_| {
                let mut replacement = add("correction", "decision", "Keep the signed paper trail");
                replacement["entry"]["supersedes"] = json!("first");
                cmd(json!({"op":"apply","expected_revision":rev,"edits":[replacement]}));
                Ok(vec![1.0, 0.0])
            })
            .unwrap();
        assert_eq!(changed["semantic_leads"], json!([]));
        let refreshed = engine
            .semantic_decision_leads(&workspace, lookup, &ctl, |texts| {
                assert_eq!(
                    texts,
                    &["Send a weekly report", "Keep the signed paper trail"]
                );
                Ok(vec![0.1, 0.9])
            })
            .unwrap();
        assert_eq!(refreshed["semantic_leads"][0]["entry_id"], "correction");
        let extra = (0..7)
            .map(|i| add(&format!("extra-{i}"), "decision", "Another decision"))
            .collect::<Vec<_>>();
        let revision = cmd(json!({"op":"inspect"}))["revision"].clone();
        cmd(json!({"op":"apply","expected_revision":revision,"edits":extra}));
        let limited = engine
            .semantic_decision_leads(
                &workspace,
                json!({"candidates":[],"recovery_question":"Which feature?"}),
                &ctl,
                |_| panic!("partial pools cannot go to the model"),
            )
            .unwrap();
        assert_eq!(limited["semantic_fallback"], "decision_limit");
        assert!(limited.get("semantic_leads").is_none());
    }
}
