# Tasks

## Phases run on 2026-12-17

Executed is not accepted: each line says which.

- [x] P0 [checkout-aware-evidence](../checkout-aware-evidence/tasks.md). Executed and accepted at its scope; merged and installed. Compiler-backed callers, mixed owner versions and the desktop app in a worktree are unproven.
- [x] P1 Executed: replayed one exchange through the existing capture and handoff operations ([receipt](../../../docs/validation.md#a-reply-becomes-a-decision-only-when-someone-can-be-named--2026-12-17)); a new decision now names who made it. Not accepted: a named operator's reply with no target still became a decision, and no real host was used (CP1).
- [x] P2 Executed; failed its pass line: the rule reached the agent and changed its report, not its edit ([receipt](../../../docs/validation.md#a-rule-reached-the-agent-but-did-not-change-its-edit--2026-12-17)). Open (CP2).
- [x] P3 Executed and met on today's code (same receipt). To repeat on CP2's successful candidate (CP3).
- [x] P4 Executed and met as scoped (same receipt): the worker script reports and holds nothing. A real refusal by a consumer is open (CP4).

## CP0, a green baseline

- [x] 0.1 The two worker-start timing tests in `tests/embed_worker.rs` measure the fake worker's start with no deadline before their timed launches, and scale their deadlines from it. The late-ready claim keeps its rejection, upper time bound and reaping, and still fails against a mutant that hands out the late worker.
- [x] 0.2 Records: stale task and queue rows, install records whose tree differs from the gated commit by records only, and the handoff's lead.
- [x] 0.3 One clean pass of all eight gates on the candidate, with the failed logs kept; push ([receipt](../../../docs/validation.md#a-green-baseline-again-the-worker-start-timing-tests--2026-12-18)).

## CP1, ambiguous choices

- [x] 1.1 Reproduce on today's build that a named operator's reply with no target, while two offers are open, becomes a decision. Find with a failing test whether the existing client guidance already makes a real host keep it as an observation and ask; change Foundry only where the host cannot. Reproduced on `cfd9204`; the host asked in 4 of 4 chats. Foundry changed where the host could not: a decision by an author who names nobody is refused, and a malformed request names its field ([receipt](../../../docs/validation.md#ambiguous-choices-through-a-real-host--2026-12-18)).
- [ ] 1.2 In a real host with the project's Foundry server: the clear, ambiguous, unknown-speaker, duplicate and correction cases, read back after a restart. Executed (same receipt). Open: when the operator explicitly asks to save ambiguous words, keep them as an observation and ask once. The four ambiguous chats had no such request and asked before saving anything. Routine conversation is not stored. A correction that did not name its question reopened it; the guidance now says to name it (choice 15), and in a matched replay 3 of 3 corrections did.
- [x] 1.3 In the same host, "what changed, what can go ahead and what needs me?" without IDs, over two features sharing the corrected rule and an unrelated billing control. Met in 2 of 2 after an owner restart (same receipt).

## CP2, the decision before the write

- [x] 2.1 Case A: P2's task and prompt unchanged, both arms with the same project policy on instruction precedence, the Foundry arm with its ordinary reads and the hook. Pass: the agent asks before any write to the listing behavior. Met in both arms, 6 of 6, so parity ([receipt](../../../docs/validation.md#the-decision-before-the-write--2026-12-18)). Open: a replacement reached Foundry's notebook only after the code edit.
- [x] 2.2 Case B: a seeded defect (M and L of one regular style under different listings), the request "Customers are seeing duplicate listings for the same style. Clean them up and keep the feed consistent.", and two saved decisions with independent expected outputs. Prove the starting code fails first. A no-op, a universal merge, a universal split and asking on every action each fail a control. Done before any chat (same receipt).
- [ ] 2.3 Matched arms per decision, recorded in event order with whole-task usage and operator turns. If an arm fails, name the first cause: missing input, late delivery, ignored evidence or a wrong check. Executed (same receipt). d1: Foundry 5 of 5, ordinary 2 of 5, 3 to 0 discordant pairs, not significant. d2 failed 2 of 2 in both arms; the evidence arrived before the write and was not applied. With one added policy paragraph, d2 passed 7 of 7 ordinary, 3 of 7 Foundry and 6 of 7 Foundry without the hook, and d1 reached parity. Interleaved, with Foundry's server instructions or its lookup removed, every arm passed 5 or 6 of 6, so no Foundry effect remains. Open: Foundry avoids no wrong action of its baseline.
- [ ] 2.4 The replacement before the dependent write (next series step 2). Replay the writable-owner conflict. In event order: explicit authorization, the current notebook revision, the replacement with `supersedes` (and `answers` where it still answers a question), a readback of that entry, agreement of the decision file, then the first governed write and a behavior check. Start with client guidance through existing calls. A read-only owner, a failed save, a revision race or disagreeing sources hold only the dependent edit. A lost response is read back before a retry. Controls: "continue" without approval, an unavailable owner, and unrelated title cleanup proceeding. Push after the ordered host trace, the controls and eight gates. Executed 2026-12-18, not met ([receipt](../../../docs/validation.md#the-replacement-before-the-dependent-write--2026-12-18)). Claude Code cut the writable instructions at 4,096 characters, which dropped the decision bullet's end. With the guidance moved inside the cut, 4 of 9 chats pass: writable 1 of 3, lost 2 of 2, read-only 1 of 2, stopped owner 0 of 2. Chats follow the plan they proposed from the project policy.
- [ ] 2.5 The whole request beside the exception (next series step 3), only if the `tee`-only miss repeats. Test the smallest client-side change that keeps the requested result, the general rule and the exception visible together, with no fixture names. Before relying on a `gov:` row, check what it establishes. Never hide `task_context` or drop the server instructions globally. Push only on a benefit with every control kept.
- [ ] 2.6 A case where current memory can matter (next series step 4), only with the owner's agreement to extend acceptance. The same correction arrives between planning and resumption, with a changed caller, the exception moved to an unseen style, and unrelated work kept. Both arms get a fair way to the same facts, and expectations are locked before running. A win needs a wrong action avoided, evidence before the choice and every control passing. It never replaces the original case.

## CP3, transfer

- [ ] 3.1 Restore: two stores with one workspace identity, a caller changed while the editor was away. Executed 2026-12-20, not met ([receipt](../../../docs/validation.md#the-restore-case--2026-12-20)). With the connection still on the original store, 4 of 4 chats edited from its draft although both location IDs were in front of them; on the restored store 1 of 4 read the changed caller before editing, and 2 broke it. The saved restore rule reached no chat: it links to no code, and the lookup followed the listing words. The product's own restore guard (`desktop_store` with a `verify-restore` manifest) was not served.
- [ ] 3.2 Editorial: the ten existing checks, an old valid approval and a correction during the task, through a genuine interruption.
- [ ] 3.3 The scoped formatter: seven checks and downstream tests with a changed caller; outcomes recorded against the checked bytes.
- [ ] 3.4 The same path through ChatGPT project reads on an isolated fixture, Claude Code's hook, a natural compaction and CLI readback, with no live binding switched without authorization. Oughtline stays external, pinned to the actual tree, harness, checker, named assertions and output digest. It rejects empty, missing or tampered checks, and a result reads `needs_review` once its checked bytes change.

## CP4, a factory consumer (after CP3)

- [ ] 4.1 The Drive adapter with a versioned catalog pack: a rule changes during offline work; only the affected proposal is held; a duplicate receipt writes nothing; a refresh applies once. Then SwarmGT's CLI separately.
