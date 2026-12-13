# Proposal: callers-arrive-at-the-edit

## Why

The owner asked on 2026-12-13 to revisit what the commits on `experimental/cheaper-than-plain-tools` were for, starting with a rebase, and to find a different approach that does not regress behavior ([record](../../../docs/validation.md#the-branch-rebased-and-what-it-changes-by-default--2026-12-13)).

The commits asked two questions. Can Foundry cost less than grep and file reads? Does finding a rule lead the agent to the code it governs before it writes? Every build answered in the same shape: put more into a reply and count on the agent to ask for it and act on it.

| Build | What the reply gained | What the agent then did |
|---|---|---|
| `--tools`, a small catalog | Two tools loaded up front | Cost 0.99 times plain tools |
| `find`, one call | Code, callers, tests and owners together | Cost 1.05 times plain tools |
| Certified answers | "This caller list is complete" | Searched as often as before (5 before, 6 after) |
| A linked decision | Handles of the governed code | Read the changed caller only after its first write |
| Callers on a found rule | The changed caller by name | Never opened it before writing; 6 of 7 checks |

My reading, not a measurement: the agent decides when to ask and what to open, and a fuller reply does not change that. The one step it cannot skip is its own write.

Two things already exist for that step. `foundry session-hook` hands a task's view to Claude Code after a compaction, through a host hook that prints nothing on any other event. `governing_entries` goes from a span of code to the current rules linked to it. And one owner decision already points here: on 2026-11-30, choosing the T006 design, the owner asked for "one reminder before an edit and one case that should stay silent" (everyday store, task `t006-pilot-design`, entry `bundled-design`).

The same day's comparison of `main`'s build and this branch's build, on one store with the same 15 requests, shows where the branch regresses a caller who asked for nothing new: 12 replies are byte-identical and the three `find_decisions` replies grew from about 1,500 to about 3,300 bytes, all of it the `code` field.

## What Changes

- **The lookup reply goes back to `main`'s bytes.** `find_decisions` no longer carries `code`. The comparison in `scripts/default-surface/compare.py` is the check: it fails today on 3 of 15 replies and must report 15 of 15.
- **The caller list moves to the edit.** A new `foundry edit-hook` reads one host event for a file edit. When the edited text overlaps a definition that a current rule links to, it prints the rule's entry ID, author and a bounded quote, and up to four callers of that definition with handle, line and basis, in at most 2,048 bytes. It uses the caller code built on 2026-12-12 (`src/task_context/linked_code.rs`).
- **It is silent otherwise.** For any other file, tool or event, a stale link, unreadable input or a store it cannot reach, it prints nothing and exits 0. A quiet hook adds nothing to the conversation.
- **It advises and never blocks.** It returns added context only, never a permission decision.
- `foundry connect --host claude-code` prints the hook's settings block beside the session hook's, to be merged by hand.
- One rerun of the million-file formatter task with the hook in the trial's settings file, measured against lines fixed in the tasks before the run.

Not in this change: `find`, `--tools` and the scope line. The comparison shows they are silent unless a launch asks for them, so they neither need this change nor block it; merging them stays owner choice 5.

## Owner decision or guard

- **Advise or hold.** The host's documentation says added context from a pre-edit hook reaches the model beside the edit's result, so the callers arrive with the first write, not ahead of it. Holding the first write until the callers are read would need the hook to deny the edit once. Recommended: advise. An installed guard says Foundry advises and never decides, and a denied edit costs a request.
- **What becomes of `"code": "unlinked"`.** It leaves the reply with the rest of `code`. An unlinked rule produces no hook output, so nothing tells an operator that a citation is missing. Recommended: accept that here; `render` already shows a rule's `source_links`.
- **Installing the hook** in the everyday Claude Code settings is host configuration and needs the owner's word. Until then it runs only from a trial's own settings file.

Guards that stay: a rule whose link is not fresh is never quoted, by the lookup or by the hook; Foundry runs no check and no workspace code; nothing re-confirms a link automatically; every default reply on `main` stays as it is.

Known limits, stated before building:

- Only hosts with a pre-edit hook get this. Claude Code documents one. Codex, OMP and the ChatGPT desktop have none known here; there the callers stay reachable through `diff_impact` and `context`, as on `main`.
- A one-shot command opens no search index and cannot open a store a server holds, so the hook reads through a running owner, as `session-hook --shared-owner` does. Task 1.3 showed this on 2026-12-13: behind a plain stdio server the hook can read nothing and stays silent, so `connect` prints it only with `--http-port` and `--token-env`, and the rerun must start an advertised owner where the earlier runs started a plain stdio server.
- Delivery was observed once, on Claude Code 2.1.340 in print mode (task 1.2, 2026-12-13): the hook's text arrives with the first edit's result, after the edit was issued. Other versions, an interactive chat and a subagent's edits are not observed.
- The hook runs on every edit and adds a process start to each. Task 2.5 measures it.

## Impact

- `src/cli.rs` (new `edit-hook`), `src/bootstrap.rs` (`connect` prints the block), `src/task_context/connections.rs` (no `code` on the reply), `src/task_context/linked_code.rs` (called from the hook).
- `tests/cli.rs`, `tests/mcp.rs`, `tests/task_context.rs`; `scripts/default-surface/compare.py` (already added).
- No stored format change and no change to the served tool list: the owner's read for the hook, `edit_advice`, is accepted but not listed.
