# code-relationships Specification

## Purpose
Foundry stores relationships between pieces of indexed source that it did not work out by itself: file-to-file edges declared by an outside tool, compiler references imported from a SCIP file, calls and covered lines reported by a finished test run, and HTTP routes matched to the literal calls that use them in configured Python files. Every relationship keeps who supplied it and the exact source bytes it was read from, and it stops being served when those bytes change. Foundry never runs workspace code, a compiler or a test to obtain any of them. History and rationale: [005](../../../specs/005-graph-evidence-lifecycle/spec.md), [003 task evidence](../../../specs/003-agent-retrieval-context/spec.md), [graph usage](../../../docs/graph.md).

## Requirements

### Requirement: Import a declared graph bundle
A producer is an outside tool that reports relationships. `foundry import-graph FILE` SHALL replace, in one transaction, every edge the bundle's `provider` supplied before with the bundle's `edges`, and print the count as `imported_edges`. Edges from other providers MUST stay.

Evidence: src/graph/edges.rs `Engine::import_graph` · tests/core.rs::graph_preserves_producers_checks_freshness_and_reports_bounds

#### Scenario: A second provider keeps its edges
- **GIVEN** providers `one` and `two` each imported an edge leaving `a.rs`
- **WHEN** provider `one` imports a new bundle whose `edges` list is empty
- **THEN** `foundry graph a.rs` returns only the edge from provider `two`

### Requirement: A bundle edge must match indexed source
Each edge endpoint names an indexed file by `path`, a one-based `line`, a `symbol` label and the file's SHA-256 `hash`. The import SHALL refuse the whole bundle with `invalid_argument` when an endpoint does not match the indexed file, and MUST leave the provider's earlier edges in place.

Evidence: src/graph/edges.rs `Engine::import_graph_execution` · tests/core.rs::graph_preserves_producers_checks_freshness_and_reports_bounds (changed hash); other mismatches: no test found

#### Scenario: A bundle built from old bytes is refused
- **GIVEN** `c.rs` was edited and re-indexed after a bundle was produced
- **WHEN** that bundle, whose endpoint carries the old hash of `c.rs`, is imported
- **THEN** the import fails and stores nothing new

#### Scenario: An endpoint outside the file is refused
- **WHEN** an endpoint names a file that is not indexed, a line of zero or a line past the end of the file
- **THEN** the import fails with `invalid_argument`

### Requirement: Bundle vocabulary and size limits
The import SHALL refuse with `invalid_argument`, storing nothing, a bundle that uses an edge kind or evidence class outside the fixed lists, contains a field the format does not define, or exceeds a size limit.

Evidence: src/graph/edges.rs `Engine::import_graph_execution`, `GraphBundle`; src/cli.rs `Command::ImportGraph` · tests/cli.rs::cli_import_graph_refuses_malformed_bundle

#### Scenario: An unknown edge kind is refused
- **WHEN** a bundle has an edge whose `kind` is not one of `calls`, `references`, `imports`, `contains` or `depends_on`
- **THEN** the import fails with `invalid_argument` and the provider's earlier edges are unchanged

#### Scenario: An unknown evidence class is refused
- **WHEN** a bundle has an edge whose `evidence` is not one of `resolved`, `syntactic`, `inferred` or `manual`
- **THEN** the import fails with `invalid_argument`

#### Scenario: An oversized bundle is refused
- **WHEN** the bundle file is larger than 64 MiB, has more than 100,000 edges, a provider or revision that is empty or longer than 128 bytes, or a symbol label longer than 1024 bytes
- **THEN** the import fails with `invalid_argument`

### Requirement: Traverse declared edges between files
`foundry graph PATH` SHALL list stored edges leaving the named file, or arriving at it with `--reverse`, each with its provider, revision, endpoints, kind and evidence class. Traversal is by file: symbol labels are shown as supplied, never resolved. The command MUST NOT change the store.

Evidence: src/graph/edges.rs `Engine::graph` · tests/core.rs::graph_preserves_producers_checks_freshness_and_reports_bounds; tests/integrity.rs::repeated_reads_leave_every_authoritative_row_and_pending_unchanged

#### Scenario: Reverse traversal finds the caller's file
- **GIVEN** an imported edge from `a.rs` to `b.rs`
- **WHEN** the caller runs `foundry graph b.rs --reverse`
- **THEN** the result lists that edge with its provider and evidence class

#### Scenario: The result says labels are not resolved
- **WHEN** the caller runs `foundry graph` on a file with a stored edge
- **THEN** the result's `scope` field reads `file-neighborhood; supplied symbol labels`

### Requirement: Graph traversal is bounded and says when it stopped
`graph` SHALL accept `--depth` 0 to 4 (default 1) and `--edges` 1 to 256 (default 64), refuse other values with `invalid_argument`, and visit at most 64 files. When a limit ends the walk early the result MUST say `truncated: true`. An empty result is not a statement that no relationship exists.

Evidence: src/graph/edges.rs `Engine::graph` · tests/core.rs::graph_preserves_producers_checks_freshness_and_reports_bounds

#### Scenario: A budget of one edge truncates
- **GIVEN** two stored edges leave `a.rs`
- **WHEN** the caller runs `foundry graph a.rs --edges 1`
- **THEN** the result has `truncated: true`

### Requirement: Declared edges are hidden when an endpoint changes
`graph` SHALL return an edge only while both endpoint files are still indexed with the hash the edge was imported with. Any other edge MUST be left out of `edges` and counted in `stale_edges`. Edits to files that are not its endpoints do not affect a declared edge.

Evidence: src/graph/edges.rs `Engine::graph` · tests/core.rs::graph_preserves_producers_checks_freshness_and_reports_bounds

#### Scenario: Editing the target hides the edge
- **GIVEN** an imported edge from `a.rs` to `c.rs`
- **WHEN** `c.rs` is replaced with different bytes and the caller runs `foundry graph a.rs`
- **THEN** `edges` is empty and `stale_edges` is 1

### Requirement: A damaged edge row is named and the graph does not depend on search
When a stored edge row cannot be decoded, `graph` SHALL fail with the error code `graph_invalid` instead of skipping the row. `graph` SHALL keep answering while the search index is reported as needing repair.

Evidence: src/graph/edges.rs `decode_stored` · tests/integrity.rs::graph_context_builds_doors_and_never_reads_the_manual_graph; tests/integrity.rs::broken_search_still_serves_status_retrieve_graph_and_feedback_exports

#### Scenario: Search is broken but the graph answers
- **GIVEN** a store whose status reports `repair_required` for search
- **WHEN** the caller runs `foundry graph a.rs`
- **THEN** the stored edge leaving `a.rs` is returned

### Requirement: Import a completed execution artifact without running it
An execution artifact is a JSON report a test collector writes after a run. `foundry import-execution FILE` SHALL store its `calls` and `covers` observations as edges labelled `observed_by_producer`, each with a receipt of the run. It MUST NOT run the reported command or any workspace code.

Evidence: src/graph/edges.rs `Engine::import_execution` · tests/execution.rs::snapshot_execution_collections_coexist_reject_atomically_and_expire_after_any_source_edit

#### Scenario: An observation carries its receipt
- **GIVEN** a completed artifact with one `covers` observation (a test executed a line) arriving at `service.py`
- **WHEN** it is imported and the caller runs `foundry graph service.py --reverse`
- **THEN** the returned edge has an `execution` object with the artifact's SHA-256, the run name, the reported command, exit code and duration, and the observing test

### Requirement: Execution artifacts are strict and bounded
The import SHALL refuse with `invalid_argument`, leaving stored edges unchanged, an artifact that is not a completed run in the defined format, exceeds a size limit, reports a zero count or an unknown observation kind, or names an observing test that does not match indexed source.

Evidence: src/graph/edges.rs `Engine::import_execution` · tests/task_evidence.rs::observed_execution_requires_fresh_proof_and_all_delivered_endpoints (zero count); size limits: no test found

#### Scenario: A zero count is refused and nothing is replaced
- **GIVEN** an imported artifact with two observations
- **WHEN** a replacement artifact whose first observation has `count: 0` is imported
- **THEN** the import fails and `graph` still returns the two earlier observations

#### Scenario: An unfinished or malformed report is refused
- **WHEN** the artifact has `completed: false`, a version other than 1 or 2, an unknown field, or an observation kind other than `calls` or `covers`
- **THEN** the import fails with `invalid_argument`

#### Scenario: An oversized report is refused
- **WHEN** the artifact is larger than 4 MiB, has more than 16,384 observations, a run name over 128 bytes, a producer name over 100 bytes, or a command of more than 32 arguments or 4096 bytes
- **THEN** the import fails with `invalid_argument`

