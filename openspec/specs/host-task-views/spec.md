# host-task-views Specification

## Purpose
A task view is the part of a task notebook that its caller has selected for reading: the chosen entries, each shown as its original text or as the caller's own summary. This capability covers the one way Foundry places such a view inside a model request that a coding host (OMP 18.6.0) is about to send: the caller exports the view from the notebook, and the request gateway swaps it in for one named tool result just before the request leaves for the provider. The view is either the frozen export or, when the caller opts in, the current view fetched from the running MCP server that owns the notebook. Everything else Foundry delivers through MCP makes no claim about what a host did with it. History and rationale: [008 scoped durable memory, T003 and the live host continuation](../../../specs/008-scoped-durable-memory/spec.md), the [exported task view contract](../../../specs/003-agent-retrieval-context/contracts/adapter-economics.md#experimental-exported-task-view-application--2026-10-10), the [live owner contract](../../../specs/003-agent-retrieval-context/contracts/adapter-economics.md#live-owner-synchronization--2026-10-10) and the [operator guide](../../../docs/experimental-context.md#exported-task-views-in-omp-requests).

Terms used below. A *notebook* is a saved, revisioned task record (see task-notebook); its *revision* is a number that rises with every saved change. An *entry* is one saved item in it. An entry is *selected* when its view shows it, and *folded* when the view shows the caller's summary in place of the original text. An *observation* is an entry kind for something seen, such as tool output. Entries of kind `requirement` and `constraint` are *protected*: they are always shown in their original text. A *packet* is the JSON document `export_host` produces. The *gateway* is the local forwarder between the host and the model provider, and the *upstream* is the provider it forwards to (see request-gateway). The *bound tool result* is the one message in a host request, with role `tool` and the packet's `tool_call_id`, whose content the gateway may replace. The *owner* is the MCP server process that holds the notebook's store. A *receipt* is the record the gateway keeps for each request it sent upstream. A *digest* is a lowercase hexadecimal SHA-256.

## Requirements

### Requirement: A task view is exported by an explicit command-line request
`foundry --store STORE task-context` SHALL accept the command `{"op":"export_host","expected_revision":N,"entry_id":ID,"tool_call_id":CALL,"max_request_bytes":BYTES}` and print one packet that binds the named entry to the named tool call.

Evidence: src/task_context.rs `Command::ExportHost` · tests/task_context.rs::exported_host_packet_binds_a_folded_observation_and_recovers_original_after_restart

#### Scenario: Export of a folded observation
- **WHEN** a caller adds an observation, folds it with a summary, and runs `foundry task-context` with `export_host` naming that entry, the current revision, a tool call ID and `max_request_bytes: 1048576`
- **THEN** the command prints one JSON packet that parses as a valid packet

### Requirement: What a packet holds
A packet SHALL hold `v: 1`, `entry_id`, `tool_call_id`, `original_sha256` (the digest of the entry's original text), `view` (the notebook's selected view), `view_sha256` (the digest of that view as serialized) and `max_request_bytes`.

Evidence: src/task_host.rs `Packet`, `Packet::new` · tests/task_context.rs::exported_host_packet_binds_a_folded_observation_and_recovers_original_after_restart

#### Scenario: The original digest
- **WHEN** a caller exports a folded observation
- **THEN** the packet's `original_sha256` is the digest of the observation's original text, not of its summary

### Requirement: The MCP tool does not export
The MCP `task_context` tool MUST refuse `export_host` with `unsupported_mode`. A packet is produced only through the command line.

Evidence: src/mcp/tools.rs `FoundryMcp::task_context` · no test found

#### Scenario: Export through MCP
- **WHEN** an MCP client calls `task_context` with `{"op":"export_host", ...}`
- **THEN** the call fails with `unsupported_mode` and the message `task export uses CLI`

### Requirement: Export requires the notebook's current revision
`export_host` MUST be refused with `conflict` when `expected_revision` is not the notebook's current revision.

Evidence: src/task_context.rs `Engine::task_context` (`Command::ExportHost`) · tests/task_context.rs::exported_host_packet_binds_a_folded_observation_and_recovers_original_after_restart

