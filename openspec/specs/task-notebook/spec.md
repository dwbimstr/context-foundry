# task-notebook Specification

## Purpose
A task notebook is a named, revisioned record in the project store where a caller saves what was said and decided about one piece of work: requirements, constraints, observations, decisions, questions, failed attempts and artifacts. Each saved item (an entry) keeps its exact original text, author and origin, while a separate, reversible view chooses what a reader sees first. This capability covers creating a notebook, writing and correcting entries, reading them back within a byte budget, reviewing what changed across notebooks, and deleting a notebook. Looking up a decision for a question, reviewing a shared source, and links from a rule to code are specified separately. History and rationale: [008](../../../specs/008-scoped-durable-memory/spec.md).

## Requirements

### Requirement: The CLI takes one JSON request on standard input
The `foundry task-context` command SHALL read one JSON request from standard input, made of `workspace_id`, an optional `task_id` and a `command` whose `op` names the operation, and SHALL print the result as one line of JSON.

Evidence: src/cli.rs `run` (`Command::TaskContext`) · tests/task_context.rs::cli_lifecycle_recovers_non_repository_observation_after_fold_restart_and_restore

#### Scenario: A notebook is created and read back by separate commands
- **WHEN** a caller pipes a `create` request to `foundry task-context`, then an `apply` that adds entries, then a `render`
- **THEN** each command prints one JSON result and the `render` result contains the entries the earlier command saved

### Requirement: The MCP tool is offered only with --experimental-task-context
The MCP server SHALL offer the same operations as a tool named `task_context` only when it was started with `--experimental-task-context`. Without the flag the tool MUST be absent. Both surfaces SHALL read and write the same stored notebooks.

Evidence: src/mcp/tools.rs `FoundryMcp::new` and `task_context` · tests/task_context.rs::experimental_mcp_tool_is_opt_in_and_matches_cli_state

#### Scenario: The tool is absent by default
- **WHEN** a client lists the tools of an MCP server started without `--experimental-task-context`
- **THEN** no tool named `task_context` is listed

#### Scenario: An entry saved over MCP is read by the CLI
- **WHEN** a client adds an observation through the MCP tool, the server exits, and `foundry task-context` is given a `peek` request for that entry
- **THEN** the CLI prints the same text the client saved

### Requirement: Requests are strict and bounded
The system SHALL refuse with `invalid_argument` a request larger than 1 MiB, a field the operation does not define, and an ID that is not 1 to 128 letters, digits, `_` or `-`. A refused request MUST NOT change a notebook or use up a revision number.

Evidence: src/task_context.rs `parse` and `id` · tests/task_context.rs::engine_enforces_bounds_and_strict_input_without_consuming_revision

#### Scenario: An unknown field is refused
- **WHEN** a caller sends `{"op":"inspect","extra":1}` as the command
- **THEN** the request is refused

#### Scenario: An entry ID with a slash is refused
- **WHEN** a caller adds an entry whose `id` is `bad/id`
- **THEN** the request is refused and `inspect` shows the same revision as before

### Requirement: Requests are bound to the store's workspace
The system SHALL refuse with `wrong_workspace` any request whose `workspace_id` is not the identity of the workspace this store is bound to, and MUST NOT read or change a notebook for it. On a store not yet bound to a workspace every request MUST fail with `workspace_unbound`.

Evidence: src/task_context.rs `Engine::task_context` · tests/task_context.rs::atomic_edits_cas_protection_and_scope_survive_failed_batches (`workspace_unbound`: no test found)

#### Scenario: Another workspace's identity is refused
- **WHEN** a caller sends `inspect` or `forget` with a `workspace_id` that is not this store's workspace
- **THEN** the request fails with `wrong_workspace` and the notebook is still present

### Requirement: Workspace-wide operations take no task_id
The operations `list`, `review_brief`, `mark_reviewed`, `find_decisions`, `propose_change` and `source_review` act on the whole workspace. The system SHALL refuse them with `invalid_argument` when a `task_id` is supplied, and SHALL require a valid `task_id` for every other operation.

Evidence: src/task_context.rs `parse` · no test found

#### Scenario: A list request that names a notebook is refused
- **WHEN** a caller sends `{"op":"list"}` together with a `task_id`
- **THEN** the request fails with `invalid_argument`

### Requirement: Create makes an empty notebook with a title
`create` SHALL make an empty notebook under the caller's `task_id` with a non-blank `title` of at most 1024 bytes and return its first `revision`. Repeating it with the same title SHALL return `outcome: existing` without writing; a different title SHALL fail with `conflict`.

Evidence: src/task_context.rs `Engine::task_mutate` (`Command::Create`) · tests/task_context.rs::task_and_checkpoint_capacity_refusals_preserve_all_committed_state

#### Scenario: A repeated create returns the existing notebook
- **WHEN** a caller sends the same `create` request again after the notebook has been edited
- **THEN** the reply carries the notebook's current revision and nothing is changed

### Requirement: A store holds at most 128 live notebooks
The system SHALL refuse to create a 129th live notebook and tell the caller to export or forget one. Saved change proposals (a separate kind of record, see decision-recall) have their own limit of 128 and MUST NOT use up notebook places.

Evidence: src/task_context.rs `LIVE_LIMIT_PER_KIND` · tests/task_context.rs::notebooks_and_proposals_have_independent_capacity_across_restart

#### Scenario: The 129th notebook waits for a free place
- **WHEN** a store holds 128 notebooks and a caller sends `create` for a new `task_id`
- **THEN** the request is refused with a message naming 128 live notebooks
- **AND** the same `create` succeeds after one notebook is forgotten

#### Scenario: Proposals do not fill notebook places
- **WHEN** a store holds 100 notebooks and 50 saved proposals and a caller creates 28 more notebooks
- **THEN** all 28 are created

### Requirement: An entry is saved with a kind, an author and an origin
`apply` with an `add` edit SHALL save an entry with a caller-chosen `id`, a `kind`, `text`, `author`, `provenance` (where the words came from) and `source_links`. The text SHALL be stored byte for byte with its SHA-256 digest. An `id` already used in the notebook SHALL fail with `conflict`.

Evidence: src/task_context.rs `Entry`, `Kind` and `Task::edit` · tests/task_context.rs::cli_lifecycle_recovers_non_repository_observation_after_fold_restart_and_restore

#### Scenario: Each kind of entry is accepted
- **WHEN** a caller adds entries of kind `requirement`, `constraint`, `observation`, `hypothesis`, `decision`, `rejected_attempt`, `question`, `work` and `artifact`
- **THEN** `inspect` lists each entry with its kind, author, provenance, size and digest

