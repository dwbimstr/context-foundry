# Proposal: coding-agent-profile

Proposed 2026-12-31. The owner approved the build plan the same day ("Go") and asked for all four parts on one branch before any benchmark.

## Why

A Claude Code session on Foundry carries text written for the desktop: 1,043 tokens of instructions and 5,918 tokens of tool definitions, 4,000 of them for `task_context`'s 30 operations. In the [joint test](../../../docs/validation.md#the-joint-test-on-odoo-misses-both-pass-lines--2026-12-26) the agent was right 16 times of 16 with Foundry and 12 of 16 without, at 1.241 times the cost. The advice printed beside an edit was behind all four wins. Three faults showed up when that advice was checked again on 2026-12-31:

- One comment line added above a governed function, then a reindex, silences the edit hook and makes `find_decisions` withhold the rule.
- The same advice is printed again on every edit.
- It arrives only at the edit, after the agent has planned.

## What Changes

1. **A profile.** `--profile coding-agent` on `mcp`, `connect --host claude-code` and `owner-stdio` serves three flat tools (`find_decisions`, `context`, `record_decision`) and a short instruction text, at most 300 tokens together. A shared HTTP owner serves it at `/mcp/coding-agent`, beside an unchanged `/mcp`. The list is fixed when the session starts.
2. **One hook.** `agent-hook` answers Read, Grep, Edit, Write and MultiEdit, and session starts. It names the rule in at most 300 bytes when the shown or edited lines hold governed code, and before an edit inside a function that calls governed code. It says each rule once on a read and once more at the first edit, and again after the rule or its callers change or the chat is compacted. It never refuses an edit. A rule whose code moved or changed is still named, and labelled.
3. **Decision lookup by code.** `find_decisions(query, path?, symbol?)` lists rules linked to the symbol, then to the path, then text matches. Text matches never push out a linked rule. `path::symbol` works wherever a source link is saved.
4. **A smaller `context`.** Signatures, callers and handles first, under 24,000 bytes. A handle as the query returns the body.

## What this replaces

"Go" replaces three earlier choices: no `--tools` option (2026-12-16), no callers before the first write (2026-12-22) and closing `rules-at-first-read` (2026-12-31). Two others still hold: the edit hook stays advisory, and framing words still count in decision lookup.

## Not in this change

The default catalog, its instructions, other hosts, the store format, default retrieval ranking and `edit-hook`. `agent-hook` answers for the owner's own checkout, not for linked worktrees; `edit-hook` still does. Files read through a shell command get no message until the edit.

This change claims no saving. A cheaper first request isn't a cheaper job, because Claude Code already loads tool definitions late. Cost and correctness needed a benchmark. It ran on 2027-01-01: [cheaper in that setting, not shown to be right more often](../../../docs/validation.md#in-a-large-codebase-the-coding-agent-profile-costs-less-but-isnt-shown-to-be-right-more-often--2027-01-01).
