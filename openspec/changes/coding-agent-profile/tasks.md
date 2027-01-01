# Tasks

Go given 2026-12-31. Building all parts comes before any benchmark.

## 1. Profile

- [x] 1.1 Three tools and their instructions, at most 300 tokens; every tool the text names exists; same bytes on every list.
- [x] 1.2 `--profile coding-agent` on `mcp`, `connect --host claude-code` and `owner-stdio`; `/mcp/coding-agent` on a shared owner.
- [x] 1.3 The default catalog and instructions keep their bytes.

## 2. Decisions

- [x] 2.1 `find_decisions` by symbol, path and text; linked rules survive the size limit.
- [x] 2.2 `path::symbol` links in `record_decision` and in `task_context` writes; an ambiguous name saves nothing.
- [x] 2.3 `task_context find_decisions` answers as before.

## 3. Context

- [x] 3.1 Signatures, callers and handles under 24,000 bytes; a handle returns its body.

## 4. Hook

- [x] 4.1 Silent on code without a rule; one message on the first read; one more at the edit; then quiet.
- [x] 4.2 Again after a new rule revision, a changed caller set or a compaction.
- [x] 4.3 Right after lines move; labelled after the code changes.
- [x] 4.4 An older binary, a stopped server or bad input never blocks an edit.

## 5. Check

- [x] 5.1 Sizes old and new, and hook time alone and eight at once.
- [x] 5.2 A real Claude Code session against a local stand-in for the model. No spend.
- [x] 5.3 Local gates and a dated receipt.

## 6. Land it

- [x] 6.1 Push, pull request, merge and install, each on the owner's go. Merged as `e245d41` and installed 2027-01-01.
- [x] 6.2 A benchmark plan for the owner. No model runs before a yes. Approved 2027-01-01.
- [x] 6.3 The benchmark, locked before the first run: costs less (0.761 times), not shown to be right more often.