#### Scenario: The saved text is returned exactly
- **WHEN** a caller adds a large observation containing non-ASCII characters and later reads it with `peek`
- **THEN** the pages joined together equal the text that was sent and carry its digest

### Requirement: Entry fields and notebook size are limited
The system SHALL refuse with `invalid_argument` a blank field, text over 256 KiB (16 KiB for a requirement or constraint), an author over 256 bytes, a provenance over 1024 bytes, more than eight source links, and a 129th entry in one notebook.

Evidence: src/task_context.rs `entry_valid` and `Task::edit` · tests/task_context.rs::engine_enforces_bounds_and_strict_input_without_consuming_revision, tests/task_context.rs::task_and_checkpoint_capacity_refusals_preserve_all_committed_state

#### Scenario: An oversized constraint is refused
- **WHEN** a caller adds a constraint whose text is one byte longer than 16 KiB
- **THEN** the request is refused and the notebook's revision is unchanged

#### Scenario: The 129th entry is refused
- **WHEN** a notebook holds 128 entries and a caller adds one more
- **THEN** the request is refused and `inspect` still lists 128 entries at the same revision

### Requirement: An action key belongs only to a failed attempt
An entry MAY carry an `action_key` of at most 256 bytes only when its kind is `rejected_attempt`; the system SHALL refuse an `action_key` on any other kind, or a blank or longer one, with `invalid_argument`.

Evidence: src/task_context.rs `entry_valid` · no test found

#### Scenario: An observation with an action key is refused
- **WHEN** a caller adds an observation that carries an `action_key`
- **THEN** the request fails with `invalid_argument` and the notebook's revision is unchanged

### Requirement: A source link on a new entry must point at current source
Each source link (a handle to an exact byte range of an indexed file) on an added entry MUST belong to this workspace and match the file's current content; otherwise the write SHALL be refused, with `stale_handle` when the file changed. A later file change MUST NOT alter the saved entry text.

Evidence: src/task_context.rs `anchored_links` and `Task::valid` · tests/task_context.rs::linked_evidence_becomes_stale_without_rewriting_original_bytes

#### Scenario: An entry citing changed source is refused
- **WHEN** a caller adds an entry whose source link was issued before the linked file was re-indexed with different content
- **THEN** the request fails with `stale_handle` and the notebook's revision is unchanged

#### Scenario: A saved entry keeps its words when its source changes
- **WHEN** a file linked from a saved entry is re-indexed with different content and the caller sends `render`
- **THEN** the entry's text is unchanged and its link is no longer reported as `fresh`

### Requirement: Every change names the revision it saw
Every operation that changes an existing notebook SHALL carry `expected_revision`. When it differs from the notebook's current revision the system SHALL refuse with `conflict` and change nothing. A successful change SHALL return the new `revision`.

Evidence: src/task_context.rs `Engine::task_mutate` · tests/task_context.rs::atomic_edits_cas_protection_and_scope_survive_failed_batches, tests/task_context.rs::experimental_mcp_tool_is_opt_in_and_matches_cli_state

#### Scenario: A second write against the same revision is refused
- **WHEN** a caller applies an edit and then sends another `apply` with the revision it held before the first edit
- **THEN** the second request fails with `conflict`

#### Scenario: Two simultaneous writers cannot both win
- **WHEN** two MCP calls send `apply` with the same `expected_revision` at the same time
- **THEN** exactly one succeeds and the other returns an error

### Requirement: A batch of edits commits whole or not at all
`apply` SHALL accept 1 to 32 edits and commit them together as one new revision. If any edit is refused, none of the batch SHALL be saved and no revision number SHALL be used.

Evidence: src/task_context.rs `Engine::task_mutate` · tests/task_context.rs::atomic_edits_cas_protection_and_scope_survive_failed_batches, tests/task_context.rs::engine_enforces_bounds_and_strict_input_without_consuming_revision

#### Scenario: One bad edit rolls back the batch
- **WHEN** a caller sends an `apply` whose first edit adds a valid entry and whose second edit is refused
- **THEN** `inspect` shows the same revision and none of the batch's entries

#### Scenario: An empty batch is refused
- **WHEN** a caller sends `apply` with no edits
- **THEN** the request is refused

### Requirement: Revision numbers are never reused
Notebook revisions SHALL come from one store-wide counter that only increases and is not reset when a notebook is forgotten. When the counter cannot increase, a write SHALL fail with `revision_exhausted` and save nothing.

Evidence: src/task_context.rs `Engine::task_mutate` (`task_revision`) · tests/task_context.rs::forget_recreate_never_reuses_revision_and_repair_preserves_task_bytes, tests/task_context.rs::corrupted_payload_and_exhausted_counter_fail_visibly

#### Scenario: A recreated notebook rejects the old revision
- **WHEN** a notebook is forgotten, created again under the same `task_id`, and a caller sends `apply` with the revision the forgotten notebook had
- **THEN** the new notebook's revision is higher and the request fails with `conflict`

#### Scenario: An exhausted counter saves nothing
- **WHEN** the store's revision counter is at its maximum and a caller sends `apply`
- **THEN** the request fails with `revision_exhausted` and `inspect` shows no new entry

### Requirement: The view is edited without touching saved text
Each entry has a view: selected or not, pinned or not, and an optional caller summary shown in place of its text. The edits `select`, `pin`, `fold` (summary of at most 2048 bytes) and `expand` SHALL change only the view; the saved text and digest MUST stay unchanged.

Evidence: src/task_context.rs `View` and `Task::edit` · tests/task_context.rs::cli_lifecycle_recovers_non_repository_observation_after_fold_restart_and_restore

#### Scenario: A folded observation is still recoverable in full
- **WHEN** a caller folds a large observation with a short summary and, in a later process, pages through it with `peek`
- **THEN** `render` shows the summary marked `caller_summary` and the pages joined together equal the original text

#### Scenario: A deselected entry leaves the rendered view
- **WHEN** a caller sends `select` with `selected: false` for a question
- **THEN** `render` no longer lists the question and `inspect` still does

### Requirement: Requirements and constraints cannot be hidden
An entry of kind `requirement` or `constraint` SHALL be pinned when added and MUST stay selected, pinned and unfolded. The system SHALL refuse any batch that deselects, unpins or folds one, and a restored checkpoint MUST NOT hide one.

Evidence: src/task_context.rs `Kind::protected` and `Task::valid` · tests/task_context.rs::atomic_edits_cas_protection_and_scope_survive_failed_batches

