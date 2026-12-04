# cited-retrieval Specification

## Purpose
Cited retrieval lets a caller find and read indexed source and always know exactly where each piece came from. `search` lists where a query matches, `context` returns the most useful pieces of source for a question inside a token budget, and `retrieve` reads exact bytes back by handle. Every piece carries a handle that names the file, the byte range and the file version; every response states its budget and what it left out; and a handle whose file has changed is refused instead of being answered with different text. History and rationale: [001](../../../specs/001-source-state-recovery/spec.md), [shared context contract v2](../../../specs/001-source-state-recovery/contracts/context-v2.md), [003](../../../specs/003-agent-retrieval-context/spec.md), [005](../../../specs/005-graph-evidence-lifecycle/spec.md).

## Requirements

### Requirement: Three read operations share one text format
The system SHALL offer `search`, `context` and `retrieve` on the `foundry` command line and as MCP tools of the same names. A success SHALL be the same plain text at both: standard output, or the single text block of the MCP result, with no structured content beside it.

Evidence: src/response.rs `pack_context`; src/mcp/tools.rs `deliver_inner` · tests/mcp.rs::lexical_behavior_defaults_on_with_an_explicit_cli_and_mcp_opt_out

#### Scenario: The command line and MCP give the same answer
- **WHEN** the same query and token budget are sent to `foundry context` and to the MCP `context` tool on the same store
- **THEN** the two response texts are identical

#### Scenario: An MCP success is one text block
- **WHEN** an MCP client calls `search`, `context` or `retrieve` and the call succeeds
- **THEN** the result is not marked as an error, holds exactly one text block and has no structured content

### Requirement: Out-of-range inputs are refused
The system MUST refuse with `invalid_argument` a query that is blank or longer than 4096 bytes, a token budget outside 1 to 32768 and a search `limit` outside 1 to 64.

Evidence: src/store.rs `check_search`, `check_token_budget` · tests/cli.rs::cli_exit_codes_and_bounded_errors

#### Scenario: A blank query is refused
- **WHEN** a caller runs `foundry search "   "`
- **THEN** the command exits with status 2 and the error code is `invalid_argument`

#### Scenario: A budget outside the range is refused
- **WHEN** a caller runs `foundry context QUERY --tokens 0` or `--tokens 32769`
- **THEN** the command exits with status 2 and the error code is `invalid_argument`

#### Scenario: A limit of zero is refused
- **WHEN** a caller runs `foundry search QUERY --limit 0`
- **THEN** the command exits with status 2 and the error code is `invalid_argument`

### Requirement: Default budgets apply when none is named
When the caller names no token budget, `search` SHALL use 1024 tokens and `context` and `retrieve` SHALL use 2048 tokens. When no `limit` is named, `search` SHALL return at most 10 hits.

Evidence: src/cli.rs `Command`; src/mcp/tools.rs `search`, `context` · tests/mcp.rs::search_omits_hits_past_its_budget_instead_of_refusing, tests/mcp.rs::instruction_like_source_text_is_quoted_data; for the default limit no test found

#### Scenario: A context call without a budget
- **WHEN** an MCP client calls `context` with only a query
- **THEN** the header reports `budget:2048`

#### Scenario: A search call without a budget
- **WHEN** an MCP client calls `search` without `tokens`
- **THEN** the response fits 1024 tokens

### Requirement: MCP arguments are checked before the request waits for the engine
The MCP tools MUST refuse unknown fields, wrong types and a null in place of an omitted optional field with `invalid_argument`, and SHALL make these checks before the request waits for the engine.

Evidence: src/mcp/tools.rs `search`, `context`, `retrieve` · tests/mcp.rs::every_tool_refuses_bad_arguments_with_invalid_argument_and_no_mutation, tests/mcp.rs::validation_precedes_dispatch_while_the_engine_is_busy

#### Scenario: An unknown field
- **WHEN** an MCP client calls `search` with a field the tool does not define
- **THEN** the error code is `invalid_argument`

#### Scenario: A malformed call while the engine is busy
- **WHEN** an MCP client calls `search` with `limit: 0` while an `index` call is still running
- **THEN** the error code is `invalid_argument`, not `busy`

### Requirement: A store without a bound workspace refuses queries
The system MUST refuse `search`, `context` and `retrieve` with `workspace_unbound` when the store is not bound to a workspace root.

Evidence: src/store.rs `Engine::require_workspace_id` · tests/core.rs::unbound_store_names_workspace_unbound_for_queries

#### Scenario: Search on an unbound store
- **WHEN** a caller searches a store that has no bound workspace
- **THEN** the error code is `workspace_unbound`

### Requirement: Query text never opens another path
The system SHALL treat everything in a query as search text. A file path or another repository named in a query MUST NOT cause any file outside the indexed workspace to be read, indexed or admitted.

Evidence: src/store/lexical.rs `Engine::search_candidates_selected` · tests/cli.rs::cli_query_text_naming_foreign_paths_reads_nothing

#### Scenario: A query names a file in another workspace
- **WHEN** a caller searches for a word that exists only in another workspace and puts that file's absolute path in the query
- **THEN** the response has no hits and `status` still reports the same number of sources

### Requirement: Every response opens with a header line
The first line of every success SHALL be a header whose parts are joined by ` · `: the operation (`foundry search`, `foundry context` or `foundry retrieve`), then `r<n>`, the source revision that was read (a count of indexed file changes), then `budget:<n>`, the token budget in force.

Evidence: src/response.rs `header_prefix` · tests/cli.rs::cli_stdout_budget_matrix_counts_actual_stdout_and_hints_succeed

#### Scenario: A retrieve header
- **WHEN** a caller runs `foundry retrieve --handle H --tokens 256` and it succeeds
- **THEN** the first line starts with `foundry retrieve` and contains `budget:256`

### Requirement: The header reports unfinished indexing
The header SHALL add `scan:<state>` after the revision only when the last scan of the workspace is not complete, and `pending:<n>` only when files are waiting to be indexed.

Evidence: src/response.rs `header_prefix` · tests/memory.rs::pending_and_drain_counts_stay_per_namespace, tests/memory.rs::m8_source_readers_count_only_source_pending; for the `scan:` part no test found

#### Scenario: A file is waiting to be indexed
- **WHEN** one file has changed in the store and has not yet reached the search index, and a caller searches
- **THEN** the header contains `pending:1`

#### Scenario: No source file is waiting
- **WHEN** no source file is waiting to be indexed and a caller searches
- **THEN** the header has no `pending:` part

### Requirement: Search and context headers count what was shown and left out
`search` and `context` headers SHALL add `shown:<k>`, the number of items in the response, and, each only when not zero, `omitted:<n>`, `capped:<n>` and `stale:<n>`, and `candidates:full` when a candidate window filled. A response with nothing to show SHALL be the header alone.

