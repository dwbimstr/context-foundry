# Design

## Context

See proposal.md for the motivation. The pieces this change builds on already exist:

- `src/task_context/connections/source_review.rs`: `SourceCitation` stores each citation's lineage as `origin_task_id` plus `root_entry_id` (the first capture of an explicit correction chain, `Task::capture_root`). `describe_cited_originals` already compares those pairs for `decision_uses` (`same_capture_lineage_as_decision`, type `CaptureLineages`). `decision_supports` resolves one `relies_on` reference at read time into `current`, `decision_source_changed` or `decision_changed` plus the decision's inherited citations.
- `src/task_context/connections/source_review/change_brief.rs`: `Task::change_brief` builds each claim's `supports` and `status`, and `retired_rule` builds the `history` for a superseded decision. The brief is all-or-nothing at 4,096 bytes.
- `src/task_context.rs`: `render_view` builds the one view that `render`, `export_host`, the composed task view and the live host (`src/task_host/live.rs`, which strips only link detail) all carry. Assertions are already exact `{key, relation, value}` records on entries. `Engine::task_mutate` builds the write reply after commit.
- `src/task_context/connections.rs`: `Suggestions::workspace` is the `find_decisions` word-stem matcher with its admission rule (`DecisionDiscovery::admits`).

## Goals / Non-Goals

**Goals:**

- Every new field is derived on read (or right after a write) from records already saved. No stored format change, so an older binary still opens a store written by this one.
- Reuse the existing lineage key, dependency resolution, view builder and decision matcher; each new field has one computation.

**Non-Goals:**

- Walking past one `relies_on` edge, or letting recommendations, observations or work receipts rely on a decision. The enforcing code refuses both today; changing that needs an owner decision.
- Comparing assertions across notebooks, refusing a conflicting write, or superseding anything automatically.
- Changing `review`, `advise`, `find_decisions`, `decision_uses` or `peek` replies, including retired wording leading to its successor (m0029) and `superseded_by` on `peek` (m0145).
- Semantic (model-ranked) leads on save, or any claim of measured benefit.

## Decisions

**1. Surviving support is computed next to the supports it summarizes.** While `change_brief` and `source_review` build a claim's supports, they also collect each support's lineage pair: from the stored citation for direct supports, and from the decision's stored citations for inherited ones. `decision_supports` returns the pair beside each inherited evidence value internally; it is not added to the evidence JSON, so existing rows are byte-identical. For a `needs_review` claim the reply adds `"surviving_support":{"current":N,"separate_capture_lineage":B}`, where B is true when some current support's pair is absent from the set of changed supports' pairs. About 60 bytes per `needs_review` claim, nothing on current claims.
*Alternatives:* reuse `decision_uses`' single `current_support` (it answers a different question, compares only against the decision's citations, and is refused for a superseded decision); label the whole claim "still supported" (contradicts the contract rule that every changed source still needs review).

**2. One dependency status, read in three places.** Factor the status-only part of `decision_supports` into a small function that decodes the owner notebook and returns the status. `decision_supports`, and through it `source_review`, `change_brief` and `review_brief`, keep calling it unchanged; `render_view` calls it for each entry with `relies_on`, decoding each referenced notebook at most once per read. The value goes beside the existing `declared_relies_on`. It is part of the view, so `export_host` and the live host carry it exactly as they already carry a link's `status`, and the host-task-views rule that a live view matches an export still holds.
*Alternatives:* add it only to the displayed `render` (the live host and packets would then hide it from the agent that most needs it); store a flag on write (goes stale the moment the decision changes, which is the failure this fixes); a transitive Tether-style walk (no chain deeper than one hop can be recorded).

**3. Disagreements are a pass over the entries already in the view.** `render_view` groups the shown entries' assertions by key and emits one `disagreements` row per key where some pair cannot both hold: two `equals` with different values, or `equals` and `not_equals` of the same value. Each side lists entry ID, kind, author, relation and value; the entry text is already in `entries`. The field is omitted when empty, so notebooks without a clash keep their view digest. Render's refuse-rather-than-shorten budget is unchanged. The kind tells the reader which side is a recorded requirement, constraint or decision and which is an observation or hypothesis.
*Alternatives:* refuse the second write, as DeepSeek-Reasonix does (contradicts "Conflicting claims otherwise coexist" in spec 008 without an owner decision); compare across notebooks (needs an owner choice on scan bounds); detect contradictions in prose (wording never creates an edge).

**4. Leads on save reuse the lookup a writer would otherwise call.** Same-key leads come from the in-memory notebook in the write path. Wording leads come from `Suggestions::workspace` run on a read snapshot taken after the commit, with the new decision's text (cut to the lookup's 4,096-byte question limit) as the question, keeping only current decisions other than those added by this write, and never the semantic worker. Leads are gathered in edit order, same-key first, capped at two in total, each with `for_entry_id` and a quote of at most 256 bytes. A failure or cancellation after commit returns `possible_conflicts: null` and `conflict_check: "not_run"`, never an error, because the write already committed. A decision that names `supersedes` is a declared correction and gets no field.
*Alternatives:* tell hosts to call `find_decisions` after each save (relies on every host following instructions, which is the gap); compute inside the write transaction (the matcher reads through a read transaction, and a write should not hold its lock for a workspace scan); Graphiti's model-chosen invalidation (Foundry's supersession is an explicit attributed act).

**5. The retired-decision regression extends the existing source-review test.** `shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit` already builds the meeting, the cleanup decision and the dependent handoff requirement. After its spec-edit assertions it supersedes the cleanup decision and asserts `dependency.status`, `history.historical`, `history.successor` and the still-current meeting support.

## Risks / Trade-offs

- [A view that fit a caller's `max_bytes` may no longer fit once it carries `relies_on_status` or `disagreements`] → Each is a few dozen bytes per affected entry or key; render still refuses rather than shortens, and the live host already asks for 262,144 bytes. The focused test checks a 4,096-byte render of the fixture.
- [Digests move once] → Task-view and packet digests change for notebooks with a `relies_on` entry or a disagreement, and the brief digest changes for briefs with a `needs_review` claim. A client holding an `if_sha256` receives one refreshed brief; an exported packet is re-exported as usual.
- [Wording leads can be noisy] → Same admission rule as `find_decisions`, decisions only, two at most, labelled `wording_match`, and nothing is changed by a lead.
- [A decision save now scans the workspace] → The cost of one `find_decisions` call, after the commit and outside the write lock; cancelled with the request deadline.
- [Readers may treat `separate_capture_lineage` as independent confirmation] → The field name and the contract paragraph say capture lineage only, and the claim stays `needs_review`.

## Migration Plan

No stored data changes. Install the new binary; rolling back is installing the earlier one, with no store restore. Contract text in `specs/003-agent-retrieval-context/contracts/shared-source-review.md` and `specs/008-scoped-durable-memory/spec.md` and the reader notes in `docs/experimental-context.md` are updated with the code. The MCP tool description is not expected to change; if it does, it stays inside the default catalog's 1,000-token limit.

## Open Questions

- The cap of two leads mirrors `find_decisions`' two candidates. The owner may choose another cap later without changing the approach.
