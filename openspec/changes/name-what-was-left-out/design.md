# Design: name what was left out

## Context

See proposal.md for the six silent cuts, and see the delta specs for the behavior. Every cut happens in an existing function on an existing operation. No table, worker, protocol or stored field is involved. All new keys exist only in replies, so nothing is written to a notebook. An older binary can still read every store this build writes.

| Cut | Where it happens today |
| --- | --- |
| Requirement or constraint candidate cut to one sentence | `Suggestions::collect` in `src/task_context/connections.rs` calls `decision_citation` only for `Kind::Decision`. Requirements and constraints go through the plain `citation`. |
| `source_review` claim and dependency quote cut at 512 bytes | `src/task_context/connections/source_review.rs`, in the `claims.push` call and in `decision_supports`, using `prefix(.., PASSAGE_BYTES)` |
| Third or later match dropped | `Suggestions::retain_best` calls `truncate(2)`, and the entries it drops leave no trace |
| Semantic path skips stale decisions | `semantic_decision_leads` has two bare `continue`s: in the pool scan, and in the recheck after scoring |
| Silent plain-link fallback | `Command::Render` in `src/task_context.rs` calls `render_view(.., None)` again |
| Bare `partial` | `src/diff_impact.rs` uses `partial |= ..` at about eleven sites. `Governance { partial: bool }` is in `src/task_context/governance.rs`, and `governed_read` writes a fixed notice in `src/mcp/tools.rs`. |

## Goals / Non-Goals

**Goals:**
- Each cut is reported in the same reply, using existing field names where a field already exists: `original_bytes`, `quote_complete`, the `withheld` naming shape and `partial`.
- Selection is identical: the same candidates, order, `matching`, `stale_omitted`, `withheld`, leads, rows and caps.

**Non-Goals:**
- Joint packing, such as a reserved slot for a rule's exception or a knapsack over a shortlist. That changes selection and waits for a replay that shows a real miss.
- A continuation cursor for `gov:` lines or `diff_impact`.
- Degraded `render` tiers instead of refusal.
- Naming semantic skips.
- Unit-name identity for `changed` links, and updating promoted memory records on `reconfirm_link`. Both are follow-on slices that need an owner decision (gap audit, rule-to-code).
- Omission naming in `review` advice. Spec 008 makes silence there the contract.
- `proposal_impact`'s `decision_quote` and `connections`' quotes. These are other operations with their own contracts.

## Decisions

**D1. Requirement and constraint candidates use `decision_citation`.** In `collect`, the branch changes from `kind == PriorKind::Decision` to `matches!(kind, Decision | ExplicitPromise)` when discovery is active. A short rule is then delivered whole, and a long one carries `original_bytes` and `quote_complete: false`. This matches what the 2026-11-30 receipt fixed for decisions.
- *Alternative: keep the sentence and only flag it.* This would make the cut visible, but the reader would still miss the condition in the next sentence on every short rule. Decisions do not behave that way, so it is rejected.

**D2. Admission keeps the matched passage.** `collect` already holds `quote` and `shared` from `passage_with_minimum` and passes them to `admits`. That stays. `DecisionDiscovery::consider` stores the delivered citation as `reason.citation`, and `follow` reads `reason.citation["quote"]` back into `admits`. With D1, that quote could become the whole requirement and change admission. So the declared reason also stores its matched passage (a `passage: String` beside `citation`), and `follow` passes that passage to `admits`. This one-field change is what keeps D1 from changing selection. The task 1 equality check guards it.

**D3. `source_review` flags reuse the same two keys.** A small helper adds `original_bytes` and `quote_complete: false` when the entry is longer than the quoted prefix. It is applied to the claim citation and to `via["decision"]`. Quoted bytes stay `prefix(text, 512)`. No match-anchored window is added, because the claim is the head of the entry and `peek` already pages the rest.