#### Scenario: Stale revision
- **WHEN** a caller runs `export_host` with an `expected_revision` one below the current revision
- **THEN** the request fails with `conflict` and no packet is printed

### Requirement: Only a selected, folded observation can be bound
The entry named by `export_host` SHALL be a selected, non-superseded entry of kind `observation` that is folded. Any other entry MUST be refused with `invalid_argument`, and an ID the notebook does not hold with `not_found`.

Evidence: src/task_host.rs `Packet::validate` · tests/task_context.rs::exported_host_packet_binds_a_folded_observation_and_recovers_original_after_restart (the `not_found` and deselected cases have no test)

#### Scenario: A constraint is named
- **WHEN** a caller runs `export_host` with the ID of a `constraint` entry
- **THEN** the request fails and no packet is printed

#### Scenario: The observation was expanded
- **WHEN** a caller expands the folded observation back to its original text and runs `export_host` on it at the new revision
- **THEN** the request fails and no packet is printed

### Requirement: The packet carries the complete selected view with protected entries in full
The packet's `view` SHALL name its `workspace_id`, `task_id` and `revision` and contain every selected, non-superseded entry. The bound observation is shown as its summary; every `requirement` and `constraint` is shown as its original text.

Evidence: src/task_context.rs `render_view` · tests/task_context.rs::exported_host_packet_binds_a_folded_observation_and_recovers_original_after_restart

#### Scenario: A constraint beside the folded observation
- **WHEN** a notebook holds a constraint and a folded observation, and the caller exports the observation
- **THEN** the packet's view lists the constraint with `representation: "original"` and its full text

### Requirement: An exported view makes no claim about the host
Every exported view SHALL carry `boundary: "foundry_task_context"` and `host_application: "unknown"`. A packet whose view says otherwise MUST be rejected as invalid. Only a gateway receipt (below) records that a view was placed in a request.

Evidence: src/task_context.rs `render_view`; src/task_host.rs `Packet::validate` · tests/task_context.rs::exported_host_packet_binds_a_folded_observation_and_recovers_original_after_restart

#### Scenario: Host application in an export
- **WHEN** a caller exports a view
- **THEN** the packet's view has `host_application: "unknown"`

### Requirement: Export limits
`export_host` MUST be refused with `invalid_argument` when `entry_id` or `tool_call_id` is blank, longer than 256 bytes or contains a control character, when `max_request_bytes` is outside 256 to 4194304, or when the finished packet would be larger than 1 MiB.

Evidence: src/task_host.rs `Packet::validate`, `MAX_PACKET_BYTES`, `MAX_BODY_BYTES` · no test found

#### Scenario: Request ceiling out of range
- **WHEN** a caller runs `export_host` with `max_request_bytes: 100`
- **THEN** the request fails with `invalid_argument` and no packet is printed

### Requirement: Export leaves the notebook unchanged
`export_host` SHALL only read. The notebook's revision, the entry's original text and its folded view MUST be the same after the export as before it.

Evidence: src/task_context.rs `Engine::task_context` (`Command::ExportHost`, read transaction) · tests/task_context.rs::exported_host_packet_binds_a_folded_observation_and_recovers_original_after_restart

#### Scenario: The original is still readable after export
- **WHEN** a caller exports a folded observation and then, from a new process, reads the entry with `peek`
- **THEN** `peek` returns the observation's complete original text
- **AND** an edit that names the pre-export revision as `expected_revision` is accepted

### Requirement: The gateway applies a view only when its configuration names a packet
The gateway SHALL place a task view in a request only when its configuration file has a `task_view` key. Without that key the gateway forwards requests unchanged (see request-gateway).

Evidence: src/gateway.rs `parse_config`, `chat` · tests/gateway.rs::exported_view_applies_at_final_bytes_refuses_broken_bindings_and_replays_after_restart; tests/gateway.rs::the_pinned_fixtures_forward_byte_identical_bodies

#### Scenario: Packet configured
- **WHEN** `foundry gateway` is started with `task_view` naming an exported packet and the host sends a request containing the bound tool result
- **THEN** the request that reaches the upstream carries the task view in that tool result

