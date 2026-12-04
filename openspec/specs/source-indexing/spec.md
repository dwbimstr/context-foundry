# source-indexing Specification

## Purpose
Source indexing reads the text files of one project directory (the root) into Foundry's store, the directory that holds Foundry's saved data for that project, and keeps the saved copy in step with the files on disk. It decides which files are admitted or refused, replaces a changed file's saved text in one step, removes a file's saved text only when a walk of the root finished cleanly, and reports exactly what it did. An optional watcher does the same work in the background from filesystem change notices. History and rationale: [001](../../../specs/001-source-state-recovery/spec.md), its [context contract](../../../specs/001-source-state-recovery/contracts/context-v2.md) and [004](../../../specs/004-workspace-freshness-scale/spec.md).

## Requirements

### Requirement: The root is held by identity before anything changes
Before its first change, an index run SHALL open the bound root without following symbolic links and confirm the path still names it. A root or parent directory replaced by a link or another directory MUST fail with `unsafe_source_path` and change nothing.

Evidence: src/ingest.rs `held::open_root` · tests/scan_faults.rs::root_replaced_after_acquisition_is_refused_before_any_mutation, ::root_ancestor_replaced_by_symlink_is_refused_before_any_mutation

#### Scenario: Root replaced by a link to another directory
- **WHEN** the bound root has been replaced by a symbolic link to a directory outside it and a caller runs `foundry index`
- **THEN** the command fails with `unsafe_source_path`, `status` shows the same counts as before, and text that exists only in the outside directory is not found by search

### Requirement: A root replaced during the walk removes nothing
If the root no longer names the held directory when the walk ends, the run SHALL report a `(root): unsafe_source_path` failure and MUST NOT remove any saved source.

Evidence: src/ingest.rs `index`, `held::root_still_bound` · tests/scan_faults.rs::root_swapped_for_an_empty_directory_during_enumeration_retires_nothing

#### Scenario: Root swapped for an empty directory
- **WHEN** the root is swapped for an empty directory while an index run is walking it
- **THEN** the report has one failure starting `(root): unsafe_source_path`, `deletions_deferred` is true, `deleted` is 0 and `source_revision` is unchanged

### Requirement: Indexing reads files and never runs them
Indexing SHALL only read file bytes and parse them inside the Foundry process. It MUST NOT execute any file, script, build step or hook found in the root.

Evidence: src/ingest.rs `read_file`; src/store/indexing.rs `build_source` (no process is started on the indexing path) · no test found

#### Scenario: Root contains scripts
- **WHEN** a caller indexes a root that contains shell scripts and build scripts
- **THEN** those files are saved as text sources and none of them is run

### Requirement: Ignore rules decide which paths are walked
The walk SHALL skip paths excluded by `.ignore` files and, when the root lies inside a Git repository, by `.gitignore` files and Git's `info/exclude`. It SHALL skip hidden files and directories unless an ignore rule re-includes them. A walk limited to one path applies the same rules.

Evidence: src/ingest.rs `index`, `ChangeScan::start` · src/watch.rs `tests::scoped_walks_preserve_ignore_precedence_and_delete_only_the_target_subtree`; the hidden-file default alone: no test found

#### Scenario: Ignored and re-included files
- **WHEN** the root contains a `.git` directory, `.gitignore` lists `*.tmp` and `.hidden`, `.ignore` lists `!.hidden`, and a caller runs `foundry index`
- **THEN** `.hidden` is saved as a source and no `.tmp` file is

### Requirement: Build, dependency and store directories are never walked
The walk MUST skip any directory or file named `target`, `node_modules` or `.context-foundry`, and the store directory itself wherever it lies.

Evidence: src/ingest.rs `index` (walker filter) · tests/core.rs::excluded_subtrees_retire_only_after_complete_scan, tests/mcp.rs::the_store_imports_directory_is_excluded_from_source_admission; `target`: no test found

#### Scenario: Dependency directory
- **WHEN** a root contains `node_modules/dep.rs` and `main.rs` and a caller runs `foundry index`
- **THEN** `main.rs` is saved and `node_modules/dep.rs` is not, even if it had been saved before

#### Scenario: Store kept inside the root
- **WHEN** the store is `.context-foundry` inside the root and the root is indexed
- **THEN** no saved source path contains `.context-foundry`

### Requirement: Symbolic links are not followed
The walk MUST NOT follow a symbolic link, and nothing reached only through a link is saved.

Evidence: src/ingest.rs `index` (`follow_links(false)`) · tests/core.rs::excluded_subtrees_retire_only_after_complete_scan

#### Scenario: Link to a directory outside the root
- **WHEN** the root contains a symbolic link named `outside` to a directory elsewhere and a caller runs `foundry index`
- **THEN** the report is not partial and no source exists at or below `outside`

### Requirement: Only bounded UTF-8 text is admitted
A file SHALL be admitted only if it is at most 2 MiB, has no NUL byte and is valid UTF-8. Any other file MUST be counted under `excluded` with a sample `<path>: <reason>`, where the reason is `over 2 MiB`, `binary NUL` or `not UTF-8`.

