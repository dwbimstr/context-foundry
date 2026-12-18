# Tasks

## 1. Failing test first

- [ ] 1.1 In `tests/mcp.rs`, one Git repository with a primary checkout, a linked worktree and an unrelated clone, the rule linked as in the existing hook test. Through `--worktree-of`, with a running owner: an identical file names the rule and both callers as `same`; a caller moved by an inserted line is `moved` with its new line; an edited caller is `changed` with no line; a duplicated caller is `ambiguous`; a deleted caller file is `missing`; a target whose linked span changed is silent. Silent with exit 0: the unrelated clone, the same worktree through `--shared-owner`, a symlink in the worktree pointing outside it, and a stopped owner. No primary handle appears in any worktree reply. The primary route's reply is unchanged.

## 2. Build

- [ ] 2.1 `edit_advice` with `probes`.
- [ ] 2.2 The worktree hook: association check, local probe check, printed shape.
- [ ] 2.3 Document the worktree hook setting in `docs/deployment.md`.

## 3. Check on the real project

- [ ] 3.1 On a disposable copy of the everyday store, with the new build as its owner on its own port, run the hook from this project's linked worktree for `src/store/lifecycle.rs`, and from the primary checkout. Record states, bytes and time.
- [ ] 3.2 Rerun the December 17 Oughtline hook check unchanged, and add one that tells honest worktree evidence from the primary's handles passed through.

## 4. Land it

- [ ] 4.1 Local gates and a receipt; push the branch once green (owner, 2026-12-17). Merge and installation each wait for the owner's word.
