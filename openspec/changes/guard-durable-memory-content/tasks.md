# Tasks

## 1. Credential refusal on memory writes

- [x] 1.1 Write `tests/memory.rs::credential_shaped_values_are_refused_and_use_no_revision` (MCP and CLI `put`, `update`, `approve_archive` with a run-time-assembled `github-pat` and `aws-access-token` value; expects `sensitive_content`, the rule and field named, the value absent, and revision 1 for the next valid put); confirm with `cargo test --test memory credential_shaped` that it fails today because the put succeeds
  Done 2026-12-05: failed first because the put succeeded (exit status 0 where 2 was expected). It also covers a token used as the record ID.
- [x] 1.2 Add `src/content_guard.rs` with the twelve prefix rules and `FoundryError::SensitiveContent` (code `sensitive_content`, exit status 2) in `src/error.rs`; unit-test each rule with one matching and one near-miss value, and verify a 64-hex digest, a 40-hex commit id and a `search` handle never match
  Done 2026-12-05: twelve rules in `src/content_guard.rs`, each with a matching and a near-miss row in `each_rule_matches_its_shape_and_not_a_near_miss`, bounds in `the_irregular_rules_hold_their_bounds`, and digests, commit IDs, a handle and the module's own source in `digests_commit_ids_handles_and_prose_never_match`. The shapes were reread from upstream `7f971ac`; two intended differences are in design.md.
- [x] 1.3 Call the check from `Engine::validate_record_fields` and `Engine::memory_approve_archive`; verify 1.1 passes and `tests/memory.rs::digests_handles_and_prose_about_secrets_still_save` passes
  Done 2026-12-05: both tests pass. `digests_handles_and_prose_about_secrets_still_save` passed before the change as well, as a guard against over-matching.

## 2. Every notebook write door

- [x] 2.1 Write `tests/task_context.rs::every_write_door_refuses_the_same_token` with an exhaustive match over `Command` and one row per writing command, `capture` from an indexed file, the three memory writes, and `promote` of a decision whose stored text is rewritten through `redb` to simulate a pre-guard save; confirm with `cargo test --test task_context every_write_door` that it fails today because the writes succeed
  Done 2026-12-05: failed first because `create` succeeded. Fourteen rows, one per writing command, plus the indexed capture, a reading `find_decisions`, the three memory writes and the rewritten pre-guard decision. `forget` carries the token as its `task_id`.
- [x] 2.2 Add `Command::writes` as an exhaustive match and check every serialized string leaf of a writing command at the top of `Engine::task_context`, and the indexed text in `Engine::capture_original` as `indexed_text`; verify 2.1 passes and the existing `tests/task_context.rs` suite still passes
  Done 2026-12-05: `Command::writes`, the check in `Engine::task_context` before the new `Engine::task_route`, and `indexed_text` in `Engine::capture_original`. All 76 tests in `tests/task_context.rs` pass.
- [x] 2.3 Update the `SECURITY.md` paragraph on prose secrets to name the fixed rule list on memory and notebook writes as a leak guard, not a rights check; run `node scripts/check-links.mjs`
  Done 2026-12-05: `SECURITY.md` names the twelve rules, says nothing is redacted, that older records are not scanned and that the hidden-character flag reaches the writer only.

## 3. Hidden-character flags

- [x] 3.1 Write `tests/task_context.rs::hidden_characters_in_a_capture_are_flagged_and_kept` and `tests/memory.rs::hidden_characters_are_flagged_and_stored_unchanged` (tag-character instruction, U+202E in a handoff decision, a Scotland flag and an emoji ZWJ sequence that must not flag; stored bytes, `entry_id` and `sha256` unchanged; no decoded words in the reply); confirm they fail today because no reply has `content_flags`
  Done 2026-12-05: both failed first because the reply had no `content_flags`.
- [x] 3.2 Add the three classes to `src/content_guard.rs` and attach `content_flags` to `PutReport` and the `task_context` write reply only when non-empty; verify 3.1 passes and the existing byte-identical reply tests (`tests/memory.rs`, `tests/task_context.rs`) still pass
  Done 2026-12-05: three classes in `content_guard::hidden`; `content_flags` on `PutReport` and on the notebook write reply only when a count is above zero. The existing reply tests pass unchanged.

## 4. Read-only memory owner

- [x] 4.1 Write `tests/memory.rs::read_only_owner_reads_memory_and_refuses_every_write` and `tests/task_context.rs::read_only_owner_renders_and_refuses_every_write` (launch with `--experimental-task-context --memory-read-only`; memory `put`, `update`, `forget`, `approve_archive` and every writing `task_context` command refused with `unsupported_mode` and no revision change; `get`, `search`, `archive_status`, `context` with `include_memory`, `render` and `find_decisions` answer; `tools/list` descriptions name no write; `status` has `memory_access`; `--memory-read-only --no-memory` exits 2); confirm they fail today because the option is unknown
  Done 2026-12-05: both failed first (unknown option). The memory test also checks the read-only annotation on both tools; the notebook test sends all fourteen writing commands and compares `render` and `review_brief` with an ordinary engine's.
- [x] 4.2 Add the option in `src/adapter_cli.rs`, carry it through `ServerOptions` and `Shared` in `src/mcp.rs`, and gate `FoundryMcp::memory`, `FoundryMcp::task_context`, `for_session` and `status` in `src/mcp/tools.rs` using `Command::writes`; verify 4.1 passes
  Done 2026-12-05: also `MemoryRequest::writes`, and the old list of reading commands in `FoundryMcp::task_context` is replaced by `Command::writes`.
- [x] 4.3 Document `--memory-read-only` next to `--no-memory` in `docs/deployment.md`; run `node scripts/check-links.mjs`
  Done 2026-12-05: "Memory options at launch" in `docs/deployment.md`, and the client-access row of `docs/architecture.md`.

## 5. Gates, replay and receipt

- [x] 5.1 Run `scripts/gates.sh . OUTDIR` once on the clean tree and verify every `GATE` line reports exit 0 Done 2026-12-06 on `9a6ed44`: all eight exit 0.
- [x] 5.2 Replay on a replay store under `runs/<date>/replay` (not the everyday project store) with a local MCP client over stdio: on `foundry mcp --experimental-task-context`, a `handoff` whose original holds a run-time-assembled token is refused and `inspect` shows no notebook, and a capture with a tag-character instruction returns `content_flags` and `peek` returns the same `sha256`; on a second launch with `--memory-read-only`, `find_decisions` and `memory search` answer and `handoff` and `memory put` are refused; no model runs Done 2026-12-06: 15 of 15 rows passed with the gate-built executable.
- [x] 5.3 Record a dated receipt in `docs/validation.md` with the commit, toolchain, each `GATE` line, test totals, log SHA-256 values and the replay table, and state what was not done (no ChatGPT chat, no everyday-owner rollout); run `node scripts/check-links.mjs` Done 2026-12-06.

## Workflow follow-up

- The owner confirmed the four defaults on 2026-12-05 ("Yes, build it"); design.md records
  them.
- Archive the change only after the gates pass and the receipt is recorded.
