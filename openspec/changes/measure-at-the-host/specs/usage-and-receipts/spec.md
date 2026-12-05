# Spec Delta

## MODIFIED Requirements

### Requirement: Import a host session record offline
`foundry usage import --host omp|codex|claude-code --session FILE` SHALL read one session file written by the host itself, and for `claude-code` also that session's sub-agent transcripts, and print exactly one line of JSON on standard output. It MUST NOT open a store or contact a provider.

Evidence: src/usage.rs `import_session`; src/adapter_cli.rs `UsageAction::Import` · tests/usage.rs::cli_import_prints_one_counter_json_object_per_host (extended)

#### Scenario: One JSON line per import
- **WHEN** `foundry usage import --host omp --session FILE` reads a valid session
- **THEN** it exits 0 and standard output is one JSON line with `"host":"omp"` and `"recipe":"omp-v1"`

#### Scenario: A Claude Code session
- **WHEN** `foundry usage import --host claude-code --session FILE` reads a valid Claude Code transcript
- **THEN** it exits 0 and standard output is one JSON line with `"host":"claude-code"` and `"recipe":"claude-code-v1"`

### Requirement: Import output is counters only
The import output SHALL hold counters and identities only: host, version, file SHA-256, recipe, models, message, operator-turn and usage-record counts, token totals, per-tool counters and any requested rule ids with verdicts. It MUST NOT contain message text, tool arguments, tool results or rule text.

Evidence: src/usage.rs `UsageSummary` · tests/usage.rs::omp_synthetic_session_imports_exact_normalized_totals, ::rule_presence_is_live_compacted_or_not_seen

#### Scenario: Session content does not leak
- **WHEN** an imported session contains a marker string in its user text, tool arguments and tool results
- **THEN** the marker string does not appear anywhere in the output

#### Scenario: Rule text does not leak
- **WHEN** a Claude Code import is given a rules file whose rule text contains a marker string that also appears in the transcript
- **THEN** the output names the rule id and its verdict, and the marker string does not appear anywhere in the output

### Requirement: Import refuses oversized input
`foundry usage import` SHALL accept at most 512 MiB in total, counting a Claude Code session and its sub-agent transcripts together, with lines of at most 32 MiB. More, or a longer line, MUST be refused with `usage_input_too_large` and exit code 2; nothing is truncated.

Evidence: src/usage.rs `import_session` · tests/usage.rs::oversize_file_refuses_with_usage_input_too_large, ::claude_code_subagents_share_the_input_bound

#### Scenario: A file over the limit
- **WHEN** the session file is 512 MiB plus one byte
- **THEN** the command exits 2 with code `usage_input_too_large`

#### Scenario: A line over the limit
- **WHEN** one line of the session is 32 MiB plus one byte
- **THEN** the command exits 2 with code `usage_input_too_large`

#### Scenario: Sub-agent transcripts push the total over the limit
- **WHEN** a Claude Code session file is under the limit but it and its sub-agent transcripts together exceed 512 MiB
- **THEN** the command exits 2 with code `usage_input_too_large` and prints no summary

## ADDED Requirements

### Requirement: Codex code-mode MCP calls are counted once
For `--host codex`, the import SHALL count each `McpToolCall` item of an `event_msg` `item_completed` event once, under `<server>.<tool>`, in a row marked `nested`, with that item's result text. It MUST NOT count an item already counted as a top-level call, and MUST NOT add nested result bytes to the wrapper's row.

Evidence: src/usage.rs `import_codex`, `mcp_tool_call`, `Tools::nested` · tests/usage.rs::codex_counts_mcp_calls_nested_in_code_mode_once

#### Scenario: Foundry reads inside a code-mode exec
- **WHEN** a Codex Desktop record holds one `exec` call and, inside it, two `McpToolCall` items for `fixture-foundry.task_context`, one of them logged twice
- **THEN** `tools["fixture-foundry.task_context"]` reports `calls: 2` and `nested: true`, and `tools.exec` reports only its own output

