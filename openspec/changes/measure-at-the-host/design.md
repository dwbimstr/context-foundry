# Design

## Context

See proposal.md for why. Today `foundry usage import` (`src/usage.rs`, 657 lines) has one shared reader (`import_session`: bounds, SHA-256, line split), two recipes (`import_omp`, `import_codex`) that fill one `Import` working state, a `Tools` join from call id to classified name, and one `UsageSummary` output. `foundry usage economics` (`src/usage/economics.rs`) reads a `deny_unknown_fields` manifest of attempts, each with an externally reported outcome and a Foundry receipt file, and prints one report. Both are offline and open no store.

Facts about the Claude Code transcript that shape the recipe, checked on this Mac by reading key names and counts only (no content) of one current session transcript of this project:

- `assistant` lines carry `message.id`, `message.model` and `message.usage`. One message is written as one to five lines, one per content block; in 1,012 repeated ids every repeat carried identical usage.
- Usage keys: `input_tokens`, `cache_creation_input_tokens`, `cache_read_input_tokens`, `output_tokens` and `output_tokens_details.thinking_tokens` (null on 4 of 2,819 lines).
- Tool calls are `tool_use` content blocks with an `id`; results are `tool_result` blocks inside `user` lines, joined by `tool_use_id`, with string or text-block content.
- Typed prompts are `user` lines with `origin.kind == "human"`. Compaction summaries are `user` lines with `isCompactSummary` and also carry `turnOrigin: "human"`, so `turnOrigin` alone would over-count. Background notifications have origin `task-notification`.
- Compactions are `system` lines with `subtype: "compact_boundary"`.
- Sub-agents write `<session-id>/subagents/agent-*.jsonl` beside `<session-id>.jsonl`, with `isSidechain: true` and message ids disjoint from the main file.
- Foundry is registered for Claude Code as MCP server `context-foundry` (`src/bootstrap.rs`), so its tools appear as `mcp__context-foundry__<op>`.

The format is an undocumented host internal. The recipe therefore reads only these fields, ignores other line types, counts malformed known lines as `unparsed_lines`, and refuses rather than guesses (`usage_conflict`, `usage_input_unreadable`).

## Goals / Non-Goals

**Goals:**
- One more recipe and one more counter in the existing import, and two optional manifest fields in the existing economics report.
- Every new figure is a counter, an id or a fixed verdict word; no content leaves the reader.

**Non-Goals:**
- A with/without-Foundry comparison, an improvement claim, or sizing or freezing T006.
- An `altered` presence verdict, which needs a judge; a summary-only delivery is `not_seen`.
- Presence verdicts for `omp-v1` and `codex-v1`. Neither recipe reads compaction today, and the step 1 desktop records are Codex-shaped only by inference.
- Building twin stores or twin histories. Pairs are labels the operator declares; Foundry counts them.
- Attributing Foundry calls made through a shell helper (for example a `Bash` call that reaches Foundry over loopback). They stay under the shell tool's name; the receipt says so.
- Cost in currency for Claude Code. The output stays token counters; receipts carry cost separately.

## Decisions