### Requirement: The packet file is read strictly
`task_view` SHALL be an absolute path of at most 4096 bytes to a regular file, not a symbolic link, of at most 1 MiB, holding strict JSON with exactly the packet's fields. Anything else MUST make `foundry gateway` refuse to start with `invalid_argument`.

Evidence: src/gateway.rs `parse_config` · no test found

#### Scenario: Relative packet path
- **WHEN** the gateway configuration sets `task_view` to a relative path
- **THEN** `foundry gateway` exits unsuccessfully with error code `invalid_argument`

#### Scenario: Packet with an extra field
- **WHEN** the file named by `task_view` holds a packet with one added top-level field
- **THEN** `foundry gateway` exits unsuccessfully with error code `invalid_argument`

### Requirement: An altered packet is refused
The gateway SHALL check a packet before using it and MUST refuse to start with `invalid_argument` when the view does not match `view_sha256`, when a protected entry is not in its original text, when the view holds more than 128 entries, or when the bound entry is not present exactly once as a folded observation.

Evidence: src/task_host.rs `Packet::validate` · src/task_host.rs::tests::altered_views_and_folded_protected_entries_are_invalid

#### Scenario: View edited after export
- **WHEN** the `revision` inside a saved packet's view is changed by hand and the gateway is started with that file
- **THEN** `foundry gateway` exits unsuccessfully with error code `invalid_argument`

#### Scenario: Protected entry replaced by a summary
- **WHEN** a saved packet is edited so that a constraint is marked as a caller summary, with the view digest recomputed, and the gateway is started with that file
- **THEN** `foundry gateway` exits unsuccessfully with error code `invalid_argument`

### Requirement: The packet is a frozen snapshot read once at startup
The gateway SHALL read the packet once, when it starts. Later changes to the notebook, to the indexed source or to the packet file MUST NOT change what a running gateway applies. A gateway restarted with the same packet SHALL apply the same view.

Evidence: src/gateway.rs `parse_config`, `start` · tests/gateway.rs::exported_view_applies_at_final_bytes_refuses_broken_bindings_and_replays_after_restart

#### Scenario: Restart with the same packet
- **WHEN** a gateway is stopped and a new one is started with the same packet file, and the host sends the same request again
- **THEN** the upstream receives the same body as before the restart

### Requirement: Views are applied only to the pinned OMP request shape
The gateway SHALL consider a task view only after a request has passed its checks for the pinned OMP 18.6.0 chat request (see request-gateway). It finds the bound tool result by that shape's fields: a `tool` message's `tool_call_id` and an `assistant` message's `tool_calls`.

Evidence: src/gateway.rs `chat` · tests/gateway.rs::exported_view_applies_at_final_bytes_refuses_broken_bindings_and_replays_after_restart (replays a recorded OMP 18.6.0 request)

#### Scenario: A recorded OMP tool continuation
- **WHEN** the recorded OMP 18.6.0 request that continues after a `read` tool call is sent through a gateway whose packet binds that call
- **THEN** the upstream receives the request with the task view in that tool result and the gateway answers 200

### Requirement: Exactly one tool result's content is replaced
When a request contains the bound tool result, the gateway SHALL replace only that message's `content` string with a JSON text and MUST leave every other value in the request as it was: other messages, tool calls and their arguments, tool definitions and model settings.

Evidence: src/task_host.rs `Packet::apply_resolved` · tests/gateway.rs::exported_view_applies_at_final_bytes_refuses_broken_bindings_and_replays_after_restart

#### Scenario: Everything else survives
- **WHEN** a request with the bound tool result is forwarded with a view applied, and the forwarded body's tool result content is put back to the original
- **THEN** the forwarded request equals the request the host sent

### Requirement: A frozen view is labelled as exported and unchecked
The replacement text for a frozen packet SHALL be a JSON object with `scope: "exported_task_snapshot"`, `source_freshness: "unchecked_at_send"`, `view_sha256` and the view under `view_at_export`. The states shown on the view's source links describe the time of export, not the time of sending.

Evidence: src/task_host.rs `Packet::content` · tests/gateway.rs::exported_view_applies_at_final_bytes_refuses_broken_bindings_and_replays_after_restart

#### Scenario: Labels on a frozen view
- **WHEN** a request with the bound tool result passes through a gateway configured with `task_view` only
- **THEN** the tool result the upstream receives parses as JSON with `scope: "exported_task_snapshot"` and `source_freshness: "unchecked_at_send"`

