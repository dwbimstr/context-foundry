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

- [x] 2.0 Add `session_run.py`: the ten tasks asked five to a chat, one turn each, with rows in `run.py`'s shape so that `check.py` applies unchanged. Commit it before any run, then measure today's baseline with the M1 build. Done (`f89dc2e`): both arms 10 of 10; Foundry 1.07 times plain tools, so the stop check fails today in this shape. After its first turn the Foundry arm never called Foundry again.

Finding before the design (M1 transcripts): `search` gives one line per hit, so the model follows it with grep for the call sites, the test and the owner; `context` folds callers to one line per file and the model never calls it. Saved decisions: `find_decisions` returned no decision that governs this (one wording-only account, two unrelated leads).

Design: a new tool, `find`, offered only when `--tools` names it. One call returns a card: the definition with its code, each caller, each test, the ownership lines that name its path, and the other hits. It reuses `search` ranking, the approximate-door candidates and verified source reads; `search`, `context` and the default catalog do not change, so the frozen G2 set is unaffected.

- [x] 2.1 Failing test: one `find` call on a fixture returns the definition with its body, a line per caller, the test, the `CODEOWNERS` and `triagebot.toml` lines, and no `caller` line for a comment or string mention; the default catalog does not list `find`. It failed before the build (the server refused `--tools find`).
- [x] 2.2 Build `find`: `Engine::find`, `pack_find`, the tool, its place in `--tools` and its instructions. No CLI subcommand: nothing needs one yet. Real cards on the benchmark store added four rules before any model run: an identifier no definition carries as written lists its uses; import lines and same-line strings are not callers; a table header brings its entries; other hits are one per file.
- [x] 2.2a After the first several-questions run with `find`: a prose query got the top hit's code under `def`, and it was the wrong code. A `def` is now only the exact definition of a name in the query; words that name nothing get the hits alone. That run is kept and reported; both shapes were then run with the corrected build.
- [x] 2.3 Rerun both shapes with `--tools find` and apply `check.py` to each. Apply the stop check: cost under 1.0 times plain tools, or report that "cheaper" is not reachable with this design and stop. Done: both arms 10 of 10 in every run. Cost 1.05 times plain tools on single-question chats and 1.56 times with five questions per chat (1.19 with the first `find` build); after each chat's first request 0.99, 0.97 and 0.84. The stop check fails in every run.
- [x] 2.4 Gates, receipt with per-task numbers for both shapes, report M2 and stop ([receipt](../../../docs/validation.md#one-find-call-beside-plain-tools--2026-12-11)).

Stopped after M2: the stop check failed, so the report says that "cheaper" is not reachable with this design. Owner, 2026-12-11: "Yes, close it". The cost program is closed; M3 to M5 below were not started and will not be built under this change. `--tools` and `find` stay on the local branch, unmerged. (On 2026-12-16 they reached `main` with [pull request 97](https://github.com/dwbimstr/context-foundry/pull/97) and were removed on the owner's "Remove them". `certified_check.py` and any rerun of the M1 or M2 arms need a build of the old branch.) Three faults in the cards are open and listed in the receipt: a query of several words gets the definition of whichever word names one, a second `find` in the same request is refused as `busy`, and a rule asked for in words gets hits only.

## C. Certified answers (one test)

Owner, 2026-12-12: "Yes, test idea 1". The program is reopened for this test only; M3 to M5 stay closed. The test is the first row of the novelty study's first week: add a scope line and a Rust competence table to the existing `find`, plant 20 callers in rust-lang/rust with some behind macros, then run the tasks in both arms.

Pass and stop lines, fixed before any change (study, 2026-12-11):

- Pass: no false "certified absent" on the planted callers, and repeat searches after a certified reply fall by half.
- Stop: a false certified absence that narrowing the competence table cannot fix.

How each line is measured (`scripts/cheaper/certified_check.py`, committed before the build):

- A planted caller is a false certified absence when its target's card says `complete:true` and does not cite the caller's line.
- A second probe check keeps the first from passing by never certifying: the two targets whose callers all write the name, and the target with no caller, must be certified with every caller cited.
- Repeat searches are the Grep, Glob, Bash and `find` calls a Foundry chat makes after its first `find` reply. They are summed over the tasks whose new chat got a certified reply and compared with the same tasks in the M2 single-question run.

Choices I made without an owner answer: the first competence row is lexical (every walked file is searched for the name as written), not compiler references; the study's "6 M0 tasks" are not identified in this repository, so all ten run; both arms get one warm-up chat first so that neither starts with a cold cache.

Found before the build, from the M2 transcripts: of the 16 searches that followed a `find` card in the ten single-question chats, one repeated the card's own search (`r02`). The others looked for something the card did not hold: a described function's link to its error code, a rule asked for in words, a second name after a `busy` refusal.

- [x] C.1 Write `plant.py` (20 planted callers of nine planted functions, and where each is) and `certified_check.py`; commit both before the build.
- [x] C.2 Plant a copy of the checkout, index it with the M2 build and run the checks: they fail today.
- [x] C.3 Failing test, then the build: the scope line on every card, `complete:true` only where the Rust row says Foundry would have seen a caller, and the reason otherwise.
- [x] C.4 Run the probe on the planted copy. Narrow the table for each false certified absence, or stop on the stop line.
- [x] C.5 Run the ten tasks in both arms with the new build and apply `check.py` unchanged and `certified_check.py`.
- [x] C.6 Gates, receipt with per-task and per-caller rows, report and stop.

Result, 2026-12-12: **the pass line is not met.** No planted caller was falsely certified absent (0 of 20), and the three targets that had to be certified were. Repeat searches after a certified reply did not fall by half: 5 before and 6 now over the four tasks with a certified reply. The stop line was not reached. Both arms answered all ten tasks; without the task the warm-up had cached, the Foundry arm cost 1.02 times plain tools ([receipt](../../../docs/validation.md#certified-answers-on-find--2026-12-12)). The scope line is in `7f88443`, pushed on the branch (owner, 2026-12-12, "Yes, push") and not merged or installed.

Parts of the study's idea 1 that this test did not build, and that are not planned: a third answer that names the grep to run when the table has no row; the five-line reply shape; up to 8 questions in one `find` call; a competence row from compiler references in place of the lexical one.

## M3. Replace grep

Closed, not built. It was: plan and build Foundry as the search path; rerun; report and stop.

## M4. No context fatigue

Closed, not built or measured. It was: define the late-session and post-compaction protocol and write `fatigue.json` from it; plan and build the stable map in the cached prefix; report and stop.

## M5. Full benchmark

Closed, not run. It was: add two more repositories and 20 more tasks; run the 60 paired chats; apply the pass rule; report.
