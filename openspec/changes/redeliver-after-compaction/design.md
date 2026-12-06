# Design

## Context

See proposal.md, Why. Current state that shapes the approach:

- `render` (`src/task_context.rs` `render_view`) is the bounded resume read. It serves the MCP tool, the CLI `task-context` command, `export_host` and the live gateway (`src/task_host/live.rs`). The gateway strips only link detail through `plain_links`.
- One process owns a store. In Claude Code the stdio MCP server, or the `owner-stdio` bridge to a shared HTTP owner, holds it. A hook process can therefore read only through `--shared-owner` (`src/cli.rs` `shared_read`, `src/shared_owner.rs` `read`) when a shared owner is running. Otherwise the store is free and it opens the store directly.
- `View` is a strict serialized record (`deny_unknown_fields`): `selected`, `pinned`, `summary`. `Edit::Fold` takes `entry_id` and `summary`.
- `Handoff` (`deny_unknown_fields`) writes a Decision, an optional Question and an optional captured Observation in one revision.
- Claude Code passes the hook event as JSON on stdin and reads `hookSpecificOutput.additionalContext` from stdout. It caps that string at 10,000 characters and moves a longer string to a file, keeping a preview.

## Goals / Non-Goals

**Goals:**

- After `compact` or `resume`, one pinned task's current view reaches the model before its next turn, without a model-chosen tool call.
- Every delivered folded row says what was cut, whose summary it is, and which key words or paths of the original it lacks.
- A handoff can carry an unverified lead without promoting it to a decision.

**Non-Goals:**

- No transcript reading, no PreCompact summary steering, no host settings writer.
- No change to the gateway, its proof or its receipt.
- No "unchanged since digest" reply (opencode m0052) and no write-time protected-byte budget (letta m0259). Both are separate changes.
- No fold-time warning. The receipt on render covers each delivery, and a second warning surface would duplicate it.
- No hook printed for hosts other than Claude Code.

## Decisions

1. **A CLI command, not a script recipe or a new server endpoint.** `session-hook` is a thin wrapper over the existing `render` read. It parses the event, builds `{"op":"render","max_bytes":N - label}`, sends it through the same local-or-shared path as `task-context`, then wraps the result.
   - A printed `sh -c 'printf … | foundry --shared-owner task-context'` recipe needs no code. It cannot turn a failed read into the "unverified" note the model sees, because a non-zero hook exit reaches only the user. It cannot filter `source` portably, and it cannot add the label.
   - A new MCP or HTTP endpoint would add a protocol for something the CLI already reaches.

2. **The workspace comes from the store, the task from the operator.** The hook reads `status` through the same route to get the workspace identity. The printed configuration therefore carries a task ID but no workspace ID.
   - The operator pins the task with `--resume-task`. The alternative, the most recently edited task, is owner choice 1 in the proposal. It would change one line of the command and one scenario.

3. **Receipt fields are computed in `render_view` for every caller.** Export and the live gateway then still produce identical views and digests ("A live view matches what an export would carry"), and the gateway code stays as it is.
   - Display-only fields, added only on the MCP path, would make the live gateway's view differ from export unless `plain_links` also stripped them. That would edit gateway code under "Keep the gateway proof deferred."

4. **Key tokens are a fixed word list plus path-like tokens, compared with the stored original.** This adapts `constraint_key_tokens` from cikm26 (m0380). The list is documented in the spec and the check is deterministic, with no model. It reports missing tokens and never blocks a fold.
   - An LLM judge, as in compaction-integrity, costs money and is not reproducible.
   - Scoring only decisions would miss observations bound to the gateway. All `caller_summary` rows are checked, because requirements and constraints cannot be folded.

5. **Fold author lives in `View` as an optional field.** It is skipped when absent, so existing records serialize byte-identically and digests of unfolded views do not move. `expand` clears it, and checkpoints carry it because they copy `View`.

6. **The handoff hypothesis is one more `Edit::Add` in `handoff_edits`.** It uses `Kind::Hypothesis`, with the same author and source. No new kind or table is needed. `find_decisions` already filters to `Kind::Decision`.

7. **The output bound sits under the host cap.** `--max-bytes` defaults to 8,192, matching AGENTS.md's resume render, and is capped at 9,000 bytes. Bytes are never fewer than characters, so the output always fits under Claude Code's 10,000-character cap and is never moved to a file.

