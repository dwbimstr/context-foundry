# rule-code-links Specification

## Purpose
A notebook entry can cite the code it is about with a source link: a handle `path#start-end@sha32.ws16` that names a byte range in one indexed version of a file (`sha32` is the start of the file's SHA-256, `ws16` the start of the workspace ID). This capability keeps such links honest after the file changes. It reports what became of the cited bytes, shows a saved rule beside the code it governs when that code is read or edited, and lets an operator explicitly confirm where a rule's code is now. A rule here is a selected, not superseded notebook entry of kind decision, constraint or requirement. History and rationale: [003 code link rules](../../../specs/003-agent-retrieval-context/contracts/shared-source-review.md#a-code-link-after-an-indexed-edit), [003 change impact](../../../specs/003-agent-retrieval-context/contracts/indirect-change-impact.md#from-a-source-read-to-a-reviewed-change), [003](../../../specs/003-agent-retrieval-context/spec.md), [008](../../../specs/008-scoped-durable-memory/spec.md).

## Requirements

### Requirement: An entry carries a bounded list of source links
A notebook entry SHALL carry at most eight source links in `source_links`, each a well-formed handle no longer than 4,200 bytes. A write that breaks either limit MUST be refused as an invalid argument.

Evidence: `entry_valid` in src/task_context.rs, `HandleRef::parse` in src/store.rs · no test found

#### Scenario: Nine links on one entry
- **WHEN** a caller sends `task_context` `apply` adding an entry with nine source links
- **THEN** the call fails with an invalid-argument error saying at most eight bounded source handles are allowed per entry

### Requirement: A link is accepted only while it is fresh
Each source link of an entry being added MUST name the notebook's own workspace, an indexed file at its current hash, and a valid byte range inside it. Otherwise the whole write SHALL be refused with `wrong_workspace`, `not_found`, `stale_handle` or `invalid_range`, and the notebook revision SHALL NOT advance.

Evidence: `verified_link_span` in src/store.rs · tests/task_context.rs::linked_evidence_becomes_stale_without_rewriting_original_bytes

#### Scenario: Citing a version of the file that is no longer indexed
- **WHEN** a caller adds an entry whose source link carries the hash of an earlier version of the file
- **THEN** the call fails with `stale_handle`
- **AND** `inspect` reports the same notebook revision as before the call

### Requirement: Writing a link records an anchor for its bytes
When an entry with a source link is written, Foundry SHALL record an anchor beside the link: the linked span's length, the SHA-256 of its bytes and its first bytes (at most 48). The anchor is what lets Foundry look for the same bytes after the file changes.

Evidence: `Anchor::of` in src/task_context.rs · tests/task_context.rs::fresh_links_are_anchored_on_write_and_stale_links_never_are

#### Scenario: Exporting a freshly linked decision
- **WHEN** a caller adds a decision linked to a function and then runs `task_context` `export`
- **THEN** the exported entry carries `link_state` with one anchor holding the span's length, digest and first 48 bytes
- **AND** an entry saved without links carries no `link_state`

### Requirement: Later writes anchor earlier links that are still fresh
A link saved before anchors existed has none. A later committed write to the same notebook SHALL add the missing anchor when the link is fresh in that write. It MUST NOT anchor a stale link, even when the same bytes exist elsewhere in the file.

Evidence: `Task::backfill_anchors` in src/task_context.rs · tests/task_context.rs::fresh_links_are_anchored_on_write_and_stale_links_never_are

#### Scenario: An unrelated write to an older notebook
- **WHEN** a notebook holds two links without anchors, one fresh and one whose file has since changed, and a caller applies an unrelated edit
- **THEN** the exported record shows an anchor on the fresh link and none on the stale one

### Requirement: Adding missing anchors never fails the caller's write
Missing anchors SHALL be added only while the stored notebook record has room under its 2 MiB limit. When an anchor does not fit, the write the caller asked for MUST still be committed, keeping the anchors that did fit.

Evidence: `Task::backfill_anchors` in src/task_context.rs · tests/task_context.rs::fresh_links_are_anchored_on_write_and_stale_links_never_are

#### Scenario: A notebook with no room left
- **WHEN** the stored notebook record is within a few bytes of its size limit and a caller applies a small edit
- **THEN** the edit is committed and no anchor is added

#### Scenario: Room for one anchor of two
- **WHEN** the record has room for one more anchor and two fresh links lack one
- **THEN** the edit is committed, the first link gains its anchor and the second does not

### Requirement: Anchor backfill is bounded and skips captured originals
One write SHALL add at most 32 missing anchors; later writes continue. A captured original, an entry that preserves a pasted or indexed source verbatim, MUST NOT gain an anchor after it was saved.

Evidence: `Task::backfill_anchors` in src/task_context.rs · no test found

#### Scenario: Forty links without anchors
- **WHEN** a notebook holds forty fresh links without anchors and a caller applies one edit
- **THEN** the exported record shows 32 of them anchored

### Requirement: Every read reports each link as fresh or stale
Every notebook read that lists an entry's links SHALL give each link's `handle` and a `status`: `fresh` while the indexed file has the hash the handle names, `stale` once it has another. Any indexed change to the file makes the link stale. A stale link MUST NOT alter the entry's saved text.

Evidence: `source_links` in src/task_context.rs · tests/task_context.rs::linked_evidence_becomes_stale_without_rewriting_original_bytes

#### Scenario: The linked file is edited and reindexed
- **WHEN** a caller renders a notebook before and after the file behind a link changed in the index
- **THEN** the link's `status` goes from `fresh` to `stale` and the entry's text is unchanged

### Requirement: A link to a file that left the index is missing
When the file a link names is no longer in the index, the link SHALL report `status: "missing"` and no detail about its bytes.

Evidence: `source_links` in src/task_context.rs · tests/task_context.rs::a_link_to_a_missing_damaged_or_repeated_source_waits_for_the_operators_choice

#### Scenario: The linked file is removed from the index
- **WHEN** a caller renders or inspects a notebook after the linked file was deleted from the index
- **THEN** the link reads exactly `handle` and `status: "missing"`

### Requirement: A stale link whose bytes occur exactly once is reported as moved
For a stale link with an anchor, `inspect` and `render` SHALL search the current indexed file at the link's path. When the anchored bytes occur exactly once, at the cited offsets or elsewhere, the link SHALL report `bytes: "moved"` and a `current_handle` naming them at the file's current hash.

Evidence: `locate_anchor` in src/task_context.rs · tests/task_context.rs::a_moved_rule_follows_its_bytes_and_other_stale_links_are_never_guessed

#### Scenario: A comment is inserted above a linked function
- **WHEN** a caller renders a notebook after lines were added above a linked function and the file was reindexed
- **THEN** the link reads `status: "stale"`, `bytes: "moved"`, with `current_handle` for the function's new byte range

### Requirement: A moved link reports only its current lines
A moved link SHALL give the lines its bytes occupy now as `lines.current`, a 1-based `first-last` range. The lines it was originally cited at are not kept and MUST NOT be reported.

Evidence: `line_range` and `relocated` in src/task_context.rs · src/task_context.rs::tests::a_byte_range_names_the_lines_it_touches

#### Scenario: A three-line function that moved down
- **WHEN** a caller renders a notebook whose linked three-line function now starts on line 3
- **THEN** the link's `lines` is exactly `{"current":"3-5"}`

### Requirement: Repeated, changed and unanchored bytes are named and never guessed
A stale link SHALL report `bytes: "repeated"` when its anchored bytes occur more than once in the current file, `bytes: "changed"` when they do not occur, and `bytes: "unanchored"` when it has no anchor. In these states Foundry MUST NOT choose a position or report a `current_handle`.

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

### Requirement: Only identical bytes count as found
The search SHALL accept only a run of bytes with the anchor's length and digest, SHALL count overlapping occurrences as repeats, and MUST NOT split a multi-byte character.

Evidence: `locate_anchor` in src/task_context.rs · src/task_context.rs::tests::overlapping_head_occurrences_are_all_candidates; src/task_context.rs::tests::multibyte_text_is_searched_and_cut_at_character_boundaries

#### Scenario: Overlapping copies of the linked text
- **WHEN** a link cites the text `aba` and the reindexed file contains `ababa`
- **THEN** `inspect` reports the link as `bytes: "repeated"`

### Requirement: A damaged source leaves the link unchecked
When the stored content of the file behind a stale link is damaged and cannot be read back, the link SHALL report `bytes: "unchecked"`. The damage MUST NOT make the notebook read fail.

Evidence: `LinkSources::body` in src/task_context.rs · tests/task_context.rs::a_link_to_a_missing_damaged_or_repeated_source_waits_for_the_operators_choice

#### Scenario: The linked file's stored content is damaged
- **WHEN** a caller inspects or renders a notebook whose stale link points into a file with a missing stored chunk
- **THEN** the read succeeds and the link reads `status: "stale"`, `bytes: "unchecked"`

### Requirement: A search that passes its work limit reports unchecked
The search for one link's bytes SHALL stop after 4,096 candidate positions or 8 MiB of hashed bytes and then report `bytes: "unchecked"`. It MUST NOT report `changed` or `moved` for a search it did not finish.

Evidence: `locate_anchor` in src/task_context.rs · src/task_context.rs::tests::an_empty_span_or_an_exhausted_search_is_not_decided

#### Scenario: A file full of near matches
- **WHEN** a caller inspects a stale link into a file where the anchor's first bytes occur more than 4,096 times
- **THEN** the link reads `bytes: "unchecked"`

### Requirement: Link detail is bounded per request
One `inspect` or `render` request SHALL search for the bytes of at most 64 stale links and read at most 8 MiB of source file bodies to do so. Stale links beyond either bound SHALL report `bytes: "unchecked"`.

Evidence: `LinkSources` and `located_links` in src/task_context.rs · no test found

#### Scenario: More stale links than one request checks
- **WHEN** a caller inspects a notebook holding more than 64 stale anchored links
- **THEN** the links past the sixty-fourth read `bytes: "unchecked"`

### Requirement: Render drops link detail before it refuses the byte budget
When the view with link detail does not fit `render`'s `max_bytes`, `render` SHALL return the view with each link reduced to `handle` and `status`. It SHALL refuse the budget only when that plain view does not fit either.

Evidence: `render_view` in src/task_context.rs · tests/task_context.rs::a_moved_rule_follows_its_bytes_and_other_stale_links_are_never_guessed

#### Scenario: A budget that fits only the plain view
- **WHEN** a caller renders a notebook with stale links and a `max_bytes` just below the size of the detailed view
- **THEN** the view is returned and every link reads only `handle` and `status`

### Requirement: The live host view keeps plain links
When the request gateway refreshes a task view from its owning server for delivery into a host request, each link in that view MUST carry only `handle` and `status`. The view is digested and metered, so it has to equal what a host export carries.

Evidence: `plain_links` in src/task_host/live.rs · tests/gateway.rs::live_view_tracks_owner_edits_refuses_revocation_and_recovers_after_owner_restart

#### Scenario: A live view of a notebook with a stale link
- **WHEN** the gateway delivers a live task view whose notebook has a link to a file that changed
- **THEN** the delivered entry lists the link with only `handle` and `status: "stale"`, and the view's digest matches its content

### Requirement: A rule whose link is not fresh gives no advice
A rule with any link that is not fresh SHALL be left out of `review` and `advise` output, and `review` SHALL count it under `stale`. A moved link is still stale for this purpose.

Evidence: `Engine::task_context` in src/task_context.rs · tests/task_context.rs::review_checks_explicit_scope_and_open_obligations_without_claiming_conflicts

#### Scenario: Reviewing a path whose linked constraint went stale
- **WHEN** a caller runs `review` for a path after the file behind a constraint's link changed
- **THEN** the reply has `silence: true` and counts the constraint under `stale`

### Requirement: Dependents of a rule are not listed while its link is not fresh
`decision_uses` on a decision MUST fail with `stale_handle` while any of the decision's links is not fresh, including a link whose bytes moved intact.

Evidence: `Task::decision_uses` in src/task_context/connections/dependents.rs · tests/task_context.rs::a_reconfirmed_link_is_fresh_everywhere_and_leaves_the_entry_untouched

#### Scenario: Asking who depends on a rule with a moved link
- **WHEN** a caller runs `decision_uses` on a decision whose linked bytes moved and were not re-confirmed
- **THEN** the call fails with `stale_handle`

### Requirement: A rule is not promoted while its link is not fresh
`promote`, which copies a decision into project memory, MUST fail with `stale_handle` when any of the decision's links is not fresh, and SHALL create no memory record.

Evidence: `Engine::task_mutate` in src/task_context.rs · tests/task_context.rs::promotion_rejects_non_decisions_oversize_and_stale_sources_atomically

#### Scenario: Promoting a decision after its file changed
- **WHEN** a caller promotes a decision whose linked file was edited after the decision was saved
- **THEN** the call fails with `stale_handle` and no memory record with the requested ID exists

### Requirement: Nothing re-confirms a link automatically
No read, reindex or unrelated notebook write SHALL turn a stale link fresh. Only the explicit `reconfirm_link` operation does.

Evidence: `Task::backfill_anchors` in src/task_context.rs · tests/task_context.rs::fresh_links_are_anchored_on_write_and_stale_links_never_are

#### Scenario: The same bytes at another offset after an unrelated write
- **WHEN** a linked file gains a line above the linked bytes and a caller then applies an unrelated edit to the notebook
- **THEN** `render` still reports the link as `stale`

### Requirement: reconfirm_link is an explicit, attributed request
`reconfirm_link` SHALL require `expected_revision`, `entry_id`, the link's `handle` and an `author`, and accept an optional `to`. A request missing a required field MUST be refused with a message naming the required fields.

Evidence: `parse` in src/task_context.rs · tests/task_context.rs::reconfirmation_never_guesses_and_refuses_what_it_cannot_follow

#### Scenario: A request without handle and author
- **WHEN** a caller sends `reconfirm_link` with only `expected_revision` and `entry_id`
- **THEN** the request is refused as an invalid argument whose message names the required handle and author

### Requirement: A re-confirmation names a bounded author
`reconfirm_link` MUST be refused as an invalid argument when `author` is blank or longer than 256 bytes, before any link is examined.

Evidence: `Task::reconfirm_link` in src/task_context.rs · no test found

#### Scenario: A blank author
- **WHEN** a caller sends `reconfirm_link` with `author` set to spaces only
- **THEN** the call fails with an invalid-argument error about a blank or oversized text field and the notebook revision does not advance

### Requirement: reconfirm_link is bound to the notebook revision
`reconfirm_link` MUST be refused with `conflict` when `expected_revision` is not the notebook's current revision. A re-confirmation that changes anything SHALL consume one revision and reply `outcome: "committed"` with the `entry_id` and a `link` object. A refusal MUST leave the stored notebook unchanged.

Evidence: `Engine::task_mutate` in src/task_context.rs · tests/task_context.rs::reconfirmation_never_guesses_and_refuses_what_it_cannot_follow

#### Scenario: A stale notebook revision
- **WHEN** a caller sends `reconfirm_link` with an `expected_revision` older than the notebook's revision
- **THEN** the call fails with `conflict` and the message `task revision changed; inspect and retry`

### Requirement: reconfirm_link names a link of the entry
The `handle` given to `reconfirm_link` MUST equal one of the entry's links, as cited or as last re-confirmed. Any other handle SHALL be refused as an invalid argument that tells the caller to copy the handle from `inspect`.

Evidence: `Task::reconfirm_link` in src/task_context.rs · no test found

#### Scenario: A handle the entry does not hold
- **WHEN** a caller sends `reconfirm_link` with a handle that is not among the entry's source links
- **THEN** the call fails with an invalid-argument error saying the handle is not a source link of this entry

### Requirement: The MCP catalog offers reconfirm_link only with the experimental flag
The MCP `task_context` tool, and with it `reconfirm_link`, SHALL be offered only by a server started with `--experimental-task-context`. Its schema SHALL require `expected_revision`, `entry_id`, `handle` and `author`, allow `to`, and allow no other field.

Evidence: src/mcp/task_context.schema.json · tests/task_context.rs::experimental_mcp_tool_is_opt_in_and_matches_cli_state

#### Scenario: Listing tools with the flag
- **WHEN** a client lists tools on a server started with `--experimental-task-context`
- **THEN** the `task_context` schema includes a `reconfirm_link` rule with those four required fields and an optional `to`

#### Scenario: Listing tools without the flag
- **WHEN** a client lists tools on a server started without the flag
- **THEN** no `task_context` tool is listed

### Requirement: Server instructions reserve re-confirmation for the operator
With `--experimental-task-context`, the MCP server's instructions SHALL tell the client that a `moved_link` rule is not yet renewed and that `reconfirm_link` is used only on the operator's explicit request. Without the flag the instructions SHALL NOT mention it.

Evidence: `task_aware_instructions` in src/bootstrap.rs · tests/task_context.rs::experimental_mcp_tool_is_opt_in_and_matches_cli_state

#### Scenario: Reading the server instructions
- **WHEN** a client connects to a server started with `--experimental-task-context`
- **THEN** the instructions mention `moved_link` and say `reconfirm_link only on the operator's explicit request`

### Requirement: A moved link is re-confirmed to the same bytes only
For a stale link whose anchored bytes occur exactly once in the current file, `reconfirm_link` without `to` SHALL record the handle of those bytes at the current file hash with basis `identical_bytes`. A `to` that differs from that handle MUST be refused with a message naming it.

Evidence: `Task::reconfirm_link` in src/task_context.rs · tests/task_context.rs::a_reconfirmed_link_is_fresh_everywhere_and_leaves_the_entry_untouched

#### Scenario: Confirming a moved link without to
- **WHEN** a caller sends `reconfirm_link` for a link whose bytes moved intact, with no `to`
- **THEN** the reply is `outcome: "committed"` with `link.basis` `identical_bytes` and `link.handle` naming the bytes at their new position

#### Scenario: Pointing a moved link at other bytes
- **WHEN** a caller sends `reconfirm_link` for a moved link with a `to` naming a different range of the same file
- **THEN** the call is refused, the message names the handle the bytes moved to, and the stored entry is unchanged

### Requirement: The reply shows the citation, the previous handle and the new one
The `link` object in a committed `reconfirm_link` reply SHALL give `cited` (the original citation), `previous` (the handle in force before the call), `handle` (the one now in force), `basis` and `lines.current`.

Evidence: `Task::reconfirm_link` in src/task_context.rs · tests/task_context.rs::a_reconfirmed_link_is_fresh_everywhere_and_leaves_the_entry_untouched

#### Scenario: The reply to a first re-confirmation
- **WHEN** a caller re-confirms a moved link for the first time through the MCP `task_context` tool
- **THEN** `link.cited` and `link.previous` both equal the cited handle and `link.handle` is the handle of the moved bytes

### Requirement: A link that cannot be followed is refused without the operator's choice
For a link whose state is `repeated`, `changed`, `unchecked`, `unanchored` or `missing`, `reconfirm_link` without `to` MUST be refused with a message that names the state and asks for `to`. Foundry MUST NOT pick bytes for the operator.

Evidence: `Task::reconfirm_link` in src/task_context.rs · tests/task_context.rs::a_link_to_a_missing_damaged_or_repeated_source_waits_for_the_operators_choice

#### Scenario: A changed link without to
- **WHEN** a caller sends `reconfirm_link` without `to` for a link whose bytes were rewritten
- **THEN** the call is refused with a message starting `link is changed:` that asks for `to`

#### Scenario: A link into a deleted file without to
- **WHEN** a caller sends `reconfirm_link` without `to` for a link whose file left the index
- **THEN** the call is refused with a message starting `link is missing:`

### Requirement: The operator's chosen bytes pass the checks of a new citation
With `to`, such a link SHALL be re-confirmed only when `to` is a fresh handle that passes the checks of a new link; otherwise the call fails with `stale_handle`, `wrong_workspace`, `invalid_range` or `not_found`. Success SHALL record basis `operator_selected` and re-anchor the link to the bytes `to` names.

Evidence: `Task::reconfirm_link` in src/task_context.rs · tests/task_context.rs::reconfirmation_never_guesses_and_refuses_what_it_cannot_follow

#### Scenario: The operator names the rewritten function
- **WHEN** a caller sends `reconfirm_link` for a changed link with `to` set to a fresh handle for the rewritten function
- **THEN** the reply is committed with `link.basis` `operator_selected`, and `render` shows the link with that handle and `status: "fresh"`

#### Scenario: to names a stale, foreign or out-of-range handle
- **WHEN** a caller supplies a `to` that carries an old file hash, another workspace's prefix, or a range past the end of the file
- **THEN** the call fails with `stale_handle`, `wrong_workspace` or `invalid_range` respectively and nothing is stored

### Requirement: The operator may point a link at a renamed file
`reconfirm_link` SHALL accept a `to` handle that names a different path than the link cited, so a link survives a rename when the operator says where the code is now.

Evidence: `Task::reconfirm_link` in src/task_context.rs · tests/task_context.rs::a_link_to_a_missing_damaged_or_repeated_source_waits_for_the_operators_choice

#### Scenario: The file was renamed
- **WHEN** a caller sends `reconfirm_link` for a missing link with `to` naming the same code in the renamed file
- **THEN** the reply is committed and `render` shows the link `fresh` at the new path

### Requirement: A fresh link has nothing to re-confirm
On a fresh link `reconfirm_link` SHALL change nothing and reply `outcome: "existing"` at the same revision. A fresh link without an anchor instead gains one, with basis `fresh_bytes` and no confirmation. A `to` naming other bytes MUST be refused; citing other bytes takes a superseding entry.

Evidence: `Task::reconfirm_link` in src/task_context.rs · tests/task_context.rs::reconfirmation_never_guesses_and_refuses_what_it_cannot_follow

#### Scenario: Re-confirming a fresh, anchored link
- **WHEN** a caller sends `reconfirm_link` for a link that is fresh and has an anchor
- **THEN** the reply is `outcome: "existing"` with the same revision and `link.handle` equal to the cited handle

#### Scenario: Re-confirming a fresh link saved before anchors existed
- **WHEN** a caller sends `reconfirm_link` for a fresh link without an anchor
- **THEN** the reply is committed with `link.basis` `fresh_bytes`, and the exported entry shows an anchor and no confirmation

#### Scenario: Redirecting a fresh link
- **WHEN** a caller sends `reconfirm_link` for a fresh link with `to` naming a different function
- **THEN** the call is refused with a message starting `link is fresh`

### Requirement: Captured originals and superseded entries are never re-confirmed
`reconfirm_link` MUST be refused for a captured original, whose identity depends on its citation, and for an entry that a later entry supersedes, which is history.

Evidence: `Task::reconfirm_link` in src/task_context.rs · tests/task_context.rs::reconfirmation_never_guesses_and_refuses_what_it_cannot_follow

#### Scenario: Re-confirming the link of a captured file
- **WHEN** a caller sends `reconfirm_link` for the entry created by capturing an indexed file
- **THEN** the call is refused with a message that a captured original keeps its citation

#### Scenario: Re-confirming a superseded decision
- **WHEN** a caller sends `reconfirm_link` for a decision that a newer decision supersedes
- **THEN** the call is refused with a message that superseded entries are historical

### Requirement: Re-confirmation leaves the entry and its citation untouched
A re-confirmation SHALL be stored beside the entry, never in it. The entry's text, ID, digests, original `source_links` and decision reference MUST stay what they were, so another feature's declared dependency on the decision still resolves.

Evidence: `LinkState` in src/task_context.rs · tests/task_context.rs::a_reconfirmed_link_is_fresh_everywhere_and_leaves_the_entry_untouched

#### Scenario: Exporting after a re-confirmation
- **WHEN** a caller exports a notebook before and after re-confirming a moved link
- **THEN** the two exported entries differ only by one added confirmation holding the confirmed handle, author, revision and basis

#### Scenario: A dependent feature after a re-confirmation
- **WHEN** a caller runs `decision_uses` on the re-confirmed decision
- **THEN** the reply carries the same decision reference as before the file changed and still lists the dependent feature

### Requirement: Reads show the confirmed handle and who confirmed it
After a re-confirmation, `render` and `inspect` SHALL show the confirmed handle as the link's `handle` with its status, plus the `cited` handle and the `confirmed_by`, `confirmed_revision` and `basis` of the latest confirmation.

Evidence: `located_links` in src/task_context.rs · tests/task_context.rs::a_reconfirmed_link_is_fresh_everywhere_and_leaves_the_entry_untouched

#### Scenario: Inspecting a re-confirmed link
- **WHEN** a caller inspects the notebook after a moved link was re-confirmed
- **THEN** the link reads `status: "fresh"` at the confirmed handle and also gives `cited`, `confirmed_by`, `confirmed_revision` and `basis`

### Requirement: A re-confirmed rule is usable again wherever a fresh link is required
After a re-confirmation, every reader SHALL treat the confirmed handle as the link: the rule returns to `review` advice, `decision_uses` succeeds, and `promote` copies the confirmed handle into the memory record.

Evidence: `StoredEntry::link_handles` in src/task_context.rs · tests/task_context.rs::a_reconfirmed_link_is_fresh_everywhere_and_leaves_the_entry_untouched

#### Scenario: Review advice returns
- **WHEN** a caller runs `review` with an assertion that conflicts with the re-confirmed rule
- **THEN** the rule is returned as advice with the same assertions digest it had before the file changed

#### Scenario: Promoting a re-confirmed decision
- **WHEN** a caller promotes the re-confirmed decision into project memory
- **THEN** the memory record's source link is the confirmed handle

### Requirement: A re-confirmation counts as a change since the last review
A re-confirmed link SHALL make its entry appear in `review_brief` as changed since the last marked review, with a current source status.

Evidence: `review_row` in src/task_context/connections/source_review/project_review.rs · tests/task_context.rs::a_reconfirmed_link_is_fresh_everywhere_and_leaves_the_entry_untouched

#### Scenario: The last review predates the re-confirmation
- **WHEN** a caller runs `review_brief` after marking a review and then re-confirming a link
- **THEN** the entry is listed with `change: "changed"` and `source_status: "current"`

### Requirement: A re-confirmed link goes stale again against the confirmed handle
When the file changes again, the link SHALL read stale against the handle last confirmed, with the usual `bytes` detail, and keep showing who confirmed it. A further `reconfirm_link` SHALL accept either the original citation or the last confirmed handle to select the link.

Evidence: `StoredEntry::link_handles` in src/task_context.rs · tests/task_context.rs::a_reconfirmed_link_is_fresh_everywhere_and_leaves_the_entry_untouched

#### Scenario: The confirmed bytes move a second time
- **WHEN** a caller renders the notebook after the file gained another line above the re-confirmed bytes
- **THEN** the link reads `stale` with `bytes: "moved"` at the previously confirmed handle, a new `current_handle`, and the earlier `cited`, `confirmed_by`, `confirmed_revision` and `basis`

#### Scenario: Selecting the link by its original citation
- **WHEN** a caller sends `reconfirm_link` with the originally cited handle for a link that was re-confirmed before and moved again
- **THEN** the reply's `link.previous` is the last confirmed handle and `link.handle` is the new position

### Requirement: Each link keeps at most eight confirmations
`inspect` SHALL list every confirmation a link still holds under `confirmed`, oldest first, each with handle, author, revision and basis. A link SHALL hold at most eight; a ninth drops the oldest. A re-confirmation on basis `identical_bytes` MUST leave the anchor unchanged.

Evidence: `link_history` in src/task_context.rs · tests/task_context.rs::a_reconfirmed_link_is_fresh_everywhere_and_leaves_the_entry_untouched

#### Scenario: The ninth re-confirmation
- **WHEN** a link is re-confirmed a ninth time through `foundry task-context`
- **THEN** the exported entry holds the eight most recent confirmations, the same anchor, and the original citation

### Requirement: Re-confirmation is refused on the read-only shared notebook CLI
`reconfirm_link` is a write. The `task-context` command run with `--shared-owner`, which reads a notebook through an already running owner, MUST refuse it. The local `foundry --store DIR task-context` command SHALL accept it.

Evidence: `shared_read` in src/cli.rs · tests/task_context.rs::a_reconfirmed_link_is_fresh_everywhere_and_leaves_the_entry_untouched

#### Scenario: Re-confirming through a shared owner
- **WHEN** a caller pipes a `reconfirm_link` request to `foundry --store DIR --shared-owner task-context`
- **THEN** the command exits with a failure and its error says read operations only

### Requirement: A malformed stored link record is refused
A notebook whose stored link records are malformed MUST be refused instead of read as fact: a record count that differs from the link count, an anchor with a bad length, digest or head, more than eight confirmations, a confirmation with a foreign workspace, an impossible revision or an unknown basis, or any confirmation on a captured original.

Evidence: `Task::link_state_valid` in src/task_context.rs · no test found

#### Scenario: A confirmation with an unknown basis
- **WHEN** a caller inspects a notebook whose stored record holds a confirmation with a basis other than `identical_bytes`, `operator_selected` or `fresh_bytes`
- **THEN** the read fails with an error instead of showing the link

### Requirement: A source read names the current rule linked to the delivered bytes
On an MCP server started with `--experimental-task-context`, a `context` or `retrieve` response SHALL end with one `gov: ` line per rule whose link overlaps the source bytes delivered. The line holds a JSON object with `task_id`, notebook `revision`, `entry_id`, `kind`, `author`, `provenance`, `source_link` and `status`.

Evidence: `governed_read` in src/mcp/tools.rs · tests/task_context.rs::source_reads_discover_only_current_linked_rules_and_flag_drift

#### Scenario: Retrieving a linked function
- **WHEN** a client calls `retrieve` with a handle for a function that a saved decision links to
- **THEN** the response contains a `gov: ` line with that decision's `entry_id`, `author` and `source_link`

#### Scenario: Asking context about a linked function
- **WHEN** a client calls `context` with a query naming the linked function
- **THEN** the response contains the same `gov: ` line

### Requirement: A current row quotes the rule
When the file version delivered is the one the link names, the row's `status` SHALL be `current` and the row SHALL quote the rule's text in `quote`, cut to its first 384 bytes with `more: true` when longer.

Evidence: `Engine::governing_entries` in src/task_context/governance.rs · tests/task_context.rs::source_reads_discover_only_current_linked_rules_and_flag_drift

#### Scenario: Reading code with a fresh linked rule
- **WHEN** a client retrieves a function whose linked rule has a fresh link
- **THEN** the `gov: ` row has `status: "current"` and a `quote` holding the rule's text

### Requirement: Reads that do not touch linked bytes stay quiet
A response whose delivered bytes do not overlap any rule's link SHALL carry no `gov: ` line, and a server started without `--experimental-task-context` SHALL add none to any read.

Evidence: `governed_read` in src/mcp/tools.rs · tests/task_context.rs::source_reads_discover_only_current_linked_rules_and_flag_drift

#### Scenario: Retrieving other lines of the same file
- **WHEN** a client calls `retrieve` on the whole file with a `lines` selection that excludes the linked function
- **THEN** the response has no `gov: ` line

#### Scenario: A server started without the flag
- **WHEN** a client calls `retrieve` or `context` for the linked function on a server started without `--experimental-task-context`
- **THEN** the response has no `gov: ` line

### Requirement: Only current rules of the primary workspace govern a read
A `gov: ` row SHALL be produced only for an entry that is selected, not superseded and of kind decision, constraint or requirement, and only for delivered bytes of the primary workspace. Saved change proposals SHALL be skipped, and one entry SHALL produce at most one row per read.

Evidence: `Engine::governing_entries` in src/task_context/governance.rs · no test found

#### Scenario: A deselected decision
- **WHEN** a client retrieves code linked from a decision that was deselected from its notebook's view
- **THEN** the response has no `gov: ` line for that decision

### Requirement: A changed file whose rule cannot be followed yields a stale_link row
When delivered bytes overlap the offsets a link cites, the file's hash is no longer the one the link names, and the linked bytes were not found intact exactly once, the row SHALL have `status: "stale_link"` and MUST NOT carry `quote`, `current_handle` or `lines`.

Evidence: `Engine::governing_entries` in src/task_context/governance.rs · tests/task_context.rs::source_reads_discover_only_current_linked_rules_and_flag_drift

#### Scenario: Reading a linked function after it was edited
- **WHEN** a client retrieves the cited range after the linked function's body changed and was reindexed
- **THEN** the `gov: ` row has `status: "stale_link"` and no `quote`

### Requirement: A moved rule follows its bytes as a moved_link row
When a link's anchored bytes occur exactly once in the file version delivered, a read overlapping their current position SHALL carry a row with `status: "moved_link"`, the rule's `quote`, the cited `source_link`, a `current_handle` and `lines.current`.

Evidence: `Engine::governing_entries` in src/task_context/governance.rs · tests/task_context.rs::a_moved_rule_follows_its_bytes_and_other_stale_links_are_never_guessed

#### Scenario: Reading the function at its new position
- **WHEN** a client retrieves a linked function after lines were inserted above it and the file was reindexed
- **THEN** the response has one `gov: ` row with `status: "moved_link"`, the rule's `quote`, and `current_handle` equal to the handle that was read

### Requirement: A moved rule does not govern what replaced it
A read of whatever now sits at the offsets a moved link originally cited MUST NOT carry a row for that rule. The rule follows its bytes, not its old position.

Evidence: `Engine::governing_entries` in src/task_context/governance.rs · tests/task_context.rs::a_moved_rule_follows_its_bytes_and_other_stale_links_are_never_guessed

#### Scenario: Reading the bytes now at the old offsets
- **WHEN** a client retrieves the byte range the link originally cited, which now holds other text
- **THEN** the response has no `gov: ` row for that rule

### Requirement: After re-confirmation the row reads current at the confirmed handle
Once a link is re-confirmed, a read of the confirmed bytes SHALL carry a `gov: ` row with `status: "current"`, `source_link` equal to the confirmed handle, and the rule's quote.

Evidence: `Engine::governing_entries` in src/task_context/governance.rs · tests/task_context.rs::a_reconfirmed_link_is_fresh_everywhere_and_leaves_the_entry_untouched

#### Scenario: Retrieving re-confirmed code
- **WHEN** a client calls `retrieve` with the handle recorded by a re-confirmation
- **THEN** the response has one `gov: ` row with `status: "current"` and `source_link` equal to that handle

### Requirement: A caller can ask for a read without rule lines
With `--experimental-task-context`, `context` and `retrieve` SHALL accept `no_governance: true` and then add no `gov: ` line.

Evidence: `FoundryMcp::read_governance` in src/mcp/tools.rs · tests/task_context.rs::source_reads_discover_only_current_linked_rules_and_flag_drift

#### Scenario: Opting out on one read
- **WHEN** a client calls `retrieve` for a linked function with `no_governance: true`
- **THEN** the response has no `gov: ` line

### Requirement: no_governance is refused where it cannot apply
A boolean `no_governance` sent to a server started without `--experimental-task-context` MUST be refused with `unsupported_mode`, and a value that is not a boolean MUST be refused as an invalid argument.

Evidence: `FoundryMcp::read_governance` in src/mcp/tools.rs · no test found

#### Scenario: no_governance on a server without the flag
- **WHEN** a client calls `retrieve` with `no_governance: true` on a server started without `--experimental-task-context`
- **THEN** the call fails with `unsupported_mode` and a message that linked decisions require `--experimental-task-context`

### Requirement: A server without memory shows no linked rules
A server started with `--no-memory` SHALL add no `gov: ` line to any read and SHALL return an empty `linked_entries_to_review` from `diff_impact`.

Evidence: `FoundryMcp::read_governance` and the `diff_impact` tool in src/mcp/tools.rs · no test found

#### Scenario: Retrieving linked code with memory disabled
- **WHEN** a client retrieves a linked function on a server started with `--experimental-task-context --no-memory`
- **THEN** the response has no `gov: ` line

### Requirement: Rule lines are bounded and say when they are incomplete
The `gov: ` lines of one read SHALL take at most half the response's token budget and at most 1,024 tokens, and SHALL number at most 16 rows drawn from at most 8 MiB of scanned notebook records. When a bound cuts rows, the response SHALL end with `gov: partial (linked evidence incomplete)`.

Evidence: `governed_read` in src/mcp/tools.rs, `Engine::governing_entries` in src/task_context/governance.rs · no test found

#### Scenario: More linked rules than one read may show
- **WHEN** a client retrieves code that more than 16 current rules link to
- **THEN** the response carries at most 16 `gov: ` rows followed by `gov: partial (linked evidence incomplete)`

### Requirement: Rule lines count against the read's token budget
`gov: ` lines SHALL be counted in the response's tokens. When source text plus rule lines exceed the budget, the source SHALL be repacked once into the remaining budget and its rule lines resolved again; if that still does not fit, the read MUST fail with `budget_too_small` and send no cut row.

Evidence: `governed_read` in src/mcp/tools.rs · no test found

#### Scenario: A budget too small for the code and its rule
- **WHEN** a client retrieves linked code with a token budget that cannot hold both the smallest source delivery and its rule line
- **THEN** the call fails with `budget_too_small`

### Requirement: diff_impact compares named working files with the indexed snapshot
`diff_impact`, an MCP tool on servers started with `--experimental-task-context` and the CLI command `foundry --store DIR diff-impact --path FILE`, SHALL compare each named working file with the version admitted to the index. It MUST NOT reindex or write to the store.

Evidence: `Engine::diff_impact` in src/diff_impact.rs · docs/validation.md "Code and notebook review on one owner — 2026-12-03"

#### Scenario: Reviewing an edit before reindexing
- **WHEN** a client edits a working file and calls `diff_impact` with its path
- **THEN** the reply is one JSON report with `baseline: "working tree versus admitted index"`, and `status` shows the same source revision as before

### Requirement: diff_impact gives each named file a state
Each file in the report SHALL have a `state`: `unchanged`, `modified`, `deleted` when it is indexed but absent from the working tree, `not_indexed`, or `file_budget` when the indexed or working file is larger than 1 MiB. The last two SHALL also set `partial: true`.

Evidence: `Engine::diff_impact` in src/diff_impact.rs · tests/task_context.rs::source_reads_discover_only_current_linked_rules_and_flag_drift

#### Scenario: One edited and one untouched file
- **WHEN** a client calls `diff_impact` with two paths after editing only the first working file
- **THEN** the second file's `state` is `unchanged` and the first file lists what the edit touches

### Requirement: diff_impact names the code units a change touches
For a modified or deleted file the report SHALL give `indexed_sha256`, `working_sha256`, the named `indexed_units` the change touches, each with an `indexed_handle`, and the names of the `working_units` it touches. A unit is a named piece of code such as a function, method or type.

Evidence: `Engine::diff_impact` in src/diff_impact.rs · tests/task_context.rs::source_reads_discover_only_current_linked_rules_and_flag_drift

#### Scenario: Editing a function and a method
- **WHEN** a client changes a literal inside a free function and inside a method, then calls `diff_impact`
- **THEN** `indexed_units` names the method by its qualified name and `working_units` contains that name

### Requirement: diff_impact names the rules linked to the changed bytes
For the changed ranges of the indexed version, `diff_impact` SHALL list under `linked_entries_to_review` the rules whose links overlap them, with the same rows and statuses as a source read: `current`, `stale_link` or `moved_link`.

Evidence: `Engine::diff_impact` in src/diff_impact.rs · tests/task_context.rs::source_reads_discover_only_current_linked_rules_and_flag_drift

#### Scenario: Editing a function a decision links to
- **WHEN** a client edits a linked function in the working tree and calls `diff_impact` on its path
- **THEN** `linked_entries_to_review` names the decision's `entry_id`

### Requirement: diff_impact still names a rule whose bytes moved
A rule whose linked bytes moved in the index since it was cited SHALL still be listed when a working edit falls inside those bytes, with `status: "moved_link"` and its `current_handle`.

Evidence: `Engine::governing_entries` in src/task_context/governance.rs · tests/task_context.rs::a_moved_rule_follows_its_bytes_and_other_stale_links_are_never_guessed

#### Scenario: Editing inside a function whose rule moved
- **WHEN** a client edits a function whose linked bytes had moved in the index and calls `diff_impact`
- **THEN** `linked_entries_to_review` holds one row for the rule with `status: "moved_link"` and its `current_handle`

### Requirement: diff_impact labels how each caller or test was found
`diff_impact` SHALL list callers and tests of the changed units under `callers_and_tests`, each with an `evidence` label: `compiler_reference` for a compiler-backed reference, `syntax_call_candidate` or `syntax_test_candidate` for a syntax match.

Evidence: `Engine::diff_impact` in src/diff_impact.rs · tests/task_context.rs::source_reads_discover_only_current_linked_rules_and_flag_drift

#### Scenario: A caller and a test of the changed function
- **WHEN** a client edits a function that another function and a test function call, then runs `diff_impact`
- **THEN** the caller appears with `evidence: "syntax_call_candidate"` and the test with `evidence: "syntax_test_candidate"`

### Requirement: A unit without a compiler definition does not stop the report
Each indexed unit SHALL report its `compiler_coverage`. A unit with no exact compiler definition, such as a Rust `impl` block, SHALL report `no_compiler_definition`, and the report MUST continue with the methods and other units it contains.

Evidence: `Engine::diff_impact` in src/diff_impact.rs · tests/task_context.rs::source_reads_discover_only_current_linked_rules_and_flag_drift

#### Scenario: A change inside an impl block
- **WHEN** a client edits a method inside a Rust `impl` and calls `diff_impact`
- **THEN** the `impl` row reads `compiler_coverage: "no_compiler_definition"` and the method has its own row

### Requirement: diff_impact reports incomplete evidence as partial
`diff_impact` SHALL set `partial: true` whenever a bound cut its evidence: more than 16 touched units in a file, more than 32 changed names or 32 caller rows in a report, or more references or linked rules than one request reads.

Evidence: `Engine::diff_impact` in src/diff_impact.rs · docs/validation.md "Rust impl comparisons on the everyday project owner — 2026-12-03"

#### Scenario: A change with more callers than one report lists
- **WHEN** a client calls `diff_impact` on a file whose changed units have more callers than the report holds
- **THEN** the report has `partial: true`

### Requirement: diff_impact never truncates its report
The report SHALL be delivered whole or not at all. When it does not fit the caller's token budget (default 4,096), the call MUST fail with `budget_too_small` and the minimum number of tokens that would fit.

Evidence: `pack` in src/diff_impact.rs · docs/validation.md "Rust impl comparisons on the everyday project owner — 2026-12-03"

#### Scenario: A budget smaller than the report
- **WHEN** a client calls `diff_impact` on a large changed file with a token budget below the report's size
- **THEN** the call fails with `budget_too_small` naming a minimum, and a retry at that minimum returns the report

### Requirement: diff_impact refuses requests outside its input limits
`diff_impact` MUST refuse, as an invalid argument and without a report, a request with no path or more than eight paths, a path that is absolute or has an empty, `.` or `..` component, a working file that the text indexing policy excludes, and a token budget outside 1 to 32,768.

Evidence: `Engine::diff_impact` in src/diff_impact.rs, `validate_path` in src/store.rs · no test found

#### Scenario: Nine paths in one request
- **WHEN** a caller runs `foundry --store DIR diff-impact` with nine `--path` arguments
- **THEN** the command fails with an invalid-argument error asking for one to eight admitted paths

### Requirement: An oversized diff_impact report is refused
A report larger than the 256 KiB response cap MUST be refused as an invalid argument that advises narrowing the paths.

Evidence: `pack` in src/diff_impact.rs · no test found

#### Scenario: A report past the response cap
- **WHEN** a caller requests `diff_impact` for paths whose report would exceed 256 KiB
- **THEN** the call fails with a message that the impact report exceeds capacity and to narrow the paths
