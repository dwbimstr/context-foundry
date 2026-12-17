# Tasks

## 1. Find the cause

- [x] 1.1 Reproduce the failure on copies and name the cause. Done 2026-12-17: `runs/decision-model-ready-2026-12-17/reproduce.py` (outside Git), table in the [proposal](proposal.md).

## 2. Failing tests first

Built only on the owner's go. Go given 2026-12-17 ("Yes, build all three").

- [x] 2.1 A supervised worker whose model file only had its `ctime` moved answers the next query and the next document batch.
- [x] 2.2 A model file rewritten with other bytes of the same length and its `mtime` put back is refused, and stays refused (`tests/neural.rs`, on the receipt, because the fake worker's model file is empty). A rewritten file stops a real worker process on macOS (`tests/embed_worker.rs`). The existing replaced-file tests stay unchanged.
- [x] 2.3 After a call that stopped the worker, `status` gives `fallback:<code>` with the call's own code, for the changed file and for one other stop. A failed call that leaves the worker running keeps `ready`.

## 3. Build

- [x] 3.1 Hash again on a `ctime`-only change. A refusal is remembered, so later calls do not hash again: the first replay with changed bytes showed every second lookup timing out on a fresh hash.
- [x] 3.2 Record the failure of any call that left the worker stopped, and write its reason to the log once.
- [x] 3.3 Run `reproduce.py` unchanged: the lookup keeps its leads after the touch. Run it once more with changed bytes: `status` names the failure.
- [x] 3.4 Run the local gates and record a [receipt](../../../docs/validation.md#a-touched-model-file-no-longer-stops-decision-leads--2026-12-17). Run twice: the first run failed on a launch-timing test.

## 4. Land it

- [x] 4.1 Push, pull request and merge, each on the owner's go. Merged 2026-12-17 as [pull request 99](https://github.com/dwbimstr/context-foundry/pull/99) (`603f28d`).
- [x] 4.2 Install on the everyday owner, on the owner's go. Done 2026-12-17 ([receipt](../../../docs/validation.md#everyday-install-of-the-touched-model-file-fix--2026-12-17)).
