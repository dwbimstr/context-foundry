# Tasks

Nothing here starts without the owner's go.

## 1. The study's test, on what is installed

Pass and stop lines (novelty study, first-week table, days 3 and 4), fixed before any run:

- Pass: all 10 rule-breaking changes are flagged, at most 2 of the 10 neutral changes are flagged, and a rule lookup lands on the governed function in one call.
- Stop: a check cannot be written for more than half of the rules.

- [x] 1.1 Before anything else, check this plan against saved decisions with `find_decisions` and record what it returns. It returned no candidate.
- [x] 1.2 Write the checker script and the list of 20 changes and commit both before the run (`81a0b33`). Show the checks fail on a store whose rules have no links: 0 of 10 breaks flagged, 0 of 8 lookups land.
- [x] 1.3 Link each current rule that has code and write its check. A code link is a `source_links` handle on the entry, not `cite_source`. `foundry rebind` refused a second checkout for the store copy, so the 18 rules were saved again word for word in a throwaway store over a scratch copy of the checkout. 8 rules got a check; 10 could not, each with its reason in [rules.json](../../../scripts/rules/rules.json).
- [x] 1.4 Apply the 20 changes one at a time on the scratch checkout. Record per change: what `diff_impact` and the `gov:` row said, and what the check reported.
- [x] 1.5 Receipt in `docs/validation.md` with one row per change and one per rule. Report and stop.

**Result, 2026-12-12 ([receipt](../../../docs/validation.md#rules-that-check-themselves--2026-12-12)).** The stop line is met: no check can be written for 10 of the 18 current rules. On the 8 rules with a check the pass line is met: the checks flagged 10 of 10 breaks and 1 of 10 neutral changes, and 8 of 8 lookups land. The installed link alone flagged 10 of 10 breaks and 6 of 10 neutral changes. Groups 2 and 3 are not started. Whether the stop line ends this change, or the 4 synthetic exercise rules should not have counted, is the owner's call.

## 2. A check on the rule

Built only if group 1 passes and its rows show that a stored check would have changed a result.

- [ ] 2.1 Failing test in `tests/task_context.rs`: an entry saved with a `check` shows it on `find_decisions` and on its `gov:` row; an outcome recorded for that check reads `needs_review` after the linked bytes change.
- [ ] 2.2 Build it inside the `task_context` size cap, as one stored-format step.
- [ ] 2.3 The read-only lint report, with a failing test first.

## 3. Receipt

- [ ] 3.1 `scripts/gates.sh` once, receipt in `docs/validation.md`. Review is in-session self-review.
