## ADDED Requirements

### Requirement: Status names a stopped model worker
When a model call fails and its worker is stopped, `status` SHALL report that runtime as `fallback:<code>` with the code of the failure that stopped it. The owner SHALL write the reason once to its standard error. A failed call that leaves the worker running MUST NOT change the word.

Evidence: src/neural/query/runtime.rs `Slot::free_after` · tests/embed_worker.rs::status_names_whatever_call_left_the_worker_stopped

#### Scenario: A changed model file stops the worker
- **WHEN** a decision lookup falls back with `profile_invalid` because the model file changed
- **THEN** `status` shows `decision_semantic` as `fallback:profile_invalid`

#### Scenario: A query passes its deadline
- **WHEN** a query times out and its worker is still running
- **THEN** `status` still shows `ready`
