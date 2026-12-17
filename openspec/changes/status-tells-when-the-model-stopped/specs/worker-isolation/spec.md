## MODIFIED Requirements

### Requirement: Model files are rechecked around every embedding call
The supervisor SHALL recheck the verified model files before and after each embedding call. If a file changed since verification, the call MUST fail and the worker MUST be stopped. A file whose change time alone moved SHALL be hashed again, and it is unchanged when its SHA-256 is the verified one.

Evidence: `src/neural/profile.rs` `VerifiedFile::check` · `tests/neural.rs::artifact_receipt_settles_a_moved_change_time_by_the_bytes` · `tests/embed_linux.rs::linux_worker_rejects_changed_artifacts_and_corrupt_replies`

#### Scenario: Model file rewritten while the worker is resident
- **WHEN** the model file is overwritten after the worker started and a document batch is then requested
- **THEN** the call fails and the worker is stopped

#### Scenario: Model file touched while the worker is resident
- **WHEN** only the model file's change time moved, its bytes are the verified ones, and a query is then requested
- **THEN** the query is answered by the same worker

#### Scenario: Bytes changed behind a restored modification time
- **WHEN** the model file's bytes were changed at the same length and its modification time was put back
- **THEN** the next call fails and the worker is stopped
