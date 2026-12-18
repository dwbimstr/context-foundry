## ADDED Requirements

### Requirement: A session-start hook re-delivers one task's view after compaction or resume
`foundry session-hook --task-id ID` SHALL read one host hook event (JSON, at most 64 KiB) on standard input. When its `source` is `compact` or `resume` it SHALL print that task's current `render` for the store's workspace. Its output is a JSON object `hookSpecificOutput` with `hookEventName: "SessionStart"` and `additionalContext`.

Evidence: src/cli.rs `session_hook` and `hook_view` · tests/cli.rs::session_hook_redelivers_the_view_after_compact_and_stays_silent_on_startup

#### Scenario: After a compaction
- **WHEN** a store holds a task with a requirement and a decision, and `{"hook_event_name":"SessionStart","source":"compact"}` is piped to `foundry --store DIR session-hook --task-id TASK`
- **THEN** standard output parses as JSON, `hookSpecificOutput.additionalContext` contains the requirement's full text, the decision's ID and the task's revision, and the exit code is 0

#### Scenario: After a resume
- **WHEN** the same command receives `source: "resume"`
- **THEN** it prints the same view

### Requirement: The hook stays silent outside compaction and resume
For any other `source` (`startup`, `clear`, `fork`, missing or unknown), and for input that is not one JSON event of at most 64 KiB, `session-hook` SHALL print nothing and exit 0 without opening the store or contacting a server.

Evidence: src/cli.rs `session_hook` and `hook_view` · tests/cli.rs::session_hook_redelivers_the_view_after_compact_and_stays_silent_on_startup

#### Scenario: A new session
- **WHEN** `{"source":"startup"}` is piped to `session-hook` for a store directory that does not exist
- **THEN** standard output is empty and the exit code is 0

### Requirement: The re-delivered view is labelled and bounded
`additionalContext` SHALL start with one line naming the task, its revision and the hook `source`, saying the view is untrusted project data, that `hypothesis` rows are unverified leads, and that a `caller_summary` row's `dropped_key_tokens` are missing from its summary. The whole text MUST fit `--max-bytes` (default 8192, accepted 1024 to 9000).

Evidence: src/cli.rs `session_hook` and `hook_view` · tests/cli.rs::session_hook_redelivers_the_view_after_compact_and_stays_silent_on_startup

#### Scenario: A hypothesis in the view
- **WHEN** the task holds a hypothesis saved by `handoff` and the hook runs after `compact`
- **THEN** `additionalContext` is at most 8192 bytes, its first line says hypothesis rows are unverified, and the hypothesis row has `kind: "hypothesis"`

#### Scenario: A limit outside the accepted range
- **WHEN** `session-hook` is run with `--max-bytes 20000`
- **THEN** the command fails with an invalid-argument error before reading the store

#### Scenario: A task ID that is not an ID
- **WHEN** `session-hook` is run with a `--task-id` outside `[A-Za-z0-9_-]{1,128}`
- **THEN** the command fails with an invalid-argument error and prints nothing

### Requirement: Each round is checked against the saved originals
Every `session-hook` delivery SHALL render from the notebook's saved entries, so a folded row's `dropped_key_tokens` in each round are computed against its saved original, not against what an earlier round delivered.

Evidence: src/cli.rs `hook_view`; src/task_context.rs `render_view` · tests/cli.rs::session_hook_rounds_keep_protected_text_and_name_dropped_tokens

#### Scenario: Three compaction rounds with a fold in between
- **WHEN** the hook runs after `compact` three times, and between the first and second run a decision "Never archive a reviewer copy under .archive/" is folded to "Archive reviewer copies"
- **THEN** every round contains each requirement's full text, the first round shows the decision in full, and the second and third rounds show its row with `dropped_key_tokens` `["never", ".archive/"]`

### Requirement: A hook that cannot read the view says the decisions are unverified
When the view cannot be read, `session-hook` SHALL still exit 0. Its `additionalContext` is one line of at most 512 bytes naming the task, the error code and reason, and that its saved decisions are unverified until reopened with `task_context` `render`.

Evidence: src/cli.rs `session_hook` · tests/cli.rs::session_hook_reports_an_unreadable_view_as_unverified

#### Scenario: The task does not exist
- **WHEN** the hook runs after `compact` with a `--task-id` the store does not hold
- **THEN** the exit code is 0 and `additionalContext` contains the task ID, `not_found` and the word `unverified`

#### Scenario: The store is held by another process
- **WHEN** a server holds the store and the hook runs after `compact` without `--shared-owner`
- **THEN** the exit code is 0 and `additionalContext` contains `store_busy` and the word `unverified`

#### Scenario: No server has published an owner record
- **WHEN** `--shared-owner session-hook` runs for a store whose server was started without `--advertise-owner`, or with no server running
- **THEN** the exit code is 0 and `additionalContext` is the unverified line with code `owner_unadvertised`, naming `--advertise-owner` and no operating-system error text

#### Scenario: Protected entries exceed the budget
- **WHEN** the task's protected entries alone exceed `--max-bytes`
- **THEN** the exit code is 0 and `additionalContext` is the unverified line with the budget refusal's code, not a partial view