Evidence: src/response.rs `HeaderV2::line` · tests/response.rs::v2_context_packs_in_order_with_exact_counts_and_quoted_bodies, tests/core.rs::context_packs_source_first_budgets_and_metadata

#### Scenario: A context header reports what was left out
- **WHEN** a caller runs `foundry context QUERY --tokens 256` and more source matched than fits
- **THEN** the header contains `budget:256`, `shown:<k>` and `omitted:<n>` with n greater than zero

#### Scenario: A search with no hits
- **WHEN** a caller searches for a word that no indexed file contains
- **THEN** the response is the header line alone

### Requirement: The token count is exact
The system SHALL count the complete response text with the `o200k_base` tokenizer, add nothing to the text after counting, and never return a success that exceeds its token budget.

Evidence: src/response.rs `count_tokens`, `BudgetedText::try_accept` · tests/cli.rs::cli_stdout_budget_matrix_counts_actual_stdout_and_hints_succeed, tests/mcp.rs::context_delivery_is_exactly_budgeted_without_a_delivery_id

#### Scenario: A response stays inside its budget
- **WHEN** a caller runs `search`, `context` or `retrieve` with `--tokens N` and the call succeeds
- **THEN** standard output counts to at most N `o200k_base` tokens

### Requirement: The response size is capped at 256 KiB as emitted
No success SHALL exceed 256 KiB as emitted: standard output for the command line, and for MCP the serialized tool result, in which tabs, quotes and similar characters take more bytes than in the text.

Evidence: src/response.rs `BYTE_CAP`, `BudgetedText::try_accept` · tests/mcp.rs::the_mcp_byte_cap_measures_the_escaped_result_not_the_text, tests/response.rs::the_byte_cap_applies_to_what_the_boundary_emits_not_to_the_text

#### Scenario: The MCP cap measures the serialized result
- **WHEN** an MCP client retrieves a tab-heavy file whose text fits the token budget but whose serialized result would exceed 256 KiB
- **THEN** the result holds a shorter prefix and a `next:` line that continues exactly where the prefix ended

### Requirement: The header names the limit that set the budget
On the MCP server the budget in force SHALL be the smallest of the requested tokens, the configured `max_context_tokens` ceiling and the tokens left in the session allowance. The header SHALL mark it `(ceiling)` or `(session)` when one of those set it; a tie names the request.

Evidence: src/mcp.rs `reserve_effective`; src/response.rs `header_prefix` · tests/mcp.rs::every_delivery_names_the_boundary_that_limited_its_budget

#### Scenario: The configured ceiling cuts a request
- **WHEN** a server started with a ceiling of 1024 tokens receives a `context` call asking for 2000 tokens
- **THEN** the response fits 1024 tokens and its header reports the ceiling as the limit

#### Scenario: A request equal to the ceiling
- **WHEN** the same server receives a call asking for exactly 1024 tokens
- **THEN** the header reports a budget of 1024 with the request as the limit

#### Scenario: The command line uses the request
- **WHEN** a caller runs `foundry search QUERY --tokens 600`
- **THEN** the header contains `budget:600` with no suffix

### Requirement: A budget too small for any answer is refused with one that works
When not even the smallest response fits the budget, the system MUST refuse with `budget_too_small`, return no partial text and name a minimum number of tokens that succeeds on an immediate retry.

Evidence: src/response.rs `too_small` · tests/response.rs::budget_too_small_hint_is_sufficient_at_both_boundaries, tests/cli.rs::cli_exit_codes_and_bounded_errors

#### Scenario: One token is not enough
- **WHEN** a caller runs `foundry context QUERY --tokens 1`
- **THEN** the command exits with status 1, standard output is empty and the error code is `budget_too_small`

#### Scenario: The named minimum succeeds
- **WHEN** an MCP client retries a `budget_too_small` call with the minimum the refusal named
- **THEN** the retry succeeds

### Requirement: An exhausted session allowance is named as such
On the MCP server a read that cannot fit because the session allowance is the limit MUST be refused with `budget_exhausted`, naming the session allowance and a sufficient minimum.

Evidence: src/mcp/tools.rs `deliver_inner` · tests/mcp.rs::an_exhausted_session_allowance_is_refused_by_name_and_never_charged, tests/mcp.rs::a_zero_allowance_refusal_names_the_session_bound_and_a_sufficient_minimum

#### Scenario: Nothing is left in the session
- **WHEN** an MCP client calls `context` after earlier responses used the whole session allowance
- **THEN** the error code is `budget_exhausted` and the message names the session allowance

### Requirement: Errors are small, named and never carry source
A refused read SHALL report a JSON object with `code`, `message` and `retryable` of at most 1024 bytes as emitted, and source text MUST NOT appear in it.

Evidence: src/error.rs `FoundryError::bounded_rendered` · tests/response.rs::error_cap_applies_to_the_final_rendering_and_always_terminates, tests/cli.rs::cli_long_diagnostics_return_a_bounded_error_instead_of_hanging

#### Scenario: A refusal with a very long diagnostic
- **WHEN** a read is refused and the diagnostic text would be longer than 1024 bytes
- **THEN** the emitted error is at most 1024 bytes and still names its `code`

### Requirement: Command-line failures use fixed exit statuses
The command line SHALL write the error to standard error and exit with 2 for an invalid argument, an unsupported mode or an invalid range, 3 when another process owns the store, 130 when cancelled and 1 for any other failure.

Evidence: src/error.rs `FoundryError::exit_code` · tests/cli.rs::cli_exit_codes_and_bounded_errors, tests/cli.rs::cli_store_busy_exits_three_for_competing_owner

#### Scenario: An unknown view
- **WHEN** a caller runs `foundry retrieve --handle H --view skeleton`
- **THEN** the command exits with status 2 and standard error holds a JSON error with code `invalid_argument`

#### Scenario: Another process owns the store
- **WHEN** a caller runs a `foundry` command against a store that another process holds
- **THEN** the command exits with status 3 and the error code is `store_busy`

### Requirement: The command line reports the delivered token count on standard error
After a successful `search`, `context` or `retrieve` the command line SHALL write one JSON line to standard error holding `stdout_tokens`, the exact token count of standard output, and `tokenizer`.

Evidence: src/cli.rs `run` · tests/task_retrieval.rs::cli_task_context_matches_library_pack_and_keeps_the_original_observation_recoverable; for `search` and `retrieve` no test found

#### Scenario: The reported count matches standard output
- **WHEN** a caller runs `foundry context` and it succeeds
- **THEN** the `stdout_tokens` value on standard error equals the `o200k_base` count of standard output

### Requirement: Source text stays quoted inside fences
Multi-line source SHALL appear only inside a fenced block whose fence is longer than any run of backticks that starts a line of the body, so file text that looks like an instruction, a header line or a fence MUST stay quoted data under its citation.

Evidence: src/response.rs `fenced` · tests/mcp.rs::instruction_like_source_text_is_quoted_data

