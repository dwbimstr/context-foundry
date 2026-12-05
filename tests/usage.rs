//! 003 T005 § Usage import: `foundry usage import` and
//! `usage::import_session` against synthetic host session records.
//!
//! Expected values are frozen independently of the implementation: token
//! totals and byte counts are hand-computed from the fixture bytes, and the
//! four o200k estimates were measured with the reference Python `tiktoken`
//! `o200k_base` encoder over the exact result strings. No expectation is
//! derived from the code under test.
//!
//! NOT RUN during adapter implementation (mid-flight builds/tests are
//! forbidden); the captain's single post-settlement run executes them.

use std::path::{Path, PathBuf};

use context_foundry::adapter_error::AdapterError;
use context_foundry::usage::{UsageHost, import_session, import_session_with_rules};

const BIN: &str = env!("CARGO_BIN_EXE_foundry");
/// A unique string planted in fixture content (tool arguments, user text and
/// tool results). Counters-only output must never contain it.
const MARKER: &str = "Zq7vXk2MwPt9";
/// A unique string inside one rule's text in `claude-code-rules.json`, which
/// also appears in the transcript. Verdict output must never contain it.
const RULE_MARKER: &str = "Rm4kQ9zLpW2x";

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/usage")
        .join(name)
}

fn foundry(store: &Path, args: &[&str]) -> std::process::Output {
    std::process::Command::new(BIN)
        .arg("--store")
        .arg(store)
        .args(args)
        .output()
        .unwrap()
}

/// The `{code,message,retryable}` JSON of the last stderr line.
fn error_json(out: &std::process::Output) -> serde_json::Value {
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(stderr.len() <= 1024, "error output exceeds 1024 bytes");
    let line = stderr.lines().last().unwrap_or_default();
    serde_json::from_str(line).unwrap_or_else(|_| panic!("not JSON: {line}"))
}

fn expect_exit(store: &Path, args: &[&str], code: i32) -> std::process::Output {
    let out = foundry(store, args);
    assert_eq!(
        out.status.code(),
        Some(code),
        "command {args:?} exit {:?}: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    out
}

fn code_of(error: &AdapterError) -> &str {
    error.code()
}

fn sha256_hex(path: &Path) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(std::fs::read(path).unwrap());
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>()
}

#[test]
fn omp_synthetic_session_imports_exact_normalized_totals() {
    let path = fixture("omp-session.jsonl");
    let summary = import_session(UsageHost::Omp, &path).unwrap();

    // Scalars: 7 assistant messages (a1, a2, a3, a4 usage-free, a5's direct
    // Foundry call, a6/a7's blocked and repeated grep; the user line, the
    // toolResults and the malformed a8 never count), 3 usage records (a4, a5,
    // a6, a7 carry no usage), the identical a1 repeat deduplicated.
    assert_eq!(summary.v, 1);
    assert_eq!(summary.host, "omp");
    assert_eq!(
        summary.host_version, None,
        "OMP sessions record no host version"
    );
    assert_eq!(summary.recipe, "omp-v1");
    assert_eq!(summary.session_sha256, sha256_hex(&path));
    assert_eq!(summary.models, ["fixture/model-a", "fixture/model-b"]);
    assert_eq!(summary.assistant_messages, 7);

    // Hand-computed from the fixture usage objects: per record
    // input = input + cacheRead + cacheWrite; subsets never re-added.
    // a1: 1000+300+50 / a2: 500+0+10 / a3: 700+120+0.
    let usage = &summary.provider_usage;
    assert_eq!(usage.input_tokens, 2680);
    assert_eq!(usage.cached_input_tokens, 420);
    assert_eq!(usage.cache_write_tokens, 60);
    assert_eq!(usage.output_tokens, 370);
    assert_eq!(usage.reasoning_tokens, 50);
    assert_eq!(usage.total_tokens, 2680 + 370);

    // Only a2 lacks reasoningTokens.
    assert_eq!(
        serde_json::to_value(&summary.missing).unwrap(),
        serde_json::json!({"reasoning_tokens": 1})
    );
    assert!(!summary.complete);
    // The xd:// Foundry device write classifies once as foundry.search; the
    // ordinary write stays write; the DIRECT mcp__context_foundry_search
    // call keeps its own name; the hook-blocked grep and its repeated
    // attempt both attribute to grep. Result texts: "foundry search ok
    // Zq7vXk2MwPt9" (30 bytes, 14 tokens), "wrote /tmp/plain.rs" (19/6),
    // "grep ran" (8/2), measured with the reference Python tiktoken
    // o200k_base encoder.
    assert_eq!(
        summary.unattributed_results, 1,
        "call_missing joins nothing"
    );
    assert_eq!(
        serde_json::to_value(&summary.tools).unwrap(),
        serde_json::json!({
            "foundry.search": {"calls": 1, "result_bytes": 30, "result_o200k_estimate": 14},
            "grep": {"calls": 2, "result_bytes": 31, "result_o200k_estimate": 6},
            "mcp__context_foundry_search": {
                "calls": 1,
                "result_bytes": 20,
                "result_o200k_estimate": 3
            },
            "write": {"calls": 1, "result_bytes": 19, "result_o200k_estimate": 6},
        })
    );

    // The not-JSON line and the recognized-but-malformed a8 usage; every
    // other non-message line is ignored, not unparsed.
    assert_eq!(summary.unparsed_lines, 2);

    let json = summary.to_json();
    assert!(!json.contains(MARKER), "no content bytes in output");
    assert!(
        !json.contains("first answer"),
        "no assistant text in output"
    );
    assert!(!json.contains("fit_prefix"), "no tool arguments in output");
}