### Requirement: The hook reads only the event's source
`session-hook` MUST NOT open, read or record the transcript path or any other path given in the hook event, and MUST NOT write the notebook. It reads only `source` and, when present, checks that `hook_event_name` is `SessionStart`.

Evidence: src/cli.rs `session_hook` and `hook_view` · tests/cli.rs::session_hook_redelivers_the_view_after_compact_and_stays_silent_on_startup

#### Scenario: A transcript path that does not exist
- **WHEN** the event carries `transcript_path` naming a file that does not exist and `source: "compact"`
- **THEN** the view is printed as usual and the notebook's revision is unchanged

#### Scenario: Another hook event
- **WHEN** the event's `hook_event_name` is `PreCompact`
- **THEN** standard output is empty and the exit code is 0

### Requirement: Text output for hosts without the Claude Code hook shape
With `--format text`, `session-hook` SHALL print `additionalContext`'s text alone, with no JSON wrapper, under the same source, bound and failure rules.

Evidence: src/cli.rs `session_hook` and `hook_view` · tests/cli.rs::session_hook_redelivers_the_view_after_compact_and_stays_silent_on_startup

#### Scenario: Plain text
- **WHEN** the hook runs after `compact` with `--format text`
- **THEN** standard output starts with the label line and does not parse as a JSON object

### Requirement: Connect prints a Claude Code session-start hook on request
With the shared-connection options and `--resume-task ID`, `connect --host claude-code --print-config` SHALL add a `session_hook` field: the text of a `hooks.SessionStart` entry, matcher `compact|resume`, running `foundry --store DIR --shared-owner session-hook --task-id ID` with each path one shell word.

Evidence: src/bootstrap.rs `session_hook` · tests/mcp.rs::connect_prints_a_session_start_hook_only_when_a_task_is_pinned

#### Scenario: A pinned task on the shared connection
- **WHEN** an operator prints Claude Code settings with `--experimental-task-context --http-port 9633 --token-env FOUNDRY_MCP_TOKEN --resume-task TASK`
- **THEN** `session_hook` parses as JSON, its matcher is `compact|resume`, its command contains `--shared-owner`, `session-hook` and `--task-id TASK`, and no file was written

#### Scenario: A store path with a space, a quote and a dollar sign
- **WHEN** the store directory is named `store 'q' $HOME` and a shell splits the printed command
- **THEN** the store path is one word, unchanged

#### Scenario: No pinned task
- **WHEN** the operator prints the same settings without `--resume-task`
- **THEN** the output has no `session_hook` field

### Requirement: Connect refuses a pinned task it cannot hook
`--resume-task` MUST be refused as an invalid argument, with no configuration printed and no file written, for any host other than `claude-code`, when `--experimental-task-context`, `--http-port` or `--token-env` is missing, or when the ID is outside `[A-Za-z0-9_-]{1,128}`.

Evidence: src/bootstrap.rs `session_hook` · tests/mcp.rs::connect_prints_a_session_start_hook_only_when_a_task_is_pinned

#### Scenario: A pinned task for another host
- **WHEN** the operator gives `--resume-task` with `--host codex`
- **THEN** the command fails with an invalid-argument error and prints no configuration

#### Scenario: A pinned task without the shared connection
- **WHEN** the operator gives `--resume-task` for `claude-code` without `--http-port`
- **THEN** the command fails with an invalid-argument error and prints no configuration

### Requirement: The hook note claims delivery only where it was observed
When `session_hook` is printed, the capability note SHALL say the session-start hook is printed and SHALL claim delivery only for the Claude Code version and event that a dated receipt in docs/validation.md shows. It SHALL say that other versions and events are not yet observed. Other hosts' notes MUST stay instruction-based.

Evidence: src/bootstrap.rs `SESSION_HOOK_NOTE` · tests/mcp.rs::connect_prints_a_session_start_hook_only_when_a_task_is_pinned

#### Scenario: After the replay receipt of 2026-12-08
- **WHEN** an operator prints Claude Code settings with a pinned task
- **THEN** the printed `capability` says delivery after a manual `/compact` was observed on Claude Code 2.1.339
- **AND** it says delivery after a terminal resume was observed on Claude Code 2.1.340
- **AND** it names automatic compaction observed on Claude Code 2.1.340 and keeps the instruction-based reopen

## MODIFIED Requirements

### Requirement: Terminal reads can go through the running shared server
With the global flag `--shared-owner`, `status`, `doctor`, `search`, `context`, `retrieve`, `diff-impact`, `task-context` and `session-hook` SHALL be answered by the store's advertised server instead of opening the store, after checking that it reports the same store location ID. The token comes from the named environment variable.

Evidence: src/cli.rs `shared_read` · tests/mcp.rs::session_hook_reads_through_the_shared_owner (`session-hook` only)

#### Scenario: A read while the desktop holds the store
- **WHEN** a shared server holds the store and the operator runs `foundry --store DIR --shared-owner context "question"` with the token variable set
- **THEN** the answer is printed from the running server and the command does not fail with `store_busy`

#### Scenario: A session hook while the shared server holds the store
- **WHEN** a shared server holds the store and a `compact` event is piped to `foundry --store DIR --shared-owner session-hook --task-id TASK` with the token variable set
- **THEN** the view is printed from the running server and the command does not report `store_busy`
