# usage-and-receipts Specification

## Purpose
This capability covers what Foundry says about its own output and about the model usage a host reports. It limits how many tokens the MCP server may deliver, writes optional private diagnostics about how a response was assembled, defines the receipt format for one model request, and provides three offline `foundry usage` commands that total receipts, import a host's session record and account for declared task attempts. Every report states what it did not observe, so a delivered-token figure is never presented as provider cost or as a saving. History and rationale: [adapter economics contract](../../../specs/003-agent-retrieval-context/contracts/adapter-economics.md), [003](../../../specs/003-agent-retrieval-context/spec.md), [009](../../../specs/009-optional-semantic-retrieval/spec.md), [011](../../../specs/011-outcome-token-economics/spec.md).

## Requirements

### Requirement: Budget policy file
`foundry mcp --budget FILE` SHALL read a budget policy: a JSON object `{"foundry_budget": {"v": 1, ...}}`. The policy MAY set `max_context_tokens` (the context ceiling, 1 to 32768) and `session_context_tokens` (the session allowance, a positive integer). Without a file, or with only `v`, the ceiling SHALL be 32768 tokens and there SHALL be no session allowance.

Evidence: src/config.rs `BudgetConfig::from_object`, `BudgetConfig::default` · tests/mcp.rs::budget_config_strictness

#### Scenario: A policy with only a version is the default policy
- **WHEN** the server is started with a budget file containing `{"foundry_budget":{"v":1}}`
- **THEN** it behaves as if no budget file was given: a 32768-token ceiling and no session allowance

### Requirement: Budget policy values are checked strictly
Foundry counts tokens with one fixed tokenizer, `o200k_base`. A budget policy MUST be refused when it names another `tokenizer_id`, gives a value as `null`, sets a ceiling outside 1 to 32768, or carries host-request fields under `scope: "delivery"`. Foundry has no estimated fallback tokenizer.

Evidence: src/config.rs `BudgetConfig::from_object` · tests/mcp.rs::budget_config_strictness, ::budget_config_refuses_host_request_in_delivery_scope_even_when_null

#### Scenario: An unknown tokenizer is refused
- **WHEN** the budget file sets `tokenizer_id` to anything other than `o200k_base`
- **THEN** the policy is refused and the server does not start with it

#### Scenario: A null or out-of-range value is refused
- **WHEN** the budget file sets `session_context_tokens` to `null`, or `max_context_tokens` above 32768
- **THEN** the policy is refused

### Requirement: Budget policy file limits
The budget policy reader SHALL refuse a file larger than 64 KiB, a file whose top level is not exactly one `foundry_budget` object, a `v` other than 1, and any field name it does not know.

Evidence: src/config.rs `BudgetConfig::parse`, `BudgetConfig::from_object`; src/adapter_cli.rs `read_budget` · no test found

#### Scenario: An unknown field is refused
- **WHEN** the budget file contains a field such as `"max_tokens"` that the policy does not define
- **THEN** `foundry mcp` exits with an error naming the unknown field

### Requirement: Whole-request budgets are refused at startup
The MCP server controls only what it delivers, not the host's whole model request. `foundry mcp` MUST refuse a policy with `scope: "host_request"` with the error code `budget_scope_unsupported` and exit code 2, on both transports, before it opens or creates a store. It MUST NOT fall back to a delivery cap.

Evidence: src/config.rs `BudgetConfig::require_delivery` · tests/mcp.rs::host_request_budget_is_refused_by_both_startup_paths_before_any_store_access

#### Scenario: A host-request policy stops the server
- **WHEN** `foundry mcp --root DIR --budget FILE` is run, over stdio or streamable HTTP, with a policy whose scope is `host_request`
- **THEN** the command exits 2, standard error carries `{"code":"budget_scope_unsupported",...}`, standard output is empty and no store directory exists

### Requirement: Effective budget
Every budgeted tool call (`search`, `context`, `retrieve`, `references`, `diff_impact`, `memory` search) SHALL return one text block within the effective budget: the smallest of the caller's `tokens` request, the context ceiling and the remaining session allowance.

Evidence: src/mcp.rs `Shared::reserve_effective` · tests/mcp.rs::every_delivery_names_the_boundary_that_limited_its_budget, ::a_launched_server_enforces_the_budget_policy_handed_over_by_connect

#### Scenario: The ceiling limits the largest request
- **WHEN** the server was launched with a policy setting a 400-token ceiling and a caller asks `context` for 32768 tokens
- **THEN** the delivered text block counts at most 400 tokens

### Requirement: The response header names the bound that set the budget
The response header SHALL report the effective budget as `budget:<n>`, with the suffix `(ceiling)` when the context ceiling set it and `(session)` when the session allowance set it. When the caller's request equals another bound, the header SHALL show the request, with no suffix.

Evidence: src/response.rs `BudgetLimiter`; src/mcp.rs `Shared::reserve_effective` · tests/mcp.rs::every_delivery_names_the_boundary_that_limited_its_budget

#### Scenario: The ceiling limits a larger request
- **WHEN** the policy sets a 1024-token ceiling and a caller asks for 2000 tokens
- **THEN** the header reads `budget:1024(ceiling)`

#### Scenario: A request equal to the ceiling is reported as the request
- **WHEN** the policy sets a 1024-token ceiling and a caller asks for exactly 1024 tokens
- **THEN** the header reads `budget:1024` with no suffix

#### Scenario: The remaining allowance limits a request
- **WHEN** the policy sets a 700-token session allowance and a caller asks `retrieve` for 2000 tokens after one earlier delivery
- **THEN** the header reads `budget:<remaining>(session)`, where the remainder is 700 minus the tokens of the earlier delivery

#### Scenario: The command line uses the request
- **WHEN** a caller runs `foundry search QUERY --tokens 600`
- **THEN** the header contains `budget:600` with no suffix