/// Codex Desktop in code mode runs MCP calls inside one `exec` call and logs
/// each as an `event_msg` `item_completed` `McpToolCall` item. `codex-v1`
/// names each such call `<server>.<tool>` and marks the row `nested`. An item
/// whose id is already a top-level call is that call's mirror and is not
/// counted twice. A repeated item id counts once, and an item without a server
/// counts as unparsed. The wrapper keeps only its own direct output.
#[test]
fn codex_counts_mcp_calls_nested_in_code_mode_once() {
    let path = fixture("codex-code-mode.jsonl");
    let summary = import_session(UsageHost::Codex, &path).unwrap();

    assert_eq!(summary.recipe, "codex-v1");
    assert_eq!(summary.usage_records, 1);
    assert_eq!(summary.provider_usage.input_tokens, 2000);
    assert_eq!(summary.provider_usage.total_tokens, 2090);
    assert_eq!(summary.assistant_messages, 1);

    // "hi\nZq7vXk2MwPt9" is 15 bytes / 12 tokens and "lookup result bytes"
    // 19 bytes / 3 tokens, as measured for codex-rollout.jsonl.
    assert_eq!(
        serde_json::to_value(&summary.tools).unwrap(),
        serde_json::json!({
            "exec": {"calls": 1, "result_bytes": 15, "result_o200k_estimate": 12},
            "js": {"calls": 1, "result_bytes": 19, "result_o200k_estimate": 3},
            "fixture-foundry.task_context": {
                "calls": 2, "result_bytes": 19, "result_o200k_estimate": 3, "nested": true
            },
            "fixture-foundry.status": {
                "calls": 1, "result_bytes": 15, "result_o200k_estimate": 12, "nested": true
            },
        })
    );
    assert_eq!(summary.unattributed_results, 0);
    assert_eq!(summary.unparsed_lines, 1, "the item without a server");

    let json = summary.to_json();
    assert!(!json.contains(MARKER), "no content bytes in output");
}

#[test]
fn codex_synthetic_rollout_imports_exact_normalized_totals() {
    let path = fixture("codex-rollout.jsonl");
    let summary = import_session(UsageHost::Codex, &path).unwrap();

    assert_eq!(summary.v, 1);
    assert_eq!(summary.host, "codex");
    assert_eq!(summary.host_version.as_deref(), Some("0.158.0"));
    assert_eq!(summary.recipe, "codex-v1");
    assert_eq!(summary.session_sha256, sha256_hex(&path));
    assert_eq!(summary.models, ["fixture-gpt-x"]);
    assert_eq!(summary.assistant_messages, 2, "msg_a1 and msg_a2");
    assert_eq!(
        summary.usage_records, 1,
        "the last cumulative record, never summed"
    );

    // The LAST token_count with non-null total_token_usage (ordinal 12) wins
    // over ordinal 9, the null ordinal 10 and the malformed ordinal 11; its
    // absent reasoning and explicit-null cache-write categories count in
    // `missing`; input already includes cached.
    let usage = &summary.provider_usage;
    assert_eq!(usage.input_tokens, 3000);
    assert_eq!(usage.cached_input_tokens, 1200);
    assert_eq!(usage.cache_write_tokens, 0);
    assert_eq!(usage.output_tokens, 150);
    assert_eq!(usage.reasoning_tokens, 0);
    assert_eq!(usage.total_tokens, 3000 + 150);

    assert_eq!(
        serde_json::to_value(&summary.missing).unwrap(),
        serde_json::json!({"cache_write_tokens": 1, "reasoning_tokens": 1})
    );
    assert!(!summary.complete);

    // "hi\nZq7vXk2MwPt9" is 15 bytes / 12 tokens; "lookup result bytes" is
    // 19 bytes / 3 tokens (reference Python tiktoken o200k_base).
    assert_eq!(summary.unattributed_results, 1, "call_nobody joins nothing");
    assert_eq!(
        serde_json::to_value(&summary.tools).unwrap(),
        serde_json::json!({
            "exec": {"calls": 1, "result_bytes": 15, "result_o200k_estimate": 12},
            "lookup": {"calls": 1, "result_bytes": 19, "result_o200k_estimate": 3},
        })
    );
    // The not-JSON line and the recognized-but-malformed token_count.
    assert_eq!(summary.unparsed_lines, 2);

    let json = summary.to_json();
    assert!(!json.contains(MARKER), "no content bytes in output");
}

