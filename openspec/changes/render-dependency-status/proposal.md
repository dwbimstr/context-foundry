# Proposal

## Why

The dependency-evidence gap audit of 2026-12-04 (ranked row 2 of the repository-pattern roundup, "Maintain the evidence behind a dependency as the project changes", verdict "mostly shipped") found three render and save gaps that the [what-survives-a-correction](../what-survives-a-correction/proposal.md) milestone does not need:

- `render` shows a requirement's `declared_relies_on` but not whether that decision is still current, so a notebook view of a dependent reads as settled after its decision was superseded.
- Two current entries of one notebook can assert incompatible values for one key, and `render` shows them side by side without saying they disagree.
- Saving a decision that contradicts an earlier one in another feature returns no hint, unless the writer names `supersedes`.

These were groups 9-11 of what-survives-a-correction. They were split out on 2026-12-04 so that change can be measured, archived and stopped at its milestone receipt. Owner gates are in [tasks.md](tasks.md#owner-gates).

## What Changes

- **Unsettled dependents in `render`.** Each entry that declares `relies_on` carries `relies_on_status` (`current`, `decision_source_changed` or `decision_changed`), computed at read time from that one decision and never stored. When the decision changed and another stands in its place, `relies_on_now` quotes at most 256 bytes of it, so a chat that resumes the feature sees the new rule (added 2026-12-05 with the owner's resume goal). An exported host packet carries the same values.
- **Visible disagreement in `render`.** When selected, non-superseded entries of one notebook assert one key with values that cannot all hold, `render` lists the key once under `disagreements`, naming each entry. Foundry picks no side.
- **Conflict leads on save (gated: R2).** When `apply` or `handoff` adds a decision without `supersedes`, the reply carries at most two `possible_conflicts`. A lead changes nothing.
- No new operation, table, store format, edge kind, worker, flag or model.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `task-notebook`: `render` adds `relies_on_status`, `relies_on_now` and `disagreements`; `apply` and `handoff` return `possible_conflicts` (gated: R2).

## Impact

**Written guards kept**, quoted from [spec 008](../../../specs/008-scoped-durable-memory/spec.md) and [the task-notebook spec](../../specs/task-notebook/spec.md):

- "Entries are immutable; a new entry may explicitly supersede an earlier one. Conflicting claims otherwise coexist." Neither `disagreements` nor a lead supersedes, deselects or dismisses anything.
- Render's refuse-rather-than-shorten budget: a view with disagreement rows over `max_bytes` is refused with `invalid_argument`, as today.
- `relies_on` requires a requirement or constraint and a `decision_ref` token (src/task_context/connections/dependents.rs), so the status covers one hop only.

**Upstream patterns** (pinned; intended differences follow each):

- Conflict candidates on save (m0184): getzep/graphiti `231ebdcf6409c7e9bcf57bea328108cd64297777`, `graphiti_core/utils/maintenance/edge_operations.py` (lines 520-585). Test: `tests/utils/maintenance/test_edge_dedup_scenarios.py::test_contradiction_on_new_pair_reaches_invalidation_list` (model answers are mocked). Differences: no model chooses contradictions and nothing is invalidated.
- Visible disagreement (m0017): anthropics/claude-quickstarts `4a4224bdf0e9cfb3332167b69c90457403813625`, `managed-agents/knowledge-wiki/prompts/organizer_system.md` line 15 and `prompts/analyzer_system.md` line 28; prompt text with no upstream test. Difference: Foundry compares exact saved assertions.

**Sequencing.** Start only after the what-survives-a-correction receipt is recorded (gate R1). `render` grows in several proposed changes; measure bytes once after they land ([inventory](../README.md)).

**Cost.** Focused Rust tests and the local gates; no paid model run.

**Code.** `src/task_context.rs` (`render_view`, `Task::disagreements`, `Engine::task_mutate`), `src/task_context/connections/dependents.rs` (`DecisionRef::resolve`, the status-only part of `decision_supports`; `relies_on_status`), `tests/task_context.rs`, `specs/008-scoped-durable-memory/spec.md`, `docs/experimental-context.md`.