Evidence: src/ingest.rs `source_content` · tests/cli.rs::cli_index_initializes_searches_and_reports_status, tests/scan_faults.rs::ten_thousand_paths_keep_every_page_and_sample_within_bounds; size and UTF-8 reasons: no test found

#### Scenario: Binary file beside a text file
- **WHEN** a root holds one Rust file and one file containing NUL bytes and a caller runs `foundry index`
- **THEN** the report shows `changed: 1` and `excluded: 1`, and `status` shows `source_count: 1`

### Requirement: Files containing a private key are excluded
A file whose text contains `-----BEGIN PRIVATE KEY-----` or `-----BEGIN RSA PRIVATE KEY-----` MUST be excluded with the reason `private key marker`.

Evidence: src/ingest.rs `source_content` · src/ingest.rs `tests::private_key_markers_still_exclude_inputs_without_excluding_the_detector`

#### Scenario: Key pasted into a text file
- **WHEN** a text file in the root contains the line `-----BEGIN RSA PRIVATE KEY-----` and a caller runs `foundry index`
- **THEN** the file is counted under `excluded` and its text is not found by search

### Requirement: Files with sensitive names are excluded
A file named exactly `.env`, `id_rsa` or `id_ed25519` MUST be excluded with the reason `sensitive filename` whatever it contains. An index run SHALL NOT read its content.

Evidence: src/ingest.rs `read_file`, `ChangeReader::fetch` · tests/scan_faults.rs::sensitive_filename_exclusion_rechecks_identity_before_deleting_accepted_state

#### Scenario: Private key file in the root
- **WHEN** the root contains a file named `id_rsa` and a caller runs `foundry index`
- **THEN** the report counts it under `excluded` and no source exists for `id_rsa`

### Requirement: Excluding a file removes its earlier saved text
When a file that was saved before is now excluded, its saved source SHALL be removed and counted under `deleted`, but only after the file on disk is confirmed to be the same file that was examined.

Evidence: src/ingest.rs `ScanProgress::next`, `verify_read` · tests/scan_faults.rs::sensitive_filename_exclusion_rechecks_identity_before_deleting_accepted_state

#### Scenario: Excluded file swapped during the run
- **WHEN** an excluded file is replaced by another file while the run examines it
- **THEN** the run reports one `source_changed` failure and removes nothing, and a later clean run reports `deleted: 1` and `excluded: 1`

### Requirement: Source paths follow one normalized form
A source is saved under its path relative to the root. The path MUST be 1 to 4096 UTF-8 bytes with no NUL, line feed or carriage return and no empty, `.` or `..` component.

Evidence: src/store.rs `validate_path` · tests/integrity.rs::path_syntax_is_validated_raw_before_workspace_and_never_committed

#### Scenario: Path that is not normalized
- **WHEN** a caller runs `foundry retrieve` with a handle whose path part is `a/../b.rs` or `a//b.rs`
- **THEN** the command fails with `invalid_argument`, because no source can be saved under such a path

### Requirement: A file with an invalid name is a named failure
A file whose name breaks the path rules or is not valid UTF-8 MUST NOT be saved. The run SHALL count it under `failures` with a sample naming `invalid_source_path` or a non-UTF-8 path, and SHALL defer removals.

Evidence: src/ingest.rs `index` · tests/integrity.rs::scan_never_commits_a_path_the_handle_rules_reject, tests/scan_faults.rs::non_utf8_file_name_is_a_named_failure_that_prevents_the_unseen_sweep

#### Scenario: File name containing a line feed
- **WHEN** the root contains `ok.rs` and a file whose name contains a line feed, and a caller runs `foundry index`
- **THEN** the report has one failure naming `invalid_source_path`, `partial` and `deletions_deferred` are true, and `status` shows `source_count: 1`

### Requirement: Files are opened under the held root without following links
Each file SHALL be opened relative to the held root, one path component at a time, without following symbolic links, and only regular files are read. A link or non-regular file in the path MUST be an `unsafe_source_path` failure, and no bytes from outside the root are saved.

Evidence: src/ingest.rs `held::open_relative` · tests/scan_faults.rs::ancestor_replaced_by_outside_symlink_between_enumeration_and_open_is_refused, ::file_replaced_by_fifo_is_refused_without_blocking

#### Scenario: File replaced by a link to an outside file
- **WHEN** a file in the root is replaced by a symbolic link to a file outside the root during an index run
- **THEN** the report has a failure naming `unsafe_source_path`, the earlier saved source for that path is unchanged, and the outside file's text is not found by search

#### Scenario: File replaced by a named pipe
- **WHEN** a file in the root is replaced by a named pipe during an index run
- **THEN** the run does not hang and reports a failure naming `unsafe_source_path`

### Requirement: A file that cannot be read is a named failure
A file that cannot be read SHALL be counted under `failures` with a sample `<path>: <code>: <detail>`, where the code is `permission_denied`, `source_changed` (it vanished or changed while being read) or `read_failed`. Its earlier saved source MUST be kept.

