use context_foundry::usage::economics::report;
use serde_json::{Value, json};
use std::path::Path;

fn receipt(request: &str, input: u64, output: u64, cached: u64, cost: u64) -> Value {
    json!({"v":1,"session_id":"session","request_id":request,"adapter_id":"fixture","model_id":"fixture-model","context_ids":[],
        "input_tokens":input,"output_tokens":output,"cached_input_tokens":cached,
        "cost_microunits":cost,"currency":"USD","cost_basis":"reported","outcome":"complete"})
}
fn write(dir: &Path, name: &str, rows: &[Value]) {
    std::fs::write(
        dir.join(name),
        rows.iter().map(|r| format!("{r}\n")).collect::<String>(),
    )
    .unwrap();
}
fn save(dir: &Path, manifest: &Value) -> std::path::PathBuf {
    let path = dir.join("manifest.json");
    std::fs::write(&path, serde_json::to_vec(manifest).unwrap()).unwrap();
    path
}
fn attempt(id: &str, outcome: &str, log: &str) -> Value {
    json!({"id":id,"task":"repair","outcome":outcome,"verification_sha256":"a".repeat(64),"usage":{"receipts":log,"expected_requests":1}})
}
fn manifest() -> Value {
    json!({"v":1,"reuse_completions":10,"attempts":[attempt("failed-first","failed","failed.jsonl"),attempt("retry","passed","passed.jsonl")],
        "shared":[{"phase":"bootstrap","usage":{"receipts":"bootstrap.jsonl","expected_requests":1}}]})
}
fn fixture(dir: &Path) {
    write(dir, "failed.jsonl", &[receipt("a", 100, 10, 80, 20)]);
    write(dir, "passed.jsonl", &[receipt("b", 50, 5, 20, 10)]);
    write(dir, "bootstrap.jsonl", &[receipt("c", 1000, 0, 0, 100)]);
}

#[test]
fn economics_counts_failures_and_fixed_cost_once_and_separates_projection() {
    let dir = tempfile::tempdir().unwrap();
    fixture(dir.path());
    let path = save(dir.path(), &manifest());
    let result = report(&path).unwrap();
    assert_eq!(result["reported_completed_tasks"], 1);
    assert_eq!(result["failed_attempts"], 1);
    assert_eq!(result["tokens_per_reported_completion"], 1165.0);
    assert_eq!(result["uncached_input_tokens"], 1050);
    assert_eq!(result["costs"]["USD"]["known_total_microunits"], 130);
    assert_eq!(
        result["costs"]["USD"]["observed_per_reported_completion"],
        130.0
    );
    assert_eq!(
        result["costs"]["USD"]["projected_per_reported_completion"],
        40.0
    );
    assert_eq!(result["comparison"], "not_performed");
    assert_eq!(
        result["logs"][0]["summary"]["input_sha256"],
        context_foundry::digest(&std::fs::read(dir.path().join("failed.jsonl")).unwrap())
    );
    let cli = std::process::Command::new(env!("CARGO_BIN_EXE_foundry"))
        .args(["usage", "economics", "--manifest"])
        .arg(&path)
        .output()
        .unwrap();
    assert!(
        cli.status.success(),
        "{}",
        String::from_utf8_lossy(&cli.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&cli.stdout).unwrap(),
        result
    );
}

