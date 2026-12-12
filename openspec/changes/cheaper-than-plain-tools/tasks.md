# Tasks

Owner goal and rules, 2026-12-11 (proposal.md). Each milestone ends with a report and waits for the owner. Push, merge, deletion and new tools need the owner's word.

## M0. Measure

- [x] 0.1 Write ten tasks on rust-lang/rust `b940084d` (62,035 tracked files) with answer patterns checked against the checkout, the runner and the checks, and commit them before any run.
- [x] 0.2 Index a copy of the checkout with the `main` build and record the time, source count and store size.
- [x] 0.3 Run the 20 paired chats (Sonnet, same prompt and settings) and record per-task accuracy, requests, tokens and cost.
- [x] 0.4 Run `check.py`; record which checks fail today and what could not be measured. Report M0 and stop. Done: 10 of 10 correct in both arms, cost 1.20 times plain tools, seven of eight checks fail ([receipt](../../../docs/validation.md#foundry-beside-plain-tools-on-a-60739-source-repository--2026-12-11)).

## M1. Fewer tools

Owner, 2026-12-11: "Yes, start M1".

Finding before the design: Claude Code defers every MCP tool's schema by default, however few the server offers, so each chat spends one model request loading Foundry's tools before its first call. A probe with the host's own always-load option removed that request (3 requests instead of 4 on `r02`) and put all seven schemas, about 1,700 tokens, into every request. A catalog of one or two tools can be loaded up front for a fraction of that.

- [x] 1.1 Failing test: `--tools search,context` lists exactly those two tools, each marked to load up front, with instructions that name no other tool; the default catalog carries no mark; three names, a repeated name and a name another flag removed refuse startup.
- [x] 1.2 Add `--tools` to `foundry mcp`: validate before the store opens, remove every other route, mark the rest, and build the instructions from the offered tools.
- [x] 1.3 Rerun the ten paired tasks with `--tools search,context` and run `check.py`. The M1 check (at most 2 tools) should pass; report every other check as it falls. Done: 10 of 10 correct in both arms, cost 0.99 times plain tools, 32 requests against 38; five checks pass and the M5 cost, M3 and M4 checks fail.
- [x] 1.4 Gates, receipt with per-task numbers, report M1 and stop ([receipt](../../../docs/validation.md#a-small-catalog-loaded-up-front--2026-12-11)).

Found in M1, for the owner: the host's first request is 75% of a single-question chat's cost, so the M5 cost check (0.7 times) cannot pass on single-question chats whatever M2 to M4 do. The check is unchanged.

Not in M1: `foundry connect` does not write the flag into a host configuration, and no installed owner uses it.

## M2. One call answers

Owner, 2026-12-11: "Yes, add it" (start M2, with a several-questions-per-chat run beside the existing checks).

- [ ] 2.0 Add `session_run.py`: the ten tasks asked five to a chat, one turn each, with rows in `run.py`'s shape so that `check.py` applies unchanged. Commit it before any run, then measure today's baseline with the M1 build.
- [ ] 2.1 Plan the single call that returns code, callers, tests and the governing rule; rerun; apply the stop check (cost under 1.0 times plain tools, or report that "cheaper" is not reachable with this design and stop).

## M3. Replace grep

- [ ] 3.1 Plan and build Foundry as the search path; rerun; report and stop.

## M4. No context fatigue

- [ ] 4.1 Define the late-session and post-compaction protocol and write `fatigue.json` from it; plan and build the stable map in the cached prefix; report and stop.

## M5. Full benchmark

- [ ] 5.1 Add two more repositories and 20 more tasks; run the 60 paired chats; apply the pass rule; report.