#### Scenario: Folding a constraint is refused
- **WHEN** a caller sends an `apply` that folds, unpins or deselects a constraint
- **THEN** the request is refused and the notebook's revision and entries are unchanged

### Requirement: Checkpoints save and restore the view only
The `checkpoint` edit SHALL save every entry's current view under a name, and `restore` SHALL put those views back. Neither MUST change any entry's saved text.

Evidence: src/task_context.rs `Task::edit` · tests/task_context.rs::cli_lifecycle_recovers_non_repository_observation_after_fold_restart_and_restore

#### Scenario: Restore unfolds an entry folded after the checkpoint
- **WHEN** a caller checkpoints a notebook, folds an observation, and later restores the checkpoint
- **THEN** `render` shows the observation's full original text again

### Requirement: A restore never undoes a correction or a dismissal
Entries added after a checkpoint MUST keep their current view when it is restored. A restore MUST NOT bring a superseded entry back into the view and MUST NOT undo the dismissal of a failed-attempt reminder.

Evidence: src/task_context.rs `Task::edit` · tests/task_context.rs::superseding_constraints_survive_restoring_an_old_view, tests/task_context.rs::advice_is_grounded_bounded_silent_and_dismissal_survives_restart

#### Scenario: Restoring an old view keeps a newer correction current
- **WHEN** a caller checkpoints a notebook, adds a constraint that supersedes an earlier one, and restores the checkpoint in the same batch
- **THEN** `render` shows only the newer constraint

#### Scenario: Restoring an old view keeps a reminder dismissed
- **WHEN** a caller checkpoints a notebook, dismisses a rejected attempt, restores the checkpoint and sends `advise` with the attempt's `action_key`
- **THEN** the reply has `silence: true`

### Requirement: A notebook holds at most 16 checkpoints
The system SHALL refuse a 17th checkpoint with `invalid_argument`, a repeated checkpoint name with `conflict`, and a restore of an unknown name with `not_found`. A refusal MUST leave all saved entries and checkpoints in place.

Evidence: src/task_context.rs `Task::edit` and `Task::valid` · tests/task_context.rs::task_and_checkpoint_capacity_refusals_preserve_all_committed_state

#### Scenario: The 17th checkpoint is refused
- **WHEN** a notebook has 16 checkpoints and a caller adds another
- **THEN** the request is refused and `inspect` still lists 16 checkpoints at the same revision

### Requirement: A correction supersedes an earlier entry without erasing it
An added entry MAY name one earlier entry in `supersedes`; that entry MUST be of the same kind and not already superseded. The superseded entry SHALL leave the rendered view, be reported as `historical: true`, and keep its original text. A view edit that names it SHALL be refused.

Evidence: src/task_context.rs `Task::edit`, `Task::valid` and `Task::entry_mut` · tests/task_context.rs::superseding_constraints_survive_restoring_an_old_view

#### Scenario: The replaced wording is still readable as history
- **WHEN** a caller adds a constraint that supersedes an earlier constraint and then sends `peek` for the earlier entry
- **THEN** the reply carries the earlier text with `historical: true`
- **AND** `render` lists only the newer entry

### Requirement: Entries may carry exact key-value assertions
An entry MAY carry up to 16 assertions, each a `key`, a `relation` (`equals` or `not_equals`) and a `value`. The system SHALL store a digest of them and return both wherever the entry is read. It MUST NOT derive an assertion from an entry's prose or change one when the entry is folded.

Evidence: src/task_context.rs `Assertion` and `StoredEntry::with_assertions` · tests/task_context.rs::structured_review_retains_exact_values_through_fold_selection_supersession_and_restart

#### Scenario: A folded entry keeps its exact assertion
- **WHEN** a caller folds an observation that asserts a value, with a summary that states a different value, and sends `render`
- **THEN** the rendered entry shows the caller's summary and the originally asserted value

#### Scenario: Peek returns the assertion digest
- **WHEN** a caller sends `peek` for an entry that carries assertions
- **THEN** the reply includes `assertions_sha256` equal to the digest of the saved assertions

### Requirement: Malformed or misplaced assertions are refused
The system SHALL refuse with `invalid_argument` more than 16 assertions, a repeated or malformed key, a blank or over-512-byte value, `not_equals` on anything but a requirement or constraint, and any assertion on a `work`, `artifact`, `question` or `rejected_attempt` entry.

Evidence: src/task_context.rs `assertions_valid` and `entry_valid` · tests/task_context.rs::malformed_structured_assertions_roll_back_the_entire_batch_without_consuming_revision

#### Scenario: A repeated key saves nothing
- **WHEN** a caller sends an `apply` with a valid entry followed by an entry whose two assertions share a key
- **THEN** the request fails with `invalid_argument` and `inspect` shows no entries and the same revision

#### Scenario: A key must be a bounded identifier
- **WHEN** a caller adds an entry whose assertion key is empty, longer than 128 characters, starts with a space, or contains a character other than letters, digits and `_ . : / -`
- **THEN** the request fails with `invalid_argument`

#### Scenario: An observation cannot assert not_equals
- **WHEN** a caller adds an observation with a `not_equals` assertion
- **THEN** the request is refused

### Requirement: Capture saves supplied text as an original exactly once
`capture` with `source` (a label of at most 1024 bytes) and `text` SHALL save the text verbatim as an observation and return `entry_id`, `sha256` and `capture_revision`. An identical capture sent again SHALL return `outcome: existing` and write nothing. An omitted `author` is recorded as `unknown`.

Evidence: src/task_context/capture.rs `Engine::capture_original` and `Entry::capture_id` · tests/task_context.rs::capture_replays_without_duplication_and_corrections_preserve_separate_accounts

#### Scenario: A repeated capture does not duplicate the original
- **WHEN** a caller sends the same `capture` request a second time after other edits, still naming the old revision
- **THEN** the reply has `outcome: existing`, the first `entry_id`, and the notebook's current revision

#### Scenario: The same words from another source are a separate original
- **WHEN** a caller captures the same text with a different `source` and `author`
- **THEN** a different `entry_id` is returned and both originals are kept

#### Scenario: Different text against an old revision is refused
- **WHEN** a caller sends a `capture` with new text and an `expected_revision` that is no longer current
- **THEN** the request fails with `conflict`

### Requirement: A long captured original is shown as a marked excerpt
For a captured original longer than 1024 bytes, `render` SHALL show its first 1024 bytes, cut back to a whole character, with `representation: source_excerpt`. The complete original MUST remain readable with `peek`.