#[test]
fn partial_usage_unknown_requests_and_failed_tasks_cannot_claim_completion_economics() {
    let dir = tempfile::tempdir().unwrap();
    fixture(dir.path());
    let mut m = manifest();
    m["attempts"][1]["outcome"] = "failed".into();
    let result = report(&save(dir.path(), &m)).unwrap();
    assert!(result["tokens_per_reported_completion"].is_null());
    assert!(result["costs"]["USD"]["observed_per_reported_completion"].is_null());
    m = manifest();
    m["attempts"][1]["usage"]["expected_requests"] = 2.into();
    let result = report(&save(dir.path(), &m)).unwrap();
    assert_eq!(result["usage_complete_for_declared_requests"], false);
    assert!(result["tokens_per_reported_completion"].is_null());
    assert!(result["costs"]["USD"]["observed_per_reported_completion"].is_null());
    let mut partial = receipt("b", 50, 5, 20, 10);
    for field in [
        "input_tokens",
        "cached_input_tokens",
        "cost_microunits",
        "currency",
        "cost_basis",
    ] {
        partial.as_object_mut().unwrap().remove(field);
    }
    write(dir.path(), "passed.jsonl", &[partial]);
    let result = report(&save(dir.path(), &manifest())).unwrap();
    assert_eq!(
        result["logs"][1]["summary"]["receipts_missing_usage"], 0,
        "old any-category subtotal remains compatible"
    );
    assert_eq!(result["logs"][1]["summary"]["missing"]["input_tokens"], 1);
    assert!(result["tokens_per_reported_completion"].is_null());
    assert!(result["uncached_input_tokens"].is_null());
    assert!(result["costs"]["USD"]["projected_per_reported_completion"].is_null());
    assert_eq!(
        result["attempt_subtotals"]["output_tokens"], 15,
        "known failed/partial usage remains visible"
    );
}

#[test]
fn duplicate_request_attribution_invalid_outcomes_and_overflows_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    fixture(dir.path());
    let duplicated = receipt("a", 100, 10, 80, 20);
    write(
        dir.path(),
        "failed.jsonl",
        &[duplicated.clone(), duplicated.clone()],
    );
    assert_eq!(
        report(&save(dir.path(), &manifest())).unwrap()["logs"][0]["summary"]["duplicate_retries_ignored"],
        1
    );
    write(dir.path(), "passed.jsonl", &[duplicated]);
    assert!(report(&save(dir.path(), &manifest())).is_err());
    fixture(dir.path());
    let mut m = manifest();
    m["attempts"][1]["verification_sha256"] = Value::Null;
    assert!(report(&save(dir.path(), &m)).is_err());
    m["attempts"][1]["outcome"] = "unknown".into();
    assert!(report(&save(dir.path(), &m)).unwrap()["tokens_per_reported_completion"].is_null());
    write(
        dir.path(),
        "bootstrap.jsonl",
        &[receipt("c", u64::MAX, 0, 0, 100)],
    );
    assert!(report(&save(dir.path(), &manifest())).is_err());
}

/// One attempt: id, task, outcome, `rule_reached` and `pair`.
type Row<'a> = (&'a str, &'a str, &'a str, Option<bool>, Option<&'a str>);

/// A manifest of the given attempts, each with its own one-request log.
fn gated(dir: &Path, rows: &[Row]) -> Value {
    let attempts: Vec<Value> = rows
        .iter()
        .enumerate()
        .map(|(i, (id, task, outcome, reached, pair))| {
            let log = format!("{id}.jsonl");
            write(dir, &log, &[receipt(&format!("r{i}"), 100, 10, 0, 5)]);
            let mut a = attempt(id, outcome, &log);
            a["task"] = (*task).into();
            if let Some(reached) = reached {
                a["rule_reached"] = (*reached).into();
            }
            if let Some(pair) = pair {
                a["pair"] = (*pair).into();
            }
            a
        })
        .collect();
    json!({"v":1,"reuse_completions":1,"attempts":attempts,"shared":[]})
}