**D4. `more_matches` is gathered where the entries are dropped.** `Suggestions` gains a `displaced: Vec<(rank, Value)>`, kept only when discovery is active. When `offer`'s `retain_best` would truncate `best`, the dropped entry's name is pushed (`task_id`, `title` taken from `feature`, `entry_id`, `kind`), sorted by the same rank key, de-duplicated by `(task_id, entry_id)` and capped at four. An entry that later re-enters `best` is removed from `displaced`. `result` adds the key only when the list is non-empty, so existing equality asserts and the semantic gate stay as they are. That gate reads `candidates` and `withheld`, not this key. Withheld entries never reach `offer`, so they cannot appear twice.
- *Alternative: a count only.* `matching` already gives the count. The gap is the missing name.
- *Alternative: raise the limit to four candidates.* This changes selection and conflicts with "Keep the two-result limit." (spec 008).

**D5. The semantic skip count is a local counter.** `semantic_decision_leads` increments a counter at both `continue`s that are taken for a non-fresh link. It writes `lookup["semantic_stale_omitted"]` when the scan finished: after the pool loop, before the `passages.is_empty()` early return and before scoring. The recheck count is added after leads are chosen. The key is not written on `passage_budget`, which stops the scan early. The counter does not change the pool, scoring or recheck.

**D6. `render` marks the fallback inside the budget.** After the second `render_view`, the reply sets `result["link_detail"] = "omitted_for_max_bytes"` and then runs the existing budget check. If the reply no longer fits, the existing refusal fires. Returning the plain view without the marker would bring back the silent case this change removes.

**D7. Governance returns reasons, not a boolean.** `Governance` replaces `partial: bool` with `scan_limit: bool` and `row_limit: bool`, plus a `partial()` helper for the callers that only need the boolean. `governed_read` adds `token_limit` when it cuts rows and prints `gov: partial {"reasons":[..],"shown":N,"found":rows.len()}`. The line keeps its `gov: partial` prefix. Rows stay one JSON object per `gov: ` line, and the notice is still last.

**D8. `diff_impact` counts by fixed code.** Each `partial = true` and `partial |= x` site becomes `note(&mut reasons, CODE)`, applied when `x` is true. `reasons` is a `BTreeMap<&'static str, u32>`, so key order is stable. `partial` is `!reasons.is_empty()`. Governance reasons map to `governance_scan_limit` and `governance_row_limit`. The `unit_limit` code covers both the 16-unit cap and the 32-name cap, because they are one branch today, and it also covers the working-units cap. `candidate_source_unavailable` covers a candidate file that is missing, over the size budget or has a changed digest. The report is built and packed as before. A few added tokens can raise the reported `budget_too_small` minimum, and the receipt records this.

## Risks / Trade-offs

- **Larger replies.** A short requirement or constraint can grow from one sentence to 512 bytes, and `more_matches` adds about 150 bytes per name. → The receipt records delivered bytes before and after for the same question. All results stay within existing response caps.
- **A changed `gov: partial` literal.** → No test, document or server instruction uses the old literal outside the baseline spec, which this change updates. Clients that parse `gov: ` rows as JSON already skip the notice line.
- **`render` refuses in a narrow band where it succeeded before**: about 40 bytes below `max_bytes` with the plain view. → This is accepted, because the alternative is a silent cut. The refusal message is unchanged.
- **Admission drift from D1.** → D2 and the equality test in task 1.1 guard against it.
- **Self-review only.** The proposal and design were reviewed in-session, and the upstream pins were reopened locally. No independent review was done, and none is required (owner, 2026-11-05).

## Migration Plan

All new keys are additive and exist only in replies, so no store migration is needed. Rollback means installing the previous binary. Notebooks are untouched, so nothing one-way is involved. The contract texts are amended in place in the same commit as the code:

- `specs/003-agent-retrieval-context/contracts/shared-source-review.md`: the delivery paragraph and the link section;
- `specs/003-agent-retrieval-context/contracts/indirect-change-impact.md`: the `partial` sentence;
- `specs/008-scoped-durable-memory/spec.md`: the withheld paragraph.