#[test]
fn conflicting_omp_usage_under_one_entry_id_refuses() {
    let path = fixture("omp-conflict.jsonl");
    let error = import_session(UsageHost::Omp, &path).unwrap_err();
    assert_eq!(code_of(&error), "usage_conflict");

    let store = tempfile::tempdir().unwrap();
    let out = expect_exit(
        store.path(),
        &[
            "usage",
            "import",
            "--host",
            "omp",
            "--session",
            path.to_str().unwrap(),
        ],
        1,
    );
    assert_eq!(error_json(&out)["code"], "usage_conflict");
    assert!(
        String::from_utf8_lossy(&out.stdout).trim().is_empty(),
        "a refusal prints no summary; the error is on stderr"
    );
}

#[test]
fn u64_overflow_refuses_with_usage_overflow() {
    let path = fixture("omp-overflow.jsonl");
    let error = import_session(UsageHost::Omp, &path).unwrap_err();
    assert_eq!(code_of(&error), "usage_overflow");

    let store = tempfile::tempdir().unwrap();
    let out = expect_exit(
        store.path(),
        &[
            "usage",
            "import",
            "--host",
            "omp",
            "--session",
            path.to_str().unwrap(),
        ],
        1,
    );
    assert_eq!(error_json(&out)["code"], "usage_overflow");
}

#[test]
fn usage_free_sessions_refuse_with_usage_unavailable() {
    for (host, name) in [
        (UsageHost::Omp, "omp-no-usage.jsonl"),
        (UsageHost::Codex, "codex-no-usage.jsonl"),
    ] {
        let path = fixture(name);
        let error = import_session(host, &path).unwrap_err();
        assert_eq!(code_of(&error), "usage_unavailable", "{name}");

        let store = tempfile::tempdir().unwrap();
        let out = expect_exit(
            store.path(),
            &[
                "usage",
                "import",
                "--host",
                if matches!(host, UsageHost::Omp) {
                    "omp"
                } else {
                    "codex"
                },
                "--session",
                path.to_str().unwrap(),
            ],
            1,
        );
        assert_eq!(error_json(&out)["code"], "usage_unavailable", "{name}");
    }
}

#[test]
fn oversize_line_refuses_with_usage_input_too_large() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("oversize-line.jsonl");
    // One valid line, then one line of 32 MiB + 1 bytes (no newline inside).
    let mut bytes = br#"{"type":"session","version":3,"id":"x"}"#.to_vec();
    bytes.push(b'\n');
    bytes.extend(std::iter::repeat_n(b'a', 32 * 1024 * 1024 + 1));
    bytes.push(b'\n');
    std::fs::write(&path, bytes).unwrap();

    let error = import_session(UsageHost::Omp, &path).unwrap_err();
    assert_eq!(code_of(&error), "usage_input_too_large");

    let store = tempfile::tempdir().unwrap();
    let out = expect_exit(
        store.path(),
        &[
            "usage",
            "import",
            "--host",
            "omp",
            "--session",
            path.to_str().unwrap(),
        ],
        2,
    );
    assert_eq!(error_json(&out)["code"], "usage_input_too_large");
}

#[test]
fn oversize_file_refuses_with_usage_input_too_large() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("oversize-file.jsonl");
    // A sparse 512 MiB + 1 byte file: refused by bound, never read in full.
    let file = std::fs::File::create(&path).unwrap();
    file.set_len(512 * 1024 * 1024 + 1).unwrap();
    drop(file);

    let error = import_session(UsageHost::Omp, &path).unwrap_err();
    assert_eq!(code_of(&error), "usage_input_too_large");

    let store = tempfile::tempdir().unwrap();
    let out = expect_exit(
        store.path(),
        &[
            "usage",
            "import",
            "--host",
            "omp",
            "--session",
            path.to_str().unwrap(),
        ],
        2,
    );
    assert_eq!(error_json(&out)["code"], "usage_input_too_large");
}