### Requirement: Version 2 execution artifacts are bound to one source snapshot
The source revision is a counter the store raises whenever indexed source bytes change. A version 2 artifact SHALL name a collection `scope`, the store's `workspace_id`, the `source_revision` it ran against and an `inputs` list of indexed paths with hashes, and SHALL be refused when any of these does not match the store.

Evidence: src/graph/edges.rs `Engine::import_graph_execution` · tests/execution.rs::snapshot_execution_collections_coexist_reject_atomically_and_expire_after_any_source_edit

#### Scenario: A stale revision is refused
- **WHEN** a version 2 artifact names a `source_revision` or `workspace_id` that is not the store's current one
- **THEN** the import fails and the stored observations are exactly what they were

#### Scenario: The input list must cover every endpoint
- **WHEN** an input is listed twice, has a hash that differs from the indexed file, or an observation endpoint or the observing test is missing from `inputs`
- **THEN** the import fails and stores nothing

#### Scenario: Version 1 cannot claim a snapshot
- **WHEN** a version 1 artifact supplies `scope`, `workspace_id`, `source_revision` or `inputs`
- **THEN** the import fails with `invalid_argument`

### Requirement: Execution collections replace only themselves
A version 2 import SHALL replace only the observations previously imported for the same producer and scope; that producer's other scopes MUST remain. A completed version 2 artifact with no observations SHALL clear its own collection. A version 1 import SHALL replace everything imported for that producer.

Evidence: src/graph/edges.rs `Engine::import_execution` · tests/execution.rs::snapshot_execution_collections_coexist_reject_atomically_and_expire_after_any_source_edit

#### Scenario: Clearing one collection keeps the other
- **GIVEN** collections `suite/test-a` and `suite/test-b` from one producer
- **WHEN** an empty completed artifact for `suite/test-a` is imported
- **THEN** `graph` returns only the observation whose receipt names scope `suite/test-b`

### Requirement: Version 2 observations expire on any source change
A version 2 observation is marked `freshness: workspace_revision`. It SHALL be hidden, and counted in `stale_edges`, once the source revision differs from the one it was imported at, even when the edited file is neither endpoint nor test. Restoring the earlier bytes MUST NOT bring it back.

Evidence: src/graph/edges.rs `execution_current` · tests/execution.rs::snapshot_execution_collections_coexist_reject_atomically_and_expire_after_any_source_edit

#### Scenario: A third-file edit expires the run
- **GIVEN** two version 2 observations arriving at `service.py`
- **WHEN** an indexed file that is neither endpoint nor test is edited and the caller runs `foundry graph service.py --reverse`
- **THEN** `edges` is empty and `stale_edges` is 2

#### Scenario: Reverting does not revive
- **WHEN** the edited file is restored to its earlier bytes
- **THEN** `graph` still returns no observation from that run

### Requirement: Version 1 observations expire only with their own files
A version 1 observation is marked `freshness: endpoint_only` and carries no snapshot. It SHALL be hidden only when the caller, the target or the observing test file no longer has the imported hash; an edit to any other file MUST NOT hide it.

Evidence: src/graph/edges.rs `execution_current`, `Engine::graph` · tests/execution.rs::legacy_execution_receipts_explicitly_retain_endpoint_only_freshness

#### Scenario: An unrelated edit keeps a version 1 observation
- **GIVEN** a version 1 observation between lines of `test.py`
- **WHEN** an unrelated indexed file is edited and the caller runs `foundry graph test.py --reverse`
- **THEN** the observation is returned with `freshness` equal to `endpoint_only` and no `snapshot`

### Requirement: Import compiler references from a SCIP artifact
SCIP is a file format in which a compiler tool records where symbols are defined and referenced. `foundry import-scip --index FILE --snapshot MANIFEST` SHALL import one finished SCIP file and print a JSON report. It MUST NOT run a compiler or workspace code, or download anything.

Evidence: src/scip.rs `Engine::import_scip` · tests/semantic.rs::the_cli_imports_the_real_artifact_and_prints_budgeted_references; docs/validation.md "005 compiler references — T001 and T002, 2026-10-04"

#### Scenario: A bound artifact imports completely
- **WHEN** the caller imports a SCIP file with a manifest that matches the indexed workspace
- **THEN** the command exits 0 and the report has `complete: true` and no failed documents

### Requirement: Import exit codes distinguish complete, partial, refused and cancelled
`import-scip` SHALL exit 0 only when every document was stored, 1 when the import is partial or refused, 2 for an invalid invocation or an unreadable input file, 130 when cancelled and 3 when another process owns the store. A partial or cancelled run MUST still print its report.

Evidence: src/cli.rs `Command::ImportScip` · tests/semantic.rs::the_cli_exit_codes_for_partial_cancelled_busy_and_refused_imports

#### Scenario: One malformed document makes the run partial
- **WHEN** an artifact in which one document has a range past the end of its source is imported
- **THEN** the command exits 1 with `import_incomplete`, and the report shows `complete: false`, one failed document and a failure sample naming that path

#### Scenario: A cancelled run reports what it committed
- **WHEN** the import is cancelled after two documents were stored
- **THEN** the command exits 130 with `cancelled` and the report shows `interrupted: "cancelled"` with those two documents counted

#### Scenario: A missing input file
- **WHEN** the named SCIP file does not exist or is a directory
- **THEN** the command exits 2 with `artifact_unavailable`

#### Scenario: Another process owns the store
- **WHEN** `import-scip` or `references` runs while another process holds the store
- **THEN** the command exits 3 with `store_busy`

### Requirement: The snapshot manifest is strict
The snapshot manifest is a JSON file naming the workspace, the source revision, the producer and its configuration, the SCIP file's SHA-256 and every input path with its hash. The import SHALL refuse with `invalid_argument`, before storing anything, a manifest that departs from this format.

Evidence: src/scip.rs `parse_manifest`, `ManifestHeader::validate` · tests/semantic.rs::a_malformed_manifest_is_an_invalid_argument_and_a_missing_file_is_unavailable

#### Scenario: An extra manifest field is refused
- **WHEN** a manifest has an additional field, lacks a required one, or has a version other than 1
- **THEN** the import fails with `invalid_argument` and stores nothing

#### Scenario: Malformed identities and inputs are refused
- **WHEN** the workspace id or artifact digest is not 64 lowercase hex characters, the producer name is empty, the producer name or release tag exceeds 128 bytes, an input path is absolute, an input hash is malformed, the inputs are not sorted by path, or bytes follow the JSON value
- **THEN** the import fails with `invalid_argument`

### Requirement: An input pipe with no writer is refused without waiting
The import SHALL open its input files without blocking and SHALL refuse a named pipe that has no writer instead of hanging.

Evidence: src/scip.rs `open_explicit` · tests/semantic.rs::a_fifo_without_a_writer_is_refused_without_blocking

#### Scenario: A pipe is named as the SCIP file
- **WHEN** `--index` names a pipe that no process is writing to
- **THEN** the import returns an error promptly and stores nothing

### Requirement: An artifact must be bound to the indexed snapshot
Before storing anything the import SHALL check the manifest against the store and refuse an artifact made for another workspace (`unbound_artifact`) or for other source bytes (`stale_artifact`). A refusal MUST leave earlier compiler facts and the producer's selected snapshot untouched.

Evidence: src/scip.rs `Run::prepare`, `Run::bind_inputs` · tests/semantic.rs::wrong_hash_stale_revision_and_unbound_artifacts_each_name_an_error; tests/semantic.rs::a_failed_import_preserves_the_prior_scope_bytes

#### Scenario: A manifest for another workspace is refused
- **WHEN** the manifest's `workspace_id` is not this store's, or the artifact holds a document the manifest does not list
- **THEN** the import fails with `unbound_artifact` and `references` answers as it did before

#### Scenario: A manifest for other bytes is refused
- **WHEN** the manifest's source revision is not the store's current one, its artifact digest does not match the SCIP file, or an input hash differs from the indexed file
- **THEN** the import fails with `stale_artifact`

### Requirement: Duplicate paths are refused before anything is selected
The import SHALL refuse an artifact that holds two documents for one path with `duplicate_document`, and a manifest that lists one path twice with `duplicate_input`, even when the hashes agree. Neither MUST change the producer's selected snapshot.

Evidence: src/scip.rs `Run::lookup_pass`, `Run::load_manifest` · tests/semantic.rs::duplicate_document_and_duplicate_input_paths_fail_before_selection

#### Scenario: Two documents for one file
- **WHEN** the SCIP file contains two documents whose paths normalise to the same file
- **THEN** the import fails with `duplicate_document` and earlier facts are unchanged

### Requirement: Whole-input size limits
The import SHALL refuse a SCIP file over 1 GiB with `artifact_too_large` and a manifest over 64 MiB with `manifest_too_large`, and SHALL stop with `scratch_full` when its working directory grows past 4 GiB.

