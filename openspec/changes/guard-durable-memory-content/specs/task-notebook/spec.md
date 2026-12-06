## ADDED Requirements

### Requirement: Notebook writes refuse credential-shaped values
Every `task_context` command that writes SHALL refuse with code `sensitive_content` a request in which any string it carries matches a credential rule of project-memory. The refused request MUST save nothing and MUST NOT advance any revision.

Evidence: src/task_context.rs `Engine::task_context` (the guard runs before `Engine::task_route`) · tests/task_context.rs::every_write_door_refuses_the_same_token

#### Scenario: A handoff original carrying a token saves nothing
- **WHEN** a first `handoff` carries an `original` that contains a GitHub-style token
- **THEN** the request fails with `sensitive_content`
- **AND** `inspect` on that `task_id` fails because no notebook was created

#### Scenario: An edit carrying a key leaves the revision alone
- **WHEN** `apply` adds an entry whose `provenance` contains an AWS access key id
- **THEN** the request fails with `sensitive_content` and `inspect` reports the same revision as before

#### Scenario: A notebook ID shaped like a token
- **WHEN** a writing command's `task_id` is itself a GitHub-style token, which the ID alphabet admits
- **THEN** the request fails with `sensitive_content` naming field `task_id`

### Requirement: The writing commands are a fixed list
The `task_context` commands that write SHALL be `create`, `handoff`, `apply`, `capture`, `propose_change`, `clarify_proposal`, `cite_source`, `withdraw_citation`, `review_connection`, `reconfirm_link`, `promote`, `archive_copy`, `forget` and `mark_reviewed`; every other command only reads.

Evidence: src/task_context.rs `Command::writes` (one classification shared by the guard, the engine slot and the read-only check) · tests/task_context.rs::every_write_door_refuses_the_same_token

#### Scenario: A reading command is never refused for content
- **WHEN** a caller sends `find_decisions` whose `text` contains a GitHub-style token
- **THEN** the call answers as it would for any other text and nothing is saved

### Requirement: The refusal names the field path, never the value
A notebook `sensitive_content` error SHALL name each matching rule with the path of the request field that held it, for example `command.edits[0].entry.text`, and MUST NOT contain the matched value.

Evidence: src/content_guard.rs `Scan::value` · tests/task_context.rs::every_write_door_refuses_the_same_token

#### Scenario: The handoff error names the original
- **WHEN** a `handoff` is refused because its `original` holds a GitHub-style token
- **THEN** the error names rule `github-pat` and field `command.original`
- **AND** the error text does not contain the 36 characters after `ghp_`

### Requirement: Capture checks the text it copies from an indexed file
`capture` without `text` SHALL apply the credential rules to the indexed bytes it would save and refuse with `sensitive_content`, naming field `indexed_text`, when one matches.

Evidence: src/task_context/capture.rs `Engine::capture_original` · tests/task_context.rs::every_write_door_refuses_the_same_token

#### Scenario: Capturing an indexed file that holds a token
- **WHEN** a caller sends `capture` naming an indexed file whose lines 3 to 5 contain a GitHub-style token, with `lines` selecting them
- **THEN** the request fails with `sensitive_content` and the notebook revision is unchanged

### Requirement: Promotion checks the record it writes to memory
`promote` SHALL apply the credential rules to the memory record it would write, including the decision text copied from the notebook, and refuse with `sensitive_content` when one matches. Neither the notebook nor project memory may change.

Evidence: src/task_context.rs `Engine::task_mutate` (`Command::Promote`), src/memory.rs `Engine::validate_record_fields` · tests/task_context.rs::every_write_door_refuses_the_same_token

#### Scenario: A decision saved before the check cannot be promoted
- **WHEN** a decision whose text holds a GitHub-style token was saved before this check existed and a caller sends `promote` for it
- **THEN** the request fails with `sensitive_content` and `memory get` for the target ID fails with `not_found`

### Requirement: Every write door carries the same check
The credential check SHALL run on every writing `task_context` command and on `memory` `put`, `update` and `approve_archive`, so a value refused by one door is refused by all. A command added later MUST be classified as reading or writing before the tests build.

Evidence: tests/task_context.rs::every_write_door_refuses_the_same_token, with its own exhaustive match over every command (`writes`) and one row per writing command (`write_doors`)

#### Scenario: One token through every door
- **WHEN** the same GitHub-style token is sent in a stored field of each writing `task_context` command and each writing `memory` operation
- **THEN** every call fails with `sensitive_content` naming `github-pat`, and no notebook or memory revision changes

### Requirement: Capture and handoff replies flag hidden characters
An accepted notebook write that carries characters of a project-memory hidden-character class SHALL add `content_flags`, a list of `{field, class, count}`, to its reply. The saved text, `entry_id` and `sha256` MUST be what they would be without the check, and the reply MUST NOT quote or decode the hidden characters.

Evidence: src/content_guard.rs `hidden`; src/task_context.rs `Engine::task_context` · tests/task_context.rs::hidden_characters_in_a_capture_are_flagged_and_kept

#### Scenario: A captured transcript with a hidden instruction
- **WHEN** a caller captures supplied text "Data Engineer" followed by the tag-character spelling of an instruction
- **THEN** the reply has `content_flags` with field `command.text` and class `tag`
- **AND** `peek` returns the supplied bytes with the `sha256` the reply gave

#### Scenario: A right-to-left override in a handoff decision
- **WHEN** a `handoff` decision contains U+202E
- **THEN** the reply has `content_flags` with field `command.decision` and class `bidi_control`

### Requirement: A read-only owner refuses every notebook write
On an MCP server started with `--experimental-task-context --memory-read-only`, `task_context` SHALL refuse every writing command with `unsupported_mode` naming the read-only option, and save nothing.

Evidence: src/mcp/tools.rs `FoundryMcp::task_context` · tests/task_context.rs::read_only_owner_renders_and_refuses_every_write

#### Scenario: A worker can read a decision but not record one
- **WHEN** a client of a read-only owner sends `find_decisions` and then `handoff`
- **THEN** `find_decisions` returns its candidates and `handoff` fails with `unsupported_mode`

#### Scenario: A read-only owner does not move the review mark
- **WHEN** a client of a read-only owner sends `mark_reviewed` with the current review token
- **THEN** the call fails with `unsupported_mode` and the next `review_brief` reports the same items

### Requirement: A read-only owner still serves notebook reads
On a server started with `--memory-read-only`, every `task_context` command that only reads, such as `render`, `inspect`, `peek`, `search`, `find_decisions`, `review_brief` and `change_brief`, SHALL answer as on an owner without the option.

Evidence: src/mcp/tools.rs `FoundryMcp::task_context` · tests/task_context.rs::read_only_owner_renders_and_refuses_every_write

#### Scenario: Render on a read-only owner
- **WHEN** a notebook was saved before the owner started with `--experimental-task-context --memory-read-only` and a client sends `render`
- **THEN** the reply is the same view an owner without the option returns