Evidence: src/ingest.rs `OpenFailure::code`, `ScanProgress::failed_read` · tests/scan_faults.rs::an_unreadable_file_is_a_named_permission_failure_not_an_internal_error, ::read_worker_panic_preserves_accepted_source_and_pool_recovers

#### Scenario: File the user cannot read
- **WHEN** the root contains a file with no read permission and a caller runs `foundry index`
- **THEN** the report has one failure naming `permission_denied`, the readable files are saved, and `partial` is true

### Requirement: A file that changes after it was read is not saved
Before saving a file's text, Foundry SHALL confirm the path still names the same file with the same size and timestamps as when it was read. If not, the text MUST NOT be saved and the earlier saved source is kept.

Evidence: src/ingest.rs `verify_read`, `same_file` · tests/scan_faults.rs::buffered_reads_revalidate_edits_replacements_and_exclusions_before_acceptance

#### Scenario: File edited between read and save
- **WHEN** a file is rewritten after the index run read it and before the run saved it
- **THEN** the report shows one failure naming `source_changed` and `changed: 0`, and a rerun on the settled file saves its final text

### Requirement: A source is identified by its path and content hash
Each saved source SHALL record the SHA-256 of its exact bytes with its byte length and line count. A file whose hash equals the saved hash is counted `unchanged` and nothing is written for it.

Evidence: src/store/sources.rs `Engine::stage_source`; src/store.rs `admitted_source_hash` · tests/scan_faults.rs::ten_thousand_paths_keep_every_page_and_sample_within_bounds

#### Scenario: Re-indexing an unchanged project
- **WHEN** a caller runs `foundry index` twice with no file changes in between
- **THEN** the second report counts every admitted file under `unchanged`, `changed` is 0 and `source_revision` is the same as after the first run

### Requirement: A source is replaced in one atomic step
Replacing or deleting a source SHALL commit its text, its metadata, its pending search-index work and the source revision together or not at all. A failed or cancelled commit MUST leave the earlier bytes and every related record exactly as they were.

Evidence: src/store/sources.rs `Engine::replace_source`, `Engine::delete_source` · tests/core.rs::failed_commit_preserves_prior_source_bytes_and_state

#### Scenario: Write failure while replacing a source
- **WHEN** saving an edited file fails at the commit
- **THEN** search still returns the earlier text and `status` shows the same `source_revision` and `pending_count` as before

### Requirement: Files are saved in all-or-nothing groups of at most four
An index run SHALL save files in groups of at most four. If a group's commit fails or is cancelled, none of its files is saved.

Evidence: src/store/sources.rs `Engine::replace_prepared_sources` · tests/core.rs::ingestion_batch_failure_and_cancellation_preserve_all_prior_versions, src/store.rs `batch_tests::four_prepared_sources_roll_back_together_on_failure_and_cancellation`

#### Scenario: Group commit cancelled
- **WHEN** four edited files are being saved together and the run is cancelled at the commit
- **THEN** the report shows `changed: 0` with `reason_code: "cancelled"`, and a rerun reports `changed: 4`

### Requirement: The source revision counts source changes only
The store SHALL keep a source revision that increases by one for each source added, replaced with different bytes, or deleted. Re-saving identical bytes, deleting a path with no source, updating the search index and recording feedback MUST NOT change it.

Evidence: src/store.rs `bump_revision`; src/store/sources.rs `Engine::stage_source` · tests/core.rs::revision_counts_only_source_changes

#### Scenario: One file edited
- **WHEN** one file is edited and a caller runs `foundry index`
- **THEN** `source_revision` in the report and in `status` is one higher than before, and it is the same after the store is reopened

### Requirement: Sources are removed only after a complete walk
Saved sources whose files were not seen SHALL be removed only when the walk finished with no failure and no interruption. Otherwise they MUST be kept and the report sets `deletions_deferred: true`.

Evidence: src/ingest.rs `index`; src/store/sources.rs `Engine::sweep_unseen` · tests/scan_faults.rs::one_read_failure_preserves_absent_records_until_a_clean_rerun_retires_them, tests/core.rs::excluded_subtrees_retire_only_after_complete_scan

#### Scenario: Deleted file and a clean run
- **WHEN** a file is deleted from the root and a caller runs `foundry index` with no failures
- **THEN** the report counts it under `deleted` and its text is no longer found by search

#### Scenario: Deleted file and one unreadable file
- **WHEN** a file is deleted from the root, another file cannot be read, and a caller runs `foundry index`
- **THEN** the report has `deletions_deferred: true`, the deleted file's source is still saved, and the next run without the failure removes it

### Requirement: An interrupted removal keeps what it removed and resumes with a new walk
Removal SHALL proceed in pages of at most 128 sources, each committed on its own. An interruption keeps the pages already removed; further removals MUST wait for a new complete walk.

Evidence: src/store/sources.rs `Engine::sweep_unseen_page` · tests/scan_faults.rs::interrupted_enumeration_and_sweep_retire_only_verified_rows_and_resume

#### Scenario: Run cancelled after the first removal page
- **WHEN** 300 saved sources have no file and an index run is cancelled after its first removal page
- **THEN** the report shows `deleted: 128` with `scan_complete: false`, and the next uninterrupted run removes the rest