### Requirement: The session allowance is charged the counted delivery
A session is one MCP connection: the stdio connection, or one streamable-HTTP session id. Each successful delivery SHALL reduce the session allowance by exactly the token count of its text block. The total delivered to a session MUST NOT exceed its allowance.

Evidence: src/mcp/tools.rs `deliver_inner`; src/mcp.rs `Shared::charge` · tests/mcp.rs::every_delivery_names_the_boundary_that_limited_its_budget, ::session_allowance_exhaustion_refuses_before_dispatch

#### Scenario: Search draws on the allowance too
- **WHEN** a session with a 700-token allowance runs `search` and then `retrieve` with a larger request
- **THEN** the `retrieve` header reports a session-limited budget of 700 minus the tokens `search` delivered

#### Scenario: Deliveries never exceed the allowance
- **WHEN** a session with a 600-token allowance repeats `context` calls until one is refused
- **THEN** the token counts of all delivered text blocks sum to 600 or less

### Requirement: One charge per response
A response that cites several roots, uses the optional semantic lane or includes task evidence SHALL be charged once, by the token count of its text block.

Evidence: src/mcp/tools.rs `deliver_inner` · tests/multiroot.rs::one_context_cites_two_roots_under_one_budget_and_one_charge, tests/neural_retrieval.rs::semantic_deliveries_charge_the_session_allowance_exactly_their_counted_tokens, tests/task_retrieval.rs::mcp_task_retrieval_refunds_refusals_and_charges_all_delivered_tokens

#### Scenario: A two-root context response
- **WHEN** a session with an allowance receives one `context` response citing two roots and then makes an oversized request
- **THEN** the next header reads `budget:<allowance minus that one response's tokens>(session)`

### Requirement: An exhausted allowance is a named refusal
When the session allowance cannot fit a response, the call MUST be refused with the error code `budget_exhausted`, marked not retryable. The message SHALL say the call was `limited by session_allowance` and SHALL give a minimum token count that is enough under any of the three bounds.

Evidence: src/mcp/tools.rs `deliver_inner` · tests/mcp.rs::an_exhausted_session_allowance_is_refused_by_name_and_never_charged, ::a_refusal_hint_stays_sufficient_when_the_limiting_boundary_changes_on_retry

#### Scenario: The allowance runs out
- **WHEN** a session keeps calling `context` after its allowance can no longer hold a response header
- **THEN** the call returns an error with code `budget_exhausted` and `retryable: false`

### Requirement: A spent allowance refuses before any retrieval work
When nothing remains of the session allowance, the server SHALL refuse the call before doing any retrieval work, and its message SHALL give an outcome-free minimum: the operation's packing floor, or 32768 for a whole-or-nothing outline whose size depends on the source.

Evidence: src/mcp/tools.rs `deliver_inner` · tests/mcp.rs::a_zero_allowance_refusal_names_the_session_bound_and_a_sufficient_minimum, ::a_zero_allowance_references_refusal_advertises_the_conservative_floor

#### Scenario: Another call holds the whole allowance
- **WHEN** one in-flight `retrieve` has reserved the entire allowance and a second valid `search` or `references` call arrives on the same session
- **THEN** the second call is refused with `budget_exhausted` and a message containing `limited by session_allowance` and a minimum

#### Scenario: The advertised minimum works
- **WHEN** the refused `search` is retried with the minimum from the refusal after the first call has finished
- **THEN** it succeeds within that minimum

#### Scenario: An outline cannot predict its size
- **WHEN** a `retrieve` outline request arrives while another call holds the whole allowance
- **THEN** it is refused with `budget_exhausted` and a minimum of 32768 tokens

### Requirement: Refused calls are never charged
Each tool call SHALL reserve its effective budget once and settle it once. A call that ends in any refusal (exhausted allowance, budget too small, server busy, engine error, deadline or cancellation) MUST return its whole reservation, leaving the allowance as it was.

Evidence: src/mcp.rs `Shared::refund` · tests/mcp.rs::an_exhausted_session_allowance_is_refused_by_name_and_never_charged, ::barrier_released_same_session_calls_leave_the_exact_remaining_allowance

#### Scenario: Repeating a refused call changes nothing
- **WHEN** a call is refused with `budget_exhausted` and the same call is sent again
- **THEN** the second refusal is identical to the first

#### Scenario: A busy refusal is refunded
- **WHEN** two `context` calls arrive together on one session with a 700-token allowance, one is delivered and the other is refused as `busy`
- **THEN** the next oversized request reports a session-limited budget of exactly 700 minus the one delivery's tokens

### Requirement: Concurrent calls cannot overdraw the allowance
The server SHALL compute and reserve the effective budget in one step, so calls that arrive together on one session never reserve more than the allowance between them.

Evidence: src/mcp.rs `Shared::reserve_effective` · src/mcp.rs (tests)::concurrent_reservations_never_exceed_the_allowance_and_settle_exactly

#### Scenario: Simultaneous calls share what remains
- **WHEN** several calls are released at the same moment on a session whose allowance cannot cover all of them
- **THEN** the budgets granted to those calls sum to no more than the allowance, and the rest are refused

### Requirement: Allowances belong to one session
Each session SHALL have its own allowance, starting full. One session's use or exhaustion MUST NOT change another's. The allowance is not stored: a new session starts full again. A delivery whose response the client never read SHALL stay charged.

Evidence: src/mcp.rs `Shared::reserve_effective`, `Shared::session_key` · tests/mcp.rs::http_sessions_have_independent_allowances_and_a_lost_delivery_stays_charged

#### Scenario: A second session is unaffected
- **WHEN** one streamable-HTTP session has exhausted its allowance and a new session is opened on the same server
- **THEN** the new session receives deliveries up to a full allowance while the first stays refused with `budget_exhausted`

