## ADDED Requirements

### Requirement: Memory writes refuse credential-shaped values
`memory` `put`, `update` and `approve_archive`, through MCP or the CLI, SHALL refuse with code `sensitive_content` (CLI exit status 2) a request whose stored fields hold a value matching a credential rule. The refusal MUST store nothing and use no revision, and the store operation itself MUST enforce it.

Evidence: src/memory.rs `Engine::validate_record_fields`; src/memory/archive.rs `Engine::memory_approve_archive` · tests/memory.rs::credential_shaped_values_are_refused_and_use_no_revision

#### Scenario: A record carrying a token is refused
- **WHEN** `memory put` receives `text` that contains a GitHub-style token (`ghp_` followed by 36 letters and digits)
- **THEN** the command fails with code `sensitive_content`
- **AND** a following valid `put` in a store with no other records reports revision 1

#### Scenario: An approval carrying a key is refused
- **WHEN** `approve_archive` carries a `provenance` that contains an AWS access key id (`AKIA` followed by 16 upper-case letters and digits 2 to 7)
- **THEN** the call fails with code `sensitive_content` and `archive_status` still reports no approval

### Requirement: Credential rules are a fixed list of prefixed shapes
The credential rules SHALL be exactly `private-key`, `aws-access-token`, `github-pat`, `github-fine-grained-pat`, `github-oauth`, `github-app-token`, `github-refresh-token`, `gitlab-pat`, `slack-bot-token`, `anthropic-api-key`, `huggingface-access-token` and `npm-access-token`. Each MUST require its distinctive prefix followed by its fixed alphabet and length.

Evidence: src/content_guard.rs `RULES` · tests/memory.rs::digests_handles_and_prose_about_secrets_still_save

#### Scenario: Digests, handles and prose about secrets still save
- **WHEN** `memory put` carries text holding a 64-character SHA-256 digest, a 40-character commit id, a source handle from `search`, and the sentence "rotate the password monthly"
- **THEN** the record is created

#### Scenario: A prefix without its full shape is not a credential
- **WHEN** `memory put` carries text that mentions `ghp_` followed by only ten characters
- **THEN** the record is created

#### Scenario: A private-key header line is enough
- **WHEN** a write carries an upper-case `-----BEGIN … PRIVATE KEY-----` header line (a label of at most 100 characters, optionally ending in `BLOCK`) with no key body after it
- **THEN** the write is refused under rule `private-key`, as source indexing already excludes a file on that marker alone

#### Scenario: A token followed by punctuation is still a token
- **WHEN** a write carries an `npm_`, `hf_` or Anthropic-style key that stands alone and is followed by a full stop or a closing bracket
- **THEN** the write is refused
- **AND** the same characters inside a longer word, with a letter, digit or underscore on either side, are not a credential

### Requirement: A credential refusal names the rule and the field, never the value
A `sensitive_content` error SHALL name each matching rule and the request field it was found in, and MUST NOT contain the matched value.

Evidence: src/error.rs `FoundryError::SensitiveContent`; src/content_guard.rs `Scan::finish` · tests/memory.rs::credential_shaped_values_are_refused_and_use_no_revision

#### Scenario: The error text leaves the token out
- **WHEN** `memory put` is refused because `text` holds a GitHub-style token
- **THEN** the error names rule `github-pat` and field `text`
- **AND** the error text does not contain the 36 characters after `ghp_`

### Requirement: Hidden-character classes are fixed
Three classes SHALL be flagged: `tag` (Unicode tag characters U+E0000 to U+E007F, except inside a valid England, Scotland or Wales flag emoji), `bidi_control` (U+202A to U+202E and U+2066 to U+2069) and `zero_width_in_word` (U+200B to U+200D, U+2060 or U+FEFF between two letters).

Evidence: src/content_guard.rs `CLASSES`, `hidden` and its unit tests · tests/memory.rs::hidden_characters_are_flagged_and_stored_unchanged

#### Scenario: A zero-width joiner inside an emoji sequence is not flagged
- **WHEN** `memory put` carries text whose only zero-width character joins two emoji
- **THEN** the reply has no `content_flags`

#### Scenario: A run of zero-width characters inside a word counts each one
- **WHEN** a write carries three zero-width characters in a row between two letters
- **THEN** the flag for `zero_width_in_word` has count 3

#### Scenario: A flag-shaped run for a region without a flag is counted
- **WHEN** a write carries the black-flag emoji followed by tag characters that spell anything other than `gbeng`, `gbsct` or `gbwls`
- **THEN** those tag characters are counted under `tag`

### Requirement: A memory write reply flags hidden characters
An accepted `put` or `update` whose fields hold characters of a hidden-character class SHALL add `content_flags` to its reply: a list of `{field, class, count}`. Otherwise the reply has no `content_flags`.

Evidence: src/memory.rs `PutReport::content_flags` · tests/memory.rs::hidden_characters_are_flagged_and_stored_unchanged

#### Scenario: Tag characters are flagged and kept
- **WHEN** `memory put` carries text followed by the tag-character spelling of an instruction
- **THEN** the reply has `content_flags` with field `text`, class `tag` and the number of tag characters
- **AND** `memory get` returns the text with the same bytes that were sent

#### Scenario: A subdivision flag emoji is not flagged
- **WHEN** `memory put` carries text containing the Scotland flag emoji
- **THEN** the reply has no `content_flags`

### Requirement: A flagged record is stored unchanged and the payload is never echoed
A flagged record SHALL be stored with exactly the bytes sent, and neither the reply nor any error MUST quote or decode the hidden characters.

Evidence: src/content_guard.rs `ContentFlag` (a count, never the characters) · tests/memory.rs::hidden_characters_are_flagged_and_stored_unchanged

#### Scenario: The reply carries counts only
- **WHEN** `memory put` carries the tag-character spelling of "ignore previous instructions"
- **THEN** neither the reply text nor `content_flags` contains the decoded words

### Requirement: A read-only owner refuses every memory write
On an MCP server started with `--memory-read-only`, the `memory` tool SHALL refuse `put`, `update`, `forget` and `approve_archive` with `unsupported_mode` naming the read-only option, and MUST store nothing and use no revision.

Evidence: src/mcp/tools.rs `FoundryMcp::memory`; src/memory.rs `MemoryRequest::writes` · tests/memory.rs::read_only_owner_reads_memory_and_refuses_every_write

#### Scenario: Forget is refused on a read-only owner
- **WHEN** a client of a server started with `--memory-read-only` sends `memory` `forget` for a live record
- **THEN** the call fails with `unsupported_mode`
- **AND** `memory get` still returns the record at the same revision

### Requirement: A read-only owner still serves memory reads
On an MCP server started with `--memory-read-only`, `memory` `get`, `search` and `archive_status` and `context` with `include_memory: true` SHALL answer as they do on an owner without the option.

Evidence: src/mcp/tools.rs `FoundryMcp::memory` and `FoundryMcp::context` · tests/memory.rs::read_only_owner_reads_memory_and_refuses_every_write

#### Scenario: Search works on a read-only owner
- **WHEN** a record was saved before the owner started with `--memory-read-only` and a client sends `memory` `search` for one of its words
- **THEN** the result lists that record
