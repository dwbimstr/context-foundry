## ADDED Requirements

### Requirement: A recorded Rust span also keeps a digest of its code tokens
An anchor for a link into a Rust file SHALL also record a code digest: the count, SHA-256 and first of the span's code tokens, which are its tokens without ordinary comments and whitespace. Doc comments count as code.

Evidence: proposed — `Anchor::of` in src/task_context.rs, token walk in src/syntax; test to add: tests/task_context.rs::comment_only_links_follow_unchanged_code

#### Scenario: Exporting a decision linked to a Rust function
- **WHEN** a caller adds a decision linked to a whole Rust function and runs `task_context` `export`
- **THEN** the link's anchor carries a code digest with a token count, a digest and a first token

### Requirement: An uncertain span gets no code digest
No code digest SHALL be recorded when the file is not Rust or does not parse cleanly, an edge of the span falls inside a token or comment, or the span holds no code token. Such a link keeps its plain anchor and can never read `comment_only`.

Evidence: proposed — `Anchor::of` in src/task_context.rs; test to add: tests/task_context.rs::comment_only_links_follow_unchanged_code

#### Scenario: A link that starts inside a comment
- **WHEN** a caller adds a decision whose link starts in the middle of a `//` comment
- **THEN** the exported anchor has length, digest and first bytes and no code digest

#### Scenario: A link into a Markdown file
- **WHEN** a caller adds a decision linked to a passage of `docs/release.md`
- **THEN** the exported anchor has no code digest

### Requirement: Later writes add a code digest to fresh links that lack one
A committed write SHALL add the code digest to an earlier link whose anchor lacks one while the link is fresh in that write, under the same bound of 32 links a write and the same room check as missing anchors. A stale link MUST NOT gain a code digest.

Evidence: proposed — `Task::backfill_anchors` in src/task_context.rs; test to add: tests/task_context.rs::comment_only_links_follow_unchanged_code

#### Scenario: An unrelated write to a notebook anchored before code digests
- **WHEN** a notebook holds a fresh Rust link whose anchor has no code digest and a caller applies an unrelated edit
- **THEN** the exported anchor gains a code digest and keeps its length, digest and first bytes

### Requirement: A stale link whose code is unchanged apart from comments is reported as comment_only
When a stale link's exact bytes do not occur in the current file and exactly one run of its code tokens has the recorded code digest, `inspect` and `render` SHALL report `bytes: "comment_only"`, a `current_handle` from the run's first to last token at the current file hash, and `lines.current`.

Evidence: proposed — `located_links` in src/task_context.rs; test to add: tests/task_context.rs::comment_only_links_follow_unchanged_code

#### Scenario: A comment is added inside a linked function
- **WHEN** a caller renders a notebook after a `//` line was added inside a linked Rust function and the file was reindexed
- **THEN** the link reads `status: "stale"`, `bytes: "comment_only"`, with a `current_handle` for the function's new range and its `lines.current`

#### Scenario: The linked function was re-indented
- **WHEN** a caller inspects a notebook after the linked function's body was re-indented and nothing else changed
- **THEN** the link reads `bytes: "comment_only"`

#### Scenario: A withheld rule names the comment-only state
- **WHEN** a caller runs `find_decisions` in the words of a rule whose link is `comment_only`
- **THEN** the rule is not a candidate and the `withheld` list names its link with `bytes: "comment_only"` and its current handle

### Requirement: Anything uncertain about a comment-only change stays changed
A stale link SHALL keep `bytes: "changed"` when its anchor has no code digest, the current file is not Rust or does not parse cleanly, no run or more than one run of tokens matches, or the token search reaches the existing work limit. A changed string literal, doc comment, attribute or identifier MUST read `changed`.

Evidence: proposed — `located_links` in src/task_context.rs; test to add: tests/task_context.rs::comment_only_links_follow_unchanged_code

#### Scenario: A string literal containing // was edited
- **WHEN** a caller inspects a notebook after the text after `//` inside a string literal in the linked function was edited
- **THEN** the link reads `bytes: "changed"` with no `current_handle`

#### Scenario: A doc comment was edited
- **WHEN** a caller inspects a notebook after a `///` line on the linked function was edited
- **THEN** the link reads `bytes: "changed"`

#### Scenario: The file no longer parses
- **WHEN** a caller inspects a notebook after a comment was added to the linked function and an unrelated line elsewhere in the file was left unparseable
- **THEN** the link reads `bytes: "changed"`

#### Scenario: The code now appears twice with different comments
- **WHEN** a caller inspects a notebook after the linked function gained a comment and a copy of it with another comment was added to the same file
- **THEN** the link reads `bytes: "changed"` with no `current_handle`

### Requirement: A comment-only link authorizes nothing until re-confirmed
A `comment_only` link SHALL count as not fresh wherever a fresh link is required: its rule stays out of `find_decisions` candidates, `review` and `advise`, and `decision_uses` MUST fail with `stale_handle`. An earlier confirmation MUST NOT make it fresh.

Evidence: proposed — existing `status != "fresh"` checks in src/task_context.rs and src/task_context/connections/dependents.rs; test to add: tests/task_context.rs::comment_only_links_follow_unchanged_code

#### Scenario: Asking who depends on a rule whose comments changed
- **WHEN** a caller runs `decision_uses` on a decision whose link reads `comment_only`
- **THEN** the call fails with `stale_handle`