#### Scenario: A mirrored top-level call
- **WHEN** an `McpToolCall` item has the same id as a top-level `function_call` named `js`
- **THEN** only `tools.js` counts it, and no nested row is added for it

#### Scenario: A repeated item id
- **WHEN** one `McpToolCall` item id appears on two lines
- **THEN** its row counts it once

#### Scenario: An item without a server
- **WHEN** an `McpToolCall` item has no `server`
- **THEN** no row counts it and `unparsed_lines` is 1

### Requirement: Operator turns are counted
Every recipe SHALL report `operator_turns`, the messages the operator typed into the main chat. Tool results, injected context, compaction summaries, background notifications and sub-agent prompts MUST NOT count.

Evidence: src/usage.rs `import_omp`, `import_codex`, `codex_typed`, `import_claude_code` · tests/usage.rs::operator_turns_count_typed_messages_only, tests/usage.rs::codex_operator_turns_without_user_message_events

#### Scenario: Typed prompts among tool results
- **WHEN** a Claude Code transcript holds three user lines whose origin is `human`, five tool results, one compaction summary and one background notification
- **THEN** the output has `"operator_turns":3`

#### Scenario: A Codex rollout
- **WHEN** a Codex rollout holds two `user_message` events and injected instruction messages
- **THEN** the output has `"operator_turns":2`

#### Scenario: A Codex record without `user_message` events
- **WHEN** a Codex record holds no `user_message` event, three user messages whose metadata lists `user.text` or `user.image`, and user messages that list only instructions, environment context or goal context
- **THEN** the output has `"operator_turns":3`

#### Scenario: A Codex record with both markers
- **WHEN** a Codex record holds two `user_message` events and two user messages whose metadata lists `user.text`
- **THEN** the output has `"operator_turns":2`

#### Scenario: A Codex thread created by an app tool
- **WHEN** a Codex record holds only injected user messages
- **THEN** the output has `"operator_turns":0`

#### Scenario: An OMP session
- **WHEN** an OMP session holds one `user` message and several tool results
- **THEN** the output has `"operator_turns":1`

### Requirement: Reading a Claude Code session
For `--host claude-code`, each provider message SHALL count as one usage record, identified by its message id, however many lines repeat it. Lines from the host's synthetic model MUST NOT count. `host_version` SHALL be the version on the last line that records one.

Evidence: src/usage.rs `import_claude_code` · tests/usage.rs::claude_code_transcript_imports_each_message_once

#### Scenario: One message written as three lines
- **WHEN** one assistant message is written as three lines that carry the same message id and usage
- **THEN** its tokens are counted once, `usage_records` is 1 and `assistant_messages` is 1

#### Scenario: A synthetic message
- **WHEN** a line's model is `<synthetic>`
- **THEN** it adds no usage record, no assistant message and no model name

### Requirement: Claude Code usage categories
A Claude Code message's input SHALL be `input_tokens` plus `cache_creation_input_tokens` plus `cache_read_input_tokens`. Cached input is the cache read, cache write is the cache creation, and reasoning is the recorded thinking-token count.

Evidence: src/usage.rs `claude_usage` · tests/usage.rs::claude_code_transcript_imports_each_message_once

#### Scenario: Normalized input
- **WHEN** a message records input 10, cache creation 200 and cache read 3000, output 50 and thinking 20
- **THEN** it adds input 3210, cached 3000, cache write 200, output 50, reasoning 20 and total 3260

#### Scenario: No thinking-token count
- **WHEN** a message's usage gives no thinking-token count
- **THEN** it adds zero reasoning tokens and the output has `"missing":{"reasoning_tokens":1}` and `"complete":false`

### Requirement: Conflicting usage under one Claude Code message is refused
When two lines of a Claude Code session carry the same message id with different usage, the import MUST fail with `usage_conflict`, exit code 1, print no summary, and keep the error within 1024 bytes without echoing the whole id.

