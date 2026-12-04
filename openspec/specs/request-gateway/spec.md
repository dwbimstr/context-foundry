# request-gateway Specification

## Purpose
The request gateway is an optional local forwarder between one coding host (OMP 18.6.0) and one model provider route (Z.ai `glm-5.3-flash` chat completions), so that Foundry can meter the model requests the host actually sends. `foundry gateway` runs the forwarder in the foreground; `foundry gateway-omp` is the launcher that starts it, builds a fresh host profile that routes through it, runs the host and cleans up afterwards. The gateway only meters: it forwards an accepted request unchanged, records what the provider reported, and refuses anything it cannot meter honestly.

Terms used below. The *upstream* is the provider endpoint the gateway forwards to. The *host* is the OMP process that sends requests to the gateway. An *attempt* is one request the gateway accepted and sent upstream. A *receipt* is the one record the gateway keeps per attempt. The *run directory* is the private directory one gateway run creates for its token, description file and receipt log. *Admission* is the gateway's willingness to accept new attempts. The *generation slot* is the single place for an attempt in progress. A *local refusal* is a request the gateway rejects itself, without contacting the upstream.

History and rationale: [003 agent retrieval context, T004](../../../specs/003-agent-retrieval-context/spec.md) and its [adapter economics contract](../../../specs/003-agent-retrieval-context/contracts/adapter-economics.md).

## Requirements

### Requirement: Two commands that never open the project store
The gateway SHALL be started only by `foundry gateway --config FILE` (the foreground forwarder) or `foundry gateway-omp` (the launcher). Neither command SHALL open the project store, so a gateway can run beside an MCP server that owns the same store.

Evidence: `src/gateway.rs` `run` · `tests/gateway.rs::the_gateway_runs_beside_an_mcp_store_owner_without_opening_the_store`

#### Scenario: Gateway beside a store owner
- **GIVEN** an MCP server is running and holds a project store
- **WHEN** `foundry --store <that store> gateway --config FILE` is started and a request is forwarded through it
- **THEN** the gateway starts and forwards the request
- **AND** the MCP server's `status` tool keeps answering without error

### Requirement: Unix hosts only
On a platform that is not unix, `foundry gateway` and `foundry gateway-omp` MUST refuse to run and report that the platform is unsupported.

Evidence: `src/adapter_cli.rs` `AdapterCommand::Gateway` and `AdapterCommand::GatewayOmp` dispatch · no test found

#### Scenario: Non-unix platform
- **WHEN** either gateway command is run on a platform that is not unix
- **THEN** the command fails with a platform-unsupported error and nothing is started

### Requirement: Strict version 1 configuration file
The configuration SHALL be one strict JSON object of at most 64 KiB with `v: 1`. A file that is larger, repeats a key, has trailing data, nests deeper than 64 levels, is not UTF-8, has an unknown key or names another version MUST be refused with `invalid_argument`.

Evidence: `src/gateway.rs` `parse_config`, `strict_parse` · `tests/gateway.rs::config_refusals_name_their_codes_and_create_nothing`; `src/gateway.rs::tests::strict_parse_rejects_duplicates_trailing_data_and_depth_over_64`

#### Scenario: Unknown configuration key
- **WHEN** `foundry gateway --config FILE` is run with a configuration that has an extra key
- **THEN** the command exits unsuccessfully with error code `invalid_argument`

#### Scenario: Oversized configuration
- **WHEN** the configuration file is larger than 64 KiB
- **THEN** the command exits unsuccessfully with error code `invalid_argument`

### Requirement: Configuration keys and ranges
The configuration SHALL give `port` (an integer from 0 to 65535), `upstream`, `model`, `mode`, `credential_env` and `run_dir` (an absolute path of at most 4096 bytes), and MAY give `log_bytes` (65536 to 16777216, never null). A missing, mistyped or out-of-range value MUST be refused with `invalid_argument`.

Evidence: `src/gateway.rs` `parse_config` · `src/gateway.rs::tests::config_accepts_the_pinned_profile_and_refuses_everything_else`

#### Scenario: Receipt log cap out of range
- **WHEN** the configuration sets `log_bytes` to 65535, to a value above 16777216, or to null
- **THEN** `foundry gateway` exits unsuccessfully with error code `invalid_argument`

#### Scenario: Relative run directory
- **WHEN** the configuration sets `run_dir` to a relative path
- **THEN** `foundry gateway` exits unsuccessfully with error code `invalid_argument`

### Requirement: An optional task view packet is checked at start
The configuration MAY give `task_view`: an absolute path to a regular file, not a symbolic link, holding one valid strict-JSON task view packet of at most 1 MiB. Any other value MUST be refused with `invalid_argument`.

Evidence: `src/gateway.rs` `parse_config` · `tests/gateway.rs::exported_view_applies_at_final_bytes_refuses_broken_bindings_and_replays_after_restart` (accepted packet only)

#### Scenario: A relative packet path
- **WHEN** the configuration sets `task_view` to a relative path
- **THEN** `foundry gateway` exits unsuccessfully with error code `invalid_argument`

### Requirement: An optional task view owner needs a packet and its own token name
The configuration MAY give `task_view_owner`: a loopback MCP URL and a token variable name. It MUST be refused with `invalid_argument` when no `task_view` is given or when its token variable is `credential_env` or `FOUNDRY_GATEWAY_TOKEN`.

Evidence: `src/gateway.rs` `parse_config` · no test found

#### Scenario: An owner without a packet
- **WHEN** the configuration gives `task_view_owner` and no `task_view`
- **THEN** `foundry gateway` exits unsuccessfully with error code `invalid_argument`

### Requirement: A refused configuration creates nothing
When `foundry gateway` refuses its configuration or its credential, it MUST NOT create the run directory or any file, and its error output MUST NOT contain the upstream key.

Evidence: `src/gateway.rs` `run` · `tests/gateway.rs::config_refusals_name_their_codes_and_create_nothing`

#### Scenario: Refusal leaves no trace
- **WHEN** `foundry gateway` is run with any refused configuration while the upstream key variable is set
- **THEN** the configured run directory does not exist afterwards
- **AND** the error output does not contain the key

### Requirement: Only the pinned model and the two exact provider routes
The gateway SHALL accept only `model: "glm-5.3-flash"` and an `upstream` that is exactly `https://api.z.ai/api/coding/paas/v4` (the Coding Plan route) or `https://api.z.ai/api/paas/v4` (the standard token-billed route). Any other model or upstream MUST be refused with `gateway_feature_unsupported`.

Evidence: `src/gateway.rs` `parse_config` · `src/gateway.rs::tests::both_zai_billing_routes_are_exact_and_credentials_cannot_replace_process_config`

#### Scenario: Near-miss upstream
- **WHEN** the configuration gives a Z.ai base with `http`, a trailing slash, a query string or user information, or another site altogether
- **THEN** `foundry gateway` exits unsuccessfully with error code `gateway_feature_unsupported`

#### Scenario: Another model
- **WHEN** the configuration sets `model` to anything other than `glm-5.3-flash`
- **THEN** `foundry gateway` exits unsuccessfully with error code `gateway_feature_unsupported`

### Requirement: Meter mode only
The gateway SHALL run only with `mode: "meter"`, in which it observes and records but sets no token limit. `mode: "enforce"` and any `limits` key MUST be refused with `gateway_feature_unsupported`; any other `mode` value MUST be refused with `invalid_argument`.

Evidence: `src/gateway.rs` `parse_config` · `tests/gateway.rs::config_refusals_name_their_codes_and_create_nothing`

#### Scenario: Enforce mode requested
- **WHEN** the configuration sets `mode` to `enforce`
- **THEN** `foundry gateway` exits unsuccessfully with error code `gateway_feature_unsupported`

#### Scenario: Limits requested
- **WHEN** the configuration contains a `limits` key
- **THEN** `foundry gateway` exits unsuccessfully with error code `gateway_feature_unsupported`

### Requirement: The configuration names the upstream key, never holds it
The configuration SHALL give only the name of the environment variable that holds the upstream key (`credential_env`). The name MUST match `[A-Za-z_][A-Za-z0-9_]*` within 256 bytes and MUST NOT be a name reserved for the host environment, proxy or certificate settings, or the local token; otherwise it is refused with `invalid_argument`.

Evidence: `src/gateway.rs` `parse_config` · `src/gateway.rs::tests::both_zai_billing_routes_are_exact_and_credentials_cannot_replace_process_config`

