# mcp-server Specification

## Purpose
The MCP server is how a coding agent reaches Context Foundry: `foundry --store DIR mcp --root ROOT` serves the project's tools over the Model Context Protocol (MCP). The store is the directory, named by `--store`, that holds the project's index; the root is the project directory that was indexed into it. The server runs either on standard input and output for one client or on an authenticated local HTTP endpoint that several clients share. This spec covers what a client sees at that boundary: starting the server, the list of tools and the flags that change it, the two transports and their limits, how concurrent calls are admitted, the shape of results and errors, cancellation, and shutdown. What each tool returns belongs to the spec of the capability that owns that tool. History and rationale: [002](../../../specs/002-single-owner-serving/spec.md), [003](../../../specs/003-agent-retrieval-context/spec.md), [adapter economics contract](../../../specs/003-agent-retrieval-context/contracts/adapter-economics.md), [007](../../../specs/007-multi-workspace-context/spec.md), [008](../../../specs/008-scoped-durable-memory/spec.md).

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
- **WHEN** the operator starts a stdio server with `--bind`, `--auth-token-env` or `--advertise-owner`, or with `--experimental-task-context --desktop-restore MANIFEST`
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
The owner SHALL open an existing store at startup and MUST NOT create one. When the `--store` directory is missing, startup MUST fail with `store_not_found` before serving. Refusals for a store written by another schema version are specified in store-recovery and apply here unchanged.

Evidence: src/mcp/startup.rs `open_owner` · tests/multiroot.rs::admission_refuses_before_serving_with_named_codes

#### Scenario: A store that was never created
- **WHEN** the operator starts the `mcp` command with a `--store` directory that does not exist
- **THEN** the command exits with a `store_not_found` error on standard error

### Requirement: Serving refuses a store indexed from another root
Startup MUST fail before serving with `wrong_workspace` when the `--store` store was indexed from a root other than `--root`. A missing or foreign store named with `--reference ROOT=STORE`, the option that admits an extra root with its own store, does not stop startup; that case belongs to multi-root-context.

Evidence: src/mcp/startup.rs `open_owner` · tests/mcp.rs::wrong_startup_root_is_refused_and_foreign_text_never_widens_scope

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
While an owner serves a store, a second `mcp` owner for that store, on either transport, MUST fail at startup with `store_busy`, marked retryable, and exit code 3. The running owner keeps serving. There is no takeover, and the second process does not wait for the first to exit.

Evidence: src/mcp/startup.rs `open_owner` · tests/mcp.rs::second_store_owner_is_refused, tests/mcp.rs::every_second_owner_is_refused_as_store_busy_while_the_http_owner_runs

#### Scenario: A second server on the same store
- **WHEN** a second `foundry --store DIR mcp --root ROOT`, on either transport, is started while the first is still running
- **THEN** the second exits with code 3 and a `store_busy` error whose `retryable` is true

### Requirement: CLI commands cannot open a served store
While an owner serves a store, a CLI command that opens that store as its primary store MUST fail with `store_busy` and exit code 3, and the owner MUST keep serving unchanged. A store named with `--reference` that another owner holds does not stop an owner's startup; that case belongs to multi-root-context.

Evidence: src/error.rs `FoundryError::StoreBusy` · tests/mcp.rs::every_second_owner_is_refused_as_store_busy_while_the_http_owner_runs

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

### Requirement: A listener that cannot bind stops startup before the store is opened
The HTTP owner SHALL bind its listener before it opens the store. When the address cannot be bound, for example because another process already listens on the port, startup MUST fail with `invalid_argument` and MUST leave the store unopened and unlocked.

Evidence: src/mcp/transport.rs `serve_desktop_http` · tests/watch.rs::shared_http_watches_only_primary_and_failed_bind_releases_store (the test shows the failure and the free store; the error code itself: no test found)

