# project-memory Specification

## Purpose
Project memory keeps short, attributed notes about a project, such as a decision and who made it, in the same store as the indexed source. Each note is a record with the fields `id`, `workspace_id`, `revision`, `text`, `author`, `provenance` (the caller's statement of where the note came from) and `source_links` (citations of indexed source). A caller writes, corrects, reads, searches, exports, archives and forgets records explicitly; nothing is captured automatically, and records are kept for retrieval only. History and rationale: [008](../../../specs/008-scoped-durable-memory/spec.md), [007](../../../specs/007-multi-workspace-context/spec.md), [context-v2 contract](../../../specs/001-source-state-recovery/contracts/context-v2.md).

## Requirements

### Requirement: One memory surface on the CLI and the MCP server
The system SHALL offer memory through the `foundry memory` subcommands and through one MCP tool named `memory` that selects its operation with an `op` field. Both MUST use the same request parser and store operations, so a record written through one reads identically through the other.

Evidence: src/memory.rs `parse_request` · tests/memory.rs::catalog_names_one_memory_tool_and_no_memory_restores_the_old_catalog, ::put_update_export_forget_reopen_agrees_through_cli_and_mcp

#### Scenario: The catalog names one memory tool
- **WHEN** an MCP client lists the tools of a server started without `--no-memory`
- **THEN** the list contains `memory`
- **AND** it contains none of `remember`, `memory_update`, `memory_get`, `forget` or `memory_search`

#### Scenario: The CLI reads what the MCP tool wrote
- **WHEN** a record is created and updated through the MCP `memory` tool with `op` `put` and `update`, the server exits, and `foundry memory export` runs on the same store
- **THEN** the export holds exactly that record with its updated revision and text

### Requirement: Every request names its workspace
Every memory operation MUST carry `workspace_id`, the 64-character lowercase hexadecimal identifier the store was bound to at first index. The system SHALL refuse any other value with code `wrong_workspace`, and MUST check this before it checks whether the record exists.

Evidence: src/memory.rs `check_workspace`, `parse_workspace_id` · tests/memory.rs::wrong_workspace_fails_every_op_including_forget_of_an_absent_id (hex-format refusal: no test found)

#### Scenario: A foreign workspace is refused on every operation
- **WHEN** `put`, `update`, `get`, `forget`, `search` or `export` is called with a well-formed `workspace_id` that is not the store's
- **THEN** the command fails with code `wrong_workspace`

#### Scenario: Forgetting an absent record in a foreign workspace
- **WHEN** `memory forget` names an `id` that does not exist and a `workspace_id` that is not the store's
- **THEN** the command fails with code `wrong_workspace` and does not report `already_absent`

### Requirement: Unknown and contradictory fields are refused
The system SHALL refuse with code `invalid_argument` a memory request that has an unknown field, a null or wrongly typed field, a missing required field, or a field that contradicts its operation.

Evidence: src/memory.rs `parse_request`, `reject_fields` · tests/memory.rs::refusals_consume_no_revision, ::put_update_export_forget_reopen_agrees_through_cli_and_mcp (unknown `op` value: no test found)

#### Scenario: A malformed put
- **WHEN** `memory put` receives a body with an unknown field, a null author, or `source_links` that is not an array
- **THEN** the command exits with status 2 and code `invalid_argument`

#### Scenario: Fields that contradict the operation
- **WHEN** `put` carries `expected_revision`, or `update` omits it
- **THEN** the command fails with code `invalid_argument`

#### Scenario: An extra field on an MCP get
- **WHEN** the MCP `memory` tool is called with `op` `get` and an extra `limit` field
- **THEN** the call fails with code `invalid_argument`

#### Scenario: An unknown operation
- **WHEN** a memory request carries an `op` other than `put`, `update`, `get`, `forget`, `search`, `approve_archive` or `archive_status`
- **THEN** it fails with code `invalid_argument`

### Requirement: Record fields have fixed limits
The system SHALL refuse with code `invalid_argument` a record whose `id`, `text`, `author`, `provenance` or `source_links` is outside its limit, or whose whole request exceeds 64 KiB. The store operation itself MUST enforce the field limits, not only the request parser.

Evidence: src/memory.rs `parse_fields`, `Engine::validate_record_fields` · tests/memory.rs::refusals_consume_no_revision, ::direct_library_inputs_are_validated_at_the_engine_boundary

#### Scenario: Text outside its limit
- **WHEN** `put` carries empty text, text of only white space, or text longer than 16 KiB
- **THEN** the command fails with code `invalid_argument`

#### Scenario: Identifier and attribution outside their limits
- **WHEN** `put` carries an `id` that does not match `[A-Za-z0-9_-]{1,128}`, an empty `author` (the limit is 1 to 256 bytes), or blank `provenance` (the limit is 1024 bytes)
- **THEN** the command fails with code `invalid_argument`

#### Scenario: Too many source links
- **WHEN** a record is written with 9 source links (the limit is 8; an empty array is required when there are none)
- **THEN** the write fails with code `invalid_argument`

#### Scenario: An oversized request
- **WHEN** `memory put` receives a request larger than 64 KiB
- **THEN** the command fails with code `invalid_argument`

### Requirement: A refused request changes nothing
A memory request that is refused for any reason MUST write nothing and MUST NOT use up a revision number.

Evidence: src/memory.rs `parse_request`, `write_revision` · tests/memory.rs::refusals_consume_no_revision, ::cli_refuses_malformed_op_fields_without_touching_the_store

#### Scenario: Refusals use no revision
- **WHEN** several malformed `put` requests have been refused and a valid record is then created in a store with no other records
- **THEN** that record is reported at revision 1

### Requirement: CLI writes take one JSON object on standard input
`foundry memory put`, `update` and `approve-archive` SHALL read exactly one JSON object from standard input; the other subcommands take flags. If the object has an `op` field, it MUST be the string that names the subcommand; anything else is refused with `invalid_argument` before the store is opened.

Evidence: src/cli.rs `memory_run` · tests/memory.rs::cli_refuses_malformed_op_fields_without_touching_the_store

#### Scenario: A mismatched op field
- **WHEN** `memory put` receives a body whose `op` is `null`, a number, an array or the string `update`
- **THEN** the command exits with status 2 and code `invalid_argument`
- **AND** a following export shows no records

### Requirement: Put creates a record once
`put` SHALL create a record when its `id` is free and report `{id, revision, outcome}` without the text. An identical repeat MUST report the existing revision with outcome `unchanged`. A `put` whose fields differ from the stored record MUST fail with code `conflict` and change nothing.

Evidence: src/memory.rs `Engine::memory_put` · tests/memory.rs::lifecycle_revisions_and_conflicts_survive_restart

#### Scenario: A repeated identical put
- **WHEN** the same `put` body is sent twice
- **THEN** the first reply has outcome `created` and the second has outcome `unchanged` with the same revision

#### Scenario: A put with different content
- **WHEN** `put` names an existing `id` with different text
- **THEN** the command fails with code `conflict`
- **AND** `get` still returns the original text and revision

### Requirement: Update replaces a record only at the expected revision
`update` SHALL take the full replacement fields plus `expected_revision`. When that equals the record's current revision, the record MUST be replaced in one step with a new revision and outcome `updated`. Otherwise the command MUST fail with `conflict`, or with `not_found` when the `id` does not exist.

Evidence: src/memory.rs `Engine::memory_update` · tests/memory.rs::lifecycle_revisions_and_conflicts_survive_restart

#### Scenario: Two writers expect the same revision
- **WHEN** two `update` requests for one record both carry the same `expected_revision`
- **THEN** the first succeeds with a higher revision and the second fails with code `conflict`

#### Scenario: Updating a record that does not exist
- **WHEN** `update` names an `id` that was never created
- **THEN** the command fails with code `not_found`

### Requirement: Revisions are never reused
The system SHALL number revisions from one store-wide counter that only increases. The counter MUST NOT reset when records are forgotten, when the last record is removed or when the store is reopened, so a record created again under a forgotten `id` gets a higher revision than any before it.

Evidence: src/memory.rs `write_revision` · tests/memory.rs::forget_recreate_and_exhaustion_keep_revisions_monotonic_and_reports_content_free

#### Scenario: A forgotten id is created again
- **WHEN** a record at revision 2 is forgotten and a record with the same `id` is put again
- **THEN** the new record has a revision greater than 2
- **AND** an `update` expecting revision 2 fails with code `conflict` and a `forget` expecting revision 2 reports outcome `conflict`

#### Scenario: The counter survives an empty table
- **WHEN** every record is forgotten and a new record is then created
- **THEN** its revision is greater than every revision used before

### Requirement: An exhausted revision counter refuses writes
When the revision counter cannot increase any further, the system MUST refuse a write that needs a new revision with code `revision_exhausted` and leave the store unchanged.

Evidence: src/memory.rs `write_revision` · tests/memory.rs::forget_recreate_and_exhaustion_keep_revisions_monotonic_and_reports_content_free

#### Scenario: The counter is at its maximum
- **WHEN** the revision counter holds its largest possible value and `put` names a new `id`
- **THEN** the command fails with code `revision_exhausted` and the store contents are unchanged

### Requirement: Source links are verified when a record is written
A source link is a source handle: a citation naming an indexed file, a byte range and that file version's digest. When a record is created or replaced, the system SHALL verify every link against the indexed source in the same write, and MUST refuse the whole write if any link fails.

Evidence: src/store.rs `verified_link_span` · tests/memory.rs::linked_source_edits_report_stale_then_missing_while_memory_persists, ::m9_links_validate_against_verified_source_bytes (unindexed file: no test found)

#### Scenario: A link to a changed file
- **WHEN** `put` carries a handle taken before its file was edited and re-indexed
- **THEN** the command fails with code `stale_handle` and no record or revision is created

#### Scenario: A link that ends inside a character
- **WHEN** a record is written with a handle whose end offset falls inside a multi-byte character
- **THEN** the write fails with code `invalid_range`

#### Scenario: The linked file's stored bytes are damaged
- **WHEN** a record is created or updated with a link to a file whose stored content cannot be verified
- **THEN** the write fails with code `corrupt_source` and nothing is written

### Requirement: Retry outcomes are decided before links are checked
The system MUST decide whether a `put` is an identical repeat, and whether an `update` carries the current revision, before it examines source links, so a retried request gets the same answer even after a linked file has changed.

Evidence: src/memory.rs `Engine::memory_put`, `Engine::memory_update` · tests/memory.rs::retries_after_link_changes_keep_their_specified_outcomes

#### Scenario: A retried identical put after the source changed
- **WHEN** a `put` that already succeeded is sent again after its linked file was edited and re-indexed
- **THEN** the reply has outcome `unchanged` with the original revision

#### Scenario: A retried update whose revision was already used
- **WHEN** an `update` carries an `expected_revision` that is no longer current and a link that has gone stale
- **THEN** the command fails with code `conflict`

### Requirement: Get returns the exact record
`get` SHALL return the live record with its exact stored text, `kind: "memory"`, its revision, author, provenance and source links. It MUST fail with code `not_found` when the `id` does not exist.

Evidence: src/memory.rs `Engine::memory_get`, `MemoryGet` · tests/memory.rs::lifecycle_revisions_and_conflicts_survive_restart, ::forget_recreate_and_exhaustion_keep_revisions_monotonic_and_reports_content_free

#### Scenario: A multi-line record is read back whole
- **WHEN** `get` names a record whose text has several lines
- **THEN** the reply carries the full text exactly as stored and `kind` is `memory`

#### Scenario: A forgotten record
- **WHEN** `get` names a record that has been forgotten
- **THEN** the command fails with code `not_found`

### Requirement: Get reports the state of each source link
`get` SHALL return each source link as `{handle, status}`, where status is `fresh` when the linked file's indexed digest still matches the handle, `stale` when the file has changed, and `missing` when the file is no longer indexed. Reporting a status MUST NOT change the record or its revision.

Evidence: src/memory.rs `evaluate_link`, `LinkStatus` · tests/memory.rs::linked_source_edits_report_stale_then_missing_while_memory_persists

#### Scenario: A linked file is edited and then deleted
- **WHEN** a record links to a file, the file is edited and re-indexed, and later deleted and re-indexed
- **THEN** `get` reports the link as `fresh`, then `stale`, then `missing`
- **AND** the record's text and revision are the same each time

### Requirement: Memory search returns one compact line per record
`search` SHALL return a header line beginning `foundry memory`, then one line per matching record in the form `mem:<id>@r<revision> [links:<marker>] <author>: <first line>`. Only the first line of the text is shown, cut at a character boundary to at most 120 bytes. Full text comes only from `get`.

Evidence: src/response.rs `pack_memory_search`, `memory_line` · tests/memory.rs::source_search_and_context_exclude_memory_and_opt_in_shows_compact_lines

#### Scenario: A short record
- **WHEN** `memory search` finds a record with id `short`, revision 2, author `bob` and text `parse_record decision` followed by a second line
- **THEN** its line is `mem:short@r2 [links:none] bob: parse_record decision` and the second line of text is absent

#### Scenario: A long first line with multi-byte characters
- **WHEN** a found record's first line is longer than 120 bytes
- **THEN** the line shows at most 120 bytes of it and never ends inside a character

### Requirement: Stored text cannot forge search output
The system MUST replace control characters in the author and first line of a compact memory line with `?`, so stored text can neither start a new output line nor imitate a header or a link marker.

Evidence: src/response.rs `memory_line`, `single_line` · tests/memory.rs::source_search_and_context_exclude_memory_and_opt_in_shows_compact_lines, ::the_links_marker_is_computed_never_taken_from_stored_text

#### Scenario: An author containing a line break
- **WHEN** a record's author contains a control character and a line break followed by text that looks like a header
- **THEN** the search output still has exactly one line for that record and the control characters appear as `?`

#### Scenario: Text that imitates a marker
- **WHEN** an unlinked record's author and text both contain the characters `[links:missing]`
- **THEN** its line begins `mem:<id>@r<revision> [links:none] `

### Requirement: Each search line carries a computed link marker
The `[links:<marker>]` part of a compact line SHALL be computed from the record's links at read time and MUST always be present: `none` when the record has no links, otherwise each status that occurs, once, in the fixed order `fresh`, `stale`, `missing`, joined by `+`.

Evidence: src/memory.rs `MemoryHit::links_status` · tests/memory.rs::links_status_names_present_states_in_fixed_order, ::hit_link_markers_follow_real_source_transitions, ::mcp_memory_search_lines_carry_link_markers

#### Scenario: One of two linked files is edited
- **WHEN** a record links to two files, one of them is edited and re-indexed, and `memory search` finds the record
- **THEN** its line carries `[links:fresh+stale]`

#### Scenario: A record with no links
- **WHEN** `memory search` finds a record whose `source_links` is empty
- **THEN** its line carries `[links:none]`

#### Scenario: The marker over MCP
- **WHEN** the MCP `memory` tool searches after a linked file was edited and re-indexed
- **THEN** the record's line carries `[links:stale]`

### Requirement: Stale or missing links never hide a record
A record whose linked files have changed or disappeared MUST still be returned by `get`, `search` and `context` with memory, with its text and revision unchanged.

Evidence: src/memory.rs `validate_hits` · tests/memory.rs::hit_link_markers_follow_real_source_transitions, ::hit_statuses_project_from_the_final_read_not_the_candidate_read

#### Scenario: Every linked file is gone
- **WHEN** all files a record links to are deleted and re-indexed and `memory search` finds the record
- **THEN** its line carries `[links:missing]` and shows the record's original revision

### Requirement: Search inputs are bounded
`search` SHALL require a non-blank `query` of at most 4096 bytes, a hit limit from 1 to 64 (default 10) and an output budget from 1 to 32768 tokens (default 1024), and MUST refuse other values with `invalid_argument`.

Evidence: src/memory.rs `parse_request`, `Engine::memory_search`, `Engine::memory_hits` · tests/memory.rs::m12_public_search_inputs_are_bounded (blank or over-long query: no test found)

#### Scenario: A limit or budget outside its range
- **WHEN** a memory search asks for a limit of 0 or 65, or a token budget of 0 or 32769
- **THEN** it fails with code `invalid_argument`

### Requirement: The MCP memory tool takes no limit or budget
The MCP `memory` tool MUST NOT accept `limit` or `tokens`; its search uses the default limit and budget. The CLI accepts them as `--limit` and `--tokens`.

Evidence: src/mcp/tools.rs `FoundryMcp::memory` (`unknown_fields`) · tests/memory.rs::put_update_export_forget_reopen_agrees_through_cli_and_mcp (a `limit` on `op` `search` specifically: no test found)

#### Scenario: A limit on an MCP memory call
- **WHEN** the MCP `memory` tool is called with a `limit` field
- **THEN** the call fails with code `invalid_argument`

### Requirement: Search delivers only the current revision of live records
Search uses an index that can briefly lag behind the store. Before delivering a match, the system SHALL check it against the stored record and MUST drop one whose record is gone or whose revision is not current. Each dropped match MUST be counted as stale in the response, not hidden.

Evidence: src/memory.rs `validate_hits` · tests/memory.rs::interrupted_forget_and_stale_documents_never_leak, tests/task_context.rs::promotion_is_explicit_indexed_and_forget_removes_derived_retrieval

#### Scenario: A forgotten record is still in the search index
- **WHEN** a record has been forgotten but the search index has not caught up, and a memory search uses a term from its text
- **THEN** no hit for that record is returned and the search reports one stale match

#### Scenario: A record recreated before the index caught up
- **WHEN** a forgotten record's `id` is created again and a memory search runs before the index is refreshed
- **THEN** the old revision is not returned
- **AND** after a refresh the search returns the record at its new revision

#### Scenario: A record removed together with its notebook
- **WHEN** a notebook is forgotten, which removes a record promoted from it, and a memory search runs before the search index is refreshed
- **THEN** the removed record is not returned and the search reports one stale match

### Requirement: A full candidate window is reported
A memory search examines at most 256 index matches. The system MUST check that whole window against the stored records before cutting the result to the requested limit, and MUST report when the window was full so the caller knows more matches may exist.

Evidence: src/memory.rs `validate_hits`, `MemorySearchOutcome` · tests/memory.rs::memory_window_reports_candidates_full_and_stale_filled_windows

#### Scenario: Fewer matches than the window
- **WHEN** 255 records match one query with a limit of 10
- **THEN** 10 hits are returned and the window is not reported as full

#### Scenario: The window is full
- **WHEN** 256 or more records match one query
- **THEN** the search reports that the candidate window was full

#### Scenario: A stale match inside a full window
- **WHEN** one of the matching records was forgotten and the index has not caught up
- **THEN** the search still returns a full page of live records and reports one stale match

### Requirement: Source reads exclude memory unless asked
`foundry search` and `context` over source MUST NOT return memory records by default. When memory is requested and nothing matches, the context response MUST be byte-for-byte the same as without the request.

Evidence: src/response.rs `pack_context_with_memory` · tests/memory.rs::source_search_and_context_exclude_memory_and_opt_in_shows_compact_lines, ::empty_tail_packing_is_byte_identical_to_plain_context

#### Scenario: Plain source reads
- **WHEN** `foundry search` or `foundry context` runs without the memory option on a store that holds matching memory records
- **THEN** the output contains no `mem:` line

### Requirement: Context adds memory lines on request within the budget
`context` SHALL add memory when called with `--include-memory` (CLI) or `include_memory: true` (MCP): up to 10 compact `mem:` lines after the source content, inside the same token budget. Source content MUST keep priority; memory fills only the room that is left.

Evidence: src/response.rs `pack_context_with_memory`; src/memory.rs `CONTEXT_MEMORY_HITS` · tests/memory.rs::source_search_and_context_exclude_memory_and_opt_in_shows_compact_lines (the cap of 10: no test found)

#### Scenario: Context with memory and room to spare
- **WHEN** `foundry context <query> --tokens 2048 --include-memory` runs and a short record matches
- **THEN** the output starts with the `foundry context` header, contains source content, and contains that record's `mem:` line

#### Scenario: Context with memory in a small budget
- **WHEN** the same command runs with `--tokens 400`
- **THEN** the output still contains source content and is at most 400 tokens long

### Requirement: Memory lines in context describe the same read as the source
For a `context` response with memory, the system MUST check memory matches and compute their link markers in the same final read of the store that validates the source content, and MUST count dropped memory matches in the header's `stale:` count.

Evidence: src/store/context.rs `Engine::context_candidates_memory` · tests/memory.rs::hit_statuses_project_from_the_final_read_not_the_candidate_read, ::interrupted_forget_and_stale_documents_never_leak

#### Scenario: A linked file changes during the read
- **WHEN** a record's linked file is replaced after matches were collected but before the final read
- **THEN** the record's link status is `stale`, not `fresh`

#### Scenario: A forgotten record is still in the search index
- **WHEN** `context` with memory runs while a forgotten record is still in the search index
- **THEN** the record is not shown and the header contains `stale:1`

### Requirement: Forget reports one of three outcomes
`forget` SHALL require `id`, `workspace_id` and `expected_revision`, and SHALL answer with a successful report, not an error, in three cases: `deleted` when the revision matched, `already_absent` when no such record exists, and `conflict` when the record is at another revision.

Evidence: src/memory.rs `Engine::memory_forget` · tests/memory.rs::forget_recreate_and_exhaustion_keep_revisions_monotonic_and_reports_content_free, ::wrong_workspace_fails_every_op_including_forget_of_an_absent_id

#### Scenario: Forget at the current revision
- **WHEN** `forget` names a record and its current revision
- **THEN** the command succeeds with outcome `deleted` and `removed_revision` equal to that revision

#### Scenario: Forget at an old revision
- **WHEN** `forget` names a record with an `expected_revision` that is not current
- **THEN** the command succeeds with outcome `conflict` and the record is still exported

#### Scenario: Forget of an absent record
- **WHEN** `forget` names an `id` that does not exist in the bound workspace
- **THEN** the command succeeds with outcome `already_absent`

### Requirement: Forget reports carry no record content
A forget report MUST contain only `id`, `outcome`, `removed_revision` (when deleted), the store's memory revision counter and the number of live records. It MUST NOT contain the record's text, author or provenance.

Evidence: src/memory.rs `ForgetReport` · tests/memory.rs::forget_recreate_and_exhaustion_keep_revisions_monotonic_and_reports_content_free

#### Scenario: A record with distinctive content is forgotten
- **WHEN** a record whose text, author and provenance each hold a unique string is forgotten
- **THEN** none of those strings appear in the command's output

### Requirement: A forget takes effect when it commits
Once a forget has committed, the record MUST be gone from `get`, `search`, `context` with memory and `export`, even if the search index has not yet been updated. A forget interrupted before it commits MUST leave the record exactly as it was. Forgetting removes the record from this store only, not from earlier exports or backups.

Evidence: src/memory.rs `Engine::memory_forget_core`, `remove_live_copy` · tests/memory.rs::interrupted_forget_and_stale_documents_never_leak

#### Scenario: Interrupted before the commit
- **WHEN** a forget fails before its commit
- **THEN** `get` still returns the record at its previous revision

#### Scenario: Interrupted after the commit
- **WHEN** a forget fails after its commit but before the search index is updated
- **THEN** `get` fails with code `not_found`, a memory search returns no hit for the record, and an export omits it

### Requirement: Export pages every live record exactly
`foundry memory export` (CLI only) SHALL print live records as JSON Lines on standard output, one whole record per line, sorted by `id`. A page MUST stop at `--limit` rows (default 128) or 4 MiB, whichever comes first, and name the last printed `id` as `next_after_id`; `--after-id` continues after it.

Evidence: src/memory.rs `Engine::memory_export` · tests/memory.rs::export_pages_concatenate_losslessly_across_restart, ::export_stops_at_the_4mib_byte_cut_and_resumes_losslessly

#### Scenario: Two pages
- **WHEN** three records `a`, `b`, `c` exist and export runs with `--limit 2`, then with `--after-id b --limit 2`
- **THEN** the first page has 2 rows and `next_after_id` `b`, and the second has 1 row and a null `next_after_id`
- **AND** the two pages joined equal a single unpaged export

#### Scenario: Large records reach the byte limit first
- **WHEN** 128 records together exceed 4 MiB and export runs with a limit of 128
- **THEN** the first page holds fewer than 128 rows, is at most 4 MiB and carries a `next_after_id`
- **AND** following the cursor returns each of the 128 records exactly once

### Requirement: Export limits are enforced
Export MUST refuse with `invalid_argument` a `--limit` outside 1 to 128 and an `--after-id` that is empty or longer than 128 bytes.

Evidence: src/memory.rs `Engine::memory_export`, `EXPORT_PAGE_ROWS` · tests/memory.rs::export_pages_concatenate_losslessly_across_restart (`--after-id` bounds: no test found)

#### Scenario: A limit above the maximum
- **WHEN** export runs with `--limit 129`
- **THEN** the command fails with code `invalid_argument`

### Requirement: Export metadata carries counts only
Export SHALL print one JSON object on standard error holding only `rows`, `bytes` and `next_after_id`. Record text, author and provenance MUST NOT appear there; they appear only in the exported rows on standard output.

Evidence: src/cli.rs `memory_run` · tests/memory.rs::forget_recreate_and_exhaustion_keep_revisions_monotonic_and_reports_content_free, ::export_pages_concatenate_losslessly_across_restart

#### Scenario: Records with distinctive content are exported
- **WHEN** export runs on a store whose records hold unique strings in text, author and provenance
- **THEN** none of those strings appear on standard error

### Requirement: Get and export do not depend on the search index
`get` and `export` SHALL read the stored records directly and MUST keep working when the search index is damaged or missing.

Evidence: src/cli.rs `memory_run` (`Engine::open_authoritative`) · tests/memory.rs::broken_lexical_index_still_reads_and_exports_and_a_corrupt_row_is_named

#### Scenario: The search index is damaged
- **WHEN** the search index is corrupted and `memory get` and `memory export` run
- **THEN** both succeed and return the stored records
- **AND** `foundry search` fails with code `repair_required` until `foundry repair-index` runs

### Requirement: Writes commit even when the search index is damaged
A `put`, `update` or `forget` MUST commit to the store even when the search index cannot be updated. The index change is queued and MUST be applied by a later `foundry repair-index` or refresh, without changing the reply already given.

Evidence: src/store/sources.rs `Engine::drain_memory_key` · tests/memory.rs::a_put_while_the_index_is_broken_queues_and_repair_makes_it_searchable (update and forget under index damage: no test found)

#### Scenario: A put during index damage
- **WHEN** a record is put while the search index is corrupted
- **THEN** the put succeeds and `get` returns the record at revision 1
- **AND** after `foundry repair-index`, `memory search` finds it

### Requirement: A damaged record is reported, never treated as absent
When a stored record cannot be decoded, or names a different `id` than the key it is stored under, the system SHALL fail `get`, `forget`, `export`, `search` and `context` with memory with code `corrupt_memory` naming the record. Healthy source MUST stay readable.

Evidence: src/memory.rs `decode_row` · tests/memory.rs::broken_lexical_index_still_reads_and_exports_and_a_corrupt_row_is_named, ::m10_corrupt_memory_rows_fail_search_and_context_never_succeed

#### Scenario: Get, forget and export meet a damaged record
- **WHEN** a stored record is not valid JSON and `get` or `forget` names it, or `export` reaches it
- **THEN** each command fails with code `corrupt_memory`, and the `get` error names the record's `id`

#### Scenario: Search and context meet a damaged record
- **WHEN** a stored record names a different `id` than its key and `memory search` or `context --include-memory` matches it
- **THEN** the command fails with code `corrupt_memory` and prints no result text

#### Scenario: Source is still readable
- **WHEN** a damaged memory record exists and `foundry retrieve` is called with a valid source handle
- **THEN** the retrieve succeeds

### Requirement: Indexing and repair never change records
Re-indexing source, deleting source files and rebuilding the search index SHALL leave every memory record byte-for-byte unchanged, and a rebuild MUST make the records searchable again.

Evidence: src/store/lifecycle.rs (repair re-queues every live record) · tests/memory.rs::reindex_and_full_repair_preserve_records_and_restore_their_documents

#### Scenario: Re-index and repair
- **WHEN** a source file is edited and re-indexed, the search index is corrupted, and `foundry repair-index` runs
- **THEN** `memory export` prints the same bytes as before and `memory search` finds the record again

### Requirement: Source paths and record ids cannot collide
A source file and a memory record MUST NOT affect each other even when the file's path looks like a memory key, for example a file named `memory:x` beside a record with id `x`.

Evidence: src/memory.rs `source_pending_key`, `memory_pending_key` · tests/memory.rs::a_source_named_memory_x_and_a_memory_record_x_never_affect_each_other

#### Scenario: The file is deleted
- **WHEN** a file named `memory:x` is indexed, a record `x` is put, and the file is deleted and re-indexed
- **THEN** `memory search` still finds record `x` and `get` returns it at its original revision

#### Scenario: The record is forgotten
- **WHEN** the file exists again, is re-indexed, and record `x` is forgotten
- **THEN** `foundry search` still finds the file's content and `memory search` no longer finds the record

### Requirement: Waiting memory index work is counted apart from source work
The `pending:<n>` segment of a memory search header SHALL count only memory records whose index update is still waiting. Waiting memory work MUST NOT appear in source-read headers or in the source count of `foundry index`, and `foundry repair-index` MUST report `drained_memory` apart from `drained_sources`.

Evidence: src/memory.rs `Engine::memory_hits` · tests/memory.rs::pending_and_drain_counts_stay_per_namespace, ::m8_source_readers_count_only_source_pending

#### Scenario: Only memory work is waiting
- **WHEN** one memory record is waiting for its index update and no source work is waiting
- **THEN** the `memory search` header contains `pending:1` and the `foundry search` header has no `pending:` segment

#### Scenario: Repair reports both kinds
- **WHEN** `foundry repair-index` runs on a store with one source file and one waiting memory record
- **THEN** its report gives `drained_sources` and `drained_memory` as separate numbers

### Requirement: The --no-memory flag switches memory off without touching records
When the MCP server is started with `--no-memory`, the tool list MUST NOT contain `memory`, and `context` with `include_memory: true` MUST be refused with code `unsupported_mode`. The flag MUST NOT alter or delete any record; a later start without it reads them back exactly.

Evidence: src/mcp/tools.rs `FoundryMcp::new`, `FoundryMcp::context` · tests/memory.rs::catalog_names_one_memory_tool_and_no_memory_restores_the_old_catalog

#### Scenario: Memory is switched off
- **WHEN** an MCP client connects to a server started with `--no-memory`
- **THEN** the tool list has no `memory` tool and `context` with `include_memory: true` fails with code `unsupported_mode`
- **AND** `context` without that option still succeeds

#### Scenario: Memory is switched back on
- **WHEN** a store with one record is served with `--no-memory`, then served again without it
- **THEN** `memory export` prints the same bytes as before and the MCP `memory` tool returns the record at its original revision

### Requirement: The --no-memory flag also blocks notebook commands that write memory
With `--no-memory`, the MCP `task_context` tool (served only with `--experimental-task-context`) MUST refuse its `promote` and `archive_copy` commands with code `unsupported_mode`, because both change project memory.

Evidence: src/mcp/tools.rs `FoundryMcp::task_context` · no test found

#### Scenario: Promotion while memory is off
- **WHEN** a server started with `--experimental-task-context --no-memory` receives a `task_context` request whose command is `promote` or `archive_copy`
- **THEN** the call fails with code `unsupported_mode`

### Requirement: Memory belongs to the primary root only
When the MCP server serves several roots (one writable primary plus read-only reference roots admitted with `--reference`), memory SHALL be stored in and read from the primary's store only. `context` with memory MUST add `mem:` lines only when the primary is among the selected roots and can serve the query.

Evidence: src/mcp/tools.rs `FoundryMcp::memory`, `FoundryMcp::context_roots` · tests/memory.rs::multi_root_memory_follows_primary_selection_and_never_fails_the_response

#### Scenario: Only a reference root is selected
- **WHEN** `context` is called with `roots` naming only a reference root and `include_memory: true`, and the primary holds a matching record
- **THEN** the call succeeds and the text contains no `mem:` line

### Requirement: An unavailable primary does not fail a multi-root context
When the primary root cannot serve a query, for example because its search index is damaged, a multi-root `context` call with memory MUST still succeed from the other roots without `mem:` lines. A damaged matching memory record in a serving primary MUST still fail the call with `corrupt_memory`.

Evidence: src/mcp/tools.rs `FoundryMcp::context_roots` · tests/memory.rs::m11_multi_root_memory_propagates_corruption_and_keeps_coverage

#### Scenario: The primary's search index is damaged
- **WHEN** the primary's search index is corrupted and `context` is called with `include_memory: true`
- **THEN** the call succeeds from the reference root, the header still names the primary, and the text contains no `mem:` line

#### Scenario: The primary holds a damaged matching record
- **WHEN** a matching memory record in the primary is damaged and `context` is called with `include_memory: true`
- **THEN** the call fails with code `corrupt_memory`

### Requirement: Memory is never exported for training
`foundry export-training` MUST NOT include any memory record, whatever the record's text or provenance says about permission. Consent to store and retrieve a note is not consent to train on it.

Evidence: src/memory.rs (module contract) · tests/memory.rs::memory_is_never_exported_for_training_whatever_its_provenance_says

#### Scenario: A record that claims training permission
- **WHEN** a feedback row with `allow_training: true` and a memory record whose provenance says `allow_training=true` both exist and `foundry export-training` runs
- **THEN** the output holds the feedback row only and none of the memory record's text or id

### Requirement: Archive status shows whether the current revision is approved
Archiving moves a record out of memory into a task notebook (a saved work item) and needs a reviewer's recorded approval first. `archive_status` SHALL report a live record's revision, a `status` of `approved` or `approval_required` for that revision, and any recorded approval.

Evidence: src/memory/archive.rs `Engine::memory_archive_status` · tests/memory.rs::archives_require_the_reviewers_approval_of_the_live_revision (absent `id`: no test found)

#### Scenario: A new record
- **WHEN** `memory archive-status` names a record that has just been created
- **THEN** the reply has `status` `approval_required`

#### Scenario: An approved record
- **WHEN** `memory archive-status` names a record whose current revision has been approved
- **THEN** the reply has `status` `approved`

### Requirement: Approval names one exact revision
`approve_archive` SHALL record an approval from `id`, `workspace_id`, `expected_revision`, `author` (the reviewer) and `provenance` (the source of the reviewer's consent), both non-blank. It MUST fail with `conflict` unless `expected_revision` is the current revision. An approval counts only for the revision it names.

Evidence: src/memory/archive.rs `Engine::memory_approve_archive` · tests/memory.rs::archives_require_the_reviewers_approval_of_the_live_revision (blank fields: no test found)

#### Scenario: The reviewer approves the current revision
- **WHEN** `memory approve-archive` names the record's current revision with a reviewer and a consent source
- **THEN** `archive-status` reports `approved`, and still does after the identical `put` is sent again

#### Scenario: The record is edited after approval
- **WHEN** an approved record is updated
- **THEN** `archive-status` reports `approval_required` and still shows the earlier approval with its earlier revision
- **AND** approving the earlier revision fails with code `conflict`

### Requirement: A later approval must come from the same reviewer
When a record already has an approval, `approve_archive` MUST fail with code `conflict` if the request names a different reviewer, including after the record was updated. Approving a revision the same reviewer already approved returns the existing status and writes nothing.

Evidence: src/memory/archive.rs `Engine::memory_approve_archive` · tests/memory.rs::archives_require_the_reviewers_approval_of_the_live_revision (repeat approval: no test found)

#### Scenario: A different person approves the new revision
- **WHEN** a record approved by one reviewer is updated and `approve-archive` names the new revision with another reviewer's name
- **THEN** the command fails with code `conflict` and `get` returns the updated record unchanged

#### Scenario: The same reviewer approves the new revision
- **WHEN** the original reviewer approves the updated record's current revision
- **THEN** the command succeeds and the record can be archived at that revision

### Requirement: Archiving removes a record only with a matching approval
The `task_context` command `archive_copy` SHALL move a record into the destination notebook only when an approval names its current revision; otherwise it MUST fail with `conflict` and leave the record in memory. The notebook entry MUST hold the exact record and its approval.

Evidence: src/memory/archive.rs `take_approved_copy` · tests/memory.rs::archives_require_the_reviewers_approval_of_the_live_revision; docs/validation.md "Reviewer approval follows the copy revision — 2026-11-29"

#### Scenario: Archive without approval
- **WHEN** `archive_copy` names a record that has no approval for its current revision
- **THEN** the command fails with code `conflict` and `memory get` still returns the record

#### Scenario: Archive with approval
- **WHEN** `archive_copy` names an approved record at its approved revision
- **THEN** `memory get` fails with code `not_found`
- **AND** reading the new notebook entry shows the record's id, revision, text and author and the reviewer's name

### Requirement: An archive is all or nothing and ends the approval
The removal from memory and the new notebook entry MUST be saved together or not at all. Removing a record, by archive or by forget, MUST discard its approval, so a record later created under the same `id` starts as `approval_required`.

Evidence: src/memory.rs `remove_live_copy`, `write_revision` · tests/task_context.rs::archive_move_is_atomic_across_abrupt_exit, tests/memory.rs::archives_require_the_reviewers_approval_of_the_live_revision

#### Scenario: The process dies during an archive
- **WHEN** the process is killed just before or just after the archive is saved
- **THEN** either the record is still in memory with its approval and the notebook has no archived entry, or the record is gone and the notebook entry holds it

#### Scenario: The id is used again after archiving
- **WHEN** a record is put again under an `id` that was archived
- **THEN** `archive-status` reports `approval_required`

### Requirement: A promoted notebook decision becomes an ordinary record
The `task_context` command `promote` SHALL create a memory record from one notebook decision only on explicit request. Its text and links are the decision's, and its provenance names the notebook, entry and entry digest before the caller's own. The record then behaves like any other memory record.

Evidence: src/task_context.rs `Command::Promote` · tests/task_context.rs::promotion_is_explicit_indexed_and_forget_removes_derived_retrieval

#### Scenario: A decision is promoted
- **WHEN** `promote` names a decision entry and a new memory `id`
- **THEN** `memory get` returns a record whose text is the decision's text and whose provenance names the notebook and entry it came from
- **AND** a memory search finds it by a word from that text

### Requirement: A refused promotion writes nothing
`promote` MUST be refused, writing nothing, when the entry is not a decision, when its text exceeds the memory text limit, when a linked file has changed (`stale_handle`), or when the memory `id` exists or was used by an earlier promotion from that notebook (`conflict`).

Evidence: src/task_context.rs `Command::Promote` · tests/task_context.rs::promotion_rejects_non_decisions_oversize_and_stale_sources_atomically, ::deleted_promotions_keep_their_lineage_and_cannot_be_reassigned

#### Scenario: A non-decision or oversized entry
- **WHEN** `promote` names an entry that is not a decision, or a decision longer than the memory text limit
- **THEN** the command fails, `memory get` for the requested `id` fails with `not_found`, and the notebook's revision is unchanged

#### Scenario: A decision whose linked file changed
- **WHEN** `promote` names a decision whose linked file was edited after the decision was saved
- **THEN** the command fails with code `stale_handle` and no memory record is created

#### Scenario: A promotion id is reused
- **WHEN** a promoted record has been forgotten and `promote` names the same memory `id` for another decision of that notebook
- **THEN** the command fails with code `conflict`

### Requirement: Forgetting a notebook removes only untouched promoted records
When a notebook is forgotten, the system SHALL, in the same save, remove each record promoted from it that is still at its promoted revision, and MUST keep any that was since updated or created again. The reply names both groups in `forgotten_memory_ids` and `retained_memory_ids`.

Evidence: src/task_context.rs `Command::Forget` · tests/task_context.rs::cascade_forget_is_atomic_across_task_and_promoted_memory_on_abrupt_exit, ::deleted_promotions_keep_their_lineage_and_cannot_be_reassigned

#### Scenario: One promoted record was edited, one was not
- **WHEN** a notebook with two promoted records is forgotten after one of them was changed with `memory update`
- **THEN** the reply lists the untouched record in `forgotten_memory_ids` and the edited one in `retained_memory_ids` with its current revision
- **AND** `memory get` fails with `not_found` for the first and returns the second unchanged

#### Scenario: A promoted id was forgotten and created again by hand
- **WHEN** a promoted record is forgotten with `memory forget`, put again under the same `id`, and the notebook is then forgotten
- **THEN** `forgotten_memory_ids` is empty and `memory get` still returns the recreated record at its own revision