Evidence: src/scip.rs `ImportLimits` · tests/semantic.rs::the_artifact_cap_is_1_gib_and_scaled_caps_fail_at_limit_plus_one; tests/semantic.rs::the_manifest_cap_is_64_mib_at_the_limit_and_over_it; tests/semantic.rs::scratch_full_stops_the_import_by_name_and_leaves_nothing_behind

#### Scenario: A manifest one byte over the limit
- **WHEN** the manifest is one byte larger than 64 MiB
- **THEN** the import fails with `manifest_too_large` and stores nothing

### Requirement: Per-document size limits fail that document by name
A document over 8 MiB, with more than 16,384 occurrences, or with a symbol name over 1024 bytes SHALL fail with `document_too_large` while other documents are stored. The failure MUST name its path, or its position when no path can be read.

Evidence: src/scip.rs `ImportLimits` · tests/semantic.rs::the_document_cap_is_8_mib_and_an_oversized_document_fails_by_path; tests/semantic.rs::the_occurrence_cap_is_16384_before_deduplication; tests/semantic.rs::the_symbol_cap_is_1024_bytes

#### Scenario: An oversized document is named
- **WHEN** an artifact holds one document larger than the document limit
- **THEN** the report counts it as failed with code `document_too_large` and its path, and the other documents are stored

### Requirement: The import reads a private copy and cleans up after itself
The import SHALL copy both inputs into a run directory under the store's `import-scratch` directory and read only that copy, so a later change to the caller's file cannot alter what is stored. It SHALL remove the run directory when it ends and MUST NOT modify or remove the caller's files.

Evidence: src/scip.rs `freeze`, `ScratchDir` · tests/semantic.rs::both_parsing_passes_read_the_frozen_copy_not_the_caller_pathname; tests/semantic.rs::only_positively_owned_scratch_is_removed

#### Scenario: Nothing is left behind after a refusal
- **WHEN** an import stops with `scratch_full`
- **THEN** no run directory remains under the store's `import-scratch` directory

#### Scenario: Leftovers are removed only when they are ours
- **GIVEN** a run directory left by a crashed import and an unrelated directory in the same area
- **WHEN** the next import runs
- **THEN** only the directory carrying this workspace's owner marker is removed

### Requirement: Positions are UTF-8 byte offsets checked against the source
The import SHALL accept only documents whose positions are UTF-8 code-unit offsets from the line start, and SHALL check every occurrence range against the indexed bytes of its file. A document that fails either check is failed by name and its earlier facts are kept.

Evidence: src/scip.rs `check_document`, `convert_document` · tests/semantic.rs::a_non_utf8_position_encoding_is_unsupported_encoding; tests/semantic.rs::a_malformed_range_fails_its_document_by_name_and_keeps_the_scope

#### Scenario: A UTF-16 document is refused by name
- **WHEN** a document declares UTF-16 positions or no encoding
- **THEN** the report lists that path as failed with `unsupported_encoding`

#### Scenario: A range outside the file
- **WHEN** an occurrence's range runs past the end of its file, splits a character or is empty
- **THEN** the report lists that path as failed with `invalid_range` and `references` still serves the file's earlier facts

### Requirement: The newer range field wins
When an occurrence carries both the newer typed range and the older range field, the import SHALL use the typed range.

Evidence: src/scip.rs `occurrence_range` · tests/semantic.rs::typed_ranges_win_over_deprecated_ranges_when_both_are_present

#### Scenario: Both range fields disagree
- **WHEN** an occurrence's typed range and older range name different spans
- **THEN** `references` reports the occurrence at the typed range's position

### Requirement: A damaged SCIP file is refused as incomplete
When the SCIP file is truncated or structurally malformed, the import SHALL stop with `producer_incomplete` rather than count the damage as one failed document. Well-formed fields the importer does not use SHALL be skipped without being loaded into memory.

Evidence: src/scip.rs `for_each_document`, `skip_field` · tests/semantic.rs::a_truncated_bounded_document_is_producer_incomplete; tests/semantic.rs::well_formed_unknown_fields_are_still_skipped_at_every_nesting_level

#### Scenario: A truncated file is not a partial success
- **WHEN** an artifact cut off in the middle of a document is imported
- **THEN** the import fails with `producer_incomplete`

### Requirement: Compiler facts are published one source file at a time
A scope is one producer's facts for one source file. The import SHALL publish each scope in its own transaction, replacing only that producer's earlier facts for that file. A failed document MUST leave its scope as it was, and an interrupted import leaves whole scopes and a snapshot recorded as `partial`.

Evidence: src/graph/compiler.rs `Engine::publish_scope` · tests/semantic.rs::interruptions_commit_whole_scopes_only_and_leave_a_named_partial_snapshot

#### Scenario: A cancelled import can be resumed
- **GIVEN** an import cancelled after one document was committed
- **WHEN** the same artifact and manifest are imported again
- **THEN** the report has `complete: true` and `references` returns each reference once

### Requirement: Each producer has one selected snapshot
For each producer the store SHALL keep one selected snapshot, identified by the artifact digest, manifest digest, source revision and producer configuration, and SHALL serve only facts published under it. Facts of a replaced snapshot MUST NOT be mixed into answers.

Evidence: src/graph/compiler.rs `Engine::select_snapshot` · tests/semantic.rs::a_second_artifact_at_the_same_revision_never_mixes_with_the_old_one

#### Scenario: A second artifact does not mix with the first
- **GIVEN** an imported artifact for a producer
- **WHEN** a different artifact for the same producer and source revision is imported
- **THEN** `references` returns only what the second artifact recorded

### Requirement: Producers do not disturb each other
An import for one producer MUST NOT add, change or remove another producer's compiler facts or its selected snapshot.

Evidence: src/graph/compiler.rs `Engine::publish_scope` · tests/semantic.rs::producer_b_is_untouched_by_producer_a_replacement

#### Scenario: Producer A is re-imported
- **GIVEN** facts imported for producers A and B
- **WHEN** producer A imports a new artifact
- **THEN** `references` for a symbol of producer B answers exactly as before

### Requirement: The import report separates consumption from coverage
The report's `complete` field SHALL mean only that every document was read and stored without failure or interruption. Its `coverage` field SHALL be `complete` only when no stored reference lacks a single known definition and no listed source has unknown coverage; otherwise it is `partial`.

Evidence: src/scip.rs `coverage_word`, `count_unresolved` · tests/semantic.rs::non_rs_inputs_leave_import_coverage_unchanged; tests/semantic.rs::a_failed_document_never_establishes_resolution

#### Scenario: Unresolved references keep coverage partial
- **WHEN** an artifact whose references include a symbol defined outside the listed inputs is imported
- **THEN** the report has `complete: true` and `coverage: "partial"`

### Requirement: A listed file with no document follows the producer's profile
For the producer named `rust-analyzer`, a listed `.rs` file that has no document SHALL be recorded as accepted-empty, and a listed file of another type as outside the producer's scope without lowering coverage. For any other producer such a file SHALL be counted as unknown. A failed document MUST NOT be counted as accepted-empty.

Evidence: src/scip.rs `absent_policy` · tests/semantic.rs::accepted_empty_absent_rs_paths_and_non_rs_paths_follow_the_producer_profile

#### Scenario: A Rust file without occurrences
- **WHEN** a `rust-analyzer` manifest lists a `.rs` file and a Markdown file that the SCIP file has no documents for
- **THEN** the report counts the `.rs` file under `accepted_empty` and the Markdown file under `outside_scope`

### Requirement: Facts for removed sources are retired only by a finished import
The import SHALL remove a producer's facts for a source file that is no longer listed only when the whole manifest and artifact were consumed and no document failed. A cancelled, interrupted or partly failed import MUST retire nothing. The number retired is reported as `retired`.

Evidence: src/graph/compiler.rs `Engine::finalize_import` · tests/semantic.rs::only_a_completed_manifest_retires_scopes_of_sources_it_proves_absent; tests/semantic.rs::no_scope_retirement_while_any_document_failed

#### Scenario: A failed document blocks retirement
- **GIVEN** stored facts for a file the new manifest no longer lists
- **WHEN** the new import finishes with one failed document
- **THEN** the report has `retired: 0`

### Requirement: Any source change makes compiler facts stale until re-imported
Every fact of a producer's selected snapshot SHALL become unavailable once the store's source revision differs from the snapshot's, even when the edited file holds neither the definition nor a reference. A fresh import restores answers. Saving feedback or memory MUST NOT make facts stale.

Evidence: src/graph/references.rs `Engine::references_in` · tests/semantic.rs::a_source_edit_makes_every_compiler_fact_stale_and_a_reimport_restores_them