#### Scenario: A file contains a forged header and a fence
- **WHEN** an indexed file contains an instruction-like comment, a line shaped like a response header and a line of three backticks, and a `context` call returns it
- **THEN** all of that text is inside one fenced body and the response's own header is the real one

### Requirement: Labels and excerpts are single lines
Labels and excerpts SHALL be written on one line, with every ASCII control character except tab replaced by `?`.

Evidence: src/response.rs `single_line` · tests/response.rs::v2_search_locators_pick_the_best_line_with_bounded_single_line_excerpts

#### Scenario: A matching line holds a control character
- **WHEN** a search hit's best line contains a bell character
- **THEN** the excerpt shows `?` in its place

### Requirement: Source is cited by handle
Every search hit and every source item SHALL carry a handle, the string `<path>#<start>-<end>@<sha32>.<ws16>`: the workspace-relative path, the byte range (end exclusive), the first 32 hexadecimal digits of the indexed file version's SHA-256 and the first 16 of the workspace identity.

Evidence: src/store.rs `SourceHandle::to_v2` · tests/core.rs::v2_handle_parse_and_format_round_trip_with_stage_one_refusals

#### Scenario: A search hit names its file and range
- **WHEN** a caller searches and gets a hit in `mod.rs`
- **THEN** the hit line starts with a handle whose path is `mod.rs`, followed by `#`, a byte range, `@`, 32 hexadecimal digits, `.` and 16 hexadecimal digits

### Requirement: A handle reads back the bytes it cites
A handle taken from a response SHALL read back the same bytes through `retrieve`, for any indexed path, including one that contains `#`, `@`, spaces or quotes.

Evidence: src/store.rs `HandleRef::parse` · tests/cli.rs::cli_four_thousand_ninety_six_byte_escaped_path_round_trips_through_retrieve, tests/mcp.rs::a_maximum_length_special_path_round_trips_through_mcp_search_and_retrieve

#### Scenario: A search handle reads back its hit
- **WHEN** a caller passes the handle of a search hit to `retrieve`
- **THEN** the returned body is exactly the bytes of that hit

#### Scenario: A path full of special characters
- **WHEN** a file whose 4096-byte path contains quotes, backslashes and `#` is indexed, found by `search` and its handle is passed to `retrieve`
- **THEN** the file's bytes are returned

### Requirement: A malformed handle is refused before anything is read
The system MUST refuse with `invalid_argument`, before reading anything, a handle that is longer than 4200 bytes or does not match the handle format; a JSON object in its place SHALL be refused with a message stating the format.

Evidence: src/store.rs `HandleRef::parse` · tests/core.rs::v2_handle_parse_and_format_round_trip_with_stage_one_refusals, tests/mcp.rs::a_malformed_retrieve_handle_is_refused_before_engine_admission_even_while_busy

#### Scenario: Uppercase digits in the handle
- **WHEN** a caller retrieves a handle whose `sha32` part is written in uppercase
- **THEN** the error code is `invalid_argument`

#### Scenario: A badly written range
- **WHEN** a caller retrieves a handle whose offset has a leading zero or whose end is before its start
- **THEN** the error code is `invalid_argument`

#### Scenario: A path that leaves the workspace
- **WHEN** a caller retrieves a handle whose path is absolute or contains `..`
- **THEN** the error code is `invalid_argument`

#### Scenario: An old JSON handle while the engine is busy
- **WHEN** an MCP client passes a JSON object as `handle` while another request is running
- **THEN** the error code is `invalid_argument` and the message states the format `path#start-end@sha32.ws16`

### Requirement: Search lists one locator line per hit
After the header `search` SHALL print one line per hit, `<handle> L<line> <label>: <excerpt>`. The handle covers the hit's delivery unit: the smallest named piece of the file holding the match (a function, a type, a Markdown section), or a block of loose lines. The label is the unit's kind and name.

Evidence: src/response.rs `pack_search`, `locator` · tests/core.rs::search_text_carries_v2_handles_and_locators

#### Scenario: A hit on a function definition
- **WHEN** a caller searches for `parse_record` and a file defines `fn parse_record() {}` on its first line
- **THEN** the hit line carries the file's handle, `L1`, the label `fn parse_record` and the excerpt `fn parse_record() {}`

### Requirement: A hit points at its best line with a short excerpt
`L<line>` SHALL be the unit's best line: for an exact definition its own first line, never a documentation line above it, otherwise the line with the most distinct query words, earliest on a tie. The excerpt SHALL be that line without leading whitespace, cut on a character boundary to at most 160 bytes, plus `…` when cut.

Evidence: src/response.rs `excerpt`; src/store.rs `best_line_index` · tests/response.rs::v2_search_locators_pick_the_best_line_with_bounded_single_line_excerpts

#### Scenario: A long matching line
- **WHEN** the best line of a hit is longer than 160 bytes
- **THEN** its excerpt is the first 160 bytes after leading whitespace followed by `…`

#### Scenario: Two lines match equally
- **WHEN** two lines of a hit hold the same number of query words
- **THEN** the hit points at the earlier line

#### Scenario: A documented definition
- **WHEN** a caller searches for the name of a function that has a documentation comment above it
- **THEN** the hit's line is the function's own declaration line

### Requirement: Exact definitions rank before other matches
`search`, and `context` which uses the same ranking, SHALL list definitions whose name equals an identifier in the query before all other matches, and then text matches by score.

Evidence: src/store/lexical.rs `Engine::collect_two_tier` · tests/core.rs::search_candidates_rank_the_exact_definition_first, tests/economics.rs::identifier_definitions_are_search_hit1_and_retrieve_whole_units

#### Scenario: A definition outranks its call sites
- **WHEN** a caller searches for a function name that is defined once and called in several other places
- **THEN** the first hit is the definition, labelled with its kind and name

### Requirement: Identifiers are found by their parts
A name SHALL also be found by its parts: each word of a camelCase or snake_case identifier matches on its own.

Evidence: src/store/lexical.rs `Engine::collect_two_tier` · tests/core.rs::camel_and_snake_identifiers_are_found_by_their_subtokens

#### Scenario: Two spellings of one name
- **WHEN** a caller searches for `parse record` and the workspace has both `parseRecord` and `parse_record`
- **THEN** both are among the hits

### Requirement: A rare name outranks a common word
When a query has no anchor (a name treated as an identifier, defined below), identifiers with fewer definitions SHALL be ranked first, so a common English word in the query does not push out the intended name.

Evidence: src/store/lexical.rs `Engine::collect_two_tier` · tests/core.rs::tier_one_puts_the_marked_or_most_specific_run_before_a_common_word, tests/core.rs::tier_one_breaks_count_ties_by_run_text_and_counts_within_the_path_filter

#### Scenario: A query with a common word and a rare name
- **WHEN** a query holds a word that more than 64 functions are named after and a name defined once
- **THEN** the definition of the rare name is the first hit

