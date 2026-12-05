## MODIFIED Requirements

### Requirement: clarify_proposal refuses an answer to support that changed
`clarify_proposal` SHALL fail with a conflict when `expected_revision` is not the proposal's current revision, unless the answer repeats the latest saved answer exactly, and with a conflict telling the caller to read `proposal_impact` again when the `scope_token` is not one currently offered.

Evidence: src/task_context/connections/impact.rs `Task::answer_proposal`, src/task_context.rs `Engine::task_mutate` · tests/task_context.rs::proposal_scope_survives_new_wording_but_not_a_replaced_decision

#### Scenario: Answering an old revision
- **WHEN** after one accept, a caller sends a dismiss with the revision the proposal had before the accept
- **THEN** the call fails and no second answer is recorded

#### Scenario: Accepting support that has gone
- **WHEN** the decision behind a `scope_token` has been superseded and a caller sends an accept with that token at the current revision
- **THEN** the call fails

## ADDED Requirements

### Requirement: An identical clarify_proposal retry returns the saved answer
A `clarify_proposal` at a stale `expected_revision` whose `disposition`, `author`, `text` and `scope_token` equal the proposal's latest saved answer SHALL record nothing and return `outcome: existing` with the current revision.

Evidence: src/task_context.rs `Engine::task_mutate`, src/task_context/connections/impact.rs `Task::latest_answer_is` · tests/task_context.rs::identical_clarify_proposal_retry_returns_existing

#### Scenario: A lost acknowledgement is retried
- **WHEN** an accept is repeated, identical, with the revision the proposal had before the first accept
- **THEN** the reply has `outcome: existing` and the current revision, and `proposal_impact` shows one answer with `scope_status: "confirmed_scope"`

### Requirement: A quoted entry names its speaker's role when one was saved
Every quoted saved passage that carries an `author` in a decision-recall reply (`find_decisions` candidates and leads, `decision_uses` rows, proposal views and `connections` notes) SHALL also carry the entry's `role` when one was saved. When none was saved the passage SHALL carry no `role`, and Foundry MUST NOT describe it as the operator's words.

Evidence: src/task_context/connections.rs `with_role` (used by `citation`) · tests/task_context.rs::speaker_role_is_typed_and_never_defaulted

#### Scenario: An assistant's suggestion is labelled as such
- **WHEN** a decision is saved with `role: "assistant"` and a caller sends `find_decisions` in its words
- **THEN** the candidate carries `role: "assistant"` beside its `author`

#### Scenario: A decision saved without a role
- **WHEN** a decision saved before roles existed is returned by `find_decisions`
- **THEN** the candidate has no `role` key