Evidence: src/task_context/capture.rs `excerpt` and `StoredEntry::has_source_excerpt` · tests/task_context.rs::capture_replays_without_duplication_and_corrections_preserve_separate_accounts

#### Scenario: The excerpt stops before a split character
- **WHEN** a caller captures text whose 1024th byte falls inside a two-byte character and sends `render`
- **THEN** the entry shows the first 1023 bytes marked `source_excerpt`
- **AND** `peek` returns the full text with the same digest the capture returned

### Requirement: Capture can take its text from an indexed file
`capture` without `text` SHALL treat `source` as an indexed file path, save the file's indexed bytes (or the one-based `lines` range) as the original, and link it to exactly those bytes. An unindexed path SHALL fail with `not_found`; `text` together with `lines` SHALL be refused.

Evidence: src/task_context/capture.rs `Engine::capture_original` · tests/task_evidence.rs::captured_source_anchors_impact_and_keeps_its_original_across_reindex

#### Scenario: A file that was never indexed cannot be captured
- **WHEN** a caller sends `capture` naming a file that exists in the workspace but is not in the index
- **THEN** the request fails with `not_found`

#### Scenario: The captured lines survive a later edit
- **WHEN** a caller captures lines 3 to 5 of an indexed file, the file is replaced with different content, and the caller sends `peek` for the captured entry
- **THEN** the reply carries the originally captured lines

### Requirement: A captured original is corrected only by another capture
A `capture` MAY name an earlier captured original in `supersedes`. The correction SHALL be saved as a new original and the earlier one SHALL become historical but stay readable. A `supersedes` that names anything other than a captured original SHALL be refused.

Evidence: src/task_context.rs `Engine::task_mutate`; src/task_context/capture.rs `Entry::is_captured_source` · tests/task_context.rs::capture_replays_without_duplication_and_corrections_preserve_separate_accounts

#### Scenario: The first account becomes history
- **WHEN** a caller captures a correction that supersedes an earlier capture and then replays the earlier capture request
- **THEN** the replay returns the earlier `entry_id` with `historical: true`
- **AND** `render` lists the correction and not the earlier capture

### Requirement: Handoff saves a decision, its original and an open question together
`handoff` SHALL take `title`, `expected_revision`, `decision`, `author` and `source`, with optional `original`, `question`, `supersedes` and `source_links`, and SHALL save the decision, the original and the question as attributed entries in one revision, or save nothing.

Evidence: src/task_context.rs `Handoff` and `Engine::task_mutate` · tests/task_context.rs::handoff_commits_original_decision_and_question_as_one_revision

#### Scenario: A first handoff saves all three entries
- **WHEN** a caller sends `handoff` with a decision, an original and a question
- **THEN** the reply names `decision_entry_id` and `question_entry_id`, and `render` shows the decision, the question and the original

#### Scenario: A handoff with a blank question saves nothing
- **WHEN** a caller sends a first `handoff` whose `question` is an empty string
- **THEN** the request is refused and `inspect` on that `task_id` fails because no notebook was created

### Requirement: Handoff creates a notebook at revision zero and otherwise names the current revision
A `handoff` with `expected_revision` 0 SHALL create the notebook under its `title`. On an existing notebook it MUST name the current revision and the same title or fail with `conflict`. Its `supersedes` SHALL apply to the decision entry.

Evidence: src/task_context.rs `Engine::task_mutate` (`Command::Handoff`) and `Handoff::entry` · tests/task_context.rs::handoff_commits_original_decision_and_question_as_one_revision

#### Scenario: Replaying a first handoff is refused
- **WHEN** a caller sends the same `handoff` with `expected_revision` 0 after the notebook exists
- **THEN** the request fails and no entries are added

#### Scenario: A later handoff corrects the decision
- **WHEN** a caller sends `handoff` with the current revision, a new decision and `supersedes` set to the earlier `decision_entry_id`
- **THEN** a higher revision is returned and `inspect` still lists the earlier decision

### Requirement: Render returns the current view
`render` SHALL return the title, revision and every selected, non-superseded entry in the order added, each with its ID, kind, author, provenance, digest, source link states and a `representation` of `original`, `caller_summary` or `source_excerpt` that says which text is shown.

Evidence: src/task_context.rs `render_view` · tests/task_context.rs::cli_lifecycle_recovers_non_repository_observation_after_fold_restart_and_restore

#### Scenario: The view names how each entry is shown
- **WHEN** a caller adds a constraint and an observation, folds the observation and sends `render`
- **THEN** the constraint is first with its full text and the observation is marked `caller_summary`

#### Scenario: The view does not claim what a host did with it
- **WHEN** a caller sends `render`
- **THEN** the reply carries `boundary: foundry_task_context` and `host_application: unknown`

### Requirement: Render fits the byte budget or refuses
`render` SHALL require `max_bytes` from 256 to 1048576 and keep its whole reply under it. When the complete view does not fit, the system MUST refuse with `invalid_argument` and MUST NOT shorten an entry to fit.

Evidence: src/task_context.rs `Engine::task_context` (`Command::Render`) · tests/task_context.rs::atomic_edits_cas_protection_and_scope_survive_failed_batches, tests/task_context.rs::cli_lifecycle_recovers_non_repository_observation_after_fold_restart_and_restore

#### Scenario: A view larger than the budget is refused
- **WHEN** a caller sends `render` with `max_bytes` 256 on a notebook whose selected entries need more
- **THEN** the request is refused, with a message to fold or deselect unprotected entries, instead of returning a shortened view

#### Scenario: A fitted view stays inside the budget
- **WHEN** a caller folds a large observation and sends `render` with `max_bytes` 4096
- **THEN** the reply is smaller than 4096 bytes

### Requirement: Peek pages through an entry's original bytes
`peek` SHALL take `entry_id`, `offset` and `bytes` (4 to 65536) and return the original text from that byte offset without splitting a character, with its `sha256`, `historical` and `next_offset`. It SHALL read folded, deselected and superseded entries.

Evidence: src/task_context.rs `Engine::task_context` · tests/task_context.rs::atomic_edits_cas_protection_and_scope_survive_failed_batches, tests/task_context.rs::cli_lifecycle_recovers_non_repository_observation_after_fold_restart_and_restore

#### Scenario: A page ends on a character boundary
- **WHEN** a caller peeks 4 bytes starting at the first of several two-byte characters
- **THEN** the reply holds two whole characters and a `next_offset` four bytes later

#### Scenario: An offset inside a character is refused
- **WHEN** a caller sends `peek` with an `offset` that falls in the middle of a multi-byte character
- **THEN** the request is refused

