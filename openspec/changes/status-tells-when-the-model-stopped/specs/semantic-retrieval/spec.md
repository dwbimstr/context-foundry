## ADDED Requirements

### Requirement: Status names a stopped model worker
When a model call fails and its worker is stopped, `status` SHALL report that runtime as `fallback:<code>` with the failure's code, for code search and for decision lookups. The owner SHALL write the full reason once to its standard error. A failed call that leaves the worker running MUST NOT change the word.

Evidence: proposed; src/neural/query/runtime.rs `QueryRuntime::status_word`

#### Scenario: A changed model file stops the worker
- **WHEN** a decision lookup falls back with `profile_invalid` because the model file changed
- **THEN** `status` shows `decision_semantic` as `fallback:profile_invalid`

#### Scenario: A query passes its deadline
- **WHEN** a query times out and its worker is still running
- **THEN** `status` still shows `ready`
