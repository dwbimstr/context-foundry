# Proposal

## Why

After a meeting or specification is corrected, a reader of `change_brief` sees every affected claim marked `needs_review` but must compare support rows by hand to learn whether anything still stands behind it, and the one operation that labels a separate capture lineage (`decision_uses`) refuses a superseded decision. Elsewhere a requirement whose decision was replaced still renders as an ordinary entry, two current entries can assert different values for one key without any sign, and saving a decision says nothing about decisions it may contradict. The dependency-evidence gap audit of 2026-12-04 (ranked row 2 of the repository-pattern roundup, "Maintain the evidence behind a dependency as the project changes", verdict "mostly shipped") found these gaps and one missing regression on the retired-decision path.

## What Changes

- **Surviving support on a claim that needs review.** Each `needs_review` claim in `change_brief` and `source_review` adds `surviving_support`: how many of its supports are still `current`, and whether one of them sits on a capture lineage that no changed support shares. The claim stays `needs_review`; this is a label, never a clearance, and it says "separate capture lineage", never "independent".
- **A dependent served as unsettled.** `render` gives each entry that declares `relies_on` a `relies_on_status` computed at read time from the decision it names (one hop, never stored): `current`, `decision_source_changed` or `decision_changed`. Any value other than `current` marks the entry unsettled. The view an export or live host carries is the same view, so it carries the status too.
- **A disagreement kept visible.** When two selected, current entries of one notebook assert incompatible values for the same key, `render` lists the pair under `disagreements`, naming each side's entry ID, kind, author and asserted value. Foundry picks no winner; superseding or deselecting one side removes the row.
- **Conflict leads on save.** When `apply` or `handoff` adds a decision without `supersedes`, the reply lists up to two `possible_conflicts`: current entries of the same notebook that hold one of its assertion keys with an incompatible value, then current decisions the existing `find_decisions` matcher admits for its words. A lead changes nothing. Conflicting claims still coexist.
- **Regression for the retired-decision path.** A focused test asserts the `change_brief` dependency `history` (retired words and successor) that today rests on source inspection only.
- No new table, store, edge kind, worker, flag or model. No **BREAKING** change: every addition is a new field; existing fields keep their meaning.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `source-review`: adds `surviving_support` to claims that need review in `change_brief` and `source_review`; the retired-decision history requirement gains its test.
- `task-notebook`: `render` adds `relies_on_status` and `disagreements`; `apply` and `handoff` return `possible_conflicts` when they add a decision without `supersedes`.

## Impact

**Saved decisions and guards.** `find_decisions` was asked four questions: whether change_brief should report surviving supports and a separate lineage, whether two disagreeing current entries should be shown and a save should return conflict leads, whether render should mark a requirement unsettled when its decision changed, and whether conflicting claims may coexist. No saved decision matched; the only results were unrelated semantic leads (archive approval, gateway proof, release scope). The change stays inside these written contract guards, quoted from [the shared source review contract](../../../specs/003-agent-retrieval-context/contracts/shared-source-review.md) and [spec 008](../../../specs/008-scoped-durable-memory/spec.md):

- "Distinct lineages alone do not establish independent authorship." The field is named `separate_capture_lineage`.
- "Every changed source still needs review because intervening edits can change the meaning of a verbatim passage." `surviving_support` never downgrades `needs_review`.
- "The compact read permits 4,096 UTF-8 result bytes." The new brief field appears only on `needs_review` claims and holds two scalars.
- "Entries are immutable; a new entry may explicitly supersede an earlier one. Conflicting claims otherwise coexist." Disagreements and leads are reported, never refused, and nothing is superseded automatically.
- Enforcing code that stays unchanged: `relies_on requires a requirement or constraint and a decision_ref token` (src/task_context/connections/dependents.rs), so no chain deeper than one hop can be recorded or walked.

**Baseline.** The behavior this changes is shown by the receipts [One change brief from the release meeting and spec edit — 2026-11-28](../../../docs/validation.md#one-change-brief-from-the-release-meeting-and-spec-edit--2026-11-28), [Encrypted recovery and a changed decision across clients — 2026-11-28](../../../docs/validation.md#encrypted-recovery-and-a-changed-decision-across-clients--2026-11-28) and [From deleting an original to reviewing the surviving copy — 2026-11-29](../../../docs/validation.md#from-deleting-an-original-to-reviewing-the-surviving-copy--2026-11-29); the latest local gates passed at `6c4d2d5` ([A saved rule stays attached to moved code — 2026-12-04](../../../docs/validation.md#a-saved-rule-stays-attached-to-moved-code--2026-12-04)). Unchanged: every existing status value and when it is set, `needs_review` and `needs_source_review` rules, the brief's 4,096-byte limit and all-or-nothing reply, `decision_uses` and its refusal of a superseded decision, `find_decisions` replies, render's refuse-rather-than-shorten budget, packet format version, and the rule that wording never creates an edge.

**Upstream patterns** (reopened at their pinned commits; intended differences follow each):

- Read-time withdrawal (mechanism m0351, m0548): xiaoqi-7/tether-fallout `5997c7348ca31c4445b4f511454bcee526663b39`, `src/pmem/evaluation/records.py` `withdrawn` (line 171) and `served` (line 213), which serve a passing verdict with `verified: null` when any ancestor failed or was superseded. Test: `tests/test_lineage.py::test_an_object_holds_exactly_when_no_ancestor_or_itself_has_failed` checks the benchmark world's `holds`/`distance`, not `served`; no upstream test exercises `served`. Differences: one hop only, on the existing `relies_on` edge; the status names why (`decision_changed`, `decision_source_changed`) instead of nulling a field; nothing transitive.
- Conflict candidates on save (m0184): getzep/graphiti `231ebdcf6409c7e9bcf57bea328108cd64297777`, `graphiti_core/utils/maintenance/edge_operations.py` (lines 520-585: a pair-scoped duplicate search and a group-wide invalidation search, with overlap removed). Test: `tests/utils/maintenance/test_edge_dedup_scenarios.py::test_contradiction_on_new_pair_reaches_invalidation_list` (model answers are mocked). Differences: no model chooses contradictions and nothing is invalidated; Foundry only shows leads from its existing deterministic matcher and exact assertion keys.
- Visible disagreement with each side's authority (m0017): anthropics/claude-quickstarts `4a4224bdf0e9cfb3332167b69c90457403813625`, `managed-agents/knowledge-wiki/prompts/organizer_system.md` line 15 and `prompts/analyzer_system.md` line 28. This is prompt text followed by a model; there is no upstream test. Differences: Foundry compares exact saved assertions, not prose, and names the side by its entry kind.
- Not adopted here: one active value per key with refusal (m0148, esengine/DeepSeek-Reasonix; no local checkout, not reopened, not cited as evidence), retired wording leading to its successor in `find_decisions` (m0029) and `superseded_by` on `peek` (m0145). Each changes a different read and needs its own owner choice.

No page in the new pattern catalogue covers this yet.

**Cost.** Built and checked with no paid model run: focused Rust tests and one local MCP replay on a disposable store copy.

**Code.** `src/task_context/connections/source_review.rs`, `src/task_context/connections/source_review/change_brief.rs`, `src/task_context.rs` (render and write result), `src/task_context/connections.rs` (reuse of the lookup), `tests/task_context.rs`. The task-view digest changes once for notebooks holding a `relies_on` entry or a disagreement, and the brief digest changes for briefs with a `needs_review` claim; clients holding an `if_sha256` get one refreshed brief.
