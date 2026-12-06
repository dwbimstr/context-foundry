# Spec Delta: decision-recall

## ADDED Requirements

### Requirement: decision_card returns one current decision as a frozen card
`decision_card`, sent through `foundry task-context` with the current `expected_revision` and a decision's `entry_id`, SHALL return `card` and `card_sha256`. The card holds that decision's ids, revisions, identity token, text, author, `role` when recorded, source, digest and links, and nothing else from the notebook.

Evidence: src/task_context/card.rs · tests/task_context.rs::a_decision_card_is_checked_against_file_bytes_with_foundry_closed

#### Scenario: A card for a decision in a busy notebook
- **WHEN** a notebook holds a requirement, an observation and a decision, and a caller sends `decision_card` for the decision
- **THEN** the card's `text` is the decision's words, its `decision_token` equals the `decision_ref` token `decision_uses` returns, and no other entry's text appears in the reply

#### Scenario: A captured decision names its speaker
- **WHEN** a decision was captured with `role: "operator"` and a caller takes its card
- **THEN** the card carries `role: "operator"`, and a card for a decision saved without a role has no `role` key

### Requirement: Each card link carries what is needed to find its bytes
Each card link SHALL give the effective `handle`, its `path`, `start`, `end`, `file_sha32` (the first 32 hex digits of the indexed file's SHA-256) and an `anchor`: the span's `len`, the SHA-256 of its bytes, its first 48 bytes and, for a Rust span whose code tokens are certain, its code-token digest.

Evidence: src/task_context/card.rs · tests/task_context.rs::a_decision_card_is_checked_against_file_bytes_with_foundry_closed

#### Scenario: A Markdown span
- **WHEN** a decision links a span of a Markdown file and a caller takes its card
- **THEN** that link's anchor has `len`, `sha256` and `head` and no `code`

### Requirement: Card anchors are read from indexed bytes
Each card anchor SHALL be computed from the indexed bytes when the card is cut, whether or not the notebook stores one for the link.

Evidence: src/task_context/card.rs `Task::decision_card` · tests/task_context.rs::a_decision_card_is_checked_against_file_bytes_with_foundry_closed

#### Scenario: A link saved before anchors existed
- **WHEN** a decision's fresh link has no stored anchor and a caller takes its card
- **THEN** the card link still carries an anchor whose `sha256` is the digest of the bytes at `start..end` in the indexed file, and the notebook's revision is unchanged

### Requirement: The card says it is a frozen copy
The card SHALL carry `format: "foundry.decision_card.v1"`, `scope: "exported_decision_snapshot"`, `source_freshness: "fresh_at_export"` and a fixed `limitations` list: a copy at the named revision, not the live store; later changes show only through `recheck_card`; not proof that anyone read it.

Evidence: src/task_context/card.rs · tests/task_context.rs::a_decision_card_is_checked_against_file_bytes_with_foundry_closed

#### Scenario: The label is present
- **WHEN** a caller takes any card
- **THEN** its `scope` is `exported_decision_snapshot` and its `limitations` list is non-empty and identical for every card

### Requirement: The card digest is over a stated canonical byte form
`card_sha256` SHALL be the SHA-256 of the card serialized by RFC 8785: keys sorted, no whitespace, RFC 8785 string escaping. A card MUST hold only objects, arrays, strings and integers from 0 to 2^53-1; an absent optional field is omitted, never null. The same card SHALL give the same digest in every build.

Evidence: src/task_context/card.rs `canonical_bytes` · src/task_context/card.rs::tests::a_fixed_card_has_a_pinned_digest

#### Scenario: A reader in another language recomputes the digest
- **WHEN** a reader parses a card, writes it back with sorted keys and no whitespace, and hashes the bytes
- **THEN** the digest equals `card_sha256`

#### Scenario: Key order in the input does not matter
- **WHEN** the same fixed card is built with its keys in reverse alphabetical order
- **THEN** its digest equals the pinned literal in the unit test

### Requirement: decision_card refuses what decision_uses refuses
`decision_card` SHALL fail with a conflict for a stale `expected_revision`, invalid argument for a superseded decision or an entry that is not a selected decision, not found for an unknown entry, and stale handle when any link is not fresh. A refusal MUST NOT change the notebook.

Evidence: src/task_context/card.rs, src/task_context/connections/dependents.rs · tests/task_context.rs::a_decision_card_is_checked_against_file_bytes_with_foundry_closed

#### Scenario: A superseded decision has no card
- **WHEN** a later decision supersedes the one named and a caller sends `decision_card` for it
- **THEN** the call fails with an invalid-argument error and no card is returned

#### Scenario: A decision whose code moved has no card
- **WHEN** the file a decision links to was reindexed with lines added above the span, and the link was not re-confirmed
- **THEN** `decision_card` fails with a stale-handle error

### Requirement: A card is cut on the command line and its terminal route, never by the model-facing tool
The MCP `task_context` tool SHALL refuse `decision_card` with `unsupported_mode` and the message `task export uses CLI` unless the request arrives on the terminal route, and its schema MUST NOT offer the operation. `foundry task-context` SHALL answer it directly, and through `--shared-owner` or `--worktree-of`.

Evidence: src/mcp/tools.rs `task_context`; src/cli.rs `shared_read` · tests/task_context.rs::a_decision_card_is_taken_only_on_the_command_line

#### Scenario: A card requested over MCP
- **WHEN** an MCP client on a server started with `--experimental-task-context` calls `task_context` with `{"op":"decision_card", ...}`
- **THEN** the call fails with `unsupported_mode` and the message `task export uses CLI`, and the tool's listing does not name `decision_card`

#### Scenario: A card requested through the shared route
- **WHEN** an operator pipes a `decision_card` request to `foundry --store DIR --shared-owner task-context` while the shared server holds the store
- **THEN** the card the direct command returns for that revision is printed

### Requirement: The terminal route is marked by a request header
A request is on the terminal route only when it carries the header `x-foundry-route: terminal`. The shared route SHALL set it on each of its requests, and the standard-input bridge MUST NOT send it. The header SHALL open `decision_card` and nothing else.

Evidence: src/mcp/tools.rs `terminal_route`; src/shared_owner.rs `ROUTE_HEADER`; src/task_host/live.rs `connect_terminal` · tests/task_context.rs::a_decision_card_is_taken_only_on_the_command_line

#### Scenario: An HTTP client that does not send the terminal header
- **WHEN** an authenticated client of the shared server calls `decision_card` with no `x-foundry-route` header, with another value for it, or with the header's name as a tool argument
- **THEN** the call fails and no decision text is returned

#### Scenario: A host bridged over standard input
- **WHEN** an MCP client of `foundry owner-stdio` calls `decision_card`
- **THEN** the call fails with `unsupported_mode`, because the bridge forwards the tool call and no header

#### Scenario: The header opens nothing else
- **WHEN** a client that sends `x-foundry-route: terminal` calls `export`
- **THEN** the call fails with `unsupported_mode` and the message `task export uses CLI`

### Requirement: A worker can check a card's links against its commit without Foundry
With the file's bytes at its own commit, a reader SHALL reach `current` when the file's SHA-256 starts with `file_sha32` and bytes `start..end` match the anchor digest; else `moved` when exactly one run of `len` bytes starting with the anchor head matches, `repeated` when several do, `changed` when none do, `missing` when the file is absent.

Evidence: tests/task_context.rs::a_decision_card_is_checked_against_file_bytes_with_foundry_closed (card, bytes, SHA-256 only)

#### Scenario: Lines added above the linked span
- **WHEN** the engine is dropped and the checker is given the card and the fixture file with two lines inserted above the span
- **THEN** the checker reports the link `moved` with the span's new byte range

#### Scenario: The linked span was edited
- **WHEN** the checker is given the card and a file in which one byte inside the span changed
- **THEN** the checker reports the link `changed`

#### Scenario: Only a comment was added, checked offline
- **WHEN** the checker is given the card and a file in which a `//` comment was added inside the span
- **THEN** the checker reports the link `changed`, because the offline check compares bytes only; `recheck_card` is the read that reports `comment_only`

### Requirement: recheck_card names which members of a held card moved
`recheck_card`, sent to the card's notebook with the card and `card_sha256`, SHALL report the decision as `missing`, else `recreated` (its token differs), else `superseded` (with `superseded_by`), else `deselected`, else `current`.

Evidence: src/task_context/card.rs · tests/task_context.rs::a_card_recheck_names_the_members_that_moved

#### Scenario: An unrelated edit in the same notebook
- **WHEN** a caller holds cards for decisions A and B of one notebook, adds an unrelated observation, then rechecks both
- **THEN** both decisions read `current` and every link reads `fresh`

#### Scenario: One decision superseded and one link moved
- **WHEN** decision A is superseded by A2 and B's linked span moved within its reindexed file, and the caller rechecks both cards
- **THEN** A reads `superseded` naming A2, B reads `current`, and B's link reads `moved` with its current handle

#### Scenario: A comment was added inside a card's linked code
- **WHEN** a card's Rust link carries a code-token digest, a `//` comment is added inside the linked function, the file is reindexed and the caller rechecks the card
- **THEN** the decision reads `current` and the link reads `comment_only` with its current handle

### Requirement: recheck_card says what became of each link
`recheck_card` SHALL report each card link by handle as `fresh`, `missing`, or stale with `moved` or `comment_only` (each with the current handle), `repeated`, `changed` or `unchecked`, searching for the card's own anchor.

Evidence: src/task_context/card.rs `recheck` · tests/task_context.rs::a_card_recheck_names_the_members_that_moved

#### Scenario: A link to a file that is no longer indexed
- **WHEN** a card names a link whose path the index does not hold
- **THEN** that link reads `missing`

#### Scenario: Linked code that was rewritten or now occurs twice
- **WHEN** the linked span's code was rewritten, or its bytes now occur twice in the reindexed file
- **THEN** the link reads stale with `changed` or `repeated` and no current handle

### Requirement: recheck_card refuses an altered or foreign card
`recheck_card` SHALL fail with invalid argument when `card_sha256` is not the digest of the card's canonical bytes, the card is not a well-formed `foundry.decision_card.v1`, or its notebook is not the request's, and with wrong workspace for another workspace. It needs no `expected_revision` and returns no decision text.

Evidence: src/task_context/card.rs · tests/task_context.rs::a_card_recheck_names_the_members_that_moved

#### Scenario: A card whose text was edited after export
- **WHEN** a caller changes one character of a card's `text` and sends it to `recheck_card` with the original `card_sha256`
- **THEN** the call fails with an invalid-argument error and the reply contains no decision text

### Requirement: A well-formed card has the fixed labels and self-consistent links
A card MUST be refused as not well-formed unless its `format`, `scope`, `source_freshness` and `limitations` are the fixed ones, it holds no unknown field and at most eight links, and each link's handle agrees with its `path`, `start`, `end`, `file_sha32` and anchor length.

Evidence: src/task_context/card.rs `recheck` · tests/task_context.rs::a_card_recheck_names_the_members_that_moved

#### Scenario: A card with a recomputed digest and changed limitations
- **WHEN** a caller replaces a card's `limitations`, recomputes `card_sha256` and sends both to `recheck_card`
- **THEN** the call fails with an invalid-argument error

#### Scenario: A link whose offsets disagree with its handle
- **WHEN** a caller changes a card link's `start`, recomputes `card_sha256` and sends both to `recheck_card`
- **THEN** the call fails with an invalid-argument error

### Requirement: recheck_card is a read on every route
`recheck_card` SHALL be answered by `foundry task-context`, by the MCP `task_context` tool when the server runs with `--experimental-task-context`, and through `--shared-owner` or `--worktree-of`, and MUST NOT change a notebook on any of them.

Evidence: src/mcp/tools.rs `task_context`, src/cli.rs `shared_read` · tests/task_context.rs::a_decision_card_is_taken_only_on_the_command_line

#### Scenario: A recheck over MCP
- **WHEN** an MCP client sends `recheck_card` with a card taken on the command line
- **THEN** the call returns the per-member states and the notebook's revision is unchanged