### Requirement: Removing sources leaves feedback alone
Removing a source MUST NOT remove or alter feedback records saved in the same store.

Evidence: src/store/sources.rs `Engine::sweep_unseen_page` · tests/scan_faults.rs::interrupted_enumeration_and_sweep_retire_only_verified_rows_and_resume

#### Scenario: Sources removed while feedback exists
- **WHEN** a store holds recorded feedback and index runs remove several hundred sources
- **THEN** the feedback rows are identical before and after

### Requirement: The index report states exactly what happened
Each index run SHALL return a report with exact counts `changed`, `unchanged`, `deleted`, `excluded` and `failures`, plus `scan_complete`, `deletions_deferred`, `partial`, `reason`, `reason_code`, `pending_sources` and `source_revision`.

Evidence: src/ingest.rs `IndexReport` · tests/cli.rs::cli_index_initializes_searches_and_reports_status, tests/scan_faults.rs::ten_thousand_paths_keep_every_page_and_sample_within_bounds

#### Scenario: Clean first index
- **WHEN** a caller runs `foundry index` on a root with one text file and one binary file
- **THEN** the printed report has `changed: 1`, `excluded: 1`, `scan_complete: true` and `partial: false`

### Requirement: Report samples are bounded and counts stay exact
A report SHALL carry at most 20 `failure_samples` and 20 `exclusion_samples`, each at most 512 bytes. The counts MUST stay exact however many files are affected.

Evidence: src/ingest.rs `push_sample` · tests/scan_faults.rs::injected_unreadable_files_keep_exact_counts_bounded_samples_and_prior_state

#### Scenario: Twenty-five unreadable files
- **WHEN** 25 files fail to read during an index run
- **THEN** the report shows `failures: 25` with exactly 20 failure samples, none longer than 512 bytes

### Requirement: A run is complete only when everything finished
A report SHALL have `partial: false` only when the walk and removals finished, no failure was counted and no source awaits the search index. Otherwise `reason_code` names the cause: `cancelled`, `deadline_exceeded`, `repair_required` or `scan_failures`.

Evidence: src/ingest.rs `index` · tests/scan_faults.rs::injected_unreadable_files_keep_exact_counts_bounded_samples_and_prior_state; `deadline_exceeded` and `repair_required` on an index run: no test found

#### Scenario: Run with read failures
- **WHEN** an index run ends with unreadable files
- **THEN** the report has `partial: true`, `scan_complete: false` and `reason_code: "scan_failures"`

### Requirement: Walk completion is reported separately from the search-index update
`scan_complete` SHALL be true when the walk and the removals both finished, even if the search-index update that follows was stopped; such a run is still `partial`.

Evidence: src/ingest.rs `index` · tests/scan_faults.rs::drain_cancellation_after_complete_scan_keeps_scan_complete_true

#### Scenario: Cancelled while updating the search index
- **WHEN** an index run is cancelled after the walk and removals finished but before the search index caught up
- **THEN** the report has `scan_complete: true`, `deletions_deferred: false`, `partial: true` and `reason_code: "cancelled"`

### Requirement: The CLI prints a partial report and exits non-zero
When `foundry index` ends partial, it SHALL print the full report on standard output and a counts-only error of at most 1024 bytes on standard error, and exit 1 with code `index_incomplete` or 130 with `cancelled` or `deadline_exceeded`.

Evidence: src/cli.rs `Command::Index` arm; src/ingest.rs `IndexReport::index_error` · tests/cli.rs::cli_partial_index_report_on_stdout_with_nonzero_exit, ::cli_cooperative_cancellation_exits_130_with_a_partial_report

#### Scenario: One unreadable file
- **WHEN** a caller runs `foundry index` on a root with one unreadable file
- **THEN** standard output holds a report with `partial: true`, standard error names `index_incomplete` with `partial.failed` equal to 1, and the exit status is 1

#### Scenario: Cancelled run
- **WHEN** a `foundry index` run is cancelled part-way
- **THEN** the report has `reason_code: "cancelled"`, standard error names `cancelled` as retryable, and the exit status is 130

### Requirement: The MCP index tool returns the same outcome
Called without the arguments that select another operation, the MCP `index` tool SHALL run the same index and return the report as one JSON text. A partial run SHALL instead return an error with the same code and counts as the CLI.

Evidence: src/mcp/tools.rs `index` · tests/mcp.rs::the_store_imports_directory_is_excluded_from_source_admission; the partial error over MCP: no test found (its builder is checked in tests/scan_faults.rs)

#### Scenario: Index call with no arguments
- **WHEN** a client calls the `index` tool with `{}` on an unchanged root
- **THEN** the result is a single text block that is not an error

### Requirement: The MCP index call runs under a bounded deadline
The MCP `index` tool SHALL accept an optional `timeout_ms` from 1 to 1,200,000 and default to 30,000. A value outside that range, a non-integer or an explicit null MUST be refused with `invalid_argument` before any work starts. A run that reaches its deadline returns the partial `deadline_exceeded` error with its committed counts.

