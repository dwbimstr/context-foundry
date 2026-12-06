## ADDED Requirements

### Requirement: The memory-read-only flag keeps the read tools and names no write
With `--memory-read-only`, the owner SHALL list the same tools as without it, and the descriptions of `memory` and `task_context` MUST name no write operation and MUST say that memory is read-only on this owner.

Evidence: src/mcp/tools.rs `FoundryMcp::for_session`, `READ_ONLY_MEMORY` and `READ_ONLY_TASK_CONTEXT`; src/adapter_cli.rs `--memory-read-only` · tests/memory.rs::read_only_owner_reads_memory_and_refuses_every_write

#### Scenario: Listing tools on a read-only owner
- **WHEN** a client calls `tools/list` on a server launched with `--experimental-task-context --memory-read-only`
- **THEN** the list contains `memory` and `task_context`
- **AND** neither description contains `put`, `update`, `forget`, `approve_archive`, `handoff` or `capture`
- **AND** both tools carry the read-only annotation, which an ordinary owner does not set on them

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
