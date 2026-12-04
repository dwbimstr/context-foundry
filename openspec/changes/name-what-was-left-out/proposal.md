# Proposal: name what was left out

## Why

Foundry's bounded reads keep their hard caps. Six of them can still cut a saved rule or skip evidence without the reader seeing it. A requirement or constraint candidate in `find_decisions` is cut to one sentence with no completeness flag. A `source_review` claim over 512 bytes is cut silently. A third matching entry is only a count in `matching`. The semantic decision path drops stale-linked decisions without a count. `render` falls back to plain links silently. `diff_impact` and the `gov:` lines say only "partial". The rule-link work of 2026-12-04 made stale and moved links visible. This change makes these six cuts visible too. It does not change which entries are selected or how many are quoted.

## What Changes

- `find_decisions` delivers a requirement or constraint candidate the way it already delivers a decision. A rule of at most 512 bytes is quoted whole. A longer one keeps the matched passage at exact offsets and adds `original_bytes` and `quote_complete: false`. The same applies to a requirement passage returned under `via_requirement`. Ranking, admission and `shared_words` still use the matched passage, so the candidate set does not change.
- A `source_review` claim longer than 512 bytes, and the decision quoted under its `declared_dependency`, carries `original_bytes` and `quote_complete: false`.
- A workspace `find_decisions` lists, under a new `more_matches` key, up to four entries that met the candidate bar but fell outside the two `candidates`. Each is named by `task_id`, `title`, `entry_id` and `kind`, strongest first, without its text. The key is absent when nothing was displaced. The two-result limit and `matching` are unchanged.
- The semantic decision path counts the current decisions it skipped for a link that is not fresh and reports the count as `semantic_stale_omitted`. The key appears only when the count is above zero and the scan of decisions finished. It holds a count, not names.
- When `render` returns the plain-link view because the detailed view did not fit `max_bytes`, the reply carries `link_detail: "omitted_for_max_bytes"`. The marker counts against the budget. If the plain view fits only without the marker, `render` refuses as it does today for any view that is over budget.
- `diff_impact` adds `partial_reasons` whenever `partial` is true. It maps fixed reason codes to how often each bound fired. `partial` is true exactly when that map is non-empty.
- The closing `gov:` line of a governed source read becomes `gov: partial {"reasons":[...],"shown":N,"found":M}`. The reasons are `scan_limit`, `row_limit` and `token_limit`. **BREAKING** for a client that matches the old literal `gov: partial (linked evidence incomplete)`. No test or document outside the baseline spec uses that literal.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `decision-recall`: requirement and constraint candidates are delivered whole or flagged; displaced matches are named; the semantic path counts its skips for a non-fresh link.
- `source-review`: a claim quote and the declared-dependency decision quote are flagged when they are cut.
- `rule-code-links`: `render` marks the plain-link fallback; `gov: partial` names its reasons and counts; `diff_impact` gives reasons and counts for `partial`.

## Governing decisions and guards

`find_decisions` was asked four questions with no match. The questions were: whether bounded reads should report what they left out without changing selection or the two-result limit; "Keep the two-result limit for find_decisions candidates"; "A rule whose code link is not fresh is named without its text, never quoted"; and "render must fit the byte budget or refuse, never truncate". The replies returned only unrelated semantic leads, such as "Keep the gateway proof deferred." (Project owner), with `matching: 0` and no withheld rule. No saved owner decision governs this change.

The change touches the following written guards, all of which it keeps:

