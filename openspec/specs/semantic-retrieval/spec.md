# semantic-retrieval Specification

## Purpose
Semantic retrieval is an optional way to find source by meaning when a question names no identifier or path. An operator names a semantic profile: a file that pins one embedding model, the separate worker process that runs it and the recipe for the text it embeds. Foundry then prepares vectors for the admitted sources, keeps them in a cache inside the project store, and places the nearest source units in `search` and `context` answers. Whenever the profile, the worker or the prepared data is unavailable, answers are the ordinary lexical ones and the response says why. History and rationale: [009](../../../specs/009-optional-semantic-retrieval/spec.md), [context-v2 contract](../../../specs/001-source-state-recovery/contracts/context-v2.md).

## Requirements

### Requirement: Semantic retrieval is off unless a profile is named
Unless the caller names a semantic profile with `--semantic-profile FILE` on `foundry search`, `foundry context` or `foundry mcp`, the system SHALL return the baseline answer (the ordinary lexical answer) byte for byte, with no `semantic:` word in the header line.

Evidence: src/mcp/semantic.rs `semantic_slot` · tests/neural_retrieval.rs::without_a_usable_profile_cli_and_mcp_answers_are_the_plain_baseline_byte_for_byte

#### Scenario: No profile gives the baseline bytes
- **WHEN** a caller runs `search` or `context` through the CLI or an MCP owner started without `--semantic-profile`
- **THEN** the response is byte-identical to the baseline answer and its header carries no `semantic:` word

### Requirement: Serving without the profile loses no data
Serving a prepared store without a profile MUST NOT delete its sources, its cached vectors or its published index.

Evidence: src/mcp/semantic.rs `search_primary` · tests/neural_retrieval.rs::without_a_profile_requests_are_byte_identical_and_disabling_loses_no_source_or_cache

#### Scenario: Profile removed from a later launch
- **WHEN** a store that was prepared is served without a profile and later with the profile again
- **THEN** the sources and cached vectors are unchanged and semantic answers are available again without re-embedding

### Requirement: A build without semantic support refuses the feature by name
A binary built without the `semantic` Cargo feature (the default build includes it) SHALL refuse `foundry semantic prepare`, an MCP launch that names a semantic profile and the MCP `index` semantic actions with code `semantic_unavailable`, and MUST NOT silently ignore the profile.

Evidence: src/cli.rs `semantic_run`; src/mcp/semantic.rs `refuse_unsupported_semantic` · no test found

#### Scenario: Lexical-only build is asked to prepare
- **WHEN** a caller runs `foundry semantic prepare --profile FILE --budget-seconds N` on a binary built without the `semantic` feature
- **THEN** the command fails with code `semantic_unavailable`

### Requirement: The semantic profile is a bounded, strict, versioned file
The system SHALL read the profile as one JSON document of at most 64 KiB from a regular file, never through a symbolic link, reject unknown fields and require profile version 2. A violation MUST be refused with `profile_invalid` before any worker exists.

Evidence: src/neural/profile.rs `SemanticProfile::load`, `MAX_PROFILE_BYTES` · no test found

#### Scenario: Profile with an unknown field
- **WHEN** a caller starts preparation with a profile that contains a field the format does not define
- **THEN** the command fails with `profile_invalid` and no worker starts

### Requirement: Profile limits are checked before use
A profile MUST be refused with `profile_invalid` when its load timeout exceeds 3600 seconds, or when the worker's scratch directory (its only writable directory) equals, contains or lies inside the model directory after symbolic links are resolved.

Evidence: src/neural/profile.rs `SemanticProfile::validate`, `check_scratch_disjoint` · tests/embed_worker.rs::an_overlarge_load_timeout_is_refused, ::the_scratch_root_may_not_overlap_any_read_only_grant

#### Scenario: Scratch directory overlaps the model directory
- **WHEN** a profile names a scratch directory that is the model directory, an ancestor of it, inside it, or a symbolic-link alias of it
- **THEN** launching with that profile fails with `profile_invalid` and no worker starts

#### Scenario: Load timeout above the maximum
- **WHEN** a profile sets `load_timeout_seconds` to 3601
- **THEN** the profile is refused with `profile_invalid`, while 3600 is accepted

### Requirement: Document and query templates carry exactly one text slot
The profile's document template and query template SHALL each contain the placeholder `{text}` exactly once; a template with none or more than one MUST be rejected.

Evidence: src/neural/provider.rs `check_template` · src/neural/provider.rs::a_template_has_exactly_one_text_slot

#### Scenario: Template without a slot
- **WHEN** a profile's query template contains no `{text}` placeholder
- **THEN** the profile is refused with `profile_invalid`

### Requirement: A profile for the retired worker is refused and its data is kept
The system SHALL refuse a profile whose version or descriptor version is 1 with `profile_unsupported` before the store is touched. Cache rows and index files recorded under such a profile MUST stay, are never served, and are removed only by `foundry semantic purge`.

Evidence: src/neural/profile.rs `unsupported_v1` · tests/neural.rs::a_v1_profile_is_refused_by_name_and_its_retained_data_is_kept

#### Scenario: Version 1 profile is offered to prepare
- **WHEN** a caller runs `foundry semantic prepare` with a version 1 profile against a prepared store
- **THEN** the command fails with `profile_unsupported`, no model call is made and no stored row changes

### Requirement: The profile selects which text is embedded
The profile's `representation` SHALL select the recipe that turns each source into embedding inputs: `cards-v1` (one short address card per definition or Markdown section), `body-v1` (source bodies), `overview-v1` (one overview per file) or `hierarchy-v1` (bodies, enclosing units and a file overview, each embedded on its own).

Evidence: src/neural/partition.rs `Representation` · tests/neural_retrieval.rs::hierarchy_vectors_are_independent_and_incremental_with_shared_source_ranges

#### Scenario: Hierarchy profile
- **WHEN** a store is prepared with a `hierarchy-v1` profile and one function body is edited
- **THEN** the next preparation embeds only the inputs whose text changed, and the file's other inputs keep their vectors

### Requirement: An omitted representation selects the hierarchy recipe
A profile that omits `representation` SHALL select `hierarchy-v1` with a 64-token parent context and, when it also omits the token limit, a 512-token limit. When its stated token limit is too small for that parent context it MUST be refused with a message that names `cards-v1` as the explicit choice.

Evidence: src/neural/profile.rs `SemanticProfile::validate` · tests/neural.rs::omitted_representation_selects_promoted_hierarchy_and_cards_stay_explicit

#### Scenario: Representation omitted
- **WHEN** a profile without `representation` and without a token limit is loaded
- **THEN** it reads as `hierarchy-v1` with a 64-token parent and a 512-token limit

#### Scenario: Old implicit address-card profile
- **WHEN** a profile omits `representation` but states a 128-token limit
- **THEN** it is refused, and the message tells the operator to name `cards-v1` explicitly

### Requirement: Embedding inputs keep whole verbatim source lines
An embedding input SHALL be built from whole source lines copied verbatim and cut to the profile's token limit as counted by the profile's own tokenizer; no source text is rewritten.

Evidence: src/neural/partition.rs `recipe_id`; src/neural/tokenize.rs `DocumentTokenizer` · tests/neural.rs::the_card_limit_keeps_whole_lines_with_the_real_tokenizer, ::markdown_fences_and_crlf_partition_exactly

#### Scenario: Unit longer than the token limit
- **WHEN** a definition's card would exceed the profile's token limit
- **THEN** the input ends at the last whole line that fits

### Requirement: The worker and model files are verified before any worker starts
The system SHALL run the embedding model only in the separate worker process the profile names. Before launch it MUST check the SHA-256 of the worker executable and of every model file the profile lists, and refuse with `profile_invalid` on a mismatch.

Evidence: src/neural/supervisor.rs `acquire_verified_until` · tests/embed_worker.rs::executable_hash_mismatch_is_refused_before_launch, ::artifact_hash_mismatch_is_refused_before_launch

#### Scenario: Model file changed on disk
- **WHEN** a model file no longer matches the hash in the profile and a caller starts the worker
- **THEN** the start fails with `profile_invalid` before any worker process runs

### Requirement: Missing model files are never downloaded
When a file the profile lists is missing, the system SHALL fail by name with `profile_invalid` and MUST NOT download, install or substitute anything; data already cached stays untouched.

Evidence: src/neural/profile.rs `verified_artifacts_until` · tests/neural.rs::missing_artifacts_fail_by_name_without_downloads

#### Scenario: Model directory lost a file
- **WHEN** the model directory has lost a listed file and preparation needs new vectors
- **THEN** preparation fails with `profile_invalid`, makes no download attempt and leaves committed vectors in place

