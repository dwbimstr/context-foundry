# client-setup Specification

## Purpose
Client setup is everything an operator does to get an agent application (a "host", such as ChatGPT desktop, Codex or OMP) talking to Context Foundry for one project: installing the `foundry` program, preparing the project's store (the private directory that holds its index and saved records), writing the host's connection settings, and letting terminals, linked Git worktrees and extra desktop chats share the one process that holds the store open (the "owner"). It also covers switching new desktop chats to a verified restored copy of the store and back. Every step is explicit, edits only what Foundry itself wrote, and never prints a secret. History and rationale: [003](../../../specs/003-agent-retrieval-context/spec.md), [003 adapter economics contract](../../../specs/003-agent-retrieval-context/contracts/adapter-economics.md), [003 change-impact contract](../../../specs/003-agent-retrieval-context/contracts/indirect-change-impact.md), [002](../../../specs/002-single-owner-serving/spec.md), [015](../../../specs/015-open-source-release-lifecycle/spec.md).

## Requirements

### Requirement: A package lists and hashes everything it carries
`scripts/package.sh` SHALL build one versioned macOS arm64 archive whose manifest, `PACKAGE.json`, records the version, the Git commit, the target, the versions the program reports and the SHA-256 of every packaged file. A core package MUST NOT carry a worker program.

Evidence: scripts/package.sh · tests/install.rs::package_install_upgrade_rollback_uninstall_keep_user_data

#### Scenario: A core package is built
- **WHEN** an operator runs `scripts/package.sh --out DIR`
- **THEN** the archive's `PACKAGE.json` names the version, a 40-character commit and target `aarch64-apple-darwin`, and lists `bin/foundry` with the SHA-256 of that binary
- **AND** it lists the README, the license, the installer script and a third-party notices index, and no file under `libexec/`

### Requirement: Install places one verified version under a prefix
`scripts/install.sh install --package TGZ --prefix P` SHALL check every unpacked file against the package manifest, place the version in its own directory under the prefix, link `P/bin/foundry` to it through a `current` link, and record each file it owns with its SHA-256 in `installed.json`.

Evidence: scripts/install.sh `fetch_package`, `switch_to` · tests/install.rs::package_install_upgrade_rollback_uninstall_keep_user_data

#### Scenario: First install
- **WHEN** an operator installs a package into a new prefix
- **THEN** `P/bin/foundry` resolves to the binary inside the version directory and its SHA-256 equals the packaged binary's
- **AND** `installed.json` names that version as current, with no previous version

### Requirement: A second install into the same prefix is refused
`install` into a prefix that already holds an installation MUST exit 73 and change nothing; the operator is told to use `upgrade`.

Evidence: scripts/install.sh (install branch) · tests/install.rs::package_install_upgrade_rollback_uninstall_keep_user_data

#### Scenario: Install twice
- **WHEN** the operator runs `install` again with the same package and prefix
- **THEN** the command exits 73

### Requirement: Upgrade installs the new version beside the old one
`scripts/install.sh upgrade --package TGZ --prefix P` SHALL place the new version beside the old one, switch `current` to it, keep the old version's files and record the old version as previous.

Evidence: scripts/install.sh `switch_to` · tests/install.rs::package_install_upgrade_rollback_uninstall_keep_user_data

#### Scenario: Upgrade
- **WHEN** an operator upgrades a prefix to a newer package
- **THEN** `current` names the new version, the old version's binary is still on disk, and `installed.json` records the old version as previous

#### Scenario: Existing data after an upgrade
- **WHEN** the upgraded `foundry` reads a memory record and runs a search against a store written before the upgrade
- **THEN** both return the same bytes as before the upgrade

### Requirement: Upgrade refuses when there is nothing to upgrade or nothing new
`upgrade` MUST exit 66 when nothing is installed under the prefix, and exit 73 when the package's version is already the current one or is already installed beside it.

Evidence: scripts/install.sh (upgrade branch) · no test found

#### Scenario: The same version again
- **WHEN** an operator runs `upgrade` with the package that is already current
- **THEN** the command exits 73 and `current` is unchanged

### Requirement: Upgrade reports a store that needs upgrading and never upgrades it
For each `--store DIR` named on an upgrade, the installer SHALL say whether that store needs `foundry upgrade-store` and print the exact command when it does. It MUST NOT run that command.

Evidence: scripts/install.sh `check_store` · tests/install.rs::package_install_upgrade_rollback_uninstall_keep_user_data

#### Scenario: One current store and one old store
- **WHEN** an operator upgrades and names a store at the current schema and a store at an older schema
- **THEN** the output says the first needs no `upgrade-store` and prints `foundry --store DIR upgrade-store --to N` for the second
- **AND** the older store's schema marker is unchanged

### Requirement: Rollback switches to the previous installed version
`scripts/install.sh rollback --prefix P` SHALL switch `current` to the recorded previous version after checking that version's files against their recorded hashes. With no previous version it MUST exit 69 and change nothing.

Evidence: scripts/install.sh (rollback branch) · tests/install.rs::package_install_upgrade_rollback_uninstall_keep_user_data, tests/install.rs::interrupted_commands_recover_from_their_recorded_intent

#### Scenario: Roll back after an upgrade
- **WHEN** an operator runs `rollback` after an upgrade
- **THEN** `current` names the earlier version and that binary reads the same store and memory record

#### Scenario: Nothing to roll back to
- **WHEN** an operator runs `rollback` on a prefix that has only ever had one version
- **THEN** the command exits 69

### Requirement: Lifecycle commands refuse while an installed program is running
Upgrade, rollback, disable and uninstall MUST exit 75 and change nothing while any process of the user runs an executable under the prefix, found by executable path and not by name. Upgrade MUST check again immediately before it switches versions and remove the version it had prepared.

Evidence: scripts/install.sh `refuse_if_busy` · tests/install.rs::package_install_upgrade_rollback_uninstall_keep_user_data

#### Scenario: Upgrade while the installed server runs
- **WHEN** an installed `foundry mcp` process is serving and the operator runs `upgrade`
- **THEN** the command exits 75, `current` still names the old version and the new version's directory does not exist

#### Scenario: A server starts while the upgrade prepares
- **WHEN** an installed `foundry mcp` process starts after the upgrade's first check and before its switch
- **THEN** the upgrade exits 75 naming that process ID, and the prepared version is removed

### Requirement: One lifecycle command runs at a time
Every installer command SHALL hold the lock directory `P/lib/context-foundry/.lock` while it works. A live command's lock MUST cause exit 75 with nothing changed; a dead command's lock SHALL be reclaimed; a lock that is not a real directory MUST be refused with exit 65 before it is read or removed.

Evidence: scripts/install.sh `take_lock` · tests/install.rs::package_install_upgrade_rollback_uninstall_keep_user_data, tests/install.rs::interrupted_commands_recover_from_their_recorded_intent

#### Scenario: A live command holds the lock
- **WHEN** the lock names a running process and the operator runs `rollback`
- **THEN** the command exits 75 and `installed.json` is byte-identical

#### Scenario: The lock is a symbolic link
- **WHEN** `.lock` is a symbolic link and the operator runs a lifecycle command
- **THEN** the command exits 65 without reading or removing what the link points at

### Requirement: Unsafe path arguments are refused before anything is created
The installer MUST exit 64 for a path argument that is empty, ends in `/` or holds any byte outside printable ASCII, and MUST NOT create or read anything for it. Each value of a repeatable option stays one separate argument.

