# owned-learning Specification

## Purpose
Owned learning is a research-only subsystem that lets an operator teach Foundry one small decision: whether a `context` request with the `auto` strategy should be answered by lexical search or by the code graph. It covers recording labeled examples with explicit training consent, freezing them into an immutable dataset, fitting and evaluating a model in a separate worker process, selecting a result, and serving it with a named fallback to the ordinary rules. Nothing in it is on by default: without an explicit policy config Foundry routes exactly as it does without this subsystem, and the worker runs only under the development isolation flag. History and rationale: [013 owned learning](../../../specs/013-owned-learning/spec.md), its [learning-loop contract](../../../specs/013-owned-learning/contracts/learning-loop.md) and the superseded [012 learning data contract](../../../specs/012-learning-data-contract/spec.md).

Terms used below. The *operator CLI* is the `foundry` command run by a person at a terminal, as opposed to an MCP tool called by an agent. A *row* is one labeled example: the exact text the model would see (its *state*), the two options `search` and `graph`, which option was correct, where the label came from, a rights statement and a training consent flag. An *example ID* is the identity derived from a row's task ID, state and option order. A *group* is the set of rows sharing one `task_group_id`; a *split* is the part of a dataset a group belongs to (`train`, `calibration` or `evaluation`). A *dataset* is the frozen directory `learning prepare` writes. The *run policy* is the JSON file that pins the recipe, seed, tokenizer, model checkpoint and resource limits for preparing and training. A *candidate* is the directory `learning train` writes: the fitted weights, an evaluation report and the list of examples used. A *policy config* is the small JSON file `learning select` writes that names one candidate for serving. *Deterministic routing* is the rule-based choice between search and graph that Foundry uses when no learned policy decides. The *worker* is the separate `foundry-learn` process that does the numerical work. The *owner* is the process that holds the project store, for example a running MCP server.

## Requirements

### Requirement: Training consent comes only from the operator CLI
Training consent (`allow_training: true`) SHALL be recorded only by the operator command `foundry feedback v4`. No MCP tool records feedback or learning rows or accepts a consent argument.

Evidence: src/cli.rs `FeedbackAction::V4` · tests/mcp.rs::mcp_offers_no_feedback_or_training_consent_path

#### Scenario: An agent tries to record feedback over MCP
- **WHEN** an MCP client calls `feedback`, `record_feedback` or `learning_feedback` with `allow_training: true`
- **THEN** each call fails as an unknown tool and the store's feedback tables stay empty

### Requirement: A version 4 row has a fixed set of fields
`foundry feedback v4` SHALL read one JSON row from standard input with exactly the fields `task_id`, `task_group_id`, `family`, `state`, `option_ids`, `correct_option_id`, `label_source`, `label_evidence`, `rights_ref` and `allow_training`. An unknown, missing, null or repeated field MUST be refused with `row_invalid`.

Evidence: src/learning/feedback.rs `FeedbackRowV4::parse` · tests/learning_data.rs::v4_rows_reject_unknown_null_missing_and_invalid_fields

#### Scenario: Extra field
- **WHEN** a row carries a field named `extra`
- **THEN** it is refused with `row_invalid`

#### Scenario: Repeated key
- **WHEN** a row gives `task_id` twice, even with one of them written with an escape sequence
- **THEN** it is refused with `row_invalid`

### Requirement: Row values come from a closed set
The `family` MUST be `retrieval-route-v1`, `option_ids` MUST be the two distinct options `search` and `graph` in the order shown to the model, `correct_option_id` MUST be one of them, and `label_source` MUST be `operator` or `task_checker`. Any other value MUST be refused with `row_invalid`.

Evidence: src/learning/feedback.rs `FeedbackRowV4::validate` · tests/learning_data.rs::v4_rows_reject_unknown_null_missing_and_invalid_fields

#### Scenario: Label from a model
- **WHEN** a row gives `label_source` as `model`
- **THEN** it is refused with `row_invalid`

#### Scenario: Unknown option
- **WHEN** a row gives `option_ids` as `["search", "lexis"]`
- **THEN** it is refused with `row_invalid`

### Requirement: Row sizes are limited in bytes
`task_id` and `task_group_id` MUST be nonblank and at most 256 bytes, `label_evidence` and `rights_ref` nonblank and at most 1024 bytes, `state` nonempty and at most 16 KiB, and the whole row at most 24 KiB. A value over its limit MUST be refused with `row_invalid`, never shortened.

Evidence: src/learning/feedback.rs `FeedbackRowV4::validate` · tests/learning_data.rs::every_byte_limit_holds_at_the_limit_and_refuses_one_past_it

#### Scenario: Rights statement one byte over
- **WHEN** a row's `rights_ref` is 1025 bytes long
- **THEN** it is refused with `row_invalid`, while the same row with 1024 bytes is accepted

### Requirement: A refused row changes nothing
When `foundry feedback v4` refuses a row it MUST exit with code 2, print nothing on standard output and leave the store unchanged. Input that is not one complete JSON value is refused at once with `row_invalid`.

Evidence: src/learning.rs `Engine::record_learning_feedback` · tests/learning_data.rs::malformed_json_fails_at_once_through_the_real_cli, tests/learning_data.rs::a_refused_row_mutates_nothing

#### Scenario: Trailing text after the row
- **WHEN** the input is a JSON object followed by the word `trailing`
- **THEN** the command exits with code 2 and error code `row_invalid`, and no row is recorded

#### Scenario: Refusal in a store that already has rows
- **WHEN** a row with a null `rights_ref` is submitted to a store holding other rows
- **THEN** the store's contents are byte-for-byte what they were

### Requirement: Recording reports created, unchanged or replaced
`foundry feedback v4` SHALL print one JSON object with the row's `example_id` and a `status`: `created` for a new example, `unchanged` when identical bytes are recorded again, and `replaced` when the same task, state and option order arrive with a different label, consent or rights statement.

Evidence: src/learning.rs `Engine::record_learning_feedback` · tests/learning_data.rs::recording_is_idempotent_and_a_correction_replaces_transactionally

#### Scenario: Label correction
- **WHEN** a row is recorded, then recorded again with the other option as `correct_option_id`
- **THEN** the second call reports the same `example_id` with status `replaced`, and one row is stored with the new label

#### Scenario: Same row twice
- **WHEN** the identical row is submitted a second time
- **THEN** the status is `unchanged`

### Requirement: A changed state or option order is a new example
A row whose `state` or option order differs from an earlier row of the same task MUST be stored as a separate example with its own `example_id`. It is never treated as a correction of the earlier row.

Evidence: src/learning/feedback.rs `FeedbackRowV4::example_id` · tests/learning_data.rs::one_query_under_two_composed_states_is_two_examples, tests/learning_data.rs::input_and_example_digests_bind_order_task_and_exact_bytes

#### Scenario: One query under two graph states
- **WHEN** the same task and query are recorded once with a state saying `graph: complete` and once with `graph: partial`
- **THEN** both report status `created` with different example IDs and two rows are stored

### Requirement: A row without consent is stored but never used
A row recorded with `allow_training: false` SHALL be stored, and MUST NOT appear in any dataset file, manifest or group listing.

Evidence: src/learning/prep.rs `collect_eligible` · tests/learning_data.rs::a_row_denied_training_at_admission_never_enters_a_dataset

#### Scenario: Row recorded without consent
- **WHEN** a row is recorded with `allow_training: false` and `foundry learning prepare` is then run
- **THEN** the dataset holds exactly the consenting rows and neither the row's task ID nor its example ID appears in it

### Requirement: Withdrawing consent removes a row from later datasets
Recording a row again with `allow_training: false` SHALL withdraw its consent. A dataset prepared afterwards MUST NOT contain it. The store keeps only identifiers and digests of the group's earlier use, never the row's text.

Evidence: src/learning/prep.rs `collect_eligible`, `group_history_entries` · tests/learning_data.rs::withdrawn_rows_stay_in_history_but_never_in_a_dataset

#### Scenario: Consent withdrawn between two preparations
- **WHEN** a row that was in a first dataset is withdrawn and a second dataset is prepared without a parent
- **THEN** the second dataset has one row fewer and no line naming that task

### Requirement: Nothing but version 4 feedback reaches a dataset
`learning prepare` SHALL read only version 4 feedback rows and their permissions. Source text, memory records, legacy feedback and semantic data MUST NOT appear in a dataset, and preparation MUST NOT change those tables.

Evidence: src/learning/prep.rs `prepare` · tests/learning_data.rs::nothing_but_permitted_feedback_reaches_a_dataset

#### Scenario: Store full of other content
- **WHEN** sources, memory, legacy feedback and semantic tables all hold a marker text and a dataset is prepared
- **THEN** no dataset file contains the marker and those tables are unchanged

### Requirement: Legacy feedback keeps its own command
`foundry feedback` with no subcommand SHALL record the older row shape (`task_id`, `query`, `correct_strategy`, `label_source`, `allow_training`). Recording the same task and query again replaces the earlier row. A `label_source` other than `operator` or `task_checker` MUST be refused with `invalid_argument`.

Evidence: src/learning/feedback.rs `Engine::record_feedback` · tests/core.rs::feedback_requires_explicit_training_opt_in_and_keeps_tasks_in_one_split

#### Scenario: Label source is a model prediction
- **WHEN** a legacy row gives `label_source` as `model_prediction`
- **THEN** it is refused with `invalid_argument`

### Requirement: Legacy export includes only consenting rows
`foundry export-training` SHALL print one JSON object per line for each legacy row whose `allow_training` is true, giving every row of one task the same split. Rows without consent and memory records MUST NOT be exported.

Evidence: src/learning/feedback.rs `Engine::training_examples` · tests/memory.rs::memory_is_never_exported_for_training_whatever_its_provenance_says

#### Scenario: Memory that claims consent
- **WHEN** the store holds one consenting legacy row and a memory record whose provenance text says `allow_training=true`
- **THEN** `foundry export-training` prints exactly one line, for the legacy row

### Requirement: Legacy rows never enter a dataset
Legacy feedback rows MUST NOT be included in a dataset, even when they carry `allow_training: true`. They stay available to `foundry export-training`.