### Requirement: A worker serving another embedding function is refused
After launch the system SHALL compare the function the worker reports with the profile's descriptor (the profile section that fixes everything that changes a vector) and MUST refuse a different one with `profile_invalid`.

Evidence: src/neural/supervisor.rs `WorkerProvider::launch_with` · tests/embed_worker.rs::ready_descriptor_mismatch_is_refused

#### Scenario: Worker reports a different descriptor
- **WHEN** the started worker reports a descriptor that differs from the profile's
- **THEN** the start fails with `profile_invalid`

### Requirement: Model execution requires the explicit development-isolation flag
The system SHALL start the embedding worker only when the caller passes `--development-isolation` with the profile. Without it, or on a platform other than macOS or Linux, the start MUST be refused with `isolation_unavailable`, and source access is unaffected.

Evidence: src/neural/supervisor.rs `acquire_until` · tests/embed_worker.rs::without_the_development_flag_admission_is_isolation_unavailable

#### Scenario: Profile without the flag on the CLI
- **WHEN** a caller runs `foundry context QUERY --semantic-profile FILE` without `--development-isolation` on a query that names no identifier
- **THEN** the output equals the baseline answer except for one header word that begins `semantic:fallback:`

### Requirement: Preparation is an explicit command that reports what it did
`foundry semantic prepare --profile FILE --budget-seconds N` SHALL embed the admitted sources of one store and print a JSON report with the profile identity, document calls made, units embedded and reused, whether an index was published, and whether the run was partial and why.

Evidence: src/neural/prepare/cli.rs `run`; src/neural/prepare.rs `PrepareReport` · tests/neural.rs::first_preparation_counts_calls_and_commits

#### Scenario: First preparation
- **WHEN** an operator prepares an indexed store for the first time
- **THEN** the report counts the document calls and embedded units, and says the index was published

### Requirement: The budget bounds the whole preparation command
`--budget-seconds` SHALL bound profile verification, worker start, model calls and index publication together. A run the budget cuts short MUST report `budget_exhausted`, exit with an error, and keep every vector already committed.

Evidence: src/neural/prepare/cli.rs `run_on_engine`, `halt` · tests/neural.rs::the_run_budget_reaches_the_provider_call_and_names_budget_exhausted, ::the_run_budget_reaches_worker_acquisition_and_names_budget_exhausted

#### Scenario: Budget ends during a model call
- **WHEN** the budget expires while a batch is being embedded
- **THEN** the run stops with `budget_exhausted` and earlier committed batches stay in the cache

### Requirement: Part of the budget is reserved for publication
The system SHALL stop admitting model calls once the remaining budget falls below a reserve of the larger of 5 seconds and one tenth of the budget, so the index can still be published.

Evidence: src/neural/prepare.rs `publication_reserve` · tests/neural.rs::no_inference_is_admitted_when_the_budget_is_below_the_reserve, ::no_batch_is_admitted_below_the_publication_reserve

#### Scenario: Budget smaller than the reserve
- **WHEN** a caller runs preparation with a 4 second budget
- **THEN** the report is partial with reason `budget_exhausted`, no model call was made and the sources remain readable

### Requirement: A partition of a changed source is discarded
Preparation SHALL read only source versions already admitted by indexing and MUST NOT modify a source. A partition (the list of embedding inputs computed for one source version) whose source changed or was deleted before it is recorded MUST be discarded.

Evidence: src/neural/cache.rs `Engine::semantic_accept_partition` · tests/neural.rs::partition_computation_allows_source_writes_but_refuses_changed_or_deleted_inputs

#### Scenario: Source edited while it is being partitioned
- **WHEN** a source is replaced after preparation read it and before its partition is recorded
- **THEN** the partition for the old version is refused and the new version remains to be prepared

### Requirement: A query never starts preparation
Answering `search` or `context` SHALL NOT start preparation, and a path mentioned in a query MUST NOT admit or prepare anything. One store's preparation leaves every other store's semantic data unchanged.

Evidence: src/neural/driver.rs `Preparation::start` · tests/neural_retrieval.rs::another_stores_preparation_leaves_this_store_unchanged_and_a_path_mention_starts_no_work

#### Scenario: A query mentions a path while another store prepares
- **WHEN** a `context` query names a file path while a different store is being prepared
- **THEN** no preparation starts in the queried store and its semantic rows are unchanged

### Requirement: Vectors are cached by exact input and embedding function
The system SHALL key each cached vector by the exact text sent to the model and a digest of the profile's descriptor. A later preparation MUST make zero model calls for inputs already cached, including after a restart; identical inputs share one vector.

Evidence: src/neural/provider.rs `input_key` · tests/neural.rs::unchanged_restart_makes_zero_document_calls, ::exact_input_keys_are_the_rendered_card_and_nothing_else

#### Scenario: Unchanged second run
- **WHEN** preparation runs again over unchanged sources with the same profile
- **THEN** the report shows zero document calls and the same searchable coverage

### Requirement: An edit re-embeds only the inputs whose text changed
After a source is edited or renamed, preparation SHALL embed only the inputs whose text changed. Reverting a source to earlier content MUST reuse the retained vectors with zero model calls.

Evidence: src/neural/cache.rs `partition_is_current` · tests/neural.rs::edited_input_reembeds_only_its_units, ::retained_cache_revert_and_orphans_are_counted

#### Scenario: One file edited
- **WHEN** one source is edited and preparation runs again
- **THEN** only the inputs rendered from that source's changed units are embedded

#### Scenario: Edit reverted
- **WHEN** the edited source is restored to its earlier content and preparation runs again
- **THEN** no document call is made

### Requirement: Only a change to the embedding function re-embeds everything
A profile change that leaves the descriptor unchanged, such as its name or query template, SHALL re-embed nothing. A changed descriptor MUST embed under the new function while the earlier function's vectors stay in the cache.

Evidence: src/neural/provider.rs `FunctionDescriptor::digest` · tests/neural.rs::display_only_change_is_zero_calls, ::different_document_function_reembeds_and_retains_both

#### Scenario: Profile renamed
- **WHEN** only the profile's label changes and preparation runs again
- **THEN** the report shows zero document calls

#### Scenario: Different model
- **WHEN** preparation runs with a profile whose descriptor names another model
- **THEN** the inputs are embedded again and the cache holds the vectors of both functions

### Requirement: No worker is started when nothing needs embedding
Preparation SHALL NOT start the worker or open the model weights when every needed vector is already cached or no source yields an embedding input.

Evidence: src/neural/prepare/cli.rs `run_on_engine` · tests/neural.rs::cache_only_replay_and_mapping_changes_do_not_acquire_a_model, ::cache_only_preparation_never_opens_weights_but_missing_inputs_require_them

#### Scenario: Weights removed after preparation
- **WHEN** the model weights file is deleted and preparation runs over unchanged sources
- **THEN** the run completes with zero document calls

### Requirement: A source without embedding inputs is a completed empty partition
A source that yields no embedding input SHALL be recorded as a completed partition with zero units, which MUST be distinguishable from a source that has not been partitioned.

Evidence: src/neural/cache.rs `PartitionRecord` · tests/neural.rs::empty_file_is_a_completed_zero_unit_partition_not_missing_metadata, ::empty_or_uncarded_sources_prepare_without_a_provider

#### Scenario: Empty source file
- **WHEN** the only admitted source is empty and preparation completes
- **THEN** the audit status reports corpus `empty` with complete partition coverage and no worker was started

### Requirement: Model calls are bounded in size
The system SHALL send at most the profile's batch size of inputs per document call with one call outstanding, and commit the cache after each batch. An input over the profile's token limit MUST be refused with `input_too_large` before any model call.

Evidence: src/neural/provider.rs `check_document_batch` · tests/neural.rs::batches_are_bounded_and_identical_cards_share_one_vector, ::serving_limit_is_checked_before_any_model_work

#### Scenario: Nineteen distinct inputs with a batch size of eight
- **WHEN** sources that render nineteen distinct inputs are prepared with a batch size of eight
- **THEN** the report shows three document calls, of 8, 8 and 3 inputs

### Requirement: Returned vectors are validated before they are stored
A returned vector MUST have exactly the profile's dimension and only finite values. A batch with a short or non-finite vector, or from a worker serving another function, SHALL be refused with `provider_malformed` and nothing from it is written.

Evidence: src/neural/provider.rs `validate_vector` · tests/neural.rs::short_and_nonfinite_vectors_preserve_valid_data, ::wrong_profile_provider_is_refused_before_any_cache_write

