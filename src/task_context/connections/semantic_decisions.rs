//! Title-blind recovery of current workspace decisions. A model ranks quotations;
//! only the original saved record supplies a decision and its provenance.
use super::*;

const LEAD_LIMIT: usize = 2;

struct Passage {
    reference: DecisionRef,
    revision: u64,
    quote: String,
    wording: Option<String>,
}

// Both lexical slots can come from the same feature and repeat the same
// words. Preserve those passages and use one slot for a different decision.
fn repeated_match_decision(candidates: &[Value]) -> Option<(&str, &str)> {
    let [a, b] = candidates else { return None };
    let (decision, account) = match (a["kind"].as_str()?, b["kind"].as_str()?) {
        ("decision", "attributed_account") => (a, b),
        ("attributed_account", "decision") => (b, a),
        _ => return None,
    };
    let words = decision["shared_words"].as_array()?;
    if words.is_empty()
        || account["shared_words"].as_array() != Some(words)
        || decision["task_id"] != account["task_id"]
        || decision.get("via_requirement").is_some()
        || decision.get("replaces").is_some()
    {
        return None;
    }
    Some((
        decision["task_id"].as_str()?,
        decision["entry_id"].as_str()?,
    ))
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
            // A withheld rule did match the wording. Ranking the remaining
            // decisions would offer a different one in its place.
            lookup.get("withheld").is_none()
                && (lookup["recovery_question"].is_string() || lookup["clarification"].is_string())
        } else {
            candidates.iter().all(|c| c["kind"] == "attributed_account")
        };
        let already_offered = repeated_match_decision(candidates)
            .map(|(task, entry)| (task.to_owned(), entry.to_owned()));
        if !needs_decision && already_offered.is_none() {
            return Ok(lookup);
        }
        let lead_limit = if already_offered.is_some() {
            1
        } else {
            LEAD_LIMIT
        };
        let mut passages = Vec::new();
        let mut passage_bytes = 0;
        // Decisions skipped for a link that is not fresh. Reported as a count
        // only, and only for a finished scan: ranking has no wording bar.
        let mut stale = 0_usize;
        {
            let tx = self.db.begin_read()?;
            let table = tx.open_table(TASKS)?;
            for row in table.iter()? {
                control.check()?;
                let (key, raw) = row?;
                let task = decode(raw.value(), key.value(), workspace)?;
                if task.proposal.is_some() {
                    continue;
                }
                for item in &task.entries {
                    control.check()?;
                    let entry = &item.entry;
                    if entry.kind != Kind::Decision
                        || !item.view.selected
                        || task.superseded(&entry.id)
                    {
                        continue;
                    }
                    if source_links(&tx, item)?
                        .iter()
                        .any(|link| link["status"] != "fresh")
                    {
                        stale += 1;
                        continue;
                    }
                    let reference = task.decision_ref(item)?;
                    let quote = prefix(&entry.text, PASSAGE_BYTES);
                    let wording = task
                        .decision_wording(&tx, &entry.id, None)?
                        .and_then(SourceCitation::wording);
                    passage_bytes += reference.task_id.len()
                        + reference.entry_id.len()
                        + reference.token.len()
                        + quote.len()
                        + wording.map_or(0, str::len);
                    if passage_bytes > MAX_REQUEST_BYTES {
                        lookup["semantic_fallback"] = json!("passage_budget");
                        return Ok(lookup);
                    }
                    passages.push(Passage {
                        reference,
                        revision: task.revision,
                        quote: quote.to_owned(),
                        wording: wording.map(str::to_owned),
                    });
                }
            }
        }
        if stale > 0 {
            lookup["semantic_stale_omitted"] = json!(stale);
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
            if already_offered.as_ref().is_some_and(|(task, entry)| {
                *task == reference.task_id && *entry == reference.entry_id
            }) {
                continue;
            }
            let Some(raw) = table.get(reference.task_id.as_str())? else {
                continue;
            };
            let task = decode(raw.value(), &reference.task_id, workspace)?;
            if task.revision != passage.revision {
                continue;
            }
            if ranked_by_wording
                && task
                    .decision_wording(&tx, &reference.entry_id, None)?
                    .and_then(SourceCitation::wording)
                    != passage.wording.as_deref()
            {
                continue;
            }
            let Ok(item) = task.current_decision(&reference.entry_id) else {
                continue;
            };
            if task.decision_ref(item)? != *reference {
                continue;
            }
            let links = source_links(&tx, item)?;
            if links.iter().any(|link| link["status"] != "fresh") {
                stale += 1;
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
            if leads.len() == lead_limit {
                break;
            }
        }
        if stale > 0 {
            lookup["semantic_stale_omitted"] = json!(stale);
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
    fn repeated_words_offer_one_different_decision() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("root");
        std::fs::create_dir(&root).unwrap();
        let engine = Engine::initialize(&dir.path().join("store"), &root).unwrap();
        let workspace = engine.workspace_id().unwrap();
        let ctl = Control::unbounded();
        let cmd = |task, command| {
            let request = crate::task_context::parse(
                json!({"workspace_id":workspace,"task_id":task,"command":command}),
            )
            .unwrap();
            engine.task_context(&request, &ctl).unwrap()
        };
        let add = |id, text| {
            json!({"op":"add","entry":{
                "id":id,"kind":"decision","text":text,"author":"Mo","provenance":"review","source_links":[]
            }})
        };
        let owner = cmd("reports", json!({"op":"create","title":"Reports"}));
        let owner = cmd(
            "reports",
            json!({"op":"apply","expected_revision":owner["revision"],"edits":[add("keep","Send a weekly report.")]}),
        );
        cmd(
            "reports",
            json!({"op":"capture","expected_revision":owner["revision"],"author":"Li","source":"minutes","text":"A weekly report is under discussion."}),
        );
        let other = cmd("archives", json!({"op":"create","title":"Archives"}));
        cmd(
            "archives",
            json!({"op":"apply","expected_revision":other["revision"],"edits":[add("keep","Preserve the circular."),add("unused","Deliver a parcel.")]}),
        );
        let ordinary = engine
            .find_decisions(
                &workspace,
                "Which weekly report may we discard?",
                None,
                &ctl,
            )
            .unwrap();
        let candidates = ordinary["candidates"].as_array().unwrap();
        assert_eq!(candidates.len(), 2);
        let decision = candidates
            .iter()
            .find(|c| c["kind"] == "decision")
            .unwrap()
            .clone();
        let account = candidates
            .iter()
            .find(|c| c["kind"] == "attributed_account")
            .unwrap()
            .clone();
        // The highest score repeats the ordinary decision. Another feature
        // uses the same entry ID. It should occupy the only additional slot.
        for pair in [json!([decision, account]), json!([account, decision])] {
            let mut lookup = ordinary.clone();
            lookup["candidates"] = pair;
            let result = engine
                .semantic_decision_leads(&workspace, lookup.clone(), &ctl, |texts| {
                    assert_eq!(
                        texts,
                        &[
                            "Preserve the circular.",
                            "Deliver a parcel.",
                            "Send a weekly report."
                        ]
                    );
                    Ok(vec![0.8, 0.4, 1.0])
                })
                .unwrap();
            let leads = result["semantic_leads"].as_array().unwrap();
            assert_eq!(leads.len(), 1);
            assert_eq!(leads[0]["task_id"], "archives");
            assert_eq!(leads[0]["entry_id"], "keep");
            assert_eq!(result["candidates"], lookup["candidates"]);
            assert_eq!(result["clarification"], lookup["clarification"]);
        }
        let mut other_words = account.clone();
        other_words["shared_words"] = json!(["delivery", "route"]);
        let mut other_feature = account.clone();
        other_feature["task_id"] = json!("another");
        let mut declared = decision.clone();
        declared["via_requirement"] = json!({"entry_id":"handoff"});
        for pair in [
            json!([decision, other_words]),
            json!([decision, other_feature]),
            json!([declared, account]),
        ] {
            let ordinary = json!({"candidates":pair,"clarification":"Which passage?"});
            let kept = engine
                .semantic_decision_leads(&workspace, ordinary.clone(), &ctl, |_| {
                    panic!("independent or declared evidence keeps the ordinary route")
                })
                .unwrap();
            assert_eq!(kept, ordinary);
        }
    }

    #[test]
    fn ranks_only_current_decisions_and_rechecks_after_scoring() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("root");
        std::fs::create_dir(&root).unwrap();
        let engine = Engine::initialize(&dir.path().join("store"), &root).unwrap();
        let workspace = engine.workspace_id().unwrap();
        let ctl = Control::unbounded();
        let send = |id: &str, command| {
            let r = crate::task_context::parse(
                json!({"workspace_id":workspace,"task_id":id,"command":command}),
            )
            .unwrap();
            engine.task_context(&r, &ctl).unwrap()
        };
        let cmd = |command| send("fixture", command);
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
        let withheld = json!({"candidates":[],"clarification":"A rule was withheld.","withheld":[{"entry_id":"first"}]});
        let unchanged = engine
            .semantic_decision_leads(&workspace, withheld.clone(), &ctl, |_| {
                panic!("a withheld rule already answers the wording")
            })
            .unwrap();
        assert_eq!(unchanged, withheld);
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
        for i in 0..33 {
            let task = format!("z-{i:02}");
            let created = send(&task, json!({"op":"create","title":"Independent notebook"}));
            if i == 32 {
                send(
                    &task,
                    json!({"op":"apply","expected_revision":created["revision"],
                    "edits":[add("tail","decision","Archive by consent")]}),
                );
            }
        }
        let result = engine
            .semantic_decision_leads(
                &workspace,
                json!({"candidates":[],"recovery_question":"Which feature?"}),
                &ctl,
                |texts| {
                    assert_eq!(texts.len(), 10);
                    Ok(texts
                        .iter()
                        .map(|&t| if t == "Archive by consent" { 1.0 } else { 0.0 })
                        .collect())
                },
            )
            .unwrap();
        assert_eq!(result["semantic_leads"][0]["entry_id"], "tail");
    }

    #[test]
    fn counts_decisions_skipped_for_a_stale_link() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("root");
        std::fs::create_dir(&root).unwrap();
        let engine = Engine::initialize(&dir.path().join("store"), &root).unwrap();
        let workspace = engine.workspace_id().unwrap();
        let ctl = Control::unbounded();
        let send = |id: &str, command| {
            let r = crate::task_context::parse(
                json!({"workspace_id":workspace,"task_id":id,"command":command}),
            )
            .unwrap();
            engine.task_context(&r, &ctl).unwrap()
        };
        let add = |id: &str, words: &str, links: Value| json!({"op":"add","entry":{"id":id,"kind":"decision","text":words,"author":"owner","provenance":"meeting","source_links":links}});
        let rule = "fn export_guard() -> bool { true }";
        let source = format!("fn unrelated() {{}}\n{rule}\n");
        let moved = format!("// audited\n{source}");
        engine.replace_source("export.rs", &source).unwrap();
        let start = source.find(rule).unwrap();
        let handle = format!(
            "export.rs#{start}-{}@{}.{}",
            start + rule.len(),
            &crate::digest(source.as_bytes())[..32],
            &workspace[..16]
        );
        let guard = "Sealed ledgers leave only after two custodians countersign.";
        let rev = send("a-guard", json!({"op":"create","title":"Export"}))["revision"].clone();
        send(
            "a-guard",
            json!({"op":"apply","expected_revision":rev,"edits":[add("guard",guard,json!([handle]))]}),
        );
        let lookup = json!({"candidates":[],"matching":0,"recovery_question":"Which feature?"});
        let rank = |lookup: &Value, scored: &dyn Fn()| {
            engine
                .semantic_decision_leads(&workspace, lookup.clone(), &ctl, |texts| {
                    scored();
                    Ok(vec![0.9; texts.len()])
                })
                .unwrap()
        };
        let fresh = rank(&lookup, &|| ());
        assert_eq!(fresh["semantic_leads"][0]["entry_id"], "guard");
        let keys: Vec<_> = fresh.as_object().unwrap().keys().cloned().collect();
        assert_eq!(
            keys,
            [
                "candidates",
                "matching",
                "recovery_question",
                "semantic_fallback",
                "semantic_leads"
            ]
        );
        // A line above the linked bytes moves them: the link is not fresh.
        engine.replace_source("export.rs", &moved).unwrap();
        let skipped = rank(&lookup, &|| panic!("no current decision to rank"));
        assert_eq!(skipped["semantic_stale_omitted"], 1);
        assert!(skipped.get("semantic_leads").is_none());
        assert!(!skipped.to_string().contains("custodians"), "{skipped}");
        // The same skip after scoring, when the link moves during inference.
        engine.replace_source("export.rs", &source).unwrap();
        let raced = rank(&lookup, &|| {
            engine.replace_source("export.rs", &moved).unwrap();
        });
        assert_eq!(raced["semantic_leads"], json!([]));
        assert_eq!(raced["semantic_stale_omitted"], 1);
        // A scan stopped by the passage budget did not finish; it counts nothing.
        let long = |i: usize, j: usize| {
            let mut words = format!("Decision {i} {j}.");
            while words.len() < PASSAGE_BYTES {
                words.push_str(" Spare.");
            }
            words.truncate(PASSAGE_BYTES);
            words
        };
        for i in 0..17 {
            let task = format!("z-{i:02}");
            let mut rev = send(&task, json!({"op":"create","title":"Bulk"}))["revision"].clone();
            for batch in 0..4 {
                let edits: Vec<_> = (0..32)
                    .map(|k| {
                        let j = batch * 32 + k;
                        add(&format!("d{j}"), &long(i, j), json!([]))
                    })
                    .collect();
                rev = send(
                    &task,
                    json!({"op":"apply","expected_revision":rev,"edits":edits}),
                )["revision"]
                    .clone();
            }
        }
        let stopped = rank(&lookup, &|| panic!("the pool is over budget"));
        assert_eq!(stopped["semantic_fallback"], "passage_budget");
        assert!(stopped.get("semantic_stale_omitted").is_none());
    }
}
