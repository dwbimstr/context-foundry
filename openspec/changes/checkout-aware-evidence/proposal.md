# Proposal: checkout-aware-evidence

## Why

The edit hook speaks only for the checkout the owner indexed. On 2026-12-17 a simulated write to `src/store/lifecycle.rs` in the primary checkout got 1,360 bytes naming its rule and four callers. The same file, byte for byte, in a linked worktree got nothing ([plan](../../../docs/decision-to-edit-plan.md), [receipt](../../../docs/validation.md#local-checkout-and-archive-controls--2026-12-17)). Silence was the safe answer: in that worktree three of the four callers sat in files whose bytes differed from the index, and one caller had moved. Passing the primary's handles through would have cited offsets that are not true there.

Work happens in worktrees: agents are started in them, and this project's own sessions run in one. A rule that reaches only the primary checkout misses most edits.

## What Changes

- **Explicit association, as today.** A worktree's hook runs `foundry --worktree-of MAIN_STORE edit-hook`, the route that already reads the primary notebook from a linked worktree. The edited file must resolve inside a Git checkout that shares the owner root's Git common directory and is not the owner's root. Anything else stays silent. Nothing is admitted automatically, no sibling tree is scanned, and no store is opened or rebound.
- **Probes from the owner.** The unlisted `edit_advice` read accepts `"probes": true`. Each code row then carries a probe of its linked span, and each caller a probe of its span (the caller's enclosing function, as its handle already gives): path, start, end, the indexed file's SHA-256, the span's SHA-256 and its first 64 bytes at most. Without the field the reply is byte-identical to today's.
- **Checked against this checkout's bytes.** For each probe the hook reads the file at the same relative path in the edited checkout and reports one state:
  - `same`: the span's bytes are at the indexed position (the file may differ elsewhere);
  - `moved`: they occur exactly once, elsewhere; the local line is given;
  - `changed`: they occur nowhere;
  - `ambiguous`: they occur more than once;
  - `missing`: no regular file there inside the checkout, or one over 1 MiB.
- **What is printed.** A rule is printed only when its linked span is `same` or `moved` and, unless the file equals the indexed one, a text the edit replaces lies inside the span's local copy. Callers keep their state and show the local path and line; a `changed`, `ambiguous` or `missing` caller is named as needing review, with no line. The primary's handles are never printed in this route.

Guards that stay: advice only and exit 0 on every path, the 2-second wait, at most 2,048 bytes, four callers per row, the primary route unchanged byte for byte, no change to any listed tool or catalog, read-only.

Not in this change: an index per worktree, compiler references re-derived for local positions, rules whose linked span changed in the worktree (silent, as for an unlinked file), and binding a worktree without the operator's hook setting.

## Owner decision or guard

Owner, 2026-12-17: "Make the full milestone the next goal and work through it, starting with P0. Implement the improvements, use Oughtline where it helps, keep it no-spend, update the records and push once green."

The saved rule this extends, from `openspec/specs/client-setup/spec.md`: "With `--worktree-of MAIN_STORE`, `doctor`, `status` and `task-context` SHALL be answered by the named store's advertised server, only when the current directory and that server's project root share one Git common directory." `edit-hook` joins that list. Its check is on the edited file's checkout as well as the current directory, so a file in another repository is refused even from a related directory. `find_decisions` found no saved decision about worktree advice.

## Impact

- `src/cli.rs` (`shared_read`, `edit_hook`), `src/shared_owner.rs` (the worktree check), `src/task_context/linked_code.rs` and `src/task_context.rs` (the `probes` field), `docs/deployment.md`.
- Tests in `tests/mcp.rs`.
- Rollback: install the previous binary; a worktree hook setting then stays silent.
