# Tasks

## 1. Existing import on the two recorded desktop chats (no code)

- [x] 1.1 Smallest check, fails today: `grep -n "codex-v1" docs/validation.md` finds no receipt of the Codex recipe on a real record. Locate the session records of the two five-question desktop chats on the 128-notebook store (57 reads, then 11 reads) without copying them into the tree, and run the current binary as `foundry usage import --host codex --session FILE` on each. Pass: `usage_records` above zero and the Foundry tool-call total in `tools` equals the 11 successful reads in "Bounded follow-ups on the grown store — 2026-12-01". A mismatch, `usage_unavailable` or a missing record is recorded as the finding and the group stops there.
- [x] 1.2 Add a dated receipt to docs/validation.md: binary commit, host and version, each file's `session_sha256`, whole-chat input, cached and output tokens, per-tool calls and result bytes, `unattributed_results` and `unparsed_lines`, beside the read counts. Label it descriptive, one chat per version, different binaries and catalogs, not a saving. Run `node scripts/check-links.mjs`.
  - Finding (apply, 2026-12-04): the check failed. Both records exist and import with `complete: true`. Their token totals match each record's last `token_count`, but `tools` shows only Codex Desktop's code-mode `exec` wrapper (9 and 5 calls). The 57 and 11 Foundry calls are `McpToolCall` items in `event_msg` `item_completed` events, which `codex-v1` does not read. Group 1 stops here, as the design requires. Task 2.4 can report operator turns but not Foundry calls for these chats until a recipe reads those items. See [receipt](../../../docs/validation.md#host-usage-of-the-two-recorded-desktop-chats--2026-12-04).

## 1b. Codex code-mode calls (owner, 2026-12-04, "Amend codex-v1 (A)")

- [x] 1.3 Smallest failing check: tests/usage.rs::codex_counts_mcp_calls_nested_in_code_mode_once over the new fixture tests/fixtures/usage/codex-code-mode.jsonl. It failed before the change: only `exec` and `js` were reported.
- [x] 1.4 In src/usage.rs, `import_codex` collects `McpToolCall` items and counts them after the last line, as `<server>.<tool>` rows marked `nested`. Mirrors and repeated ids are skipped. `ToolCounters` gains `nested`, which is serialized only when true. All 11 tests in tests/usage.rs pass. The contract and spec delta are amended.
- [x] 1.5 Real-consumer replay: rerun 1.1 with the amended build. Each record's nested rows must equal a separate count of distinct, unmirrored `McpToolCall` items. The `exec` row and token figures must be unchanged. A record whose MCP items all mirror top-level calls must gain no row.

## 2. Operator turns in every recipe

- [x] 2.1 Smallest failing check: extend the OMP and Codex fixtures under tests/fixtures/usage/ (one typed OMP `user` message; two Codex `user_message` events plus one injected `response_item` user message) and assert `operator_turns` 1 and 2 in tests/usage.rs::operator_turns_count_typed_messages_only. It fails today because the field does not exist.
- [x] 2.2 Add `operator_turns` to `UsageSummary` and count it in `import_omp` and `import_codex` as design decision 4 says; the 2.1 test and the existing tests/usage.rs tests pass with `cargo test --test usage`.
- [x] 2.3 Amend the Usage import output block of specs/003-agent-retrieval-context/contracts/adapter-economics.md in place with `operator_turns` and its per-recipe meaning.
- [x] 2.4 Real-consumer replay: rerun 1.1 on the two desktop records and add operator turns per chat to the 1.2 receipt (or record that 1.1 stopped).
  - Finding (2026-12-05): the first build reported 0 for every Codex record on the Mac, because none holds a `user_message` event. tests/usage.rs::codex_operator_turns_without_user_message_events failed before the repair; `codex_typed` now reads the typed-message marker these records carry. The two desktop records still report 0, correctly: an app tool created each thread and neither holds a typed message. The 1.2 receipt said each showed one typed message and is corrected in place.

## 3. Claude Code recipe

- [x] 3.1 Smallest failing check: tests/usage.rs::cli_import_prints_one_counter_json_object_per_host runs `foundry usage import --host claude-code --session FIXTURE` on a new synthetic transcript; today clap refuses the host with exit 2.
- [x] 3.2 Write the synthetic fixture: one message as three lines with identical usage and one `mcp__context-foundry__task_context` call with a known-size result; one `Bash` call; one `<synthetic>` line; one message without a thinking count; one `summary` line with `leafUuid`; one `compact_boundary`; three typed prompts, a compaction summary and a background notification; and `<stem>/subagents/agent-1.jsonl` with one 550-token message. Assert in tests/usage.rs::claude_code_transcript_imports_each_message_once, ::claude_code_subagents_are_counted_once and ::claude_code_compaction_boundaries_are_counted the exact totals, `usage_records`, `assistant_messages`, `operator_turns: 3`, `compaction_boundaries: 1`, `subagent_files: 1`, `side_requests`, the `foundry.task_context` counters and the `missing` reasoning count.
- [x] 3.3 Add refusal tests: ::conflicting_claude_code_usage_under_one_message_refuses (`usage_conflict`, bounded error), ::unreadable_claude_code_subagent_refuses (a directory named `agent-x.jsonl`, `usage_input_unreadable`) and ::claude_code_subagents_share_the_input_bound (a small main file plus sparse sub-agent files whose sizes together exceed 512 MiB, refused by metadata before reading, as the existing sparse-file oversize test does).
- [x] 3.4 Implement `UsageHost::ClaudeCode`, `import_claude_code`, the sub-agent reader and the `mcp__context-foundry__` naming in src/usage.rs and src/adapter_cli.rs as design decisions 1 to 5 say; all of tests/usage.rs passes.
- [x] 3.5 Amend the adapter-economics Usage import section with the `claude-code-v1` recipe, its optional fields and the side-request limit.
- [x] 3.6 Real-consumer replay: run the import on one real Claude Code session of this project that used Foundry MCP tools and has sub-agents. Check `assistant_messages` and the `foundry.*` call count against an independent `jq` count of distinct message ids and `tool_use` ids, and record the Claude Code version, counters and `session_sha256` (no content, no session id) in the receipt. Run 2026-12-05 on this project's current session (16 sub-agent transcripts, Claude Code 2.1.334): 2,766 messages and 2,902 tool-use ids, equal to an independent count. That session reached Foundry through the shell, so it has no `foundry.*` row. Later the same day the owner mounted the project owner as `context-foundry` and one new session called `status` and `search`: the import reports `foundry.status` 1 and `foundry.search` 1 with 7 messages, equal to an independent count.

## 4. Rule presence verdicts

- [x] 4.1 Smallest failing check: tests/usage.rs::rule_presence_is_live_compacted_or_not_seen passes `--rules` with three rules over the 3.2 fixture (one in a JSON-escaped Foundry result after the boundary, one only before it, one only in the sub-agent file) and expects `live`, `compacted`, `not_seen`; today the flag is unknown.
- [x] 4.2 Add tests/usage.rs::rules_file_limits_refuse_with_usage_rules_invalid for `--rules` with `--host omp`, a 15-byte text, a duplicate id, 33 rules and a 64 KiB + 1 file, each asserting exit 2, `usage_rules_invalid` and no rule text on standard error; and assert the rule-text marker never appears in a successful output.
- [x] 4.3 Implement the rules file and verdicts (design decision 6) in src/usage.rs and the `--rules` flag in src/adapter_cli.rs; tests/usage.rs passes.
- [x] 4.4 Amend the adapter-economics Usage import section with the rules file, the three verdicts and the no-`altered` limit.
- [x] 4.5 Real-consumer replay on the 3.6 session: one rule whose saved decision text Foundry returned through `task_context` in that session must be `live` (or `compacted` if a boundary followed it), and one rule never requested must be `not_seen`. Keep the rules file outside the tree; record ids, verdicts and the rules file's SHA-256 only. Run 2026-12-05 on the 3.6 session: one decision Foundry returned after the last compaction is `live`, one returned only before it is `compacted`, one never requested is `not_seen`. Both deliveries came through the shell tool's results, not an MCP `task_context` call.

## 5. Presence gate and minimal pairs in the economics report

- [x] 5.1 Smallest failing check: tests/usage_economics.rs::rule_gate_scores_only_reached_rules builds a manifest whose attempts carry `rule_reached` (true, true, false; passed, failed, failed) and expects `outcome_scoring.rule_gate` of 3 declared, 2 scored, 1 passed and one not-reached id; today the manifest is refused as `economics_invalid` for an unknown field.
- [x] 5.2 Add tests/usage_economics.rs::minimal_pair_needs_both_members: a pair with one pass and one fail gives 1 declared, 1 scored, 0 both passed and an unchanged completion count; a label used once, used three times, or shared by two attempts of one task is `economics_invalid`.
- [x] 5.3 Implement the two optional `Attempt` fields and `outcome_scoring` in src/usage/economics.rs (design decision 7); all of tests/usage_economics.rs passes and every existing figure is unchanged.
- [x] 5.4 Amend the adapter-economics Claims section: rule-followed counts are over `rule_reached: true` attempts only, not-reached attempts are delivery misses, and pair credit needs both members; outcomes stay externally reported.
- [x] 5.5 Real-consumer replay: rerun `foundry usage economics` on the most recent existing manifest kept on the Mac with no new fields and confirm every figure matches its recorded receipt and `outcome_scoring` reports zero declared; if no manifest is kept, record that gap in the receipt. Gap, 2026-12-05: no economics manifest is kept on the Mac. The existing test fixture reports zero declared and unchanged figures.

## 6. Merge checks

- [x] 6.1 Run `scripts/gates.sh . OUTDIR` once on the merged tree and record the receipt (commit, toolchains, each `GATE` line, test totals, log SHA-256) in docs/validation.md under the same dated heading as the replays.
  - Done 2026-12-05 on clean `627b343`, the branch head before merge: eight gates exit 0, 1,408 passed. See [receipt](../../../docs/validation.md#host-usage-for-claude-code-operator-turns-and-rule-presence--2026-12-05).
- [x] 6.2 Add one status line to docs/resume-context-ecosystem.md linking the receipt, and run `node scripts/check-links.mjs` before committing Markdown.

## Workflow follow-up

- Archive the change only after the gates pass and the receipt is recorded in docs/validation.md.
