## MODIFIED Requirements

### Requirement: desktop_store describes the session's store and the selection for new chats
Only a `--desktop-restore` server SHALL list `desktop_store`. `describe` returns this session's and the selected location IDs, both store location IDs, the workspace ID and, as `admitted_decision`, the identifiers and digest of the decision admitted as proof, not the copy's current notebook.

Evidence: src/mcp/desktop.rs `Stores::describe`, src/mcp/tools.rs `desktop_store` · tests/mcp.rs::desktop_switch_pins_sessions_and_checks_the_restored_decision_before_selection

#### Scenario: Describe on a fresh server
- **WHEN** a session calls `desktop_store` with `{"op":"describe"}` right after the server starts
- **THEN** `selected_location_id` equals `original_location_id`, because a server always starts on the original, and `restored_location_id` is the manifest's location

## ADDED Requirements

### Requirement: A store copied while its owner ran can be served
When the owner record in a store names another store location, a shared read SHALL say the record was copied with the store and that starting this store's owner with `--advertise-owner` replaces it. An owner started with `--advertise-owner` SHALL replace that record. Every other invalid record keeps its refusal.

Evidence: src/shared_owner.rs `Record::load`, `Advertisement::publish` · tests/mcp.rs::an_owner_replaces_a_record_copied_from_another_store

#### Scenario: A restored copy carries the original's record
- **WHEN** a store holds the owner record another store's owner published and an operator starts an owner on it with `--advertise-owner`
- **THEN** the owner starts, the record names this store, and a shared `status` read succeeds

### Requirement: describe says whether the copy is unchanged since admission
`describe` and a return to the original SHALL report `restored_unchanged_since_admission`, read from the copy: true while its notebook is at the admitted revision with that decision, false after any edit there, when selecting the copy is refused, and null with `restored_check_error` when the copy is unavailable or busy.

Evidence: src/mcp/desktop.rs `Stores::describe`, `Stores::recheck` · tests/mcp.rs::desktop_switch_pins_sessions_and_checks_the_restored_decision_before_selection

#### Scenario: The copy moved past its admission
- **WHEN** a session on the restored store writes to the admitted notebook and then selects the original
- **THEN** `admitted_decision` still names the admitted revision and `restored_unchanged_since_admission` is false

#### Scenario: The copy cannot be opened
- **WHEN** the manifest names a restored directory that does not exist
- **THEN** `describe` shows a `restore_open_error` and `restored_unchanged_since_admission` is null
