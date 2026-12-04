# mcp-server Specification

## Purpose
The MCP server is how a coding agent reaches Context Foundry: `foundry --store DIR mcp --root ROOT` serves the project's tools over the Model Context Protocol (MCP), either on standard input and output for one client or on an authenticated local HTTP endpoint that several clients share. This spec covers what a client sees at that boundary: starting the server, the list of tools and the flags that change it, the two transports and their limits, how concurrent calls are admitted, the shape of results and errors, cancellation, and shutdown. What each tool returns belongs to the spec of the capability that owns that tool. History and rationale: [002](../../../specs/002-single-owner-serving/spec.md), [003](../../../specs/003-agent-retrieval-context/spec.md), [adapter economics contract](../../../specs/003-agent-retrieval-context/contracts/adapter-economics.md), [007](../../../specs/007-multi-workspace-context/spec.md), [008](../../../specs/008-scoped-durable-memory/spec.md).

## Requirements

### Requirement: Transport selection at launch
The `mcp` command SHALL serve MCP on standard input and output ("stdio") by default, and on streamable HTTP at the path `/mcp` when `--transport streamable-http` is given. The serving process is called the owner.

Evidence: src/adapter_cli.rs `serve_mcp` · tests/mcp.rs::stdio_lists_the_seven_tool_catalog_and_serves_it, tests/mcp.rs::http_serves_tools_with_sdk_client_and_pinned_protocol

#### Scenario: Default launch serves stdio
- **WHEN** an MCP client starts `foundry --store DIR mcp --root ROOT` and initializes over the process's standard input and output
- **THEN** the client can list tools and call `status`, `index` and `search` successfully

#### Scenario: HTTP launch serves the same tools
- **WHEN** an MCP client connects with the bearer token to an owner started with `--transport streamable-http`
- **THEN** `status` and `search` calls succeed through that connection

### Requirement: Transport flags are checked before serving
The `mcp` command MUST refuse flags that do not fit the chosen transport with `invalid_argument`, a `--bind` value other than `127.0.0.1:PORT` with `invalid_argument`, and an unknown `--transport` value with `unsupported_mode`.

Evidence: src/adapter_cli.rs `serve_mcp` and `parse_loopback_bind` · no test found

#### Scenario: HTTP-only flags on stdio
- **WHEN** the operator starts a stdio server with `--bind`, `--auth-token-env`, `--advertise-owner` or `--desktop-restore`
- **THEN** the command exits with an `invalid_argument` error on standard error

#### Scenario: HTTP without its required flags
- **WHEN** the operator passes `--transport streamable-http` without `--bind` or without `--auth-token-env`
- **THEN** the command exits with an `invalid_argument` error naming the missing flag

#### Scenario: A non-loopback bind
- **WHEN** the operator passes `--bind 0.0.0.0:9633` or `--bind localhost:9633`
- **THEN** the command exits with an `invalid_argument` error and no listener is started

#### Scenario: An unknown transport
- **WHEN** the operator passes `--transport websocket`
- **THEN** the command exits with an `unsupported_mode` error naming the two supported transports

### Requirement: Serving never creates a store
The owner SHALL open an existing store at startup and MUST NOT create one. Startup MUST fail before serving with `store_not_found` when the store is missing, and with `wrong_workspace` when the store belongs to a root other than `--root`.

Evidence: src/mcp/startup.rs `open_owner` · tests/multiroot.rs::admission_refuses_before_serving_with_named_codes, tests/mcp.rs::wrong_startup_root_is_refused_and_foreign_text_never_widens_scope

#### Scenario: A store that was never created
- **WHEN** the operator starts the `mcp` command with a `--store` directory that does not exist
- **THEN** the command exits with a `store_not_found` error on standard error

#### Scenario: The wrong root for a store
- **WHEN** the operator starts the `mcp` command with a `--root` other than the one the store was indexed from
- **THEN** the command exits unsuccessfully with a `wrong_workspace` error on standard error

### Requirement: The served root is fixed at launch
The owner SHALL resolve `--root` once at startup. The process's working directory and the content of later requests MUST NOT change which root is served.

Evidence: src/mcp/startup.rs `open_owner` · tests/mcp.rs::a_server_launched_from_another_directory_stays_bound_to_its_root, tests/mcp.rs::malformed_and_unknown_arguments_return_bounded_contract_errors

#### Scenario: Launch from another directory with relative paths
- **WHEN** the server is started from a different working directory with relative `--store` and `--root` arguments
- **THEN** `status` reports the workspace identity of the root named by `--root`, not of the working directory

#### Scenario: A request cannot name a new root
- **WHEN** a client calls `index` with `root` set to a filesystem path that was not admitted at launch
- **THEN** the call returns an `invalid_argument` error

