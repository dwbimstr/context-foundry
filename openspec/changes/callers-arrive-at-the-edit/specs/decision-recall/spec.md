# Spec Delta: decision-recall

## ADDED Requirements

### Requirement: A lookup reply does not carry linked code
A `find_decisions` reply SHALL NOT carry a `code` field on a candidate. A caller who asks for nothing new SHALL receive the same bytes from this build as from `main`'s for the same store and request.

Evidence: `scripts/default-surface/compare.py`, 15 of 15 (`docs/validation.md`, 2026-12-15); `a_lookup_reply_does_not_carry_linked_code` in `tests/task_context.rs`.

#### Scenario: A linked decision is found
- **WHEN** a decision linked to a function with callers is found by `find_decisions` in its own words
- **THEN** the candidate lists its `source_links` as before and has no `code` field

#### Scenario: The same requests to two builds
- **WHEN** `main`'s build and this build are each started on the same store and sent the same 15 read requests
- **THEN** every reply is byte-identical
