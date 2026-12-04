## ADDED Requirements

### Requirement: A cut claim or dependency quote says it was cut
When a `source_review` claim, or the decision under its `declared_dependency.decision`, is longer than 512 bytes, that quote SHALL add `original_bytes` and `quote_complete: false`. A whole quote SHALL carry neither key. Quoted bytes, review status and paging SHALL NOT change.

Evidence (proposed): src/task_context/connections/source_review.rs · tests/task_context.rs::source_review_marks_a_cut_claim_and_dependency (new)

#### Scenario: A long constraint is reviewed
- **WHEN** a 600-byte constraint with a changed citation is returned by `source_review`
- **THEN** its `claim.quote` is the first 512 bytes or less, `claim.original_bytes` is 600 and `claim.quote_complete` is false

#### Scenario: A short claim is unchanged
- **WHEN** a claim of at most 512 bytes is returned
- **THEN** its `claim` has neither `original_bytes` nor `quote_complete`

#### Scenario: A long decision behind a dependent requirement
- **WHEN** a returned requirement relies on a decision longer than 512 bytes
- **THEN** `declared_dependency.decision` carries `original_bytes` and `quote_complete: false`
