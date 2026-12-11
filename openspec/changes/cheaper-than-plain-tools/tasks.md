# Tasks

Owner goal and rules, 2026-12-11 (proposal.md). Each milestone ends with a report and waits for the owner. Push, merge, deletion and new tools need the owner's word.

## M0. Measure

- [x] 0.1 Write ten tasks on rust-lang/rust `b940084d` (62,035 tracked files) with answer patterns checked against the checkout, the runner and the checks, and commit them before any run.
- [x] 0.2 Index a copy of the checkout with the `main` build and record the time, source count and store size.
- [x] 0.3 Run the 20 paired chats (Sonnet, same prompt and settings) and record per-task accuracy, requests, tokens and cost.
- [x] 0.4 Run `check.py`; record which checks fail today and what could not be measured. Report M0 and stop. Done: 10 of 10 correct in both arms, cost 1.20 times plain tools, seven of eight checks fail ([receipt](../../../docs/validation.md#foundry-beside-plain-tools-on-a-60739-source-repository--2026-12-11)).

## M1. Fewer tools

- [ ] 1.1 Plan the one-or-two-tool catalog as requirements in this change; rerun the ten tasks; report and stop.

## M2. One call answers

- [ ] 2.1 Plan the single call that returns code, callers, tests and the governing rule; rerun; apply the stop check (cost under 1.0 times plain tools, or report that "cheaper" is not reachable with this design and stop).

## M3. Replace grep

- [ ] 3.1 Plan and build Foundry as the search path; rerun; report and stop.

## M4. No context fatigue

- [ ] 4.1 Define the late-session and post-compaction protocol and write `fatigue.json` from it; plan and build the stable map in the cached prefix; report and stop.

## M5. Full benchmark

- [ ] 5.1 Add two more repositories and 20 more tasks; run the 60 paired chats; apply the pass rule; report.