#### Scenario: Worker returns a malformed vector
- **WHEN** the worker returns a vector that is too short or contains a non-finite value
- **THEN** the run stops with `provider_malformed`, that batch is not cached, and earlier valid data and the published index are unchanged

### Requirement: The vector cache has a byte cap and never evicts
The system SHALL stop preparation with `cache_full` before writing a batch that would take the vector cache over its cap (2 GiB per store by default), and MUST NOT evict valid rows to make room. A later run with a larger cap resumes from the kept rows.

Evidence: src/neural/cache.rs `Engine::semantic_cache_commit` · tests/neural.rs::disk_cap_stops_with_cache_full_and_preserves_valid_data

#### Scenario: Cap reached
- **WHEN** a ninth one-input source would cross a cap that fits eight vectors
- **THEN** the run is partial with reason `cache_full`, the first eight vectors are cached and searchable, and the status names the cap

#### Scenario: Cap raised
- **WHEN** the operator reruns preparation with a larger cap
- **THEN** only the remaining input is embedded

### Requirement: The cache cap is set per run and judged on stored bytes
The cap SHALL be settable with `semantic prepare --cache-cap BYTES` and `mcp --semantic-cache-cap BYTES` (at least 1), and MUST be judged on the actual stored row lengths, whatever total an earlier binary recorded.

Evidence: src/neural/cache.rs `Engine::semantic_begin_run` · tests/neural.rs::the_cache_cap_counts_actual_rows_whatever_total_an_older_binary_recorded; src/mcp.rs::the_owners_preparation_stops_at_the_operators_cache_cap

#### Scenario: Owner launched with a small cap
- **WHEN** an MCP owner launched with `--semantic-cache-cap` prepares more vectors than the cap holds
- **THEN** its preparation pauses with reason `cache_full`

### Requirement: Priority paths are prepared first without starving the rest
A caller MAY name up to 16 workspace-relative files or subtrees to prepare first, with `semantic prepare --priority PATH` or `priority_paths` on the MCP `index` actions `prepare` and `maintain`. Priority work SHALL alternate with the ordinary walk, and it only reorders sources already admitted.

Evidence: src/neural/prepare/order.rs `SourceOrder` · tests/neural.rs::progressive_cli_priority_and_background_publish_before_the_corpus_is_partitioned

#### Scenario: Priority subtree becomes searchable first
- **WHEN** preparation is started with one priority subtree and cancelled after its first waves
- **THEN** sources of the priority subtree and of the ordinary walk are both searchable while most sources are still unpartitioned

### Requirement: Invalid priority lists are refused
A request with more than 16 priority paths, a path that escapes the workspace, a value that is not an array of strings, or `priority_paths` without `prepare` or `maintain` MUST be refused with `invalid_argument` and start nothing.

Evidence: src/neural/prepare.rs `validate_priority_paths` · tests/neural_retrieval.rs::progressive_bootstrap_serves_priority_before_the_unprepared_tail_and_resumes

#### Scenario: Escaping path
- **WHEN** an MCP client calls `index` with `{"semantic":"prepare","priority_paths":["../escape"]}`
- **THEN** the call returns `invalid_argument` and no preparation starts

