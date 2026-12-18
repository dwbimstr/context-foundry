## ADDED Requirements

### Requirement: A new decision names who made it
`apply` `add` and `handoff` MUST refuse a new decision whose `author` is `unknown` in any letter case, with a message containing `decision needs the name of who made it`, and save nothing. Other kinds, including a capture with no author, are still saved with `unknown`. Decisions saved before this rule stay readable.

Evidence: tests/task_context.rs::a_new_decision_must_name_who_made_it

#### Scenario: A reply with no speaker is handed off as a decision
- **WHEN** a caller sends `handoff` with `author: "unknown"`
- **THEN** the request fails with that message and no notebook is created

#### Scenario: The same words kept as an observation
- **WHEN** a caller adds an observation with `author: "unknown"`
- **THEN** it is saved and `inspect` lists it with author `unknown`