Evidence: src/mcp/tools.rs `index`; src/mcp.rs `INDEX_TIMEOUT_MS`, `INDEX_TIMEOUT_RANGE`, `optional_u64` · no test found

#### Scenario: Timeout out of range
- **WHEN** a client calls `index` with `{"timeout_ms": 0}`
- **THEN** the call fails with `invalid_argument` and `status` shows the same `source_revision` as before

### Requirement: Work already saved survives an interruption
Sources saved before a cancellation, deadline or failure MUST stay saved. Running the index again SHALL finish the work and count files already saved as `unchanged`.

Evidence: src/ingest.rs `index` · tests/cli.rs::cli_cooperative_cancellation_exits_130_with_a_partial_report, tests/mcp.rs::cancelled_index_keeps_committed_work_and_releases_the_slot

#### Scenario: Rerun after cancellation
- **WHEN** an index run that had saved three files is cancelled and the caller runs `foundry index` again
- **THEN** `status` after the cancellation shows `source_count: 3`, and the second report has `partial: false` and `unchanged: 3`

### Requirement: Saved sources become searchable while a long run continues
During an index run the search index SHALL be updated after every 128 sources saved. Until the walk ends, `status` reports `scan_state: "incomplete"` and no source is removed for being unseen.

Evidence: src/ingest.rs `ScanProgress::next` · tests/scan_faults.rs::early_lexical_publication_survives_cancellation_and_reopen_without_premature_sweep

#### Scenario: Run cancelled after its first search-index update
- **WHEN** an index run over 257 new files is cancelled right after its first search-index update
- **THEN** text from files saved so far is found by search, the report has `partial: true`, and an earlier source whose file is gone is still saved

### Requirement: A changed source stays pending until its search entries are current
Every saved change or deletion SHALL be recorded as pending search-index work in the same commit, and the record survives a restart. Until that work is done, search MUST NOT return the replaced text.

Evidence: src/store/sources.rs `Engine::stage_source` · tests/core.rs::changes_are_durable_and_stale_candidates_are_rejected

#### Scenario: Source replaced before the search index caught up
- **WHEN** a source is replaced and a caller searches for a word only the old text contained
- **THEN** the search returns no hit and reports one pending source, and the pending count is still one after the store is reopened

### Requirement: Pending work is cleared only for the version that was indexed
The search-index update SHALL clear a source's pending record only if the record still names the version it indexed. A source changed again in between MUST stay pending for the newer version.

Evidence: src/store/indexing.rs `Engine::refresh_index_page` · tests/scan_faults.rs::a_mutation_at_the_search_commit_keeps_pending_at_the_new_version, tests/core.rs::index_failures_and_cancellation_acknowledge_no_pending_key_early

#### Scenario: Source changes during the update
- **WHEN** a source is replaced a second time just as the first version's search entries are committed
- **THEN** `status` still shows one pending entry, and after `foundry refresh` only the second version's text is found by search

### Requirement: Refresh finishes pending search-index work without reading files
`foundry refresh` SHALL process pending search-index work in pages of at most 128 entries until none is left and print `refreshed_sources` and `refreshed_memory`. It MUST NOT read files from the root and is safe to repeat.

Evidence: src/cli.rs `Command::Refresh` arm; src/store/indexing.rs `Engine::refresh` · tests/core.rs::refresh_interrupted_between_search_commit_and_pending_clear_is_idempotent; the CLI output: no test found

#### Scenario: Refresh after an interrupted update
- **WHEN** a search-index update was interrupted after its entries were committed and a caller runs `foundry refresh`
- **THEN** `status` shows `pending_count: 0` and the source's current text is found exactly once

### Requirement: Files are parsed by language with a plain-text fallback
Foundry SHALL choose a file's language from its extension, or the names `Rakefile` and `Gemfile`, and split it into named units for search. An unrecognized extension, a file over 1 MiB or a file with no units SHALL be indexed as plain text blocks; that is not a failure.

Evidence: src/syntax.rs `Lang::from_path`, `MAX_PARSE_BYTES` · tests/syntax.rs::the_extension_map_selects_languages_and_fence_tags, tests/core.rs::status_names_no_source_without_a_parse_panic

#### Scenario: Plain text and oversized code
- **WHEN** a root holds a `.txt` file, an empty `.rs` file and a `.rs` file just over 1 MiB, and the root is indexed
- **THEN** all three are saved and `status` shows `parse_failures: 0`

### Requirement: A parse that fails is named and the file is still indexed
Parsing is limited by a fixed amount of work, not by time. When a parse crashes or exceeds its limit, the file MUST still be indexed as plain text, and the report SHALL count a failure sampled as `<path>: parse_panicked: ...` or `<path>: parse_stopped: ...`.

Evidence: src/store/indexing.rs `build_source` · tests/core.rs::every_parse_panic_is_a_scan_failure_and_status_names_the_sources_with_text, tests/syntax.rs::a_parse_over_the_work_budget_stops_at_the_same_byte_on_one_and_eight_threads

#### Scenario: Parser crashes on one file
- **WHEN** parsing `a.rs` crashes during an index run
- **THEN** the report counts a failure with the sample `a.rs: parse_panicked: ...`, `reason_code` is `scan_failures`, and nothing is left pending

