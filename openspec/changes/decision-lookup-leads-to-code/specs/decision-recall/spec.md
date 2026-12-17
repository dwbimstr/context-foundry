# Spec Delta: decision-recall

## ADDED Requirements

### Requirement: A candidate lists the callers of its freshly linked code
A `find_decisions` candidate whose entry has a fresh source link SHALL list up to four callers of the linked definition, each with a current handle, its line and a `basis` of `compiler_reference` or `syntax_candidate`, and SHALL count the callers it left out.

Evidence: `tests/task_context.rs`, `a_linked_decision_names_its_callers_and_an_unlinked_one_says_so`. The compiler route has no test here.

#### Scenario: A linked comparison with two callers
- **WHEN** a decision is linked to a function that two other functions call and a caller sends `find_decisions` in the decision's words
- **THEN** the candidate lists both callers with handles that `retrieve` accepts

#### Scenario: No compiler references were imported
- **WHEN** the snapshot has no imported compiler references
- **THEN** each listed caller has `basis: "syntax_candidate"`

#### Scenario: The reader has no search index
- **WHEN** a reader opened without the search index sends `find_decisions` and no compiler references cover the linked definition
- **THEN** the candidate is returned with no callers and `callers_unavailable: "search_index"`

### Requirement: A candidate with no linked code says so
A `find_decisions` candidate whose entry has no source link SHALL carry `"code": "unlinked"`.

Evidence: `tests/task_context.rs`, `a_linked_decision_names_its_callers_and_an_unlinked_one_says_so`.

#### Scenario: A decision saved without a citation
- **WHEN** a decision was saved with no source link and a caller sends `find_decisions` in its words
- **THEN** the candidate carries `"code": "unlinked"` and is otherwise the reply as it is today