#### Scenario: Credential name collides with a reserved name
- **WHEN** the configuration sets `credential_env` to `HTTPS_PROXY`, `SSL_CERT_FILE`, `PATH`, `PI_NO_TITLE` or `FOUNDRY_GATEWAY_TOKEN`
- **THEN** the configuration is refused with `invalid_argument`

#### Scenario: Malformed variable name
- **WHEN** the configuration sets `credential_env` to `1-bad`
- **THEN** the configuration is refused with `invalid_argument`

### Requirement: A missing upstream key refuses the start
When the variable named by `credential_env` is unset, empty or blank, `foundry gateway` MUST refuse with `gateway_credential_missing`.

Evidence: `src/gateway.rs` `take_credential` · `tests/gateway.rs::config_refusals_name_their_codes_and_create_nothing`

#### Scenario: Credential variable is blank
- **WHEN** `foundry gateway` is started and the named variable is unset, empty or only spaces
- **THEN** the command exits unsuccessfully with error code `gateway_credential_missing`
- **AND** the run directory is not created

### Requirement: The run directory must not already exist
Each gateway run SHALL create its run directory itself. When the directory already exists the gateway MUST refuse with `invalid_argument` and leave every file in it untouched.

Evidence: `src/gateway.rs` `create_run_dir` · `tests/gateway.rs::an_existing_run_dir_is_refused_and_a_fresh_run_has_a_new_identity`

#### Scenario: Run directory already exists
- **GIVEN** a previous run left a run directory with receipts and another file in it
- **WHEN** `foundry gateway` is started with the same `run_dir`
- **THEN** the command exits unsuccessfully with error code `invalid_argument`
- **AND** the existing receipts and the other file are unchanged

### Requirement: A fresh session and token for every run
Each run SHALL have a new session identifier and a new local bearer token of 64 lowercase hexadecimal characters, written to a `token` file in the run directory. Nothing carries over from an earlier run.

Evidence: `src/gateway.rs` `generate_token`, `run` · `tests/gateway.rs::an_existing_run_dir_is_refused_and_a_fresh_run_has_a_new_identity`

#### Scenario: Two runs
- **WHEN** a second gateway run is started with a new `run_dir`
- **THEN** its session identifier and its token differ from the first run's
- **AND** its token is 64 lowercase hexadecimal characters

### Requirement: Run files are private to the owner
The gateway SHALL create the run directory with owner-only access (mode 0700) and its `token` file and `gateway.json` description file with owner-only read and write (mode 0600), each created exclusively so an existing file is never reused.

Evidence: `src/gateway.rs` `create_run_dir`, `write_private_exclusive` · no test found

#### Scenario: Inspecting a running gateway's files
- **WHEN** an operator lists the run directory of a running gateway with `ls -l`
- **THEN** the directory is accessible only to its owner and the two files are readable and writable only by their owner

### Requirement: A failed start removes what it created
A start that fails after the run directory was created (for example because the port cannot be bound) SHALL remove the files it created and the directory before exiting with an error.

Evidence: `src/gateway.rs` `remove_failed_start`, `run` · no test found

#### Scenario: Port already in use
- **WHEN** `foundry gateway` is started with a `port` another process holds
- **THEN** the command exits unsuccessfully and the run directory does not exist afterwards

### Requirement: Ready line with names and paths only
Once listening, the gateway SHALL print one JSON line on standard output with `v`, `url`, `port`, `session_id`, `run_dir`, `token_file`, `token_env`, `upstream`, `billing_mode` and `omp_models_yml` (the host configuration text for this run). The line MUST NOT contain the token or the upstream key.

Evidence: `src/gateway.rs` `start` · `tests/gateway/zai.rs::standard_api_uses_the_configured_proxy_and_keeps_unreported_cost_unknown`

#### Scenario: Standard route selected
- **WHEN** the gateway is started with the standard Z.ai base as `upstream`
- **THEN** the ready line reports that upstream and `billing_mode: "standard_api"`

#### Scenario: Coding Plan route selected
- **WHEN** the gateway is started with the Coding Plan base as `upstream`
- **THEN** the ready line reports `billing_mode: "coding_plan"`

#### Scenario: Token stays out of the output
- **WHEN** a gateway run ends
- **THEN** its standard output and standard error contain neither the local token nor the upstream key

### Requirement: Loopback listener
The gateway SHALL listen only on `127.0.0.1`. With `port: 0` the operating system chooses the port, and the ready line reports the port chosen.

Evidence: `src/gateway.rs` `start` · `tests/gateway.rs::auth_origin_host_query_and_route_refusals` (port chosen by the system; the loopback-only bind itself has no test found)

#### Scenario: System-assigned port
- **WHEN** the gateway is started with `port: 0`
- **THEN** the ready line names a port and an authenticated `GET /health` on `127.0.0.1` at that port answers

### Requirement: Only two routes are exposed
The gateway SHALL serve only `POST /v1/chat/completions` and `GET /health`. Without contacting the upstream it MUST refuse any other path (404 `gateway_feature_unsupported`), another method on either path (405 `gateway_feature_unsupported`), an `Upgrade` header (400 `gateway_feature_unsupported`) and any query string (400 `invalid_argument`).

Evidence: `src/gateway.rs` `handle` · `tests/gateway.rs::auth_origin_host_query_and_route_refusals`

#### Scenario: Query string
- **WHEN** an authenticated client sends `POST /v1/chat/completions?model=other`
- **THEN** the reply is 400 with code `invalid_argument` and nothing reaches the upstream

#### Scenario: Unknown path and wrong method
- **WHEN** an authenticated client sends `POST /v1/other` or `GET /v1/chat/completions`
- **THEN** the reply is 404 or 405 respectively, with code `gateway_feature_unsupported`

### Requirement: Refusal replies are fixed and carry no cross-origin headers
Every local refusal SHALL be a JSON body `{"error":{"code","message"}}` whose message is fixed text that never quotes the request, the upstream, the token or the key. No gateway response SHALL carry an `access-control-*` header.

Evidence: `src/gateway.rs` `refusal`, `json_response` · `tests/gateway.rs::auth_origin_host_query_and_route_refusals`

#### Scenario: Refusal shape
- **WHEN** a request is refused for a wrong token, a browser origin or an unknown path
- **THEN** the reply body has `error.code` and the response has no `access-control-*` header

### Requirement: Origin, host and bearer are checked before any body is read
For both routes the gateway SHALL check, in order and before reading a body: an `Origin` header is refused with 403 `gateway_forbidden_origin`; a `Host` that is not exactly `127.0.0.1:<bound port>` with 403 `gateway_bad_host`; a missing or wrong `Authorization: Bearer <token>` with 401 `gateway_unauthorized`.

Evidence: `src/gateway.rs` `handle`, `bearer_ok` · `tests/gateway.rs::auth_origin_host_query_and_route_refusals`; `src/gateway.rs::tests::bearer_comparison_checks_content_and_length`

#### Scenario: Wrong token with a large declared body
- **WHEN** a client sends request headers with a wrong bearer token and a large `Content-Length`, and sends no body
- **THEN** the gateway answers 401 `gateway_unauthorized` without waiting for the body

#### Scenario: Browser origin with a valid token
- **WHEN** a request carries an `Origin` header and a valid token
- **THEN** the reply is 403 `gateway_forbidden_origin`

#### Scenario: Host is localhost by name
- **WHEN** an authenticated request carries `Host: localhost:<port>`
- **THEN** the reply is 403 `gateway_bad_host`

#### Scenario: Token with one extra or one missing character
- **WHEN** a request carries the run's token with a character added or removed
- **THEN** the reply is 401 `gateway_unauthorized`

### Requirement: Authenticated health report
`GET /health` with the run's bearer token SHALL return a JSON object with `v: 1`, `ready: true`, `session_id`, `mode: "meter"`, `admission` (`open` or `closed`), `attempts` and `refused` (local refusals counted by code). It MUST NOT contain the token or the upstream key.

Evidence: `src/gateway.rs` `health` · `tests/gateway.rs::auth_origin_host_query_and_route_refusals`

#### Scenario: Health on a fresh run
- **WHEN** an authenticated client requests `GET /health` before any model request
- **THEN** the reply reports `ready: true`, `mode: "meter"`, `admission: "open"`, `attempts: 0` and this run's `session_id`

#### Scenario: Health without a token
- **WHEN** a client requests `GET /health` without a bearer token
- **THEN** the reply is 401 `gateway_unauthorized`

