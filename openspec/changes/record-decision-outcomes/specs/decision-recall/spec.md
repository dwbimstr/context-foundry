# Spec Delta: decision-recall

## ADDED Requirements

### Requirement: A candidate carries the rule's latest check outcome
A `find_decisions` candidate whose entry holds an outcome record SHALL carry `check_outcome` for its latest record, with the fields and state a `gov:` row shows (rule-code-links). A candidate whose entry holds none, or that quotes a captured passage, SHALL carry no `check_outcome` key.

Evidence: `mark_check_outcome` in src/task_context/connections.rs · tests/task_context.rs::recorded_outcomes_annotate_rules_and_go_stale_with_the_checked_code (built 2026-12-07)

#### Scenario: A decision whose check failed
- **WHEN** a decision has a `failed` outcome against fresh bytes and a caller sends `find_decisions` in the decision's words
- **THEN** the candidate carries `check_outcome` with `state: "failed"`, the check label, the checked handle, the digest, the author and `basis: "caller_report"`

#### Scenario: A decision with no outcome
- **WHEN** a caller sends `find_decisions` that returns a decision with no outcome record
- **THEN** the candidate has no `check_outcome` key and is otherwise identical to the reply before this change

### Requirement: An outcome never changes which decisions are returned
A recorded outcome, whatever its state, MUST NOT add, remove, reorder or withhold a `find_decisions` candidate, change `matching` or `stale_omitted`, or alter the clarification. A rule held back for a stale link SHALL stay held back with or without a `passed` outcome.

Evidence: `Engine::find_decisions` in src/task_context/connections.rs · tests/task_context.rs::recorded_outcomes_annotate_rules_and_go_stale_with_the_checked_code (built 2026-12-07)

#### Scenario: A failed outcome on the best match
- **WHEN** the decision that best matches a question has a `failed` outcome
- **THEN** it is still the first candidate and `matching` is the same as before the outcome was recorded

#### Scenario: A passed outcome on a rule whose link went stale
- **WHEN** a decision's own source link went stale and it holds a `passed` outcome against other, fresh bytes
- **THEN** `find_decisions` still withholds the decision and names it in `withheld` without its text
