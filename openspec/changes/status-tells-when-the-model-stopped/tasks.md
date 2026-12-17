# Tasks

## 1. Find the cause

- [x] 1.1 Reproduce the failure on copies and name the cause. Done 2026-12-17: `runs/decision-model-ready-2026-12-17/reproduce.py` (outside Git), table in the [proposal](proposal.md).

## 2. Failing tests first

Built only on the owner's go.

- [ ] 2.1 A supervised worker whose model file only had its `ctime` moved answers the next query and the next document batch.
- [ ] 2.2 A model file rewritten with other bytes of the same length and its `mtime` put back still fails the call and stops the worker. A replaced file at the same path does too. Both run a real worker process on macOS; today's test that does so is Linux only (`tests/embed_linux.rs`), and the macOS tests in `tests/neural.rs` check the receipt without a worker. Those tests stay unchanged.
- [ ] 2.3 After a call that stopped the worker, `status` gives `fallback:<code>` with the call's own code, for the changed file and for one other stop. A failed call that leaves the worker running keeps `ready`.

## 3. Build

- [ ] 3.1 Hash again on a `ctime`-only change.
- [ ] 3.2 Record the failure of any call that left the worker stopped, and write its reason to the log once.
- [ ] 3.3 Run `reproduce.py` unchanged: the lookup keeps its leads after the touch. Run it once more with changed bytes: `status` names the failure.
- [ ] 3.4 Run the local gates once and record a receipt in `docs/validation.md`.

## 4. Land it

- [ ] 4.1 Push, pull request and merge, each on the owner's go.
- [ ] 4.2 Install on the everyday owner, on the owner's go.