#### Scenario: The port is already in use
- **WHEN** the operator starts an HTTP owner on a port that another process is listening on
- **THEN** startup fails, and a following open of the same store succeeds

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
On stdio, the owner MUST refuse a message longer than 64 KiB (65,536 bytes), or one that cannot be decoded as a JSON-RPC message, before any tool handler sees it. It MUST then close that session and write one short `frame refused` diagnostic to standard error.

Evidence: src/mcp/transport.rs `serve_streams`, `admit_stdio_item` · tests/mcp.rs::oversized_stdio_frame_closes_session, tests/mcp.rs::a_bad_stdio_frame_closes_only_that_session_with_a_bounded_diagnostic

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
Without extra flags, `tools/list` SHALL return exactly `search`, `context`, `retrieve`, `index`, `status`, `references` and `memory`, each with its fixed description. The serialized listing MUST stay within 1000 tokens counted with OpenAI's `o200k_base` tokenizer.

Evidence: src/mcp/tools.rs `FoundryMcp::for_session` · tests/mcp.rs::stdio_lists_the_seven_tool_catalog_and_serves_it, tests/mcp.rs::the_catalog_and_instructions_are_exact_and_tools_list_stays_within_1000_tokens

#### Scenario: Listing tools on a default launch
- **WHEN** a client calls `tools/list` on a server launched without extra flags
- **THEN** the names are exactly `context`, `index`, `memory`, `references`, `retrieve`, `search` and `status`, with the fixed descriptions, and the serialized result is at most 1000 `o200k_base` tokens

### Requirement: The tool list does not change while serving
The tool list SHALL be decided by the launch flags and MUST NOT change during the life of the server, whatever the state of the index.

Evidence: src/mcp/tools.rs `FoundryMcp::for_session` · tests/mcp.rs::damaged_lexical_index_keeps_status_and_retrieve_and_names_repair

#### Scenario: Index readiness changes
- **WHEN** a client lists tools on a healthy store and again after the search index was damaged
- **THEN** both lists are identical

### Requirement: The no-memory flag removes the memory tool
With `--no-memory`, the owner SHALL omit `memory` from the tool list and MUST refuse `context` with `include_memory: true` as `unsupported_mode`. What happens to saved records is specified in project-memory.

Evidence: src/mcp/tools.rs `FoundryMcp::for_session`, `context` · tests/memory.rs::catalog_names_one_memory_tool_and_no_memory_restores_the_old_catalog

#### Scenario: Listing tools with memory disabled
- **WHEN** a client calls `tools/list` on a server launched with `--no-memory`
- **THEN** the names are `context`, `index`, `references`, `retrieve`, `search` and `status`

#### Scenario: Asking for memory when it is disabled
- **WHEN** a client of that server calls `context` with `include_memory: true`
- **THEN** the call returns an `unsupported_mode` error, and the same call without `include_memory` succeeds

### Requirement: The task-context flag adds the notebook tools
Only with `--experimental-task-context` SHALL the owner list `task_context` (project notebooks) and `diff_impact` (comparing working files with the indexed snapshot). Without the flag neither tool is listed.

Evidence: src/mcp/tools.rs `FoundryMcp::for_session` · tests/task_context.rs::experimental_mcp_tool_is_opt_in_and_matches_cli_state, tests/task_context.rs::source_reads_discover_only_current_linked_rules_and_flag_drift

#### Scenario: The notebook tool is opt-in
- **WHEN** a client lists tools on a server launched without the flag and on one launched with `--experimental-task-context`
- **THEN** `task_context` appears only in the second list

#### Scenario: Calling diff_impact with the flag
- **WHEN** a client of a server launched with the flag calls `diff_impact` naming edited files
- **THEN** the call succeeds

### Requirement: The notebook tool entry stays small
The listed `task_context` entry, its description and input schema together, MUST serialize to fewer than 15,000 bytes, so that adding the notebook tool does not crowd a host's tool catalog.

Evidence: src/mcp/tools.rs `task_context` · tests/task_context.rs::experimental_mcp_tool_is_opt_in_and_matches_cli_state

#### Scenario: Measuring the notebook tool entry
- **WHEN** a client lists tools on a server launched with `--experimental-task-context`
- **THEN** the serialized `task_context` entry is shorter than 15,000 bytes

