# Tasks

Paid model runs: none. Verification is focused tests plus one real-consumer replay on the owner's Mac.

## 1. Excision receipt and key-token check on folded rows

- [x] 1.1 Smallest failing check: extend `tests/task_context.rs::cli_lifecycle_recovers_non_repository_observation_after_fold_restart_and_restore`. After the fold, assert the folded row carries `original_bytes` equal to the original's length and `summary_author: "unrecorded"`, and that the unfolded constraint row has neither field. Confirm it fails on the current code with `cargo test --test task_context cli_lifecycle_recovers`.
  - Done 2026-12-06: failed first on the missing `original_bytes`.
- [x] 1.2 Add `folded_rows_name_dropped_key_tokens_against_the_saved_original` to `tests/task_context.rs`. Fold "Never archive a reviewer copy under .archive/" to "Archive reviewer copies" and expect `["never", ".archive/"]`. Re-fold keeping both tokens and expect `[]`. Fold with `author: "agent"` and expect `summary_author: "agent"` beside `author: "Project owner"`. An author over 256 bytes is refused with the revision unchanged. Expand and confirm the receipt fields are gone.
  - Done 2026-12-06. Also covers whole-word matching, exact path case, dotted names, backticked spans and a checkpoint keeping the author; the 16-token and 128-byte bounds are in `folded_rows_bound_the_dropped_tokens_they_list`.
- [x] 1.3 Implement:
  - an optional `summary_author` on `View`, skipped when absent;
  - an optional `author` on `Edit::Fold`, also in `src/mcp/task_context.schema.json`;
  - the key-token function and the three receipt fields in `render_view`.
  Verify that 1.1, 1.2 and every existing test in `tests/task_context.rs` pass.
  - Done 2026-12-06. The catalog entry stays under its 20,000-byte cap.
- [x] 1.4 Confirm export and the live gateway still match. Verify with `cargo test --test task_context exported_host_packet_binds_a_folded_observation_and_recovers_original_after_restart`, the unit test `task_host::live::tests::a_resolved_view_keeps_the_links_an_export_digests`, and `cargo test --test gateway live_view_tracks_owner_edits_refuses_revocation_and_recovers_after_owner_restart`. Make no gateway code change.
  - Done 2026-12-06: all three pass with no gateway code change.
- [x] 1.5 Document `original_bytes`, `summary_author` and `dropped_key_tokens` in the task-context section of `docs/experimental-context.md`. Verify with `node scripts/check-links.mjs`.
  - Done 2026-12-06.

## 2. Hypothesis in the one-call handoff

- [x] 2.1 Smallest failing check: extend `tests/task_context.rs::handoff_commits_original_decision_and_question_as_one_revision` with `hypothesis`. Expect `hypothesis_entry_id`, a `render` row of kind `hypothesis` carrying the handoff's author, and no `find_decisions` candidate for its words. A blank `hypothesis` creates no notebook. Today the request is refused as an unknown field.
  - Done 2026-12-06 as its own test, `handoff_keeps_an_unverified_lead_as_a_hypothesis`, which also covers an identical retry and a conflicting one. It failed first on the unknown field.
- [x] 2.2 Add `hypothesis: Option<String>` to `Handoff` and one `Edit::Add` of `Kind::Hypothesis` in `handoff_edits`. Return `hypothesis_entry_id`, and update the schema and the handoff catalog sentence in `src/mcp/tools.rs`. Verify that 2.1 passes and that `tests/mcp.rs::the_catalog_and_instructions_are_exact_and_tools_list_stays_within_1000_tokens` still passes (update its expected text if the catalog sentence changes).
  - Done 2026-12-06. The catalog test passed unchanged.
- [x] 2.3 Add `hypothesis` to the handoff line in `AGENTS.md`, the `task_aware_instructions` handoff sentence in `src/bootstrap.rs`, and the handoff text in `specs/008-scoped-durable-memory/spec.md`. Verify with `cargo test --test mcp connect_prints_parseable_codex_configuration_with_policy_and_timeouts` and `node scripts/check-links.mjs`.
  - Done 2026-12-06.

## 3. The `session-hook` command

- [x] 3.1 Smallest failing check: add `session_hook_redelivers_the_view_after_compact_and_stays_silent_on_startup` to `tests/cli.rs`. Use a temporary store holding one requirement, one decision and one handoff hypothesis. A `compact` event must yield valid hook JSON whose `additionalContext` is at most 8,192 bytes and holds the label, the requirement text, the decision ID and the revision. `resume` prints the same. `startup` on a missing store prints nothing and exits 0. A `PreCompact` event prints nothing. A missing `transcript_path` is ignored and the revision is unchanged. `--format text` prints the label line first. `--max-bytes 20000` is refused. Today the subcommand does not exist.
  - Done 2026-12-06: failed first on the unknown subcommand.
- [x] 3.2 Add `session_hook_rounds_keep_protected_text_and_name_dropped_tokens` to `tests/cli.rs`. Run three `compact` rounds with a fold between the first and second. Every round holds the requirement text. Rounds two and three name `["never", ".archive/"]` for the folded decision.
  - Done 2026-12-06.
