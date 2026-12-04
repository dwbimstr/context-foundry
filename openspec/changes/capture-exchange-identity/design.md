# Design

## Context

See proposal.md (Why). Everything this change needs already lives in the notebook
record and one write path:

- `Entry` (`src/task_context.rs`) is the stored, attributed item. It uses
  `deny_unknown_fields`. Optional fields added after launch (`assertions`, `relies_on`)
  use `serde(default)` and `skip_serializing_if`, so records written without them
  serialize to the same bytes as before.
- A capture's ID is `Entry::capture_id` (`src/task_context/capture.rs`), a digest of
  `(provenance, author, text, supersedes, source_links)`. `Entry::is_captured_source`
  recomputes it from the stored entry, so the formula must stay stable for old entries.
- Handoff entry IDs are `handoff-` plus a digest of the serialized decision or question
  `Entry` (`Handoff::entry`); its original is a capture.
- `Engine::task_mutate` handles all writes. It already returns `outcome: existing` for an
  identical capture before the revision check, and for an identical `create` or
  `propose_change`. Handoff and `clarify_proposal` go straight to the revision check.
- Questions have no state. `Task::edit` tells a caller to answer by adding a decision and
  deselecting the question; the finishing review lists selected, unsuperseded questions.

## Goals / Non-Goals

**Goals:**
- Turn identity, typed role and an answered entry on the existing `capture` and entry
  shape, with old IDs byte-stable.
- One rule for question state, derived on read from current entries.
- Identical retries of `handoff` and `clarify_proposal` acknowledged without a write.

**Non-Goals:**
- Automatic capture from any host (hook, transcript reader). Contract text in spec 008
  excludes it; it needs an owner decision.
- Detecting a reworded question by wording. The caller names the earlier wording in
  `supersedes`; Foundry does not merge entries on its own.
- A per-source "last committed turn" cursor or a coverage readback. Gap audit item,
  later slice.
- Answering a saved change proposal from a notebook entry. `clarify_proposal` already
  binds each answer to its own proposal record, so equal answers to two proposals are
  already two records.
- Making a role a certification. `operator` is what the caller says; nothing is verified.
- Surfacing hidden open questions in the finishing review (m0275's larger rule). It
  would change what existing notebooks report at finishing; left for a separate choice.

## Decisions

**D1. Four optional fields on `Entry`; no new table or record.** `turn_id: Option<String>`,
`role: Option<Role>`, `answers: Option<String>`, `closes: Option<Closure>`, each with
`serde(default, skip_serializing_if = "Option::is_none")`. `Role` is `operator`,
`assistant`, `tool`; `Closure` is `declined`, `abandoned`. Putting them on `Entry`
rather than only on `capture` lets `apply`, `capture` and `handoff` share validation and
readback, and lets a handoff decision carry a role. Alternative considered: a separate
"exchange" record keyed by turn. Rejected: it duplicates the attributed original that a
capture already is, and adds a table.

**D2. Capture identity extends only when a new field is present.** `capture_id` keeps
the five-element tuple when `turn_id`, `role`, `answers` and `closes` are all absent,
and digests a nine-element tuple otherwise. Old capture IDs recompute unchanged, so
`is_captured_source` keeps working on old records. Handoff IDs stay stable because
absent fields are skipped in serialization. Alternative: always the long tuple, with a
migration. Rejected: it would rewrite IDs that decisions and source reviews cite.

**D3. Turn ID conflict check in `task_mutate`, beside the existing capture replay.**
After the exact-ID replay returns `existing`, a capture whose `turn_id` matches a
current captured original with a different ID fails with `conflict`, unless the new
capture `supersedes` that original. Scope is one notebook. Alternative: make `turn_id`
alone the capture ID. Rejected: the same host message may be captured under two
sources, and existing receipts rely on content identity.

**D4. Question state is derived on read, not stored.** For each question, follow its
supersession chain to the current wording; the root's entry ID is `question_id`. The
state comes from current (unsuperseded) entries whose `answers` resolves into that chain:
a decision gives `answered`, a non-decision with `closes` gives `declined` or
`abandoned`, otherwise `open`. `Task::valid` enforces at most one current closing entry
per question, which makes "close twice" a refusal and "supersede the closer" the only
correction path. Because state is derived, a restored checkpoint (view only) cannot
reopen or close a question, matching the existing rule that restore never undoes a
correction. Alternative: a stored state field updated by a new `close_question` edit.
Rejected: a second source of truth that checkpoints and supersession would have to
keep in step.

**D5. Handoff retry reuses the content-derived IDs.** Before the title and revision
check, compute the decision, question and original entries the handoff would add. If
the notebook exists, the title matches and every one of them is already present with an
identical stored `Entry`, return `outcome: existing` with their IDs, the current
revision and `historical` for the decision. If only some are present, keep today's
`conflict`. This mirrors the capture replay path and Jetriever's payload-hash check.

**D6. `clarify_proposal` retry compares with the latest saved answer.** When the
revision is stale and the request's `ProposalAnswer` equals the last element of the
proposal's saved answers, return `outcome: existing` and the current revision. Only the
latest answer is compared: proposal revisions come from the store-wide counter, so an
answer cannot be matched to the revision it was sent against without storing that
revision. Alternative: store `expected_revision` on each saved answer and match it
exactly. Deferred: it adds a stored field for a case (retrying an older answer after a
newer one) that a client resolves by reading `proposal_impact`.

**D7. Role appears in readbacks only when saved.** `render`, `inspect`, `peek`, `search`
rows, review advice and the shared `citation` builder in `connections.rs` add `role`
when it is `Some`. Absent role adds no key, so existing replies keep their size and the
reader sees no invented value. Alternative: always emit `role: null`. Rejected: it grows
every bounded reply and its byte receipts for no information.

**D8. MCP schema.** `src/mcp/task_context.schema.json` gains the new properties on
`capture`, `handoff` and the entry shape, with short descriptions. The tuned tool
description is not rewritten; one sentence on `answers` replaces the "deselect the
question" hint in `Task::edit`.

## Risks / Trade-offs

- [An older binary refuses notebooks that carry the new fields, because `Entry` denies
  unknown fields] → Same one-way property the 2026-12-04 rule-link receipt recorded.
  State it in the receipt and do not install on the everyday store without the owner.
- [A caller can still label an assistant's words `operator`] → Role is reported as the
  caller's statement and certifies nothing, as `author` already is. The value is that an
  honest client can now say who spoke.
- [Superseding an answering decision without naming the question reopens it] →
  Intentional and visible in `render`; the alternative (silent inheritance) hides which
  decision answered.
- [`closes` and `answers` on captures enlarge the capture identity tuple] → Only when
  present (D2); a focused test pins an old ID.
- [MCP schema grows] → Descriptions kept to one line each; existing catalog-size tests
  run in the gates.

## Migration Plan

No data migration. Old notebooks read unchanged: absent fields deserialize to `None`,
old IDs recompute, every old question reads as `open` unless already superseded. Rollback
before any new-field write is a binary swap; after one, the older binary refuses those
notebooks (see Risks), so roll forward or export first.