#### Scenario: An unrelated edit turns the answer stale
- **GIVEN** a complete import and a symbol with four references
- **WHEN** an unrelated indexed file is edited and the caller asks for that symbol's references
- **THEN** the answer succeeds with no reference lines and a header ending `coverage:stale`

#### Scenario: A new import restores the answer
- **WHEN** a SCIP file produced for the edited sources is imported
- **THEN** the same request lists the references again with `coverage:complete`

### Requirement: Declared bundles and compiler facts are kept apart
A SCIP import MUST NOT read or change declared graph bundles, and `graph` MUST NOT present compiler facts. Each keeps its own freshness rule: a declared edge survives an edit to a third file, while compiler facts do not.

Evidence: src/graph/edges.rs `Engine::graph`; src/graph/compiler.rs · tests/semantic.rs::manual_graph_bundles_keep_their_own_rules_beside_compiler_facts

#### Scenario: A third-file edit affects only compiler facts
- **GIVEN** a declared edge and imported compiler facts over the same files
- **WHEN** an unrelated file is edited
- **THEN** `graph` still returns the declared edge with `stale_edges` 0 while `references` answers `coverage:stale`

### Requirement: Import staged SCIP files through the MCP index tool
The MCP `index` tool SHALL accept `scip: {index_file, snapshot_file}` and then import those two files, which must be regular files directly inside the store's `imports` directory, instead of refreshing sources. It returns the same report as the CLI and MUST only read the staged files.

Evidence: src/mcp/tools.rs `index_scip` · tests/mcp.rs::index_scip_validates_names_and_entries_and_leaves_the_caller_files_alone; tests/mcp.rs::one_session_imports_references_and_recovers_after_an_edit

#### Scenario: A name with a path in it is refused
- **WHEN** a staged name is not 1 to 128 ASCII letters, digits, `.`, `_` or `-`, for example `../x` or `a/b`
- **THEN** the call returns the error `invalid_argument` before any file is opened

#### Scenario: A staged symlink is refused
- **WHEN** `scip.index_file` names a symbolic link, a pipe, a directory or a missing entry inside `imports`, or the `imports` directory does not exist
- **THEN** the call returns the error `artifact_unavailable` and nothing under `imports` is changed

#### Scenario: An agent re-imports after an edit in one session
- **WHEN** a client edits a source, calls `index`, stages a new SCIP file and manifest and calls `index` with `scip`
- **THEN** `references` in the same session answers from the new import

### Requirement: The file that was checked is the file that is imported
The MCP import SHALL open each staged entry without following links and import that open file, so an entry replaced by a symbolic link after the check MUST NOT be what gets imported.

Evidence: src/mcp/tools.rs `open_staged_pair` · tests/mcp.rs::a_staged_entry_swapped_to_a_symlink_after_validation_is_not_what_gets_imported

#### Scenario: An entry is swapped during the import
- **WHEN** a staged file is replaced by a symbolic link to other content after the server validated it
- **THEN** the stored facts come from the file that was validated

### Requirement: A partial MCP import is a report, not an error
When an import through `index` stores some documents and fails or is cancelled on others, the tool SHALL return the report with `complete: false` and the committed counts. A refusal before anything is stored SHALL keep its own error code.

Evidence: src/mcp/tools.rs `index_scip` · tests/mcp.rs::index_scip_reports_a_controlled_partial_with_committed_counts

#### Scenario: One of two documents fails
- **WHEN** a staged SCIP file has one valid document and one whose range runs past its source
- **THEN** the tool returns a report with `complete: false`, one failed document and the other committed

### Requirement: An MCP import report is capped in size
The `index` tool SHALL refuse to return an import report whose serialized result exceeds 256 KiB, answering `budget_too_small` instead.

Evidence: src/mcp/tools.rs `index_scip` · no test found

#### Scenario: A report too large to return
- **WHEN** the serialized import report is larger than 256 KiB
- **THEN** the call returns the error `budget_too_small`

### Requirement: Ask for the references to one symbol
`foundry references` and the MCP `references` tool SHALL list where an imported symbol is referenced: a header line, then one line per reference, `<handle> L<line> in <kind> <qualified name>`, ordered by path, start and end. A handle is Foundry's citation for a span of an indexed file. A reference MUST NOT be relabelled as a call.

Evidence: src/graph/references.rs `Engine::references` · tests/semantic.rs::real_artifact_returns_both_a_uses_and_the_pointer_and_excludes_b

#### Scenario: Same-named functions stay apart
- **GIVEN** two modules that each define a function named `parse_record`
- **WHEN** the caller asks for the references of the one in `src/a.rs`
- **THEN** the answer lists its uses, including a use as a function pointer, and none of the other module's uses

#### Scenario: Each line cites the enclosing unit
- **WHEN** a reference sits on line 12 inside function `load`
- **THEN** its line shows the handle of `load`, `L12` and `in fn` followed by the function's qualified name

### Requirement: Three ways to name the symbol
The caller SHALL name the symbol in exactly one way: `symbol_id` (the first 16 lowercase hex characters of its stored id), a `handle` with a `byte_offset` inside it, or a `handle` alone that covers one definition.

Evidence: src/graph/references.rs `ReferencesSeed`; src/cli.rs `Command::References` · tests/semantic.rs::the_cli_imports_the_real_artifact_and_prints_budgeted_references; tests/mcp.rs::references_answers_by_symbol_and_by_handle_and_pages_exactly

#### Scenario: Three seed forms give the same references
- **GIVEN** an imported symbol with three references
- **WHEN** the caller asks by `--symbol-id`, by `--handle` with `--byte-offset` on one use, and by `--handle` of the definition alone
- **THEN** each answer lists the same three reference lines

#### Scenario: The CLI reports its token count
- **WHEN** `foundry references` prints an answer
- **THEN** standard error carries a JSON line whose `stdout_tokens` equals the token count of the printed text

### Requirement: Malformed references requests are refused before any store work
A references request with no seed, more than one seed form, a malformed or out-of-range field, a null or an unknown field SHALL be refused with `invalid_argument`. On the MCP server this check MUST come before the request waits for or uses the store.

Evidence: src/graph/references.rs `ReferencesRequest::validate` · tests/semantic.rs::references_request_validation_is_pure_syntax_and_bounds; tests/mcp.rs::a_malformed_references_field_is_refused_before_engine_admission_even_while_busy

#### Scenario: A malformed symbol id
- **WHEN** `symbol_id` is not exactly 16 lowercase hex characters, for example `ABCDEF0123456789`
- **THEN** the answer is the error `invalid_argument`

#### Scenario: Out-of-range numbers
- **WHEN** `limit` is outside 1 to 256 (default 64) or `tokens` is outside 1 to 32768 (default 1024)
- **THEN** the answer is the error `invalid_argument`

#### Scenario: A malformed cursor
- **WHEN** `after` is not of the form `<path>#<start>-<end>` with start less than end
- **THEN** the answer is the error `invalid_argument`

#### Scenario: Refused while busy
- **WHEN** a malformed request arrives while another request occupies the MCP server
- **THEN** it is answered `invalid_argument`, not a busy error

### Requirement: A seed that cannot name one symbol is refused by name
A seed that does not identify one symbol SHALL be refused by name: `symbol_not_found` when nothing matches, `ambiguous_symbol` with at most eight candidates when several do. For a byte offset, the narrowest occurrence containing it SHALL win.

Evidence: src/graph/references.rs `resolve_position` · tests/semantic.rs::a_16_hex_prefix_shared_by_stored_ids_is_ambiguous_with_at_most_eight_candidates; tests/semantic.rs::several_symbols_at_one_position_are_ambiguous_and_the_innermost_range_wins

#### Scenario: A shared id prefix
- **WHEN** the 16-character `symbol_id` matches more than one stored symbol
- **THEN** the answer is the error `ambiguous_symbol` listing at most eight candidate ids

#### Scenario: The innermost occurrence wins
- **GIVEN** an identifier that lies inside a larger occurrence such as a whole-file module definition
- **WHEN** the caller seeds with a byte offset on the identifier
- **THEN** the references of the identifier's symbol are returned

#### Scenario: Two symbols at exactly the same span
- **WHEN** two different symbols share the narrowest range at the offset
- **THEN** the answer is the error `ambiguous_symbol`

### Requirement: A handle that names no compiler definition is refused
A `handle` given alone SHALL be accepted only when it covers exactly one definition that a current import records. Otherwise the request SHALL fail with `invalid_argument` naming `no_compiler_definition`.

Evidence: src/graph/references.rs `resolve_handle` · tests/semantic.rs::the_cli_imports_the_real_artifact_and_prints_budgeted_references; tests/semantic.rs::exact_doors_equal_references_and_references_handle_reads_the_same_symbol