### Requirement: Search examines bounded windows and says when one filled
The system SHALL consider at most 64 exact definitions and 256 text matches for one query and, without an anchor, only the query's first 32 distinct identifiers. It SHALL add `candidates:full` to the header when a window filled with candidates left over.

Evidence: src/store/lexical.rs `Engine::collect_two_tier` · tests/core.rs::tier_one_bounds_its_runs_and_fills_only_with_definitions_left_over, tests/core.rs::a_window_over_64_definitions_finds_the_intended_one

#### Scenario: A name with more definitions than the window holds
- **WHEN** a caller asks for context on a name that has more than 64 definitions
- **THEN** the header includes `candidates:full`

#### Scenario: Exactly as many definitions as the window holds
- **WHEN** a query's identifiers have 64 definitions in all
- **THEN** the header has no `candidates:full` part

### Requirement: A full window is cut the same way whatever the indexing order
Which candidates survive a full window MUST NOT depend on the order in which files were indexed.

Evidence: src/store/lexical.rs `Engine::collect_two_tier` · tests/core.rs::more_than_256_equal_score_ties_select_identical_handles_across_shuffled_builds, tests/core.rs::tier_one_keeps_the_64_definitions_with_the_smallest_key_hash

#### Scenario: Indexing order does not change the selection
- **WHEN** the same files are indexed in a different order and the same search is run on a query with more than 256 equally scored matches
- **THEN** the same handles are returned

### Requirement: At most four hits per file
`search` and unanchored `context` SHALL keep at most four hits from one file. Every hit skipped for this reason SHALL be counted in the header as `capped:<n>`, whatever the `limit`.

Evidence: src/store.rs `PER_FILE_CAP`; src/store/lexical.rs `Engine::search_candidates_selected` · tests/core.rs::the_per_file_cap_counts_every_skip_before_the_limit_cut_in_search_and_context

#### Scenario: Six matches in one file
- **WHEN** a caller searches for a word that matches six functions in one file and one function in another
- **THEN** four hits from the first file and one from the second are listed and the header includes `capped:2`

### Requirement: The path filter restricts search to one file or directory
`search` SHALL accept `--path` (MCP `path`) and return only hits in that file or below that directory. One leading `./` and one trailing `/` SHALL be ignored; a value that is otherwise not a valid workspace-relative path MUST be refused with `invalid_argument`.

Evidence: src/store.rs `path_filter` · tests/cli.rs::cli_search_path_restricts_both_tiers_to_a_normalized_subtree, tests/mcp.rs::search_path_restricts_both_tiers_to_a_normalized_subtree

#### Scenario: Search inside a directory
- **WHEN** a caller searches with `--path ./src/` for a word that also appears outside `src`
- **THEN** every hit's handle path starts with `src/`

#### Scenario: A path that leaves the workspace
- **WHEN** a caller searches with `--path ../other`
- **THEN** the error code is `invalid_argument`

### Requirement: Hits that do not fit are omitted and counted, not refused
When some search hits fit the budget and others do not, `search` SHALL return those that fit, in rank order, and count the rest in `omitted:<n>`.

Evidence: src/response.rs `pack` · tests/mcp.rs::search_omits_hits_past_its_budget_instead_of_refusing

#### Scenario: Sixty-four long hits at the default budget
- **WHEN** an MCP client searches with `limit: 64` and the hit lines together exceed the default budget
- **THEN** the call succeeds with some hits listed and the header's `omitted` count equals 64 minus the hits listed

### Requirement: Context returns cited source items
`context` SHALL return source items: an item line `<handle> L<a>-<b> <label>` naming the first and last line the handle's range touches, then a fenced block tagged with the file's language that, for an item shown in full, holds exactly the bytes of that range.

Evidence: src/response.rs `item_text` · tests/response.rs::v2_context_packs_in_order_with_exact_counts_and_quoted_bodies, tests/response.rs::context_items_cite_touched_lines_and_the_header_names_requested_doors

#### Scenario: A small function is returned in full
- **WHEN** a caller asks for context with a query matching a short function and a budget that fits it
- **THEN** the response holds an item line with the function's handle, its line range and its label, and a fenced body equal to the function's source bytes

### Requirement: Unanchored context draws units first and then file outlines
For a query without an anchor the candidates SHALL be, in order, up to 32 delivery units from the search ranking, then outlines of up to three of the files they come from, skipping a file that one unit already covers.

Evidence: src/store/context.rs `Engine::context_candidates_with` · tests/core.rs::context_adds_at_most_three_file_outlines_for_the_first_distinct_files, tests/core.rs::a_query_without_anchors_keeps_todays_packing

#### Scenario: File outlines follow the units
- **WHEN** a context query matches two functions in each of five files
- **THEN** outlines of the first three files follow the ten function items

#### Scenario: A file that is one function
- **WHEN** a context query matches a function that makes up its whole file
- **THEN** the response has no outline item for that file

### Requirement: A large item shrinks to a shorter form instead of being cut
For each candidate in order `context` SHALL include the first form whose complete response fits the budget and the size cap: the full text, then the signature form tagged `[signature]`. A candidate that fits in no form SHALL be left out and counted in `omitted:<n>`.

Evidence: src/response.rs `pack` · tests/core.rs::a_unit_larger_than_the_budget_is_delivered_in_its_signature_form, tests/core.rs::context_packs_source_first_budgets_and_metadata

#### Scenario: A 200-line function at a small budget
- **WHEN** a caller asks for context on a function of about 200 lines with `--tokens 256`
- **THEN** the item is tagged `[signature]` and its body is the declaration line, a `⋯ 2-202` marker and the closing line

#### Scenario: The same function with room
- **WHEN** the same query is run with `--tokens 32768`
- **THEN** the item carries no tag and its body is the whole function

### Requirement: Shortened forms mark what they hide and never reword
A shortened form MUST NOT reword source: every shown line is verbatim, and each hidden run of lines is replaced by one marker line `⋯ <first>-<last>` whose lines `retrieve` with `lines` returns from the same handle.

Evidence: src/store/context.rs `render_signature` · tests/core.rs::a_python_unit_signature_form_markers_retrieve_through_its_clipped_handle

#### Scenario: Reading the lines a marker hides
- **WHEN** a context item shows `⋯ 2-202` and the caller retrieves the item's handle with `--lines 2-202`
- **THEN** the body is exactly the hidden lines of that function

### Requirement: One response never repeats the same source bytes
Within one `context` response the system SHALL NOT include a source item whose bytes are wholly covered by a body already included from the same file version. A signature, an outline or an address line does not count as covering a body.

Evidence: src/response.rs `pack`, `source_covers`, `form_source` · tests/response.rs::context_charges_exact_chosen_source_ranges_once_and_keeps_disjoint_evidence

#### Scenario: Two candidates cover the same lines
- **WHEN** two candidates of one context response name the same byte range of the same file
- **THEN** the range appears once in the response