#### Scenario: A forgotten notebook cannot be peeked
- **WHEN** a caller sends `peek` for an entry of a notebook that has been forgotten
- **THEN** the request fails with `not_found`

### Requirement: Inspect lists what a notebook holds without its text
`inspect` SHALL return the title, revision, checkpoint names, dismissed reminders, promotion record and one row per entry, historical ones included, with ID, kind, attribution, size, digest, link states, `supersedes`, `historical` and view. Rows MUST NOT include entry text.

Evidence: src/task_context.rs `Engine::task_context` (`Command::Inspect`) · tests/task_context.rs::task_and_checkpoint_capacity_refusals_preserve_all_committed_state

#### Scenario: Inspect reports entries, checkpoints and revision
- **WHEN** a caller sends `inspect` on a notebook holding 128 entries and 16 checkpoints
- **THEN** the reply lists 128 entry rows, 16 checkpoint names and the current revision

### Requirement: List pages through notebooks in ID order
`list` SHALL return the workspace's notebooks as `task_id`, `title` and `revision`, eight per page in ID order, with `next_after_id` to send back as `after_id` for the next page, or null on the last page.

Evidence: src/task_context/capture.rs `Engine::list_tasks` · tests/task_context.rs::capture_replays_without_duplication_and_corrections_preserve_separate_accounts, tests/task_context.rs::recent_task_discovery_follows_edits_across_alphabetical_pages

#### Scenario: A notebook is found by listing after a restart
- **WHEN** a caller reopens the store and sends `{"op":"list"}`
- **THEN** the reply names the notebook's `task_id`, title and current revision

#### Scenario: Listing starts with the lowest ID
- **WHEN** nine notebooks exist and a caller sends `{"op":"list"}`
- **THEN** the first row is the notebook whose ID sorts first

### Requirement: List can return the most recently edited notebooks
`list` with `recent: true` SHALL return the five notebooks with the highest revisions, newest first, with `older_tasks` counting the rest and `order: last_task_edit`, and MUST refuse an `after_id`. The order reflects saved edits, not when anyone last read a notebook.

Evidence: src/task_context/capture.rs `Engine::recent_tasks` · tests/task_context.rs::recent_task_discovery_follows_edits_across_alphabetical_pages

#### Scenario: The most recently edited notebook comes first
- **WHEN** nine notebooks exist and a caller edits the one whose ID sorts last, then sends `{"op":"list","recent":true}`
- **THEN** that notebook is first of five, with its new revision, and `older_tasks` is 4

#### Scenario: Recent listing takes no cursor
- **WHEN** a caller sends `list` with `recent: true` and an `after_id`
- **THEN** the request is refused

### Requirement: Search finds text inside one notebook's originals
`search` SHALL match a `query` of at most 256 bytes, ignoring ASCII letter case, against the original text of the notebook's entries, folded and deselected ones included. Each hit SHALL give the entry, its digest, an excerpt and exact byte offsets usable with `peek`.

Evidence: src/task_context.rs `Engine::task_context` (`Command::Search`) · tests/task_retrieval.rs::recovery_search_finds_folded_and_deselected_originals_with_exact_utf8_offsets_after_restart

#### Scenario: A folded, deselected original is found with exact offsets
- **WHEN** a caller folds and deselects a large observation, reopens the store, and searches for a phrase inside it using different letter case
- **THEN** one hit is returned whose excerpt equals the original text between the reported offsets
- **AND** `peek` at those offsets returns the same excerpt

### Requirement: Search is paged, bounded and tied to a revision
`search` SHALL require `expected_revision`, a `limit` of 1 to 32 and `max_bytes` of 512 to 65536. It SHALL order hits by entry ID, page with `next_after_id`, keep the reply under `max_bytes`, skip superseded entries unless `include_history` is true, and fail with `conflict` on another revision.

Evidence: src/task_context.rs `Engine::task_context` (`Command::Search`) · tests/task_retrieval.rs::search_pagination_history_byte_limits_and_revision_conflicts_are_explicit

#### Scenario: History is searched only on request
- **WHEN** a caller searches for a word that appears in a superseded decision and in three current entries
- **THEN** `matching_entries` is 3, and 4 with `include_history: true`, the superseded hit marked `historical: true`

#### Scenario: A smaller byte budget returns fewer hits and a cursor
- **WHEN** a caller repeats a search with `max_bytes` slightly smaller than the full reply
- **THEN** fewer hits are returned and `next_after_id` names where to continue

#### Scenario: A search against an old revision is refused
- **WHEN** the notebook is edited and a caller repeats a search with the earlier `expected_revision`
- **THEN** the request fails with `conflict`

### Requirement: Advise reminds a caller of a recorded failed attempt
A `rejected_attempt` entry MAY carry an `action_key`, a caller-chosen label for the action that failed. `advise` with that exact key SHALL return the entry's full text, digest and attribution with `trigger: repeat_failed_action`, and otherwise `silence: true`.

Evidence: src/task_context.rs `Engine::task_context` (`Command::Advise`) · tests/task_context.rs::advice_is_grounded_bounded_silent_and_dismissal_survives_restart

#### Scenario: The same action key returns the failed attempt
- **WHEN** a caller records a rejected attempt with an `action_key` and sends `advise` with that key
- **THEN** the reply has `silence: false` and names that entry with the digest of its text

#### Scenario: A different key is silent
- **WHEN** a caller sends `advise` with a key no entry carries
- **THEN** the reply has `silence: true` and no advice

### Requirement: Advice is bounded and can be dismissed
`advise` SHALL require `max_bytes` of 512 to 65536 and stay silent when the advice does not fit. The `dismiss` edit SHALL apply only to a `rejected_attempt`; a dismissed entry MUST give no further advice, across restarts and checkpoint restores.

Evidence: src/task_context.rs `Engine::task_context` (`Command::Advise`) and `Task::edit` · tests/task_context.rs::advice_is_grounded_bounded_silent_and_dismissal_survives_restart

#### Scenario: Advice that does not fit is withheld whole
- **WHEN** a caller sends `advise` with the matching key and a `max_bytes` smaller than the advice
- **THEN** the reply has `silence: true` and is smaller than `max_bytes`

#### Scenario: A dismissed reminder stays silent after a restart
- **WHEN** a caller dismisses the rejected attempt, restores an earlier checkpoint, reopens the store and sends `advise` with the same key
- **THEN** the reply has `silence: true`

### Requirement: Review lists saved obligations for named files or for finishing
`review` SHALL take `expected_revision`, up to 16 repository-relative `paths` and `finishing`, and return current, selected, undismissed entries as advice: constraints and rejected attempts linked to a named path and, when finishing, every constraint, requirement, open question and open work item.

