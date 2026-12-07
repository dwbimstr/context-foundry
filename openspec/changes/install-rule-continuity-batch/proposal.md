# Proposal: install-rule-continuity-batch

## Why

Four changes on `experimental/store-format-batch` each write a notebook field that an
older binary refuses. The owner decided on 2026-12-04 that the everyday project store
takes them in one backup and one install. No change owns that install, the check that
the pieces work together, or the launch option the pieces now depend on.

Three things were observed on the owner's Mac on 2026-12-06:

- The everyday server (PID 25906, build `6d5fb1b`) runs without `--advertise-owner`,
  and its store holds no owner record. `doctor` reports `busy_unadvertised`.
- Every terminal read through `--shared-owner` therefore fails, and the error is the
  operating system's own: `{"code":"internal","message":"No such file or directory
  (os error 2)"}`. It names neither the cause nor the fix.
- The session hook built by [redeliver-after-compaction](../redeliver-after-compaction/proposal.md)
  reads through that route, so on this Mac it can only print its "unverified" line
  until the server is restarted with the option.

A second binary, `~/.local/share/context-foundry-desktop/bin/foundry`, was last changed
on 2026-12-01. What starts it is not yet identified.

## What Changes

- **A shared read names a missing owner record.** With `--shared-owner` or
  `--worktree-of`, a store with no owner record fails with the new code
  `owner_unadvertised` and a message naming `--advertise-owner`. No operating-system
  error text reaches the operator. The session hook's own wording for this case, added
  on 2026-12-06, moves to the shared reader so every route says the same thing.
  `doctor` is unchanged.
- **One acceptance chain on a disposable store** proves the batch's pieces together
  before anything is installed: a captured "Keep that one" with its speaker and answer,
  a rule linked to Rust code, a comment-only edit that keeps the rule's quote, one
  re-confirmation, a lossy fold that names what it dropped, the hook after a compact
  event, and one exported card checked with Foundry closed. Negative controls run in
  the same chain.
- **One install on the everyday owner**, with the owner present: stop the server, copy
  the store and compare the copy, install the batch build, add `--advertise-owner` to
  the project launcher, start the server, and confirm that `doctor` reads connected and
  that saved records and review markers are intact.
- **One real Claude Code check** after the install: the hook block for a pinned task,
  a `/compact`, and `usage import --rules` showing the rule `live` afterwards. Only
  then does the capability note name an observed version.

Not changed: the store format (this change adds no stored field), the list of shared
reads, `doctor`'s codes, and any host's settings file other than the project launcher
the owner approves.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `client-setup`: a shared read against a store with no published owner record fails
  with `owner_unadvertised` and names the option.

## Owner decision or guard touched

- **Saved owner decision, 2026-12-04:** "raise the cap, batch the store upgrades"
  ([queue](../README.md#owner-decisions-2026-12-04)). This change carries out the second
  half. It does not decide which changes are in the batch; the
  [milestone plan](../README.md#milestone-2026-12-06-a-rule-stays-connected-to-its-code)
  lists that as owner choice 4.
- **Guards kept.** Installing a build with one-way store changes on the everyday owner
  needs the owner. `main` changes only through an owner-approved pull request merged
  with a merge commit. The project launcher under
  `~/.local/share/context-foundry-desktop/projects/` is host configuration: it is
  edited only on the owner's go-ahead, and its bearer value is never read or printed.
- **Guard in code.** `doctor` already answers `busy_unadvertised` with the fix "restart
  it with --transport streamable-http --advertise-owner" (`src/shared_owner.rs`). The
  new error uses the same words.

## Baseline and what stays unchanged

Baseline receipts: [Status capabilities and layered doctor codes — 2026-12-04](../../../docs/validation.md#status-capabilities-and-layered-doctor-codes--2026-12-04)
and [Code and notebook review on one owner — 2026-12-03](../../../docs/validation.md#code-and-notebook-review-on-one-owner--2026-12-03),
which first showed a terminal read through a running server. Shared reads against an
advertised server behave as before. A stale or foreign record is still refused as it
is today.

## Spend

None. No model runs. The Claude Code check uses the owner's existing sign-in and is
typed by the owner.

## Impact

- Code: `src/shared_owner.rs` (`Record::load`), `src/error.rs` if a new code needs a
  variant, `src/cli.rs` (remove the hook's special case).
- Tests: `tests/mcp.rs`.
- Documents: `docs/deployment.md` (terminal access and the launcher), one receipt in
  `docs/validation.md`, one status line in `docs/resume-context-ecosystem.md`.
- Host: the project launcher gains one option; two installed binaries are replaced.