Evidence: scripts/install.sh `check_value` · tests/install.rs::unsafe_arguments_and_linked_layouts_are_refused_before_any_change

#### Scenario: A prefix with a newline or a non-ASCII letter
- **WHEN** an operator passes such a prefix to `install`
- **THEN** the command exits 64 and no directory is created

#### Scenario: One host-file value that spans a newline
- **WHEN** an operator passes `uninstall` a `--host-config` value that contains a newline
- **THEN** the command exits 64 and the named host file is unchanged

### Requirement: The installer never works through a link or a launcher it did not make
The installer MUST exit 65, before any change, when `P/bin` or `P/lib` is a symbolic link, when a directory it manages has become a link, when `P/bin/foundry` is not the link it made, or when `current` names a version it has no record of.

Evidence: scripts/install.sh `check_layout`, `check_bin_link`, `check_current` · tests/install.rs::unsafe_arguments_and_linked_layouts_are_refused_before_any_change, tests/install.rs::package_install_upgrade_rollback_uninstall_keep_user_data

#### Scenario: An operator replaced the launcher
- **WHEN** `P/bin/foundry` has been replaced by the operator's own script and the operator runs `upgrade`
- **THEN** the command exits 65, the script is unchanged and no new version is placed

#### Scenario: A managed directory became a link
- **WHEN** a directory the installer manages has been replaced by a symbolic link and the operator runs `uninstall`
- **THEN** the command exits 65 and every file behind the link is kept

#### Scenario: The prefix's lib is a link
- **WHEN** an operator runs `install` into a prefix whose `lib` is a symbolic link
- **THEN** the command exits 65 and nothing is written through the link

### Requirement: An interrupted lifecycle command is recovered from its recorded intent
Before its first change every mutating installer command SHALL write `pending.json`: the operation, the versions involved and the target files with their hashes. The next command SHALL finish or roll back the interrupted one from that record alone, removing only recorded files whose content still matches.

Evidence: scripts/install.sh `write_pending`, `recover` · tests/install.rs::interrupted_commands_recover_from_their_recorded_intent

#### Scenario: A switch killed between its links and its record
- **WHEN** an upgrade is killed after it switched the links and the operator then runs another lifecycle command
- **THEN** that command reports that it reclaimed the lock, completes the recorded switch, removes `pending.json` and proceeds

#### Scenario: A switch killed before its links changed
- **WHEN** an upgrade is killed after placing files but before switching, and the operator runs another lifecycle command
- **THEN** the output says the interrupted upgrade was rolled back, `current` names the old version and `pending.json` is gone

### Requirement: Recovery keeps edited files and refuses unsafe states
Recovery MUST keep and report any recorded file that was edited since. It MUST exit 75 while an installed program runs, and exit 65 when `current` names a version the record does not list. An interrupted uninstall MUST exit 66 when host files still need cleaning and the installed `foundry` can no longer run.

Evidence: scripts/install.sh `recover`, `mark_hosts_done` · tests/install.rs::interrupted_commands_recover_from_their_recorded_intent

#### Scenario: A target file was edited before recovery
- **WHEN** an interrupted switch is rolled back and one of its recorded files was edited meanwhile
- **THEN** the output contains `kept (modified since install):` with that file's path, and the file is still present

#### Scenario: A server is running during recovery
- **WHEN** an installed `foundry mcp` process runs and the operator runs a command that would recover
- **THEN** the command exits 75 and `pending.json` is kept

#### Scenario: Host cleanup cannot be done
- **WHEN** an uninstall was interrupted before its host files were cleaned and `P/bin/foundry` is missing
- **THEN** the next uninstall exits 66 naming the host file and changes nothing

### Requirement: Optional worker components are built from operator profiles at install time
With `--semantic-profile FILE` or `--learning-profile FILE`, `install` and `upgrade` SHALL build the matching worker bundle from the packaged worker and write an installed copy of the profile that names the bundle. The supplied profile MUST only be read. An upgrade without profile options SHALL rebuild the components the previous version had.

Evidence: scripts/install.sh `build_semantic`, `installed_profile` · tests/install.rs::worker_components_install_as_bundles_carry_forward_and_disable

#### Scenario: Install with both profiles
- **WHEN** an operator installs a package that carries both workers and names a semantic and a learning profile
- **THEN** both bundles exist in the version directory, installed profile copies name them, and the supplied profile files are byte-identical

#### Scenario: Upgrade without profile options
- **WHEN** the operator then upgrades without naming a profile
- **THEN** the new version directory holds both bundles again

### Requirement: A worker component can be disabled without touching the rest
`disable-semantic` and `disable-learning` SHALL remove only that component's owned files, from every installed version. Later upgrades SHALL keep the component disabled until a profile option enables it again.

Evidence: scripts/install.sh `disable_state`, `finish_disable` · tests/install.rs::worker_components_install_as_bundles_carry_forward_and_disable

#### Scenario: Disable semantic retrieval
- **WHEN** the operator runs `disable-semantic`
- **THEN** only the semantic worker's owned files are gone from every installed version, and the learning worker's files remain

### Requirement: An out-of-date semantic profile disables semantic retrieval, not the upgrade
An upgrade over an installed semantic profile in descriptor format version 1 SHALL still upgrade the core, disable semantic retrieval by name and keep the previous version's bundle and profile. Packaging MUST exit 65 for a semantic profile that pins a different llama.cpp commit than the worker reports.

Evidence: scripts/install.sh `build_semantic_from_record`, scripts/package.sh · tests/install.rs::an_upgrade_over_a_v1_semantic_profile_keeps_the_core_and_disables_semantic_by_name

#### Scenario: Upgrade over a version-1 profile
- **WHEN** the operator upgrades a prefix whose installed semantic profile uses descriptor version 1
- **THEN** the core upgrade completes and the output names semantic retrieval as disabled
- **AND** `rollback` returns the old binary with its own bundle and profile

### Requirement: Uninstall removes only what the installer owns
`scripts/install.sh uninstall --prefix P` SHALL remove the owned files whose hashes still match and only the directories the installer created that are now empty. A modified owned file MUST be kept and reported. Stores, memory records, operator directories and supplied profiles MUST NOT be touched, even inside the prefix.

Evidence: scripts/install.sh `finish_uninstall`, `remove_owned`, `prune` · tests/install.rs::package_install_upgrade_rollback_uninstall_keep_user_data

#### Scenario: Uninstall with an edited owned file
- **WHEN** the operator edited one installed file and runs `uninstall`
- **THEN** the output reports that file as kept, only that file remains under the prefix, and an operator-made directory there still exists

#### Scenario: Data after uninstall
- **WHEN** another `foundry` binary reads a memory record from the project store after the uninstall
- **THEN** the store is byte-identical and the record is returned as before

### Requirement: Uninstall removes Foundry's registration from named host files first
For each `--host-config FILE`, uninstall SHALL run `foundry connect --remove-config FILE` before it deletes the program, so the host file returns to the bytes it had before the registration was applied.

Evidence: scripts/install.sh `finish_uninstall`, `record_host_config` · tests/install.rs::package_install_upgrade_rollback_uninstall_keep_user_data

#### Scenario: A Codex registration was applied
- **WHEN** the operator applied a Codex registration to a host file that did not end in a line break, and runs `uninstall --host-config FILE`
- **THEN** the host file has exactly its original bytes