## Risks / Trade-offs

- [Older binaries reject a notebook whose fold records an author (strict `View`)] → Same rollback rule as the rule-link rollout: stop the owner and restore the store copy taken before upgrade. The validation receipt records the backup.
- [`not`/`no` are common words and may flag harmless rewordings] → The list is reported, not enforced, and the original is one `peek` away. Tune the list only with a failing example, in a later change.
- [A shared owner that is down at hook time yields only the unverified line] → This is intended: the line names the task and tells the model to reopen it. The existing instruction-based reopen still applies.
- [The pinned task goes stale after the operator moves to other work] → The label names the task. The operator re-prints with a new `--resume-task`. The alternative is owner choice 1.
- [Host behaviour changes between Claude Code versions] → The capability note stays "not yet observed" until the dated replay. The receipt names the version.

## Migration Plan

1. Land the code and tests. Run `scripts/gates.sh . OUTDIR` and record the receipt.
2. Copy the everyday store while no process holds it, as in [Rule links on the everyday project owner — 2026-12-04](../../../docs/validation.md#rule-links-on-the-everyday-project-owner--2026-12-04).
3. Install the binary. The operator merges the printed `session_hook` block into Claude Code settings by hand.
4. Rollback: remove the hook block. If a fold with an author was saved, also restore the store copy before starting an older binary.

## Owner choices (confirmed 2026-12-06)

The owner answered the proposal's three choices with "Yes, build it":

1. The hook delivers the task the operator pins with `--resume-task`, not the most recently edited one.
2. `connect --print-config` may print a `SessionStart` hook block for Claude Code. It only prints and never writes host settings.
3. `handoff` gains an optional `hypothesis`, saved as an unverified lead and never recalled as a decision.

## As built (2026-12-06)

Choices made in session. None is a saved owner decision.

- **The dropped-token list is bounded.** It lists at most 16 tokens of at most 128 bytes each. When more were dropped, or one is longer, the row adds `dropped_key_tokens_omitted` with their count, so the cut is never silent. A folded row can therefore grow by about 2 KiB at most.
- **A backticked span is one token** and is compared by its contents. A backtick that is never closed starts no span.
- **Words are compared as whole words; paths by exact containment.** `no` is not found inside `note`. `docs/Guide.md` is not found in `docs/guide.md`.
- **A fold without an author clears the last author**, because the author signs the summary, and a summary author without a summary is refused. A blank author is refused like an over-long one.
- **The hook's failure line gives the reason as well as the code**, in at most 512 bytes. A shared owner's refusal arrives wrapped in the terminal's own error, so the line names the owner's code (`not_found`), not the wrapper's. The mutation pass found this unwrapping did nothing at first (the wrapper adds a prefix before the JSON); it is fixed and a test now pins the exact line.
- **An unadvertised owner is named as such.** When `--shared-owner` finds no published record, the line reads `owner_unadvertised` and names `--advertise-owner`, where it used to carry the operating system's "No such file or directory". The everyday owner on the Mac ran without that option on 2026-12-06, so this is the first failure an operator would meet.
- **Input that is not an event is silence.** Empty input, text that is not JSON and an event over 64 KiB print nothing and exit 0, like an unknown `source`.
- **A malformed `--task-id` exits 2**, as an out-of-range `--max-bytes` does. Both are operator errors in the printed settings and neither reads the store.
- **Two bounds, either sufficient.** `render` is asked for the limit less the label, sized for the longest revision number, and the finished text is checked against the limit again.
- **`session_hook` is printed as text**, like `config`, so the operator can paste it. Paths in its command are quoted as single shell words.
- **`--resume-task` is also refused for a malformed ID**, since the ID is written into a shell command.
- **The label wording** is fixed in `src/cli.rs` `hook_view`; the tests pin the phrases the spec names.

Not built:

- **No hidden-character note on re-delivery.** The hook delivers saved text unchanged, including any hidden characters. guard-durable-memory-content reports those to the writer only (owner choice 4 of that change), so the hook adds no flag of its own.
- **The key-word list is English only** and was not tuned on real folds.
- **No automated test drives a real Claude Code session.** The hook's event and output shapes come from the documentation copy named in the proposal.
