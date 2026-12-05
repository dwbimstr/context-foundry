# Tasks

All checks are local and need no paid model run. Run one heavy build or test job at a time. The first task of each group is the smallest check that fails today. Test paths are proposed until the task lands.

## Owner gates

| Gate | Choice | Recommended | Answer | Waiting on it |
| --- | --- | --- | --- | --- |
| R1 | Start this change after the what-survives-a-correction receipt, or leave it parked | Start after the receipt | Start with the read path (owner direction, 2026-12-05: "I'd start with this read path and leave save-time conflict suggestions as a separate choice") | Nothing; groups 1, 2 and 4 are done |
| R2 | Return `possible_conflicts` on the save reply, capped at two, or drop conflict leads | Return them, capped at two | Open; left as a separate choice (2026-12-05) | Group 3 and the two requirements marked `(gated: R2)` |

- [ ] 0.1 When a gate is answered: accepted, delete its `(gated: Rn)` markers; R2 declined, delete the two marked requirements and group 3. Run `DO_NOT_TRACK=1 OPENSPEC_TELEMETRY=0 openspec validate render-dependency-status --strict --no-interactive`.

## 1. Render serves a dependent as unsettled

- [x] 1.1 Failing check `render_marks_unsettled_dependents_and_keeps_disagreements_visible` (tests/task_context.rs): a requirement in B relies on a decision in A; `render` B shows `relies_on_status` `current`; supersede A's decision, `decision_changed` with `declared_relies_on` unchanged; supersede the requirement with one relying on the new decision, `current`. Verify it fails: `cargo test --locked --test task_context render_marks_unsettled_dependents`.
- [x] 1.2 Factor the status-only part of `decision_supports` into one function, call it from `decision_supports` and `render_view` (src/task_context.rs; decode each referenced notebook once per read), and add `relies_on_status` beside `declared_relies_on`. Verify 1.1 and `cargo test --locked --test task_context shared_originals`.
- [x] 1.3 `export_host` while the decision is superseded and assert the packet view carries `relies_on_status: "decision_changed"`; run `cargo test --locked --lib task_host::live`. Note the read-time, one-hop status in `specs/008-scoped-durable-memory/spec.md` and `docs/experimental-context.md`; run `node scripts/check-links.mjs`.

Evidence (2026-12-05): the test covers current, superseded (with the `relies_on_now` quote, cut at 256 bytes), repointed, forgotten and recreated decisions, an unmarked unrelated requirement, and the exported packet; `shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit` asserts `decision_source_changed` in `render`. The test was written with the implementation, so its sensitivity was checked by mutation instead of a first failing run: forcing the changed status to `current` fails at the `decision_changed` assertion, and disabling the `equals`/`equals` clash fails at the `disagreements` assertion. The status-only part landed as `DecisionRef::resolve` (src/task_context/connections/dependents.rs), called by `decision_supports` and `render_view`.

## 2. Render keeps a disagreement visible

- [x] 2.1 Failing check: extend the group 1 test with a decision asserting `retry.limit` equals `3` and an observation asserting `5`; `render` lists one `disagreements` row naming both entry IDs, kinds, authors and values, with both entries still in `entries`. Verify it fails.
- [x] 2.2 Build `disagreements` in `render_view` from the shown entries' assertions, omitted when empty. Assert superseding the observation with `equals 3` removes it, a constraint `not_equals 0` adds no row, a 4,096-byte `render` of the fixture fits, and a too-small `max_bytes` is refused with `invalid_argument`. Verify: `cargo test --locked --test task_context render_marks_unsettled_dependents`.
- [x] 2.3 Amend `specs/008-scoped-durable-memory/spec.md` after "Conflicting claims otherwise coexist."; run `node scripts/check-links.mjs`.

## 3. Conflict leads when a decision is saved (after R2)

- [ ] 3.1 Failing check `saving_a_decision_returns_conflict_leads_and_changes_nothing`: "Archive an edited copy after 30 days" in A, then `handoff` "Never archive an edited copy" in B without `supersedes`; `possible_conflicts` names A's decision with `basis` `wording_match`, author and quote; `peek` of A's decision reports `historical:false` at an unchanged revision. Verify it fails: `cargo test --locked --test task_context saving_a_decision_returns_conflict_leads`.
- [ ] 3.2 Add wording leads after the commit in `Engine::task_mutate` from `Suggestions::workspace` on a fresh read snapshot without the semantic worker: decisions only, excluding this write's entries, at most two, quote at most 256 bytes, each with `for_entry_id`. Assert "Bill monthly" returns `[]`, a decision with `supersedes` gets no field, three matches give two leads, and an `existing` handoff retry names no lead for its own saved decision.
- [ ] 3.3 Add same-key leads from the in-memory notebook, listed first with `basis` `same_assertion_key`; map a failed or cancelled lookup after commit to `possible_conflicts: null` and `conflict_check: "not_run"` (unit test; `cargo test --locked --lib task_context`).
- [ ] 3.4 Document the leads in `specs/008-scoped-durable-memory/spec.md` and `docs/experimental-context.md`; if the tool description changes, rerun the catalog test.

## 4. Gates and receipt

- [x] 4.1 Run `scripts/gates.sh . OUTDIR` on the clean tree, record a dated receipt in `docs/validation.md` (commit, toolchains, `GATE` lines, test totals, log SHA-256s, self-review only) and update `docs/resume-context-ecosystem.md`. Run `node scripts/check-links.mjs`.
  Evidence: all eight GATE lines exit 0 on clean `075df67` (1,395 passed, 0 failed, 35 ignored); [receipt](../../../docs/validation.md#resuming-work-shows-which-requirements-still-hold--2026-12-05). Group 3 waits on R2.