Evidence: src/task_context.rs `Engine::task_context` (`Command::Review`) · tests/task_context.rs::review_checks_explicit_scope_and_open_obligations_without_claiming_conflicts

#### Scenario: A linked constraint and failed attempt are returned for the file they cite
- **WHEN** a caller sends `review` naming a file that a constraint and a rejected attempt both link to
- **THEN** two rows are returned with triggers `constraint_check` and `related_failed_attempt`

#### Scenario: An unrelated file is silent
- **WHEN** a caller sends `review` naming a file no entry links to, with `finishing` false
- **THEN** the reply has `silence: true`

#### Scenario: Finishing adds open work and questions
- **WHEN** a caller sends `review` with no paths and `finishing` true on a notebook with a constraint, a work item and a question
- **THEN** three rows are returned

#### Scenario: A path outside the workspace is refused
- **WHEN** a caller sends `review` with the path `../escape`
- **THEN** the request is refused

### Requirement: Review reports saved words and never claims verification
Every `review` reply SHALL carry `verified: false`: it reports what was saved and MUST NOT claim the change satisfies or breaks it. An entry whose source link is no longer current SHALL be left out and counted in `stale`.

Evidence: src/task_context.rs `Engine::task_context` (`Command::Review`) · tests/task_context.rs::review_checks_explicit_scope_and_open_obligations_without_claiming_conflicts

#### Scenario: Advice is marked unverified
- **WHEN** a caller sends `review` naming a file that a constraint links to
- **THEN** the reply returns the constraint's text with `verified: false`

#### Scenario: Advice about changed source is withheld
- **WHEN** a file linked from a constraint and a rejected attempt is re-indexed with different content and the caller repeats the `review`
- **THEN** the reply has `silence: true` and `stale` is 2

### Requirement: Review output is bounded and never shortened
`review` SHALL require `max_bytes` of 512 to 65536 and keep its reply under it. It SHALL return at most eight advice rows, each with the entry's complete text, and count every row it could not include in `omitted`.

Evidence: src/task_context.rs `Engine::task_context` (`Command::Review`) · tests/task_context.rs::structured_review_checks_freshness_and_returns_one_complete_bounded_original_per_entry

#### Scenario: Rows that do not fit are counted, not shortened
- **WHEN** nine entries apply and the caller sends `review` with a large `max_bytes`, then again with `max_bytes` 512
- **THEN** the first reply has eight complete rows and `omitted` 1, and the second has `silence: true`, `omitted` 9 and is smaller than 512 bytes

### Requirement: Review compares proposed values with saved assertions exactly
`review` MAY carry up to 16 proposed `equals` assertions. For each current, selected entry with the same key, a saved `equals` with a different value or a saved `not_equals` with the same value SHALL be reported with both sides. Comparison is byte for byte; prose MUST NOT produce a conflict.

Evidence: src/task_context.rs `Engine::task_context` (`Command::Review`) · tests/task_context.rs::structured_assertions_detect_conflicts_and_constraint_violations_without_prose_inference

#### Scenario: A proposed value that breaks a constraint is reported
- **WHEN** a notebook holds a constraint asserting a key `not_equals` a value and a caller sends `review` proposing that key `equals` the same value
- **THEN** a row with trigger `constraint_violation` lists the saved and proposed assertions

#### Scenario: A conflict with an observation is labelled differently
- **WHEN** an observation asserts a key `equals` one value and the caller proposes another value for that key
- **THEN** a row with trigger `assertion_conflict` is returned

#### Scenario: A different key or prose alone is silent
- **WHEN** a caller proposes a value for a key that differs only in letter case from a saved key, while an observation's prose states the conflicting value
- **THEN** the reply has `silence: true`

### Requirement: Promotion copies one current decision into project memory on request
`promote` SHALL take `expected_revision`, `entry_id`, a new `memory_id`, `author` and `provenance`, and create a project memory record (see project-memory) holding the decision's text, with a provenance that names the notebook, the entry and the digest of its text. Nothing is promoted without this request.

Evidence: src/task_context.rs `Engine::task_mutate` (`Command::Promote`) · tests/task_context.rs::promotion_is_explicit_indexed_and_forget_removes_derived_retrieval

#### Scenario: A promoted decision is found by memory search
- **WHEN** a caller promotes a decision and then searches project memory for a word in it
- **THEN** one memory record is found whose provenance names the notebook and entry

### Requirement: Promotion binds a decision's assertions by digest
When a promoted decision carries assertions, the memory record's provenance SHALL include the digest of those assertions. The assertions themselves MUST NOT be copied into the memory record's text.

Evidence: src/task_context.rs `Engine::task_mutate` (`Command::Promote`) · tests/task_context.rs::structured_decision_promotion_binds_assertions_without_copying_rules_into_memory

#### Scenario: A decision's assertions are bound by digest
- **WHEN** a caller promotes a decision that carries assertions
- **THEN** the memory record's provenance includes the assertions' digest and its text is the decision's text only

### Requirement: Promotion refuses anything but a current, citable decision
The system SHALL refuse to promote an entry that is not a `decision`, a superseded or already promoted decision, a decision with a source link that is no longer current (`stale_handle`), and text project memory would not accept. A refusal MUST leave the notebook and project memory unchanged.

Evidence: src/task_context.rs `Engine::task_mutate` (`Command::Promote`) · tests/task_context.rs::promotion_rejects_non_decisions_oversize_and_stale_sources_atomically

#### Scenario: A hypothesis cannot be promoted
- **WHEN** a caller sends `promote` naming a `hypothesis` entry
- **THEN** the request is refused, no memory record exists, and the notebook's revision is unchanged

#### Scenario: A decision citing changed source cannot be promoted
- **WHEN** a decision's linked file is re-indexed with different content and the caller sends `promote`
- **THEN** the request fails with `stale_handle` and no memory record exists

### Requirement: A memory ID is promoted to at most once per notebook
The system SHALL refuse with `conflict` a `promote` whose `memory_id` already exists in project memory or was ever used by this notebook, even after that memory record was forgotten. `inspect` SHALL keep showing which decision each promoted `memory_id` came from.

Evidence: src/task_context.rs `Promotion` and `Engine::task_mutate` (`Command::Promote`) · tests/task_context.rs::deleted_promotions_keep_their_lineage_and_cannot_be_reassigned

