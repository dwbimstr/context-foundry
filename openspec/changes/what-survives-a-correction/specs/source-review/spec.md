## ADDED Requirements

### Requirement: A claim that needs review counts its current supports
A `needs_review` claim in `change_brief` or `source_review` SHALL carry `surviving_support.current`, the number of its direct and inherited supports whose status is `current`. Other claims SHALL NOT carry `surviving_support`.

Evidence: src/task_context/connections/source_review/change_brief.rs `Task::change_brief`, source_review.rs `Engine::source_review` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit (proposed extension)

#### Scenario: A meeting passage survives a specification edit
- **WHEN** a requirement cites a meeting passage and relies on a decision that cites a specification passage, the specification is edited and reindexed, and a caller sends `change_brief` on the meeting's notebook
- **THEN** the requirement has `status` equal to `needs_review` and `surviving_support.current` equal to 1

#### Scenario: Nothing survives
- **WHEN** a decision's only citation is of the edited specification and a caller sends `change_brief`
- **THEN** the decision's claim has `status` equal to `needs_review` and `surviving_support.current` equal to 0

#### Scenario: A current claim carries no count
- **WHEN** no support, code link or dependency of a claim changed and a caller runs `source_review` with a question that matches it
- **THEN** the claim has `review_status` equal to `current` and no `surviving_support` field

### Requirement: A claim that needs review says whether a current support is on a separate capture lineage
`surviving_support.separate_capture_lineage` SHALL be true when a current support cites an original whose capture lineage no changed support of the claim shares, else false. It SHALL NOT change the claim's status.

Evidence: src/task_context/connections/source_review/change_brief.rs `Task::change_brief`, source_review.rs `Engine::source_review` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit (proposed extension)

#### Scenario: Two unrelated captures in one notebook
- **WHEN** a requirement cites one capture of a notebook, the decision it relies on cites a second capture of that notebook that does not correct the first, and the second capture is then corrected
- **THEN** the requirement is `needs_review` with `surviving_support.separate_capture_lineage` true

#### Scenario: The surviving passage is from another original
- **WHEN** a requirement's meeting support is current and its inherited specification support changed
- **THEN** `surviving_support.separate_capture_lineage` is true and the claim is still `needs_review`

#### Scenario: The surviving passage is a correction of the changed original
- **WHEN** a requirement and the decision it relies on both cite one captured meeting, the meeting is corrected by a new capture, and only the requirement is re-cited from the correction
- **THEN** the requirement is `needs_review` with `surviving_support.current` equal to 1 and `surviving_support.separate_capture_lineage` false

#### Scenario: The brief still fits
- **WHEN** the release meeting and specification evidence of the existing change brief receipt is read after the specification edit
- **THEN** the reply has `complete` equal to true and is at most 4,096 bytes

## MODIFIED Requirements

### Requirement: A change brief shows the history of a retired decision
When a claim still relies on a superseded decision that belonged to the notebook or cited it, its dependency SHALL carry a `history` with the retired decision's words and, when one exists, the current successor. A decision recreated under a reused entry ID SHALL NOT be followed.

Evidence: src/task_context/connections/source_review/change_brief.rs `retired_rule` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit (proposed extension)

#### Scenario: A requirement still points at a retired decision
- **WHEN** a notebook decision is superseded while another feature's requirement still relies on the old one, and a caller sends `change_brief` on the notebook
- **THEN** the requirement is `needs_review` and its dependency shows the old decision's words and the successor

#### Scenario: The requirement's own meeting support survives the retirement
- **WHEN** that requirement also cites a meeting passage of the notebook, and its decision is superseded
- **THEN** its dependency has `status` equal to `decision_changed` with `history.historical` quoting the retired words and `history.successor` quoting the new decision
- **AND** its meeting support is `current` and `surviving_support` reports it on a separate capture lineage