#### Scenario: A re-confirmed link whose comments change later
- **WHEN** a caller renders a notebook after a re-confirmed link's function gained a comment and was reindexed
- **THEN** the link reads `status: "stale"`, `bytes: "comment_only"`, and still shows the earlier `confirmed_by` and `basis`

### Requirement: A comment-only rule follows its code as a comment_only_link row
With `--experimental-task-context`, a read overlapping the current position of a `comment_only` link SHALL carry a `gov:` row with `status: "comment_only_link"`, the rule's `quote`, the cited `source_link`, `current_handle` and `lines.current`. A read of other bytes at the cited offsets MUST NOT carry a row for that rule.

Evidence: proposed — `Engine::governing_entries` in src/task_context/governance.rs; test to add: tests/task_context.rs::comment_only_links_follow_unchanged_code

#### Scenario: Retrieving a function that gained a comment
- **WHEN** a client retrieves a linked Rust function after a comment was added inside it and the file was reindexed
- **THEN** the response has one `gov: ` row with `status: "comment_only_link"`, the rule's `quote` and `current_handle` equal to the handle that was read

### Requirement: A comment-only link is re-confirmed to the current code only
For a `comment_only` link, `reconfirm_link` without `to` SHALL record the link's `current_handle` with basis `identical_tokens` and replace the recorded span with that of the current bytes. A `to` that differs from that handle MUST be refused with a message naming it, and the stored entry stays unchanged.

Evidence: proposed — `Task::reconfirm_link` in src/task_context.rs; test to add: tests/task_context.rs::comment_only_links_follow_unchanged_code

#### Scenario: Confirming a comment-only link without to
- **WHEN** a caller sends `reconfirm_link` for a `comment_only` link with no `to`
- **THEN** the reply is `outcome: "committed"` with `link.basis` `identical_tokens`, and `render` then shows the link `fresh` at that handle

#### Scenario: Pointing a comment-only link at other bytes
- **WHEN** a caller sends `reconfirm_link` for a `comment_only` link with a `to` naming a different range of the same file
- **THEN** the call is refused, the message names the handle of the current code, and the stored entry is unchanged

## MODIFIED Requirements

### Requirement: Repeated, changed and unanchored bytes are named and never guessed
A stale link SHALL report `bytes: "repeated"` when its anchored bytes occur more than once in the current file, `bytes: "changed"` when they do not occur and the link is not `comment_only`, and `bytes: "unanchored"` when it has no anchor. In these states Foundry MUST NOT choose a position or report a `current_handle`.

Evidence: `located_links` in src/task_context.rs · tests/task_context.rs::a_moved_rule_follows_its_bytes_and_other_stale_links_are_never_guessed

#### Scenario: The linked function now appears twice
- **WHEN** a caller inspects a notebook after the linked function's exact bytes were duplicated in the file
- **THEN** the link reads `status: "stale"`, `bytes: "repeated"` and has no `current_handle`

#### Scenario: The linked function was rewritten
- **WHEN** a caller renders a notebook after the linked function's body was edited
- **THEN** the link reads `status: "stale"`, `bytes: "changed"`

#### Scenario: A link saved before anchors existed goes stale
- **WHEN** a caller renders a notebook whose link has no anchor and whose file has changed
- **THEN** the link reads `status: "stale"`, `bytes: "unanchored"`

### Requirement: A changed file whose rule cannot be followed yields a stale_link row
When delivered bytes overlap the offsets a link cites, the file's hash is no longer the one the link names, and the linked bytes were neither found intact exactly once nor found as unchanged code exactly once, the row SHALL have `status: "stale_link"` and MUST NOT carry `quote`, `current_handle` or `lines`.

Evidence: `Engine::governing_entries` in src/task_context/governance.rs · tests/task_context.rs::source_reads_discover_only_current_linked_rules_and_flag_drift

#### Scenario: Reading a linked function after it was edited
- **WHEN** a client retrieves the cited range after the linked function's body changed and was reindexed
- **THEN** the `gov: ` row has `status: "stale_link"` and no `quote`

### Requirement: Server instructions reserve re-confirmation for the operator
With `--experimental-task-context`, the MCP server's instructions SHALL tell the client that a `moved_link` or `comment_only_link` rule is not yet renewed and that `reconfirm_link` is used only on the operator's explicit request. Without the flag the instructions SHALL NOT mention it.

Evidence: `task_aware_instructions` in src/bootstrap.rs · tests/task_context.rs::experimental_mcp_tool_is_opt_in_and_matches_cli_state

#### Scenario: Reading the server instructions
- **WHEN** a client connects to a server started with `--experimental-task-context`
- **THEN** the instructions mention `moved_link` and `comment_only_link` and say `reconfirm_link only on the operator's explicit request`

### Requirement: A malformed stored link record is refused
A notebook whose stored link records are malformed MUST be refused instead of read as fact: a record count that differs from the link count, an anchor with a bad length, digest or head, a code digest with a zero token count, a bad digest or an empty first token, more than eight confirmations, a confirmation with a foreign workspace, an impossible revision or an unknown basis, or any confirmation on a captured original.

Evidence: `Task::link_state_valid` in src/task_context.rs · no test found

#### Scenario: A confirmation with an unknown basis
- **WHEN** a caller inspects a notebook whose stored record holds a confirmation with a basis other than `identical_bytes`, `identical_tokens`, `operator_selected` or `fresh_bytes`
- **THEN** the read fails with an error instead of showing the link