### Requirement: At most eight connections
The gateway SHALL serve at most eight connections at a time and MUST close an excess connection without reading from it or replying. A connection that ends SHALL free its place for a later one.

Evidence: `src/gateway.rs` `Server::serve` · `tests/gateway.rs::the_ninth_connection_is_closed_unread`

#### Scenario: Ninth connection
- **GIVEN** eight connections to the gateway are open
- **WHEN** a ninth connection is opened
- **THEN** it is closed promptly without a reply
- **AND** after the others close, an authenticated health check succeeds again

### Requirement: Request header bounds
The gateway SHALL bound request headers to 16 KiB and MUST cut a connection whose headers are not complete within five seconds. Neither case reaches the upstream.

Evidence: `src/gateway.rs` `serve_connection` · `tests/gateway.rs::oversized_headers_and_slow_headers_are_cut`

#### Scenario: Oversized headers
- **WHEN** a client sends more than 16 KiB of request headers
- **THEN** the request fails with a client-error status or a closed connection, before any body is read

#### Scenario: Headers never finish
- **WHEN** a client sends part of a request head and then stops
- **THEN** the gateway closes the connection after about five seconds

### Requirement: One generation at a time, none queued
The gateway SHALL allow one model request in progress and queue none. A request arriving while the generation slot is held MUST be refused with 429 `gateway_busy` and the response header `rate_limit_type: max_parallel_requests`; it sends nothing upstream and is not an attempt.

Evidence: `src/gateway.rs` `chat`, `admit_slot_with` · `tests/gateway.rs::a_second_concurrent_post_is_busy_and_never_sent_upstream`

#### Scenario: Second request during a stream
- **GIVEN** one request is streaming through the gateway
- **WHEN** a second authenticated request is posted
- **THEN** the reply is 429 with code `gateway_busy` and header `rate_limit_type: max_parallel_requests`
- **AND** the upstream received only the first request and `/health` still reports one attempt

### Requirement: The slot is held until the receipt is recorded
The generation slot SHALL be taken after the origin, host and bearer checks and before the encoding and content-type checks, and held through reading the body, validation, the upstream exchange and the recording of the receipt. It SHALL be free for the next request as soon as that receipt is recorded.

Evidence: `src/gateway.rs` `finalize`, `Attempt` · `tests/gateway.rs::a_second_concurrent_post_is_busy_and_never_sent_upstream`

#### Scenario: Slot released
- **WHEN** a stream completes and its receipt is recorded
- **THEN** the next authenticated request is accepted and forwarded

### Requirement: Request encoding and content type
Before reading a model request's body the gateway MUST refuse a `Content-Encoding` other than `identity` with 415 `gateway_feature_unsupported` and a `Content-Type` other than `application/json` with 415 `invalid_argument`. Nothing is sent upstream and no attempt is recorded.

Evidence: `src/gateway.rs` `chat` · `tests/gateway.rs::every_refused_request_reaches_nothing_upstream`

#### Scenario: Compressed body
- **WHEN** an authenticated request is posted with `Content-Encoding: gzip`
- **THEN** the reply is 415 `gateway_feature_unsupported`

#### Scenario: Plain-text body
- **WHEN** an authenticated request is posted with `Content-Type: text/plain`
- **THEN** the reply is 415 `invalid_argument`

### Requirement: Request body size limit
The gateway MUST refuse a model request body larger than 4 MiB with 413 `request_too_large`: at once when the declared `Content-Length` is over the limit, and during the read when a streamed body grows past it. Nothing is sent upstream and no attempt is recorded.

Evidence: `src/gateway.rs` `chat`, `read_body` · `tests/gateway.rs::every_refused_request_reaches_nothing_upstream`

#### Scenario: Declared length over the limit
- **WHEN** an authenticated request declares a `Content-Length` one byte over 4 MiB
- **THEN** the reply is 413 `request_too_large` and `/health` reports no attempt

#### Scenario: Streamed body over the limit
- **WHEN** an authenticated client streams more than 4 MiB without declaring a length
- **THEN** the request is refused with 413 or the connection is closed, and nothing reaches the upstream

### Requirement: The request body must be strict JSON
The gateway MUST refuse with 400 `invalid_argument`, before contacting the upstream, a body that is not valid UTF-8, is not JSON, repeats an object key, or nests more than 64 levels deep. A body nested exactly 64 levels is accepted.

Evidence: `src/gateway.rs` `strict_parse` · `tests/gateway.rs::every_refused_request_reaches_nothing_upstream`; `tests/gateway.rs::nesting_depth_64_is_accepted_and_65_is_refused`

#### Scenario: Duplicate keys
- **WHEN** an authenticated request body repeats an object key
- **THEN** the reply is 400 `invalid_argument`

#### Scenario: Nesting at and past the limit
- **WHEN** one request nested 64 levels deep and one nested 65 levels deep are posted
- **THEN** the first is forwarded and the second is refused with 400 `invalid_argument`

### Requirement: Only the pinned streaming request is forwarded
The gateway SHALL forward only a streaming chat completion for the pinned model: `model` equal to `glm-5.3-flash`, `stream` equal to `true`, and no top-level field outside the set OMP 18.6.0 sends. Anything else MUST be refused with 400 `gateway_feature_unsupported` before contacting the upstream.

Evidence: `src/gateway.rs` `validate_request`, `TOP_LEVEL_KEYS` · `tests/gateway.rs::every_refused_request_reaches_nothing_upstream`

#### Scenario: Non-streaming request
- **WHEN** an authenticated request sets `stream` to `false` or omits it
- **THEN** the reply is 400 `gateway_feature_unsupported`

#### Scenario: Another model
- **WHEN** an authenticated request names a model other than `glm-5.3-flash`
- **THEN** the reply is 400 `gateway_feature_unsupported`

#### Scenario: Extra top-level field
- **WHEN** an authenticated request adds a top-level field other than `model`, `messages`, `stream`, `stream_options`, `tools`, `tool_choice`, `max_tokens`, `reasoning_effort`, `temperature`, `top_p`, `tool_stream` or `thinking`
- **THEN** the reply is 400 `gateway_feature_unsupported`

### Requirement: Optional request fields are limited to the pinned values
When present, `max_tokens` MUST be 1 to 131072, `reasoning_effort` one of `low`, `high` or `max`, `stream_options` exactly `{include_usage: <bool>}`, `thinking` exactly `{type: enabled|disabled}`, and `tool_choice` `auto`, `none`, `required` or one named function; otherwise the request is refused with 400 `gateway_feature_unsupported`.

Evidence: `src/gateway.rs` `validate_request`, `validate_tool_choice` · `src/gateway.rs::tests::profile_refuses_everything_outside_the_pin`

#### Scenario: Output limit over the model's maximum
- **WHEN** an authenticated request sets `max_tokens` to 131073
- **THEN** the reply is 400 `gateway_feature_unsupported`

### Requirement: Messages and tools are limited to text and functions
`messages` MUST be a non-empty array of `system`, `user`, `assistant` and `tool` messages with string or text-only content, and `tools` MUST be function definitions. Any other role, content part, field or tool type is refused with 400 `gateway_feature_unsupported`.

Evidence: `src/gateway.rs` `validate_messages`, `validate_tools` · `src/gateway.rs::tests::profile_refuses_everything_outside_the_pin`; `src/gateway.rs::tests::pinned_fixtures_are_inside_the_request_profile`

#### Scenario: Image content
- **WHEN** an authenticated request contains an image content part
- **THEN** the reply is 400 `gateway_feature_unsupported` and nothing reaches the upstream

#### Scenario: Assistant message with neither content nor tool calls
- **WHEN** an authenticated request contains an assistant message that has no `content` and no `tool_calls`
- **THEN** the reply is 400 `gateway_feature_unsupported`

#### Scenario: Recorded host requests
- **WHEN** the recorded OMP 18.6.0 requests for a plain turn, a tool continuation and a judge call are posted
- **THEN** each is accepted and forwarded

### Requirement: Optional context identifiers are validated
A request MAY carry one `X-Foundry-Context-Ids` header naming the Foundry context deliveries it used: at most 4 KiB holding at most 64 distinct lowercase version-4 UUIDs, comma separated. Any other value MUST be refused with 400 `invalid_argument` before the upstream is contacted.