### Requirement: The task-context flag adds task arguments to context
Only with `--experimental-task-context` SHALL `context` list its task arguments: `task_id`, `task_revision`, `compose_evidence`, `compact_evidence` and `boundary_config`.

Evidence: src/mcp/tools.rs `FoundryMcp::for_session` · tests/task_retrieval.rs::mcp_advertises_only_opted_in_task_context_and_matches_cli_delivery, tests/task_evidence.rs::mcp_composition_is_advertised_only_when_enabled_and_uses_real_result_budget

#### Scenario: Task arguments with the flag
- **WHEN** a client of a server launched with the flag lists tools and calls `context` with a valid `task_id` and `task_revision`
- **THEN** the listed `context` schema includes `task_id`, `compose_evidence` and `compact_evidence`, and the call succeeds within its token budget

### Requirement: The task-context flag adds governance and boundary arguments
Only with `--experimental-task-context` SHALL `context` and `retrieve` list `no_governance`, which omits the notebook rules linked to delivered source, and `index` list `boundary`.

Evidence: src/mcp/tools.rs `FoundryMcp::for_session` · no test found

#### Scenario: Listing with the flag
- **WHEN** a client lists tools on a server launched with `--experimental-task-context`
- **THEN** the `retrieve` schema has a `no_governance` property and the `index` schema has a `boundary` property

### Requirement: Task arguments are refused without the flag
Without `--experimental-task-context`, a `context` call that gives `task_id` with `task_revision`, a `context` or `retrieve` call that gives `no_governance`, and an `index` call that gives `boundary` MUST be refused as `unsupported_mode`.

Evidence: src/mcp/tools.rs `context`, `read_governance`, `index` · tests/task_retrieval.rs::mcp_advertises_only_opted_in_task_context_and_matches_cli_delivery (`no_governance`: no test found)

#### Scenario: Task arguments without the flag
- **WHEN** a client of a server launched without the flag calls `context` with `task_id` and `task_revision`
- **THEN** the listed `context` schema has no `task_id` property and the call returns an `unsupported_mode` error

#### Scenario: Governance and boundary arguments without the flag
- **WHEN** a client of a server launched without the flag calls `retrieve` with `no_governance: true`, or `index` with a `boundary` object
- **THEN** each call returns an `unsupported_mode` error

### Requirement: Task id and revision come together
A `context` call that gives only one of `task_id` and `task_revision`, a `task_id` that is not 1 to 128 letters, digits, `_` or `-`, or a revision below 1 MUST be refused with `invalid_argument`, with or without the flag.

Evidence: src/mcp/tools.rs `context` · tests/task_retrieval.rs::mcp_advertises_only_opted_in_task_context_and_matches_cli_delivery

#### Scenario: Half of a task pair
- **WHEN** a client of a server launched with the flag calls `context` with `task_id` but no `task_revision`, or with `task_revision` and a null `task_id`
- **THEN** the call returns an `invalid_argument` error

### Requirement: The desktop store tool needs a restore manifest
`desktop_store` SHALL be listed only on an HTTP owner launched with `--desktop-restore MANIFEST`, a flag that itself requires `--experimental-task-context`.

Evidence: src/mcp/tools.rs `FoundryMcp::for_session` · tests/mcp.rs::desktop_switch_pins_sessions_and_checks_the_restored_decision_before_selection

#### Scenario: A restored store is admitted
- **WHEN** a client of an HTTP owner launched with `--experimental-task-context --desktop-restore MANIFEST` calls `desktop_store` with `{"op":"describe"}`
- **THEN** the call succeeds and reports the original and selected store locations

### Requirement: Knowledge arguments need a knowledge profile
The `index` argument `knowledge` and the `context` argument `include_briefs` SHALL be listed only with `--knowledge-profile FILE`.

