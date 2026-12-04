# store-recovery Specification

## Purpose
A project store is one directory that holds everything Foundry keeps for a workspace: the database file `knowledge.redb` (the authoritative data: indexed sources, memories, task notebooks, briefs, graph facts and feedback) and a `search/` directory (the search index, which is derived from that data and can be rebuilt). This capability covers how a store is created, who may open it, what happens when its format is older or newer than the binary, how a damaged or outdated search index is repaired, how an interrupted write recovers, and how a copied or moved store is identified. Its rule throughout is that nothing is created, upgraded, rebuilt or deleted unless the operator runs the command that says so. History and rationale: [001](../../../specs/001-source-state-recovery/spec.md), its [context-v2 contract](../../../specs/001-source-state-recovery/contracts/context-v2.md), [002](../../../specs/002-single-owner-serving/spec.md), [003](../../../specs/003-agent-retrieval-context/spec.md) and the [release compatibility statement](../../../docs/release.md#compatibility-and-data-preservation-for-the-first-release).

## Requirements

### Requirement: A store is created only by an explicit initializer
The system SHALL create a store only when `foundry index ROOT`, or bootstrap apply, runs against a store directory that is missing or empty. A new store records the current schema version, a new `store_id` and the workspace it is bound to.

Evidence: `src/store/lifecycle.rs` `Engine::initialize` · `tests/core.rs::explicit_initialize_and_existing_only_open`, `tests/cli.rs::cli_index_initializes_searches_and_reports_status`

#### Scenario: Index initializes a missing store
- **WHEN** `foundry --store DIR index ROOT` runs and `DIR` does not exist
- **THEN** `DIR` is created, and `foundry --store DIR status` reports the current `schema`, a `workspace_id` and `index_state` `ready`

### Requirement: Initialization validates the workspace root before creating anything
The system MUST validate the workspace root before it creates a store, so that a root that is missing or is not a directory leaves no store directory or file behind.

Evidence: `src/store/lifecycle.rs` `Engine::initialize` · `tests/core.rs::explicit_initialize_and_existing_only_open`

#### Scenario: An invalid root creates nothing
- **WHEN** `foundry --store DIR index ROOT` runs and `ROOT` does not exist
- **THEN** the command fails with code `invalid_argument` and `DIR` is not created

### Requirement: Initialization refuses a directory that is not a store
The system MUST refuse to initialize a store in a directory that already contains files but no `knowledge.redb`, returning `unrecognized_store` and leaving the directory as it was.

Evidence: `src/store/lifecycle.rs` `Engine::initialize` · `tests/core.rs::explicit_initialize_and_existing_only_open`

#### Scenario: A nonempty stray directory is refused
- **WHEN** `foundry --store DIR index ROOT` runs and `DIR` holds an unrelated file and no store
- **THEN** the command fails with code `unrecognized_store` and no store is created in `DIR`

### Requirement: The store directory and the workspace root are kept apart
The system MUST refuse, with `invalid_argument` and before writing anything, to initialize a store whose directory is the workspace root itself, and to index the store's own directory as a workspace.

Evidence: `src/store/lifecycle.rs` `Engine::initialize`, `src/store.rs` `Engine::verify_binding` · no test found

#### Scenario: The workspace root cannot double as the store
- **WHEN** `foundry --store ROOT index ROOT` runs with the same existing directory for both
- **THEN** the command fails with code `invalid_argument` and no `knowledge.redb` appears in `ROOT`

### Requirement: Every other command opens existing state only
The system SHALL treat every command other than the explicit initializer as an open of an existing store. When the store directory has no `knowledge.redb`, the command MUST fail with `store_not_found` and MUST NOT create a directory, file or table.

Evidence: `src/store/lifecycle.rs` `Engine::open_with` · `tests/core.rs::explicit_initialize_and_existing_only_open`, `tests/cli.rs::cli_exit_codes_and_bounded_errors`

#### Scenario: Status on a missing store creates nothing
- **WHEN** `foundry --store MISSING status` runs and `MISSING` does not exist
- **THEN** the command exits 1 with code `store_not_found` and `MISSING` still does not exist

### Requirement: The default store path is never created implicitly
The system SHALL use `.context-foundry` under the current directory when `--store` is not given, and MUST apply the same open-existing-only rule to that default.

Evidence: `src/cli.rs` `Cli` (`store` default) · `tests/cli.rs::cli_launched_from_another_workspace_keeps_binding_and_state`

#### Scenario: A command without --store finds no store
- **WHEN** `foundry status` runs in a directory that has no `.context-foundry`
- **THEN** the command exits 1 with code `store_not_found` and no `.context-foundry` directory appears

### Requirement: A store is bound to one workspace root
The system SHALL bind a store to the canonical path of one workspace root and MUST refuse to index a different root into it with `wrong_workspace`, before any source, revision or pending row changes.

Evidence: `src/store.rs` `Engine::verify_binding` · `tests/core.rs::wrong_root_refuses_before_any_mutation`, `tests/cli.rs::cli_exit_codes_and_bounded_errors`

#### Scenario: Indexing another root is refused
- **WHEN** `foundry --store DIR index OTHER` runs against a store bound to a different root
- **THEN** the command exits 1 with code `wrong_workspace` and `status` reports the same `source_revision` as before

### Requirement: An unbound store says so until its first index
The system SHALL answer queries on a store that has no recorded workspace (one upgraded from a format that did not record it) with `workspace_unbound`. The first explicit index MUST bind it, and the same running owner then serves queries without reopening.

Evidence: `src/store.rs` `Engine::bind_workspace` · `tests/core.rs::unbound_store_names_workspace_unbound_for_queries`, `tests/integrity.rs::unbound_upgraded_store_binds_and_serves_queries_on_the_same_owner`

#### Scenario: An unbound store names its state
- **WHEN** `foundry --store DIR search QUERY` runs against an upgraded store that was never bound to a workspace
- **THEN** the command fails with code `workspace_unbound`

#### Scenario: The first index binds the store
- **WHEN** `foundry --store DIR index ROOT` runs against that unbound store
- **THEN** `status` reports a `workspace_id`, and indexing a second, different root fails with `wrong_workspace`

### Requirement: One process owns a store at a time
The system SHALL allow only one process, the owner, to have a store open. A second process that opens it, for a read or a write, MUST fail at once with `store_busy`, exit code 3 and `retryable` true, with empty standard output. It does not wait in a queue or take the lock.

Evidence: `src/error.rs` `FoundryError::StoreBusy`, `FoundryError::exit_code` · `tests/cli.rs::cli_store_busy_exits_three_for_competing_owner`

#### Scenario: A CLI read meets a running owner
- **WHEN** `foundry --store DIR status` runs while another process has `DIR` open
- **THEN** the command exits 3, prints nothing on standard output, and its error JSON has `code` `store_busy` and `retryable` true

#### Scenario: A CLI write meets a running owner
- **WHEN** `foundry --store DIR index ROOT` runs while another process has `DIR` open
- **THEN** the command exits 3 with code `store_busy`, and once the owner exits `foundry --store DIR status` succeeds

### Requirement: A second server is refused and the first keeps serving
The system MUST refuse a second MCP server on a store that already has an owner, on either transport, with `store_busy` and exit code 3. The first owner MUST keep serving with its state intact.

Evidence: `src/error.rs` `From<redb::DatabaseError> for FoundryError` · `tests/mcp.rs::second_store_owner_is_refused`, `tests/mcp.rs::every_second_owner_is_refused_as_store_busy_while_the_http_owner_runs`

#### Scenario: A second stdio or HTTP server exits busy
- **WHEN** `foundry --store DIR mcp --root ROOT` starts, with or without `--transport streamable-http`, while an MCP owner already serves `DIR`
- **THEN** the second process exits 3 with code `store_busy`, and the first owner's `status` tool still answers with its source count unchanged

### Requirement: A briefly held search-index lock is waited out
The system SHALL wait a short, bounded time when the search index's own writer lock is still held after the database lock was obtained, for example by a child process that inherited the previous owner's file descriptor. If the lock clears in that time the open succeeds.

Evidence: `src/store.rs` `open_search` · `tests/store_lock.rs::inherited_search_lock_does_not_request_repair_after_owner_closes`

#### Scenario: An inherited lock that clears does not block the next owner
- **WHEN** an owner exits while a forked child still briefly holds its search-index lock, and `foundry --store DIR status` runs as the child lets go
- **THEN** the command succeeds with `index_state` `ready` and `pending_count` 0

### Requirement: A search-index lock that stays held is busy, not damage
The system MUST fail an open with `store_busy` when the search index's writer lock stays held past the bounded wait. It MUST NOT report `repair_required` for that reason and MUST leave the index files unchanged.

Evidence: `src/store.rs` `open_search` · `tests/store_lock.rs::persistent_search_writer_contention_is_bounded_and_never_repair_required`

#### Scenario: Persistent index-lock contention is reported as busy
- **WHEN** `foundry --store DIR status` runs while another process holds the search index's writer lock and keeps holding it
- **THEN** the command returns `store_busy` within a bounded time, and after the lock is released `status` reports `index_state` `ready` with no repair having run

### Requirement: Opening and reading a store changes none of its records
The system MUST NOT change a store's records when it is opened or read. Status, search, context, retrieve, graph reads and training export, repeated any number of times and including reads that fail, SHALL leave every authoritative row and every pending-work row as it was.

Evidence: `src/store/lifecycle.rs` `Engine::open_with` · `tests/integrity.rs::repeated_reads_leave_every_authoritative_row_and_pending_unchanged`

#### Scenario: Reads leave pending work alone
- **WHEN** `status`, `search`, `context` and `retrieve` are run repeatedly against a store that has unindexed pending work
- **THEN** `status` reports the same `source_revision` and `pending_count` afterwards as before

### Requirement: A store with an older schema requires an explicit upgrade
The system MUST refuse to open a store whose recorded schema version is older than the one the binary writes, with `upgrade_required`, exit code 2 and a message naming `upgrade-store --to` and the current version. No command upgrades a store as a side effect.

Evidence: `src/store/lifecycle.rs` `Engine::open_with` · `tests/cli.rs::cli_upgrade_and_repair_flows`, `tests/core.rs::upgrade_preserves_records_and_is_atomic`

#### Scenario: Status on an old store names the upgrade
- **WHEN** `foundry --store DIR status` runs against a store written at an older schema version
- **THEN** the command exits 2 with code `upgrade_required` and the store's schema marker is unchanged

### Requirement: A store with an unknown schema is refused by every command
The system MUST refuse a store whose recorded schema version it does not know, such as one written by a newer binary. Ordinary open, `upgrade-store` and `repair-index` SHALL each fail with `unsupported_schema` and change no record. There is no downgrade.

Evidence: `src/store/lifecycle.rs` `Engine::open_with`, `Engine::upgrade_store` · `tests/integrity.rs::unknown_schema_is_refused_and_changes_no_record`

#### Scenario: A newer store is left untouched
- **WHEN** `status`, `upgrade-store --to CURRENT` and `repair-index` are each run against a store whose schema marker is a version the binary does not know
- **THEN** each command fails with code `unsupported_schema` and the store's schema marker and rows are unchanged

### Requirement: A database with no schema marker is not a store
The system MUST refuse a `knowledge.redb` that carries no schema marker with `unrecognized_store`, on ordinary open and on `upgrade-store`.

Evidence: `src/store/lifecycle.rs` `Engine::open_with`, `Engine::upgrade_store` · no test found

#### Scenario: A database without a schema marker is refused
- **WHEN** `foundry --store DIR status` runs and `DIR/knowledge.redb` exists but records no schema version
- **THEN** the command fails with code `unrecognized_store`

### Requirement: A missing or malformed counter is corruption and is never reset
The system MUST fail with `corrupt_store` when the source revision, scan counter or scan state a command needs is missing or malformed. It MUST NOT substitute zero or a default, and MUST NOT commit a source change or an index run on top of the damaged value.

Evidence: `src/store.rs` `read_counter`, `read_scan_state` · `tests/integrity.rs::malformed_or_missing_counters_are_corrupt_store_and_never_reset`

#### Scenario: A damaged revision counter stops status and writes
- **WHEN** `foundry --store DIR status` and `foundry --store DIR index ROOT` run against a store whose `source_revision` value is missing or not a number
- **THEN** both fail with code `corrupt_store` and no source row changes

### Requirement: A missing required table is corruption and is never recreated
The system MUST refuse to open a current-schema store that lacks a table that schema requires, with `corrupt_store`. An ordinary open MUST NOT recreate the table.

Evidence: `src/store/lifecycle.rs` `Engine::open_with` · `tests/learning_data.rs::a_schema_6_store_missing_a_learning_table_is_corrupt`, `tests/brief.rs::current_schema_missing_briefs_is_corruption_and_admission_hash_checks_source_bytes`

#### Scenario: A missing required table refuses the open
- **WHEN** `foundry --store DIR status` runs against a current-schema store from which a required table was removed
- **THEN** the command fails with code `corrupt_store`

### Requirement: upgrade-store accepts only the current schema version as its target
The system SHALL upgrade a store only through `foundry upgrade-store --to N`, and MUST refuse any `N` other than the schema version the binary writes with `unsupported_mode`, exit code 2, changing nothing. On success it prints the new schema number.

Evidence: `src/store/lifecycle.rs` `Engine::upgrade_store`, `src/cli.rs` `Command::UpgradeStore` · `tests/cli.rs::cli_upgrade_and_repair_flows`

#### Scenario: An earlier target version is refused
- **WHEN** `foundry --store DIR upgrade-store --to N` runs with `N` lower than the current schema version
- **THEN** the command exits 2 with code `unsupported_mode` and the store's schema marker is unchanged

#### Scenario: The current target upgrades the store
- **WHEN** `foundry --store DIR upgrade-store --to CURRENT` runs against a store at an older schema
- **THEN** the command succeeds and `foundry --store DIR status` reports `schema` equal to the current version

### Requirement: An upgrade is all or nothing
The system SHALL apply an upgrade in one database transaction that publishes the new schema version last. An upgrade interrupted before its commit MUST leave the store row for row at its old schema; one interrupted after it MUST leave the store wholly at the new schema.

Evidence: `src/store/lifecycle.rs` `Engine::upgrade_store` · `tests/recovery.rs::exit_during_upgrade_transaction_leaves_wholly_v1`, `tests/recovery.rs::exit_after_upgrade_commit_is_wholly_v2`

#### Scenario: A process killed mid-upgrade leaves the old store
- **WHEN** the `upgrade-store` process dies after writing its changes but before committing them
- **THEN** `foundry --store DIR status` still fails with `upgrade_required`, and running `upgrade-store` again succeeds

#### Scenario: A process killed after the commit leaves the new store
- **WHEN** the `upgrade-store` process dies just after its commit
- **THEN** `foundry --store DIR status` reports the current `schema` and the same `source_count` as before the upgrade

### Requirement: Any older supported schema upgrades in one run
The system SHALL bring a store at any older supported schema to the current one in a single `upgrade-store` run, applying the steps of every schema in between in the same transaction.

Evidence: `src/store/lifecycle.rs` `Engine::upgrade_store` · `tests/core.rs::upgrade_preserves_records_and_is_atomic`, `tests/knowledge.rs::schema_nine_requires_explicit_atomic_upgrade_without_losing_sources`, `tests/boundary.rs::schema_ten_requires_atomic_explicit_upgrade`

#### Scenario: The oldest store reaches the current schema directly
- **WHEN** `foundry --store DIR upgrade-store --to CURRENT` runs once against a store at the first schema version
- **THEN** `status` reports the current `schema` without any intermediate upgrade command

### Requirement: An upgrade preserves existing records
The system MUST keep every existing source, memory, task, brief, graph, semantic, feedback and learning row through an upgrade. The upgrade only adds the tables and counters that later schemas introduced; it scans no source and calls no model.

Evidence: `src/store/lifecycle.rs` `Engine::upgrade_store` · `tests/core.rs::upgrade_preserves_records_and_is_atomic`, `tests/brief.rs::schema_seven_upgrade_is_explicit_atomic_and_preserves_task_and_memory`

#### Scenario: Sources and feedback survive the upgrade
- **WHEN** `upgrade-store --to CURRENT` completes on an old store that held one source and one training-permitted feedback row
- **THEN** `status` reports the same `source_count`, and `foundry --store DIR export-training` still prints that feedback row

### Requirement: An upgrade keeps unfinished index work
The system MUST carry pending index work through an upgrade. For a store older than the schema that introduced typed pending keys it SHALL rewrite each pending key with its type prefix, losing none, even when a source path itself looks like a typed key.

Evidence: `src/store/lifecycle.rs` `Engine::upgrade_store` · `tests/memory.rs::v2_upgrade_preserves_rows_migrates_pending_keys_and_is_all_or_nothing`, `tests/cli.rs::cli_upgrade_and_repair_flows`

#### Scenario: Pending work is still pending after the upgrade
- **WHEN** `upgrade-store --to CURRENT` completes on an old store that had one source waiting to be indexed
- **THEN** `status` reports `pending_count` 1

### Requirement: An upgrade does not rebuild the search index
The system MUST NOT rebuild the search index during an upgrade. An upgraded store whose index was built in an older index format SHALL report `repair_required` until `repair-index` is run.

Evidence: `src/store/lifecycle.rs` `Engine::upgrade_store`, `Engine::open_with` · `tests/cli.rs::cli_upgrade_and_repair_flows`, `tests/core.rs::upgrade_preserves_records_and_is_atomic`

#### Scenario: The upgraded store names the repair it still needs
- **WHEN** `foundry --store DIR status` runs right after upgrading a store whose search index predates the current index format
- **THEN** `index_state` is `repair_required` and `index_reason` mentions `search_schema`

### Requirement: Upgrading a current store only assigns a missing store identity
The system SHALL return success without changes when `upgrade-store` targets a store already at the current schema that has a `store_id`. When such a store has none, because it predates that field, the command MUST assign one, once.

Evidence: `src/store/lifecycle.rs` `Engine::upgrade_store` · `tests/task_context.rs::store_lineage_survives_copy_and_legacy_reads_require_explicit_identity_upgrade`

#### Scenario: A legacy store gains its identity only on explicit upgrade
- **WHEN** `status` runs against a current-schema store that has no `store_id`, and then `upgrade-store --to CURRENT` runs twice
- **THEN** the first status reports `store_id` as null, and status after either upgrade run reports the same non-null `store_id`

### Requirement: Status reports the state of the search index
The system SHALL report in `status` an `index_state` of `ready` when the search index is open with no work pending, `lagging` when work is pending, and `repair_required` with an `index_reason` when it cannot serve. Status MUST stay available in each state.

Evidence: `src/store/lifecycle.rs` `Engine::status` · `tests/core.rs::missing_or_corrupt_derived_index_degrades_to_repair_required`, `tests/cli.rs::cli_index_initializes_searches_and_reports_status` (the `lagging` value: no test found)

#### Scenario: A deleted index shows as repair_required
- **WHEN** `foundry --store DIR status` runs after the store's `search/` directory was removed
- **THEN** the command succeeds and reports `index_state` `repair_required`

#### Scenario: A healthy indexed store shows as ready
- **WHEN** `foundry --store DIR status` runs after `foundry --store DIR index ROOT` completed on a new store
- **THEN** it reports `index_state` `ready` and `pending_count` 0

### Requirement: A damaged search index refuses search and is never rebuilt on open
The system SHALL open a store whose search index is missing or corrupt. Search and context MUST then fail with `repair_required`, and the open MUST NOT rebuild the index or queue a rebuild.

Evidence: `src/store.rs` `open_search`, `Engine::require_search` · `tests/core.rs::missing_or_corrupt_derived_index_degrades_to_repair_required`, `tests/cli.rs::cli_upgrade_and_repair_flows`

#### Scenario: Search is refused on a corrupt index
- **WHEN** the search index files are corrupted and `foundry --store DIR search QUERY` runs
- **THEN** the command exits 1 with code `repair_required`, and `status` reports `pending_count` unchanged

### Requirement: Reads of stored data keep working without the search index
The system MUST keep serving reads that depend only on authoritative data while the search index needs repair: status, retrieve by handle, graph reads, memory get and export, and training export.

Evidence: `src/store/lifecycle.rs` `Engine::open_with` · `tests/integrity.rs::broken_search_still_serves_status_retrieve_graph_and_feedback_exports`, `tests/memory.rs::broken_lexical_index_still_reads_and_exports_and_a_corrupt_row_is_named`

#### Scenario: Retrieve still returns exact bytes
- **WHEN** the search index is corrupt and `foundry --store DIR retrieve --handle HANDLE` runs with a handle issued earlier
- **THEN** the command returns the exact stored source bytes for that handle

#### Scenario: Memory export still works
- **WHEN** the search index is corrupt and `foundry --store DIR memory export --workspace-id ID` runs
- **THEN** the live memory records are printed

### Requirement: An index in an outdated format requires an explicit repair
The system MUST treat a search index recorded under any index format other than the one the binary writes as needing repair. `status` SHALL report `repair_required` with a reason containing `search_schema`, and the search error SHALL name `repair-index`. The open writes nothing.

Evidence: `src/store.rs` `SEARCH_SCHEMA`; `src/store/lifecycle.rs` `Engine::open_with` · `tests/repair.rs::a_store_without_the_current_search_schema_needs_repair_and_repair_publishes_it`

#### Scenario: An older index format is named as the reason
- **WHEN** `foundry --store DIR status` and `foundry --store DIR search QUERY` run against a store whose recorded search-index format is older than the binary's
- **THEN** status reports `index_state` `repair_required` with `search_schema` in `index_reason`, and search fails with a `repair_required` message that names `repair-index`

### Requirement: repair-index rebuilds the search index from the stored data
The system SHALL rebuild the search index only through `foundry repair-index`. The command builds a fresh index from the stored sources and records the current index format when it finishes. Its report gives `repaired`, `quarantined_to`, `drained_sources`, `drained_memory` and `semantic_index`.

Evidence: `src/store/lifecycle.rs` `Engine::repair_index`; `src/store.rs` `RepairReport` · `tests/core.rs::explicit_repairs_rebuild_and_keep_one_quarantine`, `tests/cli.rs::cli_upgrade_and_repair_flows`

#### Scenario: Repair restores search after corruption
- **WHEN** `foundry --store DIR repair-index` runs on a store whose index was corrupted
- **THEN** the report has `repaired` true, `status` reports `index_state` `ready` and `pending_count` 0, and a search for an indexed name returns its source again

#### Scenario: Repair publishes the current index format
- **WHEN** `foundry --store DIR repair-index` runs on a store that reported `search_schema` as its repair reason
- **THEN** `status` reports `ready` and search works again

### Requirement: Repair changes no stored record
The system MUST NOT change any source, source revision, feedback row or task notebook during `repair-index`. Only the search index and the bookkeeping of the repair itself are written.

Evidence: `src/store/lifecycle.rs` `Engine::repair_index` · `tests/core.rs::explicit_repairs_rebuild_and_keep_one_quarantine`, `tests/task_context.rs::forget_recreate_never_reuses_revision_and_repair_preserves_task_bytes`

#### Scenario: The source revision is the same after a repair
- **WHEN** `foundry --store DIR repair-index` completes
- **THEN** `status` reports the same `source_revision` and `source_count` as before, and `export-training` prints the same rows

### Requirement: Repair rebuilds memory and brief search entries too
The system SHALL rebuild, in the same `repair-index` run, the search entries of every live memory record and stored brief. A memory record saved while the index was broken MUST become searchable after the repair.

Evidence: `src/store/lifecycle.rs` `Engine::repair_index` · `tests/memory.rs::a_put_while_the_index_is_broken_queues_and_repair_makes_it_searchable`, `tests/brief.rs::restart_repair_and_failed_index_commit_converge_on_the_authoritative_row`

#### Scenario: A memory saved while the index was broken becomes searchable
- **WHEN** a memory record is put while `index_state` is `repair_required`, and then `foundry --store DIR repair-index` runs
- **THEN** a memory search finds that record, and the stored record is unchanged

### Requirement: Repair keeps exactly one copy of the index it replaced
The system SHALL move the index directory that existed when a repair began to a sibling in the store named `search.quarantine-<id>`, bytes intact, and report it as `quarantined_to`. It MUST NOT delete it, and one repair keeps one quarantine however often it is rerun.

Evidence: `src/store/lifecycle.rs` `Engine::repair_index` · `tests/core.rs::explicit_repairs_rebuild_and_keep_one_quarantine`, `tests/recovery.rs::three_interrupted_retries_retain_exactly_one_original_quarantine`

#### Scenario: The corrupt original is retained
- **WHEN** `foundry --store DIR repair-index` completes on a store with a corrupt index
- **THEN** the report's `quarantined_to` names one `search.quarantine-<id>` directory inside `DIR` that holds the original corrupt files unchanged

#### Scenario: Three interrupted attempts still leave one quarantine
- **WHEN** `repair-index` fails partway three times in a row and then completes
- **THEN** `DIR` holds exactly one quarantine directory, with the original index bytes

### Requirement: A repair with no index to replace quarantines nothing
The system SHALL complete a repair when no `search/` directory exists, reporting `quarantined_to` as null and creating no quarantine directory.

Evidence: `src/store/lifecycle.rs` `Engine::repair_index` · `tests/core.rs::explicit_repair_with_missing_derived_directory_quarantines_nothing`

#### Scenario: A missing index leaves nothing to quarantine
- **WHEN** `foundry --store DIR repair-index` completes on a store whose `search/` directory was deleted
- **THEN** the report's `quarantined_to` is null, no quarantine directory exists in `DIR`, and search works

### Requirement: An interrupted repair stays marked
The system SHALL record a durable rebuild marker before a repair touches any index file and clear it only once the new index is built with no work pending. Until then the store MUST report `repair_required` and refuse search, even from a partly built replacement.

Evidence: `src/store/lifecycle.rs` `Engine::repair_index` · `tests/recovery.rs::exit_after_marker_before_any_move`, `tests/recovery.rs::exit_after_replacement_index_commit`, `tests/recovery.rs::exit_after_drain_before_marker_clear`

#### Scenario: A killed repair leaves the store marked
- **WHEN** the `repair-index` process is killed after it has begun filling the replacement index, and `status` and `search QUERY` are then run
- **THEN** status reports `index_state` `repair_required` and search fails with code `repair_required`

### Requirement: Rerunning an interrupted repair completes it
The system SHALL complete a repair when `repair-index` is run again after an interruption at any step. The stored sources, graph rows and feedback MUST be the same after the interruption and after the rerun as before the repair began.

Evidence: `src/store/lifecycle.rs` `Engine::repair_index` · `tests/recovery.rs::exit_between_quarantine_rename_and_publication`, `tests/recovery.rs::exit_after_two_enqueue_pages_commit`, `tests/recovery.rs::exit_after_schema_publication`

#### Scenario: Rerunning finishes the repair
- **WHEN** `foundry --store DIR repair-index` is run again after an interrupted repair
- **THEN** it reports `repaired` true, `status` reports `ready` with `pending_count` 0, and exactly one quarantine directory exists

#### Scenario: A repair killed after its final commit needs no rerun
- **WHEN** the `repair-index` process is killed just after it cleared the marker, and `foundry --store DIR status` runs
- **THEN** status reports `index_state` `ready` with `pending_count` 0

### Requirement: Repair never follows a symbolic link
The system MUST stop with `repair_path_conflict`, moving and deleting nothing, when the `search` path is a symbolic link or when the identity file inside the replacement directory is one, even if the link points at the right content.

Evidence: `src/store/lifecycle.rs` `Engine::repair_index` · `tests/repair.rs::replacement_path_that_is_a_symlink_is_refused_and_never_traversed`, `tests/repair.rs::replacement_with_a_symlinked_identity_is_refused_even_if_it_points_at_the_right_id`

#### Scenario: A symlinked search path is never followed
- **WHEN** `foundry --store DIR repair-index` resumes an interrupted repair and `DIR/search` has been replaced by a symbolic link to a directory outside the store
- **THEN** the command fails with code `repair_path_conflict` and the files in the linked directory are untouched

### Requirement: Repair refuses a replacement directory it cannot identify
The system MUST stop with `repair_path_conflict`, moving and deleting nothing, when on resuming the `search` directory holds files but no `rebuild_id` file whose content equals the identity recorded for this repair.

Evidence: `src/store/lifecycle.rs` `Engine::repair_index` · `tests/repair.rs::replacement_with_an_empty_identity_is_refused`, `tests/repair.rs::replacement_with_a_malformed_identity_is_refused`, `tests/repair.rs::replacement_without_identity_beside_other_files_is_refused`

#### Scenario: Unidentified files in the replacement directory are kept
- **WHEN** `foundry --store DIR repair-index` resumes an interrupted repair and `DIR/search` holds a file but its `rebuild_id` is missing, empty or different
- **THEN** the command fails with code `repair_path_conflict`, every file under `DIR` is as it was, and `status` still reports `repair_required`

### Requirement: Repair refuses an occupied quarantine name
The system MUST stop with `repair_path_conflict` when the quarantine name it recorded for the original index is already occupied by something else while the original index is still in place. It MUST NOT move the original over the occupant.

Evidence: `src/store/lifecycle.rs` `Engine::repair_index` · `tests/repair.rs::quarantine_path_conflict_after_recorded_intent_moves_nothing`

#### Scenario: An occupied quarantine name stops the repair
- **WHEN** a repair was interrupted before moving the original index, another directory then appears under the recorded quarantine name, and `repair-index` runs again
- **THEN** the command fails with code `repair_path_conflict` and both the original index and the other directory are unchanged

### Requirement: Repair reuses a replacement directory it can identify
The system SHALL, when resuming, clear and reuse a `search` directory whose `rebuild_id` matches this repair's recorded identity, and SHALL adopt a completely empty `search` directory, since it holds nothing to lose. In both cases the repair completes.

Evidence: `src/store/lifecycle.rs` `Engine::repair_index` · `tests/repair.rs::a_positively_matched_replacement_is_reset_and_completes`, `tests/repair.rs::a_completely_empty_replacement_directory_holds_nothing_and_is_adopted`

#### Scenario: A half-built replacement is reset
- **WHEN** `foundry --store DIR repair-index` resumes and `DIR/search` carries the matching `rebuild_id` beside leftover partial index files
- **THEN** the leftover files are removed, the report has `repaired` true and `status` reports `ready`

#### Scenario: An empty replacement directory is adopted
- **WHEN** `foundry --store DIR repair-index` resumes and `DIR/search` is an empty directory
- **THEN** the report has `repaired` true and exactly one quarantine directory exists

### Requirement: Repair republishes the semantic index without calling the model
In a build with the `semantic` feature, the system SHALL have `repair-index` republish the semantic search generation from the vectors already cached in the store, sending no document to the embedding model, and report the outcome in `semantic_index`.

Evidence: `src/store/lifecycle.rs` `Engine::repair_index` · `tests/neural.rs::repair_index_rebuilds_the_semantic_generation_with_zero_calls`

#### Scenario: A corrupt semantic generation is rebuilt from the cache
- **WHEN** `foundry --store DIR repair-index` runs on a prepared store whose published semantic index file was corrupted
- **THEN** the report's `semantic_index.rebuilt` is true and the embedding worker received no document request

### Requirement: Only repair recreates the disposable semantic lookup tables
In a build with the `semantic` feature, the system MUST refuse an ordinary open of a store whose disposable semantic lookup table is missing, and SHALL rebuild that table only in `repair-index`, from the cached data and without model calls.

Evidence: `src/store/lifecycle.rs` `Engine::open_with` (`repair_mapping`) · `tests/neural_retrieval.rs::explicit_repair_reconstructs_missing_disposable_mapping_tables_from_cached_authority`

#### Scenario: Repair restores a missing lookup table
- **WHEN** a store's semantic lookup table was deleted, `foundry --store DIR status` runs, and then `foundry --store DIR repair-index` runs
- **THEN** status fails before the repair and succeeds after it, with the stored sources unchanged

### Requirement: An interrupted source write leaves either the old version or the new one
The system SHALL commit a source's new bytes, revision and pending-index entry in one transaction. A crash before the commit MUST leave every row as it was. A crash after it MUST leave the new bytes stored and pending, and search MUST NOT return the old version.

Evidence: `src/store/sources.rs` `Engine::replace_source` · `tests/recovery.rs::exit_before_source_commit_leaves_the_prior_state_exactly`, `tests/recovery.rs::exit_after_source_commit_keeps_new_bytes_and_rejects_the_old_hit`

#### Scenario: A crash before the commit changes nothing
- **WHEN** an indexing process dies just before committing an edited source and `foundry --store DIR search OLD_NAME` is then run
- **THEN** the old version is returned and `status` reports the same `source_revision` and `pending_count` as before the attempt

#### Scenario: A crash after the commit hides the old version
- **WHEN** an indexing process dies just after committing an edited source, `search OLD_NAME` runs, then `foundry --store DIR refresh`, then `search NEW_NAME`
- **THEN** the first search returns no hit for the old version, and after the refresh the new version is found

### Requirement: Sources committed together survive a crash together
The system MUST leave a group of sources that one transaction commits either all at their new versions or all at their old versions after a crash. Running `index` again SHALL bring the rest up to date.

Evidence: `src/store/sources.rs` `Engine::replace_prepared_sources` · `tests/recovery.rs::source_batch_crashes_preserve_whole_commit_and_replay`, `src/store.rs::four_prepared_sources_roll_back_together_on_failure_and_cancellation`

#### Scenario: Re-indexing after a crashed batch converges
- **WHEN** an `index` process dies around a batch commit and `foundry --store DIR index ROOT` is run again
- **THEN** the second run reports a non-partial result, `status` reports `pending_count` 0, and every edited source is found at its new version

### Requirement: Interrupted index work replays to the same result
The system SHALL commit search-index changes before it clears the matching pending entries. A process that dies between those steps, or while entries are being built, MUST leave the pending entries in place, and the next `refresh` or `index` MUST replay them without duplicates.

Evidence: `src/store/indexing.rs` `Engine::refresh_index` · `tests/recovery.rs::exit_between_search_commit_and_pending_clear_replays_idempotently`, `tests/recovery.rs::exit_while_builds_are_in_flight_replays`

#### Scenario: Refresh after a crash converges
- **WHEN** an indexing process dies after committing the search index but before clearing its pending entries, and `foundry --store DIR refresh` is then run
- **THEN** `status` reports `pending_count` 0 and a search returns the new version exactly once

### Requirement: A scan that died is reported as incomplete
The system SHALL report `scan_state` `incomplete` for a store whose last workspace scan did not finish, while keeping the sources it had already committed searchable. Running `index` again MUST complete the scan.

Evidence: `src/store.rs` `read_scan_state` · `tests/recovery.rs::exit_after_early_ingestion_publication_replays_only_committed_sources`

#### Scenario: A crashed scan is reported and can be completed
- **WHEN** `foundry --store DIR status` runs after an `index` process died partway through a large workspace, and `foundry --store DIR index ROOT` is then run again
- **THEN** status reports `scan_state` `incomplete`, and the second index run reports a complete, non-partial scan with nothing pending

### Requirement: store_id identifies a store's lineage
The system SHALL assign a `store_id` once, when a store is created, and report it in `status`. A copy or restore of the store MUST report the same value; an independently created store MUST report a different one, even for the same workspace and even in the same directory.

Evidence: `src/store.rs` `StoreStatus`; `src/store/lifecycle.rs` `Engine::initialize` · `tests/task_context.rs::store_lineage_survives_copy_and_legacy_reads_require_explicit_identity_upgrade`

#### Scenario: A copied store keeps its lineage
- **WHEN** a closed store's database is copied into a new directory and `status` is run on the copy and on the original
- **THEN** both report the same `store_id`

#### Scenario: A different store placed in the same directory is told apart
- **WHEN** a store is moved aside, an independently created store is moved into its directory, and `status` is run there
- **THEN** `store_location_id` is the same as before and `store_id` is different

### Requirement: store_location_id identifies the store directory
The system SHALL report in CLI and MCP `status` a `store_location_id` that is a 64-character lowercase hexadecimal digest of the store directory's canonical path. It MUST differ between two directories and does not depend on the workspace or the data.

Evidence: `src/store/lifecycle.rs` `Engine::store_location_id` · `tests/mcp.rs::stdio_lists_the_seven_tool_catalog_and_serves_it`, `tests/task_context.rs::store_lineage_survives_copy_and_legacy_reads_require_explicit_identity_upgrade`

#### Scenario: Two stores for one workspace have different locations
- **WHEN** two stores are initialized in different directories for the same workspace root and `status` is run on each
- **THEN** they report the same `workspace_id` and different `store_location_id` values

#### Scenario: MCP status matches the CLI
- **WHEN** an MCP client calls the `status` tool on an owner serving `DIR`
- **THEN** its `store_location_id` equals the one `foundry --store DIR status` printed before the owner started

### Requirement: A whole-directory copy of a closed store opens at a new location
The system SHALL open a store that was copied or restored as a whole directory, while no owner had it open, into a different directory, with the original workspace root. It serves the saved records unchanged. Foundry has no backup command; making the copy is the operator's step.

Evidence: `src/store/lifecycle.rs` `Engine::open_with` · `docs/validation.md` "A fresh desktop chat recovers a decision from a restored store — 2026-11-28"

#### Scenario: A restored store serves its saved decision
- **WHEN** a store archive is extracted into a new directory and an MCP owner is started on it with the original workspace root
- **THEN** `status` reports the original `workspace_id` with a different `store_location_id`, and the notebook's saved decision reads back with the same revision and wording

### Requirement: A store follows a moved checkout only through a verified rebind
The system SHALL reconnect a store to a workspace moved on disk only through `foundry rebind --root NEW_ROOT`. It MUST refuse unless the original root is gone and every indexed file at the new root matches its stored hash. A successful rebind keeps `workspace_id`, `store_id` and notebooks.

Evidence: `src/store.rs` `Engine::rebind_moved` · `tests/task_context.rs::moved_checkout_preserves_notebook_and_source_identity_on_reindex` (refusal while the original root exists: no test found)

#### Scenario: A changed file blocks the rebind
- **WHEN** `foundry --store DIR rebind --root MOVED` runs after the checkout was moved and one indexed file was edited at the new location
- **THEN** the command fails and the store remains bound to the original root

#### Scenario: A verified move keeps identity and notes
- **WHEN** `foundry --store DIR rebind --root MOVED` runs after the checkout was moved with its indexed files unchanged, followed by `foundry --store DIR index MOVED`
- **THEN** both commands succeed, `status` reports the same `workspace_id` and `store_id` as before the move, and the saved notebook renders at the same revision