#### Scenario: Parse exceeds its work limit
- **WHEN** a deeply nested file exceeds the parse work limit
- **THEN** the failure sample names `parse_stopped` with the same byte position on every run

### Requirement: Status lists files that are indexed without parsing
`status` SHALL report in `parse_failures` the files left as plain text after a failed parse, with at most 20 `parse_failure_samples` of the form `<path>: unparsed: indexed as plain blocks until parsed again`, until each is parsed successfully.

Evidence: src/store.rs `unparsed_sources`; src/store/lifecycle.rs `Engine::status` · tests/core.rs::every_parse_panic_is_a_scan_failure_and_status_names_the_sources_with_text

#### Scenario: Status after a parser crash
- **WHEN** parsing failed for `a.rs` and `notes.txt` and a caller runs `status`
- **THEN** `parse_failures` is 2 and the samples name both files

### Requirement: Indexing gives the same result on any number of threads
Indexing reads and parses files on several threads. The saved sources and search entries MUST be identical whatever the thread count and whatever order the threads finish in.

Evidence: src/store/indexing.rs `index_page` · tests/core.rs::one_and_eight_build_threads_give_equal_documents_and_tables_even_out_of_order, tests/scan_faults.rs::serial_and_parallel_ingestion_produce_equal_sources_and_search_documents

#### Scenario: One thread and eight
- **WHEN** the same root is indexed into two fresh stores, one using one thread and one using eight
- **THEN** the same search returns the same handles from both stores

### Requirement: An index run uses bounded buffers
An index run MUST NOT hold the whole project's paths, file bodies or reports in memory. It reads at most eight files ahead of the writer, at most 2 MiB plus one byte of any file, and works in pages of at most 128 entries.

Evidence: src/ingest.rs `READ_AHEAD`, `SEEN_PAGE` · tests/scan_faults.rs::ten_thousand_paths_keep_every_page_and_sample_within_bounds, ::reads_overlap_ordered_commits_with_bounded_results_and_shared_lexical_workers

#### Scenario: Ten thousand files
- **WHEN** a caller indexes a root with five thousand text files and five thousand binary files
- **THEN** the report gives `changed: 5000` and `excluded: 5000` with exactly 20 exclusion samples and `partial: false`

### Requirement: Exhausted counters refuse instead of wrapping
If the walk counter or the source revision cannot increase further, the operation MUST fail with `scan_id_exhausted` or `revision_exhausted`. It MUST NOT wrap the counter around.

Evidence: src/store/sources.rs `Engine::begin_scan_kind`; src/store.rs `bump_revision` · no test found

#### Scenario: Walk counter at its maximum
- **WHEN** a caller runs `foundry index` on a store whose walk counter is at its maximum value
- **THEN** the command fails with `scan_id_exhausted` before any source changes

### Requirement: Status reports indexing counts and walk state
`status` SHALL report `source_count`, `pending_count`, `source_revision` and `scan_state`. `scan_state` is `never` before the first walk, `complete` after a finished walk, and `incomplete` after an interrupted or failed walk or while one is running.

Evidence: src/store/lifecycle.rs `Engine::status`; src/store.rs `read_scan_state` · tests/cli.rs::cli_index_initializes_searches_and_reports_status, ::cli_upgrade_and_repair_flows

#### Scenario: Status after a clean index
- **WHEN** a caller indexes a root with one admitted file and runs `foundry status`
- **THEN** the output shows `source_count: 1`, `pending_count: 0`, `scan_state: "complete"` and `source_revision: 1`

#### Scenario: Status after a failed walk
- **WHEN** an index run ends with read failures and a caller runs `foundry status`
- **THEN** `scan_state` is `incomplete` until a later run completes

### Requirement: Watching is off unless the server is started with --watch
The background watcher SHALL run only when `foundry mcp` is started with `--watch`. Without the flag the server never refreshes sources on its own and its `status` has no `watch` object.

Evidence: src/adapter_cli.rs `AdapterCommand::Mcp`; src/watch.rs `Watch::start` · tests/watch.rs::abrupt_owner_exit_recovers_offline_changes_and_watch_is_explicit

#### Scenario: Server started without the flag
- **WHEN** a server is started without `--watch` and a file in the root is edited
- **THEN** `status` has no `watch` field and the saved source keeps its earlier text

### Requirement: The watcher reconciles the whole root at every start
Each time a watching server starts, it SHALL first compare the whole root with the saved sources, so edits, new files and deletions made while no server ran are picked up. Change notices are kept in memory only.

Evidence: src/watch.rs `Watch::new`, `Watch::drive` · tests/watch.rs::abrupt_owner_exit_recovers_offline_changes_and_watch_is_explicit; receipt "Native Mac watcher acceptance (001 T011) — 2026-11-10" in docs/validation.md

#### Scenario: Changes made while the server was down
- **WHEN** a watching server is killed, one file is edited, one deleted and one created, and a watching server starts again
- **THEN** once `status` shows the watcher idle, search finds the edited and new text and not the deleted file's text

