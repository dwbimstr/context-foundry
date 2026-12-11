# Spec Delta: decision-recall

## ADDED Requirements

### Requirement: A candidate lists the callers of its freshly linked code
A `find_decisions` candidate whose entry has a fresh source link SHALL list up to four callers of the linked definition, each with a current handle, its line and a `basis` of `compiler_reference` or `syntax_candidate`, and SHALL count the callers it left out.

Evidence: proposed; not built.

#### Scenario: A linked comparison with two callers
- **WHEN** a decision is linked to a function that two other functions call and a caller sends `find_decisions` in the decision's words
- **THEN** the candidate lists both callers with handles that `retrieve` accepts

#### Scenario: No compiler references were imported
- **WHEN** the snapshot has no imported compiler references
- **THEN** each listed caller has `basis: "syntax_candidate"`

### Requirement: A candidate with no linked code says so
A `find_decisions` candidate whose entry has no source link SHALL carry `"code": "unlinked"`.

Evidence: proposed; not built.

#### Scenario: A decision saved without a citation
- **WHEN** a decision was saved with no source link and a caller sends `find_decisions` in its words
- **THEN** the candidate carries `"code": "unlinked"` and is otherwise the reply as it is today
