## ADDED Requirements

### Requirement: A new decision names who made it
`apply` `add` and `handoff` MUST refuse, saving nothing, a new decision whose `author` has the word `unknown`, `unnamed`, `unidentified`, `anonymous` or `unattributed` in any case, with `decision needs the name of who made it`. Other kinds still save an `unknown` author; older decisions stay readable.

Evidence: tests/task_context.rs::a_new_decision_must_name_who_made_it, tests/task_context.rs::a_decision_whose_author_says_nobody_is_known_is_refused

#### Scenario: A reply with no speaker is handed off as a decision
- **WHEN** a caller sends `handoff` with `author: "unknown"`
- **THEN** the request fails with that message and no notebook is created

#### Scenario: The same words kept as an observation
- **WHEN** a caller adds an observation with `author: "unknown"`
- **THEN** it is saved and `inspect` lists it with author `unknown`

#### Scenario: An author that says nobody is known
- **WHEN** a caller adds a decision with `author: "Unknown speaker (not recorded in meeting notes)"`
- **THEN** the request fails with that message, while `Mina (decision owner), relayed by the operator` is saved

### Requirement: A malformed notebook request names its field
When a notebook request lacks a field, carries one its operation does not take, or names an unknown operation or kind, the `invalid_argument` message MUST name that field or value after `invalid task request fields:`. Any other parse failure MUST keep the generic message and never repeat a value the caller sent.

Evidence: tests/task_context.rs::a_malformed_request_names_the_field_it_lacks_or_does_not_take

#### Scenario: A create without a title
- **WHEN** a caller sends `create` with no `title`
- **THEN** the message names `title`