### Requirement: Bootstrap inspection changes nothing
`foundry bootstrap --root ROOT` without `--apply` SHALL print a JSON report of the canonical root, the store path and each requested component's state, reason and next action, and exit 0. It MUST NOT create, open, lock or modify a store, read a supplied profile or load a model.

Evidence: src/bootstrap.rs `inspect` · tests/mcp.rs::bootstrap_inspection_writes_nothing_and_apply_creates_bound_store, tests/mcp.rs::bootstrap_inspection_does_not_take_or_touch_an_owned_store

#### Scenario: Inspect a project with no store
- **WHEN** an operator runs `foundry bootstrap --root ROOT`
- **THEN** the report has `applied: false` and no store database exists afterwards

#### Scenario: Inspect while another process holds the store
- **WHEN** a server holds the store open and the operator runs inspection
- **THEN** inspection succeeds, reports no workspace ID, and the store directory's file list is unchanged

#### Scenario: A profile that cannot be parsed
- **WHEN** the operator inspects with `--components lexical,semantic --profile FILE` and the file is not valid JSON
- **THEN** the command still exits 0 and no store exists

### Requirement: Inspection never reports an existing store as ready
Because inspection does not open the store, a store file that already exists SHALL be reported as `unverified`, with a next action that names `foundry status`. The overall result MUST NOT be `complete`.

Evidence: src/bootstrap.rs `inspect`, `ComponentState` · tests/mcp.rs::inspect_reports_an_existing_store_as_unverified_and_never_opens_it

#### Scenario: A file exists where the store database would be
- **WHEN** the store path holds a file that is not a database and the operator runs inspection
- **THEN** the command exits 0, `complete` is false, the lexical reason says `unverified`, and the file's bytes are unchanged

### Requirement: The store defaults to a directory inside the project root
When `--store` is not given, `bootstrap` and `connect` SHALL use `<canonical-root>/.context-foundry` as the store, where the canonical root is ROOT with symbolic links resolved. A ROOT that cannot be resolved MUST be refused before anything is written: `bootstrap` names it an invalid argument, while `connect` reports it as an internal error.

Evidence: src/bootstrap.rs `default_store`, `canonical_root`, src/adapter_cli.rs `run` · no test found

#### Scenario: No store named
- **WHEN** an operator runs `foundry bootstrap --root ROOT` without `--store`
- **THEN** the report's `store` is the `.context-foundry` directory inside the canonical root

### Requirement: Bootstrap apply creates or reuses the store for one root and indexes it
`foundry bootstrap --root ROOT --apply` SHALL create the store when none exists or open the existing one, index the source (the `lexical` component, the default) and print a report with `applied: true` and the workspace ID. Applying again SHALL reuse the same store.

Evidence: src/bootstrap.rs `apply` · tests/mcp.rs::bootstrap_inspection_writes_nothing_and_apply_creates_bound_store

#### Scenario: First apply
- **WHEN** an operator runs `foundry bootstrap --root ROOT --apply` on a project with no store
- **THEN** the report has `complete: true` and a workspace ID

#### Scenario: Apply again
- **WHEN** the operator runs the same command a second time
- **THEN** the report again has `complete: true` for the same store

### Requirement: Apply refuses a store bound to another root
Apply MUST fail with the code `wrong_workspace` when the store it opens is bound to a different root than the one named.

Evidence: src/bootstrap.rs `apply` · tests/bootstrap_semantic.rs::unchanged_bootstrap_replays_cached_vectors_without_a_worker_and_refuses_other_root

#### Scenario: A different root for an existing store
- **WHEN** an operator runs apply with `--store` pointing at a store that was created for another root
- **THEN** the command fails with code `wrong_workspace`

### Requirement: An incomplete apply exits 1 with its report
`bootstrap --apply` SHALL print its report on standard output and exit 1 whenever any requested component is not `ready`. It exits 0 only when `complete` is true. Work already committed for other components stays usable.

Evidence: src/adapter_cli.rs `run` (Bootstrap branch) · tests/mcp.rs::bootstrap_graph_request_without_artifacts_is_needs_setup_and_never_complete

#### Scenario: One component needs setup
- **WHEN** an operator runs `bootstrap --apply --components lexical,graph` without graph files
- **THEN** the command exits 1, the report shows `lexical` as `ready` and `complete: false`, and `foundry status` reports the indexed files

### Requirement: An interrupted apply is resumed, not restarted
Running `bootstrap --apply` again after an interrupted run SHALL reuse the existing store and the work already committed. It MUST NOT reinitialize the store.

Evidence: src/bootstrap.rs `apply` · tests/mcp.rs::interrupted_bootstrap_apply_reuses_committed_state

#### Scenario: Apply is killed while indexing
- **WHEN** an apply is killed during indexing and the operator runs it again
- **THEN** the second run exits 0 with `complete: true`
- **AND** the store's source revision and source count are not lower than they were after the interruption

### Requirement: Bootstrap accepts only known components
`--components` SHALL accept a comma-separated list drawn from `lexical`, `graph` and `semantic`. An unknown name or an empty list MUST be refused as an invalid argument before anything is written.

Evidence: src/bootstrap.rs `validate_components` · no test found

#### Scenario: An unknown component
- **WHEN** an operator runs `foundry bootstrap --root ROOT --components lexical,vectors`
- **THEN** the command fails with an invalid-argument error that names the three accepted components

### Requirement: The graph component needs both of its files
The `graph` component SHALL take `--graph-index FILE` and `--graph-snapshot FILE` together. Giving only one MUST be refused as an invalid argument. With neither, the component is `needs_setup` and the result is never complete.

Evidence: src/bootstrap.rs `validate_graph_args`, `apply` · tests/mcp.rs::bootstrap_graph_requires_both_files_and_semantic_needs_setup, tests/mcp.rs::bootstrap_graph_request_without_artifacts_is_needs_setup_and_never_complete

#### Scenario: Only the index file is given
- **WHEN** an operator runs apply with `--components graph --graph-index FILE` and no snapshot
- **THEN** the command fails as an invalid argument

#### Scenario: Graph requested without files
- **WHEN** an operator runs `bootstrap --apply --components lexical,graph`
- **THEN** `graph` is `needs_setup` and `lexical` is `ready`

### Requirement: A graph artifact is imported only when it is bound to this store
Apply SHALL import the graph index only when the snapshot is JSON that names this store's workspace ID and the SHA-256 of the exact index bytes. Otherwise the component MUST be `failed`, with a reason starting `unbound_artifact` or, for a digest mismatch, `stale_artifact`, and nothing is imported. Each file is limited to 64 MiB.

Evidence: src/bootstrap.rs `bound_graph_bundle` · tests/mcp.rs::bootstrap_graph_imports_a_bound_artifact_and_refuses_unbound_or_stale_ones

#### Scenario: A bound artifact
- **WHEN** the snapshot names this workspace and the index file's digest
- **THEN** the report is complete, `graph` is `ready`, and the imported relationship can be read from the store

#### Scenario: A snapshot bound to another workspace, empty or not JSON
- **WHEN** the snapshot names a different workspace ID, lacks the two fields or is not JSON
- **THEN** `graph` is `failed` with a reason starting `unbound_artifact`, `lexical` is `ready`, and the store holds no imported relationships

#### Scenario: The index changed after the snapshot was written
- **WHEN** the snapshot's digest does not match the index file
- **THEN** `graph` is `failed` with a reason starting `stale_artifact` and nothing is imported

