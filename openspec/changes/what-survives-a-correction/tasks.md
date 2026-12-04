# Tasks

All checks are local and need no paid model run. Run one heavy build or test job at a time.

## 1. Lock the retired-decision path (regression only)

- [ ] 1.1 In `tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit`, after the existing spec-edit assertions, supersede the cleanup decision and assert on `change_brief` for the meeting notebook that the handoff requirement's `dependency.status` is `decision_changed`, `dependency.history.historical.quote` is the retired words, `dependency.history.successor.entry_id` is the new decision, and its meeting support is `current`. Run `cargo test --test task_context shared_originals` on the unchanged code. No check fails today: this group records existing behavior that had no test. If an assertion fails, stop and report it as a `retired_rule` bug before group 2.
- [ ] 1.2 Confirm the same brief is `complete: true` and at most 4,096 bytes after the supersession, in the same test.

## 2. Surviving support on claims that need review

- [ ] 2.1 Smallest failing check: in the same test, after the spec edit, assert the handoff claim in `change_brief` has `surviving_support` equal to `{"current":1,"separate_capture_lineage":true}`, the cleanup decision's claim has `{"current":0,"separate_capture_lineage":false}`, both are still `needs_review`, billing is absent, and the brief is complete and at most 4,096 bytes. Extend the group 1 supersession step to assert the handoff claim still reports `current` 1 and `separate_capture_lineage` true. Run the test and see it fail on the missing field.
- [ ] 2.2 Return each inherited support's lineage pair beside its evidence from `decision_supports` (internal only; the evidence JSON is unchanged) and compute `surviving_support` for `needs_review` claims in `Task::change_brief`. Verify 2.1 passes and the existing `change_brief` assertions and digest-refresh checks in that test still pass.
- [ ] 2.3 Add the same field to `needs_review` claims in `Engine::source_review` and assert it on the handoff row already checked in the test, plus no `surviving_support` on a `current` row. Verify with the same test.
- [ ] 2.4 Add the same-lineage case: a requirement and its decision cite one meeting capture, the meeting is corrected, and only the requirement is re-cited; assert `current` 1 and `separate_capture_lineage` false. Verify with `cargo test --test task_context surviving`.
- [ ] 2.5 Add one paragraph to `specs/003-agent-retrieval-context/contracts/shared-source-review.md` (beside the `same_capture_lineage_as_decision` paragraph) and a reader note in `docs/experimental-context.md`: the field counts current supports, compares capture lineage only, and never clears `needs_review`. Run `node scripts/check-links.mjs`.

## 3. Render serves a dependent as unsettled

- [ ] 3.1 Smallest failing check: add `tests/task_context.rs::render_marks_unsettled_dependents_and_keeps_disagreements_visible`. A requirement in notebook B relies on a decision in A; `render` B and assert `relies_on_status` is `current`; supersede A's decision; `render` B and assert `decision_changed` with `declared_relies_on` unchanged; supersede the requirement with one relying on the new decision and assert `current`. Run it and see it fail on the missing field.
- [ ] 3.2 Factor the status-only part of `decision_supports` into one function, call it from `decision_supports` and from `render_view` (decoding each referenced notebook at most once per read), and add `relies_on_status` beside `declared_relies_on`. Verify 3.1 passes and `cargo test --test task_context shared_originals` still passes.
- [ ] 3.3 In the same test, `export_host` the notebook while the decision is superseded and assert the packet view carries `relies_on_status: "decision_changed"`. Run `cargo test --lib task_host::live` to confirm `plain_links` still leaves only link detail stripped.
- [ ] 3.4 Note in `specs/008-scoped-durable-memory/spec.md` (relies_on paragraph) and `docs/experimental-context.md` that render reports the relied-on decision's state at read time, one hop only. Run `node scripts/check-links.mjs`.

## 4. Render keeps a disagreement visible