#[test]
fn cli_import_prints_one_counter_json_object_per_host() {
    let store = tempfile::tempdir().unwrap();
    for (host, name, records, total) in [
        ("omp", "omp-session.jsonl", 3u64, 3050u64),
        ("codex", "codex-rollout.jsonl", 1, 3150),
        ("claude-code", "claude-code-session.jsonl", 4, 4472),
    ] {
        let path = fixture(name);
        let out = expect_exit(
            store.path(),
            &[
                "usage",
                "import",
                "--host",
                host,
                "--session",
                path.to_str().unwrap(),
            ],
            0,
        );
        let stdout = String::from_utf8(out.stdout.clone()).unwrap();
        assert_eq!(
            stdout.lines().count(),
            1,
            "{host}: exactly one JSON object on stdout"
        );
        assert!(!stdout.contains(MARKER), "{host}: no content bytes");

        let summary: serde_json::Value = serde_json::from_str(stdout.trim()).unwrap();
        assert_eq!(summary["v"], 1);
        assert_eq!(summary["host"], host);
        assert_eq!(summary["recipe"], format!("{host}-v1"));
        assert_eq!(summary["usage_records"], records);
        assert_eq!(summary["provider_usage"]["total_tokens"], total);
    }
}

/// One synthetic OMP assistant usage record line with the given counters.
fn omp_usage_line(id: &str, usage: serde_json::Value) -> String {
    serde_json::json!({
        "type": "message", "id": id,
        "message": {"role": "assistant", "content": [], "usage": usage}
    })
    .to_string()
}

fn omp_usage(
    input: u64,
    cache_read: u64,
    cache_write: u64,
    output: u64,
    reasoning: u64,
) -> serde_json::Value {
    serde_json::json!({
        "input": input, "output": output, "cacheRead": cache_read,
        "cacheWrite": cache_write, "totalTokens": 0, "reasoningTokens": reasoning
    })
}

/// Every u64 addition the recipes perform refuses with `usage_overflow`
/// instead of panicking or wrapping: both OMP per-record additions, the
/// aggregate output/reasoning accumulators, and the final input+output total
/// (which is the only one Codex's single cumulative record can reach).
#[test]
fn overflow_refuses_at_every_addition_for_both_recipes() {
    let dir = tempfile::tempdir().unwrap();
    let max = u64::MAX;
    let cases: [(&str, Vec<String>); 5] = [
        (
            "per-record first addition (input + cacheRead)",
            vec![omp_usage_line("a1", omp_usage(max, 1, 0, 0, 0))],
        ),
        (
            "per-record second addition (+ cacheWrite)",
            vec![omp_usage_line("a1", omp_usage(max, 0, 1, 0, 0))],
        ),
        (
            "aggregate output accumulation",
            vec![
                omp_usage_line("a1", omp_usage(1, 0, 0, max, 0)),
                omp_usage_line("a2", omp_usage(1, 0, 0, max, 0)),
            ],
        ),
        (
            "aggregate reasoning accumulation",
            vec![
                omp_usage_line("a1", omp_usage(1, 0, 0, 0, max)),
                omp_usage_line("a2", omp_usage(1, 0, 0, 0, max)),
            ],
        ),
        (
            "final input + output total",
            vec![omp_usage_line("a1", omp_usage(max, 0, 0, 1, 0))],
        ),
    ];
    for (what, lines) in &cases {
        let path = dir.path().join("overflow-case.jsonl");
        std::fs::write(&path, format!("{}\n", lines.join("\n"))).unwrap();
        let error = match import_session(UsageHost::Omp, &path) {
            Err(error) => error,
            Ok(summary) => panic!("{what}: expected usage_overflow, got {summary:?}"),
        };
        assert_eq!(code_of(&error), "usage_overflow", "{what}");
    }

    // The first case also refuses through the CLI with exit 1.
    let path = dir.path().join("overflow-cli.jsonl");
    std::fs::write(
        &path,
        format!("{}\n", omp_usage_line("a1", omp_usage(max, 1, 0, 0, 0))),
    )
    .unwrap();
    let store = tempfile::tempdir().unwrap();
    let out = expect_exit(
        store.path(),
        &[
            "usage",
            "import",
            "--host",
            "omp",
            "--session",
            path.to_str().unwrap(),
        ],
        1,
    );
    assert_eq!(error_json(&out)["code"], "usage_overflow");

    // Codex reaches the final input+output addition through its single
    // cumulative record.
    let path = dir.path().join("codex-overflow.jsonl");
    std::fs::write(
        &path,
        format!(
            "{}\n",
            serde_json::json!({
                "type": "event_msg",
                "payload": {"type": "token_count", "info": {"total_token_usage": {
                    "input_tokens": max, "cached_input_tokens": 0,
                    "cache_write_input_tokens": 0, "output_tokens": 1,
                    "reasoning_output_tokens": 0}}}
            })
        ),
    )
    .unwrap();
    let error = import_session(UsageHost::Codex, &path).unwrap_err();
    assert_eq!(code_of(&error), "usage_overflow", "codex final total");
}