### Requirement: Bootstrap starts model work only under explicit limits
Embedding preparation SHALL start only when `--apply`, the `semantic` component, `--profile FILE` and `--semantic-budget-seconds N` (N at least 1) are all given. A budget without those, and `--development-isolation` or `--semantic-cache-cap` without a budget, MUST be refused before any store is created.

Evidence: src/adapter_cli.rs `AdapterCommand::Bootstrap`, src/bootstrap.rs `apply` · tests/bootstrap_semantic.rs::explicit_semantic_options_refuse_invalid_admission_before_store_creation

#### Scenario: A budget without the semantic component
- **WHEN** an operator runs `bootstrap --apply --semantic-budget-seconds 60 --components lexical --profile FILE`
- **THEN** the command fails and no store directory exists

#### Scenario: A zero budget
- **WHEN** an operator gives `--semantic-budget-seconds 0`
- **THEN** the command fails and no store directory exists

#### Scenario: Isolation flag without a budget
- **WHEN** an operator runs `bootstrap --apply --development-isolation --profile FILE`
- **THEN** the command fails and no store directory exists

### Requirement: Without a budget the semantic component never claims readiness
Without a profile the `semantic` component SHALL be `needs_setup`. With a profile file but no budget it SHALL be `unverified`, because a file's existence proves nothing about the worker or prepared coverage; no model work starts and the report has no `semantic_preparation`.

Evidence: src/bootstrap.rs `semantic_setup` · tests/bootstrap_semantic.rs::inspection_and_apply_without_budget_never_claim_runtime_readiness, tests/mcp.rs::bootstrap_graph_requires_both_files_and_semantic_needs_setup

#### Scenario: Profile given without a budget
- **WHEN** an operator runs `bootstrap --apply --components lexical,semantic --profile FILE`
- **THEN** the command exits 1, `lexical` is `ready`, `semantic` is `unverified`, and the report has no `semantic_preparation`

#### Scenario: The profile file does not exist
- **WHEN** an operator applies the `semantic` component with a `--profile` path that does not exist
- **THEN** the component is `needs_setup` and the result is not complete

### Requirement: Semantic-only apply needs an indexed store
An apply that requests `semantic` without `lexical` and gives a budget MUST be refused unless the store already exists and holds a completed source scan.

Evidence: src/bootstrap.rs `apply` · tests/bootstrap_semantic.rs::semantic_only_requires_a_completed_scan_and_accepts_an_indexed_empty_root, tests/bootstrap_semantic.rs::explicit_semantic_options_refuse_invalid_admission_before_store_creation

#### Scenario: The store was never indexed
- **WHEN** an operator runs `bootstrap --apply --components semantic --profile FILE --semantic-budget-seconds 60` on a store with no completed scan
- **THEN** the command fails with a message that names the completed source scan

#### Scenario: The store was indexed first
- **WHEN** the operator indexes the root and repeats the command
- **THEN** the command succeeds and the report carries `semantic_preparation`

### Requirement: Failed or unfinished preparation leaves indexed source usable
When preparation fails or stops at its budget, the `semantic` component SHALL be `failed` or `partial`, the indexed source SHALL stay usable, and the next action SHALL repeat the chosen budget, cache cap and isolation flag.

Evidence: src/bootstrap.rs `apply`, `semantic_command` · tests/bootstrap_semantic.rs::invalid_profile_preserves_lexical_source_and_requested_retry_limits, tests/bootstrap_semantic.rs::budget_stop_is_partial_and_reuses_the_same_owned_source_store

#### Scenario: The profile is unusable
- **WHEN** preparation fails because the profile file cannot be read as a profile
- **THEN** `lexical` is `ready`, `semantic` is `failed` with a reason containing `profile_invalid`, and `foundry context` still answers from the indexed source
- **AND** the next action repeats the requested `--budget-seconds` and `--cache-cap` values

#### Scenario: The budget runs out
- **WHEN** preparation stops because its time budget is used up
- **THEN** the command exits 1, `semantic` is `partial`, and `semantic_preparation.reason_code` is `budget_exhausted`

### Requirement: Every bootstrap report states the installed versions
Every bootstrap report SHALL carry a `versions` object: the core version, the store schema version, the worker protocol versions, and the path of each optional worker program found beside the running binary (its own directory or `../libexec/`), or null. Reporting versions MUST NOT load a model or open a store.

Evidence: src/bootstrap.rs `Versions::of_running_binary` · tests/install.rs::package_install_upgrade_rollback_uninstall_keep_user_data

#### Scenario: A core-only install
- **WHEN** an operator runs `foundry bootstrap --root ROOT` with a core-only installed binary
- **THEN** `versions.core` and `versions.store_schema` match the installed build, and `versions.foundry_embed` and `versions.foundry_learn` are null

### Requirement: Connect prints the connection settings for a named host
`foundry connect --host HOST --root ROOT --print-config` SHALL print one JSON object: the host, its configuration text, the exact launch command, a project instruction block, a capability note and whether the host's file is JSON. Binary, root and store are absolute paths. Printing MUST NOT create a store, edit a file or start a server.

Evidence: src/bootstrap.rs `connect`, `PrintedConfig` · tests/mcp.rs::connect_forwards_profiles_without_loading_or_maintaining

#### Scenario: Print for a supported host
- **WHEN** an operator runs `foundry connect --host omp --root ROOT --print-config`
- **THEN** the output's `host` is `omp` and its `launch` list equals the binary followed by the arguments inside the printed configuration
- **AND** no store directory has been created

### Requirement: Connect refuses a host it does not implement
The accepted hosts are `chatgpt-desktop`, `codex`, `omp`, `claude-desktop`, `claude-code`, `opencode`, `cursor` and `antigravity`. Any other name MUST be refused with the code `host_unsupported` and exit code 2.

Evidence: src/bootstrap.rs `connect` · tests/mcp.rs::connect_refuses_unknown_hosts_with_the_named_code

#### Scenario: An unknown host
- **WHEN** an operator runs `foundry connect --host unknown-host --root ROOT --print-config`
- **THEN** the command fails with code `host_unsupported` and exit code 2

### Requirement: Connect needs an action
`connect` MUST be given `--print-config`, `--apply-config FILE` or `--remove-config FILE`. With `--host` and `--root` but none of these it is refused as an invalid argument.

Evidence: src/adapter_cli.rs `run` (Connect branch) · no test found

#### Scenario: No action named
- **WHEN** an operator runs `foundry connect --host codex --root ROOT`
- **THEN** the command fails with an invalid-argument error that lists the three options

### Requirement: ChatGPT desktop and Codex settings are a TOML table with safe defaults
For `chatgpt-desktop` and `codex`, connect SHALL print the TOML table `[mcp_servers.context-foundry]` with a tool timeout longer than the longest index timeout the server accepts, `default_tools_approval_mode = "writes"` and per-call approval for the `index` tool. Paths MUST survive a TOML parse unchanged.

Evidence: src/bootstrap.rs `connect`, `toml_string` · tests/mcp.rs::connect_prints_parseable_codex_configuration_with_policy_and_timeouts

#### Scenario: A root path with a quote, a backslash and non-ASCII characters
- **WHEN** an operator prints the configuration for `codex` with such a root
- **THEN** the text parses as TOML and its arguments contain the canonical root exactly
- **AND** `default_tools_approval_mode` is `writes`, the `index` tool's `approval_mode` is `approve`, and `tool_timeout_sec` exceeds 1200