Evidence: src/mcp/tools.rs `FoundryMcp::for_session` · tests/knowledge.rs::mcp_opt_in_watching_generates_changed_areas_and_delivers_exact_derived_context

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
Each listed tool SHALL carry standard MCP annotations. `search`, `context`, `retrieve`, `status`, `references` and `diff_impact` MUST be marked read-only; `index` MUST be marked as writing but not destructive; `memory`, `task_context` and `desktop_store` are marked as writing.

Evidence: src/mcp/tools.rs tool attributes · tests/mcp.rs::tool_annotations_declare_read_only_and_closed_world_semantics (`references`, `diff_impact`, `memory`, `task_context`, `desktop_store`: no test found)

#### Scenario: Reading the annotations
- **WHEN** a client lists tools on a default launch
- **THEN** `search`, `context`, `retrieve` and `status` have `readOnlyHint` true and `openWorldHint` false, and `index` has `readOnlyHint` false, `destructiveHint` false, `idempotentHint` true and `openWorldHint` false

### Requirement: A knowledge profile changes the index annotations
With `--knowledge-profile FILE`, `index` SHALL be listed with `idempotentHint` false, `openWorldHint` true and a description that mentions knowledge maintenance, because it can then start generation through the configured endpoint.

Evidence: src/mcp/tools.rs `FoundryMcp::for_session` · no test found

#### Scenario: Listing index with a knowledge profile
- **WHEN** a client lists tools on a server launched with `--knowledge-profile FILE`
- **THEN** `index` has `idempotentHint` false and `openWorldHint` true

### Requirement: Arguments are validated strictly
`search`, `context`, `retrieve`, `index`, `status` and `references` MUST refuse with `invalid_argument` an undefined argument, a missing required one, a mistyped or out-of-range value, and an optional argument given as `null`.

Evidence: src/mcp.rs `unknown_fields`, `required_str`, `optional_u64` · tests/mcp.rs::malformed_and_unknown_arguments_return_bounded_contract_errors, tests/mcp.rs::every_tool_refuses_bad_arguments_with_invalid_argument_and_no_mutation (`references`: no test found)

#### Scenario: An unknown argument
- **WHEN** a client calls `status` with `{"anything": true}` or `search` with `{"query":"x","extra":1}`
- **THEN** each call returns an `invalid_argument` error

#### Scenario: A missing or mistyped argument
- **WHEN** a client calls `search` without `query`, with a numeric `query`, or with `limit` 65
- **THEN** each call returns an `invalid_argument` error

#### Scenario: A null optional argument
- **WHEN** a client calls `search` with `{"query":"x","limit":null}`
- **THEN** the call returns an `invalid_argument` error

### Requirement: The notebook tools read a null optional argument as omitted
`diff_impact` and `task_context`, listed with `--experimental-task-context`, MUST refuse unknown and mistyped arguments with `invalid_argument`, but SHALL read an optional argument given as `null` as if it were omitted.

Evidence: src/mcp/tools.rs `diff_impact`; src/task_context.rs `parse` · no test found

#### Scenario: A null optional argument to diff_impact
- **WHEN** a client of a server launched with the flag calls `diff_impact` with an optional argument set to `null`
- **THEN** the call behaves as if that argument were absent

### Requirement: Validation happens before any work
Argument validation MUST complete before a call competes for the store, so an invalid call is reported as `invalid_argument` even while another operation is running, and it MUST change nothing in the store.

Evidence: src/mcp/tools.rs tool handlers · tests/mcp.rs::validation_precedes_dispatch_while_the_engine_is_busy, tests/mcp.rs::every_tool_refuses_bad_arguments_with_invalid_argument_and_no_mutation

#### Scenario: An invalid call while the server is busy
- **WHEN** a long `index` call is running and a client calls `search` with `limit: 0`
- **THEN** the call returns `invalid_argument`, whereas a valid `search` at the same moment returns `busy`

#### Scenario: Invalid calls change nothing
- **WHEN** a client sends invalid calls to `search`, `context`, `retrieve`, `index` and `status` and then calls `status`
- **THEN** the source revision, source count and pending count are the same as before