Evidence: src/learning/prep.rs `collect_eligible` · tests/learning_data.rs::legacy_feedback_rows_stay_exportable_and_never_eligible

#### Scenario: Consenting legacy row beside version 4 rows
- **WHEN** a consenting legacy row is recorded and `learning prepare` is run
- **THEN** no dataset file contains its task ID or query, and `export-training` still prints it

### Requirement: compose-state prints the state the model would see
`foundry learning compose-state --query TEXT` SHALL print exactly the composed state and one line feed: the query unchanged, then a line `graph: complete` or `graph: partial`, then locator lines. It MUST NOT print handles or source text. A served policy composes its input the same way.

Evidence: src/learning/state.rs `Engine::compose_route_state` · tests/learning_data.rs::the_cli_prints_exactly_the_state_and_one_lf, tests/learning_data.rs::a_composed_state_becomes_a_row_the_dataset_path_accepts

#### Scenario: Query matching nothing
- **WHEN** the query matches no indexed unit in a store with a complete current graph
- **THEN** standard output is the query line, `graph: complete` and one line feed, and standard error is empty

### Requirement: At most three locator lines
The state SHALL name at most three top lexical matches for the query, in ranking order, each as one line `<path> <kind> <name>`.

Evidence: src/learning/state.rs `STATE_LOCATORS` · tests/learning_data.rs::at_most_three_locator_lines_are_named, tests/learning_data.rs::three_locator_lines_follow_the_two_tier_order_byte_exact, tests/learning_data.rs::one_locator_line_names_the_single_matching_unit, tests/learning_data.rs::zero_locator_lines_leave_the_query_and_the_graph_line

#### Scenario: Query naming four functions
- **WHEN** the query names four functions defined in four files
- **THEN** the state lists the first three as locator lines and does not mention the fourth file

### Requirement: The graph line claims no more than was proved
The `graph:` line SHALL say `complete` only when every selected compiler graph producer has a snapshot for the current source revision that finished completely and whose import report says coverage is complete. Otherwise, with at least one current snapshot, it SHALL say `partial`.

Evidence: src/learning/state.rs `graph_coverage` · tests/learning_data.rs::both_coverage_values_come_from_the_real_import, src/learning/state.rs::tests::anything_short_of_proven_complete_is_partial

#### Scenario: One producer with partial coverage
- **WHEN** two graph producers are imported for the same revision and one reports partial coverage
- **THEN** `compose-state` prints `graph: partial`

### Requirement: State composition refuses without a current graph
`compose-state` MUST refuse with `graph_unavailable` when no compiler graph snapshot is selected and with `graph_stale` when every selected snapshot is for another source revision. Each refusal exits with code 2 and prints no state.

Evidence: src/learning/state.rs `graph_coverage` · tests/learning_data.rs::no_current_graph_is_a_named_refusal, tests/learning_data.rs::the_cli_refuses_without_a_current_graph_and_prints_no_state

#### Scenario: No graph imported
- **WHEN** `compose-state` is run in a store with no imported compiler graph
- **THEN** it exits with code 2 and error code `graph_unavailable`, and standard output is empty

#### Scenario: Source edited after the graph import
- **WHEN** a source file changes after the graph was imported
- **THEN** `compose-state` refuses with `graph_stale`

### Requirement: The graph coverage word is proven or partial
The state's graph line SHALL say complete only when a complete snapshot has a complete matching report; anything less, including a stale sibling producer, SHALL be partial, the worst producer deciding.

Evidence: src/learning/state.rs `graph_coverage` · src/learning/state.rs::tests::complete_requires_a_complete_snapshot_and_a_complete_matching_report, ::the_worst_producer_decides_and_a_stale_sibling_is_partial

#### Scenario: One producer incomplete
- **WHEN** one of two graph producers for the revision reported an incomplete import
- **THEN** the composed state's graph line says partial

### Requirement: A composed state is refused, not truncated
A composed state larger than 16 KiB MUST be refused with `state_too_large`. A blank query, or one longer than the search query limit, MUST be refused with `invalid_argument`.

Evidence: src/learning/state.rs `guard_state_size` · src/learning/state.rs::tests::the_composed_state_is_refused_not_truncated_past_16_kib, tests/learning_data.rs::no_current_graph_is_a_named_refusal

#### Scenario: Blank query
- **WHEN** `compose-state` is given a query of spaces only
- **THEN** it refuses with `invalid_argument`

### Requirement: Indexed text cannot forge a state line
Any ASCII control character other than tab in a locator's path or name MUST be replaced with `?` before it enters the state, so indexed text cannot add a second `graph:` line or an extra locator line.

Evidence: src/learning/state.rs `Engine::compose_route_state` · tests/learning_data.rs::indexed_text_cannot_forge_a_graph_line_or_a_locator, src/learning/state.rs::tests::locator_text_cannot_forge_structure

#### Scenario: Heading containing an encoded line break
- **WHEN** an indexed Markdown heading decodes to a line break followed by `graph: forged` and a query matches it
- **THEN** the state has exactly one line starting with `graph:` and the heading sits on one locator line with `?` in place of the break

### Requirement: The run policy file is strict
`learning prepare`, `learning check` and `learning train` SHALL read a run policy of at most 64 KiB that is strict JSON with `v: 2` and the recipe `foundry-modernbert-choice-v1`. A malformed file, an unknown or repeated field, another version or recipe, a blank seed or a hash that is not 64 lowercase hex characters MUST be refused with `policy_invalid`.

Evidence: src/learning/run_policy.rs `LearningPolicy::load` · tests/learning_data.rs::policy_validation_is_strict

#### Scenario: Malformed policy through the CLI
- **WHEN** `foundry learning prepare` is given a policy file that is not valid JSON
- **THEN** it exits with code 2 and error code `policy_invalid`, and the output directory is not created

#### Scenario: Oversized policy
- **WHEN** the policy file is larger than 64 KiB
- **THEN** it is refused with `policy_invalid` without being read in full

### Requirement: Learning JSON refuses repeated keys at any depth
Rows, run policies and their nested objects SHALL be parsed strictly: a key repeated at any depth MUST be refused.

Evidence: src/learning/strict.rs `strict_json` · tests/learning_data.rs::duplicate_json_keys_are_rejected_in_rows_policies_and_nested_objects

#### Scenario: Repeated nested key
- **WHEN** a run policy repeats a key inside a nested object
- **THEN** it is refused with `policy_invalid`

### Requirement: Run policy limits are refused, never clamped
The run policy MUST give `max_steps` from 1 to 1000000, `wall_seconds` from 1 to 7200, `memory_bytes` from 4 GiB to 8 GiB, `output_bytes` from 128 MiB to 2 GiB, `cpu_threads` from 1 to 4 and an absolute `isolation_profile` path. A value outside its range MUST be refused with `policy_invalid`.

Evidence: src/learning/run_policy.rs `LearningPolicy::validate_fitting` · tests/learning_data.rs::policy_validation_is_strict

#### Scenario: Step count out of range
- **WHEN** the policy sets `max_steps` to 0 or to 1000001
- **THEN** the command fails with `policy_invalid`, while 1 and 1000000 are accepted

### Requirement: The run policy states the recipe's optimizer exactly
The run policy's `optimizer` block MUST equal the recipe's constants (AdamW with its fixed learning rate, betas, epsilon, weight decay and gradient clip). Any other optimizer name or value MUST be refused with `policy_invalid`.

Evidence: src/learning/run_policy.rs `OptimizerPin::recipe` · tests/learning_data.rs::policy_validation_is_strict

#### Scenario: Different learning rate
- **WHEN** the policy gives a learning rate other than the recipe's
- **THEN** the command fails with `policy_invalid`

### Requirement: Selection rules are declared in the run policy
The run policy MAY carry a `selection` block: acceptance `threshold`, `coverage_floor`, `accepted_accuracy_floor`, `max_macro_accuracy_drop` (each from 0 to 1) and distinct `critical_groups`. When omitted the values SHALL be 0.8, 0.5, 0.9, 0 and no group. An out-of-range fraction or a repeated group MUST be refused with `policy_invalid`.

Evidence: src/learning/run_policy.rs `SelectionPolicy` · tests/learning_data.rs::policy_validation_is_strict

#### Scenario: Threshold above one
- **WHEN** the policy sets `selection.threshold` to 1.5
- **THEN** the command fails with `policy_invalid`

### Requirement: The tokenizer is pinned by hash
Preparation, checking and training SHALL load the tokenizer files from the directory the run policy names and compare their SHA-256 hashes with the policy's pins. A mismatch MUST be refused with `tokenizer_mismatch`, and a tokenizer whose special token IDs are not the pinned ones with `tokenizer_invalid`.

Evidence: src/learning.rs `load_pinned_renderer` · tests/learning_data.rs::the_policy_pins_the_tokenizer_by_hash, tests/learning_data.rs::a_wrong_tokenizer_is_refused_before_any_rendering

#### Scenario: Tokenizer hash differs from the pin
- **WHEN** the policy's tokenizer hash does not match the file in the named directory
- **THEN** `learning prepare` fails with `tokenizer_mismatch`

### Requirement: Checking a dataset always needs the tokenizer
`learning check` MUST NOT offer a mode that skips the tokenizer. When the pinned tokenizer files are missing it MUST fail with `artifact_unavailable` instead of passing on structure alone.

Evidence: src/learning/prep.rs `check` · tests/learning_data.rs::the_tokenizer_is_a_prerequisite_of_read_back_never_a_structural_pass

#### Scenario: Tokenizer directory removed
- **WHEN** `learning check` is run for a valid dataset after the tokenizer directory was removed
- **THEN** it fails with `artifact_unavailable`

### Requirement: Model input is never truncated
Each row SHALL be turned into model input by one renderer shared by preparation, training and serving. A state over 16 KiB MUST be refused with `state_too_large` before tokenization and an input longer than 1024 tokens with `input_too_long`; nothing is shortened to fit.