### Requirement: The bound tool result must hold the exact original text
The gateway SHALL replace the bound tool result only when its content is a string whose digest equals the packet's `original_sha256`. Other content MUST be refused with `task_view_mismatch` before the upstream is contacted, except the already-applied text described below.

Evidence: src/task_host.rs `Packet::apply_resolved` · tests/gateway.rs::exported_view_applies_at_final_bytes_refuses_broken_bindings_and_replays_after_restart

#### Scenario: A different tool result
- **WHEN** the host sends a request whose bound tool result holds text other than the saved original
- **THEN** the gateway answers 400 and the upstream receives nothing

### Requirement: Broken tool linkage is refused
A request MUST be refused with `task_view_mismatch`, before the upstream is contacted and with nothing changed, when it holds more than one tool result with the bound `tool_call_id`, or when that ID is not listed exactly once under `tool_calls`, in a message with `role: "assistant"` that comes before the tool result.

Evidence: src/task_host.rs `Packet::apply_resolved` · tests/gateway.rs::exported_view_applies_at_final_bytes_refuses_broken_bindings_and_replays_after_restart

#### Scenario: Duplicate tool result
- **WHEN** a request repeats the bound tool result message
- **THEN** the gateway answers 400 and the upstream receives nothing

#### Scenario: The call was renamed
- **WHEN** the assistant message's tool call ID is changed so that no call matches the bound tool result
- **THEN** the gateway answers 400 and the upstream receives nothing

#### Scenario: Result before its call
- **WHEN** the bound tool result appears before the assistant message that made the call
- **THEN** the gateway answers 400 and the upstream receives nothing

### Requirement: A request without the bound tool result passes unchanged
When a request holds no tool result with the bound `tool_call_id`, the gateway SHALL forward the body exactly as received and record no view on the receipt.

Evidence: src/task_host.rs `Packet::apply_resolved` · src/task_host.rs::tests::ceiling_applies_to_the_final_serialized_request_and_absent_carriers_stay_byte_exact

#### Scenario: An earlier turn of the conversation
- **WHEN** a gateway with a packet receives a request that has no tool result for the bound call
- **THEN** the upstream receives the same bytes the host sent
- **AND** the receipt has no `applied_view`

### Requirement: The byte ceiling applies to the final request
The body the gateway would send MUST NOT be larger than the packet's `max_request_bytes`, measured after the replacement, so the view and its JSON escaping count. A request over the ceiling MUST be refused with `task_view_mismatch`. The ceiling counts bytes, not provider tokens.

Evidence: src/task_host.rs `Packet::apply_resolved` · src/task_host.rs::tests::ceiling_applies_to_the_final_serialized_request_and_absent_carriers_stay_byte_exact

#### Scenario: The replacement pushes the request over the ceiling
- **WHEN** an incoming request is under the ceiling but the request with the view in place is over it
- **THEN** the request is refused and nothing is sent upstream

### Requirement: The byte ceiling also covers requests without the bound tool result
A request that has no bound tool result and is larger than the packet's `max_request_bytes` MUST be refused with `task_view_mismatch` and not forwarded.

Evidence: src/task_host.rs `Packet::apply_resolved` · src/task_host.rs::tests::ceiling_applies_to_the_final_serialized_request_and_absent_carriers_stay_byte_exact

#### Scenario: A large request without the bound tool result
- **WHEN** a request that has no bound tool result is larger than the ceiling
- **THEN** the request is refused and nothing is sent upstream

### Requirement: Re-sending an already applied request gives the same body
When the bound tool result already holds exactly the replacement text the gateway would write, the gateway SHALL accept the request and send a body identical to the one it produced the first time.

Evidence: src/task_host.rs `Packet::apply_resolved` · tests/gateway.rs::exported_view_applies_at_final_bytes_refuses_broken_bindings_and_replays_after_restart

#### Scenario: Replay after a restart
- **WHEN** the body a gateway forwarded with a view applied is posted to a restarted gateway using the same packet
- **THEN** the gateway answers 200 and the upstream receives that same body