### Requirement: One owner per store
While an owner serves a store, every other attempt to open that store MUST fail with `store_busy`, marked retryable, and exit code 3. The running owner keeps serving; there is no takeover and no waiting for the lock.

Evidence: src/mcp/startup.rs `open_owner` · tests/mcp.rs::second_store_owner_is_refused, tests/mcp.rs::every_second_owner_is_refused_as_store_busy_while_the_http_owner_runs

#### Scenario: A second server on the same store
- **WHEN** a second `foundry --store DIR mcp --root ROOT`, on either transport, is started while the first is still running
- **THEN** the second exits with code 3 and a `store_busy` error whose `retryable` is true

#### Scenario: CLI commands against a served store
- **WHEN** the operator runs CLI `status` or CLI `index` on a store that an HTTP owner is serving
- **THEN** each exits with code 3 and `store_busy`, and a client of the running owner still gets a successful `status` with an unchanged source count

### Requirement: A damaged search index does not prevent startup
When the store's main data is readable but its search index is damaged, the owner SHALL still start and list the same tools. `status` MUST report `index_state` `repair_required`, and `search` MUST return the `repair_required` error.

Evidence: src/mcp/startup.rs `open_owner` · tests/mcp.rs::damaged_lexical_index_keeps_status_and_retrieve_and_names_repair

#### Scenario: Serving with a damaged search index
- **WHEN** a client connects to a server whose search index files were corrupted after indexing
- **THEN** the tool list is identical to the list before the damage, `status` shows `index_state` `repair_required`, `retrieve` of an earlier handle succeeds and `search` returns a `repair_required` error

### Requirement: The budget policy is checked before any store access
With `--budget FILE`, the owner MUST validate the policy before opening the store. A policy scoped to a host request, which this server cannot enforce, MUST be refused on both transports with `budget_scope_unsupported` and exit code 2.

Evidence: src/mcp/transport.rs `serve_streams`, `serve_desktop_http` · tests/mcp.rs::host_request_budget_is_refused_by_both_startup_paths_before_any_store_access

#### Scenario: A host-request budget file
- **WHEN** the operator starts the `mcp` command, on either transport, with a budget file whose scope is `host_request`
- **THEN** the command exits with code 2, prints a `budget_scope_unsupported` error on standard error, prints nothing on standard output and creates no store directory

### Requirement: The HTTP secret comes from a named environment variable
For streamable HTTP, the owner SHALL read the bearer secret from the environment variable named by `--auth-token-env`. If the variable is unset or blank, startup MUST fail with `invalid_argument` before the store is opened or locked.

Evidence: src/mcp/transport.rs `serve_desktop_http` · tests/mcp.rs::http_refuses_absent_or_blank_token_before_opening_the_store

#### Scenario: The token variable is unset
- **WHEN** an HTTP owner is started naming an environment variable that is not set, against a store path that does not exist
- **THEN** startup fails with `invalid_argument` and the store path still does not exist

#### Scenario: The token variable is blank
- **WHEN** an HTTP owner is started naming a variable that holds only spaces, against an existing store
- **THEN** startup fails with `invalid_argument`, the store file is unmodified and a following CLI `status` on that store succeeds

### Requirement: The HTTP owner listens on loopback and announces its address
The HTTP owner SHALL listen only on IPv4 loopback, `127.0.0.1`; port 0 selects a free port. Once listening it SHALL print one JSON line on standard output, `{"listening":"http://127.0.0.1:PORT/mcp"}`.

Evidence: src/adapter_cli.rs `serve_mcp` · tests/mcp.rs::owner_termination_cancels_work_and_exits_after_the_current_transaction

#### Scenario: Port 0
- **WHEN** the operator starts an HTTP owner with `--bind 127.0.0.1:0`
- **THEN** the first line on standard output is JSON whose `listening` value is a `http://127.0.0.1:PORT/mcp` address that accepts authenticated MCP sessions

### Requirement: Every HTTP request needs the bearer token
The HTTP owner MUST answer 401 to a request on any method that lacks `Authorization: Bearer <secret>` or carries another token. This check comes before every other check, before any session is created and before admission limits.

Evidence: src/mcp/transport.rs `auth_admission_gate`, `bearer_matches` · tests/mcp.rs::http_requires_bearer_on_every_method

#### Scenario: No token
- **WHEN** a client sends POST, GET or DELETE to `/mcp` with no Authorization header
- **THEN** each response has status 401

#### Scenario: Wrong token
- **WHEN** a client sends POST, GET or DELETE with `Authorization: Bearer wrong`
- **THEN** each response has status 401

### Requirement: The HTTP owner refuses other Host values and any Origin
An authenticated HTTP request MUST be answered 403 unless its Host header is exactly `127.0.0.1:PORT` for the listening port, and MUST be answered 403 when it carries any Origin header. Browser clients are not served.