Evidence: src/decision_model.rs `Renderer::render` · tests/learning_data.rs::a_state_over_16_kib_is_refused_before_tokenization (at the renderer; no test drives it through learning prepare)

#### Scenario: State under the byte limit but over the token limit
- **WHEN** `learning prepare` reaches a consenting row whose state is under 16 KiB but renders to more than 1024 tokens
- **THEN** preparation fails with `input_too_long` and no dataset is published

### Requirement: Mask text in a state cannot imitate an option marker
The literal text `[MASK]` inside a state SHALL be replaced by one space before tokenization, so the only marker positions in the rendered input are the two option markers.

Evidence: src/decision_model.rs `Renderer::render` · tests/learning_data.rs::mask_literals_become_one_space_and_markers_stay_on_the_mask_id

#### Scenario: State containing the mask text
- **WHEN** a dataset is prepared from a row whose state contains `[MASK]`
- **THEN** the row's token IDs equal those of the same state with a space in its place, and its two markers are the only mask tokens

### Requirement: Preparing writes four data files and a manifest
`foundry learning prepare --out DIR --policy FILE` SHALL write a new directory holding `train.jsonl`, `calibration.jsonl`, `evaluation.jsonl`, `groups.jsonl` and, last, `manifest.json`. Data rows are compact JSON, one per line, sorted by example ID, each with the exact row, its token IDs and marker positions.

Evidence: src/learning/prep.rs `prepare` · tests/learning_data.rs::prepare_writes_sorted_files_and_a_binding_manifest

#### Scenario: First preparation
- **WHEN** enough consenting rows are recorded and `learning prepare` is run
- **THEN** it exits with code 0 and prints `outcome: "completed"` with the dataset ID, manifest path, row and group counts and `adopted: false`

### Requirement: The group listing covers every contributing example
`groups.jsonl` SHALL list, for every group, its split and every consenting example with its input digest, label and permission digest (consent plus rights statement), including examples the train file does not repeat.

Evidence: src/learning.rs `GroupRow`, `Contribution` · tests/learning_data.rs::prepare_writes_sorted_files_and_a_binding_manifest

#### Scenario: Listing matches the stored rows
- **WHEN** a dataset is prepared
- **THEN** each entry in `groups.jsonl` matches the stored row's group, input digest, label and permission digest

### Requirement: The manifest binds the dataset's bytes and origin
The manifest (schema 4) SHALL record each file's name, length, row count and SHA-256, the workspace, the run policy's hash, the model function, the parent dataset and a dataset ID derived from all of these. A different policy or parent MUST give a different dataset ID.

Evidence: src/learning.rs `Manifest` · tests/learning_data.rs::dataset_identity_binds_policy_and_parent

#### Scenario: Same rows, different seed
- **WHEN** the same rows are prepared under a policy that differs only in its seed
- **THEN** the two manifests carry different dataset IDs

### Requirement: A group's split is fixed by its ID
Each group SHALL be assigned to a split by a fixed rule on the SHA-256 of its group ID (the first eight bytes as a number, modulo 10: 0 is `evaluation`, 1 is `calibration`, anything else is `train`). All rows of a group share its split, and preparing the same rows again gives identical files.

Evidence: src/learning.rs `split_of` · tests/learning_data.rs::prepare_is_deterministic_and_group_assignments_never_move, tests/learning_data.rs::split_rule_is_first_eight_bytes_big_endian_mod_ten

#### Scenario: Preparing twice
- **WHEN** the same rows are prepared into two directories
- **THEN** both datasets have identical files and every group is in the split the rule gives

### Requirement: A recorded split that disagrees with the rule is refused
`learning prepare` MUST refuse with `split_conflict` when the store's history or the parent dataset records a group in a split other than the one the rule gives. The conflict is reported even when there is nothing new to prepare.

Evidence: src/learning/prep.rs `check_splits` · tests/learning_data.rs::a_history_split_that_disagrees_with_the_rule_refuses

#### Scenario: History disagrees and nothing is new
- **WHEN** the store's recorded split for a group was altered and `learning prepare --parent` is run with no new rows
- **THEN** it fails with `split_conflict` rather than reporting no new data

### Requirement: A dataset needs minimum coverage
`learning prepare` MUST refuse with `group_floors` unless the consenting rows cover at least 20 train groups, 10 calibration groups and 20 evaluation groups, and each split has at least one row labeled `search` and one labeled `graph`.

Evidence: src/learning/prep.rs `check_floors` · tests/learning_data.rs::group_floors_refuse_small_datasets_and_missing_labels

#### Scenario: Too few groups
- **WHEN** a split has fewer groups than its floor
- **THEN** `learning prepare` fails with `group_floors`

#### Scenario: A split with one label only
- **WHEN** every evaluation row is labeled `search`
- **THEN** `learning prepare` fails with `group_floors`

### Requirement: Duplicate states are conflicts
Two consenting rows whose states are equal after whitespace normalization (line endings unified, runs of whitespace collapsed, ends trimmed) MUST be refused with `duplicate_conflict` when they are in different groups or carry different labels.

Evidence: src/learning/prep.rs `check_duplicates` · tests/learning_data.rs::duplicate_fingerprints_across_groups_or_labels_refuse

#### Scenario: Same state in two groups
- **WHEN** two consenting rows in different groups have the same normalized state
- **THEN** `learning prepare` fails with `duplicate_conflict`

### Requirement: Duplicates are also checked against earlier datasets
The duplicate check SHALL cover states recorded for groups in earlier datasets, including groups whose rows were since withdrawn. A new row in another group that repeats such a state MUST be refused with `duplicate_conflict`.

Evidence: src/learning/prep.rs `check_duplicates` · tests/learning_data.rs::historical_fingerprints_conflict_even_after_withdrawal

#### Scenario: Repeating a withdrawn example's state elsewhere
- **WHEN** a row from an earlier dataset is withdrawn and a new row in another group repeats its state
- **THEN** `learning prepare` fails with `duplicate_conflict`

### Requirement: Dataset sizes are bounded
A dataset row MUST NOT exceed 48 KiB, the data files together 256 MiB, the manifest 1 MiB, and the dataset 100000 rows or 100000 groups. Anything over a bound MUST be refused with `dataset_bounds`; nothing is truncated or dropped.

Evidence: src/learning/prep.rs `Sink::append`, `open_dataset_in` · tests/learning_data.rs::read_back_enforces_the_byte_bounds_and_strict_manifest_keys

#### Scenario: Manifest over the size bound
- **WHEN** `learning check` is given a manifest larger than 1 MiB
- **THEN** it fails with `dataset_bounds` without parsing it

### Requirement: Declared sizes are refused before members are read
When a dataset is read back, a manifest that declares an oversized member, or more than 100000 rows or groups, MUST be refused with `dataset_bounds` from the declaration alone. A member that grew past its declared length MUST be refused with `dataset_invalid`.

Evidence: src/learning/prep.rs `open_dataset_in` · tests/learning_data.rs::oversized_inputs_are_refused_by_length_before_they_are_read

#### Scenario: Manifest declaring too many rows
- **WHEN** a manifest declares more than 100000 rows for a member
- **THEN** `learning check` fails with `dataset_bounds`

### Requirement: Output must be a new directory
The `--out` of `learning prepare` and `learning train` MUST name a directory that does not exist yet, under a parent that does. An existing destination MUST be refused with `output_exists` and left untouched.

Evidence: src/learning.rs `OutputTarget::open` · tests/learning_data.rs::output_exists_and_output_in_source_root_refuse

#### Scenario: Existing output directory
- **WHEN** `learning prepare --out DIR` names a directory that already exists
- **THEN** it fails with `output_exists`

### Requirement: Output is never written inside the source root
A destination that is, or lies under, the indexed source root MUST be refused with `output_in_source_root`. Containment is judged on the directory actually opened, so a relative path, `..` or a symbolic link cannot hide it, and nothing is created inside the root.

Evidence: src/learning.rs `refuse_inside_root` · tests/learning_data.rs::output_containment_is_judged_through_descriptors_not_pathnames

#### Scenario: Symbolic link into the source root
- **WHEN** `--out` goes through a symbolic link whose target is inside the indexed source root
- **THEN** the command fails with `output_in_source_root` and nothing is created in the root

### Requirement: A destination that appears during the run is never replaced
Output SHALL be built in a private staging directory beside the destination and published by a rename that replaces nothing. If something takes the destination name while the run works, the run MUST fail with `output_exists`, leave it untouched and record no dataset.

Evidence: src/learning.rs `OutputTarget::publish` · tests/learning_data.rs::a_destination_created_during_preparation_is_never_replaced

#### Scenario: Empty directory created by another process
- **WHEN** another process creates an empty directory at the destination after preparation started
- **THEN** `learning prepare` fails with `output_exists` and the foreign directory is left as it was

### Requirement: A swapped staging directory is never published
If the staged output is replaced by another directory before publication, the run MUST fail with `output_ownership`, publish nothing and record nothing. The run removes only what it created itself.

Evidence: src/learning.rs `PartialGuard`, `OutputTarget::publish` · tests/learning_data.rs::the_publish_source_is_the_held_staged_dataset_never_a_substitute

#### Scenario: Staged dataset swapped before the rename
- **WHEN** the staged dataset is replaced by a foreign directory just before publication
- **THEN** preparation fails with `output_ownership`, the foreign contents are kept, and the moved-away original is refused as a parent

### Requirement: An interrupted preparation leaves nothing usable
A preparation that is cancelled, interrupted or killed before publication MUST leave no output directory, and what it staged MUST NOT be accepted as a parent dataset. Running the same preparation again SHALL succeed.

Evidence: src/learning/prep.rs `prepare` · tests/learning_data.rs::process_death_at_publication_leaves_no_output_and_no_eligible_partial, tests/learning_data.rs::a_cancelled_run_writes_nothing

#### Scenario: Process killed at the publication step
- **WHEN** the preparing process dies just before the rename and its staged directory is later named as `--parent`
- **THEN** no output directory exists and the later preparation fails with `lineage_missing`

#### Scenario: Retry after interruption
- **WHEN** an interrupted preparation is run again with the same arguments
- **THEN** it completes and the dataset passes `learning check`