/// A conflicting entry id is session-controlled: the refusal stays bounded
/// and fast even for a 1 MiB id, with no summary on stdout.
#[test]
fn conflicting_long_entry_ids_render_a_bounded_fast_refusal() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("long-id-conflict.jsonl");
    let long_id = "i".repeat(1024 * 1024);
    let first = omp_usage_line(&long_id, omp_usage(100, 0, 0, 10, 0));
    let second = omp_usage_line(&long_id, omp_usage(101, 0, 0, 10, 0));
    std::fs::write(&path, format!("{first}\n{second}\n")).unwrap();

    let error = import_session(UsageHost::Omp, &path).unwrap_err();
    assert_eq!(code_of(&error), "usage_conflict");
    let rendered = error.bounded_json();
    assert!(
        rendered.len() <= 1024,
        "bounded error: {} bytes",
        rendered.len()
    );
    assert!(
        !rendered.contains(&long_id[..64]),
        "the id is not echoed back"
    );

    let store = tempfile::tempdir().unwrap();
    let started = std::time::Instant::now();
    let out = expect_exit(
        store.path(),
        &[
            "usage",
            "import",
            "--host",
            "omp",
            "--session",
            path.to_str().unwrap(),
        ],
        1,
    );
    assert!(
        started.elapsed() < std::time::Duration::from_secs(30),
        "the bounded refusal completes quickly"
    );
    assert_eq!(error_json(&out)["code"], "usage_conflict");
    assert!(out.stderr.len() <= 1024, "bounded stderr");
    assert!(
        String::from_utf8_lossy(&out.stdout).trim().is_empty(),
        "no summary on refusal"
    );
}

/// Operator turns are what the operator typed into the main chat. The OMP
/// fixture has one `user` message among its tool results. The Codex fixture
/// has two `user_message` events; its two `response_item` user messages, one
/// of them injected context, do not count.
#[test]
fn operator_turns_count_typed_messages_only() {
    let omp = import_session(UsageHost::Omp, &fixture("omp-session.jsonl")).unwrap();
    assert_eq!(omp.operator_turns, 1);
    let codex = import_session(UsageHost::Codex, &fixture("codex-rollout.jsonl")).unwrap();
    assert_eq!(codex.operator_turns, 2);
    // Three typed prompts; the compaction summary (which also says its origin
    // is human), the background notification and the sub-agent's prompt do
    // not count.
    let claude =
        import_session(UsageHost::ClaudeCode, &fixture("claude-code-session.jsonl")).unwrap();
    assert_eq!(claude.operator_turns, 3);

    // Only Claude Code output carries the Claude Code fields.
    for summary in [&omp, &codex] {
        let json: serde_json::Value = serde_json::from_str(&summary.to_json()).unwrap();
        for field in [
            "subagent_files",
            "compaction_boundaries",
            "side_requests",
            "rules",
        ] {
            assert!(json.get(field).is_none(), "{} has {field}", summary.host);
        }
        assert!(json.get("operator_turns").is_some());
    }
}

/// Codex 0.158 to 0.173 records hold no `user_message` event. A typed
/// message there is a user `response_item` whose metadata lists a `user.text`
/// or `user.image` part; injected instructions, environment context and goal
/// context list other kinds.
#[test]
fn codex_operator_turns_without_user_message_events() {
    let dir = tempfile::tempdir().unwrap();
    let item = |kinds: &[&str]| {
        serde_json::json!({"type":"response_item","payload":{"type":"message","role":"user",
            "content":[{"type":"input_text","text":"text"}],
            "internal_chat_message_metadata_passthrough":{"content_item_kinds":kinds}}})
    };
    let event = || serde_json::json!({"type":"event_msg","payload":{"type":"user_message","message":"text"}});
    let turns = |name: &str, rows: &[serde_json::Value]| {
        let path = dir.path().join(name);
        let usage = serde_json::json!({"type":"event_msg","payload":{"type":"token_count","info":
            {"total_token_usage":{"input_tokens":10,"cached_input_tokens":0,"output_tokens":1,
            "reasoning_output_tokens":0,"total_tokens":11}}}});
        let text: String = rows
            .iter()
            .chain([&usage])
            .map(|r| format!("{r}\n"))
            .collect();
        std::fs::write(&path, text).unwrap();
        import_session(UsageHost::Codex, &path)
            .unwrap()
            .operator_turns
    };
    let injected = item(&["agents_md.instructions", "environments.environment_context"]);
    assert_eq!(
        turns(
            "desktop.jsonl",
            &[
                injected.clone(),
                item(&["user.text"]),
                item(&["environments.environment_context"]),
                item(&["user.text", "user.text", "user.image", "user.text"]),
                item(&["user.image"]),
                item(&["goal.internal_context"]),
                item(&["user.goal"]),
            ]
        ),
        3
    );
    // A thread another agent created holds no typed message.
    assert_eq!(turns("created.jsonl", std::slice::from_ref(&injected)), 0);
    // A record with both markers is not counted twice.
    assert_eq!(
        turns(
            "both.jsonl",
            &[item(&["user.text"]), event(), item(&["user.text"]), event()]
        ),
        2
    );
    assert_eq!(
        turns(
            "more-items.jsonl",
            &[event(), item(&["user.text"]), item(&["user.text"])]
        ),
        2
    );
}