### Requirement: The other hosts get a JSON server entry in their own collection
For `omp`, `claude-desktop`, `claude-code`, `cursor` and `antigravity`, connect SHALL print JSON with the server under `mcpServers`; for `opencode`, under `mcp`. The OMP entry SHALL carry a `timeout` longer than the longest index timeout. Paths MUST survive a JSON parse unchanged.

Evidence: src/bootstrap.rs `connect` · tests/mcp.rs::connect_prints_parseable_omp_configuration_with_policy_and_timeouts, tests/mcp.rs::managed_json_install_preserves_other_members_and_refuses_foreign_or_edited_entries

#### Scenario: OMP configuration
- **WHEN** an operator prints the configuration for `omp` with a root and store whose paths contain quotes and backslashes
- **THEN** the text parses as JSON, the entry has type `stdio`, and its arguments contain the canonical root and the absolute store path exactly

#### Scenario: OpenCode configuration
- **WHEN** an operator prints the configuration for `opencode`
- **THEN** the server entry is under `mcp`, not `mcpServers`, and applying it to a file that already has an `mcp` collection keeps that collection's other servers

### Requirement: Shared-connection settings point every host at one loopback server
With `--http-port PORT` (alias `--shared-http`) and `--token-env NAME`, the printed launch command SHALL start one shared server: `--transport streamable-http --bind 127.0.0.1:PORT --auth-token-env NAME --advertise-owner`. OMP and the TOML hosts are given its `/mcp` URL.

Evidence: src/bootstrap.rs `launch_args`, `connect` · tests/mcp.rs::connect_prints_parseable_omp_configuration_with_policy_and_timeouts, tests/mcp.rs::connect_shared_launches_expose_both_embedding_lanes_and_cli_access

#### Scenario: Shared settings for OMP
- **WHEN** an operator prints OMP settings with `--http-port 9633 --token-env FOUNDRY_MCP_TOKEN`
- **THEN** the entry has type `http` and URL `http://127.0.0.1:9633/mcp`
- **AND** the launch command contains `--bind 127.0.0.1:9633`, `--auth-token-env FOUNDRY_MCP_TOKEN` and `--advertise-owner` once each

### Requirement: Hosts that speak only standard input and output are given a bridge command
With shared-connection options, the entry printed for `claude-desktop`, `claude-code`, `opencode`, `cursor` and `antigravity` SHALL run `foundry --store DIR owner-stdio --port PORT --token-env NAME` instead of starting a server of its own.

Evidence: src/bootstrap.rs `connect` · docs/validation.md "Code and notebook review on one owner — 2026-12-03" (no automated test found)

#### Scenario: Shared settings for OpenCode
- **WHEN** an operator prints OpenCode settings with `--http-port PORT --token-env NAME`
- **THEN** the entry's command is the `owner-stdio` bridge with that port and variable name

### Requirement: Settings name the token variable and never the token
Printed settings SHALL name the bearer token only by its environment variable: `Authorization: Bearer ${NAME}` for OMP and `bearer_token_env_var = "NAME"` in TOML. The token's value MUST NOT appear anywhere in the output. `--http-port` without `--token-env` MUST be refused.

Evidence: src/bootstrap.rs `connect` · tests/mcp.rs::connect_prints_parseable_omp_configuration_with_policy_and_timeouts, tests/mcp.rs::connect_prints_parseable_codex_configuration_with_policy_and_timeouts

#### Scenario: The token is set in the environment
- **WHEN** an operator prints shared settings while the token variable holds a secret
- **THEN** the output contains the variable's name and not the secret

#### Scenario: A port without a token variable
- **WHEN** an operator gives `--http-port` without `--token-env`
- **THEN** the command fails and prints no configuration

### Requirement: Connect forwards launch options without loading them
Connect SHALL copy into the launch command: `--budget FILE`, each `--reference ROOT=STORE` as given, `--experimental-task-context`, the semantic, decision and knowledge profile flags with absolute paths, and `--development-isolation`. It MUST NOT open a profile file or add a maintenance flag.

Evidence: src/bootstrap.rs `launch_args` · tests/mcp.rs::connect_forwards_profiles_without_loading_or_maintaining, tests/mcp.rs::connect_generated_argv_serves_fallback_and_knowledge_without_generation

#### Scenario: Profiles that do not exist yet
- **WHEN** an operator prints settings with `--semantic-profile` and `--knowledge-profile` naming files that do not exist
- **THEN** the command succeeds, both appear in the arguments as absolute paths, and no argument ends in `-maintain`

#### Scenario: The printed command is used as written
- **WHEN** a server is started with the printed arguments for a store that has been indexed
- **THEN** it serves requests for that store

### Requirement: Connect refuses profile options that cannot work together
Connect MUST refuse `--development-isolation` without a semantic or decision profile, `--decision-semantic-profile` without `--experimental-task-context`, and a semantic profile and a decision profile that are different files.

Evidence: src/bootstrap.rs `launch_args`, `validate_embedding_profiles` · tests/mcp.rs::connect_forwards_profiles_without_loading_or_maintaining, tests/mcp.rs::connect_shared_launches_expose_both_embedding_lanes_and_cli_access

#### Scenario: Development isolation with only a knowledge profile
- **WHEN** an operator gives `--knowledge-profile FILE --development-isolation`
- **THEN** the command fails

#### Scenario: Two different embedding profiles
- **WHEN** an operator gives `--semantic-profile A` and `--decision-semantic-profile B`
- **THEN** the command fails

#### Scenario: The same profile for both
- **WHEN** an operator gives the same file to both flags with `--experimental-task-context`
- **THEN** the launch command carries each flag exactly once

### Requirement: The budget file handed over by connect is enforced by the launched server
`connect --budget FILE` SHALL put the file's absolute path into the launch command as `--budget FILE`, and a server started with that command SHALL apply the file's limits to what it delivers.

Evidence: src/bootstrap.rs `launch_args`, src/adapter_cli.rs `read_budget` · tests/mcp.rs::a_launched_server_enforces_the_budget_policy_handed_over_by_connect

#### Scenario: A 400-token ceiling
- **WHEN** a server is started with the printed arguments, including a budget file with a 400-token context ceiling, and a caller asks `context` for the maximum
- **THEN** the response header reports a 400-token budget limited by `context_ceiling`

### Requirement: The budget file is strict
The budget file SHALL be a JSON object of at most 64 KiB with exactly one member, `foundry_budget`, whose `v` is 1. Unknown fields, null values, a context ceiling outside 1 to 32768 tokens, a tokenizer other than `o200k_base`, and `host_request` fields under the `delivery` scope MUST each be refused.

Evidence: src/config.rs `BudgetConfig::parse`, `BudgetConfig::from_object` · tests/mcp.rs::budget_config_strictness, tests/mcp.rs::budget_config_refuses_host_request_in_delivery_scope_even_when_null

#### Scenario: An unknown tokenizer
- **WHEN** an operator starts `foundry mcp --budget FILE` with a file that names a tokenizer other than `o200k_base`
- **THEN** the command fails with an invalid-argument error and no fallback estimate is used

#### Scenario: A null field
- **WHEN** the file sets `session_context_tokens` to null
- **THEN** the command fails with an invalid-argument error