### Requirement: A dataset whose record was lost is adopted only after full verification
When a preparation finds its destination holding a dataset the store has no record of, it SHALL finish with `adopted: true` only if that directory has exactly the manifest this run would write and reads back in full. Otherwise it MUST fail with `output_exists` and leave the directory as found.

Evidence: src/learning/prep.rs `occupied_reads_back_as` · tests/learning_data.rs::a_publication_whose_record_was_lost_is_verified_and_adopted

#### Scenario: Rerun after the process died following the rename
- **WHEN** the preparing process died after publishing but before recording, and the same preparation is run again
- **THEN** it prints `outcome: "completed"` with `adopted: true`, and the dataset can now be used as a parent

#### Scenario: Damaged leftover with an unchanged manifest
- **WHEN** a member of the leftover output was truncated while its manifest stayed the same
- **THEN** the rerun fails with `output_exists` and the damaged output is left as found

### Requirement: A repeat round with nothing new writes nothing
With `--parent MANIFEST`, when every consenting row is already covered by a valid parent, `learning prepare` SHALL print `outcome: "no_new_data"` with the parent's manifest hash, exit with code 0 and create no output.

Evidence: src/learning/prep.rs `PrepareOutcome::NoNewData` · tests/learning_data.rs::the_operator_cli_records_prepares_and_checks_end_to_end, tests/learning_data.rs::zero_new_rows_with_a_valid_base_is_no_new_data

#### Scenario: Nothing new since the parent
- **WHEN** `learning prepare --parent` is run and no row was added since the parent was prepared
- **THEN** it exits with code 0, prints `outcome: "no_new_data"` and the `--out` directory does not exist

### Requirement: The parent is validated before deciding there is nothing new
The parent SHALL be read back in full, exactly as `learning check` reads it, before the no-new-data decision. A parent that fails read-back MUST be refused by its own error and never reported as `no_new_data`.

Evidence: src/learning/prep.rs `load_parent` · tests/learning_data.rs::a_forged_parent_is_refused_before_no_new_data, tests/learning_data.rs::an_empty_resealed_base_is_refused_not_no_new_data

#### Scenario: Forged parent with nothing new
- **WHEN** the parent's rows carry forged token IDs under a consistent manifest and nothing is new
- **THEN** preparation fails with `dataset_invalid`

#### Scenario: Empty parent with correct hashes
- **WHEN** the parent is a correctly hashed manifest with four empty files
- **THEN** preparation fails with `group_floors`

### Requirement: A changed base example stops the next round
With a parent, `learning prepare` MUST refuse with `base_permission_changed` when any example the parent covered is no longer a consenting row in the same group with the same input, label, consent and rights statement. This is reported even when new rows exist or nothing else is new.

Evidence: src/learning/prep.rs `check_base` · tests/learning_data.rs::a_withdrawal_is_not_hidden_by_no_new_data, tests/learning_data.rs::a_correction_of_a_base_label_is_named_before_novelty

#### Scenario: Consent withdrawn from a base example
- **WHEN** one example of the parent is recorded again with `allow_training: false` and no new row exists
- **THEN** `learning prepare --parent` fails with `base_permission_changed`, not `no_new_data`

#### Scenario: Base label corrected while new rows exist
- **WHEN** a base example's label is changed and a new row is also recorded
- **THEN** `learning prepare --parent` fails with `base_permission_changed`

### Requirement: A changed rights statement alone changes permission
A base example whose `rights_ref` changed MUST be treated as changed permission and refused with `base_permission_changed`, even when its input, label and consent are the same.

Evidence: src/learning/feedback.rs `FeedbackRowV4::permission_sha256` · tests/learning_data.rs::a_changed_rights_assertion_alone_changes_the_base_permission

#### Scenario: Only the rights statement changed
- **WHEN** a base example is recorded again with a different `rights_ref` and nothing else changed
- **THEN** `learning prepare --parent` fails with `base_permission_changed`

### Requirement: Earlier examples the train file omits are still validated
The base check SHALL cover every example in the parent's group listing, including examples from earlier rounds that the parent's train file does not repeat. Restoring the exact row restores a valid base.

Evidence: src/learning/prep.rs `check_base` · tests/learning_data.rs::inherited_contributors_omitted_from_the_train_file_are_still_validated

#### Scenario: Omitted first-round example withdrawn
- **WHEN** a first-round example that the second round's train file omits is withdrawn and a third round is prepared
- **THEN** preparation fails with `base_permission_changed`, and succeeds again once the exact row is restored

### Requirement: A parent must be a dataset this store published
A parent MUST be refused with `lineage_missing` when its manifest or a member is missing, when it belongs to another workspace, when this store has no record of publishing it, or when an ancestor it names has no record.

Evidence: src/learning/prep.rs `verify_lineage` · tests/learning_data.rs::a_missing_ancestor_record_is_lineage_missing, tests/learning_data.rs::ancestor_missing_refuses_with_lineage_missing

#### Scenario: Parent from another workspace
- **WHEN** `--parent` names a genuine dataset prepared in a different workspace
- **THEN** preparation fails with `lineage_missing`

#### Scenario: Parent manifest missing
- **WHEN** `--parent` names a manifest path that does not exist
- **THEN** preparation fails with `lineage_missing`

### Requirement: Earlier dataset directories need not stay on disk
A repeat round SHALL resolve ancestors through the store's record of published datasets. An ancestor's directory may be deleted as long as its record remains.

Evidence: src/learning/prep.rs `verify_lineage` · tests/learning_data.rs::a_third_round_with_nothing_new_is_no_new_data_without_old_directories

#### Scenario: Grandparent directory deleted
- **WHEN** a third round names the second round's dataset as parent after the first round's directory was deleted
- **THEN** preparation proceeds and, with nothing new, reports `no_new_data`

### Requirement: A parent from a different model function is refused
A parent prepared for a different model function, for example with a tokenizer configuration that hashes differently, MUST be refused with `base_model_changed`.

Evidence: src/learning/prep.rs `load_parent` · tests/learning_data.rs::a_parent_from_another_workspace_or_function_is_refused, src/decision_model.rs::tests::function_digest_is_stable_and_binds_the_tokenizer

#### Scenario: Tokenizer configuration changed since the parent
- **WHEN** `--parent` names a dataset of this workspace that was prepared with a different tokenizer configuration
- **THEN** preparation fails with `base_model_changed`

### Requirement: New rows extend a dataset with bounded replay
In a repeat round the train file SHALL hold every new train-split row plus at most one unchanged base train row per new train row, picked in an order fixed by the policy seed and never from the other splits. The calibration and evaluation files keep the full current coverage.

Evidence: src/learning/prep.rs `prepare` · tests/learning_data.rs::new_input_in_an_old_group_extends_the_dataset_with_bounded_replay

#### Scenario: One new row in an existing train group
- **WHEN** one new row is recorded in a group already in the train split and `learning prepare --parent` is run
- **THEN** the train file holds that row and one replayed base row, the group count is unchanged, and the manifest names the parent by the hash of its bytes

### Requirement: Checking a dataset reads all of it back
`foundry learning check --manifest FILE --policy FILE` SHALL verify the manifest strictly, every member's length, hash, line framing and sort order, the dataset ID, and every row's token IDs and markers by rendering it again. On success it prints the manifest hash, dataset ID, row count and group count.

Evidence: src/learning/prep.rs `check` · tests/learning_data.rs::check_detects_tampering_truncation_and_substitution

#### Scenario: One byte flipped in a data file
- **WHEN** a byte inside a data file is changed and `learning check` is run
- **THEN** it fails with `dataset_invalid`

#### Scenario: Forged token IDs with matching hashes
- **WHEN** a row's token IDs are altered and the manifest's hashes are updated to match
- **THEN** `learning check` still fails with `dataset_invalid`

### Requirement: Checking verifies group membership and splits
`learning check` MUST fail with `dataset_invalid` when a row is listed under a group other than its own or a group sits in a split other than the one the split rule gives, even when every hash in the manifest was recomputed to match.

Evidence: src/learning/prep.rs `verify_dataset_with` · tests/learning_data.rs::a_resealed_swap_of_two_groups_coverage_is_refused, tests/learning_data.rs::a_parent_whose_group_split_breaks_the_rule_is_an_invalid_dataset

#### Scenario: Two groups' listings swapped
- **WHEN** the example lists of two groups are swapped and the manifest is re-hashed
- **THEN** `learning check` fails with `dataset_invalid`

### Requirement: A dataset reached through a symbolic link is refused
A dataset member, or the dataset directory itself, that is a symbolic link MUST be refused with `lineage_missing`, even when the link's target has identical bytes.

Evidence: src/learning/prep.rs `open_dataset`, `dataset_open_error` · tests/learning_data.rs::check_detects_tampering_truncation_and_substitution

#### Scenario: Data file replaced by a link
- **WHEN** a data file is replaced by a symbolic link to a copy of itself
- **THEN** `learning check` fails with `lineage_missing`

### Requirement: The model worker is built and packaged only on request
The model worker `foundry-learn` SHALL be built only with the `learning-worker` build feature, which the default build leaves off, and packaged only with `--with-learning`. A package built without it MUST report no learning worker.

Evidence: Cargo.toml `foundry-learn` binary, scripts/package.sh `--with-learning` · tests/install.rs::package_install_upgrade_rollback_uninstall_keep_user_data

#### Scenario: Package built without the learning option
- **WHEN** a package built without `--with-learning` is installed and its versions are read
- **THEN** the `foundry_learn` entry is null

### Requirement: Training runs only under the development isolation flag
`foundry learning train` MUST refuse with `isolation_unavailable` and exit code 2 unless `--development-isolation` is given.

Evidence: src/learning/train.rs `train` · tests/learning_worker.rs::without_development_isolation_training_is_isolation_unavailable

#### Scenario: Flag omitted
- **WHEN** `foundry learning train --input MANIFEST --policy FILE --out DIR` is run without `--development-isolation`
- **THEN** it exits with code 2 and error code `isolation_unavailable`