/// The fixture (generated once, then frozen): `msg_1` is written as three
/// lines with identical usage, `msg_2` as two lines that both carry the same
/// `Bash` call, `msg_3` after the compaction, `msg_s1` in the sub-agent file.
/// A `<synthetic>` line, a not-JSON line and a malformed usage add nothing.
#[test]
fn claude_code_transcript_imports_each_message_once() {
    let path = fixture("claude-code-session.jsonl");
    let summary = import_session(UsageHost::ClaudeCode, &path).unwrap();

    assert_eq!(summary.v, 1);
    assert_eq!(summary.host, "claude-code");
    assert_eq!(summary.recipe, "claude-code-v1");
    assert_eq!(
        summary.session_sha256,
        sha256_hex(&path),
        "the main file only"
    );
    // The last main-transcript line that records a version, not the first.
    assert_eq!(summary.host_version.as_deref(), Some("2.1.302"));
    assert_eq!(
        summary.models,
        ["claude-fixture-a", "claude-fixture-b", "claude-fixture-c"],
        "no <synthetic>"
    );
    assert_eq!(summary.assistant_messages, 4);
    assert_eq!(summary.usage_records, 4);

    // Per message, input = input + cache creation + cache read:
    // msg_1 10+200+3000, msg_2 5+0+100, msg_3 20+0+500, msg_s1 100+50+350.
    let usage = &summary.provider_usage;
    assert_eq!(usage.input_tokens, 3210 + 105 + 520 + 500);
    assert_eq!(usage.cached_input_tokens, 3000 + 100 + 500 + 350);
    assert_eq!(usage.cache_write_tokens, 200 + 50);
    assert_eq!(usage.output_tokens, 50 + 7 + 30 + 50);
    assert_eq!(usage.reasoning_tokens, 20 + 5);
    assert_eq!(usage.total_tokens, 4472);
    // msg_2 gives no thinking-token count.
    assert_eq!(
        serde_json::to_value(&summary.missing).unwrap(),
        serde_json::json!({"reasoning_tokens": 1})
    );
    assert!(!summary.complete);

    // Result bytes are the fixture strings' UTF-8 lengths; the estimates were
    // measured with the reference Python tiktoken o200k_base encoder. The
    // Foundry server's calls are named `foundry.<op>`; another MCP server's
    // call keeps its recorded name; the repeated `Bash` block counts once.
    assert_eq!(
        serde_json::to_value(&summary.tools).unwrap(),
        serde_json::json!({
            "Bash": {"calls": 1, "result_bytes": 21, "result_o200k_estimate": 12},
            "Read": {"calls": 1, "result_bytes": 51, "result_o200k_estimate": 10},
            "foundry.memory": {"calls": 1, "result_bytes": 109, "result_o200k_estimate": 35},
            "foundry.task_context": {
                "calls": 1, "result_bytes": 900, "result_o200k_estimate": 420
            },
            "mcp__other-server__lookup": {
                "calls": 1, "result_bytes": 19, "result_o200k_estimate": 3
            },
        })
    );
    assert_eq!(
        summary.unattributed_results, 1,
        "toolu_nobody joins nothing"
    );
    assert_eq!(
        summary.unparsed_lines, 2,
        "not JSON, and the malformed usage"
    );
    assert_eq!(summary.side_requests, Some("not_recorded"));
    assert_eq!(summary.rules, None, "no rules were asked for");

    let json = summary.to_json();
    assert!(!json.contains(MARKER), "no content bytes in output");
    assert!(json.contains(r#""side_requests":"not_recorded""#));
}

#[test]
fn claude_code_subagents_are_counted_once() {
    let path = fixture("claude-code-session.jsonl");
    let summary = import_session(UsageHost::ClaudeCode, &path).unwrap();
    // `agent-1.jsonl` is read; `agent-1.meta.json` beside it is not a transcript.
    assert_eq!(summary.subagent_files, Some(1));

    // The same main transcript without its folder: the sub-agent's 550 tokens
    // and its `Read` call are gone, and nothing else changes.
    let dir = tempfile::tempdir().unwrap();
    let alone = dir.path().join("alone.jsonl");
    std::fs::copy(&path, &alone).unwrap();
    let without = import_session(UsageHost::ClaudeCode, &alone).unwrap();
    assert_eq!(without.subagent_files, Some(0));
    assert_eq!(without.provider_usage.total_tokens, 4472 - 550);
    assert_eq!(without.usage_records, 3);
    assert!(!without.tools.contains_key("Read"));
    assert_eq!(without.operator_turns, summary.operator_turns);
    assert_eq!(without.session_sha256, summary.session_sha256);
}

#[test]
fn claude_code_compaction_boundaries_are_counted() {
    let summary =
        import_session(UsageHost::ClaudeCode, &fixture("claude-code-session.jsonl")).unwrap();
    // One `compact_boundary`; the `summary` title line is not one. `msg_1`
    // and `msg_2` precede the boundary and `msg_3` follows it: all are in
    // the totals asserted above.
    assert_eq!(summary.compaction_boundaries, Some(1));
    assert_eq!(summary.provider_usage.output_tokens, 137);
}

fn import_cli(host: &str, session: &Path, rules: Option<&Path>, code: i32) -> std::process::Output {
    let store = tempfile::tempdir().unwrap();
    let mut args = vec!["usage", "import", "--host", host, "--session"];
    args.push(session.to_str().unwrap());
    if let Some(rules) = rules {
        args.extend(["--rules", rules.to_str().unwrap()]);
    }
    expect_exit(store.path(), &args, code)
}

#[test]
fn conflicting_claude_code_usage_under_one_message_refuses() {
    let path = fixture("claude-code-conflict.jsonl");
    let error = import_session(UsageHost::ClaudeCode, &path).unwrap_err();
    assert_eq!(code_of(&error), "usage_conflict");

    let out = import_cli("claude-code", &path, None, 1);
    let error = error_json(&out);
    assert_eq!(error["code"], "usage_conflict");
    assert!(
        !error["message"].as_str().unwrap().contains(&"c".repeat(40)),
        "the 93-byte message id is not echoed whole"
    );
    assert!(String::from_utf8_lossy(&out.stdout).trim().is_empty());
}

/// A valid main transcript in a fresh folder, for tests that plant their own
/// sub-agent entries.
fn claude_session_copy(dir: &Path) -> PathBuf {
    let session = dir.join("session.jsonl");
    std::fs::copy(fixture("claude-code-session.jsonl"), &session).unwrap();
    std::fs::create_dir_all(dir.join("session/subagents")).unwrap();
    session
}

#[test]
fn unreadable_claude_code_subagent_refuses() {
    let dir = tempfile::tempdir().unwrap();
    let session = claude_session_copy(dir.path());
    std::fs::create_dir(dir.path().join("session/subagents/agent-x.jsonl")).unwrap();

    let error = import_session(UsageHost::ClaudeCode, &session).unwrap_err();
    assert_eq!(code_of(&error), "usage_input_unreadable");
    let out = import_cli("claude-code", &session, None, 1);
    assert_eq!(error_json(&out)["code"], "usage_input_unreadable");
    assert!(String::from_utf8_lossy(&out.stdout).trim().is_empty());
}

#[test]
fn claude_code_subagents_share_the_input_bound() {
    let dir = tempfile::tempdir().unwrap();
    let session = claude_session_copy(dir.path());
    // Two sparse files of 256 MiB each: neither is over the bound alone, and
    // with the small main file they are. Refused by size, never read.
    for name in ["agent-1.jsonl", "agent-2.jsonl"] {
        let file = std::fs::File::create(dir.path().join("session/subagents").join(name)).unwrap();
        file.set_len(256 * 1024 * 1024).unwrap();
    }
    let error = import_session(UsageHost::ClaudeCode, &session).unwrap_err();
    assert_eq!(code_of(&error), "usage_input_too_large");
    let out = import_cli("claude-code", &session, None, 2);
    assert_eq!(error_json(&out)["code"], "usage_input_too_large");
    assert!(String::from_utf8_lossy(&out.stdout).trim().is_empty());
}

/// Rule `a` holds a quotation mark and a line break and appears only inside
/// a Foundry result that is a JSON document, after the boundary. Rule `b`
/// appears only in a result before the boundary. Rule `c` appears only in
/// the sub-agent's transcript.
#[test]
fn rule_presence_is_live_compacted_or_not_seen() {
    let session = fixture("claude-code-session.jsonl");
    let rules = fixture("claude-code-rules.json");
    let summary = import_session_with_rules(UsageHost::ClaudeCode, &session, Some(&rules)).unwrap();
    assert_eq!(
        serde_json::to_value(&summary.rules).unwrap(),
        serde_json::json!({"a": "live", "b": "compacted", "c": "not_seen"})
    );

    // The marker is in the rules file and in the transcript, never in output.
    assert!(
        std::fs::read_to_string(&rules)
            .unwrap()
            .contains(RULE_MARKER)
    );
    assert!(
        std::fs::read_to_string(&session)
            .unwrap()
            .contains(RULE_MARKER)
    );
    let out = import_cli("claude-code", &session, Some(&rules), 0);
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert_eq!(stdout.lines().count(), 1);
    assert!(stdout.contains(r#""rules":{"a":"live","b":"compacted","c":"not_seen"}"#));
    assert!(!stdout.contains(RULE_MARKER) && !stdout.contains(MARKER));

    // Without a boundary a rule that was seen is live.
    let dir = tempfile::tempdir().unwrap();
    let flat = dir.path().join("flat.jsonl");
    let text = std::fs::read_to_string(&session).unwrap();
    assert!(text.contains("compact_boundary"));
    std::fs::write(&flat, text.replace("compact_boundary", "informational")).unwrap();
    let summary = import_session_with_rules(UsageHost::ClaudeCode, &flat, Some(&rules)).unwrap();
    assert_eq!(summary.compaction_boundaries, Some(0));
    assert_eq!(
        serde_json::to_value(&summary.rules).unwrap(),
        serde_json::json!({"a": "live", "b": "live", "c": "not_seen"})
    );
}

#[test]
fn rules_file_limits_refuse_with_usage_rules_invalid() {
    let dir = tempfile::tempdir().unwrap();
    let session = fixture("claude-code-session.jsonl");
    let rules = dir.path().join("rules.json");
    let secret = format!("{RULE_MARKER} must stay private");
    let rule = |id: &str, text: &str| serde_json::json!({"id": id, "text": text});
    let refuse = |host: &str, session: &Path, body: String| {
        std::fs::write(&rules, body).unwrap();
        let out = import_cli(host, session, Some(&rules), 2);
        assert_eq!(error_json(&out)["code"], "usage_rules_invalid");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(!stderr.contains(RULE_MARKER), "rule text on standard error");
        assert!(String::from_utf8_lossy(&out.stdout).trim().is_empty());
    };
    let file =
        |rules: Vec<serde_json::Value>| serde_json::json!({"v": 1, "rules": rules}).to_string();

    // Another host's recipe gives no verdicts.
    refuse(
        "omp",
        &fixture("omp-session.jsonl"),
        file(vec![rule("a", &secret)]),
    );
    // A 15-byte text.
    let short = &secret[..15];
    assert_eq!(short.len(), 15);
    refuse("claude-code", &session, file(vec![rule("a", short)]));
    // A duplicate id, 33 rules, no rules, an id with a space, a wrong version.
    refuse(
        "claude-code",
        &session,
        file(vec![rule("a", &secret), rule("a", &secret)]),
    );
    refuse(
        "claude-code",
        &session,
        file((0..33).map(|i| rule(&format!("r{i}"), &secret)).collect()),
    );
    refuse("claude-code", &session, file(vec![]));
    refuse("claude-code", &session, file(vec![rule("a b", &secret)]));
    refuse(
        "claude-code",
        &session,
        serde_json::json!({"v": 2, "rules": [rule("a", &secret)]}).to_string(),
    );
    // A wrong type whose parser error would quote the text, and an unknown field.
    refuse(
        "claude-code",
        &session,
        format!(r#"{{"v":"{secret}","rules":[]}}"#),
    );
    refuse(
        "claude-code",
        &session,
        serde_json::json!({"v": 1, "rules": [{"id": "a", "text": secret, "note": 1}]}).to_string(),
    );
    // 64 KiB plus one byte of otherwise valid JSON.
    let mut big = file(vec![rule("a", &secret)]);
    big.push_str(&" ".repeat(64 * 1024 + 1 - big.len()));
    assert_eq!(big.len(), 64 * 1024 + 1);
    refuse("claude-code", &session, big);

    // The limits themselves are accepted: 32 rules, a 16-byte text.
    std::fs::write(
        &rules,
        file(
            (0..32)
                .map(|i| rule(&format!("r{i}"), &secret[..16]))
                .collect(),
        ),
    )
    .unwrap();
    let out = import_cli("claude-code", &session, Some(&rules), 0);
    assert!(!String::from_utf8_lossy(&out.stdout).contains(RULE_MARKER));
}
