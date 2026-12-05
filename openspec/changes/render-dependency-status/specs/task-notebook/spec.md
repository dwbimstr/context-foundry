## ADDED Requirements

### Requirement: Render marks an entry whose relied-on decision changed as unsettled
In `render`, each entry that declares `relies_on` SHALL carry `relies_on_status`, computed at read time from that one decision and never stored: `current`, `decision_source_changed` (a code link of the decision is not fresh) or `decision_changed` (superseded, removed or recreated). Other entries SHALL carry no status.

Evidence: tests/task_context.rs::render_marks_unsettled_dependents_and_keeps_disagreements_visible

#### Scenario: The decision is current
- **WHEN** a requirement in one notebook relies on a current decision in another, and a caller sends `render` for the requirement's notebook
- **THEN** the requirement carries `relies_on_status` equal to `current`

#### Scenario: The decision is superseded
- **WHEN** the decision is then superseded and the caller sends `render` again
- **THEN** the requirement carries `relies_on_status` equal to `decision_changed` and its saved text and `declared_relies_on` are unchanged

#### Scenario: An entry without a dependency is not marked
- **WHEN** the same notebook holds a requirement that declares no `relies_on`
- **THEN** that requirement carries neither `relies_on_status` nor `relies_on_now`

#### Scenario: The requirement is pointed at the new decision
- **WHEN** the requirement is superseded by one that relies on the new decision and the caller sends `render`
- **THEN** the view lists only the new requirement, with `relies_on_status` equal to `current`

#### Scenario: An exported view carries the same status
- **WHEN** a caller exports a host packet from the notebook while its requirement's decision is superseded
- **THEN** the packet's view lists the requirement with `relies_on_status` equal to `decision_changed`

### Requirement: Render quotes the decision that stands now
When an entry's `relies_on_status` is `decision_changed` and a selected decision stands in the old one's place, the entry SHALL carry `relies_on_now`: that decision's notebook, revision, entry ID, author and at most 256 bytes of its text. The declaration SHALL NOT be repointed.

Evidence: src/task_context/connections/dependents.rs `Task::standing_decision` · tests/task_context.rs::render_marks_unsettled_dependents_and_keeps_disagreements_visible

#### Scenario: A superseding decision is quoted
- **WHEN** the relied-on decision is superseded by a longer decision from another author and a caller sends `render` for the requirement's notebook
- **THEN** `relies_on_now` names the superseding decision with its author, quotes at most 256 bytes of it with `quote_complete` false, and the requirement's notebook revision is unchanged

#### Scenario: Nothing stands in the decision's place
- **WHEN** the decision's notebook is forgotten and the caller sends `render`
- **THEN** the requirement carries `relies_on_status` equal to `decision_changed` and no `relies_on_now`

#### Scenario: The decision is recreated under the same ID
- **WHEN** a decision is then saved under the same notebook and entry IDs and the caller sends `render`
- **THEN** the requirement carries `relies_on_status` equal to `decision_changed` and `relies_on_now` quotes the recreated decision

#### Scenario: An exported view carries the same quote
- **WHEN** a caller exports a host packet while the decision is superseded
- **THEN** the packet's view carries the same `relies_on_now` as `render`

### Requirement: Render lists current entries that disagree on an asserted key
When selected, non-superseded entries of one notebook assert one key with values that cannot all hold (`equals` with different values, or `equals` and `not_equals` of one value), `render` SHALL list the key once under `disagreements`, naming each such entry's ID, kind, author, relation and value. Foundry SHALL NOT pick a side.

Evidence: src/task_context.rs `Task::disagreements`, `render_view` · tests/task_context.rs::render_marks_unsettled_dependents_and_keeps_disagreements_visible

#### Scenario: A decision and a later observation disagree
- **WHEN** a notebook holds a decision asserting `retry.limit` equals `3` and an observation asserting `retry.limit` equals `5`, and a caller sends `render`
- **THEN** `disagreements` has one row for `retry.limit` naming both entry IDs with kinds `decision` and `observation`, their authors and the values `3` and `5`
- **AND** both entries are still listed in `entries`

#### Scenario: Superseding one side clears the row
- **WHEN** the observation is superseded by one asserting `retry.limit` equals `3`, and the caller sends `render`
- **THEN** the reply has no `disagreements` field

#### Scenario: Compatible assertions are not a disagreement
- **WHEN** a constraint asserts `retry.limit` not_equals `0` and a decision asserts `retry.limit` equals `3`
- **THEN** the reply has no `disagreements` field

#### Scenario: A forbidden value that was decided
- **WHEN** a constraint asserts `retry.limit` not_equals `3` and a decision asserts `retry.limit` equals `3`
- **THEN** `disagreements` has one row for `retry.limit` naming both entries

#### Scenario: The budget still refuses rather than shortens
- **WHEN** the view with its disagreement rows does not fit the caller's `max_bytes`
- **THEN** `render` is refused with `invalid_argument` as for any view over budget

### Requirement: Saving a decision returns up to two possible conflicts
(gated: R2) When `apply` or `handoff` adds a decision without `supersedes`, the reply SHALL carry `possible_conflicts`: at most two leads, each with feature, entry ID, kind, author, quote and a `basis` of `same_assertion_key` (listed first) or `wording_match`.

Evidence: src/task_context.rs `Engine::task_mutate` · tests/task_context.rs::saving_a_decision_returns_conflict_leads_and_changes_nothing (proposed)

#### Scenario: A contrary decision in another feature
- **WHEN** feature A holds the decision "Archive an edited copy after 30 days" and a caller sends `handoff` in feature B with the decision "Never archive an edited copy" and no `supersedes`
- **THEN** `possible_conflicts` names A's decision with `basis` equal to `wording_match`, its author and its quote

#### Scenario: The same key in the same notebook
- **WHEN** a notebook holds an observation asserting `retry.limit` equals `5` and a caller sends `apply` adding a decision asserting `retry.limit` equals `3`
- **THEN** the first lead names the observation with `basis` equal to `same_assertion_key`

#### Scenario: The leads are bounded
- **WHEN** three saved decisions in other features match the added decision's words
- **THEN** `possible_conflicts` holds two leads

#### Scenario: Two decisions in one apply
- **WHEN** one `apply` adds two decisions without `supersedes` and each matches a different saved decision
- **THEN** each lead names the added decision it concerns in `for_entry_id`, and there are still at most two leads

#### Scenario: Nothing related
- **WHEN** the added decision is "Bill monthly" and no saved entry shares its words or keys
- **THEN** `possible_conflicts` is an empty array

#### Scenario: A declared correction gets no leads
- **WHEN** the added decision names an earlier decision in `supersedes`
- **THEN** the reply has no `possible_conflicts` field

### Requirement: A conflict lead changes nothing
(gated: R2) A lead SHALL NOT supersede, deselect, dismiss or link any entry, and the write's revision and outcome SHALL be the same with or without leads. If the leads cannot be worked out after the write commits, the reply SHALL still report the committed write, with `possible_conflicts` null and `conflict_check` equal to `not_run`.

Evidence: src/task_context.rs `Engine::task_mutate` · tests/task_context.rs::saving_a_decision_returns_conflict_leads_and_changes_nothing (proposed)

#### Scenario: Both decisions stay live
- **WHEN** a handoff's reply names an earlier decision as a lead, and a caller then sends `peek` for that decision
- **THEN** the earlier decision is reported with `historical` false and its notebook revision is unchanged
