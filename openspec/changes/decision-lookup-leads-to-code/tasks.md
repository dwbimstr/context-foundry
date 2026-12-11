# Tasks

## 1. Show the route that exists, on the real task

- [ ] 1.1 In a fresh copy of the trial's scoped store, link the decision to `Pos.Before` and `Pos.After` with `cite_source`. Confirm `find_decisions` in the operator's words returns the handles as `fresh`.
- [ ] 1.2 Rerun the matched Foundry arm with the same prompts, external changes and frozen checks. Record whether the changed caller was read before the first write, the seven checks, and whole-task tokens beside the 2026-12-09 pair. One pair is one sample.

## 2. Name the callers and the missing link

Built only if 1.2 shows the link is used and the caller is still missed.

- [ ] 2.1 Add a failing test to `tests/task_context.rs`: a decision linked to a function with two callers; the candidate lists both with current handles and a `basis` of `compiler_reference` or `syntax_candidate`; a decision with no link carries `"code": "unlinked"`.
- [ ] 2.2 Build it within the existing reply cap; at most four callers per link and a count of the rest.
- [ ] 2.3 Remove the code-resume sentence from the read-only guidance where the reply names callers, and update the two guidance tests.
- [ ] 2.4 Rerun the matched arm once more and record the same three measures.

## 3. Receipt

- [ ] 3.1 Run `scripts/gates.sh` once and record the receipt in `docs/validation.md`. Review is in-session self-review.