Evidence: `src/gateway.rs` `parse_context_ids` · `tests/gateway.rs::every_refused_request_reaches_nothing_upstream`; `src/gateway.rs::tests::context_ids_are_bounded_distinct_canonical_uuids`

#### Scenario: Malformed identifier
- **WHEN** an authenticated request carries `X-Foundry-Context-Ids: not-a-uuid`
- **THEN** the reply is 400 `invalid_argument` and nothing reaches the upstream

#### Scenario: Repeated or uppercase identifier
- **WHEN** the header repeats an identifier, writes one in uppercase, or lists more than 64
- **THEN** the reply is 400 `invalid_argument`

### Requirement: Accepted context identifiers are recorded on the receipt
The gateway SHALL record a request's accepted context identifiers on its receipt in the order supplied. The header is never forwarded to the upstream.

Evidence: `src/gateway.rs` `chat`, `finalize` · `tests/gateway.rs::a_full_log_closes_admission_before_the_send_that_cannot_fit`

#### Scenario: Identifiers recorded
- **WHEN** an accepted request carries 64 valid identifiers
- **THEN** the attempt's receipt lists the same identifiers in the same order

### Requirement: Local refusals are counted but are never attempts
Every request that reaches the gateway and is refused locally SHALL be counted by its error code in `/health` and in the final summary line. A local refusal MUST NOT be counted as an attempt and MUST NOT produce a receipt.

Evidence: `src/gateway.rs` `Shared::refuse`, `Book::record_refusal` · `tests/gateway.rs::local_refusals_are_counted_by_code_in_health_and_the_summary`

#### Scenario: Refusals in health
- **WHEN** two requests with a wrong token, one with a query string and one to an unknown path are sent
- **THEN** `/health` reports `refused` counts of 2 for `gateway_unauthorized`, 1 for `invalid_argument` and 1 for `gateway_feature_unsupported`, with `attempts: 0`

### Requirement: A configured task view that cannot be applied refuses before the upstream
With a configured `task_view` (see host-task-views), a request that does not match it MUST be refused with 400 `task_view_mismatch`; with a `task_view_owner` whose current view is unavailable, with 403 `task_view_unavailable`. Neither reaches the upstream or is an attempt.

Evidence: `src/gateway.rs` `chat` · `tests/gateway.rs`: `exported_view_applies_at_final_bytes_refuses_broken_bindings_and_replays_after_restart`, `live_owner_resolution_obeys_the_shorter_gateway_deadline_without_an_attempt`

#### Scenario: Request does not match the view
- **GIVEN** a gateway configured with a `task_view`
- **WHEN** a request whose tool-call linkage differs from the view's is posted
- **THEN** the reply is 400 and the upstream receives nothing for it

#### Scenario: Owner view unavailable
- **GIVEN** a gateway configured with a `task_view_owner` whose view cannot be obtained in time
- **WHEN** an otherwise valid request is posted
- **THEN** the reply is 403 and `/health` reports no attempt

### Requirement: An accepted request is forwarded byte for byte
When no task view is configured, the gateway SHALL send the accepted request body to `<upstream>/chat/completions` unchanged, byte for byte.

Evidence: `src/gateway.rs` `run_attempt` · `tests/gateway.rs::the_pinned_fixtures_forward_byte_identical_bodies`

#### Scenario: Recorded host request
- **WHEN** a request recorded from OMP 18.6.0 is posted through the gateway
- **THEN** the upstream receives exactly the same body bytes

### Requirement: The upstream sees the gateway's credential, not the client's
The upstream request SHALL carry only `Content-Type: application/json`, `Accept: text/event-stream`, the gateway's own `Authorization: Bearer <upstream key>` and the client's `User-Agent`. The local token and every other client header MUST NOT be forwarded.

Evidence: `src/gateway.rs` `run_attempt` · `tests/gateway.rs::the_pinned_fixtures_forward_byte_identical_bodies`

#### Scenario: Upstream headers
- **WHEN** a client posts a request with its local token and extra headers
- **THEN** the upstream's `Authorization` header holds the upstream key
- **AND** the upstream sees neither the local token nor the extra headers

### Requirement: Proxy settings are honoured with no direct fallback
The gateway SHALL send upstream traffic through the proxy named by `HTTP_PROXY`, `HTTPS_PROXY` or `ALL_PROXY` and SHALL respect `NO_PROXY`. When the proxy fails the gateway MUST NOT retry directly; the attempt is recorded as not complete, with no token counts.

Evidence: `src/gateway.rs` `start` · `tests/gateway/zai.rs::https_proxy_failure_is_recorded_without_direct_fallback`; `tests/gateway/zai.rs::explicit_no_proxy_keeps_loopback_traffic_local`

#### Scenario: Proxy refuses the tunnel
- **GIVEN** `HTTPS_PROXY` names a proxy that answers the connection request with an error
- **WHEN** a request is posted through the gateway
- **THEN** the reply is 502, the proxy saw one connection attempt, and the receipt is not `complete` and has no input token count

#### Scenario: Excluded host
- **GIVEN** `HTTP_PROXY` is set and `NO_PROXY` names the upstream's host
- **WHEN** a request is posted through the gateway
- **THEN** the upstream receives it directly and the proxy receives nothing

### Requirement: The provider's event stream is relayed byte for byte
For a successful upstream reply the gateway SHALL relay each complete server-sent event unchanged and in order, including comment-only events, the final `[DONE]` event, any mix of LF, CRLF and CR line endings, and a byte-order mark at the start of the stream.

Evidence: `src/gateway.rs` `pump`, `EventSplitter` · `tests/gateway.rs::events_split_across_arbitrary_writes_arrive_byte_exact`; `tests/gateway.rs::tool_call_deltas_are_forwarded_in_order_with_done`

#### Scenario: Upstream writes one byte at a time
- **WHEN** the upstream delivers a stream with mixed line endings one byte at a time
- **THEN** the client receives exactly the same bytes and the stream ends cleanly

#### Scenario: Tool call fragments
- **WHEN** the upstream streams a tool call's arguments in several events
- **THEN** the client receives the events unchanged, in order, ending with `data: [DONE]`

### Requirement: Response headers are the gateway's own
A relayed stream SHALL be answered with status 200, `Content-Type: text/event-stream` and `Cache-Control: no-cache`. The only upstream response header relayed is `x-request-id`, and only when it is at most 128 characters of letters, digits, `.`, `_`, `:` and `-`.

Evidence: `src/gateway.rs` `run_attempt`, `sanitize_provider_id` · `tests/gateway.rs::the_pinned_fixtures_forward_byte_identical_bodies`; `src/gateway.rs::tests::provider_ids_are_sanitized`

#### Scenario: Provider request identifier
- **WHEN** the upstream's reply carries a well-formed `x-request-id`
- **THEN** the client's response carries the same `x-request-id` and the receipt records it

### Requirement: A non-success upstream status is relayed with a gateway-written body
When the upstream answers with a non-success status, the gateway SHALL relay that status with its own body `{"error":{"code":"upstream_error","upstream_status"}}`, adding `provider_request_id` only when well formed. It MUST NOT forward the upstream's body or headers or add `rate_limit_type`. The attempt is recorded as `failed` with no counts.

Evidence: `src/gateway.rs` `run_attempt`, `discard_error_body` · `tests/gateway.rs::upstream_error_bodies_are_replaced_by_a_gateway_body`

#### Scenario: Upstream rate limit
- **WHEN** the upstream answers 429 with an error body
- **THEN** the client receives 429 with code `upstream_error` and `upstream_status: 429`, no `rate_limit_type` header and none of the upstream's body text

#### Scenario: Malformed provider request identifier
- **WHEN** the upstream's error reply carries an `x-request-id` containing spaces
- **THEN** the client's reply and the receipt carry no provider request identifier

### Requirement: Redirects are never followed
The gateway MUST NOT follow an upstream redirect. It SHALL relay the redirect status with the `upstream_error` body, MUST NOT relay the `Location` header, and SHALL record the attempt as `failed`.

Evidence: `src/gateway.rs` `start`, `run_attempt` · `tests/gateway.rs::a_redirect_is_not_followed`

#### Scenario: Upstream redirect
- **WHEN** the upstream answers 302 with a `Location` header
- **THEN** the client receives 302 with code `upstream_error` and no `Location` header
- **AND** the redirect target is never contacted

### Requirement: A successful reply that is not an event stream is not relayed
When the upstream answers with success but the reply is not an uncompressed `text/event-stream`, the gateway SHALL answer 502 `upstream_error`, MUST NOT relay the reply, and SHALL record the attempt as `failed` with delivery `local_failure`.

