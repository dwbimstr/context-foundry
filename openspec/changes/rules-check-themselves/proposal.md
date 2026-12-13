# Proposal: rules-check-themselves

## Why

The novelty study of 2026-12-11 (idea 2, "Rules that check themselves") asks that a saved rule be one imperative line, anchored to the code it governs by content hash, with a check; that it be served without a recheck until an anchor changes; and that a rule with no anchor not be served. The owner pasted the study's full record on 2026-12-12. Nothing in this proposal is built, and none of it starts without the owner's go.

Most of the anchor half exists and is installed ([rule-code-links](../../specs/rule-code-links/spec.md)): a source link records an anchor for its bytes, every read reports the link as fresh, moved, comment-only or stale, a rule whose link is not fresh gives no advice, and nothing re-confirms a link automatically. `record_outcome` saves a caller's report of a named check beside the rule with the SHA-256 of its output, and `needs_review` says the checked code changed since.

What is missing:

- **A rule does not say what its check is.** An outcome names a check after someone ran it; the rule carries no pattern or test name to run.
- **A rule saved without a link is still quoted.** The million-file task's rule had `"source_links": []`, so finding it did not lead to its code. [decision-lookup-leads-to-code](../decision-lookup-leads-to-code/proposal.md) plans to say `"code": "unlinked"`; the study goes further and would not serve it.
- **Nobody has measured it.** No run shows whether the installed links and outcomes flag a change that breaks a rule and stay quiet on one that does not.

Outcome, 2026-12-12: step 1 ran (owner: "Yes, start it") and met the study's stop line. A check could be written for 8 of the 18 current rules and not for the other 10. On the 8, the checks flagged 10 of 10 rule-breaking changes and 1 of 10 neutral ones ([receipt](../../../docs/validation.md#rules-that-check-themselves--2026-12-12)). The owner closed the change the same day ("Yes, end it"): the stored check and the rule lint will not be built under it, rules stay plain notes with the installed links, and the owner decisions listed below were not taken.

## What Changes

- **Step 1, no product code:** the study's test for days 3 and 4. On a disposable copy of the everyday store and a scratch checkout, link each current saved rule that has code and write one check for it (a ripgrep pattern or a test name) in a file outside the store. Make 10 changes that break a rule and 10 that do not. Read `diff_impact` and the `gov:` rows as they are today and run the checks from a script. The pass and stop lines are the study's, fixed before the run.
- **Built only if step 1 passes and shows the gap:** an entry may carry one bounded `check` (`pattern` or `test`, with its text); `record_outcome` names the stored check instead of free text; lookups and `gov:` rows show the check and whether its latest outcome covers the current bytes.
- **A rule lint, read-only:** one report that lists rules with no link, rules whose check last failed, and two current rules linked to the same bytes.

Not in this change: a model that judges a rule, automatic promotion, automatic re-confirmation.

## Owner decision or guard

- **Go.** The study's own rule: start none of the three ideas until the owner says so.
- **Is an unlinked rule served?** Today `find_decisions` quotes a current decision whether or not it has a link, and saved requirements depend on that. The choices are: keep quoting it (today), quote it marked `unlinked` (decision-lookup-leads-to-code), or withhold it (the study). Withholding changes saved behavior and waits for the owner.
- **Who runs a check.** AGENTS.md: "Never run workspace code merely to index it." Foundry does not run tests. Whether it may evaluate a stored pattern over indexed bytes itself is the owner's choice; the default here is that a caller runs every check and reports it.
- **One record shared with Gapline.** The study proposes the same record shape as a Gapline expectation and leaves open which project owns the format. That waits for the Gapline study.
- **A stored-format step.** A `check` on an entry makes notebooks unreadable by an older binary. It would be batched with other one-way steps (owner, 2026-12-04).

Guards that stay: a rule whose link is not fresh is never quoted; nothing re-confirms a link automatically; an outcome is a caller's report, not Foundry's verification.

## Impact

- Step 1: a script and a results file outside Git; a receipt in `docs/validation.md`.
- If built: `src/task_context.rs` and its entry format, `src/mcp/tools.rs`, tests in `tests/task_context.rs`.
