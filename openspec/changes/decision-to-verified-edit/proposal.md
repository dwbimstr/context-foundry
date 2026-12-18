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

## Impact

Receipts in `docs/validation.md`; fixtures and run records outside Git under `runs/`. Code, if any, is named by the phase that needs it: P1 adds the decision-author check in `src/task_context.rs` (`Task::edit`) and its test in `tests/task_context.rs`; P2 to P4 needed none.