- [Spec 008](../../../specs/008-scoped-durable-memory/spec.md): "Keep the two-result limit." The extra entries are named, not quoted, so they are not candidates.
- [Shared source review contract](../../../specs/003-agent-retrieval-context/contracts/shared-source-review.md#delivering-the-condition-that-governs-an-action): "For `find_decisions`, preserve the existing candidate selection and matched words. Deliver the complete original for a current decision of at most 512 UTF-8 bytes". Selection and matched words are preserved. This paragraph is amended in place so that it also covers requirements and constraints.
- The same contract says "A moved link is still stale and authorizes nothing." No link state or authority changes.
- The code guard in `src/task_context/connections.rs` `Suggestions::collect` says "Below the bar for a candidate, a name would disclose a feature that the wording alone does not identify." `more_matches` names only entries that met the bar. The semantic path has no bar, so it reports a count, not names.
- [Spec 008](../../../specs/008-scoped-durable-memory/spec.md) says "oversized advice produces explicit silence". `review` advice is not changed.

Naming the skipped semantic rules, reserving a candidate slot by evidence role, raising the two-lead limit or degrading `render` instead of refusing would each change selection or disclosure. Each would need an owner decision. None is part of this change.

## Baseline and what stays unchanged

The baseline is the gated rule-link change, [A saved rule stays attached to moved code — 2026-12-04](../../../docs/validation.md#a-saved-rule-stays-attached-to-moved-code--2026-12-04) (gates at `6c4d2d5`). Its rollout receipt is [Rule links on the everyday project owner — 2026-12-04](../../../docs/validation.md#rule-links-on-the-everyday-project-owner--2026-12-04). Decision delivery is covered by [Governing clauses and client-selected readers — 2026-11-30](../../../docs/validation.md#governing-clauses-and-client-selected-readers--2026-11-30). The current `diff_impact` partial flag is covered by [Rust impl comparisons on the everyday project owner — 2026-12-03](../../../docs/validation.md#rust-impl-comparisons-on-the-everyday-project-owner--2026-12-03).

The following stay unchanged:

- which entries become candidates, and their order;
- `matching`, `stale_omitted`, `withheld` and its limit of four;
- the semantic pool, scoring and lead rechecks;
- the 512-byte passage limit;
- `render`'s refusal and the live host view's plain links;
- the 16-row, 8 MiB and token caps on `gov:` lines;
- every `diff_impact` cap and its all-or-nothing delivery;
- link states and `reconfirm_link`.

This is not a code-retrieval change, so the G2 claim rule in AGENTS.md does not apply.

## Upstream patterns

Each upstream pin below was reopened locally on 2026-12-04. These mechanisms were recorded as per-source studies and had no second reader.

- **Coverage manifest (m0009).** `alibaba/open-code-review` @ `9007ae84e0de7b84d72f9833f6b12a2a731d5cbd`, `internal/session/manifest.go` (`RegisterExcluded`, `SealSelected`, `Finalize`). Tests: `internal/session/manifest_test.go` `TestSealSelectedClosesDenominator` and `TestExcludedDoesNotChangeTerminalState`. Every skip there carries a typed reason. Difference: Foundry keeps its single `partial` boolean and adds fixed reason codes with counts. It does not add a sealed per-item manifest.
- **Truncation note with a total (m0120).** `duanyytop/agents-radar` @ `c82aa455eb8ab067905eafdb649b279205ff6920`, `src/prompts.ts` `sampleNote`, test `src/__tests__/prompts.test.ts` `describe("sampleNote")`. Difference: Foundry names the displaced entries without their text. The ranking rule is already stated by `basis: shared_word_stems`.
- **A cut passage says it was cut (m0100).** `APUS-AI-Lab/APUS-Reflex-Agent` @ `c080afc80b53689f26cd9bea053c6fd26893940e`, `packages/context/continuum/src/retrieval.ts` `renderCandidate` (`omitted:before|after|both|none`). Test: `packages/context/continuum/tests/retrieval.spec.ts` "recovers a query and adjacent answer from the tail without modifying the record". Difference: Foundry reuses its existing `offset`, `end`, `original_bytes` and `quote_complete` fields and does not move the window.
- **An incomplete answer says why (m0112).** `cedar-policy/cedar` @ `f3535f44e546bda3d91b3fddca8d81d445bbdc31`, `cedar-policy-core/src/authorizer/partial_response.rs` `PartialResponse::decision`. Tests: `cedar-policy-core/src/authorizer.rs` `satisfied_permit_residual_forbid` and `residual_permits`. Difference: Foundry names which bound stopped the scan. It does not return residuals or a continuation cursor.

Four related mechanisms were considered and not adopted here. `m0321` (openrig omitted IDs in a view) and `m0037` (ai-memory coverage-first tiers) would change what `render` returns. `m0116` (codegraph unchecked versus current) and `m0229` (Jetriever rejects a partial ranking) are already met by link states and `semantic_fallback: invalid_scores`. The new pattern catalogue (`agent-architecture-patterns/patterns`, beside this checkout) has no pages yet, so none is cited.

## Impact

- Code:
  - `src/task_context/connections.rs`: candidate citation for requirements and constraints; `more_matches`.
  - `src/task_context/connections/discovery.rs`: the declared reason keeps its matched passage.
  - `src/task_context/connections/source_review.rs`: claim and dependency quotes.
  - `src/task_context/connections/semantic_decisions.rs`: the skip count.
  - `src/task_context.rs`: the `render` marker.
  - `src/task_context/governance.rs`: reasons instead of a boolean.
  - `src/mcp/tools.rs`: the `governed_read` partial line.
  - `src/diff_impact.rs`: `partial_reasons`.
- Contracts amended in place:
  - `specs/003-agent-retrieval-context/contracts/shared-source-review.md`: the delivery paragraph and the link section.
  - `specs/003-agent-retrieval-context/contracts/indirect-change-impact.md`: the `partial` sentence.
  - `specs/008-scoped-durable-memory/spec.md`: the withheld paragraph gains `more_matches`.
- Replies grow by at most a few hundred bytes. A requirement or constraint candidate can grow from one sentence to 512 bytes. `diff_impact`'s minimum token budget can rise by a few tokens when it is partial. The receipt records delivered bytes before and after.
- Cost: building and checking the change needs no paid model run. The focused tests inject semantic scores through a closure. The replay uses `foundry task-context` and a stdio `foundry mcp` on a disposable store. An optional replay of the semantic count on the owner's local decision profile is also unpaid.