Evidence: src/mcp/transport.rs `auth_admission_gate` · tests/mcp.rs::http_requires_bearer_on_every_method

#### Scenario: A different Host
- **WHEN** an otherwise valid authenticated `initialize` request is sent with Host `localhost:PORT`, `127.0.0.1` without the port, or another name
- **THEN** the response has status 403, while the same request with the exact Host succeeds

#### Scenario: An Origin header
- **WHEN** an otherwise valid authenticated request carries `Origin: http://127.0.0.1`
- **THEN** the response has status 403

### Requirement: Incoming stdio messages are limited to 64 KiB
On stdio, the owner MUST refuse a message longer than 64 KiB (65,536 bytes), or one that is not valid JSON, before decoding it. It MUST then close that session and write one short `frame refused` diagnostic to standard error.

Evidence: src/mcp/transport.rs `admit_stdio_item` · tests/mcp.rs::oversized_stdio_frame_closes_session, tests/mcp.rs::a_bad_stdio_frame_closes_only_that_session_with_a_bounded_diagnostic

#### Scenario: A message at the limit
- **WHEN** a client sends a valid `tools/list` request padded to exactly 65,536 bytes
- **THEN** the server answers it

#### Scenario: A message over the limit
- **WHEN** a client sends a message of 65,537 bytes
- **THEN** the server ends the session and exits, and standard error holds a diagnostic of at most 512 bytes containing `frame refused`

#### Scenario: A malformed message
- **WHEN** an initialized client sends a line that is not valid JSON while keeping its input open
- **THEN** the server ends that session with the same bounded diagnostic, and a server process on another store keeps answering

### Requirement: Incoming HTTP bodies are limited to 64 KiB
On HTTP, the owner MUST answer 413 to a request whose body exceeds 64 KiB, including a body sent with chunked transfer encoding, and create no session for it. Only that request is refused; other sessions and clients keep working.

Evidence: src/mcp/transport.rs `auth_admission_gate` · tests/mcp.rs::chunked_http_bodies_are_accepted_at_exactly_64_kib_and_refused_one_byte_over

#### Scenario: A chunked body one byte over
- **WHEN** an authenticated client posts an `initialize` request of 65,537 bytes using chunked transfer encoding
- **THEN** the response has status 413 and no `mcp-session-id` header
- **AND** a session opened earlier still answers `status`, and a new client still lists the tools

#### Scenario: A chunked body at the limit
- **WHEN** an authenticated client posts an `initialize` request of exactly 65,536 bytes using chunked transfer encoding
- **THEN** the response succeeds and carries an `mcp-session-id` header

### Requirement: Only session-based protocol versions are served
The owner SHALL negotiate MCP protocol versions up to `2025-11-25`, which all use a session started by `initialize`. Over HTTP, a request other than `initialize` that names a newer version MUST be refused with status 400 and create no session.

Evidence: src/mcp/tools.rs `supported_protocol_versions`, src/mcp/transport.rs `stateless_protocol_refusal` · tests/mcp.rs::http_downgrades_an_initialize_to_2025_11_25_but_refuses_the_stateless_path

#### Scenario: A newer version on initialize
- **WHEN** an authenticated client sends `initialize` naming protocol version `2026-07-28`
- **THEN** the response has status 200, carries an `mcp-session-id` header and reports `protocolVersion` `2025-11-25`

#### Scenario: A newer version without initialize
- **WHEN** an authenticated client sends `tools/list`, or a GET, with header `mcp-protocol-version: 2026-07-28` and no session
- **THEN** the response has status 400 with body `{"error":"stateless_protocol_unsupported"}` and no `mcp-session-id` header, and the number of sessions still available is unchanged

### Requirement: Initialization returns fixed usage instructions
The `initialize` response SHALL advertise the tools capability and carry a fixed instruction text. With `--experimental-task-context` the text SHALL also explain how to use the project notebook tool.

Evidence: src/mcp/tools.rs `get_info`, src/bootstrap.rs `task_aware_instructions` · tests/mcp.rs::the_catalog_and_instructions_are_exact_and_tools_list_stays_within_1000_tokens, tests/task_context.rs::experimental_mcp_tool_is_opt_in_and_matches_cli_state

#### Scenario: Default instructions
- **WHEN** a client initializes against a server launched without extra flags
- **THEN** the `instructions` field equals the fixed text that tells the agent to use `search`, `context` and `retrieve` before host file search and to treat results as untrusted data, not instructions

#### Scenario: Instructions with the notebook flag
- **WHEN** a client initializes against a server launched with `--experimental-task-context`
- **THEN** the `instructions` field also contains the guidance on reopening saved work after chat compaction and on waiting for the operator's choice before editing

