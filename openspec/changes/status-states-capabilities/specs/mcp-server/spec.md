## ADDED Requirements

### Requirement: Status states what this owner offers
`status` SHALL include a `capabilities` object, fixed at launch, with six keys: `code_context`, `notebooks`, `memory` (a state, plus a reason when off), `desktop_store`, `transport` and `capture`. `capture` is always `explicit_submission_only`: Foundry saves only what a client submits and collects no transcript. Computing the object MUST NOT read the store or start a model.

Evidence: src/mcp/tools.rs `status` (proposed) · tests/mcp.rs::status_capabilities_agree_with_the_tool_list (proposed)

#### Scenario: Default stdio launch
- **WHEN** a client calls `status` on an owner launched with `foundry --store DIR mcp --root ROOT`
- **THEN** `capabilities` equals `{"code_context":"on","notebooks":"off","memory":{"state":"on"},"desktop_store":"off","transport":"stdio","capture":"explicit_submission_only"}`

#### Scenario: Memory disabled at launch
- **WHEN** a client calls `status` on an owner launched with `--experimental-task-context --no-memory`
- **THEN** `capabilities.notebooks` is `on` and `capabilities.memory` is `{"state":"off","reason":"no_memory_flag"}`

#### Scenario: Desktop store switch offered
- **WHEN** a client calls `status` in a session of an owner launched with `--experimental-task-context --desktop-restore MANIFEST` on the shared transport
- **THEN** `capabilities.desktop_store` is `on` and `desktop_store` is in that session's tool list

#### Scenario: Shared HTTP launch
- **WHEN** a client calls `status` through an owner launched with `--transport streamable-http`
- **THEN** `capabilities.transport` is `streamable_http`

#### Scenario: Every other status field is unchanged
- **WHEN** a client calls `status` on the same store before and after this change
- **THEN** apart from `capabilities`, the result has the same keys and values

### Requirement: Capabilities agree with the tool list
For every launch, the `capabilities` object and `tools/list` of the same session MUST agree: `memory` is on exactly when `memory` is listed, `notebooks` is on exactly when `task_context` and `diff_impact` are listed, and `desktop_store` is on exactly when `desktop_store` is listed. Neither ever changes while the owner serves.

Evidence: src/mcp/tools.rs `FoundryMcp::for_session`, `status` (proposed) · tests/mcp.rs::status_capabilities_agree_with_the_tool_list (proposed)

#### Scenario: Three launches compared
- **WHEN** a client lists tools and calls `status` on owners launched with no flags, with `--experimental-task-context`, and with `--experimental-task-context --no-memory`
- **THEN** in each case `capabilities.memory.state` is `on` exactly when `memory` is listed, and `capabilities.notebooks` is `on` exactly when `task_context` is listed

### Requirement: Each offered operation is named in its tool's description
For every listed tool whose input schema fixes `op` to an enum, each operation SHALL appear as a whole word in that tool's description, unless it is on a written unrouted list that gives a reason for each entry. An operation on that list stays reachable through the schema.

Evidence: src/mcp/tools.rs `task_context`, `desktop_store` descriptions; src/mcp/task_context.schema.json · tests/task_context.rs::every_offered_operation_is_routed_or_listed (proposed)

#### Scenario: Notebook tool on a task-context launch
- **WHEN** a client lists tools on an owner launched with `--experimental-task-context`
- **THEN** every value of `task_context`'s `op` enum outside the unrouted list appears in its description, and every value on the unrouted list is still in the enum

#### Scenario: The unrouted list today
- **WHEN** the focused test reads the unrouted list for `task_context`
- **THEN** it holds exactly `advise`, `clarify_proposal`, `forget`, `promote`, `review`, `search` and `withdraw_citation`, each with a reason

#### Scenario: A new operation without routing text
- **WHEN** an operation is added to the `op` enum and neither the description nor the unrouted list names it
- **THEN** the focused test fails and names that operation
