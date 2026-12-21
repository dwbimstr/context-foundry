# Design: record-decision-outcomes

## Context

See proposal.md for the motivation. The pieces this change builds on already exist in `src/task_context.rs`:

- A notebook (`Task`) stores each entry as a `StoredEntry`: the immutable `Entry`, its digests, its view and, since 2026-12-04, `link_state`, one record per source link holding an `Anchor` (span length, span SHA-256, first 48 bytes) and up to eight attributed `Confirmation`s. All of these decode with `deny_unknown_fields`.
- `store::verified_link_span` checks a handle the way a new citation is checked; `locate_anchor` finds anchored bytes again after the file changed (`moved`, `repeated`, `changed`, `unchecked`).
- `reconfirm_link` is the model for an explicit, attributed, revision-bound write that is stored beside an entry and never changes it, with `outcome: "existing"` for a no-op.
- `Engine::governing_entries` (`src/task_context/governance.rs`) builds each `gov:` row; `Engine::find_decisions` (`src/task_context/connections.rs`) builds candidates and already decodes the candidate's notebook to mark `directly_cited_originals`.

## Goals / Non-Goals

**Goals:**

- One write operation and one derived read field, reusing the link anchor and the two existing read paths.
- A reader can tell four things apart without opening prose: no outcome recorded; measured `passed` or `failed` at bytes that are still current; `inconclusive` (`not_run`); and `needs_review` because the checked code changed.

**Non-Goals:**

- Running a check, verifying a digest, or fetching an executor's output.
- Recording delivery to a host (the gateway stays deferred) or inferring that a host applied anything.
- Showing outcomes in `render`, `review`, `advise`, `review_brief`, `handoff` or the live host view. Those stay byte-identical; each can be added later on its own evidence.
  `diff_impact` was listed here, but its rows shared the `gov:` scan and showed outcomes from the start, judged against the index. After the [scoped formatter case](../../../docs/validation.md#the-scoped-formatter-case--2026-12-20) the owner chose on 2026-12-20 to judge them by the working bytes ([requirement](../decision-to-verified-edit/specs/rule-code-links/spec.md)).
- Ranking, scoring or withholding rules by outcome, or a "best result" winner.
- The two-contrast-example edit handoff and its model comparison (a later slice with a model run).

## Decisions

**1. Store records on the stored entry, beside `link_state`.** Add `outcomes: Vec<OutcomeRecord>` to `StoredEntry`, omitted when empty. A record holds `handle`, `anchor`, `check`, `result`, `output_sha256` (optional), `author` and `revision`.
Alternatives: a new entry kind would make outcomes free-text claims that render in every view, count toward the 128-entry cap and could not point at a rule (`relies_on` is accepted only on requirements and constraints). A notebook-level list like `source_citations` works but needs an `entry_id` join on every read and its own supersession rule. A new redb table is a new table for data that is always read with its entry. `cite_source` has no result, check or code-revision field.

**2. Anchor the checked handle exactly as a link.** The handle must pass `verified_link_span`; `Anchor::of` of the checked span is stored with it. The checked handle may differ from the rule's own links: the check often exercises a caller (for example the archive reader) of the guarded line the rule cites.

**3. Derive the state at read time.** For the latest record: if the indexed file still has the hash the handle names, `state` is `passed`, `failed`, or `inconclusive` for `not_run`; otherwise `needs_review`, plus `bytes` from the same lookup `located_links` uses (`missing` when the file left the index). A span that moved intact still reads `needs_review`: the surrounding code changed and the check's result may differ, which is the conservative direction graphify's `_is_stale` also takes. Nothing is stored as a status string, so no reindex hook is needed.
Alternative: compare only the span's bytes, so a moved-intact span stays measured. Rejected for the first slice because it would call a result current after edits elsewhere in the same file.

**4. Show the latest record, not the best.** Upstream fork-and-flush picks the best valid score; here a newer check at newer bytes is what a reader needs, and earlier records stay in `inspect` and `export`. Eight per entry, oldest dropped, as confirmations are: the rule and its citation do not depend on the dropped history.

**5. Name the read field `check_outcome`.** Write replies already use `outcome` (`committed`, `existing`). `basis: "caller_report"` sits on every `check_outcome` so a reader never takes it for Foundry's verification.

**6. Annotate, never withhold.** A failed outcome is information for the person reading the rule, not a reason to hide the rule; withholding already has one meaning (the rule's link is not fresh). Owner confirmation is requested (proposal, item 3).

**7. Any attributed caller may record.** Unlike `reconfirm_link`, which changes where a rule applies and is reserved for the operator, an outcome is a report of something that happened. The server instruction line for `task_context` adds one sentence: record an outcome only for a check that ran (or failed to run) and pass its output digest; never record from your own account of the edit. Owner confirmation is requested (proposal, item 4).

**8. Read cost.** `find_decisions` returns at most two candidates and a read at most 16 `gov:` rows. Each derivation is one indexed-file hash comparison, plus at most one anchor search per file reusing the read's `LinkSources` cache. The added row bytes count against the existing `gov:` bounds.

**9. The stored shape can land before the operation (slice 10a).** Decoding,
validation and the `inspect` and `export` listing depend only on Decision 1's record.
They can ship in the store-format batch with no `record_outcome` operation, no schema
branch and no change to any reply for a notebook without records. The test for that
slice writes a stored record by hand, as the damaged-record tests already do. Once
10a is installed, the seven fields of Decision 1 are a stored format: adding a field
later needs the same care as any one-way step.

**As built, 2026-12-07 (slice 10a).** `OutcomeRecord` sits on `StoredEntry` in
`src/task_context.rs`; `Task::outcomes_valid` runs with the other notebook checks, so a
malformed record fails every read with `corrupt_store`. A record's `revision` must be
greater than the one before it and at most the notebook's, because each recorded
outcome will consume one revision. `inspect` adds `outcomes` only to an entry that has
records, and `export` shows the stored field. `render`, `find_decisions` and every
other reply are unchanged.

## Risks / Trade-offs

- [One-way store format: an older binary rejects a notebook holding an outcome] → Copy the store while no process holds it before installing on the everyday owner, as the 2026-12-04 rollout did; rollback restores both store and binary.
- [A caller reports a false `passed`] → Every read says `caller_report`; `passed`/`failed` need a digest a reviewer can compare with the retained executor log; the record names its author.
- [`needs_review` after an unrelated edit to the same file] → Accepted over-flagging; the fix is a new record after re-running the check.
- [Agents read `passed` as permission to skip review] → The state is an annotation; `review` keeps `verified: false`; instructions name the label.
- [Larger `gov:` rows push a tight read to `budget_too_small`] → Only rules with a record grow; the existing repack-once rule applies.

## Migration Plan

No migration: existing notebooks have no `outcomes` field and read unchanged. Install on the replay store first, then on the everyday owner only after the owner accepts the one-way format, with a store copy taken beforehand.

## Open Questions

None that change the specs. The owner choices in the proposal (select the slice, accept the format, annotate only, any attributed caller) are decisions to confirm before building, not deferred unknowns.