### Requirement: Lost notices are recovered by a whole-root reconciliation
When the notification backend reports an error, asks for a rescan, or sends a notice with no path, the watcher SHALL reconcile the whole root instead of trusting its queue.

Evidence: src/watch.rs `Watch::event` · src/watch.rs `tests::lost_hint_reconciliation_and_restart_recover_changes_without_a_durable_event_queue`

#### Scenario: Backend requests a rescan
- **WHEN** an edit's notice is lost and the backend then requests a rescan
- **THEN** `watch.full_reconciliations` in `status` increases and the edited text is saved

### Requirement: The watcher applies file changes as they happen
With `--watch`, edits, saves that rename a new file over an old one, new files, renamed directories and deletions in the root SHALL be saved and made searchable without an `index` call.

Evidence: src/ingest.rs `ChangeReader::update`, `ChangeScan::step` · tests/watch.rs::native_changes_rename_directories_ignore_rules_and_stale_handles_converge

#### Scenario: File saved by an editor
- **WHEN** a file in a watched root is replaced by an atomic save
- **THEN** after the watcher is idle, search finds the new text and `retrieve` with a handle for the old text fails with `stale_handle`

#### Scenario: Directory renamed
- **WHEN** a directory of saved files is renamed in a watched root
- **THEN** after the watcher is idle, search returns handles only under the new directory name

### Requirement: An edit to a saved file re-reads only that file
A notice for a file that is already saved SHALL re-read only that file. A new path or a directory SHALL be reconciled by a walk limited to that path.

Evidence: src/ingest.rs `ChangeReader::direct`; src/watch.rs `Watch::drive` · tests/watch.rs::six_thousand_files_allow_foreground_calls_and_no_idle_body_rescans

#### Scenario: One edit in a large root
- **WHEN** one file is edited in a watched root of six thousand files
- **THEN** `watch.source_reads` in `status` rises by at most three and `watch.full_reconciliations` does not change

### Requirement: A change to ignore rules triggers a whole-root reconciliation
When a `.gitignore` or `.ignore` file, or Git's `info/exclude` or `config` file, changes in a watched root, the watcher SHALL reconcile the whole root under the new rules.

Evidence: src/watch.rs `policy_hint` · tests/watch.rs::native_changes_rename_directories_ignore_rules_and_stale_handles_converge, src/watch.rs `tests::read_access_store_noise_and_outside_hints_do_not_create_work`

#### Scenario: Directory added to .gitignore
- **WHEN** a directory of saved files is added to `.gitignore` in a watched root
- **THEN** `watch.full_reconciliations` increases, `source_count` drops by that directory's files, and their text is no longer found by search

### Requirement: Notices that cannot matter create no work
Read-access notices, and notices for paths in the store, outside the root, under `target`, `node_modules` or `.context-foundry`, or among Git's internal objects, MUST NOT create watcher work.

Evidence: src/watch.rs `Watch::event` · src/watch.rs `tests::read_access_store_noise_and_outside_hints_do_not_create_work`

#### Scenario: Build output changes
- **WHEN** files change under `target` in a watched root
- **THEN** `watch.pending_paths` stays 0 and `watch.dirty_root` stays false in `status`

### Requirement: The watcher queue is bounded
Pending paths SHALL be merged by directory, so a path under a pending parent is dropped. The queue holds at most 2,048 paths and 1 MiB of path text; beyond that it MUST collapse into one whole-root reconciliation and count an overflow.

Evidence: src/watch.rs `Queue::insert`, `MAX_PATHS`, `MAX_PATH_BYTES` · src/watch.rs `tests::bursts_coalesce_by_subtree_and_overflow_to_one_bounded_root_marker`

#### Scenario: Burst beyond the queue bound
- **WHEN** more than 2,048 distinct paths change in a watched root before the watcher processes them
- **THEN** `status` shows `watch.dirty_root: true`, `watch.pending_paths: 0` and `watch.overflows` one higher

### Requirement: The watcher applies the same admission and safety rules as index
Background updates SHALL use the same ignore rules, exclusions, path rules and link-free reads under the held root as an index run. A file reached through a link, or changed while being read, MUST NOT be saved.

Evidence: src/ingest.rs `ChangeReader::fetch` · src/watch.rs `tests::symlinks_and_root_replacement_never_import_outside_bytes`, `tests::edited_during_read_and_cancelled_refresh_keep_prior_source`

#### Scenario: Saved file replaced by a link
- **WHEN** a saved file in a watched root is replaced by a symbolic link to a file outside the root
- **THEN** the source for that path is removed and the outside file's text is never saved

#### Scenario: File rewritten during a background read
- **WHEN** a file is rewritten while the watcher is reading it
- **THEN** that update fails, the earlier saved text stays, and a later update saves the new text

### Requirement: Background reconciliation removes sources only on proof
A background walk SHALL remove unseen sources only after it finished without failure, and a walk limited to one path SHALL remove sources only under that path.

Evidence: src/ingest.rs `ChangeScan::step` · src/watch.rs `tests::incomplete_walk_preserves_unseen_sources_and_superseded_scan_cannot_sweep`, `tests::scoped_walks_preserve_ignore_precedence_and_delete_only_the_target_subtree`