### Requirement: The receipt records what was applied
For each request sent upstream with a view applied, the receipt's `observation` SHALL carry `applied_view`: `boundary: "gateway_upstream_body"`, the view's `workspace_id`, `task_id` and `revision`, `entry_id`, `tool_call_id`, `view_sha256`, and the digest and byte count of the body received and of the body sent.

Evidence: src/task_host.rs `AppliedView` · tests/gateway.rs::exported_view_applies_at_final_bytes_refuses_broken_bindings_and_replays_after_restart

#### Scenario: Digests match the bytes
- **WHEN** a request is forwarded with a view applied and the receipt log is enabled
- **THEN** the receipt's `applied_view.request_sha256` equals the digest of the body the upstream received
- **AND** `applied_view.incoming_sha256` equals the digest of the body the host sent, and `applied_view.revision` is the exported revision

### Requirement: The applied-view record holds identifiers, digests and counts only
`applied_view` MUST NOT contain the view's text, the caller's summaries or the original tool output. It records what the gateway serialized for one send; it is not a statement that the provider read or used the view.

Evidence: src/task_host.rs `AppliedView` · no test found

#### Scenario: Reading a receipt
- **WHEN** a caller reads a receipt for a request that had a view applied
- **THEN** `applied_view` holds only identifiers, digests, byte counts, the boundary name and, for a live view, the `synchronization` value

### Requirement: A receipt with a malformed applied-view record is rejected
When a receipt is read back, an `applied_view` with an unknown field, a boundary other than `gateway_upstream_body`, a `synchronization` other than `owner_snapshot`, a revision of 0, a blank or over-long identifier, a digest that is not 64 lowercase hexadecimal characters, or a byte count outside 1 to 4194304 MUST make the receipt invalid.

Evidence: src/task_host.rs `AppliedView::validate`; src/receipts.rs receipt parsing (`applied_view`) · no test found

#### Scenario: Wrong boundary
- **WHEN** a receipt whose `applied_view.boundary` is some other value is parsed
- **THEN** the receipt is rejected as invalid

### Requirement: Live views are opt-in and need an exact local owner address
The gateway SHALL fetch the current view from the notebook's owner only when its configuration has `task_view_owner` with exactly the fields `url` and `token_env`. The `url` MUST be `http://127.0.0.1:PORT/mcp` with an explicit non-zero port, no user name, password, query or fragment, and at most 256 bytes.

Evidence: src/task_host/live.rs `Config::validate` · src/task_host/live.rs::tests::owner_admission_requires_an_exact_local_endpoint_and_named_credential

#### Scenario: A remote or named host
- **WHEN** `task_view_owner.url` is `https://example.com/mcp` or `http://localhost:9633/mcp`
- **THEN** the configuration is refused

#### Scenario: A URL with a query, a user name, port 0 or another path
- **WHEN** `task_view_owner.url` is `http://127.0.0.1:9633/mcp?secret=x`, `http://user@127.0.0.1:9633/mcp`, `http://127.0.0.1:0/mcp` or `http://127.0.0.1:9633/other`
- **THEN** the configuration is refused

### Requirement: The owner's token is named, never written, in the configuration
`task_view_owner.token_env` MUST be the name of an environment variable (letters, digits and underscores, not starting with a digit) of at most 256 bytes. The configuration holds the name only, never the token.

Evidence: src/task_host/live.rs `Config::validate` · src/task_host/live.rs::tests::owner_admission_requires_an_exact_local_endpoint_and_named_credential

#### Scenario: A token variable that is not a name
- **WHEN** `task_view_owner.token_env` is `not a name`
- **THEN** the configuration is refused

### Requirement: A live owner needs a packet and its own token variable
`task_view_owner` MUST be refused with `invalid_argument` when the configuration has no `task_view`, or when `token_env` is the variable that holds the upstream key or the variable that holds the gateway's own token (`FOUNDRY_GATEWAY_TOKEN`). The packet stays the fixed reference for which notebook, entry, original text, tool call and byte ceiling apply.

Evidence: src/gateway.rs `parse_config` · no test found

#### Scenario: Owner without a packet
- **WHEN** the gateway configuration has `task_view_owner` but no `task_view`
- **THEN** `foundry gateway` exits unsuccessfully with error code `invalid_argument`