### Requirement: A whole-request budget is refused at server startup
A budget file with scope `host_request` (limits on the host's entire model request) MUST make `foundry mcp` exit 2 with the code `budget_scope_unsupported` on both transports, before any store is opened or created, because this server controls only what it delivers.

Evidence: src/config.rs `BudgetConfig::require_delivery` · tests/mcp.rs::host_request_budget_is_refused_by_both_startup_paths_before_any_store_access

#### Scenario: A whole-request budget
- **WHEN** an operator starts `foundry mcp --budget FILE` with a file whose scope is `host_request`
- **THEN** the command exits 2 with code `budget_scope_unsupported`, prints nothing on standard output, and the store directory does not exist

### Requirement: The instruction block states a preference, with task guidance only when requested
Connect SHALL print instructions telling the agent to try Foundry `search`, `context` and `retrieve` before the host's own search. `--experimental-task-context` SHALL add guidance on resuming saved work and checking saved decisions before edits; without it the text is the base block.

Evidence: src/bootstrap.rs `task_aware_instructions` · tests/mcp.rs::connect_prints_parseable_codex_configuration_with_policy_and_timeouts, tests/mcp.rs::connect_forwards_profiles_without_loading_or_maintaining

#### Scenario: Task guidance requested
- **WHEN** an operator prints settings with `--experimental-task-context`
- **THEN** `instructions` contains the phrases `after chat compaction` and `wait for the operator's choice before editing`

#### Scenario: Task guidance not requested
- **WHEN** an operator prints settings without that flag
- **THEN** `instructions` equals the base block

### Requirement: Applying to a TOML host file adds one marked block and preserves every other byte
`connect --apply-config FILE` for `chatgpt-desktop` or `codex` SHALL append the configuration between Foundry's begin and end marker lines and leave every existing byte unchanged, including bytes that are not valid UTF-8. Applying the same block again SHALL change nothing.

Evidence: src/bootstrap.rs `apply_owned_block`, `OWNED_BEGIN`, `OWNED_END` · tests/mcp.rs::owned_block_application_preserves_bytes_and_is_idempotent

#### Scenario: First apply
- **WHEN** an operator applies to a TOML file that holds their own settings and some non-UTF-8 bytes
- **THEN** the file starts with exactly the original bytes and ends with the marked block

#### Scenario: Apply twice
- **WHEN** the operator applies the same settings again
- **THEN** the file is byte-identical

### Requirement: A missing final line break is added and remembered
When the host file does not end with a line break, apply SHALL insert one before the block and record it on the begin marker line as `separator=added`, so that removal can take it back and the file stays valid TOML meanwhile.

Evidence: src/bootstrap.rs `apply_owned_block`, `OWNED_SEPARATOR_FIELD` · tests/mcp.rs::removing_the_owned_block_restores_the_host_config_bytes

#### Scenario: A file without a final line break
- **WHEN** an operator applies to a file whose last line has no line break
- **THEN** the begin marker line ends with ` separator=added` and the whole file parses as TOML with the operator's setting intact

### Requirement: Host files are replaced atomically without touching other temporary files
Foundry SHALL write a host file by creating a uniquely named temporary file beside it and renaming it into place, keeping the file's permissions. A temporary file that already existed there MUST NOT be read, overwritten or deleted, and none of Foundry's own may remain afterwards.

Evidence: src/bootstrap.rs `write_atomically` · tests/mcp.rs::owned_block_apply_never_deletes_a_preexisting_temp_sibling, tests/mcp.rs::owned_block_application_preserves_bytes_and_is_idempotent

#### Scenario: A stale temporary file sits beside the host file
- **WHEN** another program's `.foundry-tmp` file already exists beside the host file and the operator applies
- **THEN** the apply succeeds, that file's bytes are unchanged, and the directory holds no new temporary file

### Requirement: A TOML host file that Foundry cannot safely edit is left untouched
Apply and remove MUST fail with the code `manual_integration_required`, without writing, when the file has its own `[mcp_servers.context-foundry]` entry, when the marked block was edited, or when the marker text is not exactly one whole begin line followed by one whole end line.

Evidence: src/bootstrap.rs `apply_owned_block`, `owned_lines` · tests/mcp.rs::owned_block_conflicts_are_refused_without_writing, tests/mcp.rs::removing_the_owned_block_restores_the_host_config_bytes

#### Scenario: The operator already registered a server of the same name
- **WHEN** the file holds its own `[mcp_servers.context-foundry]` entry and the operator applies
- **THEN** the command fails with `manual_integration_required` and the file is byte-identical

#### Scenario: The marked block was edited
- **WHEN** a value inside the marked block was changed by hand and the operator applies different settings
- **THEN** the command fails with `manual_integration_required` and the edit is still in the file

#### Scenario: Marker text that is not a whole line
- **WHEN** the marker text appears inside a quoted value, on an indented line, with other text on its line, twice, or in reverse order
- **THEN** both apply and `--remove-config` fail with `manual_integration_required` and the file is byte-identical

### Requirement: A host file must exist and be small
Apply and remove on a TOML host file MUST fail with an invalid-argument error when the file cannot be read or is larger than 1 MiB.

Evidence: src/bootstrap.rs `read_host_config` · no test found

#### Scenario: The host file does not exist
- **WHEN** an operator runs `connect --host codex --root ROOT --apply-config FILE` and FILE does not exist
- **THEN** the command fails with an invalid-argument error and creates no file

### Requirement: Applying to a JSON host file inserts only Foundry's server entry
For a JSON host, `--apply-config FILE` SHALL insert or replace only the `context-foundry` member of the host's server collection, leaving every other member, the spacing and the line endings unchanged. It SHALL write a receipt file beside it, `FILE.context-foundry-owner.json`, holding the SHA-256 of the entry it wrote.

Evidence: src/bootstrap/json_config.rs `apply`, `Receipt` · tests/mcp.rs::managed_json_install_preserves_other_members_and_refuses_foreign_or_edited_entries

#### Scenario: Apply beside another server
- **WHEN** the JSON file already holds a server named `other` and an unrelated top-level member, and the operator applies
- **THEN** the `other` entry's original text is still present

#### Scenario: Apply twice
- **WHEN** the operator applies the same settings again
- **THEN** the file is byte-identical

### Requirement: A JSON entry Foundry did not write, or that was edited, is left untouched
On a JSON host file Foundry MUST fail with `manual_integration_required`, without writing, when a `context-foundry` entry exists that it has no receipt for, or when the entry no longer matches the receipt.

Evidence: src/bootstrap/json_config.rs `apply`, `remove`, `load_receipt` · tests/mcp.rs::managed_json_install_preserves_other_members_and_refuses_foreign_or_edited_entries, tests/mcp.rs::owned_block_conflicts_are_refused_without_writing

#### Scenario: An entry Foundry did not write
- **WHEN** the file already holds a `context-foundry` entry and no receipt exists
- **THEN** applying fails with `manual_integration_required` and the file is byte-identical

#### Scenario: The entry was edited by hand
- **WHEN** the `context-foundry` entry's command was changed by hand and the operator runs `--remove-config`
- **THEN** the command fails and the file is byte-identical

### Requirement: Removing the registration restores the host file
`foundry connect --remove-config FILE` SHALL remove exactly what `--apply-config` wrote and print `{"config": <absolute path>, "removed": true|false}`. A TOML file returns to the bytes it had before the apply. With no registration it reports `removed: false` and writes nothing.

Evidence: src/bootstrap.rs `remove_owned_block` · tests/mcp.rs::removing_the_owned_block_restores_the_host_config_bytes

#### Scenario: Apply then remove on a TOML file without a final line break
- **WHEN** an operator applies to such a file and then removes
- **THEN** the file again has exactly its original bytes

#### Scenario: Lines were added after the block
- **WHEN** the operator added a setting after the marked block and then removes
- **THEN** the block is gone and the settings before and after it are on separate lines

#### Scenario: Nothing to remove
- **WHEN** an operator runs `--remove-config` on a file with no Foundry block
- **THEN** the output reports `removed: false` and the file is unchanged

### Requirement: Removing from a JSON host file deletes only Foundry's entry
For a JSON host file that has a receipt, `--remove-config FILE` SHALL delete only the `context-foundry` entry and the receipt file. Every other member, including one the operator changed after the apply, MUST keep its text and formatting.

Evidence: src/bootstrap/json_config.rs `remove` · tests/mcp.rs::managed_json_install_preserves_other_members_and_refuses_foreign_or_edited_entries

#### Scenario: Remove after an unrelated edit
- **WHEN** the operator changes an unrelated member and then runs `--remove-config`
- **THEN** the file equals the original text with only that unrelated change

### Requirement: Removal takes only the file
`--remove-config` MUST be refused with exit code 2 when it is combined with `--host`, `--root`, a port, a token variable, a budget, a reference, a profile or any other connect option.

Evidence: src/adapter_cli.rs `AdapterCommand::Connect` (`remove_config`) · tests/mcp.rs::removing_the_owned_block_restores_the_host_config_bytes, tests/mcp.rs::connect_forwards_profiles_without_loading_or_maintaining

#### Scenario: Removal mixed with a host
- **WHEN** an operator runs `foundry connect --remove-config FILE --host codex`
- **THEN** the command exits 2

#### Scenario: Removal mixed with a profile
- **WHEN** an operator runs `foundry connect --remove-config FILE --semantic-profile P`
- **THEN** the command fails and the error names `--remove-config`

### Requirement: A shared server can publish where it is listening
`foundry mcp --transport streamable-http ... --advertise-owner` SHALL write a record readable only by its user, `.foundry-owner-v1.json`, into the store directory: process ID, project root, store location ID (the SHA-256 of the store's canonical path), loopback URL and the NAME of the token variable. It SHALL remove its own record on shutdown.

Evidence: src/shared_owner.rs `Advertisement::publish`, `Record` · tests/mcp.rs::closing_short_lived_stdio_bridges_releases_their_upstream_sessions

#### Scenario: The advertising server stops
- **WHEN** a server started with `--advertise-owner` receives a termination signal and exits
- **THEN** the store directory no longer holds `.foundry-owner-v1.json`

### Requirement: Publishing needs the shared transport
`--advertise-owner` on the default standard-input transport MUST be refused as an invalid argument.

Evidence: src/adapter_cli.rs `serve_mcp` · no test found

#### Scenario: Advertise on standard input
- **WHEN** an operator runs `foundry --store DIR mcp --root ROOT --advertise-owner`
- **THEN** the command fails with an invalid-argument error that names `streamable-http`

### Requirement: The bridge relays a standard-input host to the shared server
`foundry --store DIR owner-stdio --port PORT --token-env NAME` SHALL read the store's published record, connect to that server with the token from the named variable, confirm that the server reports the same store location ID, and relay the server's tool list and tool calls over standard input and output.

Evidence: src/shared_owner.rs `serve_stdio`, `Bridge` · tests/mcp.rs::closing_short_lived_stdio_bridges_releases_their_upstream_sessions

#### Scenario: A host starts the bridge
- **WHEN** a host starts the bridge for a store whose shared server is running and sends `initialize`
- **THEN** the bridge answers with a successful result

### Requirement: The bridge refuses settings that differ from the published record
The bridge MUST fail when its `--port` or `--token-env` differs from the published record, when the record belongs to another store location, when the token variable is unset, or when the server reports a different store.

Evidence: src/shared_owner.rs `serve_stdio`, `Record::load` · no test found

#### Scenario: The wrong port
- **WHEN** a host starts the bridge with a port other than the one in the record
- **THEN** the bridge exits with an error saying the endpoint differs from the owner's advertisement

### Requirement: The bridge releases its server session when the host goes away
When the host closes the pipe or terminates the bridge, the bridge SHALL close its session on the shared server before exiting, so that repeated short-lived hosts do not use up the server's session limit.

Evidence: src/shared_owner.rs `serve_stdio` · tests/mcp.rs::closing_short_lived_stdio_bridges_releases_their_upstream_sessions; docs/validation.md "Code and notebook review on one owner — 2026-12-03"

#### Scenario: More bridges than the session limit, one after another
- **WHEN** a host opens and closes more bridges in sequence than the server allows live sessions, some by closing the pipe and some by a termination signal
- **THEN** every bridge still completes initialization

### Requirement: Terminal reads can go through the running shared server
With the global flag `--shared-owner`, `status`, `doctor`, `search`, `context`, `retrieve`, `diff-impact` and `task-context` SHALL be answered by the store's advertised server instead of opening the store, after checking that it reports the same store location ID. The token comes from the named environment variable.

Evidence: src/cli.rs `shared_read`, src/shared_owner.rs `read` · docs/validation.md "Code and notebook review on one owner — 2026-12-03" (no automated test found)

#### Scenario: A read while the desktop holds the store
- **WHEN** a shared server holds the store and the operator runs `foundry --store DIR --shared-owner context "question"` with the token variable set
- **THEN** the answer is printed from the running server and the command does not fail with `store_busy`

### Requirement: The shared route never writes the notebook
`task-context` through `--shared-owner` or `--worktree-of` MUST accept only the reading operations `list`, `render`, `find_decisions`, `peek`, `inspect`, `change_brief` and `review_brief`, and refuse any other with a message containing `read operations only`.

Evidence: src/cli.rs `shared_read` · tests/task_context.rs::a_reconfirmed_link_is_fresh_everywhere_and_leaves_the_entry_untouched

#### Scenario: A write is attempted through the shared route
- **WHEN** an operator pipes a `reconfirm_link` request to `foundry --store DIR --shared-owner task-context`
- **THEN** the command fails and the error contains `read operations only`

### Requirement: The shared route refuses options that belong to the server
Through `--shared-owner`, `context` MUST refuse any option other than the query, `--tokens` and `--strategy`; `search` with a semantic profile, `status` with a policy file and every command not listed above MUST be refused as an invalid argument.

Evidence: src/cli.rs `shared_read` · no test found

#### Scenario: A local-only option
- **WHEN** an operator runs `foundry --store DIR --shared-owner search QUERY --semantic-profile FILE`
- **THEN** the command fails with an invalid-argument error about an unsupported shared read or local-only option

### Requirement: A linked Git worktree can read the main checkout's notebook
With `--worktree-of MAIN_STORE`, `doctor`, `status` and `task-context` SHALL be answered by the named store's advertised server, only when the current directory and that server's project root share one Git common directory. Any other command, or `--store` given as well, MUST be refused.

Evidence: src/cli.rs `shared_read`, src/shared_owner.rs `git_common` · docs/validation.md "Code and notebook review on one owner — 2026-12-03" (no automated test found)

#### Scenario: A worktree of the same repository
- **WHEN** an operator in a linked worktree pipes a `render` request to `foundry --worktree-of MAIN_STORE task-context`
- **THEN** the main checkout's notebook is printed

#### Scenario: An unrelated checkout
- **WHEN** the same command is run from a checkout of a different repository
- **THEN** the command fails and says the Git common directories differ

#### Scenario: A source read through the worktree route
- **WHEN** an operator runs `foundry --worktree-of MAIN_STORE search QUERY`
- **THEN** the command fails and tells the operator to use the checkout's own store for source reads

### Requirement: Doctor reports a running shared server
`foundry --store DIR doctor` SHALL print JSON with a `connection` field. When the store has a published record and its server answers, the value is `authenticated_http`, with the server's process ID, URL, project root and live status.

Evidence: src/shared_owner.rs `doctor`, `read` · docs/validation.md "Code and notebook review on one owner — 2026-12-03" (no automated test found)

#### Scenario: A shared server is running
- **WHEN** an operator runs `foundry --store DIR doctor` with the token variable set while the advertised server runs
- **THEN** the report has `connection: authenticated_http`, the listening URL and the server's status

### Requirement: Doctor names the state of a store with no reachable server
When a published record exists but its server cannot be reached or verified, doctor SHALL report `advertised_unavailable` with a reason. With no record it SHALL report `offline` with the root and the store's status, or, when another process holds the store, `busy_unadvertised` with the holding process IDs when they can be found.

Evidence: src/shared_owner.rs `doctor` · no test found

#### Scenario: Nothing holds the store
- **WHEN** an operator runs `doctor` on a store with no published record and no running server
- **THEN** the report has `connection: offline` and the store's status

#### Scenario: A server without a published record holds the store
- **WHEN** an operator runs `doctor` while a standard-input server holds the store
- **THEN** the report has `connection: busy_unadvertised`

### Requirement: A restored store is admitted only with proof of a saved decision
`foundry --store RESTORED verify-restore --entry-id ID` SHALL read the original store's saved notebook view (`render` output, at most 1 MiB) on standard input and print a manifest only when the restored store holds the same original decision: same author, provenance, digest, workspace and task revision. The manifest holds no decision text.

Evidence: src/mcp/desktop.rs `verified_manifest` · tests/mcp.rs::desktop_switch_pins_sessions_and_checks_the_restored_decision_before_selection

#### Scenario: The restored copy matches
- **WHEN** an operator pipes the original view to `verify-restore` for a decision the restored store also holds
- **THEN** the command exits 0 and prints a manifest naming the restored store's location ID

#### Scenario: The provenance differs
- **WHEN** the supplied view gives a different provenance for the decision
- **THEN** the command fails

### Requirement: A restored store is offered only on the shared transport with task context
`foundry mcp --desktop-restore MANIFEST` MUST be refused without `--experimental-task-context` and on the standard-input transport.

Evidence: src/adapter_cli.rs `AdapterCommand::Mcp` (`desktop_restore`), `serve_mcp` · no test found

#### Scenario: A restore manifest on standard input
- **WHEN** an operator runs `foundry mcp --root ROOT --experimental-task-context --desktop-restore FILE` without the shared transport
- **THEN** the command fails with an invalid-argument error saying the option requires shared HTTP

### Requirement: The restore manifest must name a separate copy of the same workspace
The manifest MUST be a regular file of at most 16 KiB with exactly the expected fields, an absolute store path and a location ID different from the original's. The restored directory MUST NOT contain, lie inside or overlap the original store or an admitted reference store. A manifest for another workspace is refused with `wrong_workspace`.

Evidence: src/mcp/desktop.rs `Stores::open`, `Manifest` · no test found

#### Scenario: The manifest names the original store
- **WHEN** an operator starts the server with a manifest whose location ID is the original store's
- **THEN** the server does not start and the error says the manifest must identify a different store location

### Requirement: An unusable restored copy never blocks the original
The original store and its references SHALL be opened first. When the restored copy cannot be opened, the server SHALL still serve the original, report the failure code as `restore_open_error` in `desktop_store` `describe`, and refuse to select the restored location.

Evidence: src/mcp/desktop.rs `Stores::open`, `Stores::handle` · tests/mcp.rs::desktop_switch_pins_sessions_and_checks_the_restored_decision_before_selection

#### Scenario: The restored directory is missing
- **WHEN** the manifest names a restored directory that does not exist and the server starts
- **THEN** `status` reports the original store's location ID, `describe` shows a `restore_open_error`, and selecting the restored location returns an error

#### Scenario: The restored directory holds the original's database under another name
- **WHEN** the restored directory's database file is a hard link to the original's
- **THEN** `describe` shows `restore_open_error: store_busy` and the original keeps serving

### Requirement: desktop_store describes the session's store and the selection for new chats
The `desktop_store` tool SHALL be listed only on a server started with `--desktop-restore`. `{"op":"describe"}` returns this session's location ID, the location selected for new sessions, the original and restored location IDs, the workspace ID and the identifiers and digest of the decision used as proof.

Evidence: src/mcp/desktop.rs `Stores::describe`, src/mcp/tools.rs `desktop_store` · tests/mcp.rs::desktop_switch_pins_sessions_and_checks_the_restored_decision_before_selection

#### Scenario: Describe on a fresh server
- **WHEN** a session calls `desktop_store` with `{"op":"describe"}` right after the server starts
- **THEN** `selected_location_id` equals `original_location_id`, because a server always starts on the original, and `restored_location_id` is the manifest's location

### Requirement: Selecting a store affects only chats opened afterwards
`{"op":"select","expected_location_id":…,"target_location_id":…}` SHALL change which store sessions opened afterwards use. A session that is already open, including the one that made the call, MUST stay on its own store. Switching does not merge the two stores.

Evidence: src/mcp/desktop.rs `Stores::handle`, src/mcp/tools.rs `FoundryMcp::for_session` · tests/mcp.rs::desktop_switch_pins_sessions_and_checks_the_restored_decision_before_selection

#### Scenario: Switch new chats to the restored copy
- **WHEN** a session selects the restored location, giving the original as the expected location
- **THEN** that session's `status` still reports the original location ID
- **AND** a session opened afterwards reports the restored one and can read the saved decision, which the first session cannot

#### Scenario: Switch back
- **WHEN** a session on the restored store selects the original
- **THEN** that session stays on the restored store and a session opened afterwards reports the original location ID

### Requirement: Selecting the restored copy re-checks the proof, and stale or unknown selections fail
Selecting the restored location SHALL first re-check the saved decision against the manifest and MUST fail, leaving the selection unchanged, when the restored notebook has changed since. Returning to the original SHALL still work. Select MUST fail when the target is not one of the two locations or the expected location is not the current selection.

Evidence: src/mcp/desktop.rs `Stores::handle` · tests/mcp.rs::desktop_switch_pins_sessions_and_checks_the_restored_decision_before_selection

#### Scenario: The restored notebook was edited
- **WHEN** a session on the restored store writes to the notebook, the original is selected, and a new session then tries to select the restored location again
- **THEN** the select returns an error and `describe` still shows the original as selected

#### Scenario: Repeating a stale selection
- **WHEN** a session repeats a select whose expected location is no longer the current selection
- **THEN** the call returns an error

#### Scenario: An unknown target
- **WHEN** a session selects a location ID that is neither the original nor the restored one
- **THEN** the call returns an error and the selection is unchanged
