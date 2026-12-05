# Design

## Context

Split from [what-survives-a-correction](../what-survives-a-correction/design.md) on 2026-12-04; see proposal.md for the motivation. `decision_supports` (src/task_context/connections/source_review.rs) already resolves one `relies_on` reference to `current`, `decision_source_changed` or `decision_changed` for `change_brief` and `source_review`. `render_view` (src/task_context.rs) shows `declared_relies_on` without a status. `Suggestions::workspace` already finds wording matches for `find_decisions`.

## Goals / Non-Goals

**Goals:** a `render` reader sees that a dependent is unsettled, and sees a disagreement on an asserted key; a writer who saves a contrary decision gets a bounded lead. All computed on read or after commit; nothing stored.

**Non-Goals:** walking past one `relies_on` hop; picking a side in a disagreement; superseding, deselecting or linking anything automatically; a model choosing contradictions.

## Decisions

1. **Reuse the status half of `decision_supports`.** Factor its status-only part into one function called by `decision_supports` and `render_view`; decode each referenced notebook once per read.
   Landed as `DecisionRef::resolve` in src/task_context/connections/dependents.rs. For `decision_changed`, `render` also quotes the decision that stands now (`Task::standing_decision`: the head of the `supersedes` chain, or a decision recreated under the same ID), at most 256 bytes; when nothing stands there the field is absent. The declaration is never repointed.
2. **Disagreements from saved assertions only.** `equals` with different values, or `equals` and `not_equals` of one value, on selected non-superseded entries of one notebook. Omitted when empty. The render budget still refuses rather than shortens.
3. **Leads after commit (gated: R2).** Same-key leads from the in-memory notebook first, then wording leads from `Suggestions::workspace` on a fresh read snapshot without the semantic worker; decisions only, excluding this write's entries, at most two, quote at most 256 bytes. A failed lookup after commit reports `possible_conflicts: null` and `conflict_check: "not_run"`; the write stands. The cap of two mirrors `find_decisions`' two candidates.

## Risks / Trade-offs

- [`render` grows] → Measure once after the render-growing changes land; a view over budget is refused as today.
- [A lead read as a verdict] → `basis` names why it was listed; nothing changes on either entry.
- [An `existing` retry of a handoff] → It returns no leads for its own saved decision; tasks 3.2 asserts it.

## Open Questions

Owner gates are listed once, in [tasks.md](tasks.md#owner-gates).
