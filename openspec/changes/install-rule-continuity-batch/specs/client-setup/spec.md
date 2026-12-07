# Spec Delta: client-setup

## ADDED Requirements

### Requirement: A shared read names a store with no published owner record
With `--shared-owner` or `--worktree-of`, when the store holds no owner record, each read and the standard-input bridge SHALL fail with code `owner_unadvertised` and a message naming `--advertise-owner`. The message MUST NOT carry operating-system error text. `doctor` is unchanged.

Evidence: src/shared_owner.rs `Record::load` · src/error.rs `FoundryError::OwnerUnadvertised` · tests/mcp.rs::a_shared_read_names_a_missing_owner_record

#### Scenario: An unadvertised server holds the store
- **WHEN** a server started without `--advertise-owner` holds the store and an operator runs `foundry --store DIR --shared-owner status`
- **THEN** the command fails with code `owner_unadvertised`, its message names `--advertise-owner`, and it contains neither `os error` nor `store_busy`

#### Scenario: No server is running
- **WHEN** no process holds the store and an operator runs `foundry --store DIR --shared-owner task-context` with a `render` request
- **THEN** the command fails with code `owner_unadvertised` and the store is not opened

#### Scenario: The session hook carries the same code
- **WHEN** `foundry --store DIR --shared-owner session-hook --task-id ID` receives a `compact` event for such a store
- **THEN** it exits 0 and its one unverified line carries `owner_unadvertised` and names `--advertise-owner`

#### Scenario: A damaged record keeps its own refusal
- **WHEN** the owner record exists but is not a regular file of at most 8,192 bytes
- **THEN** the read fails as it does today and does not report `owner_unadvertised`

#### Scenario: The store directory does not exist
- **WHEN** an operator runs `foundry --store MISSING --shared-owner status`
- **THEN** the command fails with code `store_not_found` and its message carries no operating-system error text