#### Scenario: A lost response still counts
- **WHEN** a client sends a `context` call and disconnects without reading the response
- **THEN** that session's later deliveries total less than a clean session's by about the lost delivery

### Requirement: Deliveries carry no delivery identifier
A delivered text block MUST NOT contain a per-delivery identifier (`context_id`) or a budget-scope field. The only budget facts in the counted text are the `budget:<n>` header value and its suffix.

Evidence: src/response.rs (header rendering) · tests/mcp.rs::context_delivery_is_exactly_budgeted_without_a_delivery_id

#### Scenario: A context response has no delivery id
- **WHEN** a caller requests `context` at any budget from 64 to 32768 tokens
- **THEN** the text block counts within that budget and contains neither `context_id` nor `budget_scope`

### Requirement: Retrieval traces are opt-in and written to a new directory
A retrieval trace is a private diagnostic record of how one response was assembled. Traces SHALL be written only when `--retrieval-trace-dir DIR` is given to `foundry mcp` or `foundry context`. `DIR` MUST NOT exist yet: an existing path is refused, so one run never adds to another.

Evidence: src/retrieval_trace.rs `TraceSink::create` · src/retrieval_trace.rs (tests)::bounded_traces_are_explicitly_incomplete_and_runs_never_overwrite

#### Scenario: An existing directory is refused
- **WHEN** `foundry context QUERY --retrieval-trace-dir DIR` names a directory that already exists
- **THEN** the command fails and writes nothing into that directory

### Requirement: One trace record per traced MCP call
A traced MCP server SHALL write one JSON file for each budgeted tool call, refused calls included. The record SHALL hold the operation name, the trace events and the exact tool result the server returned. The events SHALL include a `request` event with the request id.

Evidence: src/mcp/tools.rs `deliver`; src/retrieval_trace.rs `TraceSink::save` · tests/mcp.rs::retrieval_trace_preserves_mcp_text_and_records_the_actual_result_and_request_id

#### Scenario: A successful call is recorded
- **WHEN** a traced server answers one `context` call
- **THEN** the trace directory holds one file whose `outcome` equals the returned tool result and whose events include a `request` event with a request id

#### Scenario: A refused call is recorded too
- **WHEN** the same traced server then refuses a `context` call that asked for 1 token
- **THEN** the trace directory holds a second file whose `outcome` equals that refusal

### Requirement: A trace record does not claim the host used the text
Each trace record SHALL state `boundary: "foundry_delivery"` and `host_consumption: "unknown"`. It records what the server returned; it MUST NOT be presented as evidence that the host or the model read or used that text.

Evidence: src/retrieval_trace.rs `TraceSink::save` · tests/mcp.rs::retrieval_trace_preserves_mcp_text_and_records_the_actual_result_and_request_id

#### Scenario: Host consumption is marked unknown
- **WHEN** a traced server writes a record for a `context` call
- **THEN** the record's `host_consumption` is `unknown`

### Requirement: Tracing never changes what is delivered
Turning tracing on MUST NOT change any byte or token of the delivered text. Selection and packing never read trace records.

Evidence: src/control.rs `Control::with_trace` · tests/mcp.rs::retrieval_trace_preserves_mcp_text_and_records_the_actual_result_and_request_id, tests/response.rs::a_full_trace_stays_bounded_and_changes_no_packing; docs/validation.md "T005 current G2 baseline and trace parity — 2026-11-11"

#### Scenario: Traced and untraced text match
- **WHEN** the same `context` query is run once through `foundry context` without tracing and once through a traced MCP server over the same store
- **THEN** the two delivered texts are byte-identical

### Requirement: Trace events show where selection lost a candidate
Selection events in a trace SHALL distinguish a candidate that was kept (`kept`) from one cut by the per-file cap (`per_file_cap`). A candidate whose source changed after indexing SHALL be recorded as `stale`, so it is not mistaken for one that was never found.

Evidence: src/store.rs, src/store/context.rs (`selection`, `validation`, `packing_input` events) · tests/core.rs::retrieval_trace_distinguishes_selection_caps_from_anchored_packing_omissions

#### Scenario: A per-file cap is visible
- **WHEN** a traced `context` query matches more units in one file than selection admits
- **THEN** the trace has an event with outcome `per_file_cap` and events with outcome `kept` for the admitted units

#### Scenario: A stale candidate is attributed to validation
- **WHEN** a source file changes after indexing and a traced `context` query matches it before a refresh
- **THEN** the trace has an event with outcome `stale`

### Requirement: Trace events show what packing did with a candidate
Packing events SHALL record the form delivered (`verbatim`, `excerpt` or a one-line form) and, for a dropped or shortened candidate, the reason (`duplicate` or `budget`). A candidate left out because the query named a specific definition SHALL carry the reason `anchored_selection`, never `budget`.

Evidence: src/response.rs (`packing` events) · tests/response.rs::packing_decisions_trace_forms_reasons_and_bounds, ::anchored_exclusion_is_traced_as_selection_never_budget

#### Scenario: A candidate dropped for budget
- **WHEN** a traced response cannot fit a candidate within its budget
- **THEN** the trace has a `packing` event for it with outcome `dropped` and reason `budget`

#### Scenario: A candidate excluded by a named definition
- **WHEN** a traced query names a defined identifier and other candidates are left out in favor of that definition
- **THEN** their events have outcome `dropped` and reason `anchored_selection`

### Requirement: A trace that fills up says so
One request's trace SHALL hold at most 8192 events and 2 MiB of event data. When either bound is reached the trace MUST stop accepting events and report `truncated: true`, so an incomplete trace is never mistaken for a complete one.

