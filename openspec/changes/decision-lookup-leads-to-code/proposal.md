# Proposal: decision-lookup-leads-to-code

**Reply part withdrawn on 2026-12-15** by [callers-arrive-at-the-edit](../callers-arrive-at-the-edit/proposal.md): a lookup reply carries no `code`, and the callers are printed beside an edit instead. Do not archive this change's `decision-recall` delta into the specs.

## Why

In the million-file formatter task of 2026-12-09 the Foundry arm found the governing rule on its second call, in 1,077 bytes, and then spent the rest of the opening looking for the code the rule governs: a 15,290-byte `context` reply led by an unrelated file, two plain-sentence `search` calls that returned neither needed file, and native grep. It saw the changed caller only after its first write. The pair used 746,061 input tokens against 309,679 for the ordinary arm (run record `runs/million-file-2026-12-09/task/RESULTS.md`, kept outside Git).

A replay on 2026-12-09 shows why wording could not have got it there ([receipt](../../../docs/validation.md#needle-lookups-in-the-million-file-checkout--2026-12-09)):

- The lookup's candidate for that rule carries `"source_links": []`. The trial saved the decision without a link to its comparator, so Foundry had no code to name.
- The rule's own text, sent to `context`, returned neither `token/position.go` nor `printer/nodes.go` on a 3,364-source store or a 52,407-source one. The rule says "compares positioned locations by line, then column"; the code says `func (p Pos) Before(u Pos) bool`. They share almost no words.

A candidate whose entry has a link already returns the link's handle and whether it is fresh. What is missing is a real task that uses that route, the callers of the linked code, and a plain statement when no code is linked.

## What Changes

- **Step 1, no product code:** rerun the matched pair with the decision linked to its comparator by one `cite_source`, same prompts and checks. This shows whether the link alone gets the changed caller checked before the first write and what it does to whole-task tokens.
- A `find_decisions` candidate with a fresh link lists up to four callers of the linked definition, each a current handle with its line, labelled as a compiler reference when one was imported for this snapshot and as a syntax candidate otherwise (the distinction `diff_impact` already makes).
- A candidate with no link says so with `"code": "unlinked"`, so a reader knows a search is needed and an operator knows a citation is missing.
- The read-only guidance stops growing: `READ_ONLY_CODE_RESUME` asked the agent to re-retrieve callers before editing, and in the matched pair the agent still saw the caller after its first write. Where the reply names the callers, that sentence is removed. It exists only on `codex/million-file-workflow`, so this branch had nothing to remove.

Not in this change: what a rule withheld for a stale link shows. `withheld` already names it without its text, and that guard stays.

## Owner decision or guard

- **Who builds it.** The report that prompted this change names it as the next goal of the Codex session on `codex/million-file-workflow`. It was built on `experimental/cheaper-than-plain-tools` on 2026-12-12 (owner: "Yes, build it"); the [receipt](../../../docs/validation.md#callers-on-a-found-rule--2026-12-12) has the result.
- **Where callers come from** when no compiler references were imported: syntax candidates by name can include namesakes (the task had JSON namesakes to exclude). The reply labels them and lists the nearest directory first; the owner may prefer no callers to unresolved ones. In the 2026-12-12 rerun the fourth caller listed was a Chromium namesake.
- **Whether a link saves its callers.** Saying "this caller changed while you were away" needs the caller handles saved with the link, which is a stored-format step. This change does not save them; it lists the callers as they are now.

Guards that stay: a rule whose link is not fresh is never quoted; the candidate list, `matching` and `stale_omitted` do not change; replies stay inside the `task_context` size cap.

## Impact

- `src/task_context/connections.rs` (`find_decisions` candidates), the reference lookup it calls, `src/mcp/tools.rs` (guidance text removed).
- Tests in `tests/task_context.rs`.
- No stored format change.