- [x] 3.3 Add `session_hook_reports_an_unreadable_view_as_unverified` to `tests/cli.rs`. Cover an unknown task, a store held by another process, and protected entries above `--max-bytes`. Each exits 0 with one line naming the task, the error code and `unverified`.
  - Done 2026-12-06. Also covers a missing store.
- [x] 3.4 Implement `Command::SessionHook { task_id, max_bytes, format }` in `src/cli.rs`:
  - read at most 64 KiB of stdin and use only `source` and `hook_event_name`;
  - get the workspace from `status`, then `render`, by the local path or through `shared_read`;
  - add `session-hook` to the commands `shared_read` accepts.
  Verify that 3.1–3.3 pass and that the shared-route refusal test, `tests/task_context.rs::a_reconfirmed_link_is_fresh_everywhere_and_leaves_the_entry_untouched`, still passes.
  - Done 2026-12-06. The shared route has its own test, `tests/mcp.rs::session_hook_reads_through_the_shared_owner`, against a real advertised owner.
- [x] 3.5 Document the command, its sources, bound, failure line and transcript rule in `docs/experimental-context.md`. Verify with `node scripts/check-links.mjs`.
  - Done 2026-12-06.

## 4. Connect prints the Claude Code hook block

- [x] 4.1 Smallest failing check: add `connect_prints_a_session_start_hook_only_when_a_task_is_pinned` to `tests/mcp.rs`. With `--experimental-task-context --http-port 9633 --token-env FOUNDRY_MCP_TOKEN --resume-task TASK` for `claude-code`, `session_hook` parses as JSON with matcher `compact|resume`. Its command has `--shared-owner session-hook --task-id TASK`, and `capability_note` contains `not yet observed`. Without `--resume-task` there is no field. `--resume-task` with `--host codex` or without shared options is refused, and no file is written. Today `--resume-task` is an unknown flag.
  - Done 2026-12-06. Also splits the printed command with a shell to check a store path holding a space, a quote and a dollar sign.
- [x] 4.2 Add `--resume-task` to the connect arguments in `src/adapter_cli.rs` and `ConnectInfo`. Build `session_hook` in `connect` in `src/bootstrap.rs`. Verify that 4.1 and every existing `connect_*` test in `tests/mcp.rs` pass.
  - Done 2026-12-06.
- [x] 4.3 Add the hook to the Claude Code setup in `docs/deployment.md`: merge the block into Claude Code settings by hand; Foundry never writes it. Verify with `node scripts/check-links.mjs`.
  - Done 2026-12-06.

## 5. Gates, replay and receipt

Re-planned on 2026-12-06 with the [milestone](../README.md#milestone-2026-12-06-a-rule-stays-connected-to-its-code). The everyday server runs without `--advertise-owner`, so the hook cannot read through it until the single install. The store copy and the everyday-owner check moved to [install-rule-continuity-batch](../install-rule-continuity-batch/tasks.md) (4.3 and 4.7).

- [x] 5.1 Run `scripts/gates.sh . OUTDIR` on the change's head. Verify that every `GATE` line passes. Record the commit, toolchains, test totals and log SHA-256 values in a new dated section of `docs/validation.md`.
- [x] 5.2 Local stand-in for the host, no model: on a store made for the run, with a live advertised server, run the exact command `connect` prints through `sh -c` with `SessionStart` events of the documented shape. Verify two rounds (a saved decision arrives after `compact`; after a lossy fold the row names the dropped tokens), silence on `startup` and `clear`, the `resume` label, and the `not_found` and `owner_unadvertised` lines. Record the table in the receipt.
- [x] 5.3 Real Claude Code check on a throwaway store, with the owner's existing sign-in, no API key and no spend. The everyday store is not touched.
  Done 2026-12-08 on the owner's word ("Run the compact round"), on Claude Code 2.1.339: both rounds pass ([receipt](../../../docs/validation.md#a-pinned-task-comes-back-after-a-real-claude-code-compaction--2026-12-08)). A script typed the messages into one print-mode process; the owner did not open the chat.
  - Prepare a scratch project folder under `runs/` with its own store, its own advertised server and the printed hook block in that folder's own Claude Code settings.
  - The owner opens a Claude Code chat in that folder, sends one prompt, runs `/compact` and sends one neutral prompt.
  - Pass means the pinned decision's ID is in the post-compaction context before any Foundry tool call, and `usage import --rules` on that session reads the rule `live` after the compaction.
  - Fold the decision with a lossy summary and compact again. Pass means the second round names the dropped tokens.
  - Record the Claude Code version, both rounds and any miss as the receipt's result.
- [x] 5.4 Only after 5.3 or the everyday-owner check (install-rule-continuity-batch 4.7) passes, change the claude-code capability note from `not yet observed` to name the observed version. Update the test in 4.1 to match.
- [x] 5.5 Add one status line to `docs/resume-context-ecosystem.md` linking the receipt, then run `node scripts/check-links.mjs`.

## Workflow follow-up

- The owner confirmed the three choices on 2026-12-06 ("Yes, build it"); design.md records them.

- Archive the change only after 5.1–5.5 are done and the receipt is in `docs/validation.md`.