### Requirement: The owner's token comes from the named variable at startup
With `task_view_owner`, the gateway SHALL read the owner's bearer token once at startup from the variable `token_env` names. A variable that is absent, empty, longer than 4096 bytes or not made of visible ASCII characters MUST stop the gateway from starting, with `invalid_argument`.

Evidence: src/task_host/live.rs `Config::credentials`, `Owner::new` · no test found

#### Scenario: Token variable not set
- **WHEN** `foundry gateway` is started with a `task_view_owner` whose `token_env` variable is not set
- **THEN** the gateway exits unsuccessfully with error code `invalid_argument` and accepts no request

### Requirement: The launcher passes the owner's token to the gateway
When the configuration has `task_view_owner`, the `foundry gateway-omp` launcher SHALL pass the variable `token_env` names to the gateway process, and MUST refuse to launch with `invalid_argument` when that variable is absent.

Evidence: src/gateway_launch.rs `run` · no test found

#### Scenario: Launcher without the owner's token
- **WHEN** `foundry gateway-omp` is run with a configuration that has `task_view_owner` while the named variable is not set
- **THEN** the launcher exits with `invalid_argument` and the host is not started

### Requirement: The owner's token is not written to receipts
The gateway MUST NOT write the owner's bearer token to its receipt log.

Evidence: src/task_host.rs `AppliedView` (no credential field); src/task_host/live.rs `Owner` · tests/gateway.rs::live_view_tracks_owner_edits_refuses_revocation_and_recovers_after_owner_restart

#### Scenario: Receipts after a live run
- **WHEN** a gateway with a live owner has forwarded and refused several requests and is then stopped
- **THEN** its receipt log does not contain the owner's token

### Requirement: The current view is fetched from the owner before every request
With `task_view_owner`, the gateway SHALL fetch the notebook's current view before each request it would send upstream, by calling the owner's `task_context` tool with `render`. It reads through the owner and MUST NOT open the store itself.

Evidence: src/task_host/live.rs `Owner::resolve` · tests/gateway.rs::live_view_tracks_owner_edits_refuses_revocation_and_recovers_after_owner_restart

#### Scenario: A request while the owner is running
- **WHEN** a gateway with a live owner receives a request containing the bound tool result
- **THEN** the upstream receives the request with the notebook's current view in that tool result

### Requirement: The owner is a Foundry MCP server with task context enabled
The gateway SHALL obtain a live view from a `foundry mcp` server for the notebook's store that was started with `--experimental-task-context`, `--transport streamable-http` on the loopback address in `url`, and `--auth-token-env` for the same token.

Evidence: src/task_host/live.rs `Config::connect`, `Owner::resolve` · tests/gateway.rs::live_view_tracks_owner_edits_refuses_revocation_and_recovers_after_owner_restart

#### Scenario: An owner started with the three options
- **WHEN** the owner is started with `--experimental-task-context --transport streamable-http --bind 127.0.0.1:PORT --auth-token-env NAME` and the gateway is given that address and token
- **THEN** requests through the gateway are answered 200 with the live view applied

### Requirement: A live view is applied under the packet's binding
A fetched view SHALL be applied with the packet's `entry_id`, `tool_call_id`, `original_sha256` and `max_request_bytes`, under the same tool-result, linkage and ceiling rules as a frozen view. Every other value in the request MUST be preserved.

Evidence: src/task_host.rs `Packet::apply_resolved`; src/task_host/live.rs `Owner::resolve` · tests/gateway.rs::live_view_tracks_owner_edits_refuses_revocation_and_recovers_after_owner_restart

#### Scenario: Everything else survives a live view
- **WHEN** a request is forwarded with a live view and the forwarded tool result content is put back to the original
- **THEN** the forwarded request equals the request the host sent

### Requirement: Edits made through the owner reach the next request
A change saved in the notebook through the owner (a new summary for the bound observation, a newly added entry, a changed selection) SHALL appear in the view applied to the next request, without a new export and without restarting the gateway.

Evidence: src/task_host/live.rs `Owner::resolve` · tests/gateway.rs::live_view_tracks_owner_edits_refuses_revocation_and_recovers_after_owner_restart

