# Design: install-rule-continuity-batch

## Context

`shared_owner::Record::load` opens `.foundry-owner-v1.json` in the store directory.
When the file is absent the `open` error propagates unchanged, so `status`, `search`,
`context`, `retrieve`, `diff-impact`, `task-context`, `session-hook` and the
standard-input bridge all print the operating system's message. `doctor` does not go
through that path for this case and already names it.

The everyday owner is started by a launcher script outside the repository
(`start-project-mcp`, [deployment guide](../../../docs/deployment.md#terminal-and-worktree-access-to-the-desktop-owner)).
`connect --print-config` has printed `--advertise-owner` in every shared launch
command since 2026-12-03; the launcher on this Mac predates that.

## Goals / Non-Goals

**Goals:**

- One clear error for the most likely failure of every terminal read.
- Evidence that the batch's changes work together, taken before the one-way step.
- One backup, one install, one receipt.

**Non-Goals:**

- Advertising by default, or advertising on the standard-input transport. The baseline
  refuses the second, and the first would write into a store without being asked.
- A migration command, a preflight that lists one-way fields, or an installer change.
  The existing closed-store copy and `verify-restore` are enough for one Mac.
- Drive or Warp changes. The card's consumer is a separate repository.
- Developer ID signing, the paid pilot (003 T006) and the 0.2.0 release.

## Decisions

**1. A distinct code, not `invalid_argument`.** The hook prints the code in its
unverified line and a script may branch on it. The missing record is a state of the
store, not a malformed request. The code is `owner_unadvertised`; the message is the
one the hook uses today. Alternative considered: reuse `doctor`'s `busy_unadvertised`.
Rejected, because a shared read cannot tell a busy store from one with no server, and
it must not open the store to find out.

**2. The check sits in `Record::load`.** Every shared route gets the same answer and
the hook's special case in `src/cli.rs` is removed. A record that exists but is
malformed, oversized or a link keeps its present refusal.

As built, 2026-12-06: the code is a `FoundryError::OwnerUnadvertised` variant, exit
status 1, not retryable. The hook's special case also covered a store directory that
does not exist, which is not an unadvertised owner. `Record::load` now answers that
with the existing `store_not_found`, so the hook's line and every shared read name it
without operating-system text. Chosen in session; the spec delta has the scenario.

**3. The acceptance chain is one script on a disposable store,** under `runs/`, like
the two earlier replays. It drives the built executable over standard input and the
command line. It is not a test harness and is not added to the gates.

**4. The Claude Code check comes after the install.** It needs an advertised server and
the batch build. A throwaway-store version of the same check is offered earlier in
[redeliver-after-compaction tasks](../redeliver-after-compaction/tasks.md) 5.3, so the
hook's delivery can be observed without waiting for the install.

**5. Order on the Mac.** Stop the server; copy the store while no process holds it;
compare the copy; install; edit the launcher; start; `doctor`; read back saved records
and review markers; only then let chats write. Any failure before the first write is
undone by starting the previous binary on the untouched store.

## Risks / Trade-offs

- [The copy is taken while a process still holds the store] → `lsof` on
  `knowledge.redb` must list nothing before the copy; the receipt records the check.
- [A chat writes a new-format record and the owner then wants the old build] → restore
  the copy; the receipt names its path and digest. Writes made after the install are
  lost by that restore, and the receipt says so.
- [The second installed binary is started by something not yet identified] → task 4.2
  identifies it first and replaces it only if it serves this store.
- [The launcher holds a bearer] → it is edited by adding one option; its contents are
  never printed, and the diff shown to the owner is the option alone.

## Migration Plan

See tasks group 4. Rollback before the first new-format write: start the previous
binary. After it: stop the server and restore the copy.

## Open Questions

- What starts `~/.local/share/context-foundry-desktop/bin/foundry` (task 4.2).