#### Scenario: A whole-file handle is not a definition
- **WHEN** the caller runs `foundry references --handle` with a handle that spans a whole file instead of one definition
- **THEN** the command exits 2 with `invalid_argument` naming `no_compiler_definition`

### Requirement: A handle seed is checked in a fixed order
A handle seed SHALL be checked before use, in this order: another workspace's handle is `wrong_workspace`; a file that is not indexed is `not_found`; a file changed since the handle was issued is `stale_handle`; a range or byte offset outside the file or the handle is `invalid_range`.

Evidence: src/graph/references.rs `seed_view`, `Engine::references_in` · tests/semantic.rs::without_a_graph_or_with_invalid_seeds_references_names_each_case

#### Scenario: A handle from an edited file is stale
- **WHEN** the caller seeds with a handle whose content hash no longer matches the indexed file
- **THEN** the answer is the error `stale_handle`

#### Scenario: An offset outside the handle
- **WHEN** `byte_offset` lies at or beyond the end of the handle's range
- **THEN** the answer is the error `invalid_range`

### Requirement: Symbol ids keep same-named symbols apart
A symbol id SHALL be derived from the producer name and the compiler's own symbol name, and for a symbol local to one file also from that file's path. Two local symbols with the same spelling in different files MUST have different ids; symbols are never merged because their names match.

Evidence: src/graph/compiler.rs `symbol_id` · tests/semantic.rs::local_symbols_with_the_same_spelling_in_different_files_have_different_wire_ids

#### Scenario: Two files' local variables stay separate
- **GIVEN** two files that each define a local symbol spelled the same way
- **WHEN** the caller asks for the references of one of them by symbol id
- **THEN** only references from that symbol's own file are listed

### Requirement: Every references answer states its coverage
The header of every references answer SHALL end with `coverage:` and one of `complete`, `partial`, `stale` or `unavailable`. `stale` (the source changed after the import) and `unavailable` (nothing is imported) SHALL be successful answers with no reference lines, not errors.

Evidence: src/graph/references.rs `Coverage`; src/response.rs `ReferencesHeader` · tests/semantic.rs::without_a_graph_or_with_invalid_seeds_references_names_each_case

#### Scenario: No import yet
- **WHEN** the caller asks for references before any SCIP file was imported
- **THEN** the answer succeeds with no reference lines and a header containing `examined:0` and ending `coverage:unavailable`

#### Scenario: A finished, current import with one definition
- **WHEN** the import completed, no source changed since, and the symbol has exactly one definition
- **THEN** the header ends `coverage:complete`, meaning complete for the imported input within the examined window

### Requirement: Partial coverage is never reported as complete
The header SHALL say `coverage:partial` when the import is unfinished or had failures, when the symbol's definition is missing, external or ambiguous, or when a work limit was reached. The header also carries `examined:<n>`, and `unresolved:<n>`, `stale:<n>` and `omitted:<n>` when those counts are positive.

Evidence: src/graph/references.rs `Engine::references_in`, `TargetResolution` · tests/semantic.rs::interruptions_commit_whole_scopes_only_and_leave_a_named_partial_snapshot

#### Scenario: An interrupted import answers partially
- **GIVEN** an import that was cancelled after storing some documents
- **WHEN** the caller asks for references of a symbol it stored
- **THEN** the header ends `coverage:partial`

### Requirement: References work is bounded and never certifies what it did not finish
One request SHALL examine at most 256 stored records, read at most 64 source files including the seed's own, and name at most 8 definition candidates. When a limit stops the search early the header MUST show `candidates:full` and `coverage:partial`, never completeness or absence.

Evidence: src/graph/references.rs `target_window` · tests/semantic.rs::an_unfinished_scan_never_certifies_a_winner_or_an_absence; tests/semantic.rs::a_unique_target_at_the_budget_edge_is_never_complete_and_empty

#### Scenario: An exhausted search is partial
- **WHEN** resolving the seed uses the whole examination allowance before the symbol is known
- **THEN** the header shows `candidates:full` and `coverage:partial`, and no not-found error is given

### Requirement: A remaining reference is always reachable
Whenever a reference remains after the seed is resolved, the answer SHALL deliver at least one reference and a cursor to continue, however much of the work allowance the seed and the definition lookup used.

Evidence: src/graph/references.rs `SEED_SCAN_LIMIT`, `DEFINITION_SCAN_LIMIT` · tests/semantic.rs::whenever_a_reference_remains_after_the_seed_a_reference_and_a_cursor_are_delivered

#### Scenario: A deep seed still makes progress
- **GIVEN** a seed whose resolution uses nearly all of the examination allowance
- **WHEN** the symbol has references
- **THEN** the answer contains a reference line and a `next: after=` line

### Requirement: References page without loss
When more references exist than `limit` or the token budget allows, the answer SHALL end with `next: after=<path>#<start>-<end>`, and repeating the request with that value as `after` SHALL continue strictly after it, so paging to the end delivers every reference exactly once.

Evidence: src/response.rs `pack_references` · tests/semantic.rs::next_after_continues_exactly_within_every_token_budget; tests/semantic.rs::three_hundred_same_start_references_paginate_one_by_one_losslessly

#### Scenario: A small budget pages through every reference
- **GIVEN** a symbol with three references
- **WHEN** the caller asks with `--tokens 100` and follows each `next: after=` value
- **THEN** the pages together list the three references once each and the last page has no `next:` line

#### Scenario: A cursor past the last reference
- **WHEN** `after` names a position beyond every reference
- **THEN** the answer is an empty page with no `next:` line

### Requirement: A budget too small for one reference is refused
When references exist but not even the first line fits the token budget, the answer SHALL be `budget_too_small` with a budget that would fit, not an empty page. A refusal made before the store is read SHALL advertise the largest budget.

Evidence: src/response.rs `pack_references`, `references_refusal_floor` · tests/mcp.rs::a_zero_allowance_references_refusal_advertises_the_conservative_floor; tests/semantic.rs::the_references_refusal_floor_covers_a_maximum_length_path

#### Scenario: One token is not enough
- **WHEN** the caller asks for a symbol's references with `tokens` set to 1
- **THEN** the answer is the error `budget_too_small` naming a sufficient budget

### Requirement: References are re-checked against current source when read
Every reference and definition SHALL be verified against the indexed bytes of its file in the read that produces the answer. A record whose file is gone or changed MUST be dropped and counted in `stale:`; a damaged stored record SHALL fail with `graph_invalid`.

Evidence: src/graph/references.rs `verified_file` · tests/semantic.rs::a_definition_whose_source_is_gone_or_rehashed_is_a_stale_drop_not_a_panic; tests/semantic.rs::corrupted_compiler_rows_and_definition_chunks_are_named_never_panics

#### Scenario: A corrupted record is named
- **WHEN** a stored compiler record has been damaged and the caller asks for references that read it
- **THEN** the answer is the error `graph_invalid`

### Requirement: References do not depend on the search index
The `references` tool SHALL keep answering while the search index is reported as needing repair.

Evidence: src/mcp/tools.rs `references` · tests/mcp.rs::references_answers_while_the_lexical_index_is_repair_required

#### Scenario: Search needs repair
- **GIVEN** a store whose status reports `repair_required` for search
- **WHEN** a client calls `references` with a valid symbol id
- **THEN** the reference lines are returned

### Requirement: Describe HTTP boundaries in an indexed configuration file
A boundary relationship links code serving an HTTP route to code calling it. Its files are named in an indexed JSON configuration: `services`, each with `id`, `providers` (files declaring routes) and `origins` (base URLs), and `consumers` (files making calls). An invalid configuration SHALL be refused with `invalid_argument`.

Evidence: src/boundary.rs `Config::validate` · src/boundary/maintenance.rs::bounded_turns_reuse_unchanged_files_and_resume_after_config_failure; limits: no test found

#### Scenario: A broken configuration is refused
- **WHEN** the indexed configuration file is not JSON of this shape or has an unknown field
- **THEN** `foundry boundary index --config boundary.json` fails with `invalid_argument` and publishes nothing

#### Scenario: Configuration limits
- **WHEN** the configuration is larger than 64 KiB, has a version other than 1, no service or more than 16, more than 64 distinct files, a file that does not end in `.py`, a provider listed under two services, or a repeated service id or origin
- **THEN** the command fails with `invalid_argument`

#### Scenario: An origin with a path
- **WHEN** an origin is not a plain `http` or `https` origin, for example one with a path, query or credentials
- **THEN** the command fails with `invalid_argument`

#### Scenario: A configuration that is not indexed
- **WHEN** `--config` names a path that is not an indexed file
- **THEN** the command fails with `not_found`