- [ ] 4.1 Smallest failing check: extend the group 3 test. In one notebook save a decision asserting `retry.limit` equals `3` and an observation asserting `retry.limit` equals `5`; `render` and assert one `disagreements` row for `retry.limit` naming both entry IDs, kinds, authors and values, with both entries still in `entries`. Run it and see it fail.
- [ ] 4.2 Build `disagreements` in `render_view` from the shown entries' assertions, omitted when empty. Verify 4.1 passes, then assert in the same test that superseding the observation with `equals 3` removes the field, and that a constraint `not_equals 0` beside the decision adds no row.
- [ ] 4.3 In the same test, assert a `render` with `max_bytes` 4096 of the fixture still fits, and that a `max_bytes` too small for the view with its row is refused with `invalid_argument`.
- [ ] 4.4 Amend `specs/008-scoped-durable-memory/spec.md` after "Conflicting claims otherwise coexist." to say render lists current entries that disagree on an asserted key without choosing a side. Run `node scripts/check-links.mjs`.

## 5. Conflict leads when a decision is saved

- [ ] 5.1 Smallest failing check: add `tests/task_context.rs::saving_a_decision_returns_conflict_leads_and_changes_nothing`. Save "Archive an edited copy after 30 days" in feature A, then `handoff` "Never archive an edited copy" in feature B without `supersedes`; assert `possible_conflicts` names A's decision with `basis: "wording_match"`, its author and quote, and that `peek` of A's decision reports `historical: false` at an unchanged revision. Run it and see it fail.
- [ ] 5.2 Add wording leads after the commit in `Engine::task_mutate`, reusing `Suggestions::workspace` on a fresh read snapshot without the semantic worker, decisions only, excluding entries added by the write, at most two, quote at most 256 bytes, each with `for_entry_id`. Verify 5.1 passes, plus: "Bill monthly" returns `[]`, a decision with `supersedes` returns no field, three matching decisions return two leads.
- [ ] 5.3 Add same-key leads from the in-memory notebook, listed first; assert in the test that `apply` adding a decision asserting `retry.limit` equals `3` beside an observation asserting `5` returns that observation first with `basis: "same_assertion_key"`.
- [ ] 5.4 Map a failure or cancellation of the lead lookup after commit to `possible_conflicts: null` and `conflict_check: "not_run"`; cover it with a unit test of that mapping and assert the write's revision is returned. Run `cargo test --lib task_context`.
- [ ] 5.5 Document the leads in `specs/008-scoped-durable-memory/spec.md` (handoff and apply) and `docs/experimental-context.md`. If the `task_context` MCP description changes, confirm the default catalog stays within 1,000 tokens with the existing catalog test. Run `node scripts/check-links.mjs`.

## 6. Integration and receipt

- [ ] 6.1 Run `scripts/gates.sh . OUTDIR` on the clean tree and confirm every `GATE` line exits 0.
- [ ] 6.2 Real-consumer replay: copy the project store while no process holds it to a disposable directory under `runs/` (not `/private/tmp`), start the built `foundry` MCP server on it with `--experimental-task-context`, and from one local MCP client read `change_brief` on a notebook with a corrected source, `render` a notebook whose requirement relies on another decision, and send one `handoff` with a decision. Confirm `surviving_support`, `relies_on_status` and `possible_conflicts` appear as specified and the brief stays complete within 4,096 bytes. No model or paid host runs.
- [ ] 6.3 Record a dated receipt in `docs/validation.md`: commit, toolchains, each `GATE` line, test totals, log SHA-256s, the replay's observed fields and byte counts, and what was not done (no ChatGPT chat, no model, no measured benefit, self-review only). Update the evidence lines of the touched requirements and the status paragraph in `docs/resume-context-ecosystem.md`. Run `node scripts/check-links.mjs`.

## Workflow follow-up

- Archive the change only after the gates pass and the receipt is recorded in `docs/validation.md`.