### Requirement: Context accepts three strategies and refuses others
`context` SHALL accept a strategy of `auto` (the default), `search` or `graph`. Any other value MUST be refused: by the command line with `unsupported_mode`, by the MCP tool with `invalid_argument`.

Evidence: src/cli.rs `parse_strategy`; src/mcp/tools.rs `context` · tests/cli.rs::cli_exit_codes_and_bounded_errors, tests/mcp.rs::every_tool_refuses_bad_arguments_with_invalid_argument_and_no_mutation

#### Scenario: An unknown strategy on the command line
- **WHEN** a caller runs `foundry context QUERY --strategy verify_current`
- **THEN** the command exits with status 2 and the error code is `unsupported_mode`

### Requirement: The strategy decides whether usage sites are requested
A door is a place where a named definition is used. `graph` SHALL always request doors and `search` never. `auto` SHALL request them only when the query contains a usage word, such as `callers`, `uses`, `references` or `impact`, as a whole word in any letter case.

Evidence: src/response.rs `strategy_for_query`, `DOOR_WORDS` · tests/core.rs::auto_strategy_uses_whole_keywords_not_substrings

#### Scenario: A usage word requests doors
- **WHEN** a caller asks for context, with no strategy, using a query that contains one of callers, caller, calls, called, invokes, invoked, invokers, uses, used, usage, usages, references, reference, referenced, dependents, depends, dependency, dependencies, impact, affects, break or breaks
- **THEN** the header includes a `doors:` part

#### Scenario: A lookalike word does not
- **WHEN** a caller asks for context with the query `find preferences` or `find calls_tracker`
- **THEN** the header has no `doors:` part

#### Scenario: The search strategy never requests doors
- **WHEN** a caller asks for context with `--strategy search` and a query that contains `callers`
- **THEN** the header has no `doors:` part

### Requirement: Names that look like identifiers are anchors
An anchor is a name in a query that is treated as an identifier: a name in backticks; a word containing `_`, `$` or a lowercase letter followed by an uppercase one; the last name of a `::` or `->` chain; or a capitalized word after the first that has a definition spelled exactly so. A query SHALL have at most four.

Evidence: src/store.rs `QueryAnchors::parse` · tests/core.rs::anchors_split_names_from_qualifiers_and_skip_paths_and_words

#### Scenario: A snake_case word
- **WHEN** a context query contains `sleep_ms` and a function of that name is defined
- **THEN** the header ends with `anchored`

#### Scenario: A capitalized word with a definition
- **WHEN** a context query is `where is the Engine struct` and a type named `Engine` is defined
- **THEN** the header ends with `anchored`

### Requirement: Paths and plain words are not anchors
Unless written in backticks, a word that looks like a file path, an all-capital word such as `MCP`, a single letter and letters followed by digits such as `v2` MUST NOT be anchors.

Evidence: src/store.rs `QueryAnchors::parse` · tests/core.rs::anchors_split_names_from_qualifiers_and_skip_paths_and_words

#### Scenario: Plain words only
- **WHEN** a caller asks for context with a query of plain lowercase words
- **THEN** the header has no `anchored` part

#### Scenario: A file path in the query
- **WHEN** a context query names `src/tools/index.ts` and no other identifier
- **THEN** the header has no `anchored` part

### Requirement: A query that names a defined identifier gets an anchored answer
When a `context` query has an anchor with at least one definition, the header SHALL end with `anchored` and the response SHALL hold only the anchors' definitions, their directory lines and any doors; every other candidate is counted in `omitted:<n>`.

Evidence: src/response.rs `pack_anchored` · tests/core.rs::a_resolved_anchor_packs_its_definition_and_eight_directory_lines, tests/core.rs::a_query_without_anchors_keeps_todays_packing

#### Scenario: A name in backticks
- **WHEN** a caller asks for context with a query that names a defined function in backticks, and another file calls that function
- **THEN** the header ends with `anchored`, the calling file is not shown and it is counted in `omitted`

### Requirement: An anchor is resolved by qualifier, letter case and file role
An anchor is resolved when it has one definition, or when one ranks strictly first by, in order: the query's qualifiers (an enclosing type or module, or a path segment) matching where it is defined; exact letter case; and file role, ordinary source before test, generated, vendored, lock and snapshot files. Otherwise it SHALL be ambiguous.

Evidence: src/store/lexical.rs `ResolverCollector` · tests/core.rs::the_resolver_orders_by_qualifier_then_exact_case_then_role_then_path

#### Scenario: A qualifier picks one of many
- **WHEN** a query names `` `zzz::Widget` `` and four files define `widget` or `Widget`, one of them under `zzz/`
- **THEN** the definition under `zzz/` ranks first and the anchor is resolved

#### Scenario: Exact letter case
- **WHEN** a query names `` `Widget` `` and one file defines `Widget` while three define `widget`
- **THEN** the `Widget` definition ranks first and the anchor is resolved

#### Scenario: Source before tests
- **WHEN** a query names `` `widget` `` and it is defined in two ordinary source files and one test file
- **THEN** the two source definitions are listed before the test file's and the anchor is ambiguous

### Requirement: A resolved anchor shows its definition and lists its namesakes
For a resolved anchor `context` SHALL show its definition in the first form that fits (full text, signature, then an address line: the item line alone tagged `[address]`), followed by at most eight of the name's other definitions as directory lines shaped like search hit lines.

Evidence: src/response.rs `pack_anchored`, `DIRECTORY_LINES` · tests/core.rs::a_resolved_anchor_packs_its_definition_and_eight_directory_lines, tests/core.rs::a_349_line_interface_degrades_to_its_address_line

#### Scenario: Thirteen definitions of one name
- **WHEN** a query resolves to one of thirteen definitions of `render`
- **THEN** the response shows that definition in full, then eight directory lines for other definitions, and counts the rest in `omitted`

#### Scenario: A definition too large for any body
- **WHEN** a resolved anchor's definition fits neither in full nor as a signature
- **THEN** the response shows its `[address]` line

### Requirement: An ambiguous anchor shows every candidate before any body
For an ambiguous anchor `context` SHALL add `defs:<n>`, the number of definitions of the name, and list its first 16 candidates: each first gets its address line; then, in list order while the budget allows, each is upgraded to its signature and then to its full text.

Evidence: src/response.rs `pack_anchored`; src/store.rs `ANCHOR_LIST` · tests/core.rs::an_ambiguous_anchor_shows_every_name_before_any_body

#### Scenario: Twenty definitions of one name in one file
- **WHEN** a caller asks for context on a name that one file defines twenty times, with a small budget
- **THEN** sixteen candidates are listed, each at least as an address line, the header includes `defs:20` and the four-per-file limit is not applied

### Requirement: Exact doors come from an imported compiler index
When doors are requested `context` SHALL add `doors:<state>` to the header and build doors for the query's first anchor only. The state SHALL be `exact` when that anchor is resolved and an imported compiler index that is current for its file names its uses; the door lines are then those references.

