# Spec Delta: rule-code-links

## ADDED Requirements

### Requirement: An edit hook names the rule and the callers of linked code being edited
`foundry edit-hook` SHALL read one host event for a file edit. When the edited text overlaps a definition that a current rule links to with a fresh link, it SHALL print the rule's entry ID, author and a bounded quote, and up to four callers of the definition with handle, line and basis, in at most 2,048 bytes.

Evidence: failing tests in `tests/mcp.rs`, `tests/task_context.rs` and `tests/cli.rs` (task 1.4). Not built.

#### Scenario: An edit inside a linked comparison
- **WHEN** a decision is linked to a function that two other functions call, and an `Edit` event whose old text lies inside that function is piped to `foundry edit-hook`
- **THEN** standard output names the decision's entry ID and both callers, and is at most 2,048 bytes

### Requirement: The edit hook is silent when no fresh link covers the edit
For an edit outside every linked definition, a file with no linked code, a link that is not fresh, any other tool or event, unreadable input or a store it cannot reach, `edit-hook` SHALL print nothing and exit 0.

Evidence: failing tests in `tests/mcp.rs`, `tests/task_context.rs` and `tests/cli.rs` (task 1.4). Not built.

#### Scenario: An edit elsewhere in the same file
- **WHEN** the same store receives an `Edit` event whose old text lies outside the linked function
- **THEN** standard output is empty and the exit code is 0

#### Scenario: A rule whose link went stale
- **WHEN** the linked function's bytes changed after the link was saved and an `Edit` event touches it
- **THEN** standard output is empty, so the rule is not quoted

### Requirement: The edit hook advises and never blocks
`edit-hook` SHALL return added context only. It SHALL NOT return a permission decision, and it SHALL exit 0 on every path, so an edit is never refused or delayed for an answer.

Evidence: failing tests in `tests/mcp.rs`, `tests/task_context.rs` and `tests/cli.rs` (task 1.4). Not built.

#### Scenario: A governed edit
- **WHEN** the hook prints a rule and its callers for an `Edit` event
- **THEN** its output holds no permission decision and the exit code is 0