### Requirement: Committed coverage is published even when a run stops early
The system SHALL publish cached vectors of current sources as an index generation (the on-disk search index for one profile, under the store's `semantic/` directory). Each run MUST publish committed but unpublished coverage before it admits new model calls, and again after it commits new vectors.

Evidence: src/neural/prepare.rs `publish` · tests/neural.rs::every_run_publishes_pending_coverage_before_admitting_new_inference, ::partial_prepare_reports_corpus_coverage_separately_from_run_counters

#### Scenario: Interrupted run is still searchable
- **WHEN** a preparation run stops after committing some batches
- **THEN** a generation covering those vectors is published and the status counts them as searchable

### Requirement: A generation is served only after it validates
A generation SHALL be served only after its manifest, the hashes of its files, its profile identity and its vector dimension validate. A missing, damaged or mismatched generation MUST be reported unavailable with a reason and is never trusted by directory name.

Evidence: src/neural/index.rs `validate_generation_with` · src/neural/index.rs::a_built_generation_validates_and_a_tampered_one_refuses, ::a_missing_generation_names_its_reason

#### Scenario: Tampered index file
- **WHEN** a published index file is modified on disk
- **THEN** the audit status reports the index unavailable with a reason and zero searchable units

### Requirement: A failed publication is reported and keeps the vectors
When publication cannot finish, because of the budget, a cancellation or a size limit, the report SHALL say the index was not published and why, and the committed vectors MUST stay cached.

Evidence: src/neural/prepare/cli.rs `finalize` · tests/neural.rs::publication_cut_off_by_the_budget_records_its_reason_and_keeps_the_vectors; src/neural/index.rs::oversized_publication_preserves_the_previous_generation

#### Scenario: Budget ends during publication
- **WHEN** the budget expires while the index is being published
- **THEN** the run is partial with `budget_exhausted`, the report shows `index_published` false with the reason, and the vectors are still cached

#### Scenario: Publication over a size limit
- **WHEN** a publication would exceed the index size limit
- **THEN** it is refused with `resource_limit` and the previously published generation is kept

### Requirement: The index is rebuilt from the cache without model calls
The index generation SHALL be derived data. `foundry repair-index`, and a preparation that finds the generation missing or damaged, MUST republish it from cached vectors with zero document calls.

Evidence: src/neural/index.rs `Engine::publish_plan` · tests/neural.rs::repair_index_rebuilds_the_semantic_generation_with_zero_calls, ::f16_rebuild_from_f32_cache_is_zero_calls

#### Scenario: Repair after index corruption
- **WHEN** the published index file is corrupted and the operator runs `foundry repair-index`
- **THEN** the semantic generation is rebuilt, the status shows the index available again, and no document call was made

### Requirement: An older generation format is unavailable until republished
A generation written in an earlier on-disk format SHALL be reported unavailable by name and never served. An explicit preparation MUST republish it from the cache with zero document calls.

Evidence: src/neural/index.rs `GENERATION_VERSION` · tests/neural_retrieval.rs::a_v1_generation_is_unavailable_by_name_and_prepare_republishes_it_without_document_calls

#### Scenario: Store carries an old-format generation
- **WHEN** a caller queries a store whose generation predates the current format
- **THEN** the answer falls back by name, and after `semantic prepare` semantic answers return with no document call spent

### Requirement: Data from an older source-unit grammar is kept and refit only on request
When the recorded recipe uses an older source-unit grammar, the system SHALL keep its partitions, generation and cache, serve none of them, and refit them only on an explicit `semantic prepare`, which MUST reuse every cached vector whose input text is unchanged.

Evidence: src/neural/partition.rs `recipe_uses_current_units` · tests/neural_retrieval.rs::unit_grammar_migration_retains_old_state_then_refits_on_explicit_prepare

#### Scenario: Store prepared under the previous grammar
- **WHEN** an operator runs `foundry repair-index` and then `foundry semantic prepare` on such a store
- **THEN** the repair does not republish the old generation, and the preparation refits every source while reusing unchanged cached inputs

### Requirement: Each profile has its own generation
The system SHALL keep one generation per embedding function and serve it only to a profile with the same function digest, recipe and dimension. Preparing with another profile MUST build a separate generation without purging the earlier one.

Evidence: src/neural/prepare/cli.rs `begin` · tests/neural.rs::profile_change_across_restart_refuses_old_generation_and_restores

#### Scenario: Second profile prepared
- **WHEN** a store prepared with one profile is prepared with a profile for another model
- **THEN** two generation directories exist and the cache holds both functions' vectors

### Requirement: A store prepared for another profile is never served
A query made with a profile the store was not prepared for SHALL fall back with `profile_mismatch` before any query embedding is spent.

Evidence: src/neural/query.rs `DenseIndex::load` · tests/neural_retrieval.rs::a_store_prepared_for_another_profile_is_named_unavailable_and_baseline_is_intact

#### Scenario: Serving with a different profile
- **WHEN** an owner serves a store with a profile whose model identity differs from the one the store was prepared with
- **THEN** `context` returns the baseline paths with `semantic:fallback:profile_mismatch` and makes no query embedding call

### Requirement: Semantic files are written and removed only inside the opened store
The system SHALL do every semantic file write, rename and removal relative to the store directory it opened, without following symbolic links. When `semantic/` or a generation directory is a symbolic link, publication and purge MUST fail with `repair_path_conflict`.

Evidence: src/neural/anchor.rs `Dir` · tests/neural.rs::purge_and_publication_refuse_a_symlinked_semantic_root, ::purge_and_publication_follow_the_bound_store_not_a_substituted_ancestor

#### Scenario: Semantic directory replaced by a link
- **WHEN** `semantic/` inside the store is a symbolic link to an outside directory and the operator runs `foundry semantic purge`
- **THEN** the command fails with `repair_path_conflict` and the outside directory is unchanged

#### Scenario: Ancestor path replaced after the store was opened
- **WHEN** a directory above the store is renamed and replaced by a link to another tree while the store is open
- **THEN** purge and publication act on the opened store and the other tree is untouched

### Requirement: Every preparation stop is recorded and resumable
The system SHALL record how each run ended: `stopped` when complete, `paused` with a reason code otherwise. A stop MUST NOT roll back committed work, nothing is retried silently, and a later explicit preparation embeds only what is still missing.

Evidence: src/neural/prepare/cli.rs `finalize` · tests/neural.rs::a_provider_timeout_stops_preparation_with_committed_counts_intact, ::interrupt_before_and_after_cache_commit

#### Scenario: Worker times out on the second batch
- **WHEN** the second document call times out
- **THEN** the report is partial with `provider_timeout`, the status shows state `paused` with that code as the last error, and a rerun embeds only the remainder

### Requirement: Stop reasons come from a fixed set of codes
A recorded stop reason SHALL be one of `budget_exhausted`, `cache_full`, `cancelled`, `deadline_exceeded`, `profile_invalid`, `profile_unsupported`, `isolation_unavailable`, `provider_busy`, `provider_timeout`, `provider_exited`, `provider_malformed`, `resource_limit`, `input_too_large`, `index_unavailable`, `repair_path_conflict`, `partition_invalid` or `partition_worker_failed`; anything else is recorded as `internal`.

Evidence: src/neural/prepare/cli.rs `lifetime_code` · no test found

#### Scenario: Unclassified failure
- **WHEN** a preparation run fails with an error outside the listed codes
- **THEN** the status shows the last error code `internal`

### Requirement: Cancelling a preparation run keeps committed work
A caller's cancellation SHALL reach profile verification, the model call in flight and publication, and stop the run with `cancelled`. Batches committed before it MUST remain cached.

Evidence: src/neural/prepare/cli.rs `halt` · tests/neural.rs::caller_cancellation_reaches_the_provider_call, ::cancelled_partition_run_leaves_partial_census

#### Scenario: Interrupt during a model call
- **WHEN** the operator interrupts `foundry semantic prepare` while a batch is being embedded
- **THEN** the run ends with reason `cancelled` and no further model call is made

### Requirement: An MCP owner starts one resident worker before serving
An MCP server launched with `--semantic-profile FILE` SHALL verify the profile and start exactly one embedding worker before it serves requests; no model load happens behind a query. `search` and `context` are then served from that one worker.

Evidence: src/mcp/semantic.rs `semantic_slot_reserved` · tests/neural_retrieval.rs::the_mcp_owner_serves_semantic_context_and_search_from_one_resident_runtime

#### Scenario: Owner with a ready profile
- **WHEN** a client calls `context` and then `search` with a query that names no identifier on an owner whose worker started
- **THEN** both responses carry `semantic:ready` and semantic evidence

### Requirement: A refused worker start leaves the server on baseline with the reason
When the worker start is refused or fails, the MCP server SHALL keep serving baseline answers, name the reason as `semantic:fallback:<reason>` in every `search` and `context` header, and MUST NOT retry the start during the session.

Evidence: src/mcp/semantic.rs `plan_semantic` · tests/neural_retrieval.rs::the_mcp_owner_reports_a_refused_worker_by_name_and_keeps_serving_baseline

#### Scenario: Worker start refused
- **WHEN** an MCP owner is launched with a profile whose worker start is refused for isolation
- **THEN** `context` returns baseline results with a header word beginning `semantic:fallback:isolation_unavailable`

### Requirement: A worker that dies stays named unavailable
When the worker exits during a query, the request SHALL fall back with `provider_exited`. Every later request MUST fall back the same way, because nothing restarts the worker behind a query.

Evidence: src/neural/query/runtime.rs `QueryRuntime::status_word` · tests/neural_retrieval.rs::a_worker_dying_mid_query_falls_back_by_name_and_stays_named_unavailable

#### Scenario: Worker dies during a query
- **WHEN** the worker process exits while embedding a query
- **THEN** that response and the following ones are baseline answers with `semantic:fallback:provider_exited`

### Requirement: The MCP index tool controls preparation
The MCP `index` tool SHALL accept `semantic` with the value `prepare`, `maintain` or `pause` to control preparation of the primary root, do only that, and return at once with `{"semantic":{"state":…,"reason":…}}`. The shared HTTP owner behaves the same.

Evidence: src/mcp/tools.rs `index_semantic`; src/neural/driver.rs `brief` · tests/neural_retrieval.rs::the_shared_http_owner_prepares_progressively_too, ::index_semantic_validates_its_arguments_and_names_a_missing_runtime

#### Scenario: Prepare through MCP
- **WHEN** a client calls `index` with `{"semantic":"prepare"}` on an owner whose worker started
- **THEN** the call returns immediately with the state, and `status` later shows the missing units reaching zero

#### Scenario: Pause with nothing running
- **WHEN** a client calls `index` with `{"semantic":"pause"}` and no preparation is running
- **THEN** the reply is `{"semantic":{"state":"stopped","reason":null}}`

### Requirement: Invalid semantic index arguments are refused
An `index` call MUST be refused with `invalid_argument`, with nothing started, when `semantic` is combined with `root` or `scip`, is `null` or any value other than the three actions, or carries an out-of-range `timeout_ms`.

Evidence: src/mcp/tools.rs `index` · tests/neural_retrieval.rs::index_semantic_validates_its_arguments_and_names_a_missing_runtime

#### Scenario: Semantic combined with a root
- **WHEN** a client calls `index` with `{"semantic":"prepare","root":"primary"}`
- **THEN** the call returns `invalid_argument` and no preparation starts

#### Scenario: Unknown action
- **WHEN** a client calls `index` with `{"semantic":"resume"}`
- **THEN** the call returns `invalid_argument`

### Requirement: Semantic index actions need a started worker
An `index` semantic action SHALL be refused with `semantic_unavailable` when the owner serves no semantic profile or its worker did not start; in the second case the message names the fallback reason.

Evidence: src/mcp/tools.rs `index_semantic` · tests/neural_retrieval.rs::index_semantic_validates_its_arguments_and_names_a_missing_runtime

#### Scenario: No profile configured
- **WHEN** a client calls `index` with `{"semantic":"prepare"}` on an owner started without `--semantic-profile`
- **THEN** the call returns `semantic_unavailable`

#### Scenario: Worker start was refused
- **WHEN** a client calls `index` with `{"semantic":"prepare"}` on an owner whose worker start was refused for isolation
- **THEN** the call returns `semantic_unavailable` and the message contains `isolation_unavailable`

### Requirement: Prepare is refused while an earlier model call still runs
`prepare` and `maintain` MUST be refused with `provider_busy`, with nothing started or queued, while a model call whose caller already timed out still occupies the worker.

Evidence: src/neural/driver.rs `Preparation::start` · tests/neural_retrieval.rs::server_inference_outliving_a_client_timeout_keeps_the_slot_for_queries_and_prepare

#### Scenario: Prepare after a stalled query
- **WHEN** a query's embedding outlives its time limit and a client calls `index` with `{"semantic":"prepare"}` while it still runs
- **THEN** the call returns `provider_busy`, and the same call succeeds once the earlier call has ended

### Requirement: Preparation never starts or resumes on its own
The system SHALL start preparation only on an explicit request: `foundry semantic prepare`, an MCP `index` semantic action, or the launch flag `--semantic-maintain`. Opening a store or starting an MCP owner MUST NOT resume an interrupted run.

Evidence: src/neural/driver.rs `Preparation::start` · tests/neural_retrieval.rs::a_restarted_owner_never_resumes_and_an_unchanged_prepare_makes_zero_document_calls

#### Scenario: Owner restarted after an interrupted run
- **WHEN** an MCP owner is restarted over a store whose preparation was interrupted
- **THEN** no document call is made until a client asks for `prepare`

### Requirement: An exited owner's running state reads as stopped
A `running` preparation state left behind by an owner that exited SHALL read back as `stopped`, never as `running`. When the row records no last error, the last error SHALL read `interrupted`; an error already recorded is kept.

Evidence: src/neural/cache.rs `Engine::semantic_state` · tests/neural.rs::status_names_the_workspace_and_reads_a_dead_owners_running_state_as_stopped

#### Scenario: Stale running row
- **WHEN** the stored state says `running` and no owner is preparing
- **THEN** `foundry semantic status` shows state `stopped` with the last error code `interrupted`

### Requirement: Pause lets the batch in flight finish and admits no new one
On `pause` the system SHALL admit no new batch, let the batch in flight finish, commit and publish it when valid, and report state `paused` with reason `paused`. A later `prepare` MUST resume without embedding any input twice.

Evidence: src/neural/driver.rs `Preparation::pause` · tests/neural_retrieval.rs::pause_admits_no_new_batch_and_commits_the_batch_in_flight

#### Scenario: Pause during a batch
- **WHEN** a client pauses while the first batch is being embedded
- **THEN** the reply is `{"semantic":{"state":"paused","reason":"paused"}}`, that batch becomes searchable, and no further batch starts until `prepare` is called again

### Requirement: Shutdown drops the uncommitted call and stops the worker first
On owner shutdown or end of input the system SHALL discard the uncommitted model call, record a stop that is never `running`, and stop the worker before it releases the store.

Evidence: src/neural/driver.rs `drive` · tests/neural_retrieval.rs::eof_mid_batch_keeps_commits_discards_the_call_and_stops_the_worker; src/mcp.rs::shutdown_returns_only_after_the_resident_worker_is_gone

#### Scenario: Client disconnects mid-batch
- **WHEN** the client closes the connection while a batch is in the worker
- **THEN** another process that tries to open the store gets `store_busy` until the worker is gone, and the reopened store shows state `paused` with the earlier batch committed

### Requirement: One model call runs at a time and none is queued
The system SHALL run at most one model call per worker across queries and preparation batches and MUST NOT queue model work. A query that finds the worker held by an earlier query falls back with `provider_busy`.

Evidence: src/neural/query/runtime.rs `QueryRuntime::dispatch_documents` · tests/neural_retrieval.rs::one_model_call_is_ever_outstanding_across_queries_and_document_batches

#### Scenario: Query after a stalled query
- **WHEN** one query's embedding outlives its time limit and a second query arrives while that call still runs
- **THEN** the second response is the baseline answer with `semantic:fallback:provider_busy` and no second model call was queued

### Requirement: A query goes before background batches
A preparation batch SHALL NOT be admitted while a query is being dispatched. A query that finds the worker busy with a preparation batch MUST wait for it only up to the query's own time limit.

Evidence: src/neural/query/runtime.rs `QueryRuntime::claim_query_slot` · tests/neural_retrieval.rs::a_query_registered_during_a_document_admission_wins_the_model_slot; src/neural/query/runtime.rs::a_query_waits_for_the_document_batch_and_gets_the_model

#### Scenario: Query arrives as a batch is being admitted
- **WHEN** a query registers while a preparation batch is about to be admitted
- **THEN** the batch is refused, nothing is queued, and the query is embedded

### Requirement: A refused background batch pauses preparation
When the worker is occupied and a preparation batch cannot be admitted, the system SHALL pause preparation with reason `provider_busy` and MUST NOT queue the batch.

Evidence: src/neural/driver.rs `Run::embed` · src/mcp.rs::a_refused_document_admission_pauses_with_provider_busy_and_queues_nothing

#### Scenario: Worker held by a query
- **WHEN** the owner's preparation selects a batch while a query's model call holds the worker
- **THEN** preparation pauses with reason `provider_busy` and the batch is not sent later on its own

### Requirement: Background preparation leaves foreground operations serviceable
While the MCP owner prepares, `search`, `context`, `status` and source `index` SHALL remain answerable: a model call MUST hold neither the store's operation slot nor a database transaction.

Evidence: src/neural/driver.rs `Owner::try_primary` · tests/neural_retrieval.rs::a_slow_document_call_leaves_source_status_and_index_operations_serviceable; src/mcp.rs::inference_holds_no_engine_slot_and_no_transaction

#### Scenario: Tools called during a slow document call
- **WHEN** a client calls `search`, `status` and `index` while a document batch is still in the worker
- **THEN** each call returns without waiting for the batch to finish

### Requirement: Batches are small while the owner serves foreground requests
For 60 seconds after a foreground operation the owner's preparation SHALL embed at most 2 inputs per call, and the profile's batch size otherwise. Reading `status` MUST NOT count as a foreground operation.

Evidence: src/neural/driver.rs `FOREGROUND_BATCH`, `FOREGROUND_WINDOW` · src/neural/driver.rs::document_batches_are_small_while_the_owner_serves_foreground_operations; tests/neural_retrieval.rs::watching_wakes_continuous_semantics_and_status_does_not_shrink_batches

#### Scenario: Status polling during preparation
- **WHEN** a client polls `status` repeatedly while the owner prepares
- **THEN** the next batch is larger than 2 inputs

### Requirement: A model failure stops owner preparation by name
When the worker dies, returns a malformed reply or times out during the owner's preparation, the system SHALL pause with the matching reason code, commit nothing from the failed batch, keep earlier batches searchable and keep answering other tools.

Evidence: src/neural/driver.rs `Run::failed` · tests/neural_retrieval.rs::model_failures_stop_preparation_by_name_and_never_wedge_foreground_operations

#### Scenario: Worker killed on the second batch
- **WHEN** the worker exits during the second document call
- **THEN** `status` shows `semantic.state` `paused` with reason `provider_exited` and `provider.state` `failed`, the first batch is still searchable, and `search` keeps returning results

### Requirement: Continuous maintenance is explicit
The system SHALL keep vectors current continuously only when asked, by the MCP `index` action `{"semantic":"maintain"}` or the launch flag `--semantic-maintain`. It then waits in state `waiting` when caught up and prepares only changed sources. `pause` ends this mode.

Evidence: src/neural/driver.rs `Preparation::maintain` · tests/neural_retrieval.rs::continuous_maintenance_selects_edits_and_reuses_reverts_then_pauses_and_restarts

#### Scenario: Edit while maintaining
- **WHEN** maintenance has caught up and one source is edited and re-indexed
- **THEN** `status` returns to `semantic.state` `waiting` with no pending paths after exactly one more source was selected and one more document call was made

### Requirement: Maintenance follows file changes only when the owner watches
Continuous maintenance SHALL act on source changes once they are accepted into the store. A filesystem edit MUST first be accepted by the owner's own watcher (`--watch`) or by a client re-indexing.

Evidence: src/neural/work.rs `Lane`, `Wake` · tests/neural_retrieval.rs::watching_wakes_continuous_semantics_and_status_does_not_shrink_batches, ::continuous_semantics_progresses_during_filesystem_traffic_and_converges

#### Scenario: Watched file created
- **WHEN** an owner launched with `--watch` and `--semantic-maintain` sees a new source file appear
- **THEN** the new source becomes prepared without any client request

### Requirement: A source changed during its own batch stays pending
A source that changes while its batch is being embedded, or while preparation is paused, SHALL stay pending and MUST be prepared in its new version by the next maintenance pass.

Evidence: src/neural/work.rs `Lane::Semantic` · tests/neural_retrieval.rs::continuous_edit_during_inference_and_pause_keep_the_new_version_pending

#### Scenario: Edit during inference, then pause
- **WHEN** a source is edited while its batch runs, the client pauses, and later calls `maintain`
- **THEN** `status` shows pending work while paused and no pending paths after maintenance catches up

### Requirement: Launching with continuous maintenance needs a started worker
An MCP launch with `--semantic-maintain` SHALL require `--semantic-profile`, and MUST fail at startup with `semantic_unavailable` when the worker did not start.

Evidence: src/mcp/startup.rs `open_owner`; src/adapter_cli.rs `AdapterCommand::Mcp` · no test found

#### Scenario: Maintain flag with a refused worker
- **WHEN** an owner is launched with `--semantic-profile FILE --semantic-maintain` but without `--development-isolation`
- **THEN** the launch fails with `semantic_unavailable`

### Requirement: Preparation and purge need the store's single owner
`foundry semantic prepare` and `foundry semantic purge` SHALL run only as the sole owner of the store. While an MCP owner or another command holds the store they MUST fail with `store_busy` and change nothing.

Evidence: src/neural/prepare/cli.rs `run` · tests/neural_retrieval.rs::a_second_writer_is_store_busy_while_the_owner_prepares

#### Scenario: CLI prepare beside a serving owner
- **WHEN** an MCP owner is preparing a store and a caller runs `foundry --store STORE semantic prepare …` against it
- **THEN** the CLI command fails with `store_busy` and the owner's preparation continues

### Requirement: Only a query without an anchor uses the model
The system SHALL use semantic retrieval only for a query without an anchor (an identifier or path the query names that the lexical index can locate directly). A query with an anchor MUST make no model call and get exactly the answer it would get without a profile.

Evidence: src/mcp/semantic.rs `semantic_anchored` · tests/neural_retrieval.rs::an_anchored_query_never_calls_the_model_and_is_served_as_without_a_profile

#### Scenario: Query names a defined symbol
- **WHEN** a caller with a ready profile asks `context` about a query that names an indexed function
- **THEN** the response is byte-identical to the answer without a profile and no query embedding was made

### Requirement: An anchored CLI query starts no worker
On the CLI, a `search` or `context` whose query has an anchor SHALL NOT open the profile, hash model files or start a worker. A search restricted with `--path` judges the anchor inside that path.

Evidence: src/mcp/semantic.rs `cli_semantic_slot` · src/mcp/semantic.rs::cli_semantic_startup_uses_request_anchor_scope_before_acquiring_a_provider

#### Scenario: Anchored query with a missing profile file
- **WHEN** a caller runs CLI `search` for a backticked identifier with `--semantic-profile` pointing at a file that does not exist
- **THEN** the search succeeds as the baseline, because the profile was never opened

### Requirement: A CLI command waits for its worker to stop
A CLI `search` or `context` that started a worker SHALL wait until that worker has been stopped and reaped before the command exits, on success and on error.

Evidence: src/mcp/semantic.rs `CliSemanticSlot` · src/mcp/semantic.rs::cli_slot_waits_for_provider_cleanup_on_success_and_error

#### Scenario: Command ends after a semantic query
- **WHEN** a CLI `context` with a profile finishes, successfully or with an error
- **THEN** no embedding worker process is left running afterwards

### Requirement: The behavior-context option does not change model use
Switching `--experimental-behavior-context` on or off SHALL NOT change which queries call the model, nor the order of semantic evidence.

Evidence: src/store/context.rs `Engine::context_candidates_with` · tests/neural_retrieval.rs::experimental_behavior_does_not_change_semantic_model_admission, ::lexical_behavior_never_changes_dense_placement_across_representations_and_coverage

#### Scenario: Option toggled
- **WHEN** the same queries are asked with the option on and off
- **THEN** the same queries spend a query embedding and semantic items keep their order

### Requirement: Semantic evidence is placed first in similarity order
For a query without an anchor the system SHALL place the units found by vector similarity first, nearest first, followed by the lexical candidates in their ordinary order. The same request against unchanged data MUST deliver the same order.

Evidence: src/store/semantic_search.rs `Engine::search_candidates_semantic` · tests/neural_retrieval.rs::dense_units_come_first_in_similarity_order_then_the_lexical_ones_in_todays_order, ::repeated_semantic_requests_deliver_the_same_order

#### Scenario: Vocabulary-gap question
- **WHEN** a caller asks a question whose words do not occur in the relevant source
- **THEN** the semantically nearest unit is the first item of the response, ahead of the lexical candidates

### Requirement: A unit appears once
A unit found both by similarity and lexically SHALL appear once, at its similarity position. A definition split across several index documents MUST count as one result.

Evidence: src/store/semantic_search.rs `Engine::search_candidates_semantic` · tests/neural_retrieval.rs::a_unit_both_dense_and_lexical_is_placed_once_with_its_label_after_the_tag, ::a_split_definition_is_one_result_beside_a_second_definition_in_its_file

#### Scenario: Unit matched both ways
- **WHEN** a unit is among the nearest vectors and also a lexical candidate
- **THEN** it appears once in the response, at its similarity position, with its own label

### Requirement: The similarity window and its expansion are bounded
A request SHALL take at most the 64 nearest vectors and expand them to at most 4096 source locations, shared fairly between the hits. The ordinary per-file cap and result limit MUST apply to the combined list.

Evidence: src/neural/query/provenance.rs `DenseWindow::bounded_units` · src/neural/query/provenance.rs::ordinary_provenance_is_bounded_fair_filtered_and_cancellable; tests/neural_retrieval.rs::capped_dense_units_are_followed_by_a_known_lexical_only_candidate_in_exact_order

#### Scenario: Many nearest units in one file
- **WHEN** most of the nearest vectors belong to one file
- **THEN** that file's items stop at the per-file cap and a lexical-only candidate from another file follows them

#### Scenario: Shared inputs name very many locations
- **WHEN** the nearest vectors stand for more than 4096 source locations
- **THEN** only 4096 locations are examined, taken in turn from each hit

### Requirement: A truncated expansion is disclosed
When the location bound truncates the expansion, the response header SHALL show `candidates:full`, the same word the lexical path uses when it stops examining candidates.

Evidence: src/store/semantic_search.rs `Engine::search_candidates_semantic` · no test found

#### Scenario: Expansion truncated
- **WHEN** a semantic request's nearest vectors stand for more than 4096 source locations
- **THEN** the header shows `candidates:full`

### Requirement: Context marks semantic items
In a `context` response the system SHALL mark every item placed by semantic retrieval with the tag `[semantic]` directly after its line range and before its own label. An item that does not fit whole takes the ordinary signature form and MUST stay tagged.

Evidence: src/response.rs `SEMANTIC_TAG`, `rendered_form` · tests/neural_retrieval.rs::a_dense_unit_that_does_not_fit_takes_its_signature_form_still_tagged

#### Scenario: Context item from semantic retrieval
- **WHEN** a `context` response includes a unit placed by semantic retrieval
- **THEN** its item line shows `[semantic]` after the line range

### Requirement: Search returns locators without the tag
A `search` response returns locators, so the system MUST NOT emit the `[semantic]` tag there; a hit found only by similarity SHALL carry the label `semantic`.

Evidence: src/roots.rs `merge_search` · tests/neural_retrieval.rs::search_returns_locators_and_never_a_selection_tag

#### Scenario: Search hit from semantic retrieval
- **WHEN** a `search` response includes a hit found only by similarity
- **THEN** the locator is labelled `semantic`, it is placed first, and the text contains no `[semantic]` tag

### Requirement: Semantic items carry exact source bytes
A semantic item SHALL carry a normal source handle and the exact bytes of its range, including CRLF line endings, multibyte characters and lines that look like code fences.

Evidence: src/store/semantic_search.rs `dense_only_item` · tests/neural_retrieval.rs::semantic_items_keep_crlf_multibyte_and_fence_like_bytes_exact

#### Scenario: CRLF source
- **WHEN** a semantic item comes from a source with CRLF line endings and multibyte text
- **THEN** its body equals the bytes its handle names, carriage returns kept

### Requirement: A semantic response names its coverage as ready or partial
When semantic retrieval contributed, the header SHALL carry `semantic:ready` only if the served generation covers every eligible unit; otherwise it MUST carry `semantic:partial`. Partial coverage is still used beside the lexical candidates.

Evidence: src/neural/query/provenance.rs `DenseWindow::coverage_at` · tests/neural_retrieval.rs::a_fully_partitioned_but_partly_embedded_generation_is_partial_not_ready, ::partial_coverage_serves_prepared_vectors_beside_baseline_candidates_and_says_so

#### Scenario: Preparation stopped early
- **WHEN** only part of the eligible units were embedded and a caller asks a question without an anchor
- **THEN** the header says `semantic:partial` and prepared units appear tagged beside lexical candidates

### Requirement: Ready requires the current source revision
`semantic:ready` SHALL be reported only when the generation was published at the same source revision that the response's own final read saw; a source committed since then MUST turn the word to `partial`.

Evidence: src/neural/query/provenance.rs `DenseWindow::complete_at` · tests/neural_retrieval.rs::a_source_committed_before_the_final_read_makes_the_context_word_partial

#### Scenario: Source committed after preparation completed
- **WHEN** a source is indexed after a complete generation was published and a caller asks a question without an anchor
- **THEN** the header carries the new source revision with `semantic:partial`

### Requirement: Context moves from baseline to partial to ready as preparation proceeds
While nothing is published a `context` answer SHALL be the baseline with a `fallback:` word; once some coverage is published it MUST use it and say `partial`; once coverage is complete it says `ready`.

Evidence: src/mcp/semantic.rs `context_primary_with_options` · tests/neural_retrieval.rs::context_is_baseline_while_preparing_then_partial_then_ready_and_an_edit_reembeds_only_itself

#### Scenario: Asking during preparation
- **WHEN** a client asks the same question before the first batch, after a pause, and after preparation completes
- **THEN** the header word is a `fallback:` reason, then `partial`, then `ready`

### Requirement: Any semantic failure falls back to the baseline answer by name
When a query cannot be served semantically the system SHALL return the baseline answer and name the reason as `semantic:fallback:<code>`; a semantic failure MUST NOT fail the request. Codes include `provider_exited`, `provider_malformed`, `provider_timeout`, `provider_busy` and `cancelled`.

Evidence: src/neural/query.rs `Fallback` · tests/neural_retrieval.rs::provider_failures_fall_back_by_name_with_baseline_results

#### Scenario: Worker returns a malformed query vector
- **WHEN** the worker returns a vector of the wrong length for a query
- **THEN** `search` and `context` return the baseline paths with a header word beginning `semantic:fallback:provider_malformed`

### Requirement: A fallback reason cannot forge a header segment
The fallback word SHALL be a single line of at most 120 characters after `fallback:`, with control characters and the header separator removed, so text from a worker MUST NOT be able to add another header segment.

Evidence: src/neural/query.rs `fallback_word` · tests/neural_retrieval.rs::a_refused_provider_start_is_the_named_fallback_of_every_request

#### Scenario: Refusal message in the header
- **WHEN** a worker start is refused with a message and a caller asks `context`
- **THEN** the header word begins `semantic:fallback:isolation_unavailable` and contains no header separator

### Requirement: An unprepared store falls back before any embedding
A store with nothing prepared for the profile SHALL fall back with `semantic_unprepared`, and MUST NOT spend a query embedding.

Evidence: src/neural/query.rs `DenseIndex::load` · tests/neural_retrieval.rs::without_a_usable_profile_cli_and_mcp_answers_are_the_plain_baseline_byte_for_byte

#### Scenario: Store never prepared
- **WHEN** an MCP owner with a working profile serves a store that was never prepared
- **THEN** responses equal the baseline except for the word `semantic:fallback:semantic_unprepared`, and no query embedding is made

### Requirement: A semantic request spends exactly one model call
A semantic request SHALL make one model call, the embedding of the query, and no other. The index MUST be loaded once and reused across requests until a new generation is published.

Evidence: src/neural/query/runtime.rs `QueryRuntime::window` · tests/neural_retrieval.rs::the_normal_path_spends_one_query_embedding_per_request_and_no_other_model_call, ::cold_and_warm_queries_load_the_index_once_and_spend_one_embedding_each

#### Scenario: Two requests in a row
- **WHEN** a caller asks two questions without an anchor
- **THEN** two query embeddings are made in total and the index is loaded once

### Requirement: The query embedding has a time limit
The query embedding SHALL wait no longer than the earlier of 1500 ms and half of the time left to the request's read deadline, then fall back with `provider_timeout`. A request whose deadline has passed MUST make no model call.

Evidence: src/neural/query.rs `QUERY_CEILING` · tests/neural_retrieval.rs::the_query_embedding_waits_at_most_half_the_remaining_read_deadline, ::a_stalled_provider_is_cut_at_the_ceiling_and_keeps_its_slot_busy_until_it_finishes

#### Scenario: Worker stalls on a query
- **WHEN** the worker takes longer than the limit to embed a query
- **THEN** the response is the baseline answer with `semantic:fallback:provider_timeout`

### Requirement: A request that is running out of time still delivers the baseline
When the query embedding is cut off by the request's own deadline, the system SHALL still complete the baseline retrieval and deliver it, with the fallback named, before that deadline.

Evidence: src/neural/query/runtime.rs `QueryRuntime::embed` · tests/neural_retrieval.rs::an_expiring_request_still_delivers_the_baseline_with_the_named_fallback

#### Scenario: Short deadline
- **WHEN** a request with little time left asks a question without an anchor and the worker is slow
- **THEN** the caller receives the baseline answer with a `fallback:` word instead of a deadline error

### Requirement: An oversized query is refused before any model call
A query whose text, rendered with the query template, exceeds 2048 model tokens SHALL be refused with `input_too_large` before any model call, and the request falls back to the baseline.

Evidence: src/neural/query.rs `tokenize_query` · tests/neural.rs::serving_limit_is_checked_before_any_model_work

#### Scenario: Query of 2049 tokens
- **WHEN** a query renders to 2049 model tokens
- **THEN** it is refused with `input_too_large`, while 2048 tokens pass

### Requirement: Vectors never deliver stale source
The system SHALL check each semantic candidate against the current source in the response's final read: its recorded source hash must be current and its range inside the source. A failing candidate MUST be dropped and counted in the header's `stale:` count.

Evidence: src/store/semantic_search.rs `current_dense` · tests/neural_retrieval.rs::a_source_edit_never_serves_stale_bytes_and_reprepare_embeds_only_the_edit

#### Scenario: Prepared file edited
- **WHEN** a prepared source is edited and re-indexed and a caller asks the question that used to find it
- **THEN** no item from the old version is delivered, the header shows a `stale:` count and `semantic:partial`, and other prepared sources are still served

### Requirement: A deleted source is never delivered from its vectors
A deleted source SHALL never be delivered from its prepared vectors. A model result that arrives after the deletion MAY be cached but MUST NOT make that source eligible.

Evidence: src/neural/cache.rs `partition_is_current` · tests/neural_retrieval.rs::a_deleted_source_is_never_delivered_from_its_prepared_vectors, ::a_late_result_after_deletion_may_be_cached_but_its_source_is_never_eligible_or_served

#### Scenario: Prepared file deleted
- **WHEN** a prepared source is deleted and re-indexed
- **THEN** no response delivers it, even though its vectors remain cached

### Requirement: A stale lexical candidate does not hide current semantic evidence
A lexical candidate whose source changed SHALL be dropped and counted stale before placement, so it MUST NOT suppress or merge with a current semantic unit of the same span.

Evidence: src/store/semantic_search.rs `current_lexical` · tests/neural_retrieval.rs::a_stale_lexical_document_never_hides_a_current_dense_unit_of_the_same_span

#### Scenario: Lexical index behind the source
- **WHEN** a unit's lexical document is stale but its vector matches the current source
- **THEN** the semantic item is delivered and the stale document is counted in `stale:`

### Requirement: Semantic evidence fits the existing token budget
Semantic retrieval SHALL add no output allowance: tagged items are packed within the request's token budget together with other evidence.

Evidence: src/response.rs `pack_context` · tests/neural_retrieval.rs::vocabulary_gap_evidence_reaches_the_final_response_within_the_normal_budget, ::neural_candidates_crowded_by_other_evidence_are_still_delivered_in_budget

#### Scenario: Semantic context at the normal budget
- **WHEN** a caller asks a question without an anchor with the default token budget
- **THEN** the semantic item is delivered and the response's counted tokens do not exceed the budget

### Requirement: MCP delivery limits apply to semantic responses
A semantic response delivered over MCP SHALL be charged to the session allowance exactly its counted tokens, and MUST stay within the MCP result byte cap with the tag included in the measure.

Evidence: src/response.rs `pack_context` · tests/neural_retrieval.rs::semantic_deliveries_charge_the_session_allowance_exactly_their_counted_tokens, ::a_semantic_context_packed_for_mcp_is_capped_on_its_serialized_bytes

#### Scenario: Largest allowed context
- **WHEN** a client requests a semantic `context` at the maximum token budget
- **THEN** the serialized result stays within the MCP byte cap and still carries the semantic word and evidence

### Requirement: A path filter restricts semantic candidates like lexical ones
When `search` is called with a path, the system SHALL keep only semantic candidates in that exact file or in the subtree below it on a path-component boundary: `src/a` admits `src/a/x.rs` and MUST NOT admit `src/ab.rs`.

Evidence: src/store/semantic_search.rs `within_filter` · tests/neural_retrieval.rs::semantic_search_honours_file_and_component_boundary_path_filters

#### Scenario: Directory filter with a similarly named sibling
- **WHEN** a caller searches with path `src/a` and the nearest vector belongs to `src/ab.rs`
- **THEN** that unit is not in the response

### Requirement: Semantic retrieval covers the primary root only
In an owner that serves several roots, semantic retrieval SHALL apply to the primary root's store only. When another root also answers, the header word MUST end with `; primary root only`, and no item from another root is marked semantic.

Evidence: src/roots.rs `primary_semantic` · tests/neural_retrieval.rs::semantic_evidence_stays_primary_only_in_a_multi_root_owner

#### Scenario: Two prepared roots
- **WHEN** an owner serves a primary root and a reference root that were both prepared, and a caller asks a question without an anchor
- **THEN** exactly one query embedding is made, the header says `semantic:ready; primary root only`, and no reference-root item is marked semantic

### Requirement: The index header is checked against its manifest
Before searching, the system SHALL check the index header against the manifest's dimension, entry count, metric and number format. A header that disagrees MUST produce the fallback `index_geometry`.

Evidence: src/neural/query.rs `DenseIndex::from_buffers` · tests/neural_retrieval.rs::a_usearch_header_that_disagrees_with_the_manifest_is_refused_by_name

#### Scenario: Header disagrees with the manifest
- **WHEN** the published index file's header names a different geometry than the manifest
- **THEN** responses are the baseline answer with a header word beginning `semantic:fallback:index_geometry`

### Requirement: Replaced index bytes are never searched
The system SHALL load the index from the same bytes whose hash matched the manifest. A file replaced after that check MUST NOT reach the loaded index, and the next load refuses it with `index_unavailable`.

Evidence: src/neural/query.rs `DenseIndex::load` · tests/neural_retrieval.rs::bytes_replaced_after_verification_never_reach_the_loaded_index, ::segment_receipts_refuse_in_place_replacement_and_symlink_changes_on_refresh

#### Scenario: Index file swapped after verification
- **WHEN** the index file is replaced between verification and the next load
- **THEN** current requests keep the verified index, and the next load falls back with `semantic:fallback:index_unavailable`

### Requirement: Semantic status is a cheap observation
`foundry semantic status` SHALL print a JSON observation from committed metadata: profile identity, preparation state and last error, the last observed worker state, cache size and cap, pending work and the coverage of the last publication. It MUST NOT read sources, load a model or hash the index.

Evidence: src/neural/status.rs `Engine::semantic_progress` · tests/neural_retrieval.rs::ordinary_semantic_status_is_a_cheap_observation_with_explicit_stale_and_audit

#### Scenario: Status on a prepared store
- **WHEN** the operator runs `foundry semantic status` on a fully prepared store
- **THEN** it shows `coverage_observation` `current`, zero missing units and `index.validation` `not_checked`

### Requirement: Status reports coverage counts only while they are current
Coverage counts SHALL be reported only while the last recorded publication matches the current source revision and profile. After a source change they MUST be `null` with `coverage_observation` `stale`, and the earlier counts appear under `last_observed`.

Evidence: src/neural/status.rs `Engine::semantic_progress` · tests/neural_retrieval.rs::ordinary_semantic_status_is_a_cheap_observation_with_explicit_stale_and_audit

#### Scenario: Status after a source change
- **WHEN** a source is added after preparation completed and the operator runs `foundry semantic status`
- **THEN** `coverage_observation` is `stale`, the current counts are `null`, and `last_observed` still shows the earlier counts

### Requirement: The status audit is a full metadata census
`foundry semantic status --audit` SHALL validate the published generation by content and count sources, sources without a current partition, eligible, cached, searchable and missing units, and cache entries with orphan, legacy and corrupt rows. It MUST work without the profile file or the model.

Evidence: src/neural/status.rs `Engine::semantic_status` · tests/neural.rs::cold_status_reports_unknown_totals_and_never_tokenizes, ::mixed_retained_rows_open_and_account_their_actual_lengths

#### Scenario: Audit without the model present
- **WHEN** the profile file and the model directory are deleted after preparation and the operator runs the audit
- **THEN** the audit still reports the cached and searchable counts

### Requirement: Unknown totals are reported as unknown
While any source lacks a current partition the audit SHALL report the corpus as `unknown`, because zero known units is not an empty corpus. `empty` MUST require every admitted source to have a completed zero-unit partition.

Evidence: src/neural/status.rs `SemanticStatus` · tests/neural.rs::cold_status_reports_unknown_totals_and_never_tokenizes

#### Scenario: Never-prepared store
- **WHEN** the operator audits a store with two sources and no preparation
- **THEN** the audit shows two unpartitioned sources, partition coverage `partial`, corpus `unknown`, no profile and state `stopped`

### Requirement: The audit honors its deadline
The audit SHALL stop with `deadline_exceeded` when its deadline passes during generation validation or during the cache census, and MUST NOT return partial counts as if complete.

Evidence: src/neural/status.rs `Engine::semantic_status` · tests/neural.rs::status_honors_its_deadline_in_validation_and_the_census

#### Scenario: Deadline passes during validation
- **WHEN** the audit's deadline expires while it hashes the generation
- **THEN** the audit fails with `deadline_exceeded`

### Requirement: Status reports the last observed worker state, not a live probe
Status SHALL report the worker as the last preparation run recorded it (`ready`, `refused` or `failed`, with a code, a time and the profile), or `unknown` when no run observed it. It MUST NOT contact the worker to answer.

Evidence: src/neural/status.rs `ProviderStatus` · tests/neural.rs::status_reports_the_last_provider_observation_never_a_live_probe

#### Scenario: Worker refused in the last run
- **WHEN** the last preparation run was refused by the worker and the operator runs the audit
- **THEN** the provider state is `refused` with the code and the observation time of that run

### Requirement: The MCP status tool reports semantics only when a profile is configured
The MCP `status` tool SHALL include a `semantic` object only when the owner was launched with a semantic profile: the cheap observation, the live preparation state and reason, and `runtime` (`ready` or `fallback:<code>`). It MUST NOT call the model.

Evidence: src/neural/driver.rs `status_object` · tests/neural_retrieval.rs::index_semantic_validates_its_arguments_and_names_a_missing_runtime; tests/embed_worker.rs::a_worker_dying_during_a_query_is_named_by_the_owners_status

#### Scenario: Status on an owner without a profile
- **WHEN** a client calls `status` on an owner launched without `--semantic-profile`
- **THEN** the reply has no `semantic` object

#### Scenario: Worker start was refused
- **WHEN** a client calls `status` on an owner whose worker start was refused for isolation
- **THEN** `semantic.runtime` begins `fallback:isolation_unavailable` and `semantic.state` is `stopped`

### Requirement: The MCP status tool runs the audit on request
With `{"semantic_audit": true}` the MCP `status` tool SHALL return the full audit in the `semantic` object. Any other argument, or a `semantic_audit` that is not a boolean, MUST be refused with `invalid_argument`.

Evidence: src/mcp/tools.rs `status`; src/neural/driver.rs `status_audit_object` · tests/neural_retrieval.rs::model_failures_stop_preparation_by_name_and_never_wedge_foreground_operations (argument refusal: no test found)

#### Scenario: Audit through MCP
- **WHEN** a client calls `status` with `{"semantic_audit": true}` after a failed batch left no published index
- **THEN** `semantic.index.available` is `false`, where the ordinary status reported `index.validation` `not_checked`

### Requirement: A damaged cache row is named and replaced only on request
A cache row with an invalid layout or a non-finite value SHALL be counted as corrupt by the audit and named by the lookup that would use it. It MUST NOT make source reads fail, and only an explicit preparation replaces it.

Evidence: src/neural/cache.rs `Engine::semantic_cache_lookup` · tests/neural.rs::source_reads_stay_usable_after_malformed_cache_and_state, ::a_same_length_nonfinite_cache_row_is_named_by_the_lookup_and_replaced_by_prepare

#### Scenario: Garbage in one cache row
- **WHEN** one cache row is overwritten with invalid bytes
- **THEN** the source it belonged to is still readable, the audit counts one corrupt entry, and the next explicit preparation re-embeds that one input

### Requirement: A damaged state row is named and source reads continue
An undecodable preparation state row SHALL make semantic status fail by naming the corruption. Source reads MUST keep working, and `foundry semantic purge` is the recovery.

Evidence: src/neural/cache.rs `decode_state` · tests/neural.rs::source_reads_stay_usable_after_malformed_cache_and_state

#### Scenario: State row is not valid JSON
- **WHEN** the state row is overwritten with invalid JSON
- **THEN** the audit fails with a corruption error, sources are still readable, and after a purge the audit shows state `stopped`

### Requirement: Purge removes all semantic data and nothing else
`foundry semantic purge` SHALL remove every semantic partition, every cached vector and every generation directory, reset the state to `stopped` with no profile, and print what it removed. Sources, the code graph, memory and feedback MUST be unchanged, and nothing is re-embedded until an explicit preparation.

Evidence: src/neural/cache.rs `Engine::semantic_purge` · tests/neural.rs::purge_beside_serving_is_busy_then_offline_purge_loses_nothing

#### Scenario: Purge a prepared store
- **WHEN** the operator runs `foundry semantic purge` on a prepared store
- **THEN** the report counts the removed partitions, cache entries, bytes and generation directories, the audit shows no profile and an unavailable index, and all sources are still readable

#### Scenario: Purge while an owner serves the store
- **WHEN** the operator runs `foundry semantic purge` while an MCP owner holds the store
- **THEN** the command fails with `store_busy` and nothing is removed