#### Scenario: A new summary and a new constraint
- **WHEN** a client of the owner folds the bound observation with a new summary and adds a constraint, and the host then sends its request again
- **THEN** the tool result the upstream receives contains the new summary and the new constraint's text
- **AND** the receipt's `applied_view.revision` is the notebook's new revision

### Requirement: A live view is labelled as live and as of the fetch
The replacement text for a live view SHALL be a JSON object with `scope: "live_task_snapshot"`, `source_freshness: "indexed_at_resolution"`, the view under `view_at_resolution`, and `view_sha256` equal to the digest of that view. Link states in it describe the indexed source at the fetch.

Evidence: src/task_host.rs `Packet::content` · tests/gateway.rs::live_view_tracks_owner_edits_refuses_revocation_and_recovers_after_owner_restart

#### Scenario: Digest of a live view
- **WHEN** a request is forwarded with a live view
- **THEN** the tool result's `view_sha256` equals the digest of its `view_at_resolution`

### Requirement: A live view's receipt says it came from the owner
The receipt's `applied_view` for a live view SHALL carry `synchronization: "owner_snapshot"` and the revision that was fetched. A frozen view's `applied_view` has no `synchronization` field.

Evidence: src/task_host.rs `Packet::apply_resolved`, `AppliedView` · tests/gateway.rs::live_view_tracks_owner_edits_refuses_revocation_and_recovers_after_owner_restart

#### Scenario: Receipt of a live view
- **WHEN** a request is forwarded with a live view and the receipt log is enabled
- **THEN** the receipt's `applied_view.synchronization` is `owner_snapshot`
- **AND** `applied_view.request_sha256` equals the digest of the body the upstream received

### Requirement: A live view matches what an export would carry
A live view MUST carry what an `export_host` of the same revision would carry, so both have the same digest and count the same against the ceiling. Display detail `render` adds is removed first: a source link keeps only `handle` and `status`.

Evidence: src/task_host/live.rs `plain_links` · src/task_host/live.rs::tests::a_resolved_view_keeps_the_links_an_export_digests; tests/gateway.rs::live_view_tracks_owner_edits_refuses_revocation_and_recovers_after_owner_restart

#### Scenario: A linked file changed
- **WHEN** a notebook entry links to a file that was edited and re-indexed, and a request is forwarded with a live view
- **THEN** the entry's link in the delivered view holds only its `handle` and `status: "stale"`

### Requirement: The binding must still hold in the current notebook
A live view SHALL be applied only while the bound entry is still a selected, folded observation with the packet's original digest. When it has been deselected or expanded, or the notebook forgotten, the gateway MUST refuse with 403 `task_view_unavailable` and MUST NOT contact the upstream.

Evidence: src/task_host/live.rs `Owner::resolve`; src/task_host.rs `Packet::validate` · tests/gateway.rs::live_view_tracks_owner_edits_refuses_revocation_and_recovers_after_owner_restart

#### Scenario: The observation is deselected
- **WHEN** a client of the owner deselects the bound observation and the host sends its request
- **THEN** the gateway answers 403 and the upstream receives nothing

#### Scenario: The observation is expanded
- **WHEN** a client of the owner selects the bound observation again but expands it to its original text, and the host sends its request
- **THEN** the gateway answers 403 and the upstream receives nothing

#### Scenario: The notebook is forgotten
- **WHEN** a client of the owner forgets the notebook and the host sends its request
- **THEN** the gateway answers 403 and the upstream receives nothing

#### Scenario: The observation is folded again
- **WHEN** the expanded observation is folded again with a new summary, the owner is running, and the host sends its request
- **THEN** the gateway answers 200 with the new view applied

### Requirement: The notebook's revision never goes backwards within a gateway run
The gateway SHALL remember the highest revision it has applied, starting from the packet's revision, and MUST refuse with `task_view_unavailable` a fetched view whose revision is lower. The memory lasts for one gateway run only.

Evidence: src/task_host/live.rs `Owner::resolve`, `State` · tests/gateway.rs::live_view_tracks_owner_edits_refuses_revocation_and_recovers_after_owner_restart