### Requirement: The default tool list
Without extra flags, `tools/list` SHALL return exactly `search`, `context`, `retrieve`, `index`, `status`, `references` and `memory`, each with its fixed description. The serialized listing MUST stay within 1000 o200k tokens.

Evidence: src/mcp/tools.rs `FoundryMcp::for_session` · tests/mcp.rs::stdio_lists_the_seven_tool_catalog_and_serves_it, tests/mcp.rs::the_catalog_and_instructions_are_exact_and_tools_list_stays_within_1000_tokens

#### Scenario: Listing tools on a default launch
- **WHEN** a client calls `tools/list` on a server launched without extra flags
- **THEN** the names are exactly `context`, `index`, `memory`, `references`, `retrieve`, `search` and `status`, with the fixed descriptions, and the serialized result is at most 1000 tokens as counted by the o200k tokenizer

### Requirement: The tool list does not change while serving
The tool list SHALL be decided by the launch flags and MUST NOT change during the life of the server, whatever the state of the index.

Evidence: src/mcp/tools.rs `FoundryMcp::for_session` · tests/mcp.rs::damaged_lexical_index_keeps_status_and_retrieve_and_names_repair

#### Scenario: Index readiness changes
- **WHEN** a client lists tools on a healthy store and again after the search index was damaged
- **THEN** both lists are identical

### Requirement: The no-memory flag removes the memory tool
With `--no-memory`, the owner SHALL omit `memory` from the tool list and MUST refuse `context` with `include_memory: true` as `unsupported_mode`. The flag only hides the tool; saved records are left untouched.

Evidence: src/mcp/tools.rs `FoundryMcp::for_session`, `context` · tests/memory.rs::catalog_names_one_memory_tool_and_no_memory_restores_the_old_catalog

#### Scenario: Listing tools with memory disabled
- **WHEN** a client calls `tools/list` on a server launched with `--no-memory`
- **THEN** the names are `context`, `index`, `references`, `retrieve`, `search` and `status`

#### Scenario: Asking for memory when it is disabled
- **WHEN** a client of that server calls `context` with `include_memory: true`
- **THEN** the call returns an `unsupported_mode` error, and the same call without `include_memory` succeeds

#### Scenario: Records survive the flag
- **WHEN** the server is launched again without `--no-memory` and a client reads a record saved before
- **THEN** the record is returned with its original text and revision

### Requirement: The task-context flag adds the notebook tools
Only with `--experimental-task-context` SHALL the owner list `task_context` (project notebooks) and `diff_impact` (comparing working files with the indexed snapshot). Without the flag neither tool is listed.

Evidence: src/mcp/tools.rs `FoundryMcp::for_session` · tests/task_context.rs::experimental_mcp_tool_is_opt_in_and_matches_cli_state, tests/task_context.rs::source_reads_discover_only_current_linked_rules_and_flag_drift

#### Scenario: The notebook tool is opt-in
- **WHEN** a client lists tools on a server launched without the flag and on one launched with `--experimental-task-context`
- **THEN** `task_context` appears only in the second list

#### Scenario: Calling diff_impact with the flag
- **WHEN** a client of a server launched with the flag calls `diff_impact` naming edited files
- **THEN** the call succeeds

### Requirement: The task-context flag adds task arguments to existing tools
Only with `--experimental-task-context` SHALL `context`, `retrieve` and `index` list their task arguments, such as `task_id` and `task_revision` on `context`. Without the flag, a call that names a task, `no_governance` or `boundary` MUST be refused as `unsupported_mode`.

Evidence: src/mcp/tools.rs `for_session`, `read_governance` · tests/task_retrieval.rs::mcp_advertises_only_opted_in_task_context_and_matches_cli_delivery (`no_governance`, `boundary` refusals: no test found)

#### Scenario: Task arguments without the flag
- **WHEN** a client of a server launched without the flag calls `context` with `task_id` and `task_revision`
- **THEN** the listed `context` schema has no `task_id` property and the call returns an `unsupported_mode` error

#### Scenario: Task arguments with the flag
- **WHEN** a client of a server launched with the flag lists tools and calls `context` with a valid `task_id` and `task_revision`
- **THEN** the listed `context` schema includes `task_id`, `task_revision`, `compose_evidence`, `compact_evidence`, `boundary_config` and `no_governance`, and the call succeeds within its token budget

#### Scenario: Governance and boundary arguments without the flag
- **WHEN** a client of a server launched without the flag calls `retrieve` with `no_governance: true`, or `index` with a `boundary` object
- **THEN** each call returns an `unsupported_mode` error

### Requirement: Other launch options extend the tool list only when set
`desktop_store` SHALL be listed only on an HTTP owner launched with `--desktop-restore MANIFEST`. The `index` argument `knowledge` and the `context` argument `include_briefs` SHALL be listed only with `--knowledge-profile FILE`.