Evidence: src/retrieval_trace.rs `RetrievalTrace::record` · src/retrieval_trace.rs (tests)::bounded_traces_are_explicitly_incomplete_and_runs_never_overwrite, tests/response.rs::a_full_trace_stays_bounded_and_changes_no_packing

#### Scenario: Too many events
- **WHEN** a traced request produces more than 8192 events
- **THEN** its record holds 8192 events and `"truncated": true`

### Requirement: Trace files are private
On Unix the trace directory SHALL be created with owner-only access (mode 0700) and each record file with owner-only read and write (mode 0600). Each record SHALL be a new file; an existing file MUST NOT be overwritten.

Evidence: src/retrieval_trace.rs `TraceSink::create`, `TraceSink::save` · src/retrieval_trace.rs (tests)::bounded_traces_are_explicitly_incomplete_and_runs_never_overwrite

#### Scenario: Permissions of a trace run
- **WHEN** a traced command writes its first record
- **THEN** the directory has mode 0700 and the record file has mode 0600

### Requirement: Trace run limits and write failures
One trace directory SHALL accept at most 4096 records and 256 MiB in total, and no record over 4 MiB. When the MCP server cannot write a record it SHALL print `retrieval_trace_unavailable: run is incomplete` to standard error and return the tool result unchanged; the allowance already settled for that call stays as it was.

Evidence: src/retrieval_trace.rs `TraceSink::save`; src/mcp/tools.rs `deliver` · no test found

#### Scenario: The run limit is reached on a server
- **WHEN** a traced MCP server has already written 4096 records and answers another call
- **THEN** the caller receives the normal tool result and standard error carries `retrieval_trace_unavailable: run is incomplete`

### Requirement: The command-line context trace
`foundry context QUERY --retrieval-trace-dir DIR` SHALL write one record whose `outcome` is `status: "success"` with the printed text, its token count and its SHA-256, or `status: "error"` with the bounded error.

Evidence: src/cli.rs (`Command::Context`) · tests/retrieval_attribution.rs::repository_development_attribution (ignored in ordinary runs); docs/validation.md "Retrieval execution — 2026-10-09 (partial milestone)"

#### Scenario: One record per command
- **WHEN** `foundry context QUERY --tokens 2048 --retrieval-trace-dir DIR` succeeds
- **THEN** `DIR` holds one file whose `outcome.text` equals the bytes printed on standard output

### Requirement: Receipt format
A receipt is one JSON object recording what a provider reported for one model request. A version 1 receipt SHALL carry `v: 1`, the identifiers `session_id`, `request_id`, `adapter_id` and `model_id`, and an `outcome` of `complete`, `failed` or `unknown`. Token counts, cost, `context_ids` and an `observation` are optional.

Evidence: src/receipts.rs `Receipt::parse`, `Receipt::to_json` · tests/mcp.rs::receipts_validate_dedup_and_conflict

#### Scenario: A full receipt is accepted
- **WHEN** a line with the four identifiers, token counts, a complete cost and `"outcome":"complete"` is given to `foundry usage summarize`
- **THEN** it is counted as a receipt and its tokens appear in the totals

### Requirement: Receipts hold counters and identities only
The receipt reader MUST refuse a receipt with a field it does not know, and one with an optional field given as `null`: an unknown count is written by leaving the field out. A receipt therefore has no place for prompt text, source text or keys.

Evidence: src/receipts.rs `Receipt::parse`, `optional` · tests/mcp.rs::receipts_validate_dedup_and_conflict, ::receipts_refuse_explicit_nulls_and_non_uuid_delivery_ids

#### Scenario: An extra field is refused
- **WHEN** a receipt line contains an extra field such as `"prompt"`
- **THEN** the line is not accepted as a receipt and adds nothing to the totals

#### Scenario: A null count is refused
- **WHEN** a receipt line sets `"input_tokens": null`
- **THEN** the line is not accepted as a receipt

### Requirement: Receipt token and cost consistency
`input_tokens` in a receipt includes cached input, so `cached_input_tokens` MUST NOT exceed it. Cost SHALL be given as all three of `cost_microunits`, `currency` and `cost_basis`, or not at all. A receipt breaking either rule MUST be refused.

Evidence: src/receipts.rs `Receipt::parse` · tests/mcp.rs::receipts_validate_dedup_and_conflict

#### Scenario: Cached input larger than input
- **WHEN** a receipt line has `input_tokens: 5` and `cached_input_tokens: 6`
- **THEN** the line is not accepted as a receipt

#### Scenario: A partial cost
- **WHEN** a receipt line has `cost_microunits` but no `currency` or `cost_basis`
- **THEN** the line is not accepted as a receipt

### Requirement: Receipt field limits
The receipt reader SHALL refuse a receipt over 16 KiB, a `v` other than 1, an identifier that is blank or longer than 256 bytes, a `currency` that is not three uppercase ASCII letters, a `cost_basis` other than `reported` or `calculated`, a calculated cost without `ratecard_id`, and a `ratecard_id` on any other receipt.

Evidence: src/receipts.rs `Receipt::parse`, `RECEIPT_MAX_BYTES` · no test found

#### Scenario: A calculated cost without a rate card
- **WHEN** a receipt line gives a cost with `"cost_basis":"calculated"` and no `ratecard_id`
- **THEN** the line is not accepted as a receipt

### Requirement: Delivery identifiers in a receipt
`context_ids`, when present, SHALL be an array of at most 64 distinct identifiers, each a version 4 UUID in lowercase hyphenated form. Any other value, including an uppercase UUID, a UUID of another version or a repeated entry, MUST refuse the receipt.

Evidence: src/receipts.rs `Receipt::parse`, `is_delivery_uuid` · tests/mcp.rs::receipts_refuse_explicit_nulls_and_non_uuid_delivery_ids

#### Scenario: A malformed identifier
- **WHEN** a receipt line lists `"context_ids": ["not-a-uuid"]`
- **THEN** the line is not accepted as a receipt