Evidence: `src/gateway.rs` `run_attempt` · no test found

#### Scenario: Upstream answers with plain JSON
- **WHEN** the upstream answers 200 with `Content-Type: application/json`
- **THEN** the client receives 502 with code `upstream_error` and none of the upstream's body

### Requirement: An upstream error inside the stream is withheld and the stream is cut
The gateway SHALL inspect each event before relaying it. An event with a non-null `error` MUST be withheld and the stream cut. Events relayed earlier stay delivered; the response then ends with a transport error, never as a normally completed stream, and the attempt is recorded as `failed`.

Evidence: `src/gateway.rs` `observe`, `ForwardBody` · `tests/gateway.rs::an_upstream_sse_error_event_closes_the_stream_unforwarded`

#### Scenario: Error event mid-stream
- **WHEN** the upstream sends a normal event, then an event with an `error` object, then more events
- **THEN** the client receives only the first event and the response ends abnormally
- **AND** the receipt's outcome is `failed`

### Requirement: An event the gateway cannot judge is treated as an error
An event MUST also be withheld, and the stream cut, when its data is neither `[DONE]` nor a strict JSON object with a `choices` array, when it repeats a JSON key, or when a line is not a standard event field. A byte-order mark, whole or split across reads, MUST NOT hide such an event.

Evidence: `src/gateway.rs` `observe`, `event_fields` · `tests/gateway.rs::a_bom_or_unknown_shape_never_hides_an_upstream_error_or_secret`

#### Scenario: Error hidden behind a duplicate key
- **WHEN** an upstream event contains an `error` object followed by a second `"error": null` key
- **THEN** the event is not relayed and the attempt is recorded as `failed`

#### Scenario: Error behind a byte-order mark
- **WHEN** the first upstream event is an error event preceded by a byte-order mark
- **THEN** the client receives no event data and the attempt is recorded as `failed`

#### Scenario: Null error beside choices
- **WHEN** an event carries `"error": null` beside a `choices` array
- **THEN** it is relayed as a normal event

### Requirement: One event is at most 1 MiB
The gateway MUST NOT relay an upstream event larger than 1 MiB. It SHALL cut the stream abnormally and record the attempt as `failed` with delivery `local_failure`. Events up to the limit are relayed unchanged.

Evidence: `src/gateway.rs` `Forwarder::deliver`, `pump` · `tests/gateway.rs::an_event_over_one_mib_is_a_local_failure`

#### Scenario: Oversized event
- **WHEN** the upstream sends one event larger than 1 MiB after a normal event
- **THEN** the client receives only the normal event and the response ends abnormally
- **AND** the receipt shows outcome `failed` with delivery `local_failure`

### Requirement: Every wait is bounded by an idle limit and a whole-attempt deadline
No single wait in an attempt SHALL exceed 60 seconds, and the whole attempt SHALL NOT exceed 600 seconds from the request's arrival. When either bound is reached while relaying, the gateway SHALL cut the stream and record delivery `local_failure`. It holds at most 256 KiB the client has not read.

Evidence: `src/gateway.rs` `Limits`, `Forwarder::queue` · `tests/gateway.rs::a_slow_client_hits_the_idle_timeout`; `tests/gateway.rs::the_deadline_bounds_every_forwarding_wait_even_when_idle_is_long`

#### Scenario: Client that never reads
- **WHEN** a client opens a streaming request and never reads while the upstream keeps sending
- **THEN** after the idle limit a receipt is recorded with outcome `failed`, delivery `local_failure` and no counts

#### Scenario: Deadline shorter than the idle limit
- **WHEN** the whole-attempt deadline passes while the client is not reading
- **THEN** the receipt is recorded at the deadline, not after a further idle wait

### Requirement: An upstream that sends no response headers times out
When the upstream sends no response headers within the idle limit or the remaining deadline, the gateway SHALL answer 504 `deadline_exceeded`, drop the upstream request, record the attempt as `failed` with delivery `local_failure`, and free the slot.

Evidence: `src/gateway.rs` `run_attempt` · `tests/gateway.rs::a_silent_upstream_before_headers_fails_within_the_idle_bound`

#### Scenario: Upstream silent before headers
- **WHEN** the upstream accepts the request and sends nothing
- **THEN** the client receives 504 `deadline_exceeded` and a `failed` receipt is recorded
- **AND** the next request is accepted

### Requirement: A request body that does not arrive in time is refused
When a model request's body is not fully received within the idle limit or the deadline, the gateway SHALL refuse with 408 `deadline_exceeded`, send nothing upstream and record no attempt.

Evidence: `src/gateway.rs` `read_body` · no test found

#### Scenario: Body stalls
- **WHEN** an authenticated client sends request headers and then stops sending the body
- **THEN** after the idle limit the reply is 408 `deadline_exceeded` and `/health` reports no attempt

### Requirement: The whole upstream response is at most 64 MiB
The gateway SHALL stop relaying when one upstream response exceeds 64 MiB in total, cut the stream abnormally and record delivery `local_failure`.

Evidence: `src/gateway.rs` `pump`, `RESPONSE_MAX_BYTES` · no test found

#### Scenario: Endless upstream stream
- **WHEN** an upstream response passes 64 MiB
- **THEN** the client's response ends abnormally and the receipt shows delivery `local_failure`

### Requirement: A client that stops reading cannot hold a connection
When a client stops reading a response, the gateway SHALL end the attempt, record its receipt and close that client's connection so its place is free again, whether the stream was cut by a bound or had ended cleanly and was never drained.

Evidence: `src/gateway.rs` `cut_after_flush`, `pump` · `tests/gateway.rs::stalled_clients_do_not_exhaust_the_connection_cap`; `src/gateway.rs::tests::a_clean_end_the_host_never_drains_cuts_the_connection_and_keeps_usage`

#### Scenario: Eight clients that never read
- **GIVEN** eight clients each opened a streaming request and never read the response
- **WHEN** each attempt's receipt has been recorded
- **THEN** an authenticated health check on a new connection succeeds

#### Scenario: Complete stream never drained
- **WHEN** a stream ended with final usage but the client never read its end
- **THEN** the receipt keeps outcome `complete` with the reported counts and delivery `local_failure`

### Requirement: Every attempt ends in exactly one receipt
The gateway SHALL count an attempt before sending it upstream and SHALL record exactly one receipt when it ends, even if the client has already disconnected. Each receipt carries a request identifier unique to the attempt.

Evidence: `src/gateway.rs` `Book::record_attempt`, `finalize` · `tests/gateway.rs::the_pinned_fixtures_forward_byte_identical_bodies`; `tests/gateway.rs::a_disconnect_before_usage_cancels_upstream_and_records_unknown`

#### Scenario: Three forwarded requests
- **WHEN** three requests are forwarded in one run with `log_bytes` set
- **THEN** `receipts.jsonl` in the run directory holds three receipts with three different request identifiers

### Requirement: What a receipt records
Each receipt SHALL carry the run's session identifier, adapter `foundry-gateway`, model `glm-5.3-flash`, the outcome (`complete`, `failed` or `unknown`), how delivery to the client ended (`delivered`, `client_closed` or `local_failure`), the elapsed time, and the provider's request and response identifiers when seen.

Evidence: `src/gateway.rs` `finalize` · `tests/gateway.rs::the_pinned_fixtures_forward_byte_identical_bodies`; `tests/gateway.rs::the_receipt_delivery_field_is_strict_and_optional`

#### Scenario: Delivered stream
- **WHEN** a stream with final usage is relayed and fully read by the client
- **THEN** its receipt shows outcome `complete`, delivery `delivered`, this run's session identifier and the provider's identifiers

### Requirement: The gateway never records a cost
The gateway SHALL leave every cost field of a receipt absent on both provider routes. It reports token counts only; it does not price them.

Evidence: `src/gateway.rs` `finalize` · `tests/gateway/zai.rs::standard_api_uses_the_configured_proxy_and_keeps_unreported_cost_unknown`

#### Scenario: Cost on the standard route
- **WHEN** a request completes on the standard token-billed route
- **THEN** its receipt has no cost value

### Requirement: Token counts come only from the provider's final usage report
The gateway SHALL take input, cached-input and output counts only from a usage object the provider sends with or after the event that carries a finish reason, wherever it sits in the event. It MUST NOT estimate counts or treat earlier usage as final, and SHALL leave an unreported category unknown.