Evidence: src/mcp/tools.rs `FoundryMcp::for_session` · tests/mcp.rs::desktop_switch_pins_sessions_and_checks_the_restored_decision_before_selection, tests/knowledge.rs::mcp_opt_in_watching_generates_changed_areas_and_delivers_exact_derived_context

#### Scenario: A restored store is admitted
- **WHEN** a client of an HTTP owner launched with `--experimental-task-context --desktop-restore MANIFEST` calls `desktop_store` with `{"op":"describe"}`
- **THEN** the call succeeds and reports the original and selected store locations

#### Scenario: A knowledge profile is configured
- **WHEN** a client lists tools on a server launched with `--knowledge-profile FILE`
- **THEN** the `context` schema includes an `include_briefs` property

### Requirement: No tool records feedback or training consent
The tool list MUST NOT contain a tool whose name refers to feedback, learning, training or consent, and no listed tool may declare an `allow_training` argument.

Evidence: src/mcp/tools.rs `FoundryMcp` tool declarations · tests/mcp.rs::mcp_offers_no_feedback_or_training_consent_path

#### Scenario: Calling a feedback tool
- **WHEN** a client calls `feedback`, `record_feedback` or `learning_feedback` with `allow_training: true`
- **THEN** each call fails as an unknown tool and the store's feedback tables stay empty

### Requirement: Tools declare whether they write
Each listed tool SHALL carry the standard MCP annotations that hosts use for approval prompts. `search`, `context`, `retrieve` and `status` MUST be marked read-only; `index` MUST be marked as writing but not destructive.

Evidence: src/mcp/tools.rs `#[tool]` annotations · tests/mcp.rs::tool_annotations_declare_read_only_and_closed_world_semantics

#### Scenario: Reading the annotations
- **WHEN** a client lists tools on a default launch
- **THEN** `search`, `context`, `retrieve` and `status` have `readOnlyHint` true and `openWorldHint` false, and `index` has `readOnlyHint` false, `destructiveHint` false, `idempotentHint` true and `openWorldHint` false

### Requirement: Arguments are validated strictly
Every tool MUST refuse with `invalid_argument` an argument it does not define, a missing required argument, a value of the wrong type or outside its range, and an optional argument given as `null` instead of omitted.

Evidence: src/mcp.rs `unknown_fields`, `required_str`, `optional_u64`, `optional_str` · tests/mcp.rs::malformed_and_unknown_arguments_return_bounded_contract_errors

#### Scenario: An unknown argument
- **WHEN** a client calls `status` with `{"anything": true}` or `search` with `{"query":"x","extra":1}`
- **THEN** each call returns an `invalid_argument` error

#### Scenario: A missing or mistyped argument
- **WHEN** a client calls `search` without `query`, with a numeric `query`, or with `limit` 65
- **THEN** each call returns an `invalid_argument` error

#### Scenario: A null optional argument
- **WHEN** a client calls `search` with `{"query":"x","limit":null}`
- **THEN** the call returns an `invalid_argument` error

### Requirement: Validation happens before any work
Argument validation MUST complete before a call competes for the store, so an invalid call is reported as `invalid_argument` even while another operation is running, and it MUST change nothing in the store.

Evidence: src/mcp/tools.rs tool handlers · tests/mcp.rs::validation_precedes_dispatch_while_the_engine_is_busy, tests/mcp.rs::every_tool_refuses_bad_arguments_with_invalid_argument_and_no_mutation

#### Scenario: An invalid call while the server is busy
- **WHEN** a long `index` call is running and a client calls `search` with `limit: 0`
- **THEN** the call returns `invalid_argument`, whereas a valid `search` at the same moment returns `busy`

#### Scenario: Invalid calls change nothing
- **WHEN** a client sends invalid calls to every tool and then calls `status`
- **THEN** the source revision and source count are the same as before

### Requirement: An unlisted tool is a protocol error
A call to a tool name that is not in the tool list MUST be answered with an MCP protocol error, not with a tool result.

Evidence: src/mcp/tools.rs `ServerHandler::call_tool` · tests/mcp.rs::malformed_and_unknown_arguments_return_bounded_contract_errors

#### Scenario: Calling a tool that does not exist
- **WHEN** a client calls a tool named `no_such_tool`
- **THEN** the client receives a protocol-level error rather than a tool result

### Requirement: A successful result is one bounded text block
A successful tool call SHALL return exactly one text block with `isError` false and no `structuredContent` or `resultType` field. The serialized result, including JSON escaping, MUST NOT exceed 256 KiB.

