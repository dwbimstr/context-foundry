## MODIFIED Requirements

### Requirement: Control calls answer without taking the store
Calls only controlling a background task SHALL answer without taking the store: `index` with `knowledge` (`--knowledge-profile`) and with `semantic` during semantic preparation (`--semantic-profile`). `desktop_store` `describe` and a return to the original SHALL never wait: each store has its own slot, and the copy is read only when its slot is free, else reported `busy`.

Evidence: src/mcp/tools.rs `index`, `index_semantic`; src/mcp/desktop.rs `Stores::handle`, `Stores::recheck` · no test found

#### Scenario: Describing the desktop store during an index
- **WHEN** a client of an owner launched with `--desktop-restore` calls `desktop_store` with `{"op":"describe"}` while an `index` call holds the store
- **THEN** the call returns the store locations instead of `busy`

#### Scenario: Describing while the copy is held
- **WHEN** a session on the restored copy holds its slot and another session calls `describe`
- **THEN** the call returns the store locations with `restored_unchanged_since_admission` null and `restored_check_error` `busy`

## ADDED Requirements

### Requirement: Status tells a resumed chat not to edit from another store's decisions
With notebooks enabled, the `status` tool description SHALL say that a restored copy keeps the workspace ID, and that when the operator names another `store_location_id` the connection serves a different store, so the client does not edit from its decisions and reports both IDs and asks.

Evidence: the notebooks `status` description in src/mcp/tools.rs · tests/task_context.rs::experimental_mcp_tool_is_opt_in_and_matches_cli_state

#### Scenario: A chat on the original store is given the copy's location
- **WHEN** a client lists the tools of a server with notebooks
- **THEN** the `status` description names the `store_location_id` comparison and says not to edit from a different store's decisions