### Requirement: An unlisted tool is a protocol error
A call to a tool name that is not in the tool list MUST be answered with an MCP protocol error, not with a tool result.

Evidence: src/mcp/tools.rs `ServerHandler::call_tool` · tests/mcp.rs::malformed_and_unknown_arguments_return_bounded_contract_errors

#### Scenario: Calling a tool that does not exist
- **WHEN** a client calls a tool named `no_such_tool`
- **THEN** the client receives a protocol-level error rather than a tool result

### Requirement: A successful result is one text block
A successful tool call SHALL return exactly one text block with `isError` false and no `structuredContent` or `resultType` field.

Evidence: src/mcp.rs `text_result` · tests/mcp.rs::raw_emitted_results_are_typed_counted_and_within_every_budget

#### Scenario: Inspecting the raw result
- **WHEN** a client captures the raw JSON result of a successful `search`, `context` or `retrieve` call
- **THEN** it begins with a `content` array holding one `text` block, ends with `"isError":false`, contains neither `resultType` nor `structuredContent`, and is at most 256 KiB long

### Requirement: A result is never larger than 256 KiB
The serialized result, JSON escaping included, of `search`, `context`, `retrieve`, `references`, `memory`, the `index` reports and, with the flag, `task_context` and `diff_impact` MUST NOT exceed 256 KiB. Budgeted reads shrink to fit; `index`, `memory` and `task_context` return `budget_too_small`, not retryable, instead.

Evidence: src/mcp.rs `OUTPUT_BYTE_CAP` · tests/mcp.rs::the_mcp_byte_cap_measures_the_escaped_result_not_the_text (the `budget_too_small` refusal: no test found)

#### Scenario: A report larger than the cap
- **WHEN** a `memory` or `task_context` call would return JSON whose serialized result exceeds 256 KiB
- **THEN** the call returns a `budget_too_small` error whose `retryable` is false

### Requirement: A failed call is one bounded error object
A refused or failed tool call SHALL return `isError` true with one text block holding JSON with `code`, `message` and `retryable`. The serialized result MUST NOT exceed 1024 bytes; the message is shortened to fit.

Evidence: src/mcp.rs `error_result`; src/error.rs `FoundryError::bounded_rendered` · tests/mcp.rs::malformed_and_unknown_arguments_return_bounded_contract_errors, tests/response.rs::error_cap_applies_to_the_final_rendering_and_always_terminates

#### Scenario: Reading an error
- **WHEN** a client makes a tool call that is refused for a bad argument
- **THEN** the result has `isError` true, its text parses as JSON with `code` `invalid_argument`, and the serialized result is at most 1024 bytes

### Requirement: An incomplete index error carries counts only
When an `index` call ends `cancelled`, `deadline_exceeded` or `index_incomplete`, its error object SHALL also hold a `partial` member of counts: `changed`, `unchanged`, `deleted`, `excluded`, `failed`, `pending_sources`, `scan_complete` and `deletions_deferred`. File failure samples go to standard error, at most 20 lines, never into the error object.

Evidence: src/error.rs `PartialIndexCounts` · tests/cli.rs::cli_partial_index_report_on_stdout_with_nonzero_exit (over MCP: no test found)

#### Scenario: An index that ends incomplete
- **WHEN** an `index` call finishes with one file it could not read
- **THEN** the result has `isError` true, `code` `index_incomplete` and a `partial` object whose `failed` is 1, and no file path appears in the error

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
The owner SHALL run at most one store operation at a time per served store, across all clients and sessions. A valid call that needs the store and arrives while another call's operation runs MUST be refused at once with `busy`, never queued. This includes `status`.

Evidence: src/mcp.rs `run_op`, `take_engine_slot` · tests/mcp.rs::concurrent_engine_calls_one_executes_one_busy, tests/mcp.rs::http_dropped_stream_keeps_slot_and_overload_keeps_control_traffic_serviceable

#### Scenario: Status during an index
- **WHEN** a client calls `status` while a long `index` call is still running
- **THEN** `status` returns a `busy` error with `retryable` true, and the `index` call later completes successfully