Evidence: src/graph/references.rs `exact_doors` · tests/semantic.rs::exact_doors_equal_references_and_references_handle_reads_the_same_symbol

#### Scenario: Usage of a function covered by a compiler index
- **WHEN** a compiler index has been imported and is current, and a caller asks who uses a resolved function
- **THEN** the header includes `doors:exact` and the door lines name the same places the `references` operation reports for that function

### Requirement: Approximate doors are marked as such
Without such compiler data the state SHALL be `approx`: door lines end with `[approx]` and come from pieces of code that mention the name as a whole identifier, files that import the name listed first. An import under another name is not followed.

Evidence: src/store/doors.rs `Engine::approx_doors` · tests/core.rs::approximate_doors_rank_importing_files_first_and_summarize_by_file, tests/core.rs::bun_workspace_import_forms_mark_importing_files_and_aliases_are_not_followed

#### Scenario: Usage of a name with no compiler index
- **WHEN** a caller asks for context with `--strategy graph` on a resolved name and no compiler index has been imported
- **THEN** the header includes `doors:approx` and each door line ends with `[approx]`

#### Scenario: An importing file comes first
- **WHEN** one file imports the name and many other files only mention it
- **THEN** the importing file's door line is listed before the others

### Requirement: Tied definitions each get their own doors, up to four
For an ambiguous first anchor the state SHALL be `each` when at most four candidates tie for first, each candidate with exact doors showing its own group right after its entry, and `ambiguous`, with no doors, when more than four tie.

Evidence: src/response.rs `pack_anchored`; src/store.rs `TIE_GROUP` · tests/semantic.rs::a_tie_group_of_four_gets_a_group_each_and_a_tie_group_of_five_is_ambiguous

#### Scenario: Four tied definitions
- **WHEN** doors are requested for a name whose four definitions tie for first and a current compiler index covers them
- **THEN** the header includes `doors:each` and each definition's door lines follow its own entry

#### Scenario: Five tied definitions
- **WHEN** doors are requested for a name whose five definitions tie for first
- **THEN** the header includes `doors:ambiguous` and no door line is shown

### Requirement: Doors are never moved to another definition
The state SHALL be `none` when the query has no anchor, the anchor has no definition, or its definition changed since it was indexed. Doors MUST NOT move to another definition of the same name.

Evidence: src/store/context.rs `Engine::context_candidates_with` · tests/response.rs::an_anchorless_usage_query_gets_doors_none_and_search_packing, tests/semantic.rs::a_stale_resolved_definition_gives_no_doors_and_promotes_no_namesake

#### Scenario: A usage question without an identifier
- **WHEN** a caller asks for context with `--strategy graph` and a query that has no anchor
- **THEN** the header ends with `doors:none` and the items are those of a `search`-strategy context

#### Scenario: The resolved definition changed
- **WHEN** doors are requested for a resolved name whose file changed after it was indexed, and another file defines the same name
- **THEN** the header includes `doors:none` and no doors of the other definition are shown

### Requirement: Door lines summarize by file
Doors SHALL be listed one line per file, `<handle> L<line> in <label>: <excerpt>`: the handle and label of the piece of code holding the file's first use, the line of that use and an excerpt cut like a search excerpt, with ` (+<n>)` when the file has n further uses.

Evidence: src/response.rs `door_line` · tests/core.rs::approximate_doors_rank_importing_files_first_and_summarize_by_file

#### Scenario: A file uses a name twice
- **WHEN** approximate doors are built for a name that one file uses in two places
- **THEN** that file has one door line, for its first use, ending in ` (+1) [approx]`

### Requirement: Doors are bounded
At most 16 files SHALL be listed, four per candidate under `doors:each`, then a line `⋯ <m> more files` when more exist. Approximate doors SHALL examine at most the first 256 candidate pieces of code, and a one-character name has no doors.

Evidence: src/store.rs `DOOR_FILES`, `GROUP_FILES`, `DOOR_WINDOW` · tests/core.rs::the_approximate_window_is_256_units_and_one_character_names_have_none, tests/core.rs::approximate_doors_rank_importing_files_first_and_summarize_by_file

#### Scenario: More than sixteen files use a name
- **WHEN** doors are built for a name used in more than sixteen files
- **THEN** sixteen door lines are shown, followed by a `⋯ <m> more files` line

#### Scenario: A one-character name
- **WHEN** doors are requested for a definition whose name is a single character
- **THEN** no door line is shown

### Requirement: A door group is kept whole or left out whole
A group of door lines under `doors:each` SHALL be included whole, together with its `⋯ <m> more files` line, or left out whole with its lines counted in `omitted:<n>`.

Evidence: src/response.rs `group_slots`, `pack_anchored` · tests/response.rs::the_final_backtracking_never_splits_a_door_group, tests/semantic.rs::tie_group_doors_are_packed_before_signature_upgrades

#### Scenario: The second group does not fit
- **WHEN** two tied definitions each have a door group and the budget fits only the first group
- **THEN** the first group is shown complete and no line of the second group appears

### Requirement: A how-does question about a type triggers behavioral support
With `--experimental-behavior-context` on, the default for `foundry context` and the server, a `context` query SHALL get behavioral support when it starts with `how does`, `how do`, `how is`, `why does`, `explain how` or `describe how`, has exactly one anchor resolving to a struct, class, interface, enum or trait, and resolves to the `search` strategy.

Evidence: src/store/context.rs `behavior_terms` · tests/mcp.rs::lexical_behavior_defaults_on_with_an_explicit_cli_and_mcp_opt_out

#### Scenario: The default
- **WHEN** a caller asks ``How does `Session` retry requests?`` with no flag, and `Session` has a `retry` method in the same file
- **THEN** the response includes the item `fn Session::retry`

#### Scenario: The flag is turned off
- **WHEN** the same query is run with `--experimental-behavior-context=false`
- **THEN** the response does not include the `Session::retry` item

### Requirement: Behavioral support and prose selection can be turned off
`--experimental-behavior-context=false` on `foundry context` or `foundry mcp` SHALL turn off behavioral support and prose selection, so the query gets the ordinary answer. Both are also off for a read that uses a semantic candidate window (see semantic-retrieval).

Evidence: src/cli.rs `Command::Context`; src/adapter_cli.rs `AdapterCommand::Mcp`; src/store/context.rs `Engine::context_candidates_with` · tests/mcp.rs::lexical_behavior_defaults_on_with_an_explicit_cli_and_mcp_opt_out

#### Scenario: Opting out of behavioral support
- **WHEN** a caller runs `foundry context --experimental-behavior-context=false "How does Session retry requests?"` on a store where `Session` has a `retry` method
- **THEN** the response does not contain the `fn Session::retry` item that the default answer contains

### Requirement: Behavioral support shows the type's matching methods
Behavioral support SHALL show the type as an address line and up to four of its methods from the same file version whose body contains a meaningful word of the query, in place of the type's own body.

