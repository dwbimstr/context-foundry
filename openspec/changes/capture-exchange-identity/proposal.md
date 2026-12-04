# Proposal

## Why

A client that saves a conversation into a notebook cannot say which turn it is
saving, who spoke it or what it answers. Today a capture's identity is a digest of
its source label, author, text, correction and links, so a second "Keep that one."
from the same author under the same label is reported as `existing` and dropped,
even when it answered a different offer. The free-text `author` is the only record of
who spoke, and nothing separates an assistant's suggestion from the operator's words.
A retried `handoff` or `clarify_proposal` whose acknowledgement was lost fails with
`conflict`, so an automated client cannot retry safely. An open question is closed
only by deselecting it, which looks the same as hiding it, and a reworded question
becomes an unrelated entry. This is gap 1 of the ranked research gaps ("Capture an
authorized exchange with its speaker, parent and exact source"), whose audit at
`a196cab` found the storage half present and the exchange half missing.

## What Changes

- `capture` accepts three optional fields: `turn_id` (the client's own identity for
  the turn, such as a host message ID), `role` (`operator`, `assistant` or `tool`)
  and `answers` (the entry ID of an earlier entry in the same notebook that this turn
  replies to). They join the capture's identity only when present, so every existing
  capture ID is unchanged.
- The same words answering two different entries, or carrying two different
  `turn_id` values, are saved as two entries. An exact retry still returns
  `existing`. A `turn_id` already held by a current capture with other content is
  refused unless the new capture names that capture in `supersedes`.
- `role` is a typed field kept apart from `author`. It may be set on any entry
  (`apply` `add`, `capture`, `handoff`). An omitted role is stored as absent and is
  never filled in. Readbacks (`render`, `inspect`, `peek`, `search`, and decision
  citations such as `find_decisions` candidates) report it when it was saved.
- An entry may name a question in `answers`. A decision that names a question
  answers it; a non-decision entry that names it with `closes: "declined"` or
  `closes: "abandoned"` closes it without an answer. Readbacks report each
  question's `question_state` (`open`, `answered`, `declined`, `abandoned`) and the
  closing entry. A finishing `review` no longer reports a closed question as
  `open_question`. Naming a missing entry, closing a closed question, or `closes` on
  a decision or without a question is refused before anything is written.
- A question that supersedes an open question keeps one `question_id` (the first
  wording's entry ID); `answers` may name any wording of it. Rewording a closed
  question is refused.
- `handoff` accepts optional `role` (for all its entries) and `answers` (for its
  decision). An identical handoff whose entries are all already saved returns
  `outcome: existing` with the same entry IDs and the current revision instead of
  `conflict`, whatever `expected_revision` it carries. **BREAKING** for a client that
  relied on the repeated first handoff failing (scenario "Replaying a first handoff is
  refused"); any difference in content still fails.
- `clarify_proposal` sent with a stale `expected_revision` and an answer identical to
  the proposal's latest saved answer returns `outcome: existing` and records nothing.
  Any other answer at a stale revision still fails with `conflict`.

Unchanged: capture remains an explicit caller write. No hook, transcript reader,
background worker, model call or new table is added. Existing capture and handoff IDs,
the revision rules for every other write, supersession, view edits, proposal scope
tokens and the proposal-only write rule stay as they are. Deselecting a question still
only changes the view.

## Saved decisions and guards

`find_decisions` was asked four questions on the project store: whether capture should
record a client turn ID, a typed speaker role and the turn or question a reply answers;
whether a repeated `handoff` or `clarify_proposal` retry should return the existing
result instead of a conflict; automatic transcript capture of conversation turns; and
how an open question should be marked answered, declined or abandoned and whether a
reworded question keeps its identity. Each returned `matching: 0` and no candidate; the
semantic leads were unrelated decisions (an audio-tour caption rule, a dispatch
manifest, a deferred gateway proof, a restore switch, an archive-copy rule). No saved
notebook decision governs this change.

The guard it stays inside is contract text, not a notebook decision: the 2026-10-09
authorization in [008](../../../specs/008-scoped-durable-memory/spec.md) "allows
**explicit caller-written task records**" and says "No automatic transcript capture,
model certification, training, background worker or implicit root admission." The same
spec says "An informal capture carries no authority to change a project decision." This
change keeps every capture caller-written and makes no role a certification. Automatic
host capture is out of scope and would need an owner decision against that text.

The [indirect change impact contract](../../../specs/003-agent-retrieval-context/contracts/indirect-change-impact.md)
says "On a revision conflict or interrupted acknowledgement, reopen before retrying."
That sentence is amended so an identical retry is acknowledged.

## Baseline

The baseline is [Code and notebook review on one owner — 2026-12-03](../../../docs/validation.md#code-and-notebook-review-on-one-owner--2026-12-03):
a fresh ChatGPT desktop chat recovered a handoff's decision, original and open question
with one `render`, and the local checks covered atomic handoff rollback and notebook
readback. The most recent gates are in
[A saved rule stays attached to moved code — 2026-12-04](../../../docs/validation.md#a-saved-rule-stays-attached-to-moved-code--2026-12-04)
(all eight `GATE` lines `exit=0` at `6c4d2d5`). The behavior this change keeps is
specified in `openspec/specs/task-notebook` and `openspec/specs/decision-recall` and
shown by `capture_replays_without_duplication_and_corrections_preserve_separate_accounts`,
`handoff_commits_original_decision_and_question_as_one_revision` and
`proposal_scope_survives_new_wording_but_not_a_replaced_decision`.

## Upstream patterns

Each was reopened at its pinned commit for this proposal.

- **Turn identity, role and parent.** a2aproject/A2A `34a8c6aa1697`,
  `specification/a2a.proto` `enum Role` (`ROLE_UNSPECIFIED = 0`) and `message Message`
  (`message_id` "created by the message creator", `reference_task_ids`);
  `docs/specification.md` line 472 ("Agents may utilize the messageId to detect
  duplicate messages"). Normative text only; there is no test. ag-ui-protocol/ag-ui
  `54e41f736aa7`, `sdks/typescript/packages/core/src/__tests__/events-role-defaults.test.ts`
  test "leaves an absent TextMessageStartEvent role absent": the validator leaves a
  missing role undefined. Differences: Foundry's turn ID is optional and scoped to one
  notebook; the parent must already be saved in that notebook; a missing role is never
  given a meaning (ag-ui's prose reads it as assistant).
- **Answered, declined, abandoned; unknown targets refused.** ag-ui (same commit),
  `packages/core/src/__tests__/interrupts.test.ts` ("accepts cancelled entry without
  payload", "rejects unknown status value") and `packages/client/src/interrupts/index.ts`
  `buildResumeArray` (refuses responses to unknown interrupt IDs). langchain-ai/langgraph
  `3e3dbd42c532`, `libs/langgraph/tests/test_strict_resume.py`
  `test_unknown_id_is_refused_before_anything_is_written` and
  `test_an_answered_id_is_refused`. Differences: no run is paused or resumed; the answer
  is an attributed notebook entry; ag-ui's single `cancelled` is split into `declined`
  (the person asked chose not to answer) and `abandoned` (the question was dropped).
- **Identical retry returns the first receipt.** imlrz/Jetriever `13efd943d48b`,
  `app/store.py` `add` (equal payload hash returns without writing, different payload
  raises `ConflictingRequestError`), tests `tests/test_api.py`
  `test_add_is_synchronous_idempotent_and_immediately_searchable` and
  `test_conflicting_request_id_is_rejected`. Difference: Foundry has no request ID; the
  content-derived entry IDs it already assigns serve as the key.
- **One identity for a reworded question.** luoyu100/PoS `6818cfa6434d`,
  `belief/trappingDetection.py` `StableGapIdentityTracker.reconcile` keeps an identity
  only on a unique match. Code only; no test aimed at the rule. Difference: Foundry
  never matches wording itself; the caller names the earlier question in `supersedes`.

## Cost

Built and checked with no paid model run: focused Rust tests, the local gates and one
replay through a real client on a disposable store. No provider call is needed.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `task-notebook`: capture gains turn identity, role and an answered entry; entries gain
  `role`, `answers` and `closes`; question state and one identity for a reworded
  question; identical handoff retries return `existing`; finishing review skips closed
  questions.
- `decision-recall`: decision citations report a saved role; an identical
  `clarify_proposal` retry returns `existing`.

## Impact

- Code: `src/task_context.rs` (`Command::Capture`, `Handoff`, `Entry`, `Task::edit`,
  `Task::valid`, `Engine::task_mutate`, render, inspect, peek, search and review rows),
  `src/task_context/capture.rs` (`Entry::capture_id`, `Engine::capture_original`),
  `src/task_context/connections.rs` (`citation`),
  `src/task_context/connections/impact.rs` (`Task::answer_proposal`),
  `src/mcp/task_context.schema.json`.
- Store: no new table. Notebooks written with the new fields cannot be read by an older
  binary, because entries refuse unknown fields; installing on the everyday store is
  one-way for notebooks written afterwards.
- Documents: spec 008 "Capturing sources for a feature question", the indirect change
  impact contract's retry sentence, and a receipt in `docs/validation.md`.
