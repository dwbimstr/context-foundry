# Proposal: cheaper-than-plain-tools

## Why

Owner goal, 2026-12-11: "make Context Foundry beat plain tools (grep/ripgrep + file reads) on huge repos", meaning repositories of 50,000 or more source files. "Better" is the same or higher task accuracy, no late-session or post-compaction quality loss, and total cost per task at or under 0.7 times plain tools. "We must exceed plain tools, not just match them. Our headline is 'cheaper'."

What was known when the goal was set:

- The owner's summary: Foundry costs about 2.5 times plain tools, and on the million-file task it made 26 model requests against 15. The recorded whole-task comparison of 2026-12-08 has the same shape: 10 model requests against 6, and cache reads account for 190,471 of the 196,424 extra input tokens ([receipt](../../../docs/validation.md#whole-task-inputs-for-the-editorial-closeout--2026-12-08)). The cost is extra round trips that re-read the conversation, not large replies.
- Foundry had never been compared with grep on a real repository of 50,000 or more files. The last comparison used a store scoped to 3,364 sources.

## What Changes

The owner's design principle: "Remember where things are and what governs them, not the content." A small, stable repository map (top-level areas, key symbols, owners and rules) sits in the cached prompt prefix so that the model stops guessing where to look. The map grows from finished tasks and the rest fades.

The work is six milestones. Each ends with a report to the owner and waits for the owner's word.

| Milestone | Outcome | Check in `scripts/cheaper/check.py` |
|---|---|---|
| M0 Measure | A store on one public repository of 50,000 or more files; accuracy, model requests, input, output and cache tokens and dollars per task for Foundry and for plain tools | every task ran in both arms |
| M1 Fewer tools | The server offers one or two tools instead of the full catalog | the Foundry server offers at most 2 tools |
| M2 One call answers | One call returns the code, its callers, its tests and the governing rule | median model requests per Foundry task at most 3; total cost under 1.0 times plain tools |
| M3 Replace grep | Foundry is the search path, not a tool beside grep | no Grep, Glob or Bash call in the Foundry arm |
| M4 No context fatigue | Quality stays flat late in a long session and after compaction, using the stable map in the cached prefix | late-session and post-compaction accuracy at least the fresh-session accuracy |
| M5 Full benchmark | 3 repositories (one of 50,000 or more files), 30 tasks, 60 paired runs, same model and settings | accuracy at least plain tools on every repository and total cost at most 0.7 times plain tools |

**Stop check after M2.** If Foundry's total cost is still 1.0 times plain tools or more, the report says that "cheaper" is not reachable with this design, and the work stops.

Outcome, 2026-12-11: the check failed. With `find` the Foundry arm cost 1.05 times plain tools on single-question chats, and the same as plain tools after each chat's first request. The work stopped after M2 ([receipt](../../../docs/validation.md#one-find-call-beside-plain-tools--2026-12-11)). The owner closed the cost program the same day ("Yes, close it"): M3 to M5 will not be built under this change, and `--tools` and `find` stay unmerged. They reached `main` on 2026-12-16 with [pull request 97](https://github.com/dwbimstr/context-foundry/pull/97) and were removed the same day (owner, "Remove them"); the `mcp-server` requirements of this change went with them, and the code stays on the branch `experimental/cheaper-than-plain-tools`.

Reopened for one test, 2026-12-12 (owner: "Yes, test idea 1"): certified answers on `find`, with the pass and stop lines of the novelty study's first week. M3 to M5 stay closed. The test is planned in tasks.md § C. Outcome, 2026-12-12: no planted caller was falsely certified absent, and the searches after a certified reply did not fall (5 before, 6 now), so the pass line is not met ([receipt](../../../docs/validation.md#certified-answers-on-find--2026-12-12)).

M0 changes no product behavior. It adds the tasks, the runner and the checks, and records the baseline. Each later milestone adds its own requirements to this change before it is built.

## Owner decision or guard

The owner's rules for this work (2026-12-11):

- "Write the benchmark checks first and show they fail today; don't edit them to pass."
- "Report per-task numbers, not just averages. Say what you couldn't measure."
- "Work on a branch. Ask me before you push, merge, delete anything or install new tools."
- "Stop and report after each" milestone.
- After M1: "Yes, add it". From M2 on, a run that asks several questions per chat is measured beside the single-question run, because the host's first request is 75% of a single-question chat's cost. The checks are unchanged and both runs are reported.

A retrieval change inside a milestone still needs the frozen G2 run and its enable rule (AGENTS.md). The benchmark's paired chats are paid model runs; M0 is the run the owner asked for, and each later run is named in that milestone's report before it starts.

## Impact

- New: `scripts/cheaper/tasks.json`, `run.py`, `session_run.py` and `check.py`. Results, transcripts and stores stay outside Git under `runs/cheaper-2026-12-11`.
- New capability `plain-tools-comparison`.
- M1 modifies `mcp-server`: `foundry mcp --tools NAME[,NAME]` serves a catalog of one or two tools that the host is asked to load up front. The default catalog does not change. Removed 2026-12-16.
- M2 to M4 will modify `mcp-server` and `cited-retrieval`; those deltas are written when each milestone is planned.
