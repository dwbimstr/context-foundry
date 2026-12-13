# Tasks

## 1. Show the route that exists, on the real task

- [x] 1.1 In a fresh copy of the trial's scoped store, link the decision to `Pos.Before` and `Pos.After` with `cite_source`. Confirm `find_decisions` in the operator's words returns the handles as `fresh`. Done 2026-12-12 with two changes: the link is a `source_links` handle (`cite_source` links to a captured original, not to code), and the store is a new one indexed over a copy of the checkout, because the trial's run folder may not be edited. Both handles read `fresh`.
- [x] 1.2 Rerun the matched Foundry arm with the same prompts, external changes and frozen checks. Record whether the changed caller was read before the first write, the seven checks, and whole-task tokens beside the 2026-12-09 pair. One pair is one sample.

**Result, 2026-12-12 ([receipt](../../../docs/validation.md#a-linked-decision-on-the-million-file-task--2026-12-12)).** The agent read both linked handles in each turn. The changed caller was still read only after the first write (event 42 against event 29). The seven checks pass. Whole input was 470,675 tokens against 746,061 for the Foundry arm and 309,679 for the ordinary arm on 2026-12-09; the ordinary arm was not rerun. The condition for group 2 is met: the link is used and the caller is still missed. The owner said "Yes, build it" on 2026-12-12.

## 2. Name the callers and the missing link

Built only if 1.2 shows the link is used and the caller is still missed.

- [x] 2.1 Add a failing test to `tests/task_context.rs`: a decision linked to a function with two callers; the candidate lists both with current handles and a `basis` of `compiler_reference` or `syntax_candidate`; a decision with no link carries `"code": "unlinked"`. Done in `58cc9b7`: `a_linked_decision_names_its_callers_and_an_unlinked_one_says_so` failed with "a linked rule lists its code".
- [x] 2.2 Build it within the existing reply cap; at most four callers per link and a count of the rest. Done in `2283cef` and `be70f42`. At most four links get a row, so the addition is bounded; the real reply grew from 1,345 to 3,165 bytes.
- [x] 2.3 Remove the code-resume sentence from the read-only guidance where the reply names callers, and update the two guidance tests. Nothing to remove: `READ_ONLY_CODE_RESUME` exists only on `codex/million-file-workflow` at `a282baf`, which is not an ancestor of this branch.
- [x] 2.4 Rerun the matched arm once more and record the same three measures. Ran once on 2026-12-12.

**Result, 2026-12-12 ([receipt](../../../docs/validation.md#callers-on-a-found-rule--2026-12-12)).** The reply named the changed caller before the first write and the agent did not open it: first write at event 41, the changed line read at event 44. Six of the seven checks pass; `all_compiler_bound_formatter_calls_current` failed after the agent moved two calls into a new helper. Whole input was 532,194 tokens against 470,675 for the link alone. One run, on a build that differs from the link-only run's in more than this change.

## 3. Receipt

- [x] 3.1 Run `scripts/gates.sh` once and record the receipt in `docs/validation.md`. Review is in-session self-review. Ran on `be70f42`: all eight gates exit 0, 1,465 tests passed.