### Requirement: Training and serving exist only on macOS builds with the tokenizer
On a platform other than macOS, `learning train` MUST refuse with `isolation_unavailable` whatever the flags, and a served policy reports the same reason. A build without the `semantic` feature has no tokenizer and refuses preparation, checking and training with `learning_unavailable`.

Evidence: src/learning/train.rs `train`; src/learning.rs `load_renderer`; src/policy.rs `Policy::start` · no test found

#### Scenario: Training on Linux
- **WHEN** `foundry learning train --development-isolation` is run on a Linux build with otherwise valid inputs
- **THEN** it fails with `isolation_unavailable`

### Requirement: Training holds the project store
`learning train` SHALL hold the project store for the whole run. If another process holds it, the command MUST fail with `store_busy` and exit code 3 without starting anything.

Evidence: src/cli.rs `learning_run` · tests/learning_worker.rs::the_cli_completes_with_exit_0_and_a_concurrent_owner_is_store_busy

#### Scenario: Store held by another process
- **WHEN** `learning train` is started while another process holds the store
- **THEN** it exits with code 3 and error code `store_busy`

### Requirement: Training accepts only a dataset prepared under the same policy
`learning train` SHALL read the dataset back in full and require it to be this store's published dataset for this workspace. A dataset prepared under a different run policy MUST be refused with `policy_mismatch`, and one whose bytes no longer match its manifest with `dataset_invalid`.

Evidence: src/learning/train.rs `train` · tests/learning_worker.rs::a_dataset_from_another_policy_or_a_tampered_dataset_is_refused_by_name

#### Scenario: Policy with a different seed
- **WHEN** `learning train` is given the dataset and a policy file that differs from the one used to prepare it
- **THEN** it fails with `policy_mismatch`

### Requirement: Consent is checked again immediately before fitting
Before the first update, `learning train` SHALL read the current stored row of every example the dataset covers, whether used for fitting, calibration or evaluation. If any was withdrawn, relabeled or had its input or rights statement changed, the run MUST stop with `contribution_changed` and exit code 2.

Evidence: src/learning/train.rs `permission_gate` · tests/learning_worker.rs::withdrawal_correction_or_rights_change_after_prepare_refuses_before_any_update

#### Scenario: Evaluation example withdrawn after preparation
- **WHEN** an evaluation example is recorded again with `allow_training: false` after `learning prepare`, and `learning train` is run
- **THEN** training fails with `contribution_changed`, the worker received no update request and no candidate is published

### Requirement: Requested limits are never weakened
`learning train` MUST refuse with `enforcement_unavailable` and exit code 2, before the worker starts, when the run policy asks for a stronger enforcement level or a larger ceiling than the isolation profile provides. A request is never run at a weaker level than asked.

Evidence: src/learning/profile.rs `LearnProfile::admit` · tests/learning_worker.rs::a_requested_enforcement_above_the_profile_is_refused_never_downgraded

#### Scenario: Hard memory enforcement requested
- **WHEN** the policy requests `hard` memory enforcement and the profile provides only supervised memory enforcement
- **THEN** `learning train` fails with `enforcement_unavailable`

### Requirement: A base candidate must be the one the policy pins
When the run policy's `base` is null, training starts from the pinned checkpoint and `--base` MUST be refused with `base_invalid`. When the policy pins a base, `--base` MUST name exactly that candidate, which must be eligible and trained on the input dataset's parent; otherwise the run is refused with `base_invalid`.

Evidence: src/learning/train.rs `open_base` · tests/learning_worker.rs::a_base_must_be_the_pinned_eligible_candidate_of_the_parent_dataset

#### Scenario: Base named although the policy pins none
- **WHEN** the policy has `base: null` and `learning train --base CANDIDATE` is run
- **THEN** it fails with `base_invalid`

#### Scenario: Pinned base not named
- **WHEN** the policy pins a base candidate and `--base` is omitted or names another candidate
- **THEN** training fails with `base_invalid`

### Requirement: A second round inherits its base's examples
A candidate trained from a base SHALL list the base's fitting and calibration examples as inherited and only this round's rows as new, and those inherited examples are part of the consent check before fitting.

Evidence: src/learning/train.rs `publish`, `lineage_union` · tests/learning_worker.rs::a_base_must_be_the_pinned_eligible_candidate_of_the_parent_dataset

#### Scenario: Round two with one new training row
- **WHEN** a second round trains from the pinned, eligible base on a child dataset with one new training row
- **THEN** the candidate's `contributions.json` lists the base's examples as inherited and the new row as the only new fitting example

### Requirement: An incumbent must exist and be compatible
An `--incumbent` that is missing, invalid, or from another workspace or model function MUST be refused with `incumbent_invalid`; it is never silently dropped. A valid incumbent SHALL be evaluated on the same rows and reported beside the candidate.

Evidence: src/learning/train.rs `open_incumbent` · tests/learning_worker.rs::an_explicit_incumbent_that_is_missing_or_incompatible_refuses

#### Scenario: Missing incumbent
- **WHEN** `--incumbent` names a directory that does not exist
- **THEN** training fails with `incumbent_invalid`

### Requirement: Critical groups must have evaluation rows
`learning train` MUST refuse with `critical_slice_empty`, before the worker starts, when a critical group named in the run policy has no row in the evaluation split.

Evidence: src/learning/train.rs `train` · tests/learning_worker.rs::an_empty_critical_slice_refuses

#### Scenario: Critical group absent from evaluation
- **WHEN** the policy lists a critical group that has no evaluation row
- **THEN** training fails with `critical_slice_empty`

### Requirement: Evaluation states must carry a graph line
`learning train` MUST refuse with `state_invalid` when an evaluation row's state has no `graph: complete` or `graph: partial` line, because the query for the deterministic comparison is the text before the last such line.

Evidence: src/learning/eval.rs `project_query` · tests/learning_worker.rs::an_evaluation_state_without_a_coverage_line_refuses

#### Scenario: Hand-written state without a graph line
- **WHEN** an evaluation row's state is plain text with no `graph:` line and training is run on a dataset containing it
- **THEN** training fails with `state_invalid`

### Requirement: Training runs exactly the requested number of updates
A training run SHALL perform exactly `max_steps` updates, visiting the train rows one at a time in an order fixed by the policy seed and starting a new pass when the rows run out.

Evidence: src/learning/train.rs `epoch_order` · tests/learning_worker.rs::one_rows_and_rows_plus_one_steps_run_exactly_that_many_updates, src/learning/train.rs::tests::epochs_visit_every_row_once_in_a_seeded_order

#### Scenario: One step more than the row count
- **WHEN** the policy sets `max_steps` to the number of train rows plus one
- **THEN** the candidate's manifest reports that many steps completed and the unchanged count of distinct train rows

### Requirement: A completed run publishes a candidate directory
A completed `learning train` SHALL publish a directory holding `head.safetensors` (the fitted weights), `evaluation.json` (the evaluation report), `contributions.json` (every example used for fitting and calibration) and `manifest.json`, written last, which records each file's length and hash.

Evidence: src/learning/candidate.rs `write` · tests/learning_worker.rs::a_fake_run_publishes_a_complete_readable_candidate

#### Scenario: Successful run
- **WHEN** `learning train` completes
- **THEN** the output directory holds the four files, with every evaluation row in the report and every train and calibration row listed as a contribution

### Requirement: The evaluation report carries no state text
The evaluation report SHALL give, per evaluation row, identifiers, the options, the expected and routed option, the model's numbers and the outcome. It MUST NOT contain a row's state text.

Evidence: src/learning/eval.rs `CaseRow` · tests/learning_worker.rs::a_fake_run_publishes_a_complete_readable_candidate

#### Scenario: Reading a published report
- **WHEN** `evaluation.json` of a published candidate is read
- **THEN** it lists every evaluation row by example ID and group and contains none of the rows' state text

### Requirement: A completed run exits zero whether or not the candidate is eligible
`learning train` SHALL print one JSON object with `outcome: "completed"`, the candidate path and manifest hash, `eligible`, the `reasons` when it is not, the steps completed, the fitted temperature and `adopted`, and exit with code 0. A candidate that is not eligible is still published.

Evidence: src/learning/train.rs `Trained` · tests/learning_worker.rs::the_cli_completes_with_exit_0_and_a_concurrent_owner_is_store_busy

#### Scenario: Run through the CLI
- **WHEN** `foundry learning train` completes
- **THEN** the exit code is 0 and standard output is one JSON object with `outcome: "completed"`

### Requirement: One temperature is fitted on calibration rows only
A candidate SHALL carry exactly one temperature, fitted on the calibration rows only and chosen from the values k/20 for k from 10 to 60 (0.5 to 3.0). A calibration set that is empty or yields non-finite values MUST fail the run with `calibration_failed`.

Evidence: src/learning/eval.rs `fit_temperature` · tests/learning_worker.rs::a_calibration_failure_stops_the_run, src/learning/eval.rs::tests::the_grid_is_k_over_20_from_half_to_three

#### Scenario: Non-finite calibration output
- **WHEN** the worker returns a non-finite value for a calibration row
- **THEN** `learning train` fails with `calibration_failed`, exit code 1, and publishes nothing

### Requirement: Temperature ties take the lowest value
When several temperatures fit the calibration rows equally well, the fit SHALL choose the lowest, and the fit SHALL be able to choose either end of the grid.

Evidence: src/learning/eval.rs `fit_temperature` · src/learning/eval.rs::tests::exact_ties_take_the_lowest_temperature, ::the_fit_reaches_both_grid_edges

#### Scenario: Two temperatures tie
- **WHEN** every temperature on the grid gives exactly the same calibration loss
- **THEN** the candidate's temperature is 0.5

### Requirement: Inherited or out-of-range temperatures are refused
Wherever a candidate is read, a manifest carrying any temperature besides the one fitted value, such as a per-option table, MUST be refused with `inherited_temperature`, and a temperature below 0.5 or off the k/20 grid with `temperature_invalid`.

Evidence: src/learning/candidate.rs `parse_manifest` · tests/learning_worker.rs::the_real_upstream_bucket_temperatures_and_a_scalar_below_half_are_refused, src/learning/candidate.rs::tests::any_temperature_beside_the_one_scalar_is_inherited

