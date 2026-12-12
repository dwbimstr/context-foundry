# Proposal: priced-place-map

## Why

The novelty study of 2026-12-11 (idea 3, "A priced map in the cached prefix") proposes a byte-stable map of 20 to 40 places, about 2 KB, that the model reads once in its cached prefix so that it lands on the right place without a search. The map is counted only from git co-change and finished task trails, and a place stays only while the requests it saves outweigh the bytes it costs on every request. The owner pasted the study's full record on 2026-12-12. Nothing here is built, and none of it starts without the owner's go.

This is cost work. The cost program was closed on 2026-12-11 ([tasks](../cheaper-than-plain-tools/tasks.md)), and its M4 named "the stable map in the cached prefix" as a mechanism that will not be built under it. Three measurements on rust-lang/rust put the Foundry arm at about the cost of plain tools once the first request is set aside, and the one test run since (certified answers) did not reduce searches ([receipt](../../../docs/validation.md#certified-answers-on-find--2026-12-12)). A map attacks the number of requests, which those runs did not change; whether it does is unmeasured.

Checked on 2026-12-12: nothing in `src/` or `docs/` reads git history for co-change, and the place-map preregistration the study cites is unsigned.

## What Changes

- **Step 1, no product code:** the missing-principle study's experiment on rust-lang/rust, with cache reads priced. From 2,000 past commits, hold out 200. Three arms predict the places a held-out commit touches: bare, map and lexical. The thresholds are the earlier study's and are fixed before the run.
- **Built only if step 1 passes:** a command writes the map from co-change counts and Foundry's own finished task records, in a fixed order with stable ids and no timestamps; a launch option serves it in the server instructions; it changes only between sessions; a place that does not earn its bytes leaves the map and stays in the store.

Not in this change: a model that predicts places, compression of replies, any tool beyond the two the small catalog already offers.

## Owner decision or guard

- **Go, and reopening cost work.** The owner closed the cost program. Starting this is a decision to reopen it for one more test.
- **Sign the preregistration.** The experiment's arms, thresholds and kill line are in an unsigned Claude Doc. They are the owner's to confirm before a run.
- **Reading git history.** Foundry indexes working files today. Counting co-change reads `.git`, which is a new input; the owner decides whether a store may hold it.
- **Task trails.** Only Foundry's own records of finished tasks count. Host session transcripts stay out.
- **Instruction size.** The small catalog (M1) exists to make the first request small. A 2 KB map adds to every request; the price test has to cover that.

## Impact

- Step 1: scripts and results outside Git; a receipt in `docs/validation.md`.
- If built: a new command in `src/cli.rs`, `src/mcp.rs` (instructions), a test for byte stability.
