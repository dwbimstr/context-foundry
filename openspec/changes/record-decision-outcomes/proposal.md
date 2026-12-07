# Proposal: record-decision-outcomes

## Why

Foundry can deliver a saved rule beside the code it governs, but it cannot say what happened afterwards. On 2026-12-03 an editor was given the archive reader rule directly; its edit wrote to disk, compiled, and still failed the behavior check ([receipt](../../../docs/validation.md#giving-the-archive-reader-rule-directly-to-the-editor--2026-12-03)). That result lives only in `docs/validation.md` and a private run folder. In the notebook the same rule reads exactly like one that was checked and held, so a later reader cannot tell "delivered" from "checked and passed" from "checked and broken".

## What Changes

- A new `task_context` operation, `record_outcome`, saves one attributed outcome record beside a current rule (a selected, not superseded decision, constraint or requirement): the fresh code handle that was checked, a short check label, a result of `passed`, `failed` or `not_run`, a SHA-256 of the executor's output, the author and the notebook revision. Foundry anchors the checked bytes exactly as it anchors a source link. It never runs the check and never verifies the digest.
- `passed` and `failed` need the output digest; `not_run` does not. `failed` means the check ran and measured the rule broken (a measured negative). `not_run` means no measurement was produced (the check crashed, could not build or was skipped) and reads as `inconclusive`, never as failed.
- `find_decisions` candidates and the `gov:` row on a `context` or `retrieve` read gain a `check_outcome` object for a rule that has a record: the latest record's state (`passed`, `failed`, `inconclusive` or `needs_review`), result, check label, checked handle, digest, author and revision, labelled `basis: "caller_report"`. A rule with no record carries no `check_outcome` key, so existing replies stay byte-identical and its absence means "delivered at most".
- The state reads `needs_review` as soon as the checked handle is no longer fresh, with the same `bytes` detail (`moved`, `changed`, `repeated`, `unchecked`, `unanchored`, `missing`) a stale link gets. The state is derived at read time; nothing turns it current again except a new record against fresh bytes.
- An outcome annotates a rule. It does not withhold, rank or re-confirm it, and it changes no entry text, digest, link or decision reference.
- `inspect` and CLI `export` list every outcome record an entry holds, oldest first, at most eight per entry.
- **BREAKING (store format, one-way):** notebook records use strict decoding, so a binary from before this change rejects a notebook that holds an outcome record, as the 2026-12-04 rollout already noted for link state.

## Milestone alignment, 2026-12-06

**Owner choice 4, settled 2026-12-07: admit the stored shape now.** The owner's
words: "yes, add the decision-outcomes stored shape to this batch before the install,
as you recommended". Tasks group 0 is built on the batch branch; groups 1 to 3 are a
later build. The question as it stood: is this change in the single store upgrade? The saved owner
decision of 2026-12-04 batches it with the other three one-way changes
([queue](../README.md#owner-decisions-2026-12-04)). The milestone document of
2026-12-06 recommends leaving it out to keep the batch small. Leaving it out reverses
part of a saved decision, so it is the owner's call. Three answers are planned:

- **Admit the stored shape now, build the operation later (recommended in session).**
  The batch binary learns to read, validate and list outcome records (tasks group 0,
  "slice 10a") and gets no operation that writes one. A later build that adds
  `record_outcome` then writes notebooks the batch binary still opens, so the everyday
  store needs no second one-way step. The cost is that the record's fields are fixed
  now; changing them later is a one-way step after all.
- **Defer the whole change (the milestone document's recommendation).** Nothing here
  is built in the batch. The later install is a second one-way step with its own
  backup.
- **Build it all in the batch (the 2026-12-04 decision as saved).** The batch grows by
  about 250 to 350 lines and one replay, and the owner first confirms the three
  choices under "Owner decision or guard".

**`comment_only` is a known byte state.** When comment-only-link-changes is in the same
build, an outcome whose checked code changed only in ordinary comments or whitespace
reads `needs_review` with `bytes: "comment_only"`. It stays `needs_review`: a check
result is evidence about exact bytes, and nothing re-runs the check. This settles
conflict 6 of the queue for this change.

## Capabilities

### New Capabilities

None. Outcome records belong to the notebook, and their reads to the two existing read paths.

### Modified Capabilities

- `task-notebook`: adds the `record_outcome` operation, its limits and refusals, where the record is stored, and how `inspect` and `export` show it.
- `decision-recall`: `find_decisions` candidates carry `check_outcome` when the rule has a record.
- `rule-code-links`: the `gov:` row on a source read carries `check_outcome`, and the outcome's checked handle goes to `needs_review` when its file changes.

## Owner decision or guard

I asked the workspace's saved decisions four questions on 2026-12-04 (`find_decisions`): whether Foundry should record an attributed check outcome against a decision and show it on candidates and `gov:` rows; whether a delivered rule counts as applied without an executor receipt; whether a failed or missing outcome should withhold or only annotate a rule; and whether notebook entries may carry verified results. No saved decision matched; each lookup returned only loosely related leads (the archive approval rule and "Keep the gateway proof deferred." by the Project owner) and a clarification that the passages shared too little of the question. The gateway rule is respected: this change records nothing about delivery.

The guards this change stays inside are existing contract text and code:

- Every `review` reply sets `verified: false` and `host_application: "unknown"` (`src/task_context.rs`, review branch; [task-notebook: Review reports saved words and never claims verification](../../specs/task-notebook/spec.md)). An outcome record is labelled `caller_report` for the same reason.
- `reconfirm_link` is reserved for the operator's explicit request ([rule-code-links: Server instructions reserve re-confirmation for the operator](../../specs/rule-code-links/spec.md)); recording an outcome never re-confirms a link.
- Offline economics already refuses a `passed` or `failed` attempt without `verification_sha256` ([usage-and-receipts: Known outcomes need a verification digest](../../specs/usage-and-receipts/spec.md)); this change applies the same rule to notebook outcomes.
- AGENTS.md: "Never run workspace code merely to index it." Foundry runs no check.

An owner choice is still needed before building: (1) select this slice; (2) accept the one-way store format before it reaches the everyday store; (3) confirm that outcomes annotate and never withhold (recommended here); (4) confirm that any attributed caller may record an outcome, with server instructions asking agents to record only a check they actually ran and to pass its output digest.

## Baseline and what stays unchanged

Baseline receipts: [A saved rule stays attached to moved code — 2026-12-04](../../../docs/validation.md#a-saved-rule-stays-attached-to-moved-code--2026-12-04) (link anchors, `moved_link` and `stale_link` rows, `reconfirm_link`; gates green at `6c4d2d5`, 1,367 tests passed) and [Rule links on the everyday project owner — 2026-12-04](../../../docs/validation.md#rule-links-on-the-everyday-project-owner--2026-12-04).

Unchanged: which entries are candidates or `gov:` rows, ranking, withholding of rules with stale links, `stale_omitted`, `reconfirm_link`, `decision_uses`, `review`, `advise`, `promote`, the live host view, and every reply for a rule without an outcome record. No retrieval change, so no G2 run.

## Upstream patterns

- **Graphify-Labs/graphify @ `14f35e381cab8d0ae10824a336114a907c288146`** (mechanism m0224, per-source study; I reopened the code and tests on 2026-12-04). `graphify/ingest.py` `save_query_result` saves an explicit outcome (`useful`, `dead_end`, `corrected`) with the nodes it cited; `graphify/reflect.py` `load_learning_overlay` and `_is_stale` recompute a fingerprint at read time and mark a verdict stale when its source file changed or vanished; `graphify/serve.py` appends `learning=<status>:stale` to a node returned by the MCP server. Tests: `tests/test_reflect.py::test_loader_marks_entry_stale_when_source_file_changes`, `::test_is_stale_true_when_source_content_changes`, `::test_is_stale_true_when_source_file_vanishes`; `tests/test_serve.py::test_subgraph_to_text_marks_stale_status`. Intended differences: one attributed record per check against a saved rule instead of aggregated, decayed usefulness scores; staleness from the indexed span's file version, reusing Foundry's link anchors, not a re-hash of the working file; no preferred or contested ranking.
- **hetankevin/fork-and-flush @ `6b78c09783029ba96aecd9ad44346cbd50322a2f`** (m0203, per-source study; reopened). `skills/fork-and-flush/scripts/control.py` `select` refuses a valid record without artifact and evidence and fails the whole command on a malformed record. Tests: `tests/test_control.py::test_reject_broken_records`, `::test_no_winner_without_valid_evidence`. Intended differences: Foundry refuses `passed`/`failed` without a digest and refuses a malformed stored record, but picks no winner; the read shows the latest record.
- **arXiv 2610.07625, section 3.1** (m0520, batch study with recheck; a paper result, no code): an attempt's record separates "ran and measured no improvement" from "failed to produce a measurement". Here that is `failed` versus `not_run` (read as `inconclusive`).
- Considered and not adopted now: completed-action receipts replayed on resume (paperclipai/paperclip, m0471), rule-scoped violation records and counts (m0032), offline result verifiers (m0144), machine-observed footers and read-set reconciliation (m0211, m0016), check records in handoffs (m0049). The last five are per-source studies I did not reopen, so they motivate nothing here.

No page of the new pattern catalogue fits yet; its index lists no patterns.

## Cost

Buildable and checkable with no paid model run and no provider spend: focused tests on a real store and one replay through `foundry task-context` and a stdio `foundry mcp` server on a disposable store. Nothing here measures a benefit to an agent's task; Pilot v2 still owns measured agent outcomes.

## Impact

- Code: `src/task_context.rs` (command, stored record, validation, `inspect`/`export`), `src/task_context/governance.rs` (`gov:` row), `src/task_context/connections.rs` (candidate), `src/mcp/task_context.schema.json`, server instruction text in `src/mcp/tools.rs` and `src/bootstrap.rs`.
- Tests: `tests/task_context.rs`.
- Docs: [shared source review contract](../../../specs/003-agent-retrieval-context/contracts/shared-source-review.md), [spec 008](../../../specs/008-scoped-durable-memory/spec.md), `docs/validation.md`, `docs/resume-context-ecosystem.md`.
- Store: one optional field on a stored entry; one-way for notebooks that hold it.