Evidence: `src/gateway.rs` `observe`, `usage_from` · `tests/gateway.rs::usage_is_taken_from_the_provider_chunk_wherever_it_sits`; `tests/gateway.rs::provisional_usage_without_a_finish_is_not_terminal`

#### Scenario: Usage in a trailing event
- **WHEN** the provider sends the finish event without usage and then a usage-only event
- **THEN** the receipt carries the reported input, cached and output counts

#### Scenario: Cached count not reported
- **WHEN** the provider's final usage reports input and output but no cached count
- **THEN** the receipt has input and output counts and no cached count

#### Scenario: Early usage, no finish
- **WHEN** an event without a finish reason carries usage and the client then disconnects
- **THEN** the receipt has no counts

### Requirement: Complete means final usage was observed
An attempt SHALL be recorded as `complete` only when final usage was observed. A stream that ends cleanly without it SHALL be `unknown`, with no counts.

Evidence: `src/gateway.rs` `pump` · `tests/gateway.rs::usage_is_taken_from_the_provider_chunk_wherever_it_sits`

#### Scenario: No usage reported
- **WHEN** a stream finishes cleanly and the provider never reported usage
- **THEN** the receipt's outcome is `unknown` and all three counts are absent

### Requirement: An impossible cached count is recorded as unknown
When the provider reports more cached input tokens than input tokens, the gateway SHALL record the cached count as unknown and keep the other counts.

Evidence: `src/gateway.rs` `finalize` · no test found

#### Scenario: Cached larger than input
- **WHEN** final usage reports a cached count larger than the input count
- **THEN** the receipt has the input and output counts and no cached count

### Requirement: A client disconnect stops the upstream and keeps what was observed
When the client disconnects during an attempt, the gateway SHALL stop reading the upstream, close that upstream connection and record delivery `client_closed`. The outcome is `complete` with the reported counts when final usage was already observed, and `unknown` otherwise.

Evidence: `src/gateway.rs` `pump` · `tests/gateway.rs::a_disconnect_before_usage_cancels_upstream_and_records_unknown`; `tests/gateway.rs::a_disconnect_after_usage_keeps_the_counts`

#### Scenario: Disconnect before usage
- **WHEN** the client closes the connection after the first relayed event and before any usage
- **THEN** the receipt shows outcome `unknown`, delivery `client_closed` and no counts
- **AND** the upstream connection is closed

#### Scenario: Disconnect after usage
- **WHEN** the client closes the connection after the final usage event was relayed
- **THEN** the receipt shows outcome `complete`, delivery `client_closed` and the reported counts

### Requirement: The receipt log is opt-in and capped
The gateway SHALL write receipts to `receipts.jsonl` in the run directory only when `log_bytes` is set; otherwise receipts feed the run's totals only. The log MUST never grow past `log_bytes`.

Evidence: `src/gateway.rs` `Book::new`, `Book::finalize` · `tests/gateway.rs::a_full_log_closes_admission_before_the_send_that_cannot_fit`

#### Scenario: Log stays under its cap
- **WHEN** requests are forwarded until the gateway stops accepting them
- **THEN** `receipts.jsonl` is no larger than `log_bytes` and holds one receipt per attempt

### Requirement: A log that cannot fit another receipt closes admission
When the log cannot fit one more receipt of the maximum size, or a write to it fails, the gateway SHALL close admission for the rest of the run: `/health` reports `admission: "closed"` and each further model request is refused with 403 `gateway_admission_closed` before anything is sent upstream.

Evidence: `src/gateway.rs` `Book::admission`, `admission_refusal` · `tests/gateway.rs::a_full_log_closes_admission_before_the_send_that_cannot_fit`

#### Scenario: Log fills
- **GIVEN** a gateway with the smallest allowed `log_bytes`
- **WHEN** requests are forwarded until the log cannot fit another receipt
- **THEN** the next request is refused with 403 `gateway_admission_closed` and never reaches the upstream
- **AND** `/health` reports `admission: "closed"`

### Requirement: Admission is checked again once the slot is held
The gateway SHALL repeat the admission check after taking the generation slot, so a request cannot be admitted on a reading taken while an earlier attempt was still finishing.

Evidence: `src/gateway.rs` `admit_slot_with` · `tests/gateway.rs::admission_cannot_use_a_stale_capacity_snapshot`; `src/gateway.rs::tests::admission_is_rechecked_under_the_slot`

#### Scenario: Request racing the attempt that fills the log
- **GIVEN** an attempt in progress whose receipt will fill the log
- **WHEN** another request is posted repeatedly while that attempt finishes
- **THEN** each reply is 429 `gateway_busy` or 403 `gateway_admission_closed`, never 200
- **AND** `/health` counts no attempt for those requests

### Requirement: A run accepts at most 10,000 attempts
A gateway run SHALL accept at most 10,000 attempts. After that every model request MUST be refused with 403 `session_full`; earlier attempts are not evicted to make room.

Evidence: `src/gateway.rs` `Book::admission`, `admission_refusal` · `src/gateway.rs::tests::the_ten_thousandth_attempt_closes_admission_as_session_full`; `src/gateway.rs::tests::the_attempt_bound_is_rechecked_under_the_slot`

#### Scenario: Attempt bound reached
- **GIVEN** a run that has recorded 10,000 attempts
- **WHEN** another model request is posted
- **THEN** the reply is 403 with code `session_full`

### Requirement: Final summary line
When it stops, the gateway SHALL print one final JSON line on standard output with `v`, `session_id`, `attempts`, `complete`, `failed`, `unknown` (including any attempt still in progress), the three token totals, `totals_overflowed`, `log_failed`, `refused` by code, and `coverage: "whole_run_unverified"`.

Evidence: `src/gateway.rs` `Book::final_line` · `tests/gateway.rs::usage_is_taken_from_the_provider_chunk_wherever_it_sits`

#### Scenario: Mixed known and unknown attempts
- **WHEN** a run with four attempts that reported usage and one that did not is stopped
- **THEN** the final line reports five attempts, four `complete` and one `unknown`, with `coverage: "whole_run_unverified"`

### Requirement: Totals add only what was reported
Run totals SHALL add only reported counts: an unknown count adds nothing, a receipt with a repeated key is counted once, and a sum too large to represent becomes unknown with `totals_overflowed: true` instead of wrapping.

Evidence: `src/gateway.rs` `Total::add`, `Book::finalize` · `src/gateway.rs::tests::totals_use_checked_arithmetic`; `src/gateway.rs::tests::a_repeated_receipt_key_counts_once`

#### Scenario: Unknown usage stays out of totals
- **WHEN** a run with some attempts lacking a cached count or any usage is stopped
- **THEN** each total in the final line equals the sum of the counts that were reported

### Requirement: Stopping on a signal within five seconds
On SIGTERM or SIGINT the gateway SHALL close admission, end any attempt in progress and record its receipt, print the final summary line, remove its `token` and `gateway.json` files, keep `receipts.jsonl`, and exit successfully within five seconds.

Evidence: `src/gateway.rs` `Server::serve`, `remove_run_files` · `tests/gateway.rs::sigterm_during_an_active_stream_finishes_receipts_within_five_seconds`

#### Scenario: SIGTERM during a stream
- **GIVEN** one completed attempt and one stream in progress
- **WHEN** the gateway receives SIGTERM
- **THEN** it exits successfully in under five seconds
- **AND** `receipts.jsonl` holds two receipts, the second `failed` with delivery `local_failure`
- **AND** the `token` and `gateway.json` files are gone and `receipts.jsonl` remains

### Requirement: Secrets never appear in output, errors or receipts
Neither the upstream key nor the local token SHALL appear in the gateway's standard output, standard error, receipts, or any response sent to the client, including when the upstream's own error text contains the key.

Evidence: `src/gateway.rs` `refusal`, `discard_error_body` · `tests/gateway.rs::upstream_error_bodies_are_replaced_by_a_gateway_body`; `tests/gateway.rs::a_bom_or_unknown_shape_never_hides_an_upstream_error_or_secret`

#### Scenario: Upstream error echoes the key
- **WHEN** the upstream answers with an error body, or an error event, that contains the upstream key
- **THEN** the client's reply does not contain the key
- **AND** after the run ends, the gateway's output and receipts contain neither the key nor the local token