Evidence: src/usage.rs `import_claude_code`, `bounded_entry` · tests/usage.rs::conflicting_claude_code_usage_under_one_message_refuses

#### Scenario: Two usages for one message
- **WHEN** two lines share a message id and differ in their output token count
- **THEN** the command exits 1 with code `usage_conflict` and standard output is empty

### Requirement: Claude Code sub-agent transcripts are included
A Claude Code import SHALL also read every `*.jsonl` file in `<session>/subagents/`, the folder named after the session file, add their usage and tool calls under the one-record-per-message rule, and report `subagent_files`. Their prompts MUST NOT count as operator turns.

Evidence: src/usage.rs `subagent_paths`, `import_session_with_rules` · tests/usage.rs::claude_code_subagents_are_counted_once

#### Scenario: One sub-agent transcript
- **WHEN** a session has one sub-agent transcript with one message of 550 tokens
- **THEN** `provider_usage.total_tokens` includes those 550 tokens once and `subagent_files` is 1

#### Scenario: A session with no sub-agent folder
- **WHEN** no folder named after the session exists
- **THEN** the import succeeds and `subagent_files` is 0

### Requirement: An unreadable sub-agent transcript refuses the import
When a sub-agent transcript of a Claude Code session cannot be read, the import MUST fail with `usage_input_unreadable` and exit code 1, and print no summary, so a total is never silently low.

Evidence: src/usage.rs `admit_len` · tests/usage.rs::unreadable_claude_code_subagent_refuses

#### Scenario: A directory named like a transcript
- **WHEN** one entry in the `subagents` folder ending in `.jsonl` is a directory
- **THEN** the command exits 1 with code `usage_input_unreadable` and standard output is empty

### Requirement: Claude Code compactions are counted, not reset
A Claude Code import SHALL report `compaction_boundaries`, the number of `compact_boundary` system lines in the main transcript. Usage totals MUST include requests on both sides of every boundary. A `summary` line is a title and MUST NOT count as a boundary.

Evidence: src/usage.rs `import_claude_code` · tests/usage.rs::claude_code_compaction_boundaries_are_counted

#### Scenario: A title line and one compaction
- **WHEN** a transcript holds one `summary` line with a `leafUuid` and one `compact_boundary` line, with one message before and one after
- **THEN** `compaction_boundaries` is 1 and both messages' tokens are in the totals

### Requirement: Claude Code totals name what the transcript omits
A Claude Code import SHALL carry `"side_requests":"not_recorded"`, because compaction, title and other host side requests are not written to the transcript. Its totals MUST NOT be described as whole-run provider usage.

Evidence: src/usage.rs `UsageSummary` · tests/usage.rs::claude_code_transcript_imports_each_message_once

#### Scenario: Any Claude Code import
- **WHEN** a Claude Code import succeeds
- **THEN** its output has `"side_requests":"not_recorded"`, and OMP and Codex outputs have no `side_requests` field

### Requirement: Claude Code MCP calls to Foundry are named
In a Claude Code session a tool call named `mcp__context-foundry__<op>` SHALL be counted as `foundry.<op>` and joined to its result by tool-use id. Other names, other MCP servers included, SHALL stay as recorded. A call repeated on several lines SHALL count once.

Evidence: src/usage.rs `import_claude_code` · tests/usage.rs::claude_code_transcript_imports_each_message_once

#### Scenario: A Foundry call and a shell call
- **WHEN** a transcript has one `mcp__context-foundry__task_context` call with a 900-byte result and one `Bash` call
- **THEN** `tools` has `foundry.task_context` with `calls: 1` and `result_bytes: 900`, and `Bash` with `calls: 1`

### Requirement: Rule presence verdicts
With `--rules FILE`, a Claude Code import SHALL give each listed rule id a verdict under `rules`: `live` when its exact text, or its JSON-escaped form, appears in a tool result, user message or attachment of the main transcript after the last compaction boundary; `compacted` when only before; `not_seen` otherwise.

