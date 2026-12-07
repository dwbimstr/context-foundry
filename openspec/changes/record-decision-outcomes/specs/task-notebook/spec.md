# Spec Delta: task-notebook

## ADDED Requirements

### Requirement: record_outcome saves an attributed check result beside a rule
`record_outcome` SHALL require `expected_revision`, `entry_id`, `handle`, `check`, `result` and `author`, accept `output_sha256` and no other field. A commit SHALL consume one revision, anchor the checked bytes and reply `outcome: "committed"` with the record. MCP offers it only with `--experimental-task-context`.

Evidence: proposed, src/task_context.rs, src/mcp/task_context.schema.json · tests/task_context.rs::recorded_outcomes_annotate_rules_and_go_stale_with_the_checked_code (to be written)

#### Scenario: Recording a failed behavior check
- **WHEN** a caller sends `record_outcome` for a current decision with a fresh handle, `check: "archive reader CLI regression"`, `result: "failed"`, a 64-character `output_sha256` and an author
- **THEN** the reply has `outcome: "committed"`, the notebook revision advances by one, and the reply's record holds the handle, check, result, digest, author and new revision

#### Scenario: An unknown field
- **WHEN** a caller sends `record_outcome` with an extra field `verified: true`
- **THEN** the request is refused as an invalid argument and the notebook revision does not advance

### Requirement: An outcome belongs only to a current rule
`record_outcome` MUST be refused as an invalid argument unless `entry_id` names a selected, not superseded entry of kind decision, constraint or requirement in a notebook that is not a saved change proposal. A captured original MUST be refused.

Evidence: proposed, `Task::record_outcome` in src/task_context.rs · tests/task_context.rs::outcome_records_refuse_what_they_cannot_attribute (to be written)

#### Scenario: An outcome on an observation
- **WHEN** a caller sends `record_outcome` naming an entry of kind observation
- **THEN** the call fails with an invalid-argument error saying an outcome needs a current decision, constraint or requirement

#### Scenario: An outcome on a superseded decision
- **WHEN** a caller sends `record_outcome` naming a decision that a later entry supersedes
- **THEN** the call fails with an invalid-argument error and the notebook revision does not advance

### Requirement: The checked handle must be fresh
The `handle` of `record_outcome` MUST pass the checks of a new source link: the notebook's workspace, an indexed file at its current hash and a valid, non-empty range. Otherwise the write SHALL fail with `wrong_workspace`, `not_found`, `stale_handle` or `invalid_range`. It need not equal a link of the rule.

Evidence: proposed, `verified_link_span` in src/store.rs · tests/task_context.rs::outcome_records_refuse_what_they_cannot_attribute (to be written)

#### Scenario: Recording against an earlier version of the file
- **WHEN** a caller sends `record_outcome` with a handle carrying the hash of a file version that is no longer indexed
- **THEN** the call fails with `stale_handle` and `inspect` reports the same revision as before

### Requirement: A measured result needs the output digest
`result` MUST be `passed`, `failed` or `not_run`. A `passed` or `failed` record MUST carry `output_sha256`, 64 lowercase hexadecimal characters; a `not_run` record MAY carry one. Any other value or a missing digest SHALL be refused as an invalid argument. Foundry does not run the check or verify the digest.

Evidence: proposed, `Task::record_outcome` in src/task_context.rs · tests/task_context.rs::outcome_records_refuse_what_they_cannot_attribute (to be written)

#### Scenario: A passed result without a digest
- **WHEN** a caller sends `record_outcome` with `result: "passed"` and no `output_sha256`
- **THEN** the call fails with an invalid-argument error saying a passed or failed result needs `output_sha256`

#### Scenario: An unknown result
- **WHEN** a caller sends `record_outcome` with `result: "applied"`
- **THEN** the call fails with an invalid-argument error naming the three allowed results

#### Scenario: A check that could not run
- **WHEN** a caller sends `record_outcome` with `result: "not_run"` and no digest
- **THEN** the record is committed

### Requirement: Outcome text fields are bounded
`record_outcome` MUST be refused as an invalid argument when `author` is blank or longer than 256 bytes or `check` is blank or longer than 128 bytes, before the handle is examined.

Evidence: proposed, `text` in src/task_context.rs called from `Task::record_outcome` · tests/task_context.rs::outcome_records_refuse_what_they_cannot_attribute (to be written)

#### Scenario: A blank author
- **WHEN** a caller sends `record_outcome` with `author` set to spaces only
- **THEN** the call fails with an invalid-argument error about a blank or oversized text field and the revision does not advance

### Requirement: record_outcome is bound to the notebook revision
`record_outcome` MUST be refused with `conflict` when `expected_revision` is not the notebook's current revision. When the entry's latest record already holds the same handle, check, result, digest and author, the call SHALL reply `outcome: "existing"` and consume no revision.

Evidence: proposed, `Engine::task_mutate` in src/task_context.rs · tests/task_context.rs::recorded_outcomes_annotate_rules_and_go_stale_with_the_checked_code (to be written)

#### Scenario: An exact retry
- **WHEN** a caller repeats a committed `record_outcome` with the same fields and the notebook's new revision
- **THEN** the reply has `outcome: "existing"` and the revision does not advance

#### Scenario: A stale revision
- **WHEN** a caller sends `record_outcome` with an `expected_revision` older than the notebook's revision
- **THEN** the call fails with `conflict`

### Requirement: An outcome record leaves the entry untouched
An outcome record SHALL be stored beside the entry, never in it. The entry's text, ID, digests, source links, link state and decision reference MUST stay what they were.

Evidence: proposed, stored entry record in src/task_context.rs · tests/task_context.rs::recorded_outcomes_annotate_rules_and_go_stale_with_the_checked_code (to be written)

#### Scenario: Exporting before and after an outcome
- **WHEN** a caller exports a notebook through `foundry task-context` before and after recording an outcome on a decision
- **THEN** the two exported entries differ only by one added outcome record

### Requirement: Each rule keeps at most eight outcome records
`inspect` and CLI `export` SHALL list an entry's outcome records under `outcomes`, oldest first, each with handle, anchor, check, result, digest when given, author and revision. An entry SHALL hold at most eight; a ninth drops the oldest.

Evidence: proposed, stored entry record in src/task_context.rs · tests/task_context.rs::recorded_outcomes_annotate_rules_and_go_stale_with_the_checked_code (to be written)

#### Scenario: The ninth outcome
- **WHEN** a ninth outcome is recorded on one decision
- **THEN** `inspect` lists the eight most recent records and the entry is otherwise unchanged

### Requirement: A malformed stored outcome record is refused
A notebook whose stored outcome records are malformed MUST be refused instead of read as fact: more than eight on an entry, any on an entry that is not a rule or is a captured original, an unknown result, a passed or failed record without a valid digest, a foreign workspace in the handle, a bad anchor or an impossible revision.

Evidence: `Task::outcomes_valid` in src/task_context.rs · tests/task_context.rs::stored_outcome_records_are_read_validated_and_listed (slice 10a, 2026-12-07)

#### Scenario: A stored record with an unknown result
- **WHEN** a caller inspects a notebook whose stored outcome record holds `result: "applied"`
- **THEN** the read fails with an error instead of showing the entry