#### Scenario: Incumbent with a per-option temperature table
- **WHEN** `--incumbent` names a candidate whose manifest also carries `temperature_by_options`
- **THEN** training fails with `inherited_temperature`

### Requirement: A prediction is accepted at or above the threshold, unrounded
In evaluation and in serving, a prediction SHALL be accepted exactly when its largest probability, compared without rounding, is at least the threshold. An exact tie between the two options goes to `graph`.

Evidence: src/learning/eval.rs `decide` · src/learning/eval.rs::tests::the_threshold_is_compared_unrounded, src/policy.rs::tests::an_exact_tie_takes_the_lexicographically_smallest_option, src/policy.rs::tests::the_threshold_reads_the_unrounded_maximum_not_the_reported_confidence

#### Scenario: Probability just under the threshold
- **WHEN** a candidate is evaluated at threshold 0.8 and a row's larger probability is 0.79999
- **THEN** the report lists that row with outcome `fallback`, not `accepted`

### Requirement: Eligibility is judged against the declared selection rules
The report SHALL mark a candidate eligible only when no row had invalid model output, at least one prediction was accepted, the share of accepted rows reaches `coverage_floor` and the accuracy on accepted rows reaches `accepted_accuracy_floor`. Every failed rule is listed in the report's reasons.

Evidence: src/learning/eval.rs `evaluate` · src/learning/eval.rs::tests::zero_accepted_rows_fail_and_paired_differences_are_reported

#### Scenario: Nothing reaches the threshold
- **WHEN** `learning train` completes and no evaluation prediction reaches the threshold
- **THEN** the printed result has `eligible: false` and its reasons include that no row was accepted

### Requirement: A candidate may not trail the comparators
A candidate MUST NOT be eligible when its per-group accuracy, using deterministic routing wherever the model did not accept, trails deterministic routing or the incumbent by more than `max_macro_accuracy_drop`, overall or in any critical group.

Evidence: src/learning/eval.rs `evaluate` · src/learning/eval.rs::tests::an_eligible_candidate_meets_every_floor_and_critical_group

#### Scenario: Worse than deterministic routing in a critical group
- **WHEN** the candidate's accuracy in a critical group is below deterministic routing's and the allowed drop is 0
- **THEN** the report marks the candidate not eligible and names that group in its reasons

### Requirement: The report states delivered evidence only when every row carries it
The report SHALL include an `economics` section only when every evaluation row is a `task_checker` row whose `label_evidence` is a JSON object giving, for both options, a boolean `pass` and an integer `tokens`. Otherwise the section is null.

Evidence: src/learning/eval.rs `option_evidence`, `economics` · src/learning/eval.rs::tests::economics_need_evidence_on_every_row_and_count_each_arm, src/learning/eval.rs::tests::only_task_checker_json_with_both_options_carries_economics_evidence

#### Scenario: One evaluation row without checker evidence
- **WHEN** one evaluation row was labeled by an operator with free-text evidence and `learning train` completes
- **THEN** the candidate's `evaluation.json` has `economics: null`

### Requirement: The evidence section compares three routings
The `economics` section SHALL count, for deterministic routing, for the candidate's routing and for the labeled option, the rows whose option passed and the tokens delivered, plus the routes that changed and how many of those gained or lost evidence. A token total that does not fit in 64 bits MUST be refused with `economics_overflow`.

Evidence: src/learning/eval.rs `Economics` · src/learning/eval.rs::tests::delivered_tokens_are_a_checked_sum

#### Scenario: Token total too large
- **WHEN** the evaluation rows' token counts add up to more than a 64-bit number can hold
- **THEN** training fails with `economics_overflow`

### Requirement: A failed training run publishes nothing
Any failure after the preflight checks MUST stop the worker, leave no candidate at the destination and exit with code 1, naming the cause: for example `worker_timeout`, `worker_failed`, `nonfinite_loss`, `nonfinite_gradient`, `frozen_encoder_changed` or `output_limit`.

Evidence: src/learning/train.rs `macos::run` · tests/learning_worker.rs::the_wall_clock_stops_and_reaps_a_hanging_worker, tests/learning_worker.rs::a_crashing_worker_is_a_named_failure

#### Scenario: Worker hangs past the wall clock
- **WHEN** the worker does not finish within the policy's `wall_seconds`
- **THEN** `learning train` fails with `worker_timeout`, exit code 1, the worker process is gone and no candidate directory exists

#### Scenario: Worker crashes
- **WHEN** the worker process exits during the run
- **THEN** training fails with `worker_failed` and nothing is published

### Requirement: Non-finite training values stop the run at once
A non-finite loss or gradient reported by the worker MUST stop the run immediately with `nonfinite_loss` or `nonfinite_gradient`, publishing nothing.

Evidence: src/learning/train.rs `macos::run` · tests/learning_worker.rs::nonfinite_loss_or_gradient_is_refused_immediately

#### Scenario: Loss becomes NaN
- **WHEN** the worker reports a loss that is not a finite number
- **THEN** `learning train` fails with `nonfinite_loss`, exit code 1, and no candidate exists

### Requirement: Worker replies must be fresh, single and in time
A duplicate, stale or drifted worker reply MUST end the run, and a final save reply that is repeated, arrives after the wall clock or loses its memory measurement MUST publish nothing.

Evidence: src/learning/train.rs `macos::run` · tests/learning_worker.rs::duplicate_stale_or_drifted_replies_are_terminal, ::a_duplicate_final_saved_reply_publishes_nothing, ::a_valid_final_saved_reply_after_the_wall_clock_is_refused

#### Scenario: Final save after the wall clock
- **WHEN** the worker's otherwise valid final save reply arrives after `wall_seconds`
- **THEN** the run fails and no candidate directory exists

### Requirement: Saved weights are validated before publication
The saved weights MUST hold exactly the trainable tensors as finite 32-bit floats with the hash the worker reported, and the untrained parts of the model MUST be unchanged. A violation fails the run with `artifact_invalid`, `nonfinite_weight` or `frozen_encoder_changed`.

Evidence: src/learning/candidate.rs `validate_head` · tests/learning_worker.rs::malformed_missing_or_tampered_head_output_is_refused, tests/learning_worker.rs::a_frozen_encoder_that_changes_during_training_is_refused

#### Scenario: Weights file missing a tensor
- **WHEN** the worker saves a weights file that lacks one expected tensor
- **THEN** training fails with `artifact_invalid`, exit code 1

#### Scenario: Non-finite weight
- **WHEN** the saved weights contain a non-finite value
- **THEN** training fails with `nonfinite_weight`

### Requirement: The weights file header is checked exactly
The saved weights file's header SHALL round-trip and name exactly the trainable tensor set; a malformed header MUST be refused.

Evidence: src/decision_model.rs `safetensors` · src/decision_model.rs::tests::the_safetensors_header_round_trips_and_checks_the_exact_set, ::malformed_safetensors_headers_are_refused

#### Scenario: Header names an extra tensor
- **WHEN** a saved weights header lists a tensor outside the trainable set
- **THEN** the weights are refused and nothing is published

### Requirement: The candidate is held to the output ceiling
The whole candidate, manifest included, MUST fit within the run policy's `output_bytes`. A larger candidate MUST be refused with `output_limit` before anything is written to the destination.

Evidence: src/learning/candidate.rs `write` · src/learning/candidate.rs::tests::the_output_ceiling_counts_the_manifest_and_refuses_one_byte_over, tests/learning_worker.rs::the_output_quota_is_enforced_per_file_and_in_total

#### Scenario: Candidate one byte over
- **WHEN** the candidate's files total one byte more than `output_bytes`
- **THEN** the run fails with `output_limit` and nothing is written

### Requirement: A write failure leaves nothing and can be retried
When writing the candidate fails, for example on a full disk, `learning train` MUST exit with code 1 and `output_write`, leave nothing at the destination and leave neighbouring candidates unchanged. Running the same command again SHALL complete.

Evidence: src/learning/candidate.rs `write_member` · tests/learning_worker.rs::disk_full_during_head_and_manifest_writes_leaves_nothing_and_retries_cleanly

#### Scenario: Disk full while writing the manifest
- **WHEN** the manifest write fails for lack of space
- **THEN** the command fails with `output_write`, the destination does not exist, and a retry with space available completes

### Requirement: A cancelled training run exits 130 with no output
A cancelled `learning train` MUST exit with code 130 and leave no candidate directory.

Evidence: src/error.rs `FoundryError::exit_code` · tests/learning_worker.rs::cancellation_exits_130_with_no_output

#### Scenario: Run interrupted by the operator
- **WHEN** a running `learning train` is cancelled
- **THEN** it exits with code 130 and the destination does not exist

### Requirement: An occupied candidate destination is adopted only when it is this run's candidate
When training finishes and finds its destination holding a candidate, it SHALL report `adopted: true` only if that candidate's manifest is byte-identical to this run's and every member validates in full. Anything else MUST be refused with `output_exists` and left untouched.

Evidence: src/learning/train.rs `publish` · tests/learning_worker.rs::an_occupied_identical_candidate_is_adopted_only_when_every_member_validates

#### Scenario: Leftover candidate with truncated weights
- **WHEN** the destination holds this run's manifest but its weights file was truncated
- **THEN** training fails with `output_exists` and the directory is left as found

#### Scenario: Same run repeated after a lost response
- **WHEN** the same training run is repeated and finds exactly its own complete candidate
- **THEN** it completes with `adopted: true`

### Requirement: Selecting a candidate writes a new policy config
`foundry learning select --candidate DIR --isolation-profile FILE --out CONFIG` SHALL read the candidate back in full and write a config (version 2) pinning the candidate's absolute path, manifest hash, model function hash, report hash, evaluated threshold and the isolation profile path.

Evidence: src/policy.rs `select` · tests/policy.rs::select_writes_new_configs_refuses_overwrite_and_restart_rolls_back

#### Scenario: First selection
- **WHEN** `learning select` is run for an eligible candidate that passes every check
- **THEN** it exits with code 0, prints `outcome: "selected"` with the candidate hash and threshold, and the new file has `v: 2` and `enabled: true`

