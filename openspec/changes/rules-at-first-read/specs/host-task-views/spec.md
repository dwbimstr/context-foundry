## ADDED Requirements

### Requirement: A saved rule arrives with the first read of its code
After a host `Read` or `Grep` whose result shows a definition that a current rule freshly links to, the read hook SHALL add the rule and its indexed callers in at most 600 bytes, once per definition in a chat. It SHALL show them again after a compaction or when the rule or callers change. It SHALL never block, and SHALL print nothing in any other case.

Evidence: proposed; not built.

#### Scenario: Governed code is read
- **WHEN** a chat first reads a definition that a current rule links to
- **THEN** the rule's text, author and indexed callers are in the model's next request

#### Scenario: The same code is read again
- **WHEN** the chat reads that definition again and neither the rule nor its callers changed
- **THEN** the hook prints nothing

#### Scenario: Ungoverned code is read
- **WHEN** the result shows no definition with a current, fresh rule
- **THEN** the hook prints nothing and exits 0