### Requirement: Receipt observation block
A receipt's optional `observation` SHALL carry `mode` and `elapsed_ms`. Its optional `delivery` field records whether a gateway response reached the host and SHALL be `delivered`, `client_closed` or `local_failure`; any other value MUST be refused. Reading a receipt and writing it back SHALL give the same receipt.

Evidence: src/receipts.rs `Receipt::parse`, `Observation`, `Delivery` · tests/gateway.rs::the_receipt_delivery_field_is_strict_and_optional

#### Scenario: An invalid delivery value
- **WHEN** a receipt's observation sets `delivery` to `"bogus"`, `null`, a number or a boolean
- **THEN** the line is not accepted as a receipt

#### Scenario: The delivery field is optional
- **WHEN** a receipt's observation has only `mode` and `elapsed_ms`
- **THEN** the receipt is accepted and gains no `delivery` field when written back

### Requirement: Receipt identity, retries and conflicts
A receipt is identified by `adapter_id`, `session_id` and `request_id` together, compared as three separate values. An identical second receipt SHALL count once. A second receipt with the same identity and different content is a `receipt_conflict`: it MUST NOT replace, add to or be averaged with the first.

Evidence: src/receipts.rs `Receipt::key`, `ReceiptDedup::admit` · tests/mcp.rs::receipts_validate_dedup_and_conflict, ::receipt_tuple_keys_never_collide_and_each_conflict_counts_once

#### Scenario: An identical retry
- **WHEN** a receipt file contains the same receipt twice
- **THEN** `foundry usage summarize` counts its tokens once and reports `duplicate_retries_ignored: 1`

#### Scenario: A changed retry
- **WHEN** a receipt file contains two receipts with the same identity and different `input_tokens`
- **THEN** the summary reports `receipt_conflicts: 1` and its totals include only the first

#### Scenario: Identifiers that differ only in where they split
- **WHEN** two receipts have different identifier triples that would read the same if joined with a separator character
- **THEN** both are counted and no conflict is reported

### Requirement: The receipt log is private
The receipt log is the file of one receipt per line that the request gateway writes when configured to keep one. A new log SHALL be created with owner-only access (mode 0600). An existing log that other users can access MUST be refused with the error code `usage_log_not_private`.

Evidence: src/receipts.rs `ReceiptLog::open` · tests/mcp.rs::receipt_log_is_private_round_trips_and_refuses_shared_files

#### Scenario: A shared log file is refused
- **WHEN** the gateway is started with a receipt log whose file already exists with mode 0644
- **THEN** opening the log fails with `usage_log_not_private`

### Requirement: The receipt log is bounded
The receipt log has a byte cap. A receipt that would pass the cap MUST be refused with the error code `usage_log_full`, leaving the file unchanged. Every line the log writes SHALL be accepted by `foundry usage summarize`.

Evidence: src/receipts.rs `ReceiptLog::append` · tests/mcp.rs::receipt_log_names_usage_log_full_and_leaves_the_file_intact, ::receipt_log_is_private_round_trips_and_refuses_shared_files

#### Scenario: The cap is reached
- **WHEN** the log's cap fits one receipt and a second receipt is appended
- **THEN** the append fails with `usage_log_full` and the file's bytes are unchanged

#### Scenario: Written lines read back
- **WHEN** a receipt written by the log is summarized
- **THEN** the summary reports no invalid rows and includes that receipt's tokens

### Requirement: Summarize a receipt file offline
`foundry usage summarize --input FILE` SHALL read one receipt file and print one JSON summary without opening a store or contacting a provider. The summary SHALL give the file's SHA-256 and size, row counts, duplicates ignored, conflicts, invalid rows, known token totals, known cost per currency and receipts per outcome.

Evidence: src/receipts.rs `summarize`, `Summary`; src/adapter_cli.rs `UsageAction::Summarize` · tests/mcp.rs::usage_summarize_reads_bounded_rows_and_reports_conflicts

#### Scenario: Totals of a small file
- **WHEN** a file holds one receipt with 10 input tokens, an identical copy of it, and one receipt with no counts
- **THEN** the summary reports `input_tokens: 10`, `duplicate_retries_ignored: 1` and `receipts_missing_usage: 1`

### Requirement: Missing usage stays missing
The summary MUST NOT guess a count a receipt did not carry. Under `missing` it SHALL report, per field, how many accepted receipts lacked `input_tokens`, `output_tokens`, `cached_input_tokens` or `cost_microunits`, so the totals read as subtotals of what is known.

Evidence: src/receipts.rs `summarize_disjoint` · tests/usage_economics.rs::partial_usage_unknown_requests_and_failed_tasks_cannot_claim_completion_economics

#### Scenario: A receipt with output only
- **WHEN** a receipt carries `output_tokens` but no `input_tokens`
- **THEN** the summary's `missing.input_tokens` is 1 while its output total still includes that receipt

### Requirement: Cached input is not added to input
Cached input is part of input. The summary SHALL report `cached_input_tokens` as its own total and MUST NOT add it to `input_tokens`.

Evidence: src/receipts.rs `summarize_disjoint` · tests/mcp.rs::usage_summary_treats_cached_input_as_a_subset_of_input

#### Scenario: Two receipts with cached input
- **WHEN** two receipts report 100 input with 20 cached, and 50 input with 50 cached
- **THEN** the summary reports `input_tokens: 150` and `cached_input_tokens: 70`

### Requirement: Summarize refuses oversized input
`foundry usage summarize` SHALL read at most 16 MiB and 10,000 non-empty rows. Input beyond either bound MUST be refused with the error code `usage_input_too_large`; it MUST NOT be truncated and summarized in part.

