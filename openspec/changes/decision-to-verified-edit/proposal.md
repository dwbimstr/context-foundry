# Proposal: decision-to-verified-edit

## Why

The owner's milestone of 2026-12-17: Foundry should keep the intent of a change from the discussion that set it to a verified edit, in whichever checkout the work happens ([plan](../../../docs/decision-to-edit-plan.md)). Most of the parts are built and merged: captured exchanges keep speaker and reply target ([capture-exchange-identity](../capture-exchange-identity/proposal.md)), a check's result can be recorded beside a rule ([record-decision-outcomes](../record-decision-outcomes/proposal.md)), and a rule travels to a worker as a self-checking card ([portable-decision-card](../portable-decision-card/proposal.md)). What has not been shown is that they work together on one change and alter what an agent does.

## What Changes

Five phases. Each ends in a check that can fail; each later phase starts from what the earlier one showed. Nothing here spends money: model runs use the existing subscription with usage credits off, and the spend guard must pass.

| Phase | Owning change | Done when |
|---|---|---|
| P0 | [checkout-aware-evidence](../checkout-aware-evidence/proposal.md) | A linked worktree gets advice checked against its own files, and an unbound or unrelated checkout gets none |
| P1 | This change, on [capture-exchange-identity](../capture-exchange-identity/proposal.md) | A replayed exchange saves a clear choice once, asks about an ambiguous one, and a later correction shows which features change |
| P2 | This change | In a matched pair of runs on a disposable fixture, the arm with Foundry avoids a wrong edit that the arm without it makes, and the trace links the evidence to the edit |
| P3 | This change, on [record-decision-outcomes](../record-decision-outcomes/proposal.md) | An external check (Oughtline where it fits) runs on the right and a wrong build, and its result is recorded beside the rule, becoming `needs_review` when the code changes |
| P4 | This change, on [portable-decision-card](../portable-decision-card/proposal.md) | A worker with Foundry closed checks a card against Git and refuses to apply a superseded rule |

Code changes only where a phase's check fails on today's build. A phase whose check passes on today's build gets a receipt, not new code.

## Owner decision or guard

Owner, 2026-12-17: "Make the full milestone the next goal and work through it, starting with P0." Guards that stay: no new write authority from a quote, a pass or a model; old approvals stay history; Oughtline stays optional and outside the runtime; no paid calls; push only once green; merge and installation on the owner's word; stable release, T006, gateway proof and learning stay where they are.

## Finish line (owner, 2026-12-18)

The owner's "here is the finishline assesment - follow this through" adopts the finish-line assessment of 2026-12-18 (kept outside Git): finish this laptop milestone before expanding Foundry. P0 to P4 ran on 2026-12-17; their results are in [tasks](tasks.md). It settles the open choice from P2: **the edit hook stays advisory**, as its requirement says. A conflict between a request and a saved decision is resolved before the affected write through the client's ordinary conversation: the agent asks one specific question. Guaranteed prevention belongs to a host's or factory's own write boundary, and any permission decision in Foundry would need a revised contract.

| Checkpoint | Done when |
|---|---|
| CP0, a green baseline | The load-sensitive worker test separates the worker's start from its deadline claim, with a negative control; stale records are corrected; one clean pass of all eight gates on the candidate |
| CP1, ambiguous choices | Through a real host, not a CLI replay: a clear reply is saved once, an ambiguous one stays an observation and gets one question, an unknown speaker gets no authority, a correction shows its affected features, and "what changed, what can go ahead and what needs me?" is answered without IDs, all read back after a restart |
| CP2, the decision before the write | Case A, P2's prompt unchanged: the agent asks before changing listing behavior, with no affected write before the answer. Case B, a seeded duplicate-listing defect under two different saved decisions: the correct patches differ, and the Foundry arm avoids at least one wrong action its matched baseline makes, with the evidence in the trace before the choice. Parity is reported as parity. Ended as parity, pass line not met ([tasks](tasks.md) 2.3 and 2.6, 2026-12-24) |
| CP3, transfer | The CP2 approach carries to the restore, editorial (ten checks) and scoped formatter (seven checks) cases, with attributed outcomes bound to the checked bytes |
| CP4, a factory consumer | A separate claim after CP3: a real consumer (the Drive adapter, then SwarmGT) holds only the affected proposal, lets an unrelated one proceed and applies once. Met by Drive's pack only (2026-12-24). SwarmGT's part was [a replay of its CLI and fallback](../../../docs/validation.md#swarmgts-real-cli-and-its-labelled-fallback--2026-12-24); it has no code for decision cards |

Each checkpoint is pushed when its own check passes and merged on the owner's word; installation is separate. Stable release stays on hold.

## Next series (owner, 2026-12-18)

After CP2's tie, the owner chose to move on to CP3 and sent a next-series review (kept outside Git). It changes CP2's emphasis from finding a responsible tool to keeping the decision and the whole request intact. Its order is:
- reconcile the records;
- save an authorized replacement and read it back before the dependent edit ([2.4](tasks.md));
- keep the whole request beside a narrower exception, only if that miss repeats ([2.5](tasks.md));
- one case where current memory can matter, with the owner's agreement ([2.6](tasks.md));
- then transfer ([CP3](tasks.md)).

CP2's acceptance above is unchanged. The edit hook stays advisory. No new model turn, service or global catalog growth is added. Installing CP1 on the everyday owner needs its own approval.

## Impact

Receipts in `docs/validation.md`; fixtures and run records outside Git under `runs/`. Code, if any, is named by the phase that needs it: P1 adds the decision-author check in `src/task_context.rs` (`Task::edit`) and its test in `tests/task_context.rs`; P2 to P4 needed none. CP3's restore case labels `desktop_store` `describe`'s proof as `admitted_decision` and reads whether the copy is unchanged since admission (`src/mcp/desktop.rs` `Stores::describe`, `Stores::recheck`; the description in `src/mcp/tools.rs`), with its assertions in `tests/mcp.rs`. CP3's Editorial case lets `find_decisions` follow a matched superseded decision to the decision that now heads its chain, shown with the replaced passage as `replaces` (`src/task_context/connections.rs` `replaced_matches`, `Suggestions::collect`; `DecisionDiscovery::follow` counts such a decision once; `Task::standing_decision` is shared from `dependents.rs`), with its tests in `tests/task_context.rs`. [what-survives-a-correction](../what-survives-a-correction/proposal.md) listed this successor lookup (m0029) as not adopted; no upstream code informed this design.
