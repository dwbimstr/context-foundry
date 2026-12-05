# Design

## Context

See proposal.md for the motivation. The question to answer is "After this decision changed, what can I do now, what still needs my approval, and why?", asked in an ordinary project chat or by a CLI or Warp worker. The pieces this change builds on already exist:

- `src/task_context/connections/source_review/change_brief.rs`: `Task::change_brief` scans every notebook in one read snapshot (1 MiB budget), keeps claims that cite the notebook or rely on a decision that does, and builds each claim's `supports`, `dependency` and `status`. `retired_rule` builds the `history` of a superseded decision; `SourceCitation::brief_support` adds `previous_original`. The reply is all-or-nothing: two size checks (8,192 bytes during the reader-view scan, 4,096 bytes on the final brief) both return `complete:false` with no features and point to workspace `source_review`.
- `src/task_context/connections/source_review.rs`: `SourceCitation` stores each citation's lineage (`origin_task_id`, `root_entry_id`). `decision_supports` resolves one `relies_on` reference into `current`, `decision_source_changed` or `decision_changed` plus the decision's inherited citations. `Engine::source_review` pages with a cursor `{task_revision}.{source_revision}.{digest}/{position}` and refuses a cursor from another snapshot with a conflict.
- `src/memory/archive.rs`: an archive approval names one exact memory revision. `status` says `approved` only when the approval's revision equals the copy's revision and always echoes the stored approval. `take_approved_copy` refuses any other revision. `archive_copy` (src/task_context.rs) stores the copy and its approval as `archived-copy-<rev>`, readable with `peek`. An update keeps the earlier approval; only creating or removing the ID clears it.
- `src/cli.rs` `shared_read`: a CLI or Warp worker beside the running owner may send `task_context` `change_brief`, but not `source_review` and no `memory` operation.

### The acceptance case (read-only, everyday owner, source revision 750)