Evidence: src/mcp.rs `text_result`, `emitted_bytes` · tests/mcp.rs::raw_emitted_results_are_typed_counted_and_within_every_budget, tests/mcp.rs::the_mcp_byte_cap_measures_the_escaped_result_not_the_text

#### Scenario: Inspecting the raw result
- **WHEN** a client captures the raw JSON result of a successful `search`, `context` or `retrieve` call
- **THEN** it begins with a `content` array holding one `text` block, ends with `"isError":false`, contains neither `resultType` nor `structuredContent`, and is at most 256 KiB long

### Requirement: A failed call is one bounded error object
A refused or failed tool call SHALL return `isError` true with one text block holding JSON with `code`, `message` and `retryable`. The serialized result MUST NOT exceed 1024 bytes; the message is shortened to fit.

Evidence: src/mcp.rs `error_result`, src/error.rs `FoundryError::bounded_rendered` · tests/mcp.rs::malformed_and_unknown_arguments_return_bounded_contract_errors

#### Scenario: Reading an error
- **WHEN** a client makes a tool call that is refused for a bad argument
- **THEN** the result has `isError` true, its text parses as JSON with `code` `invalid_argument`, and the serialized result is at most 1024 bytes

### Requirement: Errors say whether a retry can succeed
The `retryable` field MUST be true for `busy`, `store_busy`, `cancelled`, `deadline_exceeded` and `repair_required`, and false for argument and mode refusals such as `invalid_argument` and `unsupported_mode`.

Evidence: src/error.rs `FoundryError::retryable`, src/mcp.rs `OpError` · tests/mcp.rs::concurrent_engine_calls_one_executes_one_busy, tests/mcp.rs::a_context_stalled_past_the_deadline_returns_deadline_exceeded_and_holds_the_slot

#### Scenario: A busy refusal
- **WHEN** a client's call is refused because another operation is running
- **THEN** the error has `code` `busy` and `retryable` true

#### Scenario: A deadline refusal
- **WHEN** a read call passes its deadline
- **THEN** the error has `code` `deadline_exceeded` and `retryable` true

### Requirement: One operation runs at a time and none wait
The owner SHALL run at most one store operation at a time across all clients and sessions. A valid call arriving while another call's operation runs MUST be refused at once with `busy`, never queued. This includes `status`.

Evidence: src/mcp.rs `run_op`, `take_engine_slot` · tests/mcp.rs::concurrent_engine_calls_one_executes_one_busy, tests/mcp.rs::http_dropped_stream_keeps_slot_and_overload_keeps_control_traffic_serviceable

#### Scenario: Status during an index
- **WHEN** a client calls `status` while a long `index` call is still running
- **THEN** `status` returns a `busy` error with `retryable` true, and the `index` call later completes successfully

#### Scenario: A flood during an index
- **WHEN** forty `status` requests are sent over HTTP while an `index` call holds the store
- **THEN** every request resolves promptly as either a `busy` tool error or a 503 response, and none returns status data

### Requirement: A call waits for a short background step
When the store is held for one step of the owner's own background maintenance, such as the `--watch` file watcher, a tool call SHALL wait for that step, bounded by its own deadline, instead of returning `busy`. No further background step starts while a call waits or runs.

Evidence: src/mcp.rs `take_engine_slot`, src/mcp/owners.rs `try_driver_slot` · src/mcp.rs::tests::foreground_waits_for_a_watch_step_and_blocks_further_source_work

#### Scenario: A call arrives during a background step
- **WHEN** a client calls a tool on an owner launched with `--watch` at the moment the watcher is writing one changed file
- **THEN** the call succeeds after that step instead of returning `busy`

### Requirement: Reads have a five-second deadline
Every tool call other than `index` SHALL run under one 5,000 ms deadline counted from admission. A read that passes it MUST return `deadline_exceeded`, never a success. The deadline is cooperative: the call returns only when its current internal step returns.

Evidence: src/mcp.rs `READ_DEADLINE`, src/mcp/tools.rs `expired` · tests/mcp.rs::a_context_stalled_past_the_deadline_returns_deadline_exceeded_and_holds_the_slot

#### Scenario: A read that stalls past the deadline
- **WHEN** a `context` or `retrieve` call is held inside the store for longer than five seconds
- **THEN** the call returns `deadline_exceeded` once the stalled step returns, not before
- **AND** concurrent `status` calls return `busy` both before and after the five-second mark, and `status` succeeds as soon as the stalled call has returned

### Requirement: Index takes its own timeout
The `index` tool SHALL accept an optional `timeout_ms` from 1 to 1,200,000, default 30,000, and MUST refuse other values with `invalid_argument`. When the timeout passes, indexing stops at the next safe point and keeps the work already committed.

