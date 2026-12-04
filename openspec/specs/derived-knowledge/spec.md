# derived-knowledge Specification

## Purpose
Derived knowledge is experimental, model-written orientation about source files. A "brief" is a structured set of short claims about one primary file, and "area knowledge" is a brief that also summarizes child briefs. Every brief is bound to exact cited source spans, stays labeled as derived rather than verified, stops being served as soon as a file it depends on changes, and reaches a caller only next to the source it cites. Briefs are imported with `foundry brief`, or generated on explicit request by `foundry knowledge prepare` or by maintenance inside the MCP server, through a configured Chat Completions endpoint or an owned local worker. History and rationale: [010](../../../specs/010-source-bound-derived-knowledge/spec.md), [experimental context guide](../../../docs/experimental-context.md#source-bound-derived-briefs).

## Requirements

### Requirement: Brief requests are one strict bounded JSON document
The `foundry brief` command SHALL read one JSON request from standard input: a `workspace_id` and a `command` whose `op` is `put`, `get`, `export`, `forget` or `search`. It MUST refuse unknown fields and any request over 256 KiB, and a refused request writes nothing.

Evidence: src/brief.rs `parse`, `Command` · tests/brief.rs::malformed_unknown_fields_unsupported_identifiers_utf8_and_bounds_refuse_without_writes

#### Scenario: Unknown field is refused
- **WHEN** a caller pipes a `put` request whose brief contains a field named `extra` to `foundry brief`
- **THEN** the command fails and the store's pending work count is unchanged

#### Scenario: Oversized request is refused
- **WHEN** a caller pipes more than 256 KiB to `foundry brief`
- **THEN** the command fails with an invalid-argument error before any record is read or written

### Requirement: Brief requests are scoped to the store's own workspace
A brief request MUST name the store's own full workspace identifier, and every cited handle MUST belong to that workspace; otherwise it is refused with `wrong_workspace`. A handle is Foundry's citation string for one source span.

Evidence: src/brief.rs `Engine::brief`, `Engine::put_brief` · tests/brief.rs::malformed_unknown_fields_unsupported_identifiers_utf8_and_bounds_refuse_without_writes (foreign handle); request-level mismatch: no test found

#### Scenario: Handle from another workspace
- **WHEN** a `put` brief cites a handle whose workspace prefix belongs to a different workspace
- **THEN** the request fails and no brief is stored

### Requirement: A brief must carry cited claims and generator identity
A `put` brief MUST have 1 to 32 cited spans, at least one `purpose` and one `behavior` claim, a model name, and 64-character lowercase hex digests for the recipe, model artifact and prompt. Every claim MUST have text and at least one citation index that points at one of the brief's spans.

Evidence: src/brief.rs `Input::validate` · tests/brief.rs::malformed_unknown_fields_unsupported_identifiers_utf8_and_bounds_refuse_without_writes

#### Scenario: Claim without a citation
- **WHEN** a `put` brief has a purpose claim whose `citations` list is empty
- **THEN** the request fails with an invalid-argument error and nothing is stored

#### Scenario: Citation index out of range
- **WHEN** a claim cites index 32 in a brief that has two cited spans
- **THEN** the request fails and nothing is stored

#### Scenario: Too many cited spans
- **WHEN** a `put` brief lists 33 cited spans
- **THEN** the request fails and nothing is stored

#### Scenario: Recipe digest is not a hex digest
- **WHEN** a `put` brief sets `recipe_sha256` to the word `unknown`
- **THEN** the request fails and nothing is stored

### Requirement: Brief text and record size are bounded
Claim text, declared identifiers and `unknowns` together MUST NOT exceed 16 KiB, and a stored record MUST NOT exceed 512 KiB. An oversized brief is refused whole; no claim is shortened to fit.

Evidence: src/brief.rs `Input::validate`, `MAX_RECORD_BYTES` · tests/brief.rs::malformed_unknown_fields_unsupported_identifiers_utf8_and_bounds_refuse_without_writes, ::escaped_dependency_paths_fit_the_record_bound_and_pending_replacement_is_not_cleared

#### Scenario: Unknowns over the text limit
- **WHEN** a `put` brief carries an `unknowns` entry of 16385 bytes
- **THEN** the request fails and nothing is stored

#### Scenario: Thirty-two long escaped paths still fit
- **WHEN** a `put` brief cites 32 spans whose paths need heavy JSON escaping
- **THEN** the brief is stored and `get` returns it as eligible

### Requirement: Cited source must be current when a brief is imported
On `put`, each cited file MUST be indexed and its content hash MUST match the handle and the stored bytes, or the brief is refused (`not_found`, `stale_handle` or a corruption error). An accepted record keeps each file's full hash as a dependency.

Evidence: src/brief.rs `Engine::put_brief` · tests/brief.rs::edits_during_generation_and_between_candidate_selection_and_delivery_are_revalidated, ::current_schema_missing_briefs_is_corruption_and_admission_hash_checks_source_bytes

#### Scenario: Source edited after the handle was issued
- **WHEN** a cited file is replaced after its handle was issued and the brief is then sent with `put`
- **THEN** the request fails with `stale_handle` and nothing is stored

#### Scenario: Stored bytes no longer match their hash
- **WHEN** a cited file's stored text has been altered so it no longer matches its recorded hash and a brief citing it is sent with `put`
- **THEN** the request fails and the store's pending work count is unchanged

### Requirement: A cited byte range must be valid text
A cited span's byte range MUST be non-empty and fall on text character boundaries inside the file; otherwise the `put` fails with `invalid_range`.

Evidence: src/brief.rs `Engine::put_brief` · tests/brief.rs::malformed_unknown_fields_unsupported_identifiers_utf8_and_bounds_refuse_without_writes

#### Scenario: Range splits a multi-byte character
- **WHEN** a cited span starts in the middle of a two-byte UTF-8 character
- **THEN** the request fails with `invalid_range`

### Requirement: Declared identifiers must appear in the cited bytes
Each identifier a claim declares MUST occur byte-for-byte inside at least one span that claim cites, or the `put` is refused. This is a presence check only; it does not show that the claim's prose is true.

Evidence: src/brief.rs `Engine::put_brief` · tests/brief.rs::malformed_unknown_fields_unsupported_identifiers_utf8_and_bounds_refuse_without_writes

#### Scenario: Invented identifier
- **WHEN** a claim declares the identifier `imagined_api` and none of its cited spans contain that text
- **THEN** the `put` fails with an invalid-argument error and nothing is stored

### Requirement: One current brief per primary source and recipe
The first cited span is the brief's primary source. Foundry SHALL keep one current brief per workspace, primary source path and recipe digest, and `put` SHALL return its `id`, its `revision` and an `outcome` of `created`, `updated` or `unchanged`.

Evidence: src/brief.rs `identity`, `Engine::put_brief` · tests/brief.rs::replay_cas_replacement_and_forget_are_monotonic_and_do_not_leak_stale_documents, ::cli_import_context_get_and_forget_survive_independent_processes

#### Scenario: First import
- **WHEN** a caller pipes a valid `put` request to `foundry brief` for a source that has no brief
- **THEN** the output reports `outcome: created` with an `id` and a `revision`

#### Scenario: Replacement keeps the identity
- **WHEN** a brief for the same primary source and recipe is replaced
- **THEN** the result has the same `id` and a higher `revision`

### Requirement: Replays are no-ops and replacements need the current revision
Repeating a `put` with the same inputs and claims MUST return `unchanged`, ignoring a new generation timestamp. Different claims for identical inputs MUST fail with `conflict`. Replacing a brief built from different inputs MUST carry `expected_revision` equal to the current revision, or fail with `conflict`.

Evidence: src/brief.rs `input_identity`, `Engine::put_brief` · tests/brief.rs::replay_cas_replacement_and_forget_are_monotonic_and_do_not_leak_stale_documents

#### Scenario: Replay with a new timestamp
- **WHEN** a caller repeats a `put` with only `generated_at_unix_ms` changed
- **THEN** the result is `outcome: unchanged` with the existing revision and no new pending work

#### Scenario: Different output for the same inputs
- **WHEN** a caller sends different claim text with the same spans, recipe, model, artifact and prompt digests
- **THEN** the request fails with `conflict`, even when `expected_revision` is correct

#### Scenario: Replacement without the current revision
- **WHEN** a caller sends a brief with a different prompt digest and no `expected_revision`
- **THEN** the request fails with `conflict`

### Requirement: Brief revisions only increase
Brief revisions SHALL come from one store-wide counter that only increases, including across `forget`, so a revision number is never reused for another state.

Evidence: src/brief.rs `Engine::put_brief`, `Engine::brief` · tests/brief.rs::replay_cas_replacement_and_forget_are_monotonic_and_do_not_leak_stale_documents

#### Scenario: Import after forget
- **WHEN** a brief is created, replaced, forgotten and then imported again
- **THEN** the four results report revisions 1, 2, 3 and 4

### Requirement: A source change immediately withdraws dependent briefs
A brief SHALL be eligible only while every file it depends on is indexed with the same full content hash. Once a cited file is replaced or deleted, the brief MUST disappear from `get` text, brief `search` and context responses at once, before any search-index cleanup, and re-sending it MUST fail.

Evidence: src/brief.rs `eligible` · tests/brief.rs::source_or_dependency_edit_delete_and_pending_index_never_serve_old_text_as_current

#### Scenario: Dependency file edited
- **WHEN** a file cited as a later span of a stored brief is replaced with new content
- **THEN** brief `search` for the brief's vocabulary returns no hits and reports one stale candidate

#### Scenario: Primary file deleted
- **WHEN** the primary file of a stored brief is deleted from the store
- **THEN** a context request that asks for briefs returns none

### Requirement: Get returns the current record or a content-free stale status
`get` SHALL return `eligible: true` and the record for an eligible brief. For an ineligible brief it MUST return only `id`, `revision`, `eligible: false` and `status: stale`, with none of the brief's text. An unknown `id` is `not_found`.

Evidence: src/brief.rs `Engine::brief` · tests/brief.rs::source_or_dependency_edit_delete_and_pending_index_never_serve_old_text_as_current

#### Scenario: Get after the source changed
- **WHEN** a caller sends `get` for a brief whose cited file has since changed
- **THEN** the response has `eligible: false` and contains none of the brief's claim text

### Requirement: A brief id must be a lowercase SHA-256 digest
`get`, `export` and `forget` MUST refuse an `id` that is not 64 lowercase hexadecimal characters as an invalid argument, before any record is read.

Evidence: src/brief.rs `Engine::brief` · no test found

#### Scenario: Get with a short id
- **WHEN** a caller sends `get` with the `id` `abc`
- **THEN** the request fails with an invalid-argument error saying the brief id must be a SHA-256 digest

### Requirement: Export returns retained text with its eligibility label
`export` SHALL return the full retained record with `eligible: true` or `eligible: false`, so historical text is readable only when explicitly asked for and is marked when no longer current. After `forget`, `export` MUST fail with `not_found`.

Evidence: src/brief.rs `Engine::brief` · tests/brief.rs::source_or_dependency_edit_delete_and_pending_index_never_serve_old_text_as_current, ::replay_cas_replacement_and_forget_are_monotonic_and_do_not_leak_stale_documents

#### Scenario: Export of a stale brief
- **WHEN** a caller sends `export` for a brief whose cited file has since changed
- **THEN** the response includes the brief's text and `eligible: false`

#### Scenario: Export after forget
- **WHEN** a caller sends `export` for a brief that was forgotten
- **THEN** the request fails with `not_found`

### Requirement: Forget requires the current revision
`forget` MUST carry `expected_revision` equal to the brief's current revision, or fail with `conflict`. On success it SHALL return `outcome: deleted` and a new revision, with none of the brief's text. Forgetting an absent `id` returns `outcome: already_absent`.

Evidence: src/brief.rs `Engine::brief` · tests/brief.rs::replay_cas_replacement_and_forget_are_monotonic_and_do_not_leak_stale_documents; `already_absent`: no test found

#### Scenario: Forget with an old revision
- **WHEN** a caller sends `forget` with a revision the brief no longer has
- **THEN** the request fails with `conflict` and the brief remains searchable

#### Scenario: Forget with the current revision
- **WHEN** a caller sends `forget` with the current revision
- **THEN** the result is `outcome: deleted` and brief `search` no longer returns the brief

### Requirement: Forget also removes generated ancestors and cached copies
Forgetting a brief MUST, in the same transaction, remove every generated area brief that lists it as a child and every cached completion for the brief or those areas.

Evidence: src/brief.rs `Engine::brief`; src/knowledge/cache.rs `forget` · tests/knowledge.rs::forgetting_a_child_removes_memoized_copies_and_generated_ancestors_atomically

#### Scenario: Forgetting a child of generated areas
- **WHEN** a caller forgets one generated leaf brief in a plan of two leaves, an area and a system node
- **THEN** brief `search` returns only the other leaf and `knowledge status` reports one cache entry

### Requirement: Forget leaves project memory and source files alone
Forgetting a brief MUST NOT change project memory records or indexed source files, including a source file whose path looks like a brief's internal key.

Evidence: src/brief.rs `pending_key` · tests/brief.rs::brief_namespace_cannot_collide_with_a_source_path_and_forget_preserves_user_memory

#### Scenario: Memory and a look-alike path survive
- **WHEN** a caller forgets a brief in a store that also holds a memory record and a source file named `brief:` followed by the brief's `id`
- **THEN** the memory record and the source file are both still readable

### Requirement: Brief search arguments are bounded
Brief `search` MUST be given a `limit` from 1 to 8 and a `max_bytes` from 1024 to 262144; other values are refused as invalid arguments. The response SHALL be labeled `kind: derived` and report `hits`, `stale_candidates`, `candidates_full`, `omitted`, `pending_briefs` and `source_revision`.

Evidence: src/brief.rs `Engine::brief` · tests/brief.rs::multiple_recipes_deduplicate_source_and_search_output_obeys_byte_budget; out-of-range arguments: no test found

#### Scenario: Search with the widest bounds
- **WHEN** a caller sends `search` with `limit` 8 and `max_bytes` 262144 for words in a stored brief's claims
- **THEN** the response lists the brief under `hits`

### Requirement: Brief search returns only current matches, one per source
Brief `search` SHALL match the query against claim text only, not `unknowns`. It SHALL return only briefs that are eligible and at the indexed revision, and at most one hit per primary source path; candidates that fail the currency check are counted in `stale_candidates`.

Evidence: src/brief.rs `Engine::brief_hits_in`, `Input::searchable_text` · tests/brief.rs::multiple_recipes_deduplicate_source_and_search_output_obeys_byte_budget

#### Scenario: Two recipes for one source
- **WHEN** two briefs with different recipes share the same primary source and both match the query
- **THEN** `search` returns one hit

#### Scenario: Unknowns are not searchable
- **WHEN** a query matches only a word that appears in a brief's `unknowns`
- **THEN** `search` returns no hits

### Requirement: Brief search output fits the byte budget or fails
The whole `search` response MUST be smaller than `max_bytes`. Hits that do not fit are dropped from the end and counted in `omitted`. If not even one hit fits, the request MUST fail with an invalid-argument error rather than return a cut record.

Evidence: src/brief.rs `Engine::brief` · tests/brief.rs::multiple_recipes_deduplicate_source_and_search_output_obeys_byte_budget

#### Scenario: Budget exactly large enough
- **WHEN** `search` is sent with `max_bytes` one byte larger than the response needs
- **THEN** the response is returned and is smaller than `max_bytes`

#### Scenario: Budget one byte too small
- **WHEN** `search` is sent with `max_bytes` one byte smaller than that
- **THEN** the request fails

### Requirement: Brief changes commit atomically
A `put` or `forget` SHALL commit the brief row, the revision counter and the pending search-index work together or not at all. If the process dies before the commit the store shows no change; if it dies after, the change is present.

Evidence: src/brief.rs `Engine::put_brief`, `Engine::brief` · tests/brief.rs::abrupt_exit_keeps_row_counter_and_pending_key_atomic

#### Scenario: Process killed before a put commits
- **WHEN** the process is killed just before a `put` commits and the store is reopened
- **THEN** brief `search` returns no hit for that brief and a new `put` receives revision 1

#### Scenario: Process killed after a forget commits
- **WHEN** the process is killed just after a `forget` commits and the store is reopened and refreshed
- **THEN** brief `search` returns no hit and the next `put` receives revision 3

### Requirement: The brief search index converges on the stored rows
After a committed brief change, the search index MUST catch up on the next refresh, restart or `repair-index`, even if the first index update failed. A brief replaced while its index update was in flight MUST stay queued until the newer revision is indexed.

Evidence: src/store/sources.rs `drain_brief_key` · tests/brief.rs::restart_repair_and_failed_index_commit_converge_on_the_authoritative_row, ::escaped_dependency_paths_fit_the_record_bound_and_pending_replacement_is_not_cleared

#### Scenario: Index update failed after commit
- **WHEN** the search-index update fails after a `put` committed and the store is reopened and refreshed
- **THEN** brief `search` returns the committed brief

#### Scenario: After repair-index
- **WHEN** `repair-index` rebuilds the search index of a store that holds a brief
- **THEN** brief `search` still returns that brief

### Requirement: A corrupt brief row is reported and never served
A stored brief row that fails its identity and size checks MUST be reported as `corrupt_store` when read, and MUST NOT stop `repair-index` from completing or source files from being retrieved.

Evidence: src/brief.rs `decode_row`, `check_row` · tests/brief.rs::corrupt_brief_is_named_without_poisoning_source_repair

#### Scenario: Damaged row
- **WHEN** a brief row is overwritten with invalid content, `repair-index` is run and the brief is requested with `get`
- **THEN** the repair succeeds, `get` fails with `corrupt_store`, and retrieving the cited source file still returns its bytes

### Requirement: The include-briefs flag affects anchorless context queries only
`foundry context --include-briefs` SHALL consult briefs only for an anchorless query, one where Foundry finds no exact identifier to anchor on. It considers up to eight eligible briefs, one per primary source, and adds each primary cited span to the source evidence.

Evidence: src/store/context.rs `Engine::context_candidates_with` · tests/brief.rs::conceptual_vocabulary_recovers_opaque_source_and_tests_without_changing_exact_names, ::cli_import_context_get_and_forget_survive_independent_processes

#### Scenario: Concept words find an opaque function
- **WHEN** a caller runs `foundry context 'capacity eviction' --include-briefs` and only a brief, not the source, contains those words
- **THEN** the output contains the cited function's exact source text and a `brief:` line

#### Scenario: Exact name is unaffected
- **WHEN** a caller runs `foundry context` with the function's exact name, with and without `--include-briefs`
- **THEN** both outputs are byte-identical

#### Scenario: Flag absent
- **WHEN** a caller runs the concept query without `--include-briefs`
- **THEN** no source and no brief are returned for it

### Requirement: A brief is delivered only together with the source it cites
In a context response a brief SHALL appear as one `brief:` line labeled `kind: derived`, and only when its primary cited span's bytes are delivered verbatim in the same response. A signature or outline is not enough; prose MUST NOT replace source that did not fit.

Evidence: src/response.rs `pack_enriched_context` · tests/brief.rs::misleading_summary_remains_derived_and_never_replaces_required_source_under_budget, ::full_window_brief_support_uses_delivered_citation_bytes_not_an_exact_candidate

#### Scenario: Source too large for the budget
- **WHEN** a brief's primary source is too large to fit the requested token budget
- **THEN** the response contains no `brief:` line and is marked truncated

#### Scenario: Misleading prose stays labeled
- **WHEN** a stored brief contains a false statement with valid citations and its source fits the budget
- **THEN** the response shows the brief with `"kind":"derived"` next to the real source text

#### Scenario: Only a signature of the source is delivered
- **WHEN** the cited source is delivered only as a signature or outline
- **THEN** the response contains no `brief:` line

### Requirement: An undelivered citation is recorded as unsupported, not as a budget drop
When a retrieval trace is being recorded and a brief is left out because its cited bytes were not delivered, the trace SHALL record that brief as dropped for `unsupported_citation`, even when the token budget is the reason the source did not fit. A delivered brief is recorded as selected.

Evidence: src/response.rs `pack_task_tail` · tests/brief.rs::a_brief_without_delivered_citation_is_unsupported_never_budget

#### Scenario: Smallest possible budget
- **WHEN** a traced context request with briefs is packed at the smallest budget that returns anything
- **THEN** the trace has a packing event for the brief with outcome `dropped` and reason `unsupported_citation`

### Requirement: Briefs never displace retrieved source
Asking for briefs MUST keep every source unit the query retrieves without them, in the same order. A brief's cited source is appended only if the source window has room and the identical span is not already present.

Evidence: src/store/context.rs `Engine::context_candidates_with` · tests/brief.rs::enrichment_does_not_evict_a_full_32_source_window_for_a_brief_citation, ::enrichment_preserves_retrieved_order_and_disjoint_same_file_spans

#### Scenario: Source window already full
- **WHEN** a query already retrieves a full window of source units and a matching brief cites a span outside it
- **THEN** the same source units are returned in the same order and no `brief:` line appears

#### Scenario: Citation duplicates a retrieved span
- **WHEN** a brief cites exactly a span the query already retrieved from a file with two matching functions
- **THEN** both functions are delivered once each, in their original order, with the `brief:` line

### Requirement: An oversized brief is omitted without losing source
A brief whose text is too large for the remaining token budget MUST be omitted from the response without removing or reordering the source the query retrieved.

Evidence: src/response.rs `pack_enriched_context` · tests/brief.rs::enrichment_omits_oversized_brief_without_losing_retrieved_implementation

#### Scenario: Oversized brief
- **WHEN** a matching brief's text is too large for the token budget
- **THEN** the retrieved implementation is still delivered within the budget and the `brief:` line is omitted

### Requirement: Brief delivery is revalidated at the final read
Brief `search` and context SHALL re-check each candidate brief against the store when the response is assembled. A brief whose cited source was edited, or that was forgotten, between candidate selection and delivery MUST NOT be returned.

Evidence: src/brief.rs `Engine::brief_hits_in` · tests/brief.rs::forget_between_selection_and_delivery_drops_the_whole_derived_record, ::edits_during_generation_and_between_candidate_selection_and_delivery_are_revalidated

#### Scenario: Forgotten mid-request
- **WHEN** a brief is forgotten after a context query selected it but before the response is assembled
- **THEN** the response contains neither the brief nor the source that only the brief contributed

#### Scenario: Edited mid-request
- **WHEN** a cited file is replaced after a brief `search` selected its brief but before the response is assembled
- **THEN** the response has no hits

### Requirement: Generation happens only on explicit request under a profile
Foundry SHALL call a model only when a caller runs `foundry knowledge prepare --profile FILE` or asks an MCP server started with `--knowledge-profile` to prepare or maintain. Indexing, watching and searching MUST NOT generate.

Evidence: src/cli.rs `KnowledgeAction`; src/knowledge.rs `prepare` · tests/knowledge.rs::actual_cli_generates_and_reuses_an_explicit_http_profile, ::mcp_opt_in_watching_generates_changed_areas_and_delivers_exact_derived_context

#### Scenario: Prepare through the CLI
- **WHEN** a caller runs `foundry knowledge prepare --profile FILE` on a four-node plan against a reachable endpoint
- **THEN** the command prints a JSON report with `complete: true` and four calls

#### Scenario: Profile and watcher alone
- **WHEN** an MCP server is started with `--knowledge-profile` and `--watch` and no knowledge action is sent
- **THEN** the provider receives no request

### Requirement: A generation profile is strict and bounded
A profile names the workspace, model, provider, source scope, limits and a plan of nodes. It MUST be a regular file of at most 64 KiB holding strict JSON with `v` equal to 1; unknown fields and out-of-range values are refused with `knowledge_profile_invalid` before any provider call.

Evidence: src/knowledge.rs `Profile::load`, `Profile::validate` · tests/knowledge.rs::plan_validation_refuses_cycles_scope_escape_and_unbounded_work; other ranges, file size, unknown fields: no test found

#### Scenario: Output ceiling out of range
- **WHEN** a profile sets `output_tokens` to 100000, outside the allowed 128 to 8192
- **THEN** the profile is refused and no provider call is made

#### Scenario: Other limits
- **WHEN** a profile sets `max_request_bytes` outside 1024 to 131072, `max_request_tokens` outside 256 to 32768, `call_seconds` outside 1 to 300, or `cache_bytes` outside 1 MiB to 128 MiB
- **THEN** the profile is refused with `knowledge_profile_invalid`

### Requirement: A profile is bound to one workspace
A profile whose `workspace_id` differs from the store's workspace MUST be refused with `wrong_workspace`, both by `knowledge prepare` and when an MCP server starts with `--knowledge-profile`.

Evidence: src/knowledge.rs `prepare_access`; src/mcp/startup.rs `open_owner` · no test found

#### Scenario: Profile for another workspace
- **WHEN** a caller runs `foundry knowledge prepare` with a profile that names a different workspace
- **THEN** the command fails with `wrong_workspace` and no provider call is made

### Requirement: The generation endpoint must be explicit, and local unless remote is allowed
For HTTP generation the profile's `endpoint` MUST be a URL ending in `/chat/completions` with no user name, password, query or fragment. Plain HTTP is accepted only for a literal loopback address. HTTPS is accepted for loopback, or for another host only when the profile sets `allow_remote: true`.

Evidence: src/knowledge.rs `Profile::endpoint` · tests/knowledge.rs::plan_validation_refuses_cycles_scope_escape_and_unbounded_work

#### Scenario: Remote host over plain HTTP
- **WHEN** a profile names `http://example.com/v1/chat/completions`
- **THEN** the profile is refused

#### Scenario: Remote HTTPS without permission
- **WHEN** a profile names `https://example.com/v1/chat/completions` and does not set `allow_remote`
- **THEN** the profile is refused

#### Scenario: Remote HTTPS with permission
- **WHEN** the same profile sets `allow_remote: true`
- **THEN** the profile validates

### Requirement: The provider client sends only what the profile names
Foundry SHALL NOT follow redirects, use ambient proxy settings or retry a failed call by itself. A bearer token is sent only when the profile's `token_env` names an environment variable; a missing variable fails with `knowledge_credentials_missing`, an unusable value with `knowledge_credentials_invalid`.

Evidence: src/knowledge/provider.rs `HttpProvider::new` · tests/knowledge.rs::transport_failures_are_bounded_redacted_and_back_off_across_restart (redirect); credential refusals: no test found

#### Scenario: Redirect from the provider
- **WHEN** the endpoint answers a generation call with HTTP 302
- **THEN** the node stays pending and the provider receives no second request

### Requirement: The generation plan is bounded and acyclic
A plan MUST have 1 to 128 uniquely named nodes. Each node MUST select 1 to 32 source spans and may name up to eight child nodes from the plan; a node with children produces area knowledge. The child relation MUST be acyclic and at most four levels deep, or the profile is refused with `knowledge_profile_invalid`.

Evidence: src/knowledge.rs `Profile::validate` · tests/knowledge.rs::plan_validation_refuses_cycles_scope_escape_and_unbounded_work

#### Scenario: Cycle in the plan
- **WHEN** a leaf node lists the top-level area as its child
- **THEN** the profile is refused

#### Scenario: Too many nodes
- **WHEN** a plan lists more than 128 nodes
- **THEN** the profile is refused

### Requirement: Selected source must lie inside the declared scope
Every path a node selects MUST be a clean relative path that equals a `source_scope` entry or lies under one as a directory. Paths with `.`, `..`, a backslash or an empty component are refused. Source cited by a child brief MUST also be in scope, or the parent node stays pending with `knowledge_scope`.

Evidence: src/knowledge.rs `Profile::admits`, `Engine::knowledge_snapshot` · tests/knowledge.rs::plan_validation_refuses_cycles_scope_escape_and_unbounded_work; `knowledge_scope`: no test found

#### Scenario: Parent-directory escape
- **WHEN** a node selects `src/../private.rs`
- **THEN** the profile is refused

#### Scenario: Sibling directory with a shared name prefix
- **WHEN** the scope lists `src` and a node selects `src-else/private.rs`
- **THEN** the profile is refused

### Requirement: A prepare run is limited by explicit budgets
`knowledge prepare` SHALL take `--budget-seconds` (1 to 3600, default 300), `--max-calls` (1 to 128, default 8), `--request-tokens` (default 32768) and `--output-tokens` (default 16384). Out-of-range or zero values fail with `knowledge_budget_invalid`.

Evidence: src/cli.rs `KnowledgeAction::Prepare`; src/knowledge.rs `prepare_access` · tests/knowledge.rs::actual_cli_generates_and_reuses_an_explicit_http_profile (accepted values); refusals: no test found

#### Scenario: Explicit time budget accepted
- **WHEN** a caller runs `foundry knowledge prepare --profile FILE --budget-seconds 10`
- **THEN** the run proceeds and prints its report

#### Scenario: Zero calls
- **WHEN** a caller passes `--max-calls 0`
- **THEN** the command fails with `knowledge_budget_invalid`

### Requirement: Budgets are checked before each provider call
Before each call Foundry MUST check the call count, summed request tokens (its own o200k count of each request) and summed output ceilings against the budgets. A node that would exceed them stays pending with `knowledge_budget_exhausted`, uncalled.

Evidence: src/knowledge.rs `prepare_access` · tests/knowledge.rs::exact_inputs_resume_across_restart_and_only_changed_transitive_dependencies_regenerate, ::model_identity_changes_rekey_and_budget_input_and_claim_limits_refuse_before_publication

#### Scenario: Call budget smaller than the plan
- **WHEN** a four-node plan is prepared with a budget of two calls
- **THEN** the report shows two calls, two generated nodes and `complete: false`

#### Scenario: Request-token budget too small
- **WHEN** a run is given a request-token budget of 1
- **THEN** the report shows zero calls and `complete: false`

### Requirement: Generation input is bounded and never silently truncated
A node's request holds its selected spans and, for an area, its children's claims and cited spans. If that needs more than 32 spans or exceeds the profile's request byte or token limits, the node MUST stay pending with `knowledge_input_limit` and no call is made. Foundry MUST NOT shorten source to fit.

Evidence: src/knowledge.rs `Engine::knowledge_snapshot`, `Snapshot::render` · tests/knowledge.rs::model_identity_changes_rekey_and_budget_input_and_claim_limits_refuse_before_publication

#### Scenario: Selected file too large
- **WHEN** a node selects a whole file that is larger than the profile's request byte limit
- **THEN** the report shows zero calls and the node pending with reason `knowledge_input_limit`

#### Scenario: Smaller explicit span
- **WHEN** the same node is changed to select an explicit byte range that fits
- **THEN** the run completes

### Requirement: Provider replies are strictly checked
Foundry SHALL accept only a non-streaming Chat Completions reply of at most 256 KiB with exactly one choice, the profile's `model`, `finish_reason` `stop`, no tool calls, and reported completion tokens within the requested ceiling. Any other reply leaves the node pending and caches nothing.

Evidence: src/knowledge/provider.rs `HttpProvider::generate`; src/knowledge.rs `prepare_access` · tests/knowledge.rs::transport_failures_are_bounded_redacted_and_back_off_across_restart

#### Scenario: Wrong model in the reply
- **WHEN** the provider answers with a different `model` name than the profile's
- **THEN** the node is pending and `knowledge status` shows zero cache entries

#### Scenario: Reply cut off by length
- **WHEN** the provider answers with `finish_reason` `length`
- **THEN** the node is pending and nothing is cached

#### Scenario: Reply larger than 256 KiB
- **WHEN** the provider answers with a body over 256 KiB
- **THEN** the node is pending and nothing is cached

#### Scenario: Provider reports more completion tokens than requested
- **WHEN** the reply's usage reports more completion tokens than the profile's `output_tokens`
- **THEN** the node is pending and nothing is cached

### Requirement: Provider failures are named by code and never echo provider text
A provider failure SHALL be reported by a fixed code: `knowledge_provider_busy` for HTTP 429 or 5xx, `knowledge_provider_failed` for other statuses and transport errors, `knowledge_output_limit` for oversized replies, `knowledge_provider_malformed` for a wrong shape. Reports MUST NOT contain provider response text.

Evidence: src/knowledge/provider.rs `HttpProvider::generate`, `transport_error` · tests/knowledge.rs::transport_failures_are_bounded_redacted_and_back_off_across_restart

#### Scenario: Rate-limited with a revealing body
- **WHEN** the provider answers HTTP 429 with a body containing the word `secret`
- **THEN** the run report shows the node pending and does not contain that word

### Requirement: Each provider call has a deadline
Each provider call SHALL be limited to the profile's `call_seconds`. When the limit passes, Foundry closes its request, leaves the node pending and returns; it does not wait for the provider to finish.

Evidence: src/knowledge/provider.rs `HttpProvider::new`, `controlled` · tests/knowledge.rs::provider_deadline_closes_an_admitted_call_and_missing_usage_stays_unknown

#### Scenario: Provider slower than the call limit
- **WHEN** the provider takes two seconds to answer and `call_seconds` is 1
- **THEN** the run returns with `complete: false` and one call counted

### Requirement: A provider failure defers further calls for thirty seconds
After a failed or rejected call Foundry SHALL record a 30-second backoff for that provider identity in the project store, so it survives a restart. While it is active, nodes needing a call MUST stay pending with `knowledge_provider_backoff` and no request is sent. A later accepted generation clears it.

Evidence: src/knowledge/cache.rs `record_failure`, `backoff` · tests/knowledge.rs::transport_failures_are_bounded_redacted_and_back_off_across_restart

#### Scenario: Retry right after a failure
- **WHEN** a run fails on its first provider call and is repeated immediately after reopening the store
- **THEN** the second run makes zero calls

### Requirement: Generated output passes the same source checks as an imported brief
The provider's text MUST be a JSON object with exactly the brief's seven arrays, and MUST then pass the import checks of a `put`: claim limits, citation indices, identifier presence and current source hashes. Output that fails is rejected with `knowledge_output_invalid`; no brief is published and nothing is cached.

Evidence: src/knowledge.rs `Output`, `prepare_access` · tests/knowledge.rs::model_identity_changes_rekey_and_budget_input_and_claim_limits_refuse_before_publication

#### Scenario: Model names an identifier that is not in the source
- **WHEN** the provider returns a claim declaring an identifier absent from its cited spans
- **THEN** the node is pending with reason `knowledge_output_invalid` and the completion cache stays empty

### Requirement: Current and cached results are reused without calling the provider
A run SHALL report each node as `current` (an eligible brief already matches this node, configuration and children; nothing is read or called), `cached` (the completion cache holds this exact request; it is republished without a call), `generated`, or `pending` with a reason code.

Evidence: src/knowledge.rs `prepare_access`, `NodeResult` · tests/knowledge.rs::exact_inputs_resume_across_restart_and_only_changed_transitive_dependencies_regenerate

#### Scenario: Unchanged replay
- **WHEN** `knowledge prepare` is run again with nothing changed
- **THEN** the report shows `complete: true` and zero calls

#### Scenario: Source reverted to earlier content
- **WHEN** a file is edited, the plan regenerated, the file restored to its earlier bytes and the plan prepared again
- **THEN** three nodes are reported as reused from cache and zero calls are made

### Requirement: An interrupted or budget-limited run resumes from completed nodes
Nodes completed before a run stops MUST stay stored and reusable, so repeating the same command, also after a restart, calls the provider only for the nodes still missing.

Evidence: src/knowledge.rs `prepare_access` · tests/knowledge.rs::exact_inputs_resume_across_restart_and_only_changed_transitive_dependencies_regenerate, ::edit_during_generation_and_interrupted_acceptance_never_publish_stale_ancestors

#### Scenario: Resume after a partial run
- **WHEN** a four-node plan stops after two calls and is run again after the store is reopened
- **THEN** the second run makes two calls and reports two nodes reused as current

### Requirement: Area knowledge is bound to every source and child it was built from
A generated area brief SHALL record the identity of every direct and indirect child brief and depend on every child's source files. It MUST become ineligible when any of those files changes or any child is replaced by a brief with different inputs or different accepted text.

Evidence: src/knowledge.rs `Derivation`, `fingerprint`; src/brief.rs `eligible` · tests/knowledge.rs::exact_inputs_resume_across_restart_and_only_changed_transitive_dependencies_regenerate

#### Scenario: One leaf's source changes
- **WHEN** one leaf's source file is edited in a plan of two leaves, an area and a system node
- **THEN** brief `search` at once returns only the other leaf, and the next run generates three nodes and reuses one

#### Scenario: File outside the plan changes
- **WHEN** a file that no node selects is added or edited
- **THEN** the next run makes zero calls

### Requirement: An area is regenerated when a child's accepted text changes
An area's reuse MUST depend on each child's accepted claims as well as the child's inputs. If a child is regenerated with different prose, the areas above it MUST be regenerated even when the child's source later returns to bytes it had before.

Evidence: src/knowledge.rs `fingerprint`, `lineage` · tests/knowledge.rs::ancestors_bind_changed_prose_even_when_evicted_child_inputs_return_to_the_same_identity

#### Scenario: Child prose differs after the cache was purged
- **WHEN** a leaf is regenerated, the cache is purged, the leaf's source is restored and the provider now words the leaf differently
- **THEN** the run generates the leaf and both areas above it instead of reusing the old areas

### Requirement: Changing the model, recipe or selection re-keys generated knowledge
A generated brief's identity SHALL include the recipe label, node, model, artifact digest, endpoint, instructions, output ceiling and selection. Changing any of them MUST cause regeneration; restoring the earlier values allows reuse without a provider call.

Evidence: src/knowledge.rs `Profile::config_id` · tests/knowledge.rs::model_identity_changes_rekey_and_budget_input_and_claim_limits_refuse_before_publication, ::recipe_and_child_source_selection_changes_preserve_exact_plan_identity

#### Scenario: Artifact digest changed and restored
- **WHEN** the profile's artifact digest is changed, the plan prepared, the digest restored and the plan prepared again
- **THEN** the first run generates all four nodes and the second makes zero calls

#### Scenario: Recipe label changed and restored
- **WHEN** the recipe label is changed, the plan prepared, the label restored and the plan prepared again
- **THEN** the first run generates all four nodes and the second reports four nodes current with zero calls

### Requirement: A result generated from source that changed meanwhile is rejected
If a selected source file changes while the provider is working, Foundry MUST reject the returned completion with `stale_handle`, publish nothing for that node and leave it pending. Areas above it MUST NOT be published from the old result.

Evidence: src/knowledge.rs `prepare_access` · tests/knowledge.rs::edit_during_generation_and_interrupted_acceptance_never_publish_stale_ancestors, ::mcp_watcher_accepts_edits_during_http_and_rejects_the_stale_completion

#### Scenario: Edit during a call
- **WHEN** a cited file is replaced while its node's provider call is in flight
- **THEN** the report shows that node pending with reason `stale_handle` and `complete: false`

### Requirement: The run report states what was done
`knowledge prepare` SHALL print one JSON report with `complete`, `planned`, `generated`, `reused_current`, `reused_cached`, `calls`, token counters, `publication_error` and each node's state and reason. An incomplete run still prints the report, then exits with `knowledge_incomplete`.

Evidence: src/knowledge.rs `Report`; src/cli.rs `KnowledgeAction::Prepare` · tests/knowledge.rs::actual_cli_generates_and_reuses_an_explicit_http_profile; `knowledge_incomplete` exit: no test found

#### Scenario: Complete run
- **WHEN** a caller prepares a four-node plan and then prepares it again
- **THEN** both commands exit successfully with `complete: true`, the first reporting four calls and the second zero

### Requirement: Provider usage is reported separately and unknown usage stays unknown
The report SHALL keep provider-reported `observed_prompt_tokens` and `observed_completion_tokens` apart from Foundry's own `request_tokens_o200k` and `requested_output_tokens`. A call for which the provider reported no usage MUST be counted in `usage_unknown_calls`, never as zero tokens.

Evidence: src/knowledge.rs `prepare_access`, `Report` · tests/knowledge.rs::provider_deadline_closes_an_admitted_call_and_missing_usage_stays_unknown

#### Scenario: Provider omits usage
- **WHEN** the provider answers four calls without a `usage` object
- **THEN** the report shows `usage_unknown_calls: 4` and zero observed prompt tokens

#### Scenario: Call ended by its deadline
- **WHEN** a provider call is closed by its deadline
- **THEN** the report counts that call in `usage_unknown_calls`

### Requirement: An accepted brief and its cached completion commit together
Publishing a generated brief and writing its completion to the cache SHALL be one store transaction. If the process dies before that commit neither exists after restart; if it dies after, both exist and the next run reuses them.

Evidence: src/brief.rs `Engine::put_brief`; src/knowledge/cache.rs `put` · tests/knowledge.rs::process_death_keeps_cache_and_live_brief_in_the_same_transaction

#### Scenario: Killed before the first commit
- **WHEN** the process is killed just before the first generated brief commits and the store is reopened
- **THEN** `knowledge status` shows zero cache entries and the next run makes four calls for the four-node plan

#### Scenario: Killed after the first commit
- **WHEN** the process is killed just after the first generated brief commits
- **THEN** `knowledge status` shows one cache entry and the next run makes three calls

### Requirement: Knowledge runs do not complete unrelated store work
A run is complete only when every planned node is current and those briefs are published to the search index. Publishing them MUST NOT drain pending index work for unrelated source files, and MUST NOT mark semantic-retrieval work as done.

Evidence: src/knowledge.rs `prepare_access` · tests/knowledge.rs::exact_inputs_resume_across_restart_and_only_changed_transitive_dependencies_regenerate

#### Scenario: Unrelated file pending
- **WHEN** a file outside the plan has pending index work and `knowledge prepare` completes
- **THEN** the store's pending work count is the same as before the run

### Requirement: The completion cache is bounded
The completion cache SHALL hold at most the profile's `cache_bytes` and 4096 entries, evicting entries to stay within both. Lowering `cache_bytes` trims it on the next run without a provider call. Eviction MUST NOT remove current briefs. A completion larger than the cap fails with `knowledge_cache_full`.

Evidence: src/knowledge/cache.rs `put`, `reserve`, `trim` · tests/knowledge.rs::bounded_cache_evicts_completed_history_and_retains_current_no_call_replay; `knowledge_cache_full`: no test found

#### Scenario: Cap lowered
- **WHEN** a plan of 72 nodes has been generated and the profile's cache cap is then lowered to 1 MiB
- **THEN** the next run makes zero calls and `knowledge status` reports fewer than 72 entries within 1 MiB

#### Scenario: Replay after eviction
- **WHEN** the same plan is prepared again after the store is reopened
- **THEN** the run completes with zero calls

### Requirement: Knowledge status reports cache and pending work
`foundry knowledge status` SHALL print JSON with a `cache` object (`bytes`, `entries`, any active `backoff`) and a `pending` object describing outstanding knowledge work, including `paths` and `reconcile_required`.

Evidence: src/knowledge/cache.rs `Engine::knowledge_status` · tests/knowledge.rs::bounded_cache_evicts_completed_history_and_retains_current_no_call_replay

#### Scenario: After a complete run
- **WHEN** a caller reads knowledge status after a 72-node plan completes
- **THEN** the cache reports 72 entries

### Requirement: Purging the cache keeps current briefs
`foundry knowledge purge-cache` SHALL delete every cached completion and any recorded backoff, and print `removed_entries` and `removed_bytes`. It MUST NOT delete current briefs.

Evidence: src/knowledge/cache.rs `Engine::knowledge_purge_cache` · tests/knowledge.rs::forgetting_a_child_removes_memoized_copies_and_generated_ancestors_atomically

#### Scenario: Purge then prepare
- **WHEN** a caller purges the cache after a complete four-node run and prepares the same plan again
- **THEN** the purge reports four removed entries and the run makes zero calls

### Requirement: Knowledge controls on the MCP server require the knowledge-profile flag
An MCP server SHALL offer knowledge controls only when started with `--knowledge-profile FILE`, loaded once at startup. Only then does the `index` schema list `knowledge` and the `context` schema list `include_briefs`; without the flag, using either MUST be refused with `unsupported_mode`.

Evidence: src/mcp/tools.rs `new`, `index`, `context` · tests/knowledge.rs::mcp_opt_in_watching_generates_changed_areas_and_delivers_exact_derived_context; refusals without the flag: no test found

#### Scenario: Flag present
- **WHEN** a client lists tools on a server started with `--knowledge-profile`
- **THEN** the `context` tool's input schema includes `include_briefs`

#### Scenario: Flag absent
- **WHEN** a client calls `context` with `include_briefs: true` on a server started without the flag
- **THEN** the call is refused with `unsupported_mode`

### Requirement: The index tool's knowledge argument prepares, maintains or pauses generation
With `--knowledge-profile`, `index` with `knowledge` set to `prepare` SHALL start one bounded pass, `maintain` continuous maintenance, and `pause` stops admitting calls. Each returns maintenance status at once. `knowledge` MUST be the only argument; other values are invalid.

Evidence: src/mcp/tools.rs `index`; src/knowledge/maintenance.rs `Maintenance::start` · tests/knowledge.rs::mcp_opt_in_watching_generates_changed_areas_and_delivers_exact_derived_context; argument refusals: no test found

#### Scenario: Maintain generates the plan
- **WHEN** a client sends `index` with `{"knowledge": "maintain"}` for a four-node plan
- **THEN** `status` reaches maintenance state `waiting` with four calls in completed passes

#### Scenario: Knowledge combined with another argument
- **WHEN** a client sends `index` with both `knowledge` and `root`
- **THEN** the call is refused as an invalid argument

### Requirement: Continuous maintenance follows accepted source changes
Continuous maintenance SHALL wait when caught up and resume when the store accepts a source change, regenerating only what the change affects. Starting the server with `--knowledge-maintain`, which requires `--knowledge-profile`, begins it at startup; the mode is not remembered across restarts.

Evidence: src/knowledge/maintenance.rs `drive`, `wait_changes`; src/mcp/startup.rs `open_owner` · tests/knowledge.rs::mcp_opt_in_watching_generates_changed_areas_and_delivers_exact_derived_context

#### Scenario: Edit on disk under a watching server
- **WHEN** maintenance is caught up on a watching server and one leaf's source file is edited on disk
- **THEN** `status` returns to `waiting` with the last run reporting three generated nodes

#### Scenario: Restart with current results
- **WHEN** the server is restarted with `--knowledge-maintain` and nothing has changed
- **THEN** `status` shows maintenance `waiting` with zero calls in completed passes

### Requirement: Maintenance works within a fixed per-minute allowance
Within each 60-second window of one server process, maintenance SHALL admit at most 8 provider calls, 32768 request tokens and 16384 requested output tokens. When that is used up, continuous maintenance waits in state `budget_wait`. Pausing and resuming MUST NOT reset it; a new server process starts fresh.

Evidence: src/knowledge/maintenance.rs `LIMITS`, `WINDOW`, `wait_budget` · tests/knowledge.rs::mcp_admission_window_survives_pause_resume_and_restart_reuses_eight_completed_nodes

#### Scenario: Nine nodes, eight calls
- **WHEN** continuous maintenance runs a nine-node plan
- **THEN** `status` shows `budget_wait` after eight provider calls

#### Scenario: Pause and resume inside the window
- **WHEN** the client pauses and resumes maintenance while it is in `budget_wait`
- **THEN** no further provider call is made in that window

#### Scenario: New server process
- **WHEN** the server is restarted with maintenance enabled
- **THEN** it makes the one remaining call and reports eight nodes reused as current

### Requirement: Pause lets the admitted call finish and keeps completed results
After `pause`, a provider call already admitted SHALL finish and its result be published if its sources are still current. No further call is admitted, `status` reaches `paused`, and remaining work stays pending. Resuming MUST reuse completed results.

Evidence: src/knowledge/maintenance.rs `Maintenance::pause`, `Background::admit` · tests/knowledge.rs::mcp_pause_finishes_one_inflight_call_and_resume_keeps_completed_results

#### Scenario: Pause during the first call
- **WHEN** a client pauses while the first of four provider calls is in flight and the call then returns
- **THEN** `status` shows `paused` with one cache entry and exactly one provider call made

#### Scenario: Resume
- **WHEN** the client then sends `{"knowledge": "maintain"}`
- **THEN** maintenance finishes with four provider calls in total

### Requirement: A provider or input failure pauses maintenance with a named reason
When a pass ends with a provider, output, input or profile failure, continuous maintenance SHALL stop in state `paused` with the failure code in `reason` and `continuous: false`, and MUST make no further calls until a client resumes it, even if a later node in that pass exhausted the allowance. Earlier results stay stored.

Evidence: src/knowledge/maintenance.rs `drive` · tests/knowledge.rs::mcp_provider_failure_pauses_even_when_later_nodes_exhaust_the_window

#### Scenario: Invalid output on the eighth call
- **WHEN** the provider returns invalid output on the eighth call of a nine-node plan
- **THEN** `status` shows `paused`, reason `knowledge_output_invalid`, `continuous: false` and seven cache entries

### Requirement: Missing or changing source makes maintenance wait, not fail
When a pass is incomplete only because a selected source is missing, a source changed during generation or a brief revision conflicted, continuous maintenance SHALL wait for the next accepted source change without polling the store. A `prepare` action wakes it for one more pass.

Evidence: src/knowledge/maintenance.rs `drive`, `wait_changes` · src/knowledge/maintenance.rs::missing_sources_wait_without_store_polling_and_prepare_resumes_a_waiting_driver

#### Scenario: Selected source not indexed
- **WHEN** continuous maintenance starts for a plan whose selected file is not in the store
- **THEN** `status` shows `waiting` and no provider call is made

#### Scenario: Prepare while waiting
- **WHEN** a client then sends `{"knowledge": "prepare"}`
- **THEN** maintenance runs one more pass and stops with reason `not_found`

### Requirement: Foreground requests stay served while generation is in flight
Maintenance's provider calls MUST NOT hold the store or the request slot: tool calls are answered and the watcher accepts edits while a call is blocked. A new call is admitted only after 500 ms without tool calls other than `status`, and not while watched edits wait.

Evidence: src/knowledge/maintenance.rs `Background::admit` · tests/knowledge.rs::mcp_pause_finishes_one_inflight_call_and_resume_keeps_completed_results, ::mcp_watcher_accepts_edits_during_http_and_rejects_the_stale_completion

#### Scenario: Context during a blocked provider call
- **WHEN** a client calls `context` while the provider is holding a generation request open
- **THEN** the `context` call returns the requested source without waiting for the provider

#### Scenario: Edit accepted during a provider call
- **WHEN** a watched file is edited while a provider call that cites it is in flight
- **THEN** `context` returns the new file content before the provider answers, and the briefs stored afterwards depend on the new content hash

### Requirement: Generation and embedding share one background admission
Knowledge generation and semantic embedding work SHALL share one background admission on the MCP server, so they do not run model work at the same time. Work that has to wait MUST be kept, not dropped.

Evidence: src/mcp/owners.rs `try_model` · src/mcp.rs::knowledge_and_semantic_maintenance_share_admission_without_losing_embedding_work

#### Scenario: Embedding requested while generation holds admission
- **WHEN** semantic preparation is started while knowledge generation holds the background admission
- **THEN** embedding starts only after generation releases it and then completes all of its inputs

### Requirement: Shutdown does not wait for the provider
When the MCP server shuts down during a provider call it MUST cancel the call, discard the uncommitted result and release the store without waiting for the provider. The interrupted work MUST remain pending for a later run.

Evidence: src/knowledge/maintenance.rs `Maintenance::cancel`; src/knowledge/provider.rs `controlled` · tests/knowledge.rs::mcp_shutdown_closes_generation_without_waiting_for_external_compute

#### Scenario: Provider still computing at shutdown
- **WHEN** the client disconnects while the provider needs four more seconds to answer
- **THEN** the store can be reopened within two seconds, `knowledge status` shows zero cache entries and knowledge work is still reported as required

### Requirement: The status tool reports knowledge maintenance
With `--knowledge-profile`, the `status` tool SHALL include a `knowledge` object: `cache` and `pending` as in `knowledge status`, and a `maintenance` object with `state`, `continuous`, `reason`, `last_run`, `completed_pass_usage` and window spend and limits. A `status` call MUST NOT delay or start generation.

Evidence: src/mcp/tools.rs `status`; src/knowledge/maintenance.rs `Maintenance::status` · tests/knowledge.rs::mcp_opt_in_watching_generates_changed_areas_and_delivers_exact_derived_context

#### Scenario: Status after catching up
- **WHEN** a client calls `status` after maintenance has processed a four-node plan
- **THEN** `knowledge.maintenance.state` is `waiting`, `completed_pass_usage.calls` is 4 and `knowledge.pending.paths` is 0

#### Scenario: Repeated status calls
- **WHEN** a client calls `status` several times while maintenance is caught up
- **THEN** the provider receives no additional request

#### Scenario: Maintenance states
- **WHEN** a client reads `knowledge.maintenance.state`
- **THEN** the value is one of `paused`, `running`, `generating`, `waiting`, `budget_wait`, `resource_wait`, `pausing`, `stopped` or `cancelled`

### Requirement: Derived context over MCP comes from the primary root only
With `--knowledge-profile`, `context` with `include_briefs: true` SHALL follow the same delivery rules as the CLI flag on both the stdio and shared HTTP transports, taking briefs only from the primary root. If the request's `roots` leave out the primary root, or it is not serving, the call MUST be refused with `unsupported_mode`.

Evidence: src/mcp/tools.rs `context`, `context_roots` · tests/knowledge.rs::shared_http_delivers_primary_derived_context_across_roots_and_stops_cleanly

#### Scenario: Primary plus a reference root
- **WHEN** a client on the shared HTTP transport calls `context` with `include_briefs: true` across the primary and a reference root
- **THEN** the response contains a `brief:` line, the cited source text and the reference root's label

#### Scenario: Primary root excluded
- **WHEN** the same call restricts `roots` to the reference root
- **THEN** the call returns an error

### Requirement: Asking for derived context never starts generation
A `context` call with `include_briefs: true` MUST NOT enroll source for generation or call the provider. When no brief exists yet the call SHALL still succeed within its token budget. A non-boolean `include_briefs` is an invalid argument.

Evidence: src/mcp/tools.rs `context` · tests/mcp.rs::connect_generated_argv_serves_fallback_and_knowledge_without_generation; non-boolean refusal: no test found

#### Scenario: Nothing generated yet
- **WHEN** a client calls `context` with `include_briefs: true` on a server whose profile has never been prepared
- **THEN** the call succeeds within its token budget and the provider endpoint receives no connection

### Requirement: A profile may select an owned local worker instead of an endpoint
A profile MAY carry a `local` object to generate in Foundry's own worker process under the same budgets, checks and cache. It MUST then leave `endpoint` empty, `allow_remote` false, `token_env` unset and `local.development` true, or it is refused with `knowledge_profile_invalid`.

Evidence: src/knowledge.rs `Profile::validate`; src/knowledge/local/mod.rs `Config::validate` · tests/knowledge.rs::local_worker_enforces_os_denials_and_reuses_source_bound_outputs (Linux-only); refusals: no test found

#### Scenario: Local profile that also names an endpoint
- **WHEN** a profile carries both a `local` object and a non-empty `endpoint`
- **THEN** `knowledge prepare` refuses it with `knowledge_profile_invalid`

#### Scenario: Local generation is reused like HTTP generation
- **WHEN** a plan is prepared through a local worker and prepared again unchanged
- **THEN** the second run makes zero calls

### Requirement: An unsupported local device or memory profile is refused before anything is loaded
Foundry SHALL run a local profile only where it can enforce the selected limits: on Linux the CPU device with `hard_address_space` memory enforcement, on macOS `supervised_footprint`. Any other combination MUST be refused with `knowledge_isolation_unavailable` before the worker or model file is read, with no unconfined fallback.

Evidence: src/knowledge/local/mod.rs `Config::platform` · tests/knowledge.rs::local_unsupported_gpu_and_memory_profiles_refuse_without_loading_artifacts (Linux-only)

#### Scenario: Metal device requested on Linux
- **WHEN** a Linux host prepares a profile whose local device is `metal` and whose model file does not exist
- **THEN** the refusal is `knowledge_isolation_unavailable` and no worker is launched

### Requirement: A bad local artifact is refused once per run
If the worker executable or model file does not match its pinned digest, the node SHALL stay pending with `knowledge_artifact_invalid`, and the same refusal MUST be returned for the run's remaining nodes without re-reading the files. A new run tries again.

Evidence: src/knowledge/local/mod.rs `Session::prepare` · tests/knowledge.rs::local_artifact_failure_is_not_repeated_for_every_selected_node, ::local_worker_memory_limit_and_invalid_artifacts_preserve_pending_work (Linux-only)

#### Scenario: Model file does not match its digest
- **WHEN** a local profile's model file has different bytes than the pinned digest and a plan is prepared
- **THEN** the nodes are pending with reason `knowledge_artifact_invalid` and no brief is stored

#### Scenario: File repaired during the same run
- **WHEN** the model file is corrected while that run is still going
- **THEN** the run keeps reporting `knowledge_artifact_invalid`, and a new run verifies the file and proceeds

### Requirement: A failed local call publishes nothing
A local worker call that fails MUST publish no brief and leave the node pending. Token usage the worker reported before failing is kept in the report; usage it could not report MUST be counted as unknown, not as zero.

Evidence: src/knowledge.rs `prepare_access` · tests/knowledge.rs::failed_local_computation_keeps_bounded_usage_without_publishing_a_brief (Linux-only)

#### Scenario: Worker fails mid-call with usage
- **WHEN** the local worker reports a failed computation together with its token usage
- **THEN** the report shows one call, zero generated nodes, the reported token counts and zero unknown-usage calls, and brief `search` returns nothing

#### Scenario: Worker fails with unusable usage
- **WHEN** the local worker fails and its usage report is invalid
- **THEN** the report counts the call in `usage_unknown_calls` and brief `search` returns nothing