#### Scenario: Background walk with an unreadable file
- **WHEN** a file is deleted from a watched root and another file cannot be read during the background walk
- **THEN** the deleted file's source stays saved and `scan_state` is `incomplete`

#### Scenario: Directory removed
- **WHEN** the directory `src` is removed from a watched root that also has `src_extra`
- **THEN** sources under `src` are removed and sources under `src_extra` remain

### Requirement: An explicit index supersedes a background walk
When an index run starts while a background walk is in progress, the background walk MUST stop with a conflict and remove nothing further.

Evidence: src/ingest.rs `ChangeScan::step`, `ChangeScan::abort` · src/watch.rs `tests::incomplete_walk_preserves_unseen_sources_and_superseded_scan_cannot_sweep`

#### Scenario: Index called during background reconciliation
- **WHEN** a client calls `index` while the watcher is reconciling the root
- **THEN** the index run completes with `scan_state: "complete"` and the earlier background walk removes no source

### Requirement: A failing watcher backs off and says why
When a background step fails, the watcher SHALL record the error in `watch.last_error`, set `watch.phase` to `backoff`, wait 2 to 30 seconds, then retry with a whole-root reconciliation. It MUST NOT remove saved sources because of the failure.

Evidence: src/watch.rs `Watch::drive` · src/watch.rs `tests::named_read_failure_uses_backoff_and_does_not_retire_prior_records`

#### Scenario: File with an invalid name in a watched root
- **WHEN** a watched root contains a file whose name includes a line feed
- **THEN** `status` shows `watch.phase: "backoff"` with a `last_error` about forbidden control characters, `full_reconciliations` does not climb during the wait, and saved sources remain

### Requirement: The watcher yields to client calls
The watcher SHALL work in small steps and take the server's single work slot only when no client call holds it, so client calls are served between steps, including during the first reconciliation of a large root.

Evidence: src/mcp/owners.rs `impl Owner for Shared` · tests/watch.rs::six_thousand_files_allow_foreground_calls_and_no_idle_body_rescans, src/mcp.rs `tests::foreground_waits_for_a_watch_step_and_blocks_further_source_work`

#### Scenario: Status during the first reconciliation
- **WHEN** a watching server starts on a root of six thousand files and a client calls `status` repeatedly
- **THEN** a call succeeds with `source_count` between zero and the total while `watch.phase` is not `idle`

### Requirement: An idle watcher does not re-read files
When nothing changes in the root, the watcher MUST NOT re-read file bodies. A client call finishing is not a change.

Evidence: src/watch.rs `Watch::drive`, `Watch::foreground_released` · tests/watch.rs::six_thousand_files_allow_foreground_calls_and_no_idle_body_rescans; receipt "Watcher test repair (F18) — 2026-11-10" in docs/validation.md

#### Scenario: Idle root
- **WHEN** a watched root has no changes while a client keeps calling `status`
- **THEN** `watch.source_reads` does not increase

### Requirement: Search keeps up while edits keep arriving
While change notices are still queued, the watcher SHALL update the search index periodically instead of waiting for the queue to empty.

Evidence: src/watch.rs `Watch::drive`, `INDEX_PAGE` · src/watch.rs `tests::busy_changed_path_queue_still_publishes_lexical_progress`

#### Scenario: Many files edited at once
- **WHEN** 48 files are edited in a watched root in one burst
- **THEN** search finds the new text of some files while `watch.pending_paths` is still above zero

### Requirement: A stopping watcher never marks an unfinished walk complete
On server shutdown the watcher SHALL stop taking work. A whole-root reconciliation still running leaves `scan_state` `incomplete` and removes no further sources; the next index run or watching start completes it.

Evidence: src/watch.rs `Watch::cancel`, `Watch::drive` · src/watch.rs `tests::owner_shutdown_skips_refused_cleanup_and_restart_reconciles_the_incomplete_scan`

#### Scenario: Server stopped during reconciliation
- **WHEN** a watching server stops just after a whole-root reconciliation began and a caller runs `foundry status`
- **THEN** `scan_state` is `incomplete` and a source whose file was deleted is still saved; after `foundry index` it is `complete` and that source is gone

### Requirement: Watch status shows what the watcher is doing
With `--watch`, the MCP `status` tool SHALL include a `watch` object giving the current `phase`, whether it is `running`, counters of notices, reconciliations, reads and changes, the queue state, and the last success time and errors.

Evidence: src/watch.rs `Status`, `Watch::status` · tests/watch.rs::native_changes_rename_directories_ignore_rules_and_stale_handles_converge

#### Scenario: Watcher caught up
- **WHEN** a watching server has applied every change and a client calls `status`
- **THEN** `watch.phase` is `idle`, `watch.pending_paths` and `watch.pending_index` are 0, `watch.dirty_root` is false and `watch.last_error` is null

#### Scenario: Counters after an edit and a deletion
- **WHEN** one file is edited and one deleted in a watched root
- **THEN** once the watcher is idle, `watch.changed` and `watch.deleted` in `status` have both increased