Evidence: src/receipts.rs `summarize_disjoint`, `SUMMARIZE_MAX_BYTES`, `SUMMARIZE_MAX_ROWS` · tests/mcp.rs::usage_summary_refuses_oversized_input_by_bytes_and_rows

#### Scenario: One row too many
- **WHEN** the input file holds 10,001 receipts
- **THEN** the command fails with `usage_input_too_large` and prints no totals

#### Scenario: One byte too many
- **WHEN** the input file is 16 MiB plus one byte
- **THEN** the command fails with `usage_input_too_large`

### Requirement: Summarize refuses totals it cannot represent
Token and cost totals SHALL be unsigned 64-bit integers added with overflow checks. A total that does not fit MUST be refused with the error code `usage_total_overflow`; it MUST NOT wrap around or stop at the maximum.

Evidence: src/receipts.rs `checked_total` · tests/mcp.rs::usage_summary_refuses_unrepresentable_totals_instead_of_wrapping

#### Scenario: Token overflow
- **WHEN** two receipts report the largest 64-bit `input_tokens` value and 1
- **THEN** the command fails with `usage_total_overflow`

### Requirement: Invalid rows and unreadable input in a summary
A row that is not a valid receipt SHALL be counted in `invalid_rows` and skipped; it MUST NOT stop the summary. A file that cannot be opened or read SHALL fail with the error code `usage_input_unreadable`.

Evidence: src/receipts.rs `summarize_disjoint` · no test found

#### Scenario: One bad row among good ones
- **WHEN** a file holds one valid receipt and one line that is not JSON
- **THEN** the summary reports `invalid_rows: 1` and the totals of the valid receipt

### Requirement: Import a host session record offline
`foundry usage import --host omp|codex --session FILE` SHALL read one session file written by the host itself and print exactly one line of JSON on standard output. It MUST NOT open a store or contact a provider.

Evidence: src/usage.rs `import_session`; src/adapter_cli.rs `UsageAction::Import` · tests/usage.rs::cli_import_prints_one_counter_json_object_per_host

#### Scenario: One JSON line per import
- **WHEN** `foundry usage import --host omp --session FILE` reads a valid session
- **THEN** it exits 0 and standard output is one JSON line with `"host":"omp"` and `"recipe":"omp-v1"`

### Requirement: Import output is counters only
The import output SHALL hold counters and identities only: the host, its version when recorded, the file's SHA-256, the reading recipe (`omp-v1` or `codex-v1`), model names, message and usage-record counts, token totals and per-tool counters. It MUST NOT contain message text, tool arguments or tool results.

Evidence: src/usage.rs `UsageSummary` · tests/usage.rs::omp_synthetic_session_imports_exact_normalized_totals, ::codex_synthetic_rollout_imports_exact_normalized_totals

#### Scenario: Session content does not leak
- **WHEN** an imported session contains a marker string in its user text, tool arguments and tool results
- **THEN** the marker string does not appear anywhere in the output

### Requirement: Imported totals are normalized
In the import output `total_tokens` SHALL equal `input_tokens` plus `output_tokens`. `input_tokens` SHALL include cached input and cache writes. The cached, cache-write and reasoning counts are parts of those totals and MUST NOT be added to `total_tokens` again.

Evidence: src/usage.rs `Totals::admit`, `import_session` · tests/usage.rs::omp_synthetic_session_imports_exact_normalized_totals

#### Scenario: Total of an OMP session
- **WHEN** an imported session's normalized input is 2680 tokens and its output is 370
- **THEN** `provider_usage.total_tokens` is 3050, whatever the cached, cache-write and reasoning counts are

### Requirement: Reading an OMP session
For `--host omp`, each assistant message's usage SHALL count as one usage record whose input is the record's `input` plus `cacheRead` plus `cacheWrite`. A line that repeats an earlier entry id with the same usage SHALL count once. `host_version` SHALL be `null`, because the session file does not record one.

Evidence: src/usage.rs `import_omp`, `omp_usage` · tests/usage.rs::omp_synthetic_session_imports_exact_normalized_totals

#### Scenario: A repeated entry
- **WHEN** an OMP session repeats one assistant entry, id and usage unchanged
- **THEN** the entry's tokens are counted once and `usage_records` does not increase for the repeat

### Requirement: Reading a Codex session
For `--host codex`, the token counts in the session are running totals. The import SHALL use only the last usable `token_count` record, once, and MUST NOT sum earlier ones. `host_version` SHALL come from the session's recorded CLI version, and `usage_records` SHALL be 1.

Evidence: src/usage.rs `import_codex`, `codex_usage` · tests/usage.rs::codex_synthetic_rollout_imports_exact_normalized_totals

#### Scenario: Several running totals
- **WHEN** a Codex session contains several `token_count` records, some null or malformed
- **THEN** the output's totals equal the last well-formed record and `usage_records` is 1

### Requirement: Missing usage categories are reported
The import tracks five categories: input, cached input, cache write, output and reasoning tokens. A usage record that lacks a category, or gives it as `null`, SHALL add zero for it and be counted under `missing`. `complete` SHALL be `true` only when no record lacks any category.

Evidence: src/usage.rs `Totals::admit`, `count_field` · tests/usage.rs::omp_synthetic_session_imports_exact_normalized_totals, ::codex_synthetic_rollout_imports_exact_normalized_totals

#### Scenario: One record without reasoning tokens
- **WHEN** one of three OMP usage records has no reasoning count
- **THEN** the output has `"missing":{"reasoning_tokens":1}` and `"complete":false`

### Requirement: Per-tool counters estimate delivered text
For each tool name the import SHALL report its calls, the bytes of result text joined to them, and `result_o200k_estimate`: Foundry's token count of that text, named an estimate because the host's model may count differently. A result whose call id matches no call SHALL be counted in `unattributed_results`.

