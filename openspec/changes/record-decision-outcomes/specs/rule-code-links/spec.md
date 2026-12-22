# Spec Delta: rule-code-links

## ADDED Requirements

### Requirement: A gov row carries the rule's latest check outcome
With `--experimental-task-context`, a `gov:` row for a rule holding an outcome record SHALL carry `check_outcome` for its latest record: `state`, `result`, `check`, `handle`, `output_sha256` when given, `author`, `revision` and `basis: "caller_report"`. A rule with no record SHALL get no `check_outcome` key.

Evidence: src/task_context/governance.rs · tests/task_context.rs::recorded_outcomes_annotate_rules_and_go_stale_with_the_checked_code (built 2026-12-07)

#### Scenario: Retrieving code whose rule passed its check
- **WHEN** a client retrieves a function linked from a decision whose latest outcome is `passed` against bytes that are still fresh
- **THEN** the `gov:` row has `status: "current"` and `check_outcome` with `state: "passed"` and `basis: "caller_report"`

#### Scenario: Retrieving code whose rule has no outcome
- **WHEN** a client retrieves a function linked from a decision with no outcome record
- **THEN** the `gov:` row has no `check_outcome` key and is byte-identical to the row before this change

### Requirement: The outcome state separates measured results from inconclusive ones
While the checked handle is fresh, `check_outcome.state` SHALL equal the result for `passed` and `failed`, and SHALL be `inconclusive` for `not_run`. A `not_run` record MUST NOT read as `failed`.

Evidence: `check_outcome` in src/task_context.rs · tests/task_context.rs::recorded_outcomes_annotate_rules_and_go_stale_with_the_checked_code (built 2026-12-07)

#### Scenario: A check that crashed before measuring
- **WHEN** a client retrieves code whose rule's latest outcome is `not_run`
- **THEN** the `gov:` row's `check_outcome` has `result: "not_run"` and `state: "inconclusive"`

### Requirement: An outcome needs review once its checked code changes
When the checked handle is no longer fresh, `check_outcome.state` SHALL be `needs_review` with `bytes` found as for a stale link: `moved`, `comment_only`, `changed`, `repeated`, `unchecked` or `missing`. The state is derived at each read; only a new record against fresh bytes makes it measured again.

Evidence: `check_outcome` in src/task_context.rs · tests/task_context.rs::recorded_outcomes_annotate_rules_and_go_stale_with_the_checked_code (built 2026-12-07)

#### Scenario: Editing the checked function
- **WHEN** a `failed` outcome was recorded, the checked function's body is then edited and reindexed, and a caller asks `find_decisions`
- **THEN** the candidate's `check_outcome` has `state: "needs_review"`, `result: "failed"` and `bytes: "changed"`

#### Scenario: Only a comment changed in the checked function
- **WHEN** a `passed` outcome was recorded against a Rust function, a `//` comment is then added inside it and the file is reindexed
- **THEN** `check_outcome` has `state: "needs_review"`, `result: "passed"` and `bytes: "comment_only"`

#### Scenario: A new record against the edited code
- **WHEN** a caller records `passed` against a fresh handle for the edited function
- **THEN** `check_outcome` reads `state: "passed"` at the new handle and `inspect` still lists the earlier `failed` record

### Requirement: A whole checked file that grew reads changed
When the checked handle spans its whole file and that file's bytes are found intact inside a longer file, `check_outcome.bytes` SHALL be `changed`, not `moved`: the file the check read changed, as `changed_in_working_tree` says before a reindex.

Evidence: `checked_bytes` in src/task_context.rs · tests/task_context.rs::a_whole_checked_file_that_grows_reads_changed_after_reindex

#### Scenario: A whole checked file grows
- **WHEN** a `passed` outcome was recorded against a whole file, a line is then appended after its old bytes and the file is reindexed
- **THEN** `check_outcome` has `state: "needs_review"` and `bytes: "changed"`

### Requirement: Recording an outcome never re-confirms a link or changes a row's status
Recording an outcome MUST NOT re-confirm a source link, turn a `stale_link` or `moved_link` row `current`, or add or remove a `gov:` row. The row's `status` SHALL depend only on the rule's links.

Evidence: `Engine::governing_entries` in src/task_context/governance.rs · tests/task_context.rs::recorded_outcomes_annotate_rules_and_go_stale_with_the_checked_code (built 2026-12-07)

#### Scenario: A passed outcome on a moved rule
- **WHEN** a rule's link moved and a caller records `passed` against the code at its new position
- **THEN** a read of that code still has a `moved_link` row, now carrying `check_outcome` with `state: "passed"`

### Requirement: Outcome detail counts against the read's bounds
`check_outcome` SHALL be counted in the `gov:` lines' token budget and in the read's tokens, as the rest of the row is. When a bound cuts rows, the existing `gov: partial` line SHALL be added; a row MUST NOT be sent with its outcome removed.

Evidence: `governed_read` in src/mcp/tools.rs · tests/task_context.rs::recorded_outcomes_annotate_rules_and_go_stale_with_the_checked_code (built 2026-12-07)

#### Scenario: A budget that holds the code but not its row with outcome
- **WHEN** a client retrieves linked code with a token budget that holds the source delivery and not the `gov:` row with its `check_outcome`
- **THEN** the reply carries `gov: partial` with `shown: 0` and no row, and no `check_outcome` text

#### Scenario: A budget too small for the code
- **WHEN** a client retrieves linked code with a token budget that cannot hold the smallest source delivery
- **THEN** the call fails with `budget_too_small`