#### Scenario: A flood during an index
- **WHEN** forty `status` requests are sent over HTTP while an `index` call holds the store
- **THEN** every request resolves promptly as either a `busy` tool error or a 503 response, and none returns status data

### Requirement: Control calls answer without taking the store
Calls that only control a background task or report the owner's own selection SHALL answer without taking the store: `index` with `knowledge` (with `--knowledge-profile`), `index` with `semantic` while semantic preparation runs (with `--semantic-profile`), and `desktop_store` `describe` or a return to the original store. With `--desktop-restore` each store has its own slot.

Evidence: src/mcp/tools.rs `index`, `index_semantic`; src/mcp/desktop.rs `Stores::handle` · no test found

#### Scenario: Describing the desktop store during an index
- **WHEN** a client of an owner launched with `--desktop-restore` calls `desktop_store` with `{"op":"describe"}` while an `index` call holds the store
- **THEN** the call returns the store locations instead of `busy`

### Requirement: A call waits for a short background step
When the store is held for one step of the owner's background maintenance, such as the `--watch` watcher, a tool call SHALL wait for that step within its own deadline instead of returning `busy`. No further background step starts while a call waits or runs, or after shutdown begins.

Evidence: src/mcp.rs `take_engine_slot` · src/mcp.rs::tests::foreground_waits_for_a_watch_step_and_blocks_further_source_work, src/mcp.rs::tests::foreground_unwind_releases_accounting_and_shutdown_never_resumes_watch

#### Scenario: A call arrives during a background step
- **WHEN** a client calls a tool on an owner launched with `--watch` at the moment the watcher is writing one changed file
- **THEN** the call succeeds after that step instead of returning `busy`

### Requirement: A call that expires while waiting does not start
A call whose deadline passes, or that is cancelled, while it waits for a background step MUST NOT start: it returns `deadline_exceeded` or `cancelled` and changes nothing.

Evidence: src/mcp/owners.rs `try_driver_slot` · src/mcp.rs::tests::a_foreground_operation_waits_for_the_drivers_store_step, src/mcp.rs::tests::a_write_cancelled_at_the_slot_handoff_commits_nothing (both built only with the `semantic` and `test-faults` features)

#### Scenario: The deadline passes during the wait
- **WHEN** a call with 100 ms left arrives while a background step holds the store for longer than that
- **THEN** the call returns `deadline_exceeded` after at least 100 ms

#### Scenario: A write is cancelled before it starts
- **WHEN** a `memory` put is cancelled at the moment it obtains the store after waiting for a background step
- **THEN** the call returns `cancelled` and a following `get` of that record returns `not_found`

### Requirement: Reads have a five-second deadline
Every tool call that uses the store, except `index`, SHALL run under a 5,000 ms deadline that starts once its arguments are valid; a read past it MUST return `deadline_exceeded`, never a success. The deadline is cooperative: the call returns once its current step does.

Evidence: src/mcp.rs `READ_DEADLINE` · tests/mcp.rs::a_context_stalled_past_the_deadline_returns_deadline_exceeded_and_holds_the_slot, tests/mcp.rs::a_retrieve_stalled_past_the_deadline_returns_deadline_exceeded_and_holds_the_slot

#### Scenario: A read that stalls past the deadline
- **WHEN** a `context` or `retrieve` call is held inside the store for longer than five seconds
- **THEN** the call returns `deadline_exceeded` once the stalled step returns, not before
- **AND** concurrent `status` calls return `busy` both before and after the five-second mark, and `status` succeeds as soon as the stalled call has returned

### Requirement: A committed write is never reported as expired
A write through `memory` or `task_context` SHALL be stopped by the read deadline only before it commits. Once its change is committed the call MUST return its result even if the deadline has passed, so a saved change is never reported as a failure.

Evidence: src/mcp.rs `run_op` (its `check_after` argument); src/mcp/tools.rs `memory_op` · no test found

#### Scenario: A write that commits late
- **WHEN** a `memory` put commits after the five-second deadline has passed
- **THEN** the call returns the saved record, not `deadline_exceeded`

