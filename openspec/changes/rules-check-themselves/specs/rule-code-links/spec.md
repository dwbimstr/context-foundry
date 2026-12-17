# Spec Delta: rule-code-links

## ADDED Requirements

### Requirement: A rule may name the check that tests it
A notebook entry MAY carry one bounded `check`, a `pattern` or a `test` with its text. Lookups and `gov:` rows SHALL show a stored check and whether its latest recorded outcome covers the current linked bytes.

Evidence: proposed; not built.

#### Scenario: A rule with a check and a passing outcome
- **WHEN** an entry has a check, a caller recorded `passed` for it, and the linked bytes are unchanged
- **THEN** the lookup shows the check and the outcome as current

#### Scenario: The linked code changed after the outcome
- **WHEN** the linked bytes changed after the outcome was recorded
- **THEN** the lookup shows the check and `needs_review`

### Requirement: Foundry does not run a rule's check
Foundry SHALL NOT execute a stored `test` check. An outcome SHALL remain a caller's report.

Evidence: proposed; not built.

#### Scenario: A stored test name
- **WHEN** an entry's check is a test name
- **THEN** no Foundry operation runs it