Evidence: src/usage.rs `Tools::call`, `Tools::result` · tests/usage.rs::omp_synthetic_session_imports_exact_normalized_totals, ::codex_synthetic_rollout_imports_exact_normalized_totals

#### Scenario: A tool with two calls
- **WHEN** a session records two `grep` calls and their results
- **THEN** `tools.grep` reports `calls: 2`, the summed result bytes and an `o200k` estimate of that text

#### Scenario: A result with no matching call
- **WHEN** a tool result names a call id that no recorded call has
- **THEN** `unattributed_results` is 1 and no tool's counters include that result

### Requirement: Foundry calls made through a device write are named
In an OMP session a `write` call to a Foundry device path (`xd://mcp__context_foundry_<op>`) SHALL be counted as `foundry.<op>`. Other writes SHALL stay `write`, and a direct MCP tool call SHALL keep its own name.

Evidence: src/usage.rs `classify` · tests/usage.rs::omp_synthetic_session_imports_exact_normalized_totals

#### Scenario: A device write and an ordinary write
- **WHEN** an OMP session has a `write` call to `xd://mcp__context_foundry_search` and an ordinary `write`
- **THEN** `tools` has one call under `foundry.search` and one under `write`

### Requirement: Lines the import cannot read are counted
A session line that is not a JSON object, or that is a recognized usage line with a malformed value, SHALL be counted in `unparsed_lines` and skipped. Lines of kinds the recipe does not use SHALL be ignored without being counted.

Evidence: src/usage.rs `parse_line`, `import_omp`, `import_codex` · tests/usage.rs::omp_synthetic_session_imports_exact_normalized_totals, ::codex_synthetic_rollout_imports_exact_normalized_totals

#### Scenario: A broken line in a session
- **WHEN** a session contains one line that is not JSON and one usage line with a non-integer count
- **THEN** the import succeeds and reports `unparsed_lines: 2`

### Requirement: A session without usage is refused
When a session holds no usage record, `foundry usage import` MUST fail with the error code `usage_unavailable` and exit code 1. It MUST NOT print a summary of zeros.

Evidence: src/usage.rs `import_session` · tests/usage.rs::usage_free_sessions_refuse_with_usage_unavailable

#### Scenario: No usage records
- **WHEN** `foundry usage import` reads an OMP or Codex session with no usage records
- **THEN** it exits 1 and standard error carries `{"code":"usage_unavailable",...}`

### Requirement: Conflicting usage under one entry is refused
When an OMP session repeats an entry id with different usage, the import MUST fail with the error code `usage_conflict` and exit code 1, and print no summary. The error SHALL stay within 1024 bytes and MUST NOT echo the whole entry id, however long it is.

Evidence: src/usage.rs `import_omp`, `bounded_entry` · tests/usage.rs::conflicting_omp_usage_under_one_entry_id_refuses, ::conflicting_long_entry_ids_render_a_bounded_fast_refusal

#### Scenario: Two usages for one entry
- **WHEN** a session has two lines with the same entry id and different token counts
- **THEN** the command exits 1 with code `usage_conflict` and standard output is empty

#### Scenario: A very long entry id
- **WHEN** the conflicting entry id is one megabyte long
- **THEN** standard error is at most 1024 bytes and does not contain the id

### Requirement: Import refuses oversized input
`foundry usage import` SHALL accept a session file of at most 512 MiB with lines of at most 32 MiB. A larger file or a longer line MUST be refused with the error code `usage_input_too_large` and exit code 2; nothing is truncated.

Evidence: src/usage.rs `import_session` · tests/usage.rs::oversize_file_refuses_with_usage_input_too_large, ::oversize_line_refuses_with_usage_input_too_large

#### Scenario: A file over the limit
- **WHEN** the session file is 512 MiB plus one byte
- **THEN** the command exits 2 with code `usage_input_too_large`

#### Scenario: A line over the limit
- **WHEN** one line of the session is 32 MiB plus one byte
- **THEN** the command exits 2 with code `usage_input_too_large`

### Requirement: An unreadable session file is a named failure
When the session file cannot be opened or read, `foundry usage import` SHALL fail with the error code `usage_input_unreadable` and exit code 1, and print no summary.

Evidence: src/usage.rs `import_session` · no test found

#### Scenario: A missing session file
- **WHEN** `foundry usage import --host codex --session FILE` names a file that does not exist
- **THEN** the command exits 1 with code `usage_input_unreadable` and standard output is empty

### Requirement: Import refuses totals it cannot represent
Every addition the import performs SHALL be overflow-checked on unsigned 64-bit integers, including the additions inside one record and the final input-plus-output total. A sum that does not fit MUST be refused with the error code `usage_overflow` and exit code 1.

Evidence: src/usage.rs `Totals::admit`, `overflow` · tests/usage.rs::u64_overflow_refuses_with_usage_overflow, ::overflow_refuses_at_every_addition_for_both_recipes

#### Scenario: Overflow inside one record
- **WHEN** an OMP usage record has the largest 64-bit `input` and a `cacheRead` of 1
- **THEN** the command exits 1 with code `usage_overflow`

#### Scenario: Overflow in the final total
- **WHEN** a Codex session's last record has the largest 64-bit input and an output of 1
- **THEN** the import fails with `usage_overflow`

### Requirement: Declared task economics report
`foundry usage economics --manifest FILE` SHALL read a manifest of task attempts and shared work phases, each naming a receipt file beside the manifest, and print one JSON report. It MUST NOT open a store, run a checker or contact a provider.

Evidence: src/usage/economics.rs `report`; src/adapter_cli.rs `UsageAction::Economics` · tests/usage_economics.rs::economics_counts_failures_and_fixed_cost_once_and_separates_projection

