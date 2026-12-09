## ADDED Requirements

### Requirement: The memory-read-only flag keeps the read tools and names no write
With `--memory-read-only`, the owner SHALL keep the tool list, advertise only supported memory and notebook reads, and name the access mode on both tools.

#### Scenario: Listing tools on a read-only owner
- **WHEN** a client calls `tools/list` on a server launched with `--experimental-task-context --memory-read-only`
- **THEN** the list contains `memory` and `task_context`
- **AND** neither description contains `put`, `update`, `forget`, `approve_archive`, `handoff` or `capture`
- **AND** both tools carry the read-only annotation, which an ordinary owner does not set on them
- **AND** their input schemas describe each read's scope, required arguments, allowed combinations and byte bounds
- **AND** initialization omits instructions for writing memory or notebooks
- **AND** other tool definitions match the ordinary owner exactly

#### Scenario: Finding the rules for a new action
- **WHEN** a read-only client opens a specific work request whose governing rules are unknown
- **THEN** when a native artifact is involved, the reader checks its instructions and supported actions before querying
- **AND** initialization directs its first notebook call to workspace `find_decisions` using the operator's words for all requested actions and affected objects
- **AND** the opening request contains only that notebook call. The reader may fetch relevant memory receipts alongside it and chooses any follow-up notebook read after seeing the returned quotes
- **AND** when the request targets a specific artifact, the reader adds its relevant field names as words and its actual destination value if present to that same query
- **AND** requests without a matching artifact use only the operator's words
- **AND** the reader checks the attributed quotes for each action before relying on them
- **AND** when applying a corrected plan, the reader reopens the governing decision before writing an action the artifact accepts. For a promoted-copy action it refreshes the affected copies' signed receipts together.
- **AND** before resuming a code edit, the reader retrieves the affected dependency and caller handles again, follows stale handles to current source, and checks the callers' existing tests.

#### Scenario: A reader discovers the receipt tool first
- **WHEN** the read-only owner serves notebooks and the client loads the memory tool to decide an action
- **THEN** its description gives a complete workspace policy query without a notebook ID and explains how the governing decision and receipt support the action
- **AND** when the decision depends on edits to a promoted copy, the reader can compare its source notebook promotion revision to the current memory revision

#### Scenario: A client reuses a write from its cached catalog
- **WHEN** the client sends a valid memory or notebook write to the read-only owner
- **THEN** the normal request handler returns `unsupported_mode` without consuming a revision

Evidence: [read-only schema](../../../../../src/mcp/read_only.rs), [MCP router](../../../../../src/mcp/tools.rs), [memory checks](../../../../../tests/memory.rs) and [notebook checks](../../../../../tests/task_context.rs).

### Requirement: Status reports read-only memory access
`status` SHALL include `memory_access: "read_only"` on an owner launched with `--memory-read-only`, and SHALL omit `memory_access` otherwise.

Evidence: src/mcp/tools.rs `FoundryMcp::status` · tests/memory.rs::read_only_owner_reads_memory_and_refuses_every_write

#### Scenario: Status on a read-only owner
- **WHEN** a client calls `status` on a server launched with `--memory-read-only`
- **THEN** the result has `memory_access` equal to `read_only`

### Requirement: Read-only and no-memory cannot be combined
`foundry mcp` SHALL refuse to start when given both `--memory-read-only` and `--no-memory`, before opening the store.

Evidence: src/adapter_cli.rs `memory_read_only` (`conflicts_with = "no_memory"`) · tests/memory.rs::read_only_owner_reads_memory_and_refuses_every_write

#### Scenario: Both flags at launch
- **WHEN** an operator runs `foundry mcp --memory-read-only --no-memory`
- **THEN** the command exits with status 2 and no server starts