Evidence: src/store/context.rs `behavior_supports`; src/response.rs `behavior_support_items` · tests/core.rs::behavioral_context_delivers_owned_methods_and_preserves_locator_and_unknown_queries, tests/core.rs::behavioral_context_uses_syntax_owned_methods_in_python_and_typescript

#### Scenario: Only the asked-about method of the asked-about type
- **WHEN** a caller asks how `Session` retries requests, `Session` has `retry` and `stop` methods and another type also has a `retry` method
- **THEN** the response includes the body of `Session::retry` and neither the `stop` method nor the other type's `retry`

### Requirement: Locating and usage questions keep the ordinary anchored answer
A query that uses `find`, `locate`, `defined`, `definition` or `definitions`, or that requests doors, SHALL get the ordinary anchored answer whether `--experimental-behavior-context` is on or off.

Evidence: src/store/context.rs `behavior_terms` · tests/core.rs::behavioral_context_delivers_owned_methods_and_preserves_locator_and_unknown_queries

#### Scenario: A how-do-I-find question
- **WHEN** a caller asks ``How do I find `Session`?`` with the flag on and then with the flag off
- **THEN** the two responses are identical

### Requirement: A plain-language question without an identifier uses prose selection
With `--experimental-behavior-context` on (the default), a `context` query SHALL use prose selection when it has no anchor, has at least three words of letters only (hyphens and a trailing `?.,:` allowed), does not begin with `where`, `find`, `locate`, `show` or `who`, and resolves to the `search` strategy. Under `auto`, a learned retrieval policy turns it off.

Evidence: src/store.rs `prose_context_query` · tests/core.rs::anchorless_prose_does_not_promote_incidental_common_word_definitions

#### Scenario: A question that starts with find
- **WHEN** a caller asks `find read` with the flag on and then with the flag off
- **THEN** the two responses are identical

#### Scenario: The graph strategy
- **WHEN** a plain-language query is run with `--strategy graph` with the flag on and then off
- **THEN** the two responses are identical

### Requirement: Prose selection favors the implementation the question describes
Prose selection SHALL ignore common English words when matching, place first a definition named by a query word that has exactly one definition, and keep separate candidate windows for code and for documentation, so documentation cannot crowd out code.

Evidence: src/store/lexical.rs `Engine::collect_two_tier` · tests/core.rs::anchorless_context_preserves_code_discovery_and_exact_late_body_excerpts, tests/core.rs::anchorless_prose_does_not_promote_incidental_common_word_definitions

#### Scenario: A common word that many functions are named after
- **WHEN** a caller asks `read retained records safely`, many unrelated functions are named `read` and one documented function does what the question describes
- **THEN** the response includes that function's body

#### Scenario: Documentation repeats the question many times
- **WHEN** hundreds of documentation files repeat a plain-language query and one function also matches it
- **THEN** the context response includes the matching source of that function

### Requirement: A long function may be cited as an exact excerpt
Under prose selection a function longer than 1536 bytes MAY be delivered as an excerpt around its best matching line. The item's label SHALL then begin with `excerpt`, its body SHALL be exact source bytes and its handle SHALL name exactly those bytes.

Evidence: src/store.rs `ranked_context_item` · tests/core.rs::anchorless_context_preserves_code_discovery_and_exact_late_body_excerpts, tests/core.rs::prose_keeps_the_late_body_of_a_unique_named_long_callable

#### Scenario: The match is near the end of a 600-line function
- **WHEN** a plain-language query matches a line near the end of a very long function
- **THEN** the response holds an item labelled `excerpt` that contains the matching line and whose handle starts after the function's first byte

### Requirement: Retrieve returns the exact stored bytes of a handle
`retrieve` in its default `text` view SHALL return the header, one item line with the handle and the lines it touches, and a fenced block holding exactly the stored bytes of the handle's range, including carriage returns, a missing final line break and multi-byte characters.

Evidence: src/store/retrieve.rs `Engine::retrieve`; src/response.rs `pack_retrieve` · tests/response.rs::v2_retrieve_counts_exactly_and_fences_preserve_every_byte_across_budgets

#### Scenario: A file with Windows line endings
- **WHEN** a caller retrieves the whole of a file whose lines end with carriage return and line feed
- **THEN** the returned body contains those same bytes unchanged

#### Scenario: An empty file
- **WHEN** a caller retrieves the range `0-0` of an empty file
- **THEN** the response holds an item with an empty body

### Requirement: Retrieve checks a handle in a fixed order and refuses on the first failure
`retrieve` SHALL check, in order, returning no text on the first failure: the format of the handle and of `lines` (`invalid_argument`), the workspace (`wrong_workspace`), that the file is in the store (`not_found`), that its stored version matches (`stale_handle`) and that the range lies inside it on character boundaries (`invalid_range`).

Evidence: src/store/retrieve.rs `Engine::retrieve` · tests/core.rs::v2_retrieve_validates_in_contract_order_against_stored_identities

#### Scenario: The file was edited after the handle was issued
- **WHEN** a caller retrieves a handle after its file has been changed and indexed again
- **THEN** the error code is `stale_handle`

#### Scenario: The file was deleted
- **WHEN** a caller retrieves a handle after its file has been removed from the index
- **THEN** the error code is `not_found`

#### Scenario: A handle from another workspace
- **WHEN** a caller retrieves a valid handle that another workspace's store issued
- **THEN** the error code is `wrong_workspace`

#### Scenario: A range past the end of the file
- **WHEN** a caller retrieves a handle whose end offset is beyond the file's length, or whose offsets fall inside a multi-byte character
- **THEN** the error code is `invalid_range`

#### Scenario: Two things are wrong
- **WHEN** a caller retrieves a handle from another workspace that also names a file that does not exist
- **THEN** the error code is `wrong_workspace`

### Requirement: A long read continues with a next handle
When the range does not fit, `retrieve` SHALL return a prefix that fits, at most 128 KiB and ending on a character boundary, then a line `next: <handle>` whose range starts exactly where the prefix ended. Each step SHALL deliver at least one character or refuse with `budget_too_small`.

Evidence: src/response.rs `pack_retrieve_impl` · tests/core.rs::handles_retrieve_exact_bytes_with_continuations_and_precedence, tests/mcp.rs::the_mcp_byte_cap_measures_the_escaped_result_not_the_text

#### Scenario: Reading a file in several steps
- **WHEN** a caller retrieves a handle with a budget smaller than the range and then retrieves each `next` handle in turn
- **THEN** the bodies joined in order equal the bytes of the original range and the last response has no `next` line

#### Scenario: A very large file at the largest budget
- **WHEN** a caller retrieves a file larger than 128 KiB with `--tokens 32768`
- **THEN** the body is at most 128 KiB and a `next:` line follows