#### Scenario: The command prints the report
- **WHEN** `foundry usage economics --manifest FILE` is run on a valid manifest
- **THEN** it exits 0 and prints a JSON report with one `logs` entry per declared receipt file

### Requirement: The economics report labels its own limits
The report SHALL carry `scope: "declared_logs_only"`, `outcomes: "externally_reported_not_attested"` and `comparison: "not_performed"`. It SHALL include the manifest's SHA-256 and each receipt file's summary with that file's SHA-256, so a reader can tell which evidence the figures came from.

Evidence: src/usage/economics.rs `report` · tests/usage_economics.rs::economics_counts_failures_and_fixed_cost_once_and_separates_projection

#### Scenario: No comparison is claimed
- **WHEN** a report is produced for any valid manifest
- **THEN** its `comparison` is `not_performed` and each `logs` entry's summary carries the SHA-256 of its receipt file

### Requirement: Failed attempts and shared work are counted once
The economics report SHALL count the usage of every declared attempt, failed ones included, and of every shared phase, each once. The completion count SHALL be the number of distinct tasks with an attempt reported as passed.

Evidence: src/usage/economics.rs `report`, `Totals::absorb` · tests/usage_economics.rs::economics_counts_failures_and_fixed_cost_once_and_separates_projection

#### Scenario: One failure and one pass for the same task
- **WHEN** a manifest declares a failed attempt and a passed attempt of one task plus a bootstrap phase
- **THEN** the report shows one reported completion and one failed attempt, and its token figure per completion includes all three receipt files

### Requirement: Observed and projected cost are kept apart
For each currency the report SHALL give the known total, an observed cost per reported completion (all attempt and shared cost divided by completions) and, separately, a projected cost (attempt cost per completion plus shared cost divided by the manifest's `reuse_completions`). `projection_assumption` SHALL state the assumption behind the projection.

Evidence: src/usage/economics.rs `report` · tests/usage_economics.rs::economics_counts_failures_and_fixed_cost_once_and_separates_projection

#### Scenario: Shared cost spread over ten completions
- **WHEN** attempts cost 30 in total with one completion, a bootstrap phase costs 100 and `reuse_completions` is 10
- **THEN** the known total is 130, the observed cost per completion is 130 and the projected cost per completion is 40

### Requirement: Completion ratios are withheld when evidence is incomplete
Tokens per completion and both per-completion costs MUST be `null` when an attempt's outcome is `unknown`, no task passed, a receipt file's request count differs from `expected_requests`, or a receipt lacks a needed count. Known subtotals SHALL still be shown.

Evidence: src/usage/economics.rs `report` · tests/usage_economics.rs::partial_usage_unknown_requests_and_failed_tasks_cannot_claim_completion_economics, ::duplicate_request_attribution_invalid_outcomes_and_overflows_are_refused

#### Scenario: No attempt passed
- **WHEN** every declared attempt is reported as failed
- **THEN** `tokens_per_reported_completion` and the per-completion costs are `null`

#### Scenario: A request is missing from a log
- **WHEN** a manifest expects two requests from a file that holds one receipt
- **THEN** `usage_complete_for_declared_requests` is `false` and `tokens_per_reported_completion` is `null`

#### Scenario: A receipt without input tokens
- **WHEN** a passed attempt's only receipt has output tokens and no input or cost fields
- **THEN** the per-completion figures are `null` and the attempt subtotal still includes the known output tokens

### Requirement: Uncached input needs complete cache evidence
The report SHALL give `uncached_input_tokens` (input minus cached input) only when every declared receipt has both an input and a cached-input count. Otherwise it MUST be `null`.

Evidence: src/usage/economics.rs `report` · tests/usage_economics.rs::economics_counts_failures_and_fixed_cost_once_and_separates_projection, ::partial_usage_unknown_requests_and_failed_tasks_cannot_claim_completion_economics

#### Scenario: A receipt without a cached-input count
- **WHEN** one declared receipt has no `cached_input_tokens`
- **THEN** `uncached_input_tokens` is `null`

### Requirement: Known outcomes need a verification digest
An attempt reported as `passed` or `failed` MUST carry a `verification_sha256` naming the result of the external check; without it the manifest is refused. Foundry does not run the check or verify the digest.

Evidence: src/usage/economics.rs `report` · tests/usage_economics.rs::duplicate_request_attribution_invalid_outcomes_and_overflows_are_refused

#### Scenario: A passed attempt without a digest
- **WHEN** a manifest marks an attempt `passed` and gives no `verification_sha256`
- **THEN** the command fails and prints no report

### Requirement: A request is attributed to one receipt file
One request identity MUST NOT appear in two declared receipt files: the report is refused. An identical retry inside one file SHALL still count once. A token or cost total that does not fit in 64 bits MUST be refused.

Evidence: src/usage/economics.rs `report`; src/receipts.rs `summarize_disjoint` · tests/usage_economics.rs::duplicate_request_attribution_invalid_outcomes_and_overflows_are_refused

#### Scenario: The same request in two files
- **WHEN** the same receipt appears in the receipt files of two different attempts
- **THEN** the command fails and prints no report

#### Scenario: A retry inside one file
- **WHEN** one attempt's receipt file holds the same receipt twice
- **THEN** the report is produced and that file's summary shows `duplicate_retries_ignored: 1`

### Requirement: Economics manifest limits
The economics command SHALL refuse, with the error code `economics_invalid`: a manifest over 128 KiB or with unknown fields; no attempts or more than 256; repeated attempt ids; more than four shared phases or a repeated phase; a `reuse_completions` of zero; a receipt path that is not a regular file or is listed twice; and receipt files over 64 MiB together.

Evidence: src/usage/economics.rs `report`, `Manifest` · no test found

#### Scenario: Two attempts share a receipt file
- **WHEN** a manifest points two attempts at the same receipt file
- **THEN** the command fails with `economics_invalid`
