# Tasks

## 1. Checks first, and the two unknowns

- [x] 1.1 Write the default-surface comparison and show it fails today. Done 2026-12-13: `scripts/default-surface/compare.py`, 12 of 15 replies the same, exit 1 ([receipt](../../../docs/validation.md#the-branch-rebased-and-what-it-changes-by-default--2026-12-13)).
- [x] 1.2 Show on the installed Claude Code that a pre-edit hook's added context reaches the model, and where: one throwaway chat with a settings file whose hook prints a fixed marker, then find the marker in the chat's own record by position and count only. Done 2026-12-13 on Claude Code 2.1.340: the marker arrives with the first edit's result and the model quotes it; a hook that prints nothing adds nothing ([receipt](../../../docs/validation.md#the-edit-hooks-two-unknowns-and-its-failing-tests--2026-12-13)).
- [x] 1.3 Decide how the hook reaches a search index while an owner holds the store: the shared route of a running owner, or a read-only open of the index. Done 2026-12-13: the shared route. A direct open is refused (`store_busy`) whoever holds the store; a plain stdio server publishes no route (`owner_unadvertised`); through an advertised owner with its stdio bridge connected a read takes 7.3 ms, median of 20 ([receipt](../../../docs/validation.md#the-edit-hooks-two-unknowns-and-its-failing-tests--2026-12-13)).
- [x] 1.4 Add failing tests: an `Edit` event whose old text lies inside a linked definition prints the rule's entry ID and both callers within 2,048 bytes; an edit elsewhere in the same file, an edit to an unlinked file, a stale link, a `Bash` event and malformed input each print nothing and exit 0; a `find_decisions` candidate has no `code`. Done 2026-12-13: five tests, each failing for its own reason. The governed case is in `tests/mcp.rs` because it needs a running owner, the stale link is checked at the engine in `tests/task_context.rs`, and the silent cases are in `tests/cli.rs` ([receipt](../../../docs/validation.md#the-edit-hooks-two-unknowns-and-its-failing-tests--2026-12-13)).

## 2. Build

Built only on the owner's go, and only if 1.2 and 1.3 hold. Go given 2026-12-15 ("Yes, build", the build only). Done in `851c614` ([receipt](../../../docs/validation.md#the-edit-hook-built--2026-12-15)).

- [x] 2.1 Take `code` out of the `find_decisions` reply. Move the caller assertions of `a_linked_decision_names_its_callers_and_an_unlinked_one_says_so` to the hook's test with their expected values unchanged, and say so in the receipt. Done 2026-12-15.
- [x] 2.2 Build `foundry edit-hook` on `governing_entries` and the caller rows of `linked_code.rs`. Advice only; no permission decision; exit 0 on every path. The hook asks the owner through one read-only `task_context` operation, `edit_advice`, which the server accepts and the listed schema and description leave out: the listed schema names every operation and field, so listing it would change `tools/list`. Positions are those of the admitted snapshot; the hook reads no file. Done 2026-12-15. `edit_advice` is also refused to a chat, and the hook gives up on an owner after two seconds.
- [x] 2.3 `foundry connect --host claude-code` prints the hook's settings block with a matcher for the edit tools only, and only with `--http-port` and `--token-env`, because the hook reads through the shared owner. Done 2026-12-15. The command ends in `|| true`, so an older binary cannot refuse an edit.
- [x] 2.4 Rerun the comparison on the new build. It must report 15 of 15. Done 2026-12-15: 15 of 15, exit 0.
- [x] 2.5 Time the hook on the 3,364-source trial store: a silent edit and a governed edit, median of 20 each. Done 2026-12-15: 8.7 ms and 35.1 ms.

## 3. One rerun, lines fixed before it runs

The Foundry arm of the million-file formatter task, same prompts, between-turn change and frozen checks, the hook supplied through the trial's own settings file. One run is one sample. Task 1.3 showed the hook cannot read behind the plain stdio server the earlier runs used, so this run starts an advertised owner and hands the host its stdio bridge; the run's record says so beside every comparison with those runs.

- [x] 3.1 (Recorded 2026-12-16 in `runs/million-file-hook-2026-12-16/LINES.md`, SHA-256 `7e6ca11d…6a1905`.) Before the run, record these lines in the run folder and do not edit them afterwards.
  - Pass: the changed caller is named in the model's context no later than the result of its first write, with no request added for it; all seven frozen checks pass; whole input is at most 470,675 tokens, the linked-decision run.
  - Stop: fewer than seven checks pass, or whole input is above 532,194 tokens, the caller-list run. Then the hook is reported as failed and is not merged.
  - Between the two: reported as neither, with the numbers.
- [x] 3.2 (Owner, 2026-12-16: "Yes, run it once". Prepared; the first start was refused by the spend guard before any agent ran, because the terminal `claude` had signed out.) Run once. Report each measure beside the 2026-12-09 pair and the two 2026-12-12 runs, the hook's bytes per edit, and how many edits it stayed silent on. Ran 2026-12-16 on the third start: the pass line is met. The hook named `ByPosition.Less` with the first write, 7 of 7 checks pass, whole input 393,156; the hook spoke on one edit (2,002 bytes) and was silent on four ([receipt](../../../docs/validation.md#the-edit-hook-on-the-million-file-task--2026-12-16)).
- [x] 3.3 Say what was not measured: the ordinary arm is not rerun, and no second host is tried. Done in the receipt, with the changed server arrangement and the dependence on the agent's first edit.

## 4. Receipt

- [x] 4.1 Run `scripts/gates.sh` once and record the receipt in `docs/validation.md`. Review is in-session self-review. Ran 2026-12-15 on `851c614`: seven of eight gates exit 0. `pilot-test` failed on this Mac's unaccepted Xcode licence and passes on its rerun of 2026-12-16 on the same code.
- [x] 4.2 Ask the owner about the merge and, separately, about installing the hook. Merged 2026-12-16 on the owner's "Yes, merge" ([pull request 97](https://github.com/dwbimstr/context-foundry/pull/97), merge `b4f9e0f`). Installed on the owner's everyday setup 2026-12-17 ("Yes, install"; `docs/validation.md`).