### Requirement: The launcher validates the profile name before anything starts
`foundry gateway-omp --profile NAME` SHALL refuse with `invalid_argument` a name that does not match `^[a-z0-9][a-z0-9._-]{0,63}$`, or is `default`, `.`, `..`, ends in `.`, or is a Windows reserved device name. On refusal no gateway is started, no profile is written and the host is not run.

Evidence: `src/gateway_launch.rs` `valid_profile_name` · `tests/gateway.rs::the_launcher_refuses_an_existing_profile_and_bad_names`

#### Scenario: Default profile requested
- **WHEN** `foundry gateway-omp` is run with `--profile=default`
- **THEN** it exits unsuccessfully with error code `invalid_argument`
- **AND** the run directory does not exist and the host never ran

#### Scenario: Reserved device name
- **WHEN** `foundry gateway-omp` is run with `--profile=con`, `--profile=nul.txt` or `--profile=lpt0`
- **THEN** it exits unsuccessfully with error code `invalid_argument`

### Requirement: The launcher never overwrites an existing profile
The launcher SHALL refuse with `profile_exists` when `~/.omp/profiles/NAME` already exists in any form — a directory, a file or a dangling symbolic link — and MUST leave it unchanged.

Evidence: `src/gateway_launch.rs` `run`, `create_dir_exclusive` · `tests/gateway.rs::the_launcher_refuses_an_existing_profile_and_bad_names`

#### Scenario: Profile already present
- **GIVEN** `~/.omp/profiles/taken/agent/models.yml` exists
- **WHEN** `foundry gateway-omp --profile=taken` is run
- **THEN** it exits unsuccessfully with error code `profile_exists` and the existing file is unchanged

#### Scenario: Dangling link
- **WHEN** the profile path is a symbolic link to a path that does not exist
- **THEN** the launcher refuses with `profile_exists`

### Requirement: Host arguments the launcher owns are refused
Arguments after `--` go to the host, but the launcher MUST refuse with `invalid_argument`, before starting anything, host options that choose the profile, model, thinking level or configuration, add a credential route, or load other code, in both `--flag value` and `--flag=value` form.

Evidence: `src/gateway_launch.rs` `validate_omp_args` · `tests/gateway.rs`: `owned_and_credential_omp_arguments_refuse_before_anything_starts`, `the_launcher_body_reads_still_refuses_arbitrary_host_configuration`

#### Scenario: Host API key passed through
- **WHEN** `foundry gateway-omp ... -- --api-key secret` is run
- **THEN** it exits unsuccessfully with error code `invalid_argument`
- **AND** no profile directory or run directory exists and the host never ran

#### Scenario: The refused options
- **WHEN** the passed-through arguments include any of `--api-key`, `--profile`, `--alias`, `--model`, `--models`, `--provider`, `--thinking`, `--config`, `--extension`, `-e`, `--external-thinking`, `--service-tier`, `--hook`, `--plugin-dir`, `--smol`, `--slow`, `--plan`, `--prewalk`, `--prewalk-into`, `--plan-yolo` or `--plan-yolo-into`
- **THEN** the launcher exits with `invalid_argument`

#### Scenario: Host configuration beside body reads
- **WHEN** `foundry gateway-omp --body-reads ... -- --config=owner.yml` is run
- **THEN** the launcher exits with `invalid_argument` and nothing is started

#### Scenario: Other arguments pass through
- **WHEN** the passed-through arguments are `extra-1 --flag`
- **THEN** the host receives them unchanged after the launcher's own arguments

### Requirement: A key file must hold exactly one line
With `--key-file`, the launcher SHALL read the upstream key from that file, which MUST hold exactly one non-empty line. A missing, empty or multi-line file is refused with `invalid_argument`, its content is never echoed, and nothing is started.

Evidence: `src/gateway_launch.rs` `read_key_file` · `tests/gateway.rs::the_launcher_refuses_a_bad_key_file`

#### Scenario: Multi-line key file
- **WHEN** `--key-file` names a file with two lines
- **THEN** the launcher exits with `invalid_argument` and its error output contains neither line
- **AND** the run directory does not exist and the host never ran

### Requirement: Without a key file the configured variable supplies the key
Without `--key-file`, the launcher SHALL take the upstream key from the variable named by `credential_env`. When it is absent, blank or contains a line break, the launcher MUST refuse with `gateway_credential_missing` before creating a gateway or a profile.

Evidence: `src/gateway_launch.rs` `run` · `tests/gateway/zai.rs::missing_environment_credential_refuses_before_creating_gateway_or_profile`; `tests/gateway/zai.rs::launcher_accepts_an_environment_binding_and_keeps_transport_out_of_omp`

#### Scenario: No key file and no variable
- **WHEN** `foundry gateway-omp` is run without `--key-file` and the configured variable is unset
- **THEN** it exits with `gateway_credential_missing`, and neither the run directory nor the profile exists

#### Scenario: Key from the environment
- **WHEN** `foundry gateway-omp` is run without `--key-file` and the configured variable holds the key
- **THEN** the host runs and its requests reach the upstream with that key

### Requirement: Only the gateway child receives the key and the proxy settings
The launcher SHALL start the gateway as a child process with a minimal environment: `PATH`, `HOME`, `TMPDIR`, `LANG`, `LC_ALL`, the proxy and certificate variables, the upstream key under its configured name, and a configured task-view owner's token variable.

Evidence: `src/gateway_launch.rs` `run`, `env_allowlist` · `tests/gateway/zai.rs::launcher_accepts_an_environment_binding_and_keeps_transport_out_of_omp`

#### Scenario: Proxy reaches only the gateway
- **GIVEN** `HTTP_PROXY` is set for the launcher
- **WHEN** the host sends a request through the gateway
- **THEN** the proxy receives it with the upstream key as its bearer credential

### Requirement: The host never receives the upstream key or the proxy settings
The launcher SHALL start the host with only an allowlist of ordinary variables (`PATH`, `HOME`, `TMPDIR`, `TERM`, `COLORTERM`, `LANG`, `LC_ALL`, `USER`, `LOGNAME`, `SHELL`), the local token in `FOUNDRY_GATEWAY_TOKEN`, and `PI_NO_TITLE=1`, which stops the host's automatic title requests.

Evidence: `src/gateway_launch.rs` `run`; `src/gateway.rs` `HOST_ENV` · `tests/gateway.rs::the_launcher_routes_omp_through_a_fresh_profile_and_cleans_up`

#### Scenario: Host environment
- **WHEN** the launcher runs a host that records its environment
- **THEN** the record holds `FOUNDRY_GATEWAY_TOKEN` equal to this run's token and `PI_NO_TITLE=1`
- **AND** it holds no upstream key, no `HTTP_PROXY` or `SSL_CERT_FILE`, and no unrelated variable from the launcher's environment

### Requirement: The host's profile routes only through this gateway
The launcher SHALL create `~/.omp/profiles/NAME/agent/models.yml` containing exactly the configuration text the gateway printed: the `zai` provider at this run's `http://127.0.0.1:<port>/v1`, with the key read from `FOUNDRY_GATEWAY_TOKEN`. The file stays in place while the host runs.

Evidence: `src/gateway_launch.rs` `run`, `write_models_yml` · `tests/gateway.rs::the_launcher_routes_omp_through_a_fresh_profile_and_cleans_up`

#### Scenario: Profile while the host runs
- **WHEN** the host reads its profile's `models.yml` during a launched run
- **THEN** the file names this run's loopback port and `FOUNDRY_GATEWAY_TOKEN` and nothing else

### Requirement: The host is started with the pinned model and an explicit thinking level
The launcher SHALL run the host as `<omp> --profile NAME --model zai/glm-5.3-flash --thinking LEVEL` followed by the passed-through arguments, and never with `--api-key`. `LEVEL` comes from `--thinking` (`low`, `high` or `max`; default `max`). `--omp PATH` selects the host executable; the default is `omp`.

Evidence: `src/gateway_launch.rs` `run` · `tests/gateway.rs::the_launcher_routes_omp_through_a_fresh_profile_and_cleans_up`; `tests/gateway.rs::the_launcher_exits_with_omps_status`

#### Scenario: Host command line
- **WHEN** `foundry gateway-omp --profile demo --omp PATH -- extra-1 --flag` runs a host that records its arguments
- **THEN** the host received `--profile demo --model zai/glm-5.3-flash --thinking max extra-1 --flag`

#### Scenario: Thinking level chosen
- **WHEN** the launcher is run with `--thinking high`
- **THEN** the host receives `--thinking high`