### Requirement: Index takes its own timeout
The `index` tool SHALL accept an optional `timeout_ms` from 1 to 1,200,000, default 30,000, and MUST refuse other values with `invalid_argument`.

Evidence: src/mcp.rs `INDEX_TIMEOUT_RANGE` · tests/mcp.rs::every_tool_refuses_bad_arguments_with_invalid_argument_and_no_mutation

#### Scenario: A timeout outside the range
- **WHEN** a client calls `index` with `timeout_ms` of 0 or 1,200,001
- **THEN** the call returns an `invalid_argument` error

### Requirement: An index timeout keeps committed work
When the `index` timeout passes, indexing SHALL stop after the batch in progress has been committed, keep the work already committed, and return a `deadline_exceeded` error whose JSON also carries a `partial` object of counts.

Evidence: src/mcp/tools.rs `index`; src/ingest.rs `index_error` · no test found over MCP; the error shape: tests/response.rs::error_cap_applies_to_the_final_rendering_and_always_terminates

#### Scenario: A short timeout on a large workspace
- **WHEN** a client calls `index` with `timeout_ms` 1 on a workspace with many changed files
- **THEN** the call returns a `deadline_exceeded` error whose JSON holds a `partial` object of counts, and sources committed before the timeout stay indexed

### Requirement: Cancellation stops work at the next checkpoint
An MCP cancellation of a running call, an HTTP DELETE of its session, or owner shutdown SHALL stop the operation at its next checkpoint, which for indexing comes after the batch in progress has been committed. Other calls get `busy` until it has stopped.

Evidence: src/mcp.rs `CancelHub`; src/control.rs `Control::check` · tests/mcp.rs::cancelled_index_keeps_committed_work_and_releases_the_slot, tests/mcp.rs::http_dropped_stream_keeps_slot_and_overload_keeps_control_traffic_serviceable

#### Scenario: Cancelling an index over stdio
- **WHEN** a client cancels a running `index` call and then polls `status`
- **THEN** `status` returns `busy` until the current transaction ends, then succeeds with a source count above zero and below the full workspace, and a `scan_state` other than `complete`
- **AND** a CLI `status` after the server exits reports the same source count

#### Scenario: Deleting the session over HTTP
- **WHEN** a client sends DELETE for the session whose `index` call is running
- **THEN** the DELETE succeeds, the index stops before finishing, and a new session's `status` shows a partial source count with the scan not complete

### Requirement: A cancelled or expired read never succeeds
When a read is cancelled, including by expiry of its HTTP session, it MUST return `cancelled` instead of a success.

Evidence: src/mcp.rs `run_op`; src/mcp/tools.rs `expired` · no test found

#### Scenario: Cancelling a read
- **WHEN** a client cancels a running `context` call before it returns
- **THEN** the call does not return a successful result

### Requirement: Losing the response stream does not release running work
On HTTP, a client that disconnects from the response stream of a running call MUST NOT thereby free the store or the call's place among the 16 requests the owner handles at once (see "HTTP handles at most sixteen requests at once"). The operation continues to its own deadline or until it is cancelled.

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
On HTTP, a POST whose requests would exceed 16 in flight across all sessions MUST be answered 503. Notifications, client responses, GET streams and DELETE never count, so a client can always cancel or close.

Evidence: src/mcp/transport.rs `auth_admission_gate`, `count_jsonrpc_requests` · src/mcp/transport.rs::tests::http_gate_refuses_requests_at_capacity_but_passes_control_traffic, tests/mcp.rs::http_dropped_stream_keeps_slot_and_overload_keeps_control_traffic_serviceable

#### Scenario: A request at capacity
- **WHEN** sixteen requests are in flight and an authenticated client posts another request or a batch of requests
- **THEN** the response has status 503

#### Scenario: Control traffic at capacity
- **WHEN** sixteen requests are in flight and an authenticated client posts a `notifications/cancelled` message, opens a GET stream or sends DELETE
- **THEN** each is accepted

