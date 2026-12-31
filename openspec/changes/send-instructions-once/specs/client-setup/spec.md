## MODIFIED Requirements

### Requirement: The instruction block states a preference, with task guidance only when requested
Connect SHALL print instructions telling the agent to try Foundry `search`, `context` and `retrieve` before the host's own search. `--experimental-task-context` SHALL add guidance on saved work and saved decisions; without it the text is the base block. For `claude-code` it SHALL add only the guidance that host cuts from the server's own instructions.

Evidence: src/bootstrap.rs `task_aware_instructions` · tests/mcp.rs::connect_forwards_profiles_without_loading_or_maintaining

#### Scenario: Task guidance requested
- **WHEN** an operator prints settings for a host other than `claude-code` with `--experimental-task-context`
- **THEN** `instructions` contains the phrases `after chat compaction` and `wait for the operator's choice before editing`

#### Scenario: Task guidance requested for Claude Code
- **WHEN** an operator prints settings for `claude-code` with `--experimental-task-context`
- **THEN** every guidance bullet printed for the other hosts is in `instructions` or in the first 4,096 characters of the server's `initialize` instructions, and none is in both

#### Scenario: Task guidance not requested
- **WHEN** an operator prints settings without that flag
- **THEN** `instructions` equals the base block