### Requirement: Lines narrows a read to whole file lines
`retrieve` SHALL accept `lines` as `A` or `A-B`, line numbers of the file counted from 1 (the MCP tool also as `[A]` or `[A,B]`), and return the selected whole lines that fall inside the handle's range, never more; the returned handle SHALL name exactly those bytes.

Evidence: src/store.rs `LineSelection::clip` · tests/core.rs::v2_retrieve_lines_intersects_absolute_file_lines_with_the_handle, tests/mcp.rs::retrieve_lines_take_an_integer_array_exactly_like_the_string

#### Scenario: Lines partly outside the handle
- **WHEN** a caller retrieves a handle that covers lines 5 to 7 of a file with `--lines 4-6`
- **THEN** the response holds lines 5 and 6 and its handle names exactly those bytes

#### Scenario: The array form
- **WHEN** an MCP client calls `retrieve` once with `lines: "2-3"` and once with `lines: [2, 3]`
- **THEN** the two responses are identical

### Requirement: A malformed lines value is refused
A `lines` value that is malformed, zero or written with a leading zero MUST be refused with `invalid_argument`.

Evidence: src/store.rs `LineSelection::parse` · tests/cli.rs::cli_exit_codes_and_bounded_errors, tests/core.rs::v2_retrieve_lines_intersects_absolute_file_lines_with_the_handle

#### Scenario: Line zero
- **WHEN** a caller runs `foundry retrieve --handle H --lines 0`
- **THEN** the command exits with status 2 and the error code is `invalid_argument`

### Requirement: A line selection that selects nothing names the lines the handle covers
When `lines` is reversed, lies past the end of the file or does not overlap the handle's range, `retrieve` MUST refuse with `invalid_range`, and the message SHALL state which lines the handle covers and that the `#start-end` part of a handle is a byte range.

Evidence: src/store.rs `LineSelection::selects_nothing` · tests/core.rs::an_empty_line_selection_names_the_lines_its_handle_covers

#### Scenario: Byte offsets mistaken for line numbers
- **WHEN** a caller retrieves a handle covering lines 3 to 4 with `--lines 5-6`
- **THEN** the error code is `invalid_range` and the message says the handle covers lines 3-4 and that `#start-end` is a byte range

### Requirement: The outline view shows the shape of a range without its bodies
`retrieve` with `--view outline` (MCP `view: "outline"`) SHALL return the range tagged `[outline]`, keeping declaration and closing lines and replacing interiors with `⋯ <first>-<last>` markers: the fuller outline when it fits, else the most folded one. It SHALL never carry a `next` line.

Evidence: src/response.rs `pack_retrieve_outline` · tests/core.rs::outline_view_markers_retrieve_exactly_and_the_view_never_paginates, tests/mcp.rs::retrieve_view_outline_is_whole_or_nothing_over_stdio

#### Scenario: Outline of a file with four long functions
- **WHEN** a caller retrieves a whole source file with `--view outline`
- **THEN** the response has one item tagged `[outline]` with a `⋯` marker for each hidden interior and no `next` line

#### Scenario: Reading what a marker hides
- **WHEN** a caller retrieves the same handle with `--lines` set to a marker's line range
- **THEN** the body is exactly the lines the marker replaced

#### Scenario: Neither outline fits
- **WHEN** a caller asks for the outline view with a budget of one token
- **THEN** the error code is `budget_too_small` and the named minimum delivers the most folded outline

### Requirement: The outline view refuses what it cannot deliver
The outline view MUST refuse with `unsupported_mode` a file whose language the system does not recognize, and a range whose most folded outline cannot fit 32768 tokens or the 256 KiB cap at any budget, advising `lines` or the text view.

Evidence: src/response.rs `pack_retrieve_outline_impl` · tests/core.rs::an_outline_no_budget_can_deliver_is_unsupported_mode_not_a_false_hint, tests/cli.rs::cli_retrieve_view_outline_elides_interiors_and_refuses_unmapped_languages

#### Scenario: Outline of a plain text file
- **WHEN** a caller retrieves a `.txt` file's handle with `--view outline`
- **THEN** the error code is `unsupported_mode`

#### Scenario: An outline larger than any budget
- **WHEN** a caller retrieves, with the outline view and 32768 tokens, a settings file so large that its outline exceeds that budget
- **THEN** the error code is `unsupported_mode`, not `budget_too_small`

### Requirement: An unknown view is refused
A `view` other than `text` or `outline` MUST be refused with `invalid_argument`.

Evidence: src/cli.rs `run`; src/mcp/tools.rs `retrieve` · tests/cli.rs::cli_exit_codes_and_bounded_errors

#### Scenario: A misspelled view
- **WHEN** a caller runs `foundry retrieve --handle H --view skeleton`
- **THEN** the command exits with status 2 and the error code is `invalid_argument`

### Requirement: Every answer is checked against the store at the moment it is given
Before a response is built the system SHALL check every candidate against the stored file version in one final read, drop any whose file changed or was deleted, and count the drops in `stale:<n>`. A dropped candidate MUST NOT be shown with either its old or its new text.

Evidence: src/store.rs `FinalSources::is_current` · tests/core.rs::changes_are_durable_and_stale_candidates_are_rejected, tests/core.rs::a_changed_anchored_definition_is_dropped_and_counted_stale_once

#### Scenario: A file changed after the search index last caught up
- **WHEN** a file's content is replaced in the store and a caller searches for a word only the old content had, before the search index is refreshed
- **THEN** the response lists no hit for that file and reports one stale candidate and one pending source

#### Scenario: One of two same-named definitions changed
- **WHEN** a context query names a function defined in two files and one of those files changes just before the answer is built
- **THEN** the changed definition is absent and the header includes `stale:1`

### Requirement: Damaged stored source is reported, never served
When the stored pieces of a file are missing or do not match the file's recorded length and SHA-256, `search`, `context` and `retrieve` MUST refuse with `corrupt_source` instead of returning partial or altered text.

Evidence: src/store.rs `reconstruct_verified` · tests/integrity.rs::inconsistent_chunks_are_corrupt_source_for_search_context_and_retrieve

#### Scenario: A stored file was altered behind the store's back
- **WHEN** a stored file's bytes no longer match its recorded hash and a caller searches for or retrieves it
- **THEN** the error code is `corrupt_source`

### Requirement: Retrieve keeps working when the search index needs repair
When the search index is missing, damaged or in an older format, `search` and `context` MUST refuse with `repair_required`, and no rebuild SHALL start on its own. `retrieve` SHALL still read any valid handle, because it reads the store and not the search index.

Evidence: src/store.rs `Engine::require_search` · tests/core.rs::missing_or_corrupt_derived_index_degrades_to_repair_required, tests/mcp.rs::damaged_lexical_index_keeps_status_and_retrieve_and_names_repair

#### Scenario: The search index files are damaged
- **WHEN** the search index's files are damaged and an MCP client calls `search` and then `retrieve` with a handle obtained earlier
- **THEN** `search` fails with `repair_required` and `retrieve` returns the source