### Requirement: Publish boundary facts from indexed Python without running it
`foundry boundary index --config PATH` SHALL parse the configured files as indexed and store, per file, the routes it serves and the HTTP calls it makes, with the byte span of each, and print counts of what it parsed, reused and removed. It MUST NOT import or run workspace Python.

Evidence: src/boundary.rs `Engine::index_boundaries` · tests/boundary.rs::publishes_both_spans_reuses_and_recovers_after_restart; docs/validation.md "Boundary scope acceptance (005 T005) — 2026-11-10"

#### Scenario: A first publication stores both ends
- **WHEN** a configuration with one provider route and two consumer calls is published and its relations are read
- **THEN** each relation cites the provider's route span and the consumer's call span with their file hashes

#### Scenario: Facts survive a restart
- **WHEN** the store is closed and opened again after a publication
- **THEN** `boundary relations` returns the same resolutions without republishing

### Requirement: Unchanged files are reused and publication can be limited to named files
A file whose bytes, configuration and dependencies are unchanged since its last publication SHALL be counted as `reused` and not parsed again. `--path` (at most 64) SHALL limit publication to those files; a path outside the configuration is `invalid_argument`.

Evidence: src/boundary.rs `Engine::index_boundaries` · tests/boundary.rs::publishes_both_spans_reuses_and_recovers_after_restart; tests/boundary.rs::changed_unpublished_provider_cannot_prove_uniqueness_and_incremental_replaces

#### Scenario: A second publication reuses everything
- **GIVEN** a configuration with four files published once
- **WHEN** `boundary index` runs again with no source change
- **THEN** the report shows `parsed: 0` and `reused: 4`

#### Scenario: One named file is republished
- **WHEN** one provider is edited and `boundary index --path` names only that file
- **THEN** the report shows `parsed: 1`

### Requirement: Boundary publication is all-or-nothing
A boundary publication SHALL commit all of its changes in one transaction. When it is cancelled, fails before commit or the process dies, the store MUST hold either the complete earlier facts or the complete new ones.

Evidence: src/boundary.rs `Engine::index_boundaries` · tests/boundary.rs::cancellation_and_commit_failure_preserve_prior_postings; tests/boundary.rs::process_death_leaves_publication_wholly_old_or_new

#### Scenario: A cancelled publication changes nothing
- **GIVEN** a published configuration and an edited consumer
- **WHEN** a publication is cancelled before it commits
- **THEN** the earlier facts are intact and the edited consumer is listed in `incomplete_paths`

### Requirement: A source changed during publication is a conflict
When the configuration, a selected file, a file it depends on, or the stored facts change between parsing and commit, the publication SHALL fail with `conflict` and store nothing.

Evidence: src/boundary.rs `Engine::index_boundaries` · tests/boundary.rs::publication_rejects_changed_dependencies_after_extraction

#### Scenario: A file edited during publication
- **WHEN** a consumer file is replaced after it was parsed and before the publication commits
- **THEN** the publication fails with `conflict` and that file is reported as incomplete on the next read

### Requirement: Read boundary relationships for chosen files
`foundry boundary relations --config PATH --path FILE` (1 to 8 paths) SHALL print one JSON report of the HTTP calls connected to those files, labelled `evidence_class: "syntactic"`, giving each call, its matching providers and a `resolution`, plus `incomplete_paths`, `examined` and `truncated`.

Evidence: src/boundary.rs `Engine::boundary_relations`, `Relations` · tests/boundary.rs::cli_publication_traversal_and_budget_are_real_boundaries

#### Scenario: A provider seed finds its consumers
- **WHEN** the caller reads the relations of a provider file
- **THEN** the report lists the configured consumers that call its routes, with `scope` equal to `configured_static_python_http_only`

#### Scenario: Too many seed paths
- **WHEN** no `--path` or more than eight are given
- **THEN** the command fails with `invalid_argument`

### Requirement: The boundary report fits the token budget
The report SHALL fit `--tokens` (default 4096): relations are dropped from the end and `truncated` is set until it fits. A budget too small for a report with no relations SHALL be refused with `budget_too_small` naming the minimum.

Evidence: src/response.rs `pack_boundaries` · tests/boundary.rs::cli_publication_traversal_and_budget_are_real_boundaries; the refusal: no test found

#### Scenario: The report respects the budget
- **WHEN** the caller runs `boundary relations` with `--tokens 1300`
- **THEN** the printed JSON is at most 1300 tokens

### Requirement: A boundary read does bounded work
One read SHALL examine at most 512 index entries and return at most 64 relations, each with at most 16 providers. When a cap cuts the answer short the report MUST set `truncated`, and `examined` reports the entries read.

Evidence: src/boundary.rs `Engine::boundary_relations_in` · tests/boundary.rs::capped_provider_extraction_never_certifies_a_unique_match (`examined` stays within 512); other caps: no test found

#### Scenario: More consumers than the cap
- **WHEN** more than 64 calls are connected to the chosen files
- **THEN** the report lists 64 relations and has `truncated: true`

### Requirement: Each boundary relation says how it was resolved
Each relation SHALL carry exactly one `resolution`: `exact_key`, `route_template`, `ambiguous`, `unresolved`, `unsupported` or `incomplete`. A match is agreement of service, HTTP method and path as written in source and MUST NOT be presented as proof that the call happens at run time.

Evidence: src/boundary.rs `Engine::boundary_relations_in` · tests/boundary.rs::changed_unpublished_provider_cannot_prove_uniqueness_and_incremental_replaces

#### Scenario: One literal match
- **WHEN** exactly one provider declares the same service, method and literal path as the call
- **THEN** the relation has `resolution: "exact_key"` and lists that provider

#### Scenario: Two providers of one route are ambiguous
- **WHEN** two provider files of one service both declare the called route
- **THEN** the relation has `resolution: "ambiguous"` and lists both

#### Scenario: No provider declares the route
- **WHEN** every provider file of the service is published and complete and none matches the call
- **THEN** the relation has `resolution: "unresolved"`

#### Scenario: A call to an origin the configuration does not list
- **WHEN** a consumer calls a URL whose origin belongs to no configured service
- **THEN** the relation has `resolution: "unsupported"` and no providers

### Requirement: Parameterised routes match by their declared pattern
A provider path with parameters SHALL match a literal call path only when every segment fits its declared type (`str`, `int`, `float`, `uuid`, or a final `path`). One such match is `route_template`; overlapping routes are `ambiguous`, and declaration order MUST NOT decide.

Evidence: src/boundary.rs `matches_route` · tests/boundary.rs::template_routes_discover_literal_consumers_from_either_end_without_hiding_overlap; tests/boundary.rs::builtin_converters_match_only_their_declared_path_language

#### Scenario: A literal call fits a template
- **WHEN** a provider declares `/v2/items/{item_id}` and a consumer calls `/v2/items/42`
- **THEN** the relation has `resolution: "route_template"`

#### Scenario: A literal route overlaps a template
- **WHEN** one provider declares both `/v2/items/{item_id}` and `/v2/items/special` and a consumer calls `/v2/items/special`
- **THEN** the relation has `resolution: "ambiguous"`

### Requirement: An unfinished view of a service never certifies a match
When a provider file of a service changed since publication, was never published, exceeded the analysis limits or holds a construct the analysis cannot follow, every call to that service SHALL be `incomplete` and the file listed in `incomplete_paths`, never a certain match or absence.

Evidence: src/boundary.rs `extract` · tests/boundary.rs::capped_provider_extraction_never_certifies_a_unique_match; tests/boundary.rs::unsafe_bindings_and_scanner_limits_do_not_become_unique_matches

#### Scenario: An edited provider downgrades the match
- **GIVEN** a published configuration whose relations are `exact_key`
- **WHEN** another provider file of the same service is edited and relations are read before republishing
- **THEN** every relation for that service has `resolution: "incomplete"`

#### Scenario: A provider over the per-file limit
- **WHEN** a provider file declares more than 128 routes
- **THEN** its publication counts it as incomplete and calls to that service resolve as `incomplete`

#### Scenario: A reassigned route decorator
- **WHEN** a provider file reassigns the object its routes are declared on
- **THEN** calls to that service resolve as `incomplete`

### Requirement: Boundary facts are checked against current source on every read
`boundary relations` SHALL use a file's stored facts only while the file, the configuration and every file the facts depend on still have the hashes recorded at publication. Facts of a deleted or edited file, or published under an older configuration, MUST disappear from answers without waiting for a new publication.

Evidence: src/boundary.rs `Engine::boundary_relations_in` · tests/boundary.rs::source_and_configuration_changes_suppress_stale_links_without_republication