Evidence: src/usage.rs `Rules::verdicts` · tests/usage.rs::rule_presence_is_live_compacted_or_not_seen

#### Scenario: Three rules
- **WHEN** rule `a` appears in a tool result after the last boundary, rule `b` only in a tool result before it, and rule `c` nowhere
- **THEN** the output has `"rules":{"a":"live","b":"compacted","c":"not_seen"}`

#### Scenario: A rule delivered inside a JSON result
- **WHEN** a rule containing a quotation mark and a line break appears only inside a Foundry tool result that is a JSON document
- **THEN** its verdict is `live` or `compacted`, never `not_seen`

#### Scenario: A rule seen only by a sub-agent
- **WHEN** a rule's text appears only in a sub-agent transcript
- **THEN** its verdict is `not_seen`

### Requirement: Rules file limits
The rules file SHALL be `{"v":1,"rules":[{"id","text"}]}`, at most 64 KiB, with 1 to 32 rules, unique ids of 1 to 64 letters, digits, `.`, `_` or `-`, and texts of 16 to 4096 bytes. Anything else, or `--rules` with another host, MUST be refused with `usage_rules_invalid`, exit 2, without echoing rule text.

Evidence: src/usage.rs `Rules::read` · tests/usage.rs::rules_file_limits_refuse_with_usage_rules_invalid

#### Scenario: Rules with an OMP import
- **WHEN** `foundry usage import --host omp --session FILE --rules RULES` is run
- **THEN** it exits 2 with code `usage_rules_invalid` and prints no summary

#### Scenario: A rule text that is too short
- **WHEN** one rule's text is 15 bytes long
- **THEN** the command exits 2 with code `usage_rules_invalid` and standard error does not contain that text

### Requirement: Rule outcomes are scored only when the rule reached the agent
An economics attempt MAY carry `rule_reached`. The report SHALL give `outcome_scoring.rule_gate`: attempts declaring it, scored (reached, outcome known), passed among scored, and ids of attempts whose rule did not reach the agent, which MUST NOT count as failures there. Cost and token figures are unchanged.

Evidence: src/usage/economics.rs `report` · tests/usage_economics.rs::rule_gate_scores_only_reached_rules

#### Scenario: One attempt whose rule never arrived
- **WHEN** a manifest declares three attempts with `rule_reached` true, true and false, outcomes passed, failed and failed
- **THEN** `rule_gate` shows 3 declared, 2 scored, 1 passed and lists the third attempt's id as not reached, and the token total still includes all three receipt files

### Requirement: Minimal pairs are credited only when both members pass
An economics attempt MAY carry `pair`, a label shared by two attempts of two tasks whose histories differ in one earlier fact. The report SHALL give `outcome_scoring.pairs`: pairs declared, scored (both outcomes known, neither `rule_reached: false`) and both passed.

Evidence: src/usage/economics.rs `report` · tests/usage_economics.rs::minimal_pair_needs_both_members

#### Scenario: A default answer right for only one member
- **WHEN** a pair's first attempt passed and its second failed
- **THEN** `pairs` shows 1 declared, 1 scored and 0 both passed, while the completion count still includes the passed task

### Requirement: Minimal pair labels are checked
A `pair` label MUST name exactly two attempts of two different tasks. A label on one attempt, on more than two, or on two attempts of one task MUST be refused with `economics_invalid`, and no report is printed.

Evidence: src/usage/economics.rs `report` · tests/usage_economics.rs::minimal_pair_needs_both_members

#### Scenario: A pair label used once
- **WHEN** only one attempt carries a given `pair` label
- **THEN** the command fails with `economics_invalid` and prints no report

#### Scenario: A pair inside one task
- **WHEN** two attempts of the same task share a `pair` label
- **THEN** the command fails with `economics_invalid` and prints no report