#### Scenario: A memory ID is not reassigned to another decision
- **WHEN** a promoted memory record is forgotten and the caller sends `promote` for a different decision with the same `memory_id`
- **THEN** the request fails with `conflict` and `inspect` still attributes that `memory_id` to the first decision

### Requirement: A promoted decision cannot be superseded while its memory copy is live
The system SHALL refuse with `conflict` an added entry that supersedes a decision whose promoted memory record still exists, even if that record was edited since, and SHALL name the record to forget first.

Evidence: src/task_context.rs `Engine::task_mutate` (promotion check on `Edit::Add`) · tests/task_context.rs::superseding_a_decision_still_requires_resolving_its_live_promotion

#### Scenario: The correction waits for the memory copy to be forgotten
- **WHEN** a caller adds a decision that supersedes a promoted decision
- **THEN** the request fails with `conflict`
- **AND** the same request succeeds after the promoted memory record is forgotten

### Requirement: Archiving moves an approved memory copy into a notebook
`archive_copy` SHALL take `expected_revision`, `memory_id` and `memory_revision` and move that project memory record into the notebook as an `artifact` entry holding the record and its reviewer approval, removing the live memory copy, with `outcome: archived` and the new `entry_id`.

Evidence: src/task_context.rs `Engine::task_mutate` (`Command::ArchiveCopy`) · tests/memory.rs::archives_require_the_reviewers_approval_of_the_live_revision

#### Scenario: An approved copy moves into the notebook
- **WHEN** a reviewer approves the record's current revision and the caller sends `archive_copy` for that revision
- **THEN** reading the memory record fails with `not_found` and `peek` on the returned `entry_id` shows the archived text, author and revision

### Requirement: Archiving requires approval of the exact live revision
`archive_copy` SHALL fail with `conflict` when the memory record's current revision is not `memory_revision` or when no reviewer approval is recorded for exactly that revision. A refusal MUST leave the memory record readable and the notebook unchanged.

Evidence: src/memory/archive.rs `take_approved_copy` · tests/memory.rs::archives_require_the_reviewers_approval_of_the_live_revision

#### Scenario: An unapproved copy is not archived
- **WHEN** a caller sends `archive_copy` for a memory record that has no recorded reviewer approval
- **THEN** the request fails with `conflict`

#### Scenario: An approval does not carry over to an edited copy
- **WHEN** a memory record is approved, then edited, and the caller sends `archive_copy` for either the old or the new revision
- **THEN** both requests fail with `conflict` and the edited record is still readable

### Requirement: Forget deletes the whole notebook
`forget` SHALL require `expected_revision` and delete the notebook; later reads of that `task_id` SHALL fail with `not_found`. The reply MUST NOT contain entry text. Another revision SHALL fail with `conflict` and delete nothing.

Evidence: src/task_context.rs `Engine::task_mutate` · tests/task_context.rs::forget_recreate_never_reuses_revision_and_repair_preserves_task_bytes, tests/task_context.rs::superseding_a_decision_still_requires_resolving_its_live_promotion

#### Scenario: A forgotten notebook's text is gone
- **WHEN** a caller forgets a notebook, creates it again under the same `task_id` and exports it
- **THEN** neither the `forget` reply nor the new export contains the forgotten entry text

#### Scenario: Forget against an old revision deletes nothing
- **WHEN** a caller sends `forget` with a revision one lower than the current one
- **THEN** the request fails with `conflict` and `inspect` still returns the notebook

### Requirement: Forget removes the memory copies the notebook still owns
`forget` SHALL remove each promoted memory record that is unchanged since promotion (`forgotten_memory_ids`) and keep any edited or recreated since (`retained_memory_ids`). A removed record MUST NOT be returned by memory search.

Evidence: src/task_context.rs `Engine::task_mutate` · tests/task_context.rs::promotion_is_explicit_indexed_and_forget_removes_derived_retrieval, tests/task_context.rs::deleted_promotions_keep_their_lineage_and_cannot_be_reassigned

#### Scenario: Forgetting removes the promoted copy
- **WHEN** a caller forgets a notebook whose decision was promoted and not edited since
- **THEN** the reply lists the memory ID in `forgotten_memory_ids`, reading that record fails with `not_found`, and memory search no longer returns it

#### Scenario: An independently recreated memory record is kept
- **WHEN** the promoted memory record was forgotten and created again before the notebook is forgotten
- **THEN** the reply lists it in `retained_memory_ids` with its newer revision and the record is still readable

### Requirement: Notebook and memory changes commit together
An operation that changes both a notebook and project memory (`promote`, `archive_copy`, `forget`) SHALL commit both changes together. An abrupt stop MUST leave both applied or neither.

Evidence: src/task_context.rs `Engine::task_mutate` · tests/task_context.rs::abrupt_promotion_exit_commits_memory_task_lineage_and_revisions_together, tests/task_context.rs::cascade_forget_is_atomic_across_task_and_promoted_memory_on_abrupt_exit, tests/task_context.rs::archive_move_is_atomic_across_abrupt_exit

#### Scenario: A crash during promotion leaves both or neither
- **WHEN** the process is killed during `promote` and the store is reopened
- **THEN** either the notebook has no promotion and the memory record does not exist, or both exist with matching revisions

#### Scenario: A crash during archiving leaves one copy
- **WHEN** the process is killed during `archive_copy` and the store is reopened
- **THEN** either the approved memory record is intact with no archive entry, or the archive entry exists and the memory record is gone

#### Scenario: A crash during forget leaves both or neither
- **WHEN** the process is killed during the `forget` of a notebook with a promoted memory record and the store is reopened
- **THEN** either the notebook and its unedited promoted memory record both remain, or both are gone

### Requirement: Export returns the complete record through the CLI only
`export` through `foundry task-context` SHALL return the notebook's complete stored record with every original, view and checkpoint. The MCP `task_context` tool SHALL refuse `export` with `unsupported_mode`.

Evidence: src/task_context.rs `Engine::task_context` (`Command::Export`); src/mcp/tools.rs `task_context` · tests/task_context.rs::cli_lifecycle_recovers_non_repository_observation_after_fold_restart_and_restore; MCP refusal: no test found

#### Scenario: The CLI export contains a folded original in full
- **WHEN** a caller folds a large observation and runs `foundry task-context` with `{"op":"export"}`
- **THEN** the printed record contains the observation's complete original text

### Requirement: A server without memory refuses promotion and archiving
When the MCP server was started with `--no-memory`, the `task_context` tool SHALL refuse `promote` and `archive_copy` with `unsupported_mode` and leave the notebook unchanged.

Evidence: src/mcp/tools.rs `task_context` · no test found