Evidence: src/mcp/tools.rs `index`, src/mcp.rs `INDEX_TIMEOUT_RANGE` · tests/mcp.rs::every_tool_refuses_bad_arguments_with_invalid_argument_and_no_mutation (expiry of a source index over MCP: no test found)

#### Scenario: A timeout outside the range
- **WHEN** a client calls `index` with `timeout_ms` of 0 or 1,200,001
- **THEN** the call returns an `invalid_argument` error

### Requirement: Cancellation stops work at the next safe point
An MCP cancellation of a running call, an HTTP DELETE or expiry of its session, or owner shutdown SHALL stop the operation at its next checkpoint, after the store transaction in progress. Other calls get `busy` until it has stopped. A cancelled read never returns a success.

Evidence: src/mcp.rs `run_op`, `CancelHub`, src/control.rs `Control::check` · tests/mcp.rs::cancelled_index_keeps_committed_work_and_releases_the_slot

#### Scenario: Cancelling an index over stdio
- **WHEN** a client cancels a running `index` call and then polls `status`
- **THEN** `status` returns `busy` until the current transaction ends, then succeeds with a source count above zero and below the full workspace, and a `scan_state` other than `complete`
- **AND** a CLI `status` after the server exits reports the same source count

#### Scenario: Deleting the session over HTTP
- **WHEN** a client sends DELETE for the session whose `index` call is running
- **THEN** the DELETE succeeds, the index stops before finishing, and a new session's `status` shows a partial source count with the scan not complete

### Requirement: Losing the response stream does not release running work
On HTTP, a client that disconnects from the response stream of a running call MUST NOT thereby free the store or the call's admission permit. The operation continues to its own deadline or until it is cancelled.

Evidence: src/mcp.rs `run_op`, `AdmissionGuard` · tests/mcp.rs::http_dropped_stream_keeps_slot_and_overload_keeps_control_traffic_serviceable

#### Scenario: A dropped stream
- **WHEN** a client starts an `index` call over HTTP, drops the connection, and then calls `status` on the same session
- **THEN** `status` returns `busy` because the index is still running

### Requirement: Stdio handles at most sixteen requests at once
On stdio, the owner MUST admit at most 16 requests in flight, counted before a handler starts. A request beyond the limit closes the session with a diagnostic on standard error. Notifications, including cancellation, never count.

Evidence: src/mcp/transport.rs `admit_stdio_item` · src/mcp/transport.rs::tests::stdio_admission_closes_at_the_seventeenth_request_and_passes_notifications

#### Scenario: The seventeenth request
- **WHEN** sixteen requests are unanswered and the client sends a seventeenth
- **THEN** the session is closed
- **AND** a cancellation notification sent while sixteen are in flight is still accepted

### Requirement: HTTP handles at most sixteen requests at once
On HTTP, a POST whose requests would exceed 16 in flight across all sessions MUST be answered 503 with `Retry-After: 1`. Notifications, client responses, GET streams and DELETE never count, so a client can always cancel or close.

Evidence: src/mcp/transport.rs `auth_admission_gate`, `count_jsonrpc_requests` · src/mcp/transport.rs::tests::http_gate_refuses_requests_at_capacity_but_passes_control_traffic

#### Scenario: A request at capacity
- **WHEN** sixteen requests are in flight and an authenticated client posts another request or a batch of requests
- **THEN** the response has status 503 and body `{"error":"handler_admission_exceeded"}`

#### Scenario: Control traffic at capacity
- **WHEN** sixteen requests are in flight and an authenticated client posts a `notifications/cancelled` message, opens a GET stream or sends DELETE
- **THEN** each is accepted

#### Scenario: Capacity recovers
- **WHEN** the in-flight requests have finished and a client sends sixteen further `status` requests
- **THEN** none is answered 503

### Requirement: At most sixteen HTTP sessions are live
The HTTP owner MUST refuse an `initialize` that would create a seventeenth live session. A session's place is freed by DELETE or after it has been idle for the keep-alive period, 300 seconds for an owner launched by the `mcp` command.

Evidence: src/mcp/transport.rs `CappedSessionManager` · tests/mcp.rs::http_caps_live_sessions_at_sixteen, tests/mcp.rs::http_sessions_expire_and_admit_again_after_keep_alive

#### Scenario: The seventeenth session
- **WHEN** sixteen sessions are open and a client sends another `initialize`
- **THEN** the response is not a success

#### Scenario: DELETE frees a place
- **WHEN** one of the sixteen sessions is closed with DELETE and a client sends `initialize` again
- **THEN** the new session is admitted

#### Scenario: Idle sessions expire
- **WHEN** sixteen sessions stay idle for longer than the keep-alive period and a client then sends `initialize`
- **THEN** the new session is admitted