#[test]
fn rule_gate_scores_only_reached_rules() {
    let dir = tempfile::tempdir().unwrap();
    let m = gated(
        dir.path(),
        &[
            ("kept", "t1", "passed", Some(true), None),
            ("broke", "t2", "failed", Some(true), None),
            ("never-arrived", "t3", "failed", Some(false), None),
        ],
    );
    let result = report(&save(dir.path(), &m)).unwrap();
    assert_eq!(
        result["outcome_scoring"]["rule_gate"],
        json!({"declared":3,"scored":2,"passed":1,"not_reached":["never-arrived"]})
    );
    // The delivery miss is not a rule failure, and its usage still counts.
    assert_eq!(result["failed_attempts"], 2);
    assert_eq!(result["attempt_subtotals"]["input_tokens"], 300);
    assert_eq!(result["attempt_subtotals"]["output_tokens"], 30);

    // An attempt that declares nothing is outside the gate; an unknown
    // outcome is declared but not scored.
    let m = gated(
        dir.path(),
        &[
            ("plain", "t1", "passed", None, None),
            ("open", "t2", "unknown", Some(true), None),
        ],
    );
    let result = report(&save(dir.path(), &m)).unwrap();
    assert_eq!(
        result["outcome_scoring"]["rule_gate"],
        json!({"declared":1,"scored":0,"passed":0,"not_reached":[]})
    );
}

#[test]
fn minimal_pair_needs_both_members() {
    let dir = tempfile::tempdir().unwrap();
    // A default answer that is right for only one member earns no pair credit.
    let m = gated(
        dir.path(),
        &[
            ("keep", "keep-copy", "passed", None, Some("copy")),
            ("drop", "drop-copy", "failed", None, Some("copy")),
        ],
    );
    let result = report(&save(dir.path(), &m)).unwrap();
    assert_eq!(
        result["outcome_scoring"]["pairs"],
        json!({"declared":1,"scored":1,"both_passed":0})
    );
    assert_eq!(
        result["reported_completed_tasks"], 1,
        "completion is unchanged"
    );

    let both = gated(
        dir.path(),
        &[
            ("keep", "keep-copy", "passed", Some(true), Some("copy")),
            ("drop", "drop-copy", "passed", Some(true), Some("copy")),
        ],
    );
    assert_eq!(
        report(&save(dir.path(), &both)).unwrap()["outcome_scoring"]["pairs"],
        json!({"declared":1,"scored":1,"both_passed":1})
    );
    // A member whose rule never arrived, or whose outcome is unknown, leaves
    // the pair declared and unscored.
    for (outcome, reached) in [("passed", Some(false)), ("unknown", None)] {
        let m = gated(
            dir.path(),
            &[
                ("keep", "keep-copy", "passed", None, Some("copy")),
                ("drop", "drop-copy", outcome, reached, Some("copy")),
            ],
        );
        assert_eq!(
            report(&save(dir.path(), &m)).unwrap()["outcome_scoring"]["pairs"],
            json!({"declared":1,"scored":0,"both_passed":0})
        );
    }

    // A label on one attempt, on three, on two attempts of one task, or blank.
    let refused: [&[Row]; 4] = [
        &[
            ("a", "t1", "passed", None, Some("p")),
            ("b", "t2", "passed", None, None),
        ],
        &[
            ("a", "t1", "passed", None, Some("p")),
            ("b", "t2", "passed", None, Some("p")),
            ("c", "t3", "passed", None, Some("p")),
        ],
        &[
            ("a", "t1", "failed", None, Some("p")),
            ("b", "t1", "passed", None, Some("p")),
        ],
        &[
            ("a", "t1", "passed", None, Some(" ")),
            ("b", "t2", "passed", None, Some(" ")),
        ],
    ];
    for rows in refused {
        let error = report(&save(dir.path(), &gated(dir.path(), rows))).unwrap_err();
        assert_eq!(error.code(), "economics_invalid");
    }
}

#[test]
fn a_manifest_without_the_new_fields_scores_nothing_and_keeps_its_figures() {
    let dir = tempfile::tempdir().unwrap();
    fixture(dir.path());
    let result = report(&save(dir.path(), &manifest())).unwrap();
    assert_eq!(
        result["outcome_scoring"],
        json!({"rule_gate":{"declared":0,"scored":0,"passed":0,"not_reached":[]},
            "pairs":{"declared":0,"scored":0,"both_passed":0}})
    );
    assert_eq!(result["tokens_per_reported_completion"], 1165.0);
}