### Requirement: Selection never overwrites a config
An existing `--out` file MUST be refused with `output_exists` and exit code 2. The existing file's bytes stay unchanged and no partial file is left behind.

Evidence: src/policy.rs `publish_config` · tests/policy.rs::select_writes_new_configs_refuses_overwrite_and_restart_rolls_back

#### Scenario: Output file already exists
- **WHEN** `--out` names an existing config file
- **THEN** the command exits with code 2 and error code `output_exists`

### Requirement: An ineligible candidate is never selected
`learning select` MUST refuse a candidate whose report says it is not eligible with `candidate_ineligible`. There is no override.

Evidence: src/policy.rs `select` · tests/policy.rs::select_refuses_an_ineligible_candidate_and_withdrawn_consent

#### Scenario: Ineligible candidate
- **WHEN** `learning select` is run for a candidate that training published as not eligible
- **THEN** it fails with `candidate_ineligible` and no config is written

### Requirement: Selection checks current consent again
`learning select` MUST refuse with `contribution_changed` when the current stored row of any example the candidate was fitted, calibrated or evaluated on was withdrawn, relabeled, or had its input or rights statement changed since training.

Evidence: src/policy.rs `check_current_consent` · tests/policy.rs::select_refuses_a_changed_rights_assertion_on_an_evaluated_example

#### Scenario: Consent withdrawn after training
- **WHEN** an example the candidate was trained on is recorded again with `allow_training: false`
- **THEN** `learning select` fails with `contribution_changed`

#### Scenario: Rights statement changed on an evaluated example
- **WHEN** only the `rights_ref` of an example in the candidate's evaluation set was changed after training
- **THEN** `learning select` fails with `contribution_changed`

### Requirement: Selection requires a net gain in delivered evidence
`learning select` MUST refuse with `economics_unknown` when the report has no `economics` section, and with `candidate_no_benefit` unless the candidate's routing gains required evidence on more evaluation tasks than it loses against deterministic routing. Fewer tokens for the same evidence is not a gain.

Evidence: src/policy.rs `economics_gate` · tests/policy.rs::select_requires_a_net_evidence_gain_over_deterministic_routing

#### Scenario: Routing changes tokens but not evidence
- **WHEN** both options deliver every evaluation task and the candidate only picks the cheaper one more often
- **THEN** `learning select` exits with code 2 and error code `candidate_no_benefit`, and nothing is written

#### Scenario: Report without the evidence section
- **WHEN** the candidate's report has `economics: null`
- **THEN** `learning select` fails with `economics_unknown`

### Requirement: The lifecycle-check flag waives only the evidence gate
`learning select --lifecycle-check` SHALL select an otherwise valid candidate that fails the evidence gate, for verifying install and serving mechanics. The config and the command's output carry `"lifecycle_check": true`; a normal selection carries no such field. Every other check still applies.

Evidence: src/policy.rs `SelectRequest` · tests/policy.rs::lifecycle_check_selects_and_serves_a_no_benefit_candidate_visibly

#### Scenario: No-benefit candidate selected for lifecycle verification
- **WHEN** `learning select --lifecycle-check` is run for a candidate that would otherwise be refused with `candidate_no_benefit`
- **THEN** the config is written with `"lifecycle_check": true`

### Requirement: A lifecycle-check config is always visibly marked
Every `status` report for a config carrying the mark, whether it is serving, failed to start or is only being inspected, MUST show `"lifecycle_check": true`. In a config the mark is accepted only as `true`; any other value makes the config invalid.

Evidence: src/policy.rs `marked`, `PolicyConfig::parse` · tests/policy.rs::lifecycle_check_selects_and_serves_a_no_benefit_candidate_visibly

#### Scenario: Marked config that failed to start
- **WHEN** an owner is started with a marked config but without `--development-isolation`
- **THEN** `status` shows the policy `unavailable` with `"lifecycle_check": true`

#### Scenario: Mark edited to false
- **WHEN** a config's `lifecycle_check` is changed to `false`
- **THEN** `status --policy-config` reports reason `policy_config_invalid` and no mark

### Requirement: Learned routing is off unless a policy config is given
Without `--policy-config`, or with a config that is exactly `{"v":2,"enabled":false}`, `foundry context` and `foundry mcp` SHALL behave byte-for-byte as they do without this subsystem: no worker starts, responses carry no `route:` segment and `status` reports `"policy": {"state": "disabled"}`.

Evidence: src/policy.rs `Policy::off` · tests/policy.rs::the_mcp_owner_serves_routes_reports_and_rolls_back_by_restart

#### Scenario: Disabled config on the CLI
- **WHEN** `foundry context QUERY --policy-config FILE` is run with a disabled config
- **THEN** the output is identical to `foundry context QUERY`

#### Scenario: MCP server without a policy
- **WHEN** an MCP server is started with no `--policy-config` and its `status` tool is called
- **THEN** the result has `"policy": {"state": "disabled"}`

### Requirement: The policy config is strict
A policy config SHALL be strict JSON of at most 64 KiB with `v: 2` and either `enabled: false` alone or `enabled: true` with exactly the fields `learning select` writes. A malformed file, an unknown, missing, null or repeated field, another version, a relative path or a malformed hash makes it `policy_config_invalid`.

Evidence: src/policy.rs `PolicyConfig::parse` · src/policy.rs::tests::config_v2_is_strict

#### Scenario: Extra field named latest
- **WHEN** an enabled config carries an extra field `latest`
- **THEN** `foundry status --policy-config FILE` reports the policy `unavailable` with reason `policy_config_invalid`

### Requirement: A config must still match the candidate it names
At start, a config whose candidate hash, model function, report hash or threshold no longer matches the candidate on disk MUST be treated as `policy_config_invalid`. The threshold cannot be edited to reuse a candidate's eligibility.

Evidence: src/policy.rs `verify_config` · tests/policy.rs::invalid_configs_and_failed_starts_keep_deterministic_routing, tests/policy.rs::the_worker_refuses_a_request_for_another_candidate

#### Scenario: Threshold edited by hand
- **WHEN** a selected config's `threshold` is changed and an owner is started with it
- **THEN** `status` reports the policy `unavailable` with reason `policy_config_invalid`

#### Scenario: Report altered after selection
- **WHEN** one byte is appended to the candidate's `evaluation.json` after the config was written
- **THEN** the policy is `unavailable` with reason `policy_config_invalid`

### Requirement: A policy that cannot start never blocks retrieval
When the config is invalid, `--development-isolation` is missing, the tokenizer or checkpoint does not match the candidate, or the worker does not load in time, `foundry mcp` and `foundry context` MUST still serve with deterministic routing, and every `auto` context carries `route:fallback:policy_unavailable`.

Evidence: src/policy.rs `Policy::start` · tests/policy.rs::invalid_configs_and_failed_starts_keep_deterministic_routing

#### Scenario: Development isolation flag missing
- **WHEN** `foundry context QUERY --policy-config FILE` is run with a valid enabled config but without `--development-isolation`
- **THEN** the command succeeds and its header carries `route:fallback:policy_unavailable`

#### Scenario: Checkpoint differs from the candidate's
- **WHEN** the isolation profile points at a checkpoint with other weights than the candidate was trained from
- **THEN** `status` reports the policy `unavailable` with reason `checkpoint_invalid` and routing stays deterministic

### Requirement: Startup checks the evidence gate again
At start, a config naming a candidate that fails the evidence gate MUST be `policy_config_invalid`, with `economics_unknown` or `candidate_no_benefit` and the counts in the status detail, unless the config carries the lifecycle-check mark.

Evidence: src/policy.rs `verify_config` · tests/policy.rs::startup_refuses_a_config_naming_a_candidate_without_a_net_evidence_gain

#### Scenario: Hand-written config for a no-benefit candidate
- **WHEN** an owner is started with a hand-written config naming a candidate whose routing gains no evidence
- **THEN** `status` reports reason `policy_config_invalid` with `candidate_no_benefit` in the detail

### Requirement: Only automatic context routing consults the policy
A served policy SHALL be consulted only for `context` requests whose strategy is `auto`. Those responses gain one header segment, `route:policy` or `route:fallback:<reason>`. An explicit `search` or `graph` strategy and every `search` request MUST be byte-identical to an owner without a policy and cause no model call.

Evidence: src/policy.rs `Policy::route` · tests/policy.rs::explicit_strategy_and_a_stale_graph_bypass_the_policy

#### Scenario: Explicit strategy with a policy installed
- **WHEN** the `context` tool is called with `strategy: "graph"` on a server started with an enabled policy
- **THEN** the response equals the one from a server without a policy and has no `route:` segment

#### Scenario: Automatic strategy with a policy installed
- **WHEN** the `context` tool is called without a strategy on that server
- **THEN** the response header carries `route:policy` or `route:fallback:` followed by a reason

### Requirement: With several roots the policy decides once
In a server that admits several roots, the policy SHALL route the primary root, and the other roots follow that decision without the policy being consulted again.

Evidence: src/policy.rs `Policy::route` · tests/policy.rs::a_policy_chosen_graph_reaches_the_reference_root_holding_the_definition

#### Scenario: Definition held by a reference root
- **WHEN** the policy routes a query to graph and the definition it names lives in a second admitted root
- **THEN** the response includes that root's graph evidence under the same decision

### Requirement: Without a current graph the policy is not asked
When no compiler graph is current for the store, a served policy MUST route deterministically without a model call and name `graph_unavailable` or `graph_stale` as the fallback reason.

Evidence: src/policy.rs `Serving::route` · tests/policy.rs::explicit_strategy_and_a_stale_graph_bypass_the_policy

#### Scenario: Source edited after the graph import
- **WHEN** a source file changes after the graph import and an `auto` context is requested
- **THEN** the header carries `route:fallback:graph_stale` and the worker received no prediction request

### Requirement: An oversized input falls back without stopping the policy
When the composed state is over 16 KiB or renders to more than 1024 tokens, the request MUST be routed deterministically with `route:fallback:policy_input_oversize` and no model call. The policy stays enabled for later requests.