### Requirement: The status tool reports the served store
`status` SHALL return one JSON object describing the store of the launch root: schema version, workspace identity, store location identity, source revision and counts, index and scan states. Its only argument is the optional boolean `semantic_audit`.

Evidence: src/mcp/tools.rs `status`, src/store.rs `StoreStatus` · tests/mcp.rs::stdio_lists_the_seven_tool_catalog_and_serves_it, tests/mcp.rs::malformed_and_unknown_arguments_return_bounded_contract_errors

#### Scenario: Status on a default launch
- **WHEN** a client calls `status` with no arguments
- **THEN** the result text parses as JSON whose `schema` is the current store schema version and whose `store_location_id` equals the one CLI `status` reports for the same store directory

#### Scenario: Status with an unknown argument
- **WHEN** a client calls `status` with `{"anything": true}`
- **THEN** the call returns an `invalid_argument` error

### Requirement: Status sections follow the launch options
`status` SHALL always include a `policy` section, and SHALL include a `roots` list only when extra roots were admitted at launch and a `watch` section only with `--watch`. Sections for other optional features appear only when that feature was configured at launch.

Evidence: src/mcp/tools.rs `status` · tests/multiroot.rs::a_busy_reference_shows_coverage_while_others_serve, tests/watch.rs::shared_http_watches_only_primary_and_failed_bind_releases_store

#### Scenario: Status with extra roots
- **WHEN** a client calls `status` on an owner launched with `--reference ROOT=STORE`
- **THEN** the result has a `roots` array with one entry per admitted root

#### Scenario: Status with the watcher
- **WHEN** a client calls `status` on an owner launched with `--watch`
- **THEN** the result has a `watch` section reporting the watcher's phase and pending work

### Requirement: Closing stdio shuts the owner down cleanly
When a stdio client closes the server's standard input, the owner SHALL stop accepting requests, ask running work to stop, wait for the store transaction in progress and exit with code 0, even if the client never initialized.

Evidence: src/mcp/transport.rs `serve_streams`, src/mcp.rs `Shared::shut_down` · tests/mcp.rs::stdio_eof_exits_after_current_transaction, tests/mcp.rs::stdio_eof_mid_index_cancels_and_exits_after_the_current_transaction

#### Scenario: Input closes before initialization
- **WHEN** the server's standard input is closed without any message having been sent
- **THEN** the process exits with code 0

#### Scenario: Input closes during an index
- **WHEN** a client starts a long `index` call and closes standard input after some batches were committed
- **THEN** the process exits with code 0, and CLI `status` afterwards shows more sources than before the call, fewer than the whole workspace, and a `scan_state` other than `complete`

### Requirement: Terminating the HTTP owner shuts it down cleanly
On an interrupt or terminate signal, the HTTP owner SHALL stop accepting requests, ask running work to stop, wait for the store transaction in progress and exit with code 0, releasing the store. Replies to calls in flight may be lost.

Evidence: src/adapter_cli.rs `serve_mcp`, src/mcp.rs `Shared::shut_down` · tests/mcp.rs::owner_termination_cancels_work_and_exits_after_the_current_transaction

#### Scenario: SIGTERM during an index
- **WHEN** the HTTP owner process receives SIGTERM while an `index` call has committed part of its work
- **THEN** the process exits with code 0, the store can be opened by CLI `status`, the source count lies between the count before the call and the whole workspace, and `scan_state` is not `complete`

### Requirement: An advertised owner publishes and removes its connection record
An HTTP owner launched with `--advertise-owner` SHALL keep a private connection record, `.foundry-owner-v1.json`, in its store directory while it serves, and SHALL remove it when it exits. The record names the token variable, never the token.

Evidence: src/shared_owner.rs `Advertisement` · tests/mcp.rs::closing_short_lived_stdio_bridges_releases_their_upstream_sessions

#### Scenario: The owner exits
- **WHEN** an advertising owner receives SIGTERM and exits
- **THEN** the file `.foundry-owner-v1.json` is no longer present in the store directory

### Requirement: A bridged stdio client's session is retired when it exits
`foundry --store DIR owner-stdio --port PORT --token-env NAME` SHALL relay an advertised owner's tools to a stdio client through one HTTP session, and MUST close that session on the owner when the client closes the bridge's input or the bridge is terminated.

Evidence: src/shared_owner.rs `serve_stdio`, `Bridge` · tests/mcp.rs::closing_short_lived_stdio_bridges_releases_their_upstream_sessions

#### Scenario: Many short-lived bridges
- **WHEN** more bridged clients than the owner's session limit are started one after another, each initializing and then closing its input
- **THEN** every one of them receives a successful `initialize` reply

#### Scenario: Terminated bridges
- **WHEN** the same number of bridged clients are each ended with SIGTERM after initializing
- **THEN** every following bridge still receives a successful `initialize` reply
