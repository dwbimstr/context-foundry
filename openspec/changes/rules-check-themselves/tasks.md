# Tasks

Nothing here starts without the owner's go.

## 1. The study's test, on what is installed

Pass and stop lines (novelty study, first-week table, days 3 and 4), fixed before any run:

- Pass: all 10 rule-breaking changes are flagged, at most 2 of the 10 neutral changes are flagged, and a rule lookup lands on the governed function in one call.
- Stop: a check cannot be written for more than half of the rules.

- [ ] 1.1 Before anything else, check this plan against saved decisions with `find_decisions` and record what it returns.
- [ ] 1.2 Write the checker script and the list of 20 changes and commit both before the run. Show the checks fail on a store whose rules have no links.
- [ ] 1.3 On a disposable copy of the everyday store, link each current rule that has code with `cite_source` and write its check. Record how many rules could not be given a check, and why.
- [ ] 1.4 Apply the 20 changes one at a time on a scratch checkout. Record per change: what `diff_impact` and the `gov:` row said, and what the check reported.
- [ ] 1.5 Receipt in `docs/validation.md` with one row per change and one per rule. Report and stop.

## 2. A check on the rule

Built only if group 1 passes and its rows show that a stored check would have changed a result.

- [ ] 2.1 Failing test in `tests/task_context.rs`: an entry saved with a `check` shows it on `find_decisions` and on its `gov:` row; an outcome recorded for that check reads `needs_review` after the linked bytes change.
- [ ] 2.2 Build it inside the `task_context` size cap, as one stored-format step.
- [ ] 2.3 The read-only lint report, with a failing test first.

## 3. Receipt

- [ ] 3.1 `scripts/gates.sh` once, receipt in `docs/validation.md`. Review is in-session self-review.