#### Scenario: Promotion is refused on a server without memory
- **WHEN** a client sends `promote` to an MCP server started with `--experimental-task-context --no-memory`
- **THEN** the call fails with `unsupported_mode`

### Requirement: The shared-owner CLI reads notebooks but does not write them
`foundry --shared-owner task-context`, which sends the request to the project's already-running owner, SHALL accept only `list`, `render`, `peek`, `inspect`, `find_decisions`, `change_brief` and `review_brief`, and SHALL refuse every other operation.

Evidence: src/cli.rs `shared_read` · tests/task_context.rs::a_reconfirmed_link_is_fresh_everywhere_and_leaves_the_entry_untouched

#### Scenario: A write through the shared owner is refused
- **WHEN** a caller pipes a write request to `foundry --shared-owner task-context`
- **THEN** the command exits unsuccessfully and its error says read operations only

### Requirement: The review brief reports what changed across notebooks since the last mark
`review_brief` SHALL list, across the workspace, current, selected, undismissed requirements, constraints, decisions, work, questions and artifacts. Before any mark, all are listed as `current`; after one, only `added`, `changed` and `still_open` items. Reading MUST NOT move the mark.

Evidence: src/task_context/connections/source_review/project_review.rs `Engine::project_review` · tests/task_context.rs::review_mark_tracks_material_changes_across_reopens_and_keeps_questions_open

#### Scenario: The first brief is a stable baseline
- **WHEN** a caller reads `review_brief` twice before any mark exists
- **THEN** both replies are identical and carry `first_review: true`

#### Scenario: Only new material and open questions appear after a mark
- **WHEN** a caller marks the brief reviewed, adds an artifact and an observation to a notebook that has an open question, and reads `review_brief` from a new process
- **THEN** the brief lists the artifact as `added` and the question as `still_open`, and does not list the observation

#### Scenario: An entry leaving the view is counted
- **WHEN** a reviewed question is deselected and the caller reads `review_brief`
- **THEN** `left_view` is 1 and the question is not listed

### Requirement: The review brief is paged and its token comes last
A brief page that is not the last SHALL carry `next_offset` and no `review_token`. A later page MUST be requested with that `offset` and the first page's `sha256` as `if_sha256`, or be refused. Only the last page SHALL carry the `review_token`.

Evidence: src/task_context/connections/source_review/project_review.rs `Engine::project_review` · tests/task_context.rs::review_mark_tracks_material_changes_across_reopens_and_keeps_questions_open

#### Scenario: A later page needs the first page's digest
- **WHEN** a brief has more items than one page and a caller requests the next `offset` without `if_sha256`
- **THEN** the request is refused
- **AND** the same request with the first page's `sha256` returns different items

### Requirement: The review mark moves only on an explicit, current token
`mark_reviewed` SHALL require the `review_token` of the current brief and then record the reviewed state for the workspace. A token from a brief that has since changed SHALL fail with `conflict` and leave the mark where it was.

Evidence: src/task_context/connections/source_review/project_review.rs `Engine::project_review` and `Mark` · tests/task_context.rs::review_mark_tracks_material_changes_across_reopens_and_keeps_questions_open

#### Scenario: An outdated token does not move the mark
- **WHEN** a caller reads a brief, a notebook is then edited, and the caller sends `mark_reviewed` with the earlier token
- **THEN** the request is refused

#### Scenario: A marked brief goes quiet
- **WHEN** a caller sends `mark_reviewed` with the current token and reads `review_brief` again
- **THEN** only questions that are still open are listed

### Requirement: A notebook write survives or vanishes as a whole
A notebook write SHALL commit entries, view and revision in one store transaction. After an abrupt stop before the commit, a reopened store MUST show the notebook as it was before the request; after the commit, the complete result. A cancelled request MUST NOT change the notebook.

Evidence: src/task_context.rs `Engine::task_mutate` · tests/task_context.rs::abrupt_exit_is_atomic_for_payload_view_and_forget, tests/task_context.rs::engine_enforces_bounds_and_strict_input_without_consuming_revision

#### Scenario: A crash before commit leaves the earlier notebook
- **WHEN** the process is killed during an `apply` before its commit and a caller exports the notebook from a new process
- **THEN** the record has the earlier revision, the earlier entries and the earlier view

#### Scenario: A crash after commit leaves the whole batch
- **WHEN** the process is killed just after an `apply` that folds one entry and adds another commits
- **THEN** the reopened notebook has the new revision, the added entry and the fold

#### Scenario: A cancelled forget deletes nothing
- **WHEN** a `forget` request is cancelled before it commits
- **THEN** `inspect` returns the notebook at the same revision

### Requirement: A damaged notebook record is reported, not served
On every read and write the system SHALL check the stored record, including each entry's text and assertions against their digests. A record that fails SHALL be refused with `corrupt_store`; altered content MUST NOT be returned as if it had been saved.

Evidence: src/task_context.rs `decode` and `Task::valid` · tests/task_context.rs::corrupted_payload_and_exhausted_counter_fail_visibly, tests/task_context.rs::altered_structured_assertions_or_their_digest_are_corrupt_instead_of_new_facts

#### Scenario: Tampered entry text fails visibly
- **WHEN** an entry's text is changed directly in the store file and a caller exports the notebook
- **THEN** the request fails with `corrupt_store`

#### Scenario: A tampered assertion fails visibly
- **WHEN** an entry's assertion value or assertion digest is changed directly in the store file and a caller reads the notebook
- **THEN** the request fails with `corrupt_store` instead of returning the altered value

### Requirement: A notebook record is limited to 2 MiB
The system SHALL refuse with `invalid_argument` a write that would make one notebook's stored record larger than 2 MiB, telling the caller to export or forget, and SHALL leave the notebook unchanged.

Evidence: src/task_context.rs `MAX_RECORD_BYTES` and `Engine::task_mutate` · no test found

#### Scenario: A write that would exceed the record limit is refused
- **WHEN** a caller adds entries until the next `apply` would take the notebook's stored record past 2 MiB
- **THEN** that `apply` is refused and `inspect` shows the previous revision

### Requirement: Index repair leaves notebooks untouched
Rebuilding the search index with `foundry repair-index` MUST NOT change any notebook: an export taken after the repair SHALL equal the export taken before it.

Evidence: src/task_context.rs `TASKS` · tests/task_context.rs::forget_recreate_never_reuses_revision_and_repair_preserves_task_bytes

#### Scenario: Export is identical after a repair
- **WHEN** a caller exports a notebook, runs `foundry repair-index`, and exports the notebook again
- **THEN** the two exports are identical
