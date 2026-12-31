# Proposal: send-instructions-once

Proposed and built 2026-12-31 on the owner's "Build it"; all three lines below passed ([receipt](../../../docs/validation.md#claude-code-gets-the-guidance-once--2026-12-31)). The first iteration after the owner reopened the work.

## Why

In Claude Code, Foundry's guidance reaches the agent twice. The server sends it when it connects, and `connect --print-config` prints nearly the same text for the operator to paste into the project's instructions. [Deployment](../../../docs/deployment.md) says to paste it and then says the server sends "the same resume guidance". The paste adds two things: a short search block, and the last bullet, because Claude Code shows only 4,096 characters of a server's text and that bullet falls past them.

Sizes at `60d8503`, counted from the source:

| Text | Characters |
|---|---:|
| Server's text, whole | 5,031 |
| Server's text that Claude Code shows | 4,096 |
| Printed text to paste | 5,133 |
| Printed text that the server's shown part doesn't cover: the base search block and the last bullet | 1,521 |

In the [joint test](../../../docs/validation.md#the-joint-test-on-odoo-misses-both-pass-lines--2026-12-26) the two copies were 3,063 tokens of every chat's first request: 1,606 pasted and 1,457 from the server. They were read again on every later request. A later review of those transcripts put the cost of both at $0.105 of Foundry's extra $0.426.

Cost comes first because those jobs leave no room for better edits: Foundry was right in 16 of 16 runs.

## What Changes

- For `--host claude-code --experimental-task-context`, `connect` prints the base search block and the one bullet that Claude Code cuts from the server's text. It leaves out the bullets the server already delivers.
- The deployment guide says so for Claude Code.

Not in this change: the server's own text, any other host's printed text, the tools, and the edit and session hooks. Other hosts keep the full text, because what they show of a server's instructions hasn't been measured here.

## What it should save, and what it won't

- About 1,130 of the 3,063 tokens. That is an estimate from character counts.
- With nothing else changed, the joint test's ratio would go from 1.241 to about 1.22. **This does not reach 1.0**, and it allows no claim about cost.
- It helps a project that pasted the printed text into Claude Code's instructions. This repository keeps its own wording in `AGENTS.md`, so its chats don't change.

## Pass and fail lines

Fixed before any code. One miss means the change is dropped and recorded.

1. **Nothing is lost.** Every guidance bullet printed today is in the new printed text or in the first 4,096 characters of the server's. A test checks each bullet.
2. **It is really smaller.** The first request that Claude Code sends, captured by a local stand-in for the model, is at least 1,000 tokens shorter than with today's text. Tokens are characters times 1,606/5,133, the rate the joint test measured for this same text.
3. **Nothing else moves.** The printed text for the other seven hosts and the server's text are byte-identical to `60d8503`.

An earlier review set 1,300 tokens as the line for dropping a whole copy. This change keeps the bullet that would otherwise be lost, so it saves less and the line is lower.

## Owner decision or guard

The saved requirement "The instruction block states a preference, with task guidance only when requested" says the flag adds the resume and saved-decision guidance to the printed text. This change makes an exception for Claude Code, so it needs the owner's yes. The choices:

- **Send it once (recommended in session).** Claude Code gets each bullet from one place.
- **Keep both copies.** The guidance stays in the project's own file, which still reaches a chat whose Foundry server didn't connect. In that chat the tools it describes are missing too.

A lookup of saved decisions on 2026-12-31 found none about this text.

## Impact

- `src/bootstrap.rs` (`connect`, `task_aware_instructions`), `docs/deployment.md`, tests in `tests/mcp.rs`.
- No store format, tool, server text or hook changes.
- Rollback: install the previous binary. Text already pasted into a project stays until somebody replaces it.
