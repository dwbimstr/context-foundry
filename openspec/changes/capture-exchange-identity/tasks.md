# Tasks

## 1. Turn identity and the answered entry on capture

- [x] 1.1 Add `exchange_turns_keep_identical_replies_apart_and_retries_single` to `tests/task_context.rs`: capture assistant turns A and B, capture "Keep that one." with the same `source` and `author` once answering A and once answering B, and assert two entry IDs. Verify it fails on today's code (the second capture returns `existing`, or the unknown `answers` field is refused).
- [x] 1.2 Add `turn_id`, `role`, `answers` and `closes` as optional, skip-if-absent fields on `Entry` and `Command::Capture`; extend `Entry::capture_id` only when one is present (design D2). Verify with an assertion in the 1.1 test that a capture with only `source`, `text` and `author` returns the ID computed by the old five-element formula, and that `capture_replays_without_duplication_and_corrections_preserve_separate_accounts` passes unchanged.
- [x] 1.3 Refuse an `answers` that names no entry in the notebook or batch, or the entry itself, and refuse a `turn_id` already held by a current captured original with other content unless it is superseded (design D3). Verify in the 1.1 test: identical retry returns `existing` with the first `capture_revision`; same `turn_id` with other text is `conflict`; unknown `answers` is `invalid_argument`; `inspect` revision unchanged after each refusal.
- [x] 1.4 Add the new properties to `src/mcp/task_context.schema.json` for `capture` and the entry shape. Verify `cargo test --test task_context` and `cargo test --test mcp` pass, including the catalog checks.

## 2. Speaker role

- [x] 2.1 Add `speaker_role_is_typed_and_never_defaulted` to `tests/task_context.rs`: add an observation with `role: "system"` and expect `invalid_argument`; save the same sentence as decisions with `role: "assistant"` and `role: "operator"` and once without a role; assert `render`, `inspect`, `peek` and `find_decisions` show the two roles and no `role` key for the third. Verify it fails today (the `role` field is refused as unknown).
- [x] 2.2 Validate `role` in `entry_valid`; report it when saved in `render_view`, inspect, peek, search hits, review advice and the shared `citation` builder in `src/task_context/connections.rs` (design D7). Verify the 2.1 test passes and that existing byte-budget tests (`structured_review_checks_freshness_and_returns_one_complete_bounded_original_per_entry`, render budget tests) pass unchanged.
- [x] 2.3 Accept `role` on `handoff` for all its entries and confirm old handoff entry IDs are unchanged. Verify with an assertion in `handoff_commits_original_decision_and_question_as_one_revision` that a handoff without `role` returns the same `decision_entry_id` as before the change.

## 3. Question state and one identity for a reworded question

- [x] 3.1 Add `questions_close_as_answered_declined_or_abandoned_and_keep_identity_when_reworded` to `tests/task_context.rs`: questions Q1, Q2, Q3; a decision answering Q1, an observation declining Q2, an observation abandoning Q3; assert three distinct `question_state` values in `render`, a finishing `review` with no `open_question` rows, a refused second answer to Q1, a refused `closes` on a decision, and a refused rewording of Q3. Verify it fails today (`answers` and `closes` are unknown fields).
- [x] 3.2 Derive `question_id` and `question_state` on read and enforce one current closing entry per question in `Task::valid` (design D4); resolve `answers` through the question's supersession chain; refuse superseding a closed question. Verify the 3.1 test passes, including "answering the old wording answers the reworded question" and "superseding the answer without naming the question reopens it".
- [x] 3.3 Skip closed questions in the finishing `review`, accept `answers` on `handoff` for its decision, and replace the "select the original question with selected:false" hint in `Task::edit` with one naming `answers`. Verify `review_checks_explicit_scope_and_open_obligations_without_claiming_conflicts` passes unchanged and the 3.1 test passes.

## 4. Idempotent handoff and clarify_proposal

- [x] 4.1 In `handoff_commits_original_decision_and_question_as_one_revision`, replace the `is_err()` on the repeated first handoff with: the identical repeat returns `outcome: existing`, the same `decision_entry_id` and `question_entry_id` and an unchanged revision; a repeat with a different decision at `expected_revision` 0 is still `conflict`; a retry after the correction reports `historical: true`. Verify the first assertion fails today.
- [x] 4.2 Implement the handoff replay check before the title and revision check in `Engine::task_mutate` (design D5). Verify the 4.1 test passes.
- [x] 4.3 Add `identical_clarify_proposal_retry_returns_existing` to `tests/task_context.rs`: accept a scope, repeat the identical accept at the old revision and expect `outcome: existing` with one saved answer; send a dismiss at the old revision and expect `conflict`. Verify it fails today, then implement design D6 and verify it and `proposal_scope_survives_new_wording_but_not_a_replaced_decision` pass.

## 5. Documentation, real consumer and receipt

- [x] 5.1 Update spec 008 "Capturing sources for a feature question" with turn identity, role, `answers`, `closes` and the handoff retry, and amend the retry sentence in `specs/003-agent-retrieval-context/contracts/indirect-change-impact.md`. Verify `node scripts/check-links.mjs` passes.
- [x] 5.2 Real-consumer replay on a disposable store (not the everyday store): a fresh ChatGPT desktop project chat, or OpenCode if the desktop app is unavailable, captures two assistant offers and the operator's "Keep that one." answering the second, with turn IDs and roles, retries one capture and one handoff, and a second fresh chat reads the exchange back with `render`. Verify the readback names which offer was answered, by whom and in what role, and that the retries returned `existing`. No provider API call.
  Done 2026-12-05 with a different client than this task names, accepted by the owner (2026-12-05, "Accept and tick", answering "Accept the Codex CLI chat pair as the real-client replay for task 5.2?"). The Codex CLI 0.170.0 (ChatGPT plan) wrote the exchange in one fresh chat and read it back in a second, on a disposable store; both retries returned `existing`. The ChatGPT desktop app reaches only the everyday owner, which does not run this build, and OpenCode with local Gemma 4 12B could not form the write requests. No desktop chat has used the new fields ([receipt](../../../docs/validation.md#captured-turns-keep-their-identity-speaker-and-answer--2026-12-05)).
- [x] 5.3 Run `scripts/gates.sh . OUTDIR` once on the clean tree and record a dated receipt in `docs/validation.md` with the commit, toolchains, each `GATE` line, test totals, log SHA-256s, the 5.2 replay, the one-way store note, and what was not run. Verify all eight `GATE` lines read `exit=0`.
  Done 2026-12-05 on `b3157d6`: eight gates exit 0, 1,412 passed, 0 failed, 35 ignored ([receipt](../../../docs/validation.md#captured-turns-keep-their-identity-speaker-and-answer--2026-12-05)).
- [x] 5.4 Replace each "proposed" Evidence line in this change's delta specs with the landed source symbol and test name, and link the 5.3 receipt. Verify `DO_NOT_TRACK=1 OPENSPEC_TELEMETRY=0 openspec validate capture-exchange-identity --type change --strict --no-interactive` passes.
  Done 2026-12-05: no "proposed" Evidence line remains; five choices made while building are stated in the delta spec and listed in the [receipt](../../../docs/validation.md#captured-turns-keep-their-identity-speaker-and-answer--2026-12-05). The strict validation passes.

## Workflow follow-up

- Archive the change only after the gates pass and the receipt is recorded in `docs/validation.md`.
- Ask the owner before installing this build on the everyday project store, because older binaries cannot read notebooks written with the new fields.