#### Scenario: A deleted consumer's call disappears
- **GIVEN** two published consumers of one route
- **WHEN** one consumer file is deleted from the index and relations are read
- **THEN** only the remaining consumer's relation is returned

#### Scenario: An edited configuration invalidates old facts
- **WHEN** the configuration file is edited and relations are read before republishing
- **THEN** no relation published under the old configuration is returned

### Requirement: Only real literal calls are recognised
The analysis SHALL treat as a call only a direct call on an imported `requests` or `httpx` module with a literal URL. The same text inside a string or log message MUST NOT produce a relation, and a URL built at run time or a client name that was shadowed or reassigned SHALL be reported `unsupported`.

Evidence: src/boundary.rs `extract` · tests/boundary.rs::syntax_distinguishes_calls_from_logs_dynamic_urls_shadowing_and_template_routes

#### Scenario: A URL in a log string is not a call
- **GIVEN** a consumer that prints a string containing a client call, calls with a variable URL, and makes one literal call
- **WHEN** the file is published and its relations are read
- **THEN** the string produces no relation, the variable call is `unsupported` and the literal call is `exact_key`

### Requirement: Only statically declared routes are recognised
The analysis SHALL recognise FastAPI routes declared with literal paths, including routers mounted with a literal prefix and nested in order, and SHALL cite the declarations a route's full path was built from. Anything dynamic MUST leave the provider incomplete.

Evidence: src/boundary.rs `extract` · tests/boundary.rs::static_router_mounts_cite_prefixes_and_refuse_dynamic_or_early_registration; tests/boundary.rs::nested_router_prefixes_require_ordered_complete_registration_chains

#### Scenario: A mounted router cites its prefix
- **WHEN** a FastAPI router is included with a literal prefix and a consumer calls the prefixed path
- **THEN** the matching provider lists the router declaration and its mount among its dependencies

#### Scenario: A computed prefix is not followed
- **WHEN** the prefix is a variable, or the router is registered before its routes are declared
- **THEN** the provider file is listed in `incomplete_paths`

### Requirement: Router imports are followed only inside the configured service
A router imported from another file SHALL be followed only when the import resolves, without ambiguity, to a file configured as a provider of the same service. When that file changes, the route MUST NOT be served until the service is republished.

Evidence: src/boundary/imports.rs `collect` · tests/boundary.rs::cross_file_router_imports_invalidate_and_publish_the_dependent_service; tests/boundary.rs::relative_router_imports_require_a_configured_unambiguous_package_path

#### Scenario: A router imported from another provider file
- **WHEN** the imported router's file is edited
- **THEN** relations through it become `incomplete` until the service is republished

#### Scenario: A relative import with no configured target
- **WHEN** a relative import cannot be resolved to exactly one configured provider file
- **THEN** the importing provider is listed in `incomplete_paths`

### Requirement: Named re-exports are followed hop by hop
A router re-exported by name through other configured provider files SHALL be followed, and every file on the chain cited as a dependency. A re-export through a file the configuration does not list MUST leave the provider incomplete.

Evidence: src/boundary/imports.rs `collect` · tests/boundary.rs::named_router_reexports_retain_every_hop_and_invalidate_after_restart; tests/boundary.rs::package_router_definitions_do_not_follow_unconfigured_reexports

#### Scenario: A re-export through an unconfigured package file
- **WHEN** a router reaches the application through a package file that is not a configured provider
- **THEN** the provider is listed in `incomplete_paths` and no unique match is reported

#### Scenario: A file in the middle of the chain is edited
- **WHEN** a configured file that only re-exports the router is edited, even after a restart
- **THEN** relations through that router become `incomplete` until republished

### Requirement: Flask blueprints registered with literal prefixes are recognised
A Flask blueprint registered directly on the application SHALL contribute its routes under the prefix given at registration, which overrides the blueprint's own, for each listed HTTP method. A prefix or method list computed at run time, a later registration call the analysis cannot read, or a custom converter MUST leave the provider incomplete.

Evidence: src/boundary/flask.rs `prefix`, `route` · tests/boundary.rs::flask_blueprint_prefix_override_methods_and_source_freshness

#### Scenario: The registration prefix overrides the blueprint's
- **WHEN** a blueprint declared with prefix `/old` is registered with prefix `/v1` and a consumer calls `/v1/items`
- **THEN** the relation is `exact_key` and the provider cites the blueprint, its registration and the application declaration

### Requirement: Publish boundaries through the MCP index tool behind the task-context flag
When the MCP server is started with `--experimental-task-context`, the `index` tool SHALL accept `boundary: {config, paths?}`, perform the same publication on the primary store and return its report. `boundary` MUST NOT be combined with any argument other than `timeout_ms`. Without the flag a call that supplies it is an error.

Evidence: src/mcp/tools.rs `index` · tests/task_evidence.rs::mcp_composition_is_advertised_only_when_enabled_and_uses_real_result_budget

#### Scenario: Boundary publication is refused without the flag
- **WHEN** a client of a server started without `--experimental-task-context` calls `index` with `{"boundary":{"config":"boundary.json"}}`
- **THEN** the call returns an error

### Requirement: Boundary maintenance by the watcher is opt-in and can be paused
With `--watch` and `--experimental-task-context`, `index` with `boundary: {config, maintain: true}` SHALL publish once and then let the watcher republish one configured file per turn as sources change; `maintain: false` SHALL pause it. Watching alone or a restart MUST NOT enable it.

Evidence: src/boundary/maintenance.rs `Maintenance`; src/watch.rs `boundary_maintenance` · tests/task_evidence.rs::watched_boundary_maintenance_refreshes_one_changed_file_and_pauses_explicitly

#### Scenario: The watcher republishes an edited consumer
- **GIVEN** maintenance enabled for `boundary.json`
- **WHEN** a configured consumer file is edited on disk
- **THEN** `status` shows `watch.boundary.phase` as `waiting` with one more parsed file, and a manual `index {boundary}` then reports `parsed: 0`

#### Scenario: Watching alone does nothing
- **WHEN** a server is started with `--watch` and no `maintain: true` request was made
- **THEN** `status` has no `watch.boundary` entry

#### Scenario: Paused maintenance stays paused
- **WHEN** `maintain: false` is sent and a configured file is then edited
- **THEN** `status` shows `watch.boundary.phase` as `paused` and the edit is published only by a manual `index {boundary}`

#### Scenario: Maintenance needs the watcher
- **WHEN** `maintain` is requested on a server started without `--watch`
- **THEN** the call returns the error `unsupported_mode`

### Requirement: Maintenance failures are reported and do not block indexing
A maintenance turn that fails, for example because the configuration became invalid, SHALL be reported as phase `error` with a fixed message under `status.watch.boundary` and MUST NOT stop source indexing. A later valid configuration SHALL let maintenance resume.

Evidence: src/boundary/maintenance.rs `Maintenance::step`, `Maintenance::status` · src/boundary/maintenance.rs::bounded_turns_reuse_unchanged_files_and_resume_after_config_failure

#### Scenario: A broken configuration, then a fix
- **WHEN** the configuration file is replaced with invalid content and later restored
- **THEN** the phase is `error` after the first change and `waiting` after the second, with unchanged files reused

### Requirement: Task evidence is composed only on explicit request
Task evidence is one context answer that gathers source and these relationships for a saved task. It SHALL be composed only on request: CLI `context --task ID --task-revision REV --compose-evidence`, or MCP `context` with `compose_evidence: true`. Otherwise context answers MUST be unchanged.

Evidence: src/task_evidence.rs `Engine::compose_task_evidence` · tests/task_evidence.rs::ordinary_context_is_unchanged_and_composition_requires_explicit_task

#### Scenario: Ordinary context is unchanged
- **WHEN** the caller asks for context without `compose_evidence`, before and after a composed request
- **THEN** both answers are identical and contain no `task-evidence:` line

#### Scenario: Composition without a task is refused
- **WHEN** `compose_evidence` is requested without a task id and revision
- **THEN** the request fails

### Requirement: Composition options are advertised only with the flag
The MCP `context` tool SHALL list `compose_evidence`, `compact_evidence` and `boundary_config` only on a server started with `--experimental-task-context`; without it a call that supplies them is an error. `boundary_config` or `compact_evidence` without `compose_evidence` SHALL be refused with `invalid_argument`.

Evidence: src/mcp/tools.rs `context` · tests/task_evidence.rs::mcp_composition_is_advertised_only_when_enabled_and_uses_real_result_budget

#### Scenario: Composition is not advertised without the flag
- **WHEN** a client lists the tools of a server started without `--experimental-task-context`
- **THEN** the `context` tool's input schema has no `compose_evidence` property and a call that supplies it returns an error