#### Scenario: A notebook recreated under the same name
- **WHEN** the notebook is forgotten and a new one is created under the same `task_id`, and the host sends its request
- **THEN** the gateway answers 403 and the upstream receives nothing

### Requirement: There is no fallback to the frozen packet
When the current view cannot be obtained (the owner is down, refuses, or answers with an error or an invalid view), the gateway MUST refuse with 403 `task_view_unavailable`. It MUST NOT apply the packet's frozen view or forward the request unchanged.

Evidence: src/gateway.rs `chat`; src/task_host/live.rs `Owner::resolve` · tests/gateway.rs::live_view_tracks_owner_edits_refuses_revocation_and_recovers_after_owner_restart

#### Scenario: The owner is stopped
- **WHEN** the owner process is killed and the host sends its request
- **THEN** the gateway answers 403 and the number of requests the upstream has received does not change

### Requirement: The gateway reconnects after the owner restarts
A failed fetch SHALL discard the gateway's connection to the owner, and the next request SHALL open a new one. Once the owner is running again on the same address, requests are served again without restarting the gateway.

Evidence: src/task_host/live.rs `Owner::resolve` · tests/gateway.rs::live_view_tracks_owner_edits_refuses_revocation_and_recovers_after_owner_restart

#### Scenario: Owner restarted on the same port
- **WHEN** the owner is killed, a request is refused, the owner is started again on the same port, and the host sends its request again
- **THEN** the gateway answers 200 and the receipt shows the notebook's current revision

### Requirement: Fetching the view is bounded in time
One fetch SHALL take at most five seconds and never longer than the time left for the request (see request-gateway). A fetch that does not finish MUST end in 403 `task_view_unavailable`, with nothing sent upstream and no attempt counted.

Evidence: src/task_host/live.rs `Owner::resolve`; src/gateway.rs `chat` · tests/gateway.rs::live_owner_resolution_obeys_the_shorter_gateway_deadline_without_an_attempt (the five-second limit itself has no test)

#### Scenario: An owner that never answers
- **GIVEN** a gateway whose request deadline is shorter than five seconds and an owner address that accepts the connection but never replies
- **WHEN** the host sends a request
- **THEN** the gateway answers 403 within the request deadline
- **AND** the upstream receives nothing and the gateway's health report shows `attempts: 0`

### Requirement: A fetched view is bounded in size
The gateway SHALL ask the owner for a view of at most 262144 bytes and MUST treat a larger reply, an error reply or a reply that is not exactly one text item as unavailable, refusing with 403 `task_view_unavailable`.

Evidence: src/task_host/live.rs `Owner::resolve` · no test found

#### Scenario: A view too large to fetch
- **WHEN** the notebook's selected view is larger than 262144 bytes and the host sends its request through a gateway with a live owner
- **THEN** the gateway answers 403 and the upstream receives nothing

### Requirement: The connection to the owner stays local
The gateway's connection to the owner MUST NOT use a proxy and MUST NOT follow redirects, whatever proxy variables are set in its environment.

Evidence: src/task_host/live.rs `Config::credentials` · no test found

#### Scenario: Proxy variables are set
- **WHEN** the gateway runs with `HTTPS_PROXY` or `ALL_PROXY` set and fetches a view from its owner
- **THEN** the fetch goes directly to the loopback address in `task_view_owner.url`

### Requirement: The host's saved history is not rewritten
Applying a view SHALL change only the request body on its way to the upstream. The gateway MUST NOT read or modify the host's saved session, so the host keeps the original tool result.

Evidence: src/task_host.rs `Packet::apply_resolved` · tests/gateway.rs::real_omp_applies_live_view_on_resumed_tool_history (opt-in, needs an installed OMP 18.6.0); docs/validation.md "Live views, parameterized evidence and CPU task comparisons — 2026-10-10"

#### Scenario: A resumed OMP session
- **WHEN** an installed OMP 18.6.0 reads a file through the gateway, the tool result is saved and folded in a notebook, the notebook is edited through its owner, and OMP resumes the saved session through a gateway with the packet and the live owner
- **THEN** the resumed request that reaches the upstream carries the live view in place of the file text, at the edited revision
- **AND** the host's saved session file still begins with its earlier content and contains neither `exported_task_snapshot` nor `live_task_snapshot`