Evidence: src/policy.rs `Serving::route` · tests/policy.rs::an_oversized_state_falls_back_before_any_dispatch

#### Scenario: Very long query
- **WHEN** an `auto` context is requested with a query of several hundred distinct words
- **THEN** the header carries `route:fallback:policy_input_oversize` and `status` still reports the policy `enabled`

### Requirement: The policy decides only at or above its threshold
The owner SHALL use the policy's choice only when the reply's larger probability is at least the config's threshold; the header then carries `route:policy`. Below it the request is routed deterministically with `route:fallback:policy_abstained`. The confidence the worker reports never decides.

Evidence: src/policy.rs `Serving::route` · tests/policy.rs::the_threshold_reads_the_unrounded_maximum_and_abstention_is_deterministic

#### Scenario: Probability exactly at the threshold
- **WHEN** the threshold is 0.6 and the reply's larger probability is exactly 0.6
- **THEN** the header carries `route:policy`

#### Scenario: Reported confidence above an unmet threshold
- **WHEN** the larger probability is 0.59999 and the reported confidence is above 0.6
- **THEN** the header carries `route:fallback:policy_abstained`

### Requirement: One prediction at a time with none waiting
The policy SHALL run one prediction at a time. A request that arrives while a prediction is still running MUST be routed deterministically with `route:fallback:policy_busy` and nothing is sent to the worker for it.

Evidence: src/learning/serve.rs `Refused::Busy` · tests/policy.rs::timeouts_fall_back_alone_keep_the_slot_and_three_terminate

#### Scenario: Second request during a slow prediction
- **WHEN** a second `auto` context arrives while an earlier prediction is still running
- **THEN** it carries `route:fallback:policy_busy` and the worker received one request, not two

### Requirement: A prediction never uses up the request's time
A prediction SHALL wait at most 2 seconds or half the time left before the request's read deadline, whichever is shorter. When that wait would be under 50 milliseconds nothing is sent and the reason is `policy_insufficient_time`.

Evidence: src/learning/serve.rs `PREDICT_CEILING`, `PREDICT_FLOOR` · tests/policy.rs::a_short_read_deadline_still_delivers_the_baseline, src/learning/serve.rs::tests::the_wait_leaves_the_fallback_half_the_remaining_time_or_is_skipped

#### Scenario: Slow prediction under a short deadline
- **WHEN** a prediction would take 3 seconds and the request's read deadline is 800 milliseconds away
- **THEN** the request is answered with deterministic routing and no deadline error

### Requirement: A timed-out prediction affects only its own request
A prediction not delivered within its wait MUST make only that request fall back, with `route:fallback:policy_timeout`. Its late reply is discarded and never used for another request.

Evidence: src/learning/serve.rs `PolicyWorker` · tests/policy.rs::a_reply_read_but_not_published_by_the_ceiling_is_one_timeout, tests/policy.rs::a_reply_published_after_its_ceiling_is_a_timeout_whoever_locks_first

#### Scenario: Late reply followed by a fresh request
- **WHEN** a prediction times out, its reply arrives later, and a new `auto` context is then requested
- **THEN** the first response carries `route:fallback:policy_timeout` and the new request is routed by its own prediction, not the late one

### Requirement: Three timeouts in a row stop the policy
Three prediction timeouts in a row, with no on-time reply between them, MUST stop the worker. The policy then reports `unavailable` with reason `prediction_timeouts` until the owner is restarted. Busy requests neither count toward nor reset the three.

Evidence: src/learning/serve.rs `TIMEOUT_LIMIT` · tests/policy.rs::timeouts_fall_back_alone_keep_the_slot_and_three_terminate

#### Scenario: Third consecutive timeout
- **WHEN** three predictions in a row time out
- **THEN** `status` shows `state: "unavailable"`, `reason: "prediction_timeouts"` and `consecutive_timeouts: 3`, and the next `auto` context carries `route:fallback:policy_unavailable`

#### Scenario: On-time reply between timeouts
- **WHEN** a prediction times out and the next one is delivered in time
- **THEN** `status` shows `consecutive_timeouts: 0`

### Requirement: An invalid reply ends the policy until restart
A reply that does not name the loaded candidate and the request's exact input, has a wrong, missing or extra field, gives probabilities that are out of range or do not sum to 1, or states a choice or confidence that does not follow from them MUST grant no route and stop the worker.

Evidence: src/policy.rs `validate_reply` · tests/policy.rs::malformed_or_wrong_identity_replies_are_terminal_and_grant_nothing, src/policy.rs::tests::a_malformed_distribution_or_choice_never_validates

#### Scenario: Probabilities that do not sum to one
- **WHEN** the worker's reply gives probabilities summing to 0.9
- **THEN** the request is routed deterministically and `status` reports `unavailable` with reason `reply_invalid`

#### Scenario: Reply for another candidate
- **WHEN** the reply names a candidate other than the one the owner loaded
- **THEN** `status` reports `unavailable` with reason `reply_identity_mismatch`

### Requirement: A dead worker is not restarted
When the worker exits, the policy MUST report `unavailable` with reason `worker_failed` and route every later request deterministically. The worker is not started again until the owner is restarted.

Evidence: src/learning/serve.rs `PolicyWorker` · tests/policy.rs::a_dead_worker_is_terminal_and_owner_eof_ends_the_worker

#### Scenario: Worker dies during a prediction
- **WHEN** the worker process exits while a prediction is in progress
- **THEN** `status` reports reason `worker_failed` and later `auto` contexts carry `route:fallback:policy_unavailable`

### Requirement: Status reports the policy state
`status` SHALL include a `policy` object. A serving policy gives `state: "enabled"`, the candidate hash, the threshold, `consecutive_timeouts` and `busy`. A policy that cannot serve gives `state: "unavailable"`, a `reason`, a `detail` of at most 512 characters and the candidate hash when known.

Evidence: src/policy.rs `Policy::status` · tests/policy.rs::the_mcp_owner_serves_routes_reports_and_rolls_back_by_restart

#### Scenario: Serving owner
- **WHEN** the `status` tool is called on a server started with a valid config and `--development-isolation`
- **THEN** `policy.state` is `enabled` and `policy.candidate` is the candidate's manifest hash

### Requirement: Status can inspect a config without starting a worker
`foundry status --policy-config FILE` SHALL validate the config as an owner would at start, without starting a worker, and report `enabled` with `resident: false`, or `unavailable` with reason `policy_config_invalid`. The other status fields are unchanged.

Evidence: src/policy.rs `Policy::inspect` · tests/policy.rs::the_cli_keeps_output_identical_without_a_policy_and_reports_it

#### Scenario: Inspecting a selected config
- **WHEN** `foundry status --policy-config FILE` is run with a selected config
- **THEN** `policy.state` is `enabled` and `policy.candidate` is the candidate's manifest hash

#### Scenario: Inspecting a file that is not a config
- **WHEN** the file contains `[]`
- **THEN** `policy.state` is `unavailable` and `policy.reason` is `policy_config_invalid`

### Requirement: Rollback is a restart
An owner SHALL serve exactly the policy config it was started with. Switching to another candidate, or back to none, is done by restarting with a different config file or without one; there is no live switch and no automatic promotion.

Evidence: src/policy.rs `Policy::start` · tests/policy.rs::the_mcp_owner_serves_routes_reports_and_rolls_back_by_restart

#### Scenario: Restart with the previous config
- **WHEN** an owner serving candidate B is stopped and started again with candidate A's config
- **THEN** `status` names candidate A

#### Scenario: Restart without a config
- **WHEN** the owner is restarted with no `--policy-config`
- **THEN** an `auto` context is byte-identical to the one served before any policy was installed

### Requirement: Selecting, serving and rolling back change no user data
Selecting a candidate, serving it, restarting and rolling back MUST NOT change the project store: source, memory, graph, feedback and the semantic cache stay as they were.

Evidence: src/policy.rs `select`, `Policy::start` · tests/policy.rs::select_writes_new_configs_refuses_overwrite_and_restart_rolls_back

#### Scenario: Full select, serve and rollback cycle
- **WHEN** two candidates are selected, each is served in turn and the owner is then restarted without a policy
- **THEN** every store table and the semantic cache are identical to their state before the first selection

### Requirement: The policy does not depend on semantic retrieval
A served policy SHALL keep routing when the optional semantic retrieval lane could not start; each reports its own state in the response header.

Evidence: src/policy.rs `Serving::route` · tests/policy.rs::missing_nemotron_does_not_disable_the_policy

#### Scenario: Semantic worker unavailable
- **WHEN** an owner is started with an enabled policy and a semantic profile whose worker cannot start, and an `auto` context is requested
- **THEN** the header still carries a `route:` segment from the policy

### Requirement: The removed legacy router flag is refused with guidance
`foundry context --laya-port PORT` MUST be refused with `unsupported_mode` and exit code 2. The message names `learning select` and `--policy-config` as the replacement.

Evidence: src/cli.rs `removed_laya_port` · tests/policy.rs::the_cli_keeps_output_identical_without_a_policy_and_reports_it

#### Scenario: Old flag still in a host configuration
- **WHEN** `foundry context QUERY --laya-port 8765` is run
- **THEN** it exits with code 2 and error code `unsupported_mode`, and the message mentions `learning select` and `--policy-config`

### Requirement: Learning commands share one set of exit codes
The learning commands SHALL exit with 0 on completion, 2 for an invalid input or a refusal before work starts, 3 when the store is held by another process, 1 for a failure while writing output or running the worker, and 130 when cancelled.

Evidence: src/error.rs `FoundryError::exit_code`, `LEARNING_EXECUTION_CODES` · tests/learning_worker.rs::the_cli_completes_with_exit_0_and_a_concurrent_owner_is_store_busy

#### Scenario: Refusal before work starts
- **WHEN** `learning select` refuses a candidate with `candidate_no_benefit`
- **THEN** the exit code is 2

#### Scenario: Failure during the run
- **WHEN** `learning train` fails with `worker_failed`
- **THEN** the exit code is 1
