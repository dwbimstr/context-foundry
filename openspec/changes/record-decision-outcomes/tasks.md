# Tasks

Before 1.1: the owner selects this slice and confirms the choices listed in proposal.md (one-way store format, annotate only, any attributed caller). Re-run `find_decisions` for this change if any decision was saved since 2026-12-04.

## 0. Admit the stored shape (slice 10a, picked by the owner on 2026-12-07)

Built on `experimental/store-format-batch`. No operation writes an outcome in this slice.

- [x] 0.1 Add `stored_outcome_records_are_read_validated_and_listed` to `tests/task_context.rs`: a notebook whose stored entry holds two well-formed outcome records, written by hand as the damaged-record tests do, opens, and `inspect` and CLI `export` list both under `outcomes`, oldest first. Verify it fails today because the stored record is refused as an unknown field.
- [x] 0.2 Add `outcomes: Vec<OutcomeRecord>` to `StoredEntry` (omitted when empty) with the seven fields of design.md Decision 1, its validation, and the listing. Verify 0.1 passes; a notebook without records exports byte-identically to the build before this task; and each malformed record of the spec's "A malformed stored outcome record is refused" fails the read.
- [x] 0.3 Verify that no route can write a record: `record_outcome` is still an unknown operation on the command line and over MCP, and the `task_context` schema is unchanged.
- [x] 0.4 Note in the batch's receipt that the outcome record's fields are now a stored format.
  Done 2026-12-07 ([receipt](../../../docs/validation.md#stored-outcome-records-join-the-batch--2026-12-07)). The test failed first with `task_context record cannot be decoded`.
  As built: a malformed stored record fails every read of its notebook with
  `corrupt_store` ("task_context record failed validation"), the error a damaged
  notebook already gets. Two rules go beyond the spec's list and bind the later
  operation: records are stored with strictly increasing revisions, and a `not_run`
  record that carries a digest must carry a valid one. The checked handle must parse as a handle of the
  notebook's workspace; its freshness is a write-time rule (group 1). Self-review:
  32 one-line mutations of the new code, 30 caught; one survivor was a redundant length
  check, since removed, and the other is equivalent (an anchor with a non-empty head no
  longer than its span cannot have length zero).

Groups 1 to 3 are the rest of the change. After slice 10a they need no store-format step.

## 1. Record an outcome beside a rule

- [x] 1.1 Add `recorded_outcomes_annotate_rules_and_go_stale_with_the_checked_code` to `tests/task_context.rs`, starting with one step: on a real store, `foundry task-context` `record_outcome` with a fresh handle, `result: "failed"` and a digest replies `outcome: "committed"`. Verify it fails today with an unknown-operation error (`cargo test --test task_context recorded_outcomes`).
- [x] 1.2 Add `Command::RecordOutcome`, the `OutcomeRecord` list on `StoredEntry` and `Task::record_outcome` (rule-only entries, `verified_link_span`, `Anchor::of`, result and digest rules, text bounds, eight per entry, `existing` on an exact repeat); verify 1.1 passes and the test's export step shows the entry unchanged apart from the added record.
- [x] 1.3 Add `outcome_records_refuse_what_they_cannot_attribute`: a non-rule entry, a superseded decision, a captured original, a stale handle, `passed` without a digest, an unknown result, a blank author, an oversized check label, a stale revision, and a hand-damaged stored record; verify each refusal and that the revision does not advance.
- [x] 1.4 Extend `link_state_valid` (or its neighbour) to validate stored outcome records, and list them under `outcomes` in `inspect` and CLI `export`; verify with the damaged-record step of 1.3 and an `inspect` step after a ninth record.
- [x] 1.5 Add the `record_outcome` branch to `src/mcp/task_context.schema.json` and the operation enum; verify `experimental_mcp_tool_is_opt_in_and_matches_cli_state` still passes and an MCP call without `--experimental-task-context` gets no tool.
- [x] 1.6 Add one paragraph on outcome records to [spec 008](../../../specs/008-scoped-durable-memory/spec.md) next to the existing caller-assertion wording, stating `caller_report` and that Foundry runs no check; verify `node scripts/check-links.mjs`.
  Done 2026-12-07 on `experimental/record-decision-outcomes`. As built: the anchor is
  `Anchor::cited`, so a Rust span also stores its code digest and a comment-only edit
  is told apart. The stored-record validation and listing of 1.4 shipped in group 0,
  and its damaged-record cases stay in `stored_outcome_records_are_read_validated_and_listed`.
  A saved change proposal's notebook refuses the operation with the existing
  "use clarify_proposal" message before the rule check is reached.

## 2. Show the outcome where the rule is read

- [x] 2.1 Extend the 1.1 test: after recording `failed`, `find_decisions` in the decision's words returns a candidate with `check_outcome.state: "failed"`. Verify this step fails before 2.2 (no `check_outcome` key).
- [x] 2.2 Derive the state for the latest record (fresh: result, `inconclusive` for `not_run`; not fresh: `needs_review` plus `bytes`) in one helper beside `located_links`; add `check_outcome` to the candidate in `src/task_context/connections.rs` and to the row in `src/task_context/governance.rs`; verify 2.1 passes.
- [x] 2.3 Extend the test: a stdio `foundry mcp --experimental-task-context` `retrieve` of the linked function carries the `gov:` row with `check_outcome`; edit the checked function and reindex, and both reads show `needs_review` with `bytes: "changed"`; record `passed` against the new bytes and both read `passed` while `inspect` keeps the `failed` record; a `not_run` record reads `inconclusive`. Verify the test passes.
- [x] 2.4 Extend the test with the unchanged cases: a rule with no record gives byte-identical candidate and `gov:` row to a build without outcomes (compare against a fixed expected JSON), a `failed` best match is still first with the same `matching`, a rule whose own link is stale stays in `withheld` despite a `passed` record, and a moved rule keeps its `moved_link` status. Verify the test passes and the existing rule-link tests pass unchanged.
- [x] 2.5 Add the `record_outcome` sentence to the `task_context` server instructions in `src/mcp/tools.rs` and `src/bootstrap.rs`, and a short "Outcome records" section to the [shared source review contract](../../../specs/003-agent-retrieval-context/contracts/shared-source-review.md); verify the instruction-text tests and `node scripts/check-links.mjs`.
  Done 2026-12-07. As built: `check_outcome` is added to the candidates a lookup
  returns under `candidates`; a withheld rule, a `via_requirement` route and a semantic
  lead carry none. A `stale_link` row carries it too, without the rule's text. A budget
  that holds the code and not the row gives `gov: partial` with `shown: 0`; only a
  budget too small for the code fails with `budget_too_small` (the spec scenario was
  amended to say so). `AGENTS.md` carries the same instruction as the server.
  Self-review: 43 one-line mutations of the new code. 37 were caught at first; five
  more (four fields of the retry comparison and the lookup's entry match) are caught
  since `only_an_identical_report_is_answered_as_existing` was added. One survives: the
  shared limit of 64 located sources per read inside `check_outcome`, which no test
  reaches.

## 3. Real-consumer replay and receipt

- [x] 3.1 On a disposable store under `runs/` (not `/private/tmp`), built from the current branch head before group 1, send `record_outcome` through `foundry task-context`; verify it is refused as an unknown operation. Keep the reply as the before state.
- [x] 3.2 Run `scripts/gates.sh . OUTDIR` on the clean tree; verify every `GATE` line exits 0 and keep the log digests.
- [x] 3.3 No-model replay on a fresh disposable store: index a copy holding the retained 2026-12-03 files, save the archive reader rule linked to its guard, record the direct-rule control's final file as `failed` and the reference implementation as `passed`, each with the SHA-256 of the existing CLI regression output, using `foundry task-context` and a stdio `foundry mcp` server. Verify that a fresh `find_decisions` and one `retrieve` of each file tell the two apart, and that an edit plus reindex turns the record `needs_review`.
- [x] 3.4 Record a dated receipt in `docs/validation.md` (commit, toolchains, `GATE` lines, test totals, log SHA-256s, the replay table, and "Not done": no model ran, no ChatGPT chat read the field, everyday owner not upgraded, native macOS acceptance not run, self-review only), and point `docs/resume-context-ecosystem.md` at it; verify `node scripts/check-links.mjs`.
  Done 2026-12-07 ([receipt](../../../docs/validation.md#a-rule-shows-what-a-check-reported-about-its-code--2026-12-07)).
  As built: the before state is the `425a290` gate build, which refuses the request
  with "invalid task request fields"; the same replay then continues on that store
  with the new build. The rule is saved once per retained copy, so a lookup and a
  read of each file tell the two apart. No check ran in the replay, so the edited
  control is reported `not_run`, not `passed`. The first gate run failed on an
  unrelated intermittent watcher test in `tests/knowledge.rs`; the second run at the
  same commit passed all eight.

## Workflow follow-up

- Installed on the everyday project owner on 2026-12-07, on the owner's word ("Install it"; [receipt](../../../docs/validation.md#outcome-recording-on-the-everyday-project-owner--2026-12-07)). The one-way format step was the batch install earlier that day; this build added none.
- Archive this change only after the gates pass and the receipt is in `docs/validation.md`.