- The editorial originals notebook links three features: Cleanup (`archive-approval-per-revision`, decision), Handoff (`handoff-approved-revision`, requirement relying on Cleanup's decision) and the retained-copy readback requirement (relying on a decision in `correcting-a-copied-decision`, sharing only an unchanged meeting capture). All three claims are `current` because the spec correction was already re-cited.
- The reader brief is refused (about 260 bytes, "linked evidence exceeds 4096 bytes"). Following its `next` costs two `source_review` pages and 16,838 bytes, starting with an unrelated `wording_only` claim. Offline reconstruction puts the full brief near 4,393 bytes; about 470 of them re-quote Cleanup's decision inside Handoff's dependency. These figures are estimates until measured on a store copy.
- The Handoff question `approval-after-further-edit` is deselected (`render` does not list it), so the brief does not show it as open. No stored link says which entry answered it; that is out of scope here.

## Goals / Non-Goals

**Goals:**

- One `change_brief` request answers the question for one notebook: per feature an action, its reasons, the attributed quote and revision, and which supports still stand; optionally, for one named copy, the archive guard's own facts.
- Every page fits the existing 4,096-byte reader limit and names what it did not deliver. A continuation is scoped to the notebook, its linked features, the view options and the source revision.
- Everything is computed on read from records already saved. No new operation, table, store format, worker or flag. Rollback is installing the earlier binary.
- CLI, shared-owner CLI and MCP receive the same JSON, because `change_brief` is already on every route.

**Non-Goals:**

- Changing the archive guard, approval rules, `archive_copy`, `source_review`, `decision_uses`, `find_decisions` or `review_brief`.
- Any archive verdict that joins a copy to a decision. No stored record links a memory copy to a decision, so the brief infers no permission; a combined verdict needs an explicit copy-to-decision link first (owner gate Q5, outside this change).
- Inferring the copy from wording, or recording outcomes (the separate record-decision-outcomes proposal).
- Walking past one `relies_on` edge.
- `relies_on_status` in `render`, `disagreements` and conflict leads on save: split into [render-dependency-status](../render-dependency-status/design.md).

## Decisions

Owner gates are listed once, in [tasks.md](tasks.md#owner-gates); a decision below that waits on one names it.

**1. Extend `change_brief`; add no operation.** The request gains two optional fields, `after_id` and `memory_id`. A new `action_brief` operation was simulated at +498 catalog bytes against +194 to +250 for this extension, and would duplicate the brief's scan. `source_review` stays the general workspace question tool; the brief no longer sends readers there for an oversized notebook.

**2. Two passes over one snapshot: classify, then pack features (Q1).** The per-feature body of today's loop becomes `Task::brief_feature(tx, task, reader_view, include_code, originals, on_page, control) -> FResult<Option<Value>>`; it appends passages to `originals` only through `passage_id`, so the page's passage list can be rolled back by truncation. Pass 1 runs it with a scratch list for every notebook inside the 1 MiB scan budget and keeps, per linked feature, `{task_id, title, revision, action, reasons}`. Features are ordered by action (`needs_decision`, then `needs_person`, then `stands`), then task_id. Pass 2 skips the cursor's offset, then adds features in that order: build, apply the reader compaction to a clone, measure the whole page, and keep the feature only if the page stays within 4,096 bytes; otherwise truncate `originals` back and stop.
- *Empty page:* the header (`task_id`, `complete`, `reason`, `next_after_id`), a full `omitted` list (eight rows plus `omitted_count`), and on page 1 the notebook's own decisions and questions. If those questions alone leave room for no feature, they are cut with `notebook_questions_complete:false` and a count. The fixed `copy` reservation is not part of it: a first feature that fits an empty later page but not page 1 beside the reservation starts page 2 whole, and page 1 then carries only the header, `copy`, `omitted` and the notebook's rows. The reservation is fixed, so this boundary is the same in every copy state.
- *Oversized feature:* one that does not fit an empty page is first delivered with its claims only (`claims_only`, count of decisions and questions left out), so its claims and quotes still arrive. Only if the claims alone do not fit is it listed in `omitted` with `oversized:true` and its reasons; the reader is told to `render` its notebook, and no page of that brief is `complete`.
- *Progress:* every non-final page delivers at least one feature or one `oversized` row, so a cursor always advances; the one exception is a first page that leaves its first feature to page 2 beside the copy reservation, whose cursor names feature 0. A cursor always names a later page.
- The 8,192-byte intermediate check goes away; the 1 MiB scan budget stays, with its own reason.

*Alternatives:* keep the brief all-or-nothing and only shrink it (the live case would fit by about 170 bytes and fail on the next edit); raise the limit (the milestone rejects a larger global budget); page by claims (a feature's claims and questions belong together and the reader would join halves).

**3. A continuation scoped to the notebook's evidence (Q3).** Recommended: `next_after_id` is `{source_revision}.{digest(notebook, notebook revision, linked (task_id, revision) pairs, reader_view, include_code, memory_id, copy and approval revisions)}/{offset}`, recomputed by pass 1 on each request. A write to the notebook or a linked feature, a reindex, or a change to the named copy refuses the cursor with a conflict that says to restart `change_brief`; a write to an unlinked notebook does not. The store-wide `task_revision` counter (source_review.rs) moves on any capture by any chat or agent, so a strict cursor would turn unrelated writes into restarts and endanger "one follow-up". Task 8.6 counts restarts against the call budget. Because the ordering is recomputed in the same snapshot, an offset is exact. `include_sha256` and `if_sha256` keep their meaning for a single complete page; an incomplete page never answers `unchanged`.
*Alternatives:* strict global task and source counters, copied from `source_review` (simplest; the Q3 alternative); `source_review`'s `task:entry` position (the brief is not ordered by task_id).

**4. Each feature carries `action` and `reasons`, derived from statuses already computed (Q2).** `needs_decision` when any claim is `needs_review` (a support changed, a code link is not fresh, or its dependency is `decision_changed` or `decision_source_changed`); `needs_person` when no claim needs review but the feature lists a selected open question; `stands` otherwise. Every action has one to four `{entry_id, why}` reasons:
- `needs_decision`: `support_changed`, `link_not_fresh`, `decision_changed`, `decision_source_changed`;
- `needs_person`: `open_question`;
- `stands`: `support_revised_and_recited`, with the `original` and `previous_original` passage indices, when a direct support carries `previous_original` (the correction was re-cited); else `supports_current`.

This is how the live case names what changed: Cleanup's decision was re-cited from the corrected spec, so it stands with the passage pair. `previous_original` is set only on direct supports (`compact_support` never sets it on inherited ones), so Handoff reports `supports_current`, and its dependency refers to Cleanup's claim on the same page: "relies on Cleanup, current". Task 1.4 checks `previous_original` before group 4 relies on it. The precedence follows Perdura's rule that a needed person is shown before ordinary progress, and DC-Bench's finding that a brief can hold every fact and still lead to the wrong action. It is a label, never a clearance.

**5. Surviving support, as first proposed.** A `needs_review` claim adds `surviving_support:{current:N, separate_capture_lineage:B}` from lineage pairs `decision_supports` returns internally (its evidence JSON is unchanged). `current` counts direct and inherited supports. In the editorial fixture after an uncited spec correction, Handoff counts 2 (its meeting and the closure it inherits through Cleanup) and Cleanup counts 1 (the closure). A superseded decision passes on no inherited support (`decision_supports` returns none for `decision_changed`), so on the retired path Handoff counts 1. The field keeps a contradictory-source case open: the claim stays `needs_review`.

**6. Do not quote a decision twice on a page.** When a claim's relied-on decision is an earlier claim on the same page, its dependency carries `claim:[feature_index, claim_index]` instead of an `original` passage. A decision on another page or in a later feature is still quoted. `passage_id` also keeps `quote_complete` and `original_bytes`, so a dependency cut at 512 bytes stays visibly cut.

**7. Optional `memory_id`: the guard's own facts, nothing more (Q4).** `archive.rs` gains `pub(crate) fn archive_state(tx, workspace_id, id) -> FResult<Option<Value>>` built from `live_copy`, `approval_for` and `status`; `memory_archive_status` calls it unchanged in behavior. The brief reads it in its own snapshot and adds `copy:{id, revision, status, approval}` to page 1, or `{id, status:"not_live"}`. There is no `action`, no `blocking` and no permission label: nothing links the copy to the notebook, and a caller naming a notebook is a guess, not a dependency. The operator reads the copy's facts beside each feature's action; the archive itself is a separate `archive_copy` that `take_approved_copy` checks at write time. Page 1 reserves a fixed `COPY_RESERVE` (355 bytes: the `,"copy":` key and the largest serialized `copy`, 347 bytes, with the reviewer cut to 64 bytes and marked when cut; the approval's provenance is left out, and the read-only `memory archive_status` returns the full receipt) whatever the copy's state, so page boundaries are identical across `not_live`, `approved` and `edited`, as the DC-Bench pair needs (one varied fact, fixed request). The copy and approval revisions enter the cursor digest, so a copy edit between pages restarts the brief.
*Alternatives:* leave the copy to a separate `memory archive_status` read (three reads after locating when the brief pages, and the shared-owner CLI admits no memory operation; the Q4 alternative, which then adds it to the allow-list); a combined verdict (Q5; needs a stored copy-to-decision link first).

**8. Route readers to it.** The `task_context` tool description, `src/bootstrap.rs` instructions and AGENTS.md say: find the notebook with `find_decisions` in the operator's words (its `more_matches` names it); add `memory_id` when the operator names a copy (find it with `memory search`); report each feature's action, reasons, quote, revision and surviving support, and the copy's guard facts as facts; answer from a complete brief; on `complete:false` with `next_after_id` send the same request once with `after_id` and name what `omitted` still lists, otherwise follow `next` (render a `claims_only` or `oversized` feature; on the scan budget, use `source_review`). The sentence sending a superseded dependency to `source_review` is removed. `originals_in` (an empty feature brief naming the notebook holding its originals) is not built; it becomes owner gate Q7 only if the fresh-chat trial opens the wrong notebook.

## Expected answer for the live case (estimate)

Page 1 (about 3.6 KB): Cleanup and Handoff, both `stands`. Cleanup quotes its decision, revision 83, "Keep the reviewer’s edited copy when the original folder goes away. Archiving requires the reviewer’s approval for that exact revision. Require fresh reviewer approval after an edit.", with reason `support_revised_and_recited` if its re-cited spec support carries `previous_original` (unverified live; task 8.3). Handoff quotes its own requirement, revision 120, "Preserve the reviewer’s independently edited copy. Archive only the revision the reviewer approved. After any edit obtain approval again.", with reason `supports_current` and its dependency pointing at Cleanup's claim. `omitted` names the retained-copy feature as `stands`. With `memory_id` for the reviewer's copy at revision 7 and no approval, `copy.status` is `approval_required` with no approval. Page 2 (about 2.1 KB): the retained-copy requirement, `stands`, relying on `correcting-a-copied-decision` and citing no passage of the changed spec. After a further disposable spec correction without re-citation: Cleanup and Handoff become `needs_decision` with surviving support, and the retained copy stays `stands`.

## Risks / Trade-offs

- [Page sizes are estimates] → Measure on a store copy before claiming "one brief plus one follow-up"; a further correction adds about 350 bytes and may move Handoff to page 2, which stays correct. Measured on the everyday-store copy (2026-12-04): after a further correction without re-citing, the plain page 1 is 4,021 bytes with Cleanup and Handoff (2 pages), so with `memory_id` Handoff no longer fits beside the 355-byte reservation and the brief takes 3 pages (3,149 / 3,677 / 2,518 bytes), one follow-up more than the budget. The 8.6 runs use the approved and edited states, which keep 2 pages; trimming page-1 features in that state is an open choice, not part of the compact copy. Closed 2026-12-05 without trimming: the copy rides on the first page with the reservation to spare and earlier pages say `copy_follows` (20 bytes), so the corrected state with the reviewer's copy takes 2 pages (4,041 / 2,612 bytes of JSON) with features identical to the plain brief; `live`, `approved` and `edited` are byte-identical to before.
- [Restarts on a busy owner] → The recommended cursor ignores unlinked notebooks; 8.6 counts any restart against the budget.
- [Copy facts read as permission] → The copy carries no action; routing text says the guard decides at write; "A request to check eligibility grants no approval" stays in the memory tool.
- [The reader still joins copy and feature] → Deliberate until a stored copy-to-decision link exists (Q5); the paired fresh-chat runs in 8.6 measure whether readers join them correctly.
- [Digests and order move once] → Briefs with `needs_review` claims, an in-page dependency or a new action order get one refreshed digest.
- [Two passes cost twice the per-feature work] → Bounded by the 1 MiB scan and the page size.
- [`separate_capture_lineage` read as independent confirmation] → The field name and contract say capture lineage only; the claim stays `needs_review`.
- [The chat may not find the copy or the notebook] → Routing text; only the fresh-chat trial proves it, and a wrong notebook raises Q7.

## Migration Plan

No stored data changes. Install the new binary; rolling back is installing the earlier one, with no store restore. The contract text in `specs/003-agent-retrieval-context/contracts/shared-source-review.md`, `openspec/specs/source-review/spec.md` (on archive) and the reader notes in `docs/experimental-context.md` are updated with the code. The serialized `task_context` catalog entry stays under the settled 20,000-byte cap (about 15,250 bytes).

## Open Questions

Owner gates Q1-Q7 are listed once, with recommendations, in [tasks.md](tasks.md#owner-gates).