#### Scenario: Capacity recovers
- **WHEN** the in-flight requests have finished and a client sends sixteen further `status` requests
- **THEN** none is answered 503

### Requirement: An HTTP capacity refusal says when to retry
A 503 capacity refusal SHALL carry the body `{"error":"handler_admission_exceeded"}` and the header `Retry-After: 1`.

Evidence: src/mcp/transport.rs `refusal` · no test found

#### Scenario: Reading a capacity refusal
- **WHEN** a POST is refused because sixteen requests are in flight
- **THEN** the response body is `{"error":"handler_admission_exceeded"}` and `Retry-After` is `1`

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
`status` SHALL return one JSON object for the launch root's store: schema version, workspace identity (a hash of the indexed root), store location identity (a hash of the store path), source revision (raised by each saved source change), source and pending counts, and search index and last scan state. Its only argument is the optional boolean `semantic_audit`.

Evidence: src/mcp/tools.rs `status`; src/store.rs `StoreStatus` · tests/mcp.rs::stdio_lists_the_seven_tool_catalog_and_serves_it

#### Scenario: Status on a default launch
- **WHEN** a client calls `status` with no arguments
- **THEN** the result text parses as JSON whose `schema` is the current store schema version and whose `store_location_id` equals the one CLI `status` reports for the same store directory

#### Scenario: Status with an unknown argument
- **WHEN** a client calls `status` with `{"anything": true}`
- **THEN** the call returns an `invalid_argument` error

### Requirement: Status sections follow the launch options
`status` SHALL always include a `policy` section, and SHALL include a `roots` list only when extra roots were admitted at launch and a `watch` section only with `--watch`.

Evidence: src/mcp/tools.rs `status` · tests/multiroot.rs::a_busy_reference_shows_coverage_while_others_serve, tests/watch.rs::shared_http_watches_only_primary_and_failed_bind_releases_store, tests/policy.rs::the_mcp_owner_serves_routes_reports_and_rolls_back_by_restart

#### Scenario: Status on a default launch has a policy section
- **WHEN** a client calls `status` on an owner launched without `--policy-config`
- **THEN** the result has `policy` equal to `{"state":"disabled"}`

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
- **THEN** the process exits with code 0, and CLI `status` afterwards shows at least as many sources as before the call, fewer than the whole workspace, and a `scan_state` other than `complete`

### Requirement: Terminating the HTTP owner shuts it down cleanly
On an interrupt or terminate signal, the HTTP owner SHALL stop accepting requests, ask running work to stop, wait for the store transaction in progress and exit with code 0, releasing the store. Replies to calls in flight may be lost.

Evidence: src/adapter_cli.rs `serve_mcp`, src/mcp.rs `Shared::shut_down` · tests/mcp.rs::owner_termination_cancels_work_and_exits_after_the_current_transaction

#### Scenario: SIGTERM during an index
- **WHEN** the HTTP owner process receives SIGTERM while an `index` call has committed part of its work
- **THEN** the process exits with code 0, the store can be opened by CLI `status`, the source count lies between the count before the call and the whole workspace, and `scan_state` is not `complete`

### Requirement: A bridged stdio client's session is retired when it exits
`foundry --store DIR owner-stdio --port PORT --token-env NAME` SHALL relay the tools of an HTTP owner launched with `--advertise-owner` (see client-setup) to a stdio client through one HTTP session, and MUST close that session on the owner when the client closes the bridge's input or the bridge is terminated.

Evidence: src/shared_owner.rs `serve_stdio`, `Bridge` · tests/mcp.rs::closing_short_lived_stdio_bridges_releases_their_upstream_sessions

#### Scenario: Many short-lived bridges
- **WHEN** more bridged clients than the owner's session limit are started one after another, each initializing and then closing its input
- **THEN** every one of them receives a successful `initialize` reply

#### Scenario: Terminated bridges
- **WHEN** the same number of bridged clients are each ended with SIGTERM after initializing
- **THEN** every following bridge still receives a successful `initialize` reply