### Requirement: The task-evidence report never claims completeness
A composed answer SHALL contain one `task-evidence:` line holding a JSON report that states `complete: false`, says for each facet (implementation, consumers, configuration, verification, constraints) what was delivered, omitted or missing, and marks constraints as unverified and tests as not executed.

Evidence: src/task_evidence.rs `Plan::report` · tests/task_evidence.rs::ambiguous_relationships_are_exposed_and_missing_tests_remain_missing

#### Scenario: A facet with no test stays missing
- **GIVEN** a task whose workspace has no test for the changed route
- **WHEN** evidence is composed
- **THEN** the report's verification facet is `missing` and `complete` is false

#### Scenario: A facet squeezed out by the budget
- **WHEN** candidates for a facet were found but no body or address fits the budget
- **THEN** that facet's state is `omitted_budget`, not `missing`

### Requirement: The compact report keeps the same facts
With `compact_evidence` the report SHALL be version 2: it refers to delivered sources by position instead of repeating their handles and compacts facet counts, while source handles, bodies, task constraints, relationship lines and the limited-discovery warnings MUST remain in the answer.

Evidence: src/task_evidence.rs `Plan::report` · tests/task_evidence.rs::compact_accounting_preserves_sources_relationships_and_protected_state

#### Scenario: Compact accounting
- **WHEN** the caller composes with `--compact-evidence`
- **THEN** the report has `v` equal to 2 and `complete` false, and the answer still contains the cited source bodies

### Requirement: A relationship is delivered whole or not at all
Each relationship in a composed answer is one line: `task-relationship:`, `task-reference:`, `task-execution:` or `task-syntax:`. A line SHALL be delivered only when the source body of every span it cites is delivered in full in the same answer; otherwise it MUST be omitted.

Evidence: src/response.rs `pack_task_evidence` · tests/task_evidence.rs::cross_file_mount_proof_is_delivered_whole_or_omitted; tests/task_evidence.rs::composed_mounted_routes_require_declaration_and_mount_bodies

#### Scenario: A mount in another file
- **WHEN** a route's full path depends on a router mount in another file and the budget cannot hold that file's body
- **THEN** the `task-relationship:` line for that route is omitted and no partial citation is delivered

### Requirement: Composed evidence shares one token budget
The whole composed answer, task view, report, sources and relationship lines together, SHALL fit the requested token budget. When the fixed parts alone do not fit, the answer SHALL be `budget_too_small`.

Evidence: src/response.rs `pack_task_evidence` · tests/task_evidence.rs::relationship_proofs_and_their_source_dependencies_share_one_budget_decision; tests/task_evidence.rs::one_allowance_includes_reports_and_partial_delivery_never_claims_coverage

#### Scenario: Delivered counts match the lines
- **WHEN** evidence with execution observations is composed at several token budgets
- **THEN** each answer is within its budget and its number of `task-execution:` lines equals the report's delivered execution count

#### Scenario: One token is not enough
- **WHEN** evidence is composed with a budget of one token
- **THEN** the answer is `budget_too_small` naming the minimum budget

### Requirement: Composed boundary relationships keep their resolution
When `boundary_config` names an indexed configuration, composition SHALL read boundary relations for up to eight files it found and deliver at most eight, each as a `task-relationship:` line with `evidence: "syntactic"`, its resolution and the handles it rests on. Uncertain resolutions MUST be shown as such.

Evidence: src/task_evidence.rs `Engine::compose_evidence_for_entries` · tests/task_evidence.rs::composes_task_and_multiservice_evidence_with_exact_citations_and_no_duplicate_spans

#### Scenario: An ambiguous provider is exposed
- **GIVEN** two providers that declare the route a task's consumer calls
- **WHEN** evidence is composed with the boundary configuration
- **THEN** the report's boundary resolution counts include `ambiguous`

### Requirement: Composed compiler references are labelled as references only
Composition SHALL look up compiler references for up to four definitions it found, eight each. A `task-reference:` line SHALL be written only for a symbol with exactly one definition, with `kind: "references"` and `target: "unique"`, and MUST state `runtime_call: "unverified"` and `test_execution: "not_observed"`.

Evidence: src/task_evidence.rs `Engine::compose_evidence_for_entries` · tests/semantic.rs::task_evidence_delivers_compiler_references_only_with_both_current_spans

#### Scenario: A reference line needs both bodies
- **WHEN** evidence is composed for a task whose query finds a definition with imported references
- **THEN** every `task-reference:` line names the producer, and the definition and reference handles it cites are covered by delivered source bodies

#### Scenario: A reference in call position inside a test
- **WHEN** a reference is the callee of a call inside a function marked as a test
- **THEN** its line also cites the call and the test attribute, and still states `runtime_call: "unverified"`

### Requirement: Composed execution observations state what they do not prove
Composition SHALL include a `task-execution:` line only for an observation that is still fresh and whose caller, target and test lines resolve in current source. The line carries the receipt and MUST state `complete_coverage: false`.

Evidence: src/graph/edges.rs `Engine::execution_evidence_in` · tests/task_evidence.rs::observed_execution_requires_fresh_proof_and_all_delivered_endpoints; tests/task_evidence.rs::snapshot_execution_is_labeled_in_delivery_and_suppressed_by_a_third_source_edit

#### Scenario: An edited test removes the observation
- **GIVEN** composed evidence that includes `task-execution:` lines
- **WHEN** the observing test file is edited and evidence is composed again
- **THEN** the answer has no `task-execution:` line

#### Scenario: The lookup is bounded
- **WHEN** more than 16 observations touch the first 8 files composition found
- **THEN** 16 observations are considered and the report's `discovery.limited` is `true`

### Requirement: An observed line is linked to a requirement only by an explicit source link
When a task requirement has a source link that overlaps the observed target line, the `task-execution:` line SHALL list that requirement's id with `basis: "explicit_source_link_overlap"` and MUST state `satisfied: "not_established"`. A link only to the observing test, or similar wording, MUST NOT create a listing.

Evidence: src/task_evidence.rs `Plan::observed_requirements` · tests/task_evidence.rs::observed_execution_requires_fresh_proof_and_all_delivered_endpoints

#### Scenario: Only the overlapping requirement is listed
- **GIVEN** three requirements linked to the covered line, to a line that was not executed, and to the test file
- **WHEN** evidence is composed
- **THEN** the `covers` observation lists only the first requirement's id, with `satisfied` equal to `not_established`

### Requirement: Syntax-only candidates are marked unresolved
Where no compiler facts cover a definition, composition MAY report callers found by matching call names in indexed syntax. They SHALL be labelled unresolved. Text in strings and uses that are not calls MUST NOT become candidates.

Evidence: src/task_evidence/reference.rs `classify` · tests/task_evidence.rs::composition_discovers_unresolved_calls_and_attributed_tests_without_compiler_data; src/task_evidence/reference.rs::call_candidates_are_bounded_and_exclude_text_and_value_references

#### Scenario: Callers without compiler data
- **WHEN** evidence is composed for a function in a workspace with no SCIP import
- **THEN** the report's syntax section lists call-name candidates with `resolution` equal to `unresolved`

#### Scenario: A candidate's file is edited
- **WHEN** a candidate caller's file is edited or deleted before the answer is read
- **THEN** that candidate is not delivered

### Requirement: Aliased Python imports are cited as candidates
For a Python call made through an explicit `from module import name as alias`, composition SHALL write a `task-syntax:` line stating `evidence: "syntactic"`, `resolution: "unresolved"` and `runtime_call: "unverified"`, citing the definition, the import and the call. It follows the delivery rule for every relationship line.

Evidence: src/task_evidence/reference.rs `ImportAliasCall` · tests/task_evidence.rs::python_alias_discovery_crosses_the_lexical_window_and_delivers_only_a_whole_fresh_proof

#### Scenario: An aliased call is a candidate, not a fact
- **GIVEN** a Python file that imports a function under an alias and calls the alias
- **WHEN** evidence is composed for a task about that function
- **THEN** a `task-syntax:` line cites the import and the call with `resolution` equal to `unresolved`

### Requirement: Composed evidence is validated in one final read
Everything a composed answer delivers SHALL be checked in one final read of the store: a source that changed after it was discovered is left out, and a task whose revision no longer equals the requested `task_revision` makes the request fail with `conflict`. Composition MUST NOT edit the task or call a model.

Evidence: src/task_evidence.rs `Engine::compose_evidence_for_entries` · tests/task_evidence.rs::final_read_revalidates_source_and_task_revision_after_discovery

#### Scenario: A source edited during composition
- **WHEN** a provider file is replaced between discovery and the final read
- **THEN** the answer contains no span of that file and its boundary relations are `incomplete`

#### Scenario: A task edited during composition is a conflict
- **WHEN** the task gains an entry between discovery and the final read
- **THEN** the context request fails with `conflict`
