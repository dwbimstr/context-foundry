# Tasks

## 1. Show the route that exists, on the real task

- [x] 1.1 In a fresh copy of the trial's scoped store, link the decision to `Pos.Before` and `Pos.After` with `cite_source`. Confirm `find_decisions` in the operator's words returns the handles as `fresh`. Done 2026-12-12 with two changes: the link is a `source_links` handle (`cite_source` links to a captured original, not to code), and the store is a new one indexed over a copy of the checkout, because the trial's run folder may not be edited. Both handles read `fresh`.
- [x] 1.2 Rerun the matched Foundry arm with the same prompts, external changes and frozen checks. Record whether the changed caller was read before the first write, the seven checks, and whole-task tokens beside the 2026-12-09 pair. One pair is one sample.

**Result, 2026-12-12 ([receipt](../../../docs/validation.md#a-linked-decision-on-the-million-file-task--2026-12-12)).** The agent read both linked handles in each turn. The changed caller was still read only after the first write (event 42 against event 29). The seven checks pass. Whole input was 470,675 tokens against 746,061 for the Foundry arm and 309,679 for the ordinary arm on 2026-12-09; the ordinary arm was not rerun. The condition for group 2 is met: the link is used and the caller is still missed. Group 2 is not started and waits for the owner's go.

## 2. Name the callers and the missing link

Built only if 1.2 shows the link is used and the caller is still missed.

- [ ] 2.1 Add a failing test to `tests/task_context.rs`: a decision linked to a function with two callers; the candidate lists both with current handles and a `basis` of `compiler_reference` or `syntax_candidate`; a decision with no link carries `"code": "unlinked"`.
- [ ] 2.2 Build it within the existing reply cap; at most four callers per link and a count of the rest.
- [ ] 2.3 Remove the code-resume sentence from the read-only guidance where the reply names callers, and update the two guidance tests.
- [ ] 2.4 Rerun the matched arm once more and record the same three measures.

## 3. Receipt

- [ ] 3.1 Run `scripts/gates.sh` once and record the receipt in `docs/validation.md`. Review is in-session self-review.