### Requirement: Optional body-reads overlay
With `--body-reads`, the launcher SHALL also write an owner-private `foundry-body-reads.yml` in the profile's `agent` directory, holding only the host setting that turns off automatic read summaries, and pass it to the host as `--config <that file>`.

Evidence: `src/gateway_launch.rs` `run`, `BODY_READS_CONFIG` · `tests/gateway.rs::the_launcher_body_reads_uses_a_private_owned_overlay`

#### Scenario: Overlay passed to the host
- **WHEN** `foundry gateway-omp --body-reads` runs the host
- **THEN** the host's arguments end with `--config <profile>/agent/foundry-body-reads.yml`
- **AND** the file is readable and writable only by its owner and is removed after the host exits

### Requirement: Overlay cleanup removes only the launcher's own file
When cleaning up, the launcher SHALL remove the body-reads overlay only if the path still holds the file it created. A different file put at that path during the run MUST be left in place.

Evidence: `src/gateway_launch.rs` `same_file`, `LaunchGuard` · `tests/gateway.rs::the_launcher_body_reads_uses_a_private_owned_overlay`

#### Scenario: Overlay replaced during the run
- **WHEN** the host replaces the overlay file with a different file at the same path
- **THEN** the replacement is still there, unchanged, after the launcher exits

### Requirement: The launch is verified before the host starts
Before starting the host the launcher SHALL check the generated profile (else `profile_invalid`), the gateway's token file (else `token_missing`) and an authenticated `GET /health` for this run (else `gateway_unavailable`).

Evidence: `src/gateway_launch.rs` `verify_profile`, `read_token`, `verify_health` · `tests/gateway.rs`: `the_launcher_refuses_a_corrupt_profile`, `the_launcher_refuses_an_empty_token`, `the_launcher_refuses_a_gateway_that_is_down_before_health`

#### Scenario: Generated configuration was altered
- **WHEN** the profile's `models.yml` differs from the gateway's printed configuration at verification time
- **THEN** the launcher exits with `profile_invalid`

#### Scenario: Empty token file
- **WHEN** the gateway's token file is empty at verification time
- **THEN** the launcher exits with `token_missing`

#### Scenario: Gateway not answering
- **WHEN** the gateway is not reachable at the health check
- **THEN** the launcher exits with `gateway_unavailable`

### Requirement: A refused launch never runs the host and never falls back
When any pre-launch check fails, the launcher MUST NOT start the host, SHALL stop the gateway and SHALL remove the generated profile. The host is never run against the provider directly.

Evidence: `src/gateway_launch.rs` `LaunchGuard` · `tests/gateway.rs::the_launcher_refuses_a_corrupt_profile`; `tests/gateway.rs::the_launcher_refuses_a_gateway_that_is_down_before_health`

#### Scenario: After a failed verification
- **WHEN** a launch is refused with `profile_invalid`, `token_missing` or `gateway_unavailable`
- **THEN** the host never ran and the profile directory no longer exists
- **AND** the host's global configuration and other profiles are unchanged

### Requirement: A launch that fails part-way leaves nothing that blocks the next one
When creating the profile fails after some of it was written, the launcher SHALL exit with `gateway_unavailable`, stop the gateway and remove every file and directory it created, so a later launch with the same profile name succeeds.

Evidence: `src/gateway_launch.rs` `LaunchGuard` · `tests/gateway.rs::a_failed_agent_creation_still_cleans_up_the_created_profile`; `tests/gateway.rs::a_failed_models_write_still_cleans_up_and_does_not_block_the_next_launch`

#### Scenario: Retry after a failed write
- **GIVEN** a launch failed with `gateway_unavailable` while writing `models.yml`
- **WHEN** `foundry gateway-omp` is run again with the same profile name and a new run directory
- **THEN** the launch succeeds and the host runs

### Requirement: Cleanup after the host removes only what the launcher generated
When the host exits, the launcher SHALL stop the gateway and remove the generated `models.yml` and overlay, and the profile's directories only if empty. It MUST leave the host's session files, the receipt log, the host's global configuration and other profiles in place.

Evidence: `src/gateway_launch.rs` `LaunchGuard` · `tests/gateway.rs::the_launcher_routes_omp_through_a_fresh_profile_and_cleans_up`

#### Scenario: What remains after a run
- **WHEN** a launched host wrote a session file and exited normally
- **THEN** the session file and `receipts.jsonl` remain
- **AND** the generated `models.yml`, the `token` file and `gateway.json` are gone

### Requirement: The launcher returns the host's exit status
The launcher SHALL exit with the host's exit status, or 128 plus the signal number when the host was killed by a signal. It SHALL print nothing on standard output and SHALL print the gateway's final summary line on standard error.

Evidence: `src/gateway_launch.rs` `run` · `tests/gateway.rs`: `the_launcher_exits_with_omps_status`, `the_launcher_routes_omp_through_a_fresh_profile_and_cleans_up` (a signal-killed host has no test found)

#### Scenario: Host exits with status 7
- **WHEN** the host exits with status 7
- **THEN** `foundry gateway-omp` exits with status 7

#### Scenario: Summary on standard error
- **WHEN** a launched run ends
- **THEN** the launcher's standard output is empty and its standard error includes the gateway's summary line

### Requirement: The launcher bounds its waits on the gateway
The launcher SHALL give up with `gateway_unavailable` when the gateway prints no ready line within ten seconds. When stopping the gateway it SHALL send SIGTERM, wait up to ten seconds, and then kill it.

Evidence: `src/gateway_launch.rs` `GatewayChild::ready`, `GatewayChild::stop` · no test found

#### Scenario: Gateway never becomes ready
- **WHEN** the gateway child prints nothing for ten seconds
- **THEN** the launcher exits with `gateway_unavailable` and the host never ran

### Requirement: A signal sent to the launcher reaches the host first
A SIGTERM, or a SIGINT sent directly to the launcher process, SHALL be forwarded to the host. The launcher then waits for the host to exit, performs the normal cleanup and returns the host's status.

Evidence: `src/gateway_launch.rs` `on_signal`, `install_signal_forwarding` · `tests/gateway.rs::a_directed_sigint_reaches_omp_even_when_stdin_is_a_tty`

#### Scenario: Interrupt sent to the launcher
- **GIVEN** the launcher is running a host with a terminal as standard input
- **WHEN** SIGINT is sent to the launcher process only
- **THEN** the host receives the interrupt and the launcher exits with the host's status 130
- **AND** the profile and the gateway's token file are gone

### Requirement: A terminal interrupt is not delivered twice
A terminal interrupt (Ctrl-C), which the terminal already delivers to the host, SHALL NOT be forwarded to the host a second time. The gateway child runs in its own process group so the terminal interrupt does not stop it before the host.

Evidence: `src/gateway_launch.rs` `on_signal`, `run` · no test found

#### Scenario: Ctrl-C in the terminal
- **WHEN** the operator presses Ctrl-C while the host runs under the launcher
- **THEN** the host sees one interrupt, and the gateway keeps running until the host has exited

### Requirement: A signal before the host starts cancels the launch
A SIGINT or SIGTERM that arrives while the launcher is still preparing SHALL end the launch with error code `cancelled` once the checks finish, without starting the host and with the normal cleanup.

Evidence: `src/gateway_launch.rs` `run`, `PENDING_SIGNAL` · no test found

#### Scenario: Early interrupt
- **WHEN** the launcher is signalled before it starts the host
- **THEN** it exits with error code `cancelled`, the host never ran and the generated profile is removed

### Requirement: Test-only overrides exist only in test builds
The overrides `FOUNDRY_GATEWAY_TEST_UPSTREAM`, `FOUNDRY_GATEWAY_TEST_IDLE_MS` and `FOUNDRY_GATEWAY_TEST_DEADLINE_MS` SHALL be read only by a build with the `test-faults` feature. A build without it MUST contact only the configured HTTPS upstream and use the fixed 60-second and 600-second bounds.

Evidence: `src/gateway.rs` `upstream_target`, `Limits::load` · `docs/validation.md` "003 T004 owned model gateway — 2026-10-04" (release binary holds no test-hook strings)

#### Scenario: Override on a release build
- **WHEN** a release build of `foundry gateway` is started with `FOUNDRY_GATEWAY_TEST_UPSTREAM` set
- **THEN** the ready line still reports the configured Z.ai upstream and requests go only to it
