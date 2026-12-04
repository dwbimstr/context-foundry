# project-memory Specification

## Purpose
Project memory keeps short, attributed notes about a project, such as a decision and who made it, in the same store as the indexed source. Each note is a record with the fields `id`, `workspace_id`, `revision`, `text`, `author`, `provenance` (the caller's statement of where the note came from) and `source_links` (citations of indexed source). A caller writes, corrects, reads, searches, exports, archives and forgets records explicitly; nothing is captured automatically, and records are kept for retrieval only. A task notebook is a saved work item kept in the same store (see task-notebook); promoting a notebook decision copies it into project memory as a record, and archiving moves a record out of memory into a notebook. History and rationale: [008](../../../specs/008-scoped-durable-memory/spec.md), [007](../../../specs/007-multi-workspace-context/spec.md), [context-v2 contract](../../../specs/001-source-state-recovery/contracts/context-v2.md).

## Requirements

### Requirement: One memory tool on the MCP server
The MCP server SHALL offer memory through one tool named `memory` that selects its operation with an `op` field: `put`, `update`, `get`, `forget`, `search`, `approve_archive` or `archive_status`.

Evidence: src/mcp/tools.rs `FoundryMcp::memory` · tests/memory.rs::catalog_names_one_memory_tool_and_no_memory_restores_the_old_catalog

#### Scenario: The catalog names one memory tool
- **WHEN** an MCP client lists the tools of a server started without `--no-memory`
- **THEN** the list contains `memory`
- **AND** it contains none of `remember`, `memory_update`, `memory_get`, `forget` or `memory_search`

### Requirement: The CLI and the MCP tool share one request parser
The `foundry memory` subcommands SHALL send every operation the MCP tool also offers through the same request parser and store operations, so a record written through one reads identically through the other. `foundry memory export` is offered on the CLI only; its inputs are checked by its store operation.

Evidence: src/memory.rs `parse_request`, `Engine::memory_export`; src/cli.rs `memory_run` · tests/memory.rs::put_update_export_forget_reopen_agrees_through_cli_and_mcp

#### Scenario: The CLI reads what the MCP tool wrote
- **WHEN** a record is created and updated through the MCP `memory` tool with `op` `put` and `update`, the server exits, and `foundry memory export` runs on the same store
- **THEN** the export holds exactly that record with its updated revision and text

### Requirement: Every request names its workspace
Every memory operation MUST carry `workspace_id`, the 64-character lowercase hexadecimal identifier the store was bound to at first index. A well-formed value that is not the store's MUST be refused with `wrong_workspace`, and this MUST be checked before the system checks whether the record exists.

Evidence: src/memory.rs `check_workspace` · tests/memory.rs::wrong_workspace_fails_every_op_including_forget_of_an_absent_id

#### Scenario: A foreign workspace is refused on every operation
- **WHEN** `put`, `update`, `get`, `forget`, `search` or `export` is called with a well-formed `workspace_id` that is not the store's
- **THEN** the command fails with code `wrong_workspace`

#### Scenario: Forgetting an absent record in a foreign workspace
- **WHEN** `memory forget` names an `id` that does not exist and a `workspace_id` that is not the store's
- **THEN** the command fails with code `wrong_workspace` and does not report `already_absent`

### Requirement: A store with no bound workspace refuses memory
On a store that is not yet bound to a workspace, every memory operation MUST fail with code `workspace_unbound`.

Evidence: src/memory.rs `check_workspace` · no test found

#### Scenario: A store with no bound workspace
- **WHEN** `memory get` runs on a store whose `foundry status` reports no `workspace_id`
- **THEN** the command fails with code `workspace_unbound`

### Requirement: A malformed workspace identifier is refused
A `workspace_id` that is not 64 lowercase hexadecimal characters MUST be refused with `invalid_argument` by the request parser. `foundry memory export`, which does not use that parser, answers `wrong_workspace` for it.

Evidence: src/memory.rs `parse_workspace_id`, `check_workspace` · no test found

#### Scenario: An upper-case workspace identifier
- **WHEN** `memory get` carries a `workspace_id` written in upper-case hexadecimal
- **THEN** the command fails with code `invalid_argument`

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
`foundry memory put`, `update` and `approve-archive` SHALL read exactly one JSON object from standard input; the other subcommands take flags, and `search` takes its query as an argument. Input that is not UTF-8, is not valid JSON, or is JSON other than a single object MUST be refused with `invalid_argument` before the store is opened.

Evidence: src/cli.rs `memory_run`, `MemoryAction` · no test found

#### Scenario: A body that is not a JSON object
- **WHEN** `memory put` receives `[]`, plain text, or two JSON objects on standard input
- **THEN** the command exits with status 2 and code `invalid_argument`
- **AND** a following export shows no records

### Requirement: An op field in a CLI body must name its subcommand
If the JSON body of a CLI memory write has an `op` field, it MUST be the string that names the subcommand; any other value MUST be refused with `invalid_argument` before the store is opened.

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
A source link is a source handle: a citation naming a workspace, an indexed file, a byte range and that file version's digest. When a record is created or replaced, the system SHALL verify every link against the indexed source in the same write, and MUST refuse the whole write, writing nothing, if any link fails.

Evidence: src/memory.rs `write_revision`; src/store.rs `validate_link_span` · tests/memory.rs::linked_source_edits_report_stale_then_missing_while_memory_persists

#### Scenario: A link to a changed file
- **WHEN** `put` carries a handle taken before its file was edited and re-indexed
- **THEN** the command fails with code `stale_handle` and no record or revision is created

### Requirement: A link to changed or damaged source is refused
A link whose file has changed since the handle was issued MUST be refused with `stale_handle`. A link to a file whose stored content cannot be verified MUST be refused with `corrupt_source`.

Evidence: src/store.rs `verified_link_span` · tests/memory.rs::linked_source_edits_report_stale_then_missing_while_memory_persists, ::m9_links_validate_against_verified_source_bytes

#### Scenario: The linked file's stored bytes are damaged
- **WHEN** a record is created or updated with a link to a file whose stored content cannot be verified
- **THEN** the write fails with code `corrupt_source` and nothing is written

### Requirement: A link range must lie on characters inside its file
A link whose byte range runs past the end of the file, is empty or reversed on a non-empty file, or starts or ends inside a multi-byte character MUST be refused with `invalid_range`.

Evidence: src/store.rs `verified_link_span` · tests/memory.rs::m9_links_validate_against_verified_source_bytes (out-of-bounds range: no test found)

#### Scenario: A link that ends inside a character
- **WHEN** a record is written with a handle whose end offset falls inside a multi-byte character
- **THEN** the write fails with code `invalid_range`

### Requirement: A link must name an indexed file of this workspace
A link that is not a well-formed source handle MUST be refused with `invalid_argument`, a handle issued for a different workspace with `wrong_workspace`, and a handle naming a file that is not indexed with `not_found`.

Evidence: src/memory.rs `parse_fields`; src/store.rs `HandleRef::parse`, `verified_link_span` · no test found

#### Scenario: A link to a file that is not indexed
- **WHEN** `memory put` carries a well-formed handle whose path is not in the index
- **THEN** the command fails with code `not_found` and no record or revision is created

#### Scenario: A link issued for another workspace
- **WHEN** `memory put` carries the store's own `workspace_id` and a source link whose workspace part belongs to a different workspace
- **THEN** the command fails with code `wrong_workspace` and nothing is written

#### Scenario: A malformed link
- **WHEN** `memory put` carries a `source_links` item that is not a source handle
- **THEN** the command fails with code `invalid_argument`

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
`search` SHALL return a header line beginning `foundry memory`, then one line per matching record in the form `mem:<id>@r<revision> [links:<marker>] <author>: <first line>`. The first line is cut at a character boundary to at most 120 bytes; full text comes only from `get`. With no match, the reply is the header alone.

Evidence: src/response.rs `pack_memory_search`, `memory_line` · tests/memory.rs::source_search_and_context_exclude_memory_and_opt_in_shows_compact_lines

#### Scenario: A short record
- **WHEN** `memory search` finds a record with id `short`, revision 2, author `bob` and text `parse_record decision` followed by a second line
- **THEN** its line is `mem:short@r2 [links:none] bob: parse_record decision` and the second line of text is absent

#### Scenario: A long first line with multi-byte characters
- **WHEN** a found record's first line is longer than 120 bytes
- **THEN** the line shows at most 120 bytes of it and never ends inside a character

### Requirement: Memory search matches record text only
`search` MUST return memory records only, never source, notebook entries or other stored documents, even when the query also matches source. A record matches when a word of the query occurs anywhere in its text; its `id`, `author` and `provenance` are not searched.

Evidence: src/store/lexical.rs `Engine::memory_plan`, `Engine::record_plan`; src/store/sources.rs `Engine::drain_memory_key` · tests/memory.rs::source_search_and_context_exclude_memory_and_opt_in_shows_compact_lines

#### Scenario: A query that also matches source
- **WHEN** `memory search parse_record` runs on a store where both an indexed source file and two records contain `parse_record`
- **THEN** the output is the header line and two `mem:` lines, with no source line

### Requirement: Stored text cannot forge search output
The system MUST replace every ASCII control character except tab in the author and first line of a compact memory line with `?`, so stored text cannot start a new output line or imitate a header. The link marker is written before the author, so stored text cannot displace it.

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

### Requirement: Memory search output fits its token budget
The complete `search` reply MUST fit the requested token budget. A `mem:` line that does not fit SHALL be left out and counted as omitted; when not even the header fits, the call MUST fail with code `budget_too_small`. The CLI SHALL print one JSON object on standard error holding `stdout_tokens`, `tokenizer` and `omitted`.

Evidence: src/response.rs `pack_memory_search`, `pack`; src/cli.rs `memory_run` · no test found

#### Scenario: More hits than the budget holds
- **WHEN** `memory search` runs with a `--tokens` value too small for every matching line
- **THEN** standard output is within that many tokens and the JSON on standard error has `omitted` greater than 0

### Requirement: The MCP memory tool takes no limit or budget
The MCP `memory` tool MUST NOT accept `limit` or `tokens`; its search uses the default limit and budget. The CLI accepts them as `--limit` and `--tokens`.

Evidence: src/mcp/tools.rs `FoundryMcp::memory` (`unknown_fields`) · tests/memory.rs::put_update_export_forget_reopen_agrees_through_cli_and_mcp (a `limit` on `op` `search` specifically: no test found)

#### Scenario: A limit on an MCP memory call
- **WHEN** the MCP `memory` tool is called with a `limit` field
- **THEN** the call fails with code `invalid_argument`

### Requirement: Search delivers only the current revision of live records
Search uses an index that can briefly lag behind the store. Before delivering a match, the system SHALL check it against the stored record and MUST drop one whose record is gone or whose revision is not current, counting each dropped match in the `stale:<n>` segment of the search header.

Evidence: src/memory.rs `validate_hits` · tests/memory.rs::interrupted_forget_and_stale_documents_never_leak, tests/task_context.rs::promotion_is_explicit_indexed_and_forget_removes_derived_retrieval

#### Scenario: A forgotten record is still in the search index
- **WHEN** a record has been forgotten but the search index has not caught up, and a memory search uses a term from its text
- **THEN** no `mem:` line for that record is returned and the header contains `stale:1`

#### Scenario: A record recreated before the index caught up
- **WHEN** a forgotten record's `id` is created again and a memory search runs before the index is refreshed
- **THEN** the old revision is not returned
- **AND** after a refresh the search returns the record at its new revision

#### Scenario: A record removed together with its notebook
- **WHEN** a task notebook is forgotten, which removes a record promoted from it, and a memory search runs before the search index is refreshed
- **THEN** the removed record is not returned and the header contains `stale:1`

### Requirement: A full candidate window is reported
A memory search examines at most 256 index matches. The system MUST check that whole window against the stored records before cutting the result to the requested limit, and MUST add `candidates:full` to the search header when the window was full.

Evidence: src/store/lexical.rs `Engine::record_plan`; src/memory.rs `validate_hits` · tests/memory.rs::memory_window_reports_candidates_full_and_stale_filled_windows

#### Scenario: Fewer matches than the window
- **WHEN** 255 records match one query with a limit of 10
- **THEN** 10 `mem:` lines are returned and the header does not contain `candidates:full`

#### Scenario: The window is full
- **WHEN** 256 or more records match one query
- **THEN** the header contains `candidates:full`

#### Scenario: A stale match inside a full window
- **WHEN** one of the matching records was forgotten and the index has not caught up
- **THEN** the search still returns a full page of live records and the header contains `stale:1`

### Requirement: Source reads exclude memory unless asked
`foundry search` and `context` over source MUST NOT return memory records by default. When memory is requested and nothing matches, the context response MUST be byte-for-byte the same as without the request.

Evidence: src/response.rs `pack_context_with_memory` · tests/memory.rs::source_search_and_context_exclude_memory_and_opt_in_shows_compact_lines, ::empty_tail_packing_is_byte_identical_to_plain_context

#### Scenario: Plain source reads
- **WHEN** `foundry search` or `foundry context` runs without the memory option on a store that holds matching memory records
- **THEN** the output contains no `mem:` line

### Requirement: Context adds memory lines on request within the budget
`context` SHALL add memory when called with `--include-memory` (CLI) or `include_memory: true` (MCP): up to 10 compact `mem:` lines after the source content, inside the same token budget. Source content MUST keep priority; memory fills only the room that is left.

Evidence: src/response.rs `pack_context_with_memory`; src/memory.rs `CONTEXT_MEMORY_HITS` · tests/memory.rs::source_search_and_context_exclude_memory_and_opt_in_shows_compact_lines

#### Scenario: Context with memory and room to spare
- **WHEN** `foundry context <query> --tokens 2048 --include-memory` runs and a short record matches
- **THEN** the output starts with the `foundry context` header, contains source content, and contains that record's `mem:` line

#### Scenario: Context with memory in a small budget
- **WHEN** the same command runs with `--tokens 400`
- **THEN** the output still contains source content and is at most 400 tokens long

### Requirement: Memory lines that do not fit a context are not counted
A memory line that does not fit the remaining context budget SHALL be skipped and is not counted in the response's omitted count, so a caller who must see every match uses `memory search`.

Evidence: src/response.rs `pack_context_with_memory` · no test found

#### Scenario: A matching record that does not fit
- **WHEN** `context --include-memory` runs with a budget that the source content nearly fills and a record matches
- **THEN** the output has no `mem:` line for that record

### Requirement: include_memory must be a boolean
On the MCP `context` tool, an `include_memory` value that is not `true` or `false` MUST be refused with `invalid_argument`.

Evidence: src/mcp/tools.rs `FoundryMcp::context` · no test found

#### Scenario: include_memory is not a boolean
- **WHEN** the MCP `context` tool is called with `include_memory: null` or `include_memory: "yes"`
- **THEN** the call fails with code `invalid_argument`

### Requirement: Memory lines in context describe the same moment as the source
In a `context` response with memory, the source content, the memory lines and their `[links:…]` markers MUST describe one moment of the store, and a memory match dropped because its record is gone or out of date MUST be counted in the header's `stale:<n>` segment.

Evidence: src/store/context.rs `Engine::context_candidates_memory` · tests/memory.rs::hit_statuses_project_from_the_final_read_not_the_candidate_read, ::interrupted_forget_and_stale_documents_never_leak

#### Scenario: A linked file changes during the read
- **WHEN** a record's linked file is edited and re-indexed while a `context --include-memory` call is in progress
- **THEN** the record's line carries `[links:stale]`, never `[links:fresh]` beside the newer source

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
A forget report MUST contain only `id`, `outcome`, `removed_revision` (present only when the outcome is `deleted`), `memory_revision` (the store-wide revision counter) and `live_records` (the number of records left). It MUST NOT contain the record's text, author or provenance.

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
`foundry memory export` (CLI only) SHALL print live records as JSON Lines on standard output, one whole record per line, sorted by `id`. A page MUST stop at `--limit` rows (default 128) or 4 MiB, whichever comes first.

Evidence: src/memory.rs `Engine::memory_export` · tests/memory.rs::export_pages_concatenate_losslessly_across_restart, ::export_stops_at_the_4mib_byte_cut_and_resumes_losslessly

#### Scenario: Large records reach the byte limit first
- **WHEN** 128 records together exceed 4 MiB and export runs with a limit of 128
- **THEN** the first page holds fewer than 128 rows, is at most 4 MiB and carries a `next_after_id`
- **AND** following the cursor returns each of the 128 records exactly once

### Requirement: Export names a cursor only when records remain
When records remain after a page, export MUST name the last printed `id` as `next_after_id`; otherwise `next_after_id` is null. `--after-id` continues after the named id.

Evidence: src/memory.rs `Engine::memory_export` · tests/memory.rs::export_pages_concatenate_losslessly_across_restart

#### Scenario: Two pages
- **WHEN** three records `a`, `b`, `c` exist and export runs with `--limit 2`, then with `--after-id b --limit 2`
- **THEN** the first page has 2 rows and `next_after_id` `b`, and the second has 1 row and a null `next_after_id`
- **AND** the two pages joined equal a single unpaged export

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

### Requirement: Reads other than search do not depend on the search index
`get`, `export`, `archive_status` and `approve_archive` SHALL read the stored records directly and MUST keep working when the search index is damaged or missing.

Evidence: src/cli.rs `memory_run` (`Engine::open_authoritative`); src/memory/archive.rs `live_copy` · tests/memory.rs::broken_lexical_index_still_reads_and_exports_and_a_corrupt_row_is_named

#### Scenario: The search index is damaged
- **WHEN** the search index is corrupted and `memory get` and `memory export` run
- **THEN** both succeed and return the stored records
- **AND** `foundry search` fails with code `repair_required` until `foundry repair-index` runs

### Requirement: Memory search needs a healthy search index
While the search index is damaged or missing, `memory search` MUST fail with code `repair_required`, never return an empty result.

Evidence: src/store/lexical.rs `Engine::record_plan` (`require_search`) · no test found

#### Scenario: Memory search while the index is damaged
- **WHEN** the search index is corrupted and `memory search` runs
- **THEN** the command fails with code `repair_required`
- **AND** after `foundry repair-index` the same search succeeds

### Requirement: Writes commit even when the search index is damaged
A `put`, `update` or `forget` MUST commit to the store even when the search index cannot be updated; the index change is queued without changing the reply. `foundry repair-index` MUST apply the queued change; a refresh applies it only once the index is healthy.

Evidence: src/store/sources.rs `Engine::drain_memory_key`; src/store/indexing.rs `Engine::refresh_index_page` · tests/memory.rs::a_put_while_the_index_is_broken_queues_and_repair_makes_it_searchable

#### Scenario: A put during index damage
- **WHEN** a record is put while the search index is corrupted
- **THEN** the put succeeds and `get` returns the record at revision 1
- **AND** after `foundry repair-index`, `memory search` finds it

### Requirement: A damaged record is reported, never treated as absent
A stored record that cannot be decoded or names another `id` than its key is damaged. `get` and `forget` naming it, `export` reaching it, and `search` or `context` matching it SHALL fail with `corrupt_memory`. Source MUST stay readable.

Evidence: src/memory.rs `decode_row` · tests/memory.rs::broken_lexical_index_still_reads_and_exports_and_a_corrupt_row_is_named, ::m10_corrupt_memory_rows_fail_search_and_context_never_succeed, ::m11_multi_root_memory_propagates_corruption_and_keeps_coverage

#### Scenario: Get, forget and export meet a damaged record
- **WHEN** a stored record is not valid JSON and `get` or `forget` names it, or `export` reaches it
- **THEN** each command fails with code `corrupt_memory`, and the `get` error names the record's `id`

#### Scenario: Search and context meet a damaged record
- **WHEN** a stored record names a different `id` than its key and `memory search` or `context --include-memory` matches it
- **THEN** the command fails with code `corrupt_memory` and prints no result text

#### Scenario: The primary root holds a damaged matching record
- **WHEN** a server serves a primary root and reference roots, a matching memory record in the primary is damaged, and `context` is called with `include_memory: true`
- **THEN** the call fails with code `corrupt_memory`

#### Scenario: Source is still readable
- **WHEN** a damaged memory record exists and `foundry retrieve` is called with a valid source handle
- **THEN** the retrieve succeeds

### Requirement: A damaged stored link is reported, never treated as stale
A stored record whose saved source link is no longer a well-formed handle MUST fail with `corrupt_memory` naming the record. When the stored index entry of a linked file cannot be decoded, the read MUST fail with `corrupt_store` and MUST NOT report the link as `stale` or `missing`.

Evidence: src/memory.rs `evaluate_link` · no test found

#### Scenario: A stored link is malformed
- **WHEN** a stored record's `source_links` holds text that is not a source handle and `memory get` names the record
- **THEN** the command fails with code `corrupt_memory` naming the record's `id`

### Requirement: Indexing and repair never change records
Re-indexing source, deleting source files and rebuilding the search index SHALL leave every memory record byte-for-byte unchanged, and a rebuild MUST make the records searchable again.

Evidence: src/store/lifecycle.rs `Engine::repair_index` (re-queues every live record) · tests/memory.rs::reindex_and_full_repair_preserve_records_and_restore_their_documents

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

### Requirement: Status counts all waiting index work
`foundry status` `pending_count` SHALL count waiting source and memory work together.

Evidence: src/store.rs `Engine::status` · tests/memory.rs::pending_and_drain_counts_stay_per_namespace

#### Scenario: One source and one record are waiting
- **WHEN** one source file and one memory record are both waiting for their index update and `foundry status` runs
- **THEN** `pending_count` is 2

### Requirement: A committed write over MCP always returns its report
Every MCP tool call runs under a deadline (see mcp-server). Once the `memory` tool has committed a `put`, `update`, `forget` or `approve_archive`, it MUST return that report, never `deadline_exceeded` or `cancelled`. `get`, `archive_status` and `search` keep the deadline.

Evidence: src/mcp/tools.rs `FoundryMcp::memory_op`; src/mcp.rs `run_op` (`check_after`) · no test found

#### Scenario: The deadline passes during a put
- **WHEN** an MCP `memory` call with `op` `put` commits after its deadline has passed
- **THEN** the reply is the `{id, revision, outcome}` report, and a following `get` returns the record

### Requirement: Records live only in the primary root's store
When the MCP server serves several roots (one writable primary plus read-only roots admitted with `--reference`), the `memory` tool SHALL act on the primary's store only, and a reference root's `workspace_id` MUST be refused with `wrong_workspace`. Memory in multi-root context is specified in multi-root-context.

Evidence: src/mcp/tools.rs `FoundryMcp::memory_op`; src/memory.rs `check_workspace` · no test found

#### Scenario: A reference root's workspace on the memory tool
- **WHEN** a server with a reference root receives a `memory` call with `op` `get` and the reference root's `workspace_id`
- **THEN** the call fails with code `wrong_workspace`

### Requirement: Memory is never exported for training
`foundry export-training` MUST NOT include any memory record, whatever the record's text or provenance says about permission. Consent to store and retrieve a note is not consent to train on it.

Evidence: src/learning/feedback.rs `Engine::training_examples` (reads only the feedback table) · tests/memory.rs::memory_is_never_exported_for_training_whatever_its_provenance_says

#### Scenario: A record that claims training permission
- **WHEN** a feedback row with `allow_training: true` and a memory record whose provenance says `allow_training=true` both exist and `foundry export-training` runs
- **THEN** the output holds the feedback row only and none of the memory record's text or id

### Requirement: Archive status shows whether the current revision is approved
Archiving a record into a task notebook (specified in task-notebook) needs a reviewer's approval of its current revision. `archive_status` SHALL report a live record's revision, a `status` of `approved` or `approval_required` for that revision, and any recorded approval, and MUST fail with `not_found` when no live record has that `id`.

Evidence: src/memory/archive.rs `Engine::memory_archive_status`, `live_copy` · tests/memory.rs::archives_require_the_reviewers_approval_of_the_live_revision

#### Scenario: A new record
- **WHEN** `memory archive-status` names a record that has just been created
- **THEN** the reply has `status` `approval_required`

#### Scenario: An approved record
- **WHEN** `memory archive-status` names a record whose current revision has been approved
- **THEN** the reply has `status` `approved`

#### Scenario: Status of a record that does not exist
- **WHEN** `memory archive-status` names an `id` that was never created
- **THEN** the command fails with code `not_found`

### Requirement: Approval names one exact revision
`approve_archive` SHALL record an approval from `id`, `workspace_id`, `expected_revision`, `author` (the reviewer) and `provenance` (the source of the reviewer's consent). It MUST fail with `not_found` when no live record has that `id`, and with `conflict` unless `expected_revision` is current. It counts only for that revision.

Evidence: src/memory/archive.rs `Engine::memory_approve_archive`, `live_copy` · tests/memory.rs::archives_require_the_reviewers_approval_of_the_live_revision

#### Scenario: The reviewer approves the current revision
- **WHEN** `memory approve-archive` names the record's current revision with a reviewer and a consent source
- **THEN** `archive-status` reports `approved`, and still does after the identical `put` is sent again

#### Scenario: The record is edited after approval
- **WHEN** an approved record is updated
- **THEN** `archive-status` reports `approval_required` and still shows the earlier approval with its earlier revision
- **AND** approving the earlier revision fails with code `conflict`

#### Scenario: Approving a record that does not exist
- **WHEN** `memory approve-archive` names an `id` that was never created or has been forgotten
- **THEN** the command fails with code `not_found`

### Requirement: Approval fields are bounded
`approve_archive` MUST refuse with `invalid_argument`, recording nothing, an `author` that is blank or over 256 bytes, a `provenance` that is blank or over 1024 bytes, a missing `expected_revision`, or an extra field.

Evidence: src/memory/archive.rs `Engine::memory_approve_archive`; src/memory.rs `parse_request` · no test found

#### Scenario: A blank or over-long reviewer
- **WHEN** `memory approve-archive` carries a blank `author`, an `author` longer than 256 bytes, or a `provenance` longer than 1024 bytes
- **THEN** the command fails with code `invalid_argument` and `archive-status` still reports `approval_required`

### Requirement: A later approval must come from the same reviewer
When a record already has an approval, `approve_archive` MUST fail with code `conflict` if the request names a different reviewer, including after the record was updated. Approving a revision the same reviewer already approved returns the existing status and writes nothing.

Evidence: src/memory/archive.rs `Engine::memory_approve_archive` · tests/memory.rs::archives_require_the_reviewers_approval_of_the_live_revision (repeat approval: no test found)

#### Scenario: A different person approves the new revision
- **WHEN** a record approved by one reviewer is updated and `approve-archive` names the new revision with another reviewer's name
- **THEN** the command fails with code `conflict` and `get` returns the updated record unchanged

#### Scenario: The same reviewer approves the new revision
- **WHEN** the original reviewer approves the updated record's current revision
- **THEN** the command succeeds and the record can be archived at that revision

### Requirement: A damaged approval is reported, never treated as approval
When a stored approval cannot be decoded, names a different record or workspace, names a revision of 0 or later than the record's current revision, or holds a blank or over-long reviewer or consent source, `archive_status`, `approve_archive` and the `task_context` command `archive_copy` MUST fail with code `corrupt_store`. A damaged approval MUST NOT count as approval.

Evidence: src/memory/archive.rs `approval_for` · no test found

#### Scenario: Archive status meets a damaged approval
- **WHEN** the stored approval for a record is not valid and `memory archive-status` names that record
- **THEN** the command fails with code `corrupt_store` and reports no status

### Requirement: Removing a record discards its approval
Removing a record by `forget`, by archiving it into a notebook, or by forgetting the notebook it was promoted from MUST discard its approval in the same save, so a record later created under the same `id` starts as `approval_required`.

Evidence: src/memory.rs `remove_live_copy`, `write_revision`; src/memory/archive.rs `clear_approval` · tests/memory.rs::archives_require_the_reviewers_approval_of_the_live_revision (removal by `forget` or notebook forget: no test found)

#### Scenario: The id is used again after archiving
- **WHEN** an approved record is archived into a notebook and a record is then put again under the same `id`
- **THEN** `archive-status` reports `approval_required`

### Requirement: Records written by a notebook behave like any other record
A record created by the `task_context` command `promote`, or removed by archiving or by forgetting its notebook, MUST obey this spec's field limits, link verification, revision counter, search validation and approval discard. Those commands are specified in task-notebook.

Evidence: src/task_context.rs `Engine::task_mutate` · tests/task_context.rs::promotion_is_explicit_indexed_and_forget_removes_derived_retrieval, ::promotion_rejects_non_decisions_oversize_and_stale_sources_atomically

#### Scenario: A promoted decision is an ordinary record
- **WHEN** a notebook decision is promoted under a new memory `id`
- **THEN** `memory get` returns a record whose text is the decision's text
- **AND** a memory search finds it by a word from that text

#### Scenario: A promotion over the memory text limit
- **WHEN** `promote` names a decision longer than the memory text limit
- **THEN** the command fails and `memory get` for the requested `id` fails with `not_found`