1. **Extend `src/usage.rs`, no new module or command.** Add `UsageHost::ClaudeCode` (`claude-code`, `claude-code-v1`) and `import_claude_code` beside the other two recipes, sharing `Import`, `Totals`, `Tools` and `parse_line`. Alternative: a separate `foundry usage claude` command; rejected, it duplicates the bounds, digest and refusal rules.
2. **Deduplicate usage by message id; deduplicate tool calls by tool-use id.** Usage repeats on every line of one message while each line carries a different content block, so usage is admitted once per id (identical repeat ignored, differing repeat `usage_conflict`, as `omp-v1` does by entry id) but every new `tool_use` id is counted. Alternative: CMV's "input changed" heuristic; rejected, two distinct requests can share an input size.
3. **Sub-agents read through the same bound.** `import_session` reads the main file and then each regular `*.jsonl` in `<stem>/subagents/` in sorted order, keeping one running byte count against `SESSION_MAX_BYTES`; the line bound applies to each line. `session_sha256` stays the main file's digest; sub-agent files are counted, not hashed, to keep the object small. An unreadable entry refuses (`usage_input_unreadable`). Alternative: ponytail's skip-and-continue; rejected because a silent undercount is worse than a refusal for a receipt.
4. **Operator turns per recipe, main chat only.** `omp-v1`: `message.role == "user"`. `codex-v1`: `event_msg` with `payload.type == "user_message"` (not `response_item` user messages, which also carry injected instructions). Amended 2026-12-05 after task 2.4: none of the 80 Codex records on the Mac (0.158 to 0.173, desktop and terminal) holds that event, so the recipe also counts user `response_item` messages whose metadata lists `user.text` or `user.image`, and reports the larger of the two counts. `claude-code-v1`: `user` lines with `origin.kind == "human"` and no `isCompactSummary`, main file only. Alternative: count turns as ponytail does (any new non-tool user line that the model answered); rejected, it counts notifications and slash commands as operator effort.
5. **Optional output fields for Claude Code only.** `subagent_files`, `compaction_boundaries`, `side_requests` and `rules` are `Option` with `skip_serializing_if`, so OMP and Codex output gains only `operator_turns`. Alternative: `null` for other hosts; rejected, it would imply those recipes looked and found nothing.
6. **Presence by exact bytes, two encodings.** For each rule, search the decoded text of tool results, user message text and every string value inside `attachment` lines of the main file for the rule text and for its JSON-escaped form (`serde_json::to_string(text)` without the outer quotes), because Foundry's MCP results are JSON documents whose strings are escaped. Record the line index of the last match and compare it with the index of the last `compact_boundary`. Minimum text length 16 bytes keeps trivial strings from matching. Alternative: whitespace-normalized matching; deferred, it can merge distinct rules and is not needed for verbatim Foundry delivery.
7. **Scoring lives in the economics report.** `Attempt` gains `rule_reached: Option<bool>` and `pair: Option<String>` (same label rules as attempt ids). The report adds one `outcome_scoring` object computed after the existing figures, which it does not change. Alternative: a new scoring command or a results file; rejected, the manifest already declares outcomes and verification digests per attempt.
8. **Docs amend existing owners.** The adapter-economics contract's Usage import section gains the recipe, `operator_turns` and the rules file; its Claims section gains two sentences: rule-followed counts are over `rule_reached: true` attempts only, and pair credit requires both members. No new required document.

## Risks / Trade-offs

- [Claude Code changes its transcript shape] → The recipe ignores unknown lines, counts malformed known lines, refuses on zero usage, and the real-consumer replay records the Claude Code version it was checked on.
- [Transcript totals miss side requests, so they read low] → `side_requests: "not_recorded"` is in every Claude Code output and the contract forbids calling the total whole-run usage.
- [The two desktop chats' records are gone, or not Codex-shaped] → Step 1 records `usage_unavailable`, a missing file or the call-count mismatch as the finding and stops; no code is written to fit them in this change.
- [A rule delivered as a summary counts as `not_seen`] → It is excluded from scoring and listed as a delivery miss, which errs toward not blaming the agent; the receipt states the limit.
- [Operators mislabel a pair] → The report labels outcomes `externally_reported_not_attested` as today; Foundry checks only label shape.
- [Adding `operator_turns` changes the documented v1 object] → Additive; the contract is amended in place and existing tests are extended rather than replaced.

## Codex code-mode calls (decided after step 1)

Owner decision, 2026-12-04: "Amend codex-v1 (A)". Built as described in the adapter-economics contract.


Should `codex-v1` also attribute the `McpToolCall` items that Codex Desktop logs inside a code-mode `exec`, naming them `<server>.<tool>`? Step 1 found that every Foundry read in the two desktop chats is one of these. Today the recipe charges all their results to `exec`. Reading them is a recipe change, so the step 1 rule keeps it out of this change unless the owner adds it.
- **Option A.** Amend `codex-v1` in place: report the nested calls as their own `tools` rows, and keep `exec` with only its own direct results.
- **Option B.** Add a `codex-v2` recipe and leave `codex-v1` byte-identical.

The token arithmetic is unchanged.

## Migration Plan

Additive. Existing manifests and sessions produce the same figures; OMP and Codex outputs gain one field. Rollback is a revert of the commit. No store, profile or host configuration changes.
