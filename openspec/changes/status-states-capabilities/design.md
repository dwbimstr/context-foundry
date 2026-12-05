# Design

## Context

See proposal.md, "Why". Current state that shapes the approach:

- The owner already holds every input `capabilities` needs except the transport. `Shared` keeps `no_memory` and `experimental_task_context` (src/mcp.rs), and the session handler knows whether it has desktop stores (`FoundryMcp::for_session` in src/mcp/tools.rs removes `desktop_store`, `task_context`, `diff_impact` and `memory` from the router from the same values). The transport is chosen in `serve_streams` or `serve_desktop_http` (src/mcp/transport.rs). Both call into `open_owner` (src/mcp/startup.rs), so the transport is known at that point but not stored.
- `status` builds its JSON inside `run_engine_op` and then adds the engine-free sections `policy`, `decision_semantic` and `model_resources`. A busy store makes `status` return `busy`. That behavior stays (mcp-server "One operation runs at a time and none wait").
- `doctor` (src/shared_owner.rs) branches three ways. With a published record it calls `read(..., doctor=true)`, which connects, calls `status` and checks `store_location_id`. Otherwise it opens the store and reports `offline`. If the store is busy it reports `busy_unadvertised` with the holder PIDs from `lsof`. Failures inside `read` are free-text reasons: "owner credential is missing or invalid", "owner connection timed out", "advertised owner is unavailable", "connected owner serves another store" and "owner read deadline exceeded".
- `connect --apply-config/--remove-config` already finds Foundry's owned entry in a host file: `owned_lines` and `remove_owned_block` for TOML in src/bootstrap.rs, and `json_config::receipt_path`/`load_receipt` for JSON in src/bootstrap/json_config.rs. Each recognizes "edited; reconcile manually" when the bytes no longer match what Foundry wrote.
- The `task_context` entry (description plus compact schema) measures about 14,990 bytes by an offline sum: compact schema 11,194 bytes and JSON-escaped description 3,689 bytes. The cap in `tests/task_context.rs` was 15,000 when this was written; the owner raised it to 20,000 on 2026-12-04 (“raise the cap”). Measured through `tools/list` on the built change, the entry is 14,995 bytes, 5,005 under the new cap.

## Goals / Non-Goals

**Goals:**
- One place a host or adapter can read what this owner offers, which is always consistent with `tools/list`.
- A `doctor` report whose layers can be tested by stable code instead of by free text.
- A test that turns "the description forgot an operation" into a failing check.

**Non-Goals:**
- A changed exit status for `doctor` (Cedar-style outcome statuses, m0113). That needs its own owner decision about which numbers to use.
- Seeing host-private approval state, such as Claude Code's pending approval. Foundry reads only the file the operator names.
- Scanning every host's configuration locations, or covering more than one host per call.
- Lengthening or rewording any tool description or the `initialize` text. Default descriptions are pinned exactly by spec 003, and `task_context` is at its byte cap.
- `capabilities` in CLI `foundry status`. A CLI read opens the store itself and has no owner or transport to describe. `--shared-owner status` already relays the owner's result, which will carry the object.
- Remote reachability, authentication changes or stateless MCP. These conflict with spec 003 ("Bind IPv4 loopback only") and need an owner decision.
- Reconciling spec 003's sentence "no stdio-to-HTTP shim" with the shipped `owner-stdio` bridge. The audit found it; it is a separate documentation repair.

## Decisions

1. **Add the transport to `Shared`, set by `open_owner`.**
   - `serve_streams` passes `stdio`; `serve_desktop_http` passes `streamable_http`.
   - Alternative: a field on `ServerOptions`. Rejected, because the CLI would have to set a value the transport function already implies, and two sources could disagree.
   - Alternative: inferring the transport from request extensions on each call. Rejected, because it is per-request work for a launch-time fact.

2. **Build `capabilities` beside `policy`, outside `run_engine_op`, from the same fields `for_session` reads.**
   - `desktop_store` comes from `self.desktop.is_some()` in the session handler, the same test that keeps the route.
   - The memory reason is a fixed code, `no_memory_flag`, not prose, so clients can match it.
   - `--no-memory` is the only way memory is off today. A later reason gets its own code.
   - Alternative: deriving the object from the router's route map. That would make the two agree by construction. Rejected, because `status` would then report whatever the router happens to hold, and the focused test would compare a value with itself. Separate derivation plus a test that compares them catches a drift in either.

3. **`capture: "explicit_submission_only"` is a constant.**
   - The owner never collects host transcripts, and memory and notebooks save only submitted records (project-memory: "nothing is captured automatically").
   - When memory and notebooks are both off, the constant is still true: nothing is collected, and the `memory` and `notebooks` fields show that nothing can be submitted either.
   - Pilot capture is a separate helper binary, not this owner, so it does not change the value.

4. **`doctor` layers are computed from the branches `doctor` already has.**
   - The free-text failures in `read` become a small error enum: `credential_unavailable`, `unreachable` (connect failure or connect timeout), `other_store`, and `refused` (an error result or the read deadline). Doctor maps the enum to the live code, and keeps the old text as the `reason` and in `connection`.
   - `owner` maps from today's branches: `advertised` (a record exists and loads), `busy_unadvertised` and `offline`. A record that exists but does not load is `record_invalid`, and no connection is tried (added after self-review: it had shown as `advertised` with a `refused` live layer).
   - A connect failure is `unreachable`, unless one bounded probe under `doctor` gets the owner's 401, which makes it `credential_unavailable` (added after self-review). The `reason` text is unchanged.
   - Alternative: a new diagnostic subcommand. Rejected, because `doctor` already is that command, and a second one would split the operator's checklist.

5. **The registration layer reuses the ownership code read-only.**
   - A new function in src/bootstrap.rs returns the owned entry's state for a path without writing: absent, edited, or present with its launch arguments or URL. It uses the same `owned_lines` and receipt logic that `--remove-config` trusts.
   - `other_store` means the owned entry names a different `--store` path.
   - An HTTP entry, or a stdio bridge (`owner-stdio --port P --token-env E`), is compared with the published record's port and token variable: equal is `registered`, different is `endpoint_mismatch`. An HTTP entry carries no store identity, so with no published record it is `unverified`; a bridge names its store, so it is `registered` and waits for the owner (added after self-review).
   - TOML hosts keep no receipt. Their `edited` covers damaged markers and a URL, token variable or `--store` not in the form Foundry writes; other edits inside the markers are not detected.
   - `unreadable` covers a missing file, a link, or a file that is not regular text.
   - The function returns only the state and never the file's other contents, so other servers' values cannot reach the output.
   - Alternative: re-printing the expected configuration and comparing bytes. Rejected, because the expected bytes depend on launch options, such as profiles, `--http-port` and the token variable name, that `doctor` does not know.

6. **The routing test reads the served catalog, not the source file.**
   - It starts an owner with `--experimental-task-context`, lists tools, and for each tool collects the operations from the `op` enum, wherever it sits: `properties.op.enum` for `desktop_store`, and `properties.command.properties.op.enum` for `task_context`. The 28-value `task_context` enum is the authority; the `allOf` branches only add per-operation rules. The `edits[].op` enum of `apply` is excluded, because those are fields of one operation, not operations. It checks each against the description by whole-word match, where letters, digits and `_` are word characters.
   - The unrouted list is a `const` array of `(operation, reason)` in the test file.
   - The test also fails when a listed operation is no longer offered, so the list cannot go stale.
   - Alternative: parsing src/mcp/task_context.schema.json directly. Rejected, because the catalog is what a client sees, including route edits made in `for_session`.

## Risks / Trade-offs

- [A one-word operation can pass by coincidence. Today `review` matches "Since last review", although no line routes the `review` operation.] → Mitigation: `review` is on the unrouted list on purpose, with that reason. The reviewer of a later one-word operation checks the match by hand, and the design records this limit instead of adding a prose filter.
- [The unrouted list could become a dumping ground.] → Mitigation: each entry carries a reason, and the owner decides per operation whether to route it, which would need description space under the 20,000-byte cap, or keep it schema-only.
- [`status` stays `busy` while another call holds the store, so a host cannot read `capabilities` during a long `index`.] → Mitigation: accepted. It is the existing admission rule. `tools/list` still answers during that time and agrees with the object.
- [Clients that compare `status` byte-for-byte will see a new key.] → Mitigation: no test in the baseline pins `status` bytes, as far as a read of tests/mcp.rs shows; this was not run. The Drive adapter reads named keys, also by reading only. Task 1.4 checks both.
- [A host file can hold other servers' secrets.] → Mitigation: the reader keeps only Foundry's own entry state and prints nothing from the file. A test asserts that a sentinel value in another entry is absent from the output.

## Migration Plan

The change is additive. Install it with the normal upgrade. Rolling back to the previous version removes the `capabilities` key and the `layers` object; no store, notebook or host file changes in either direction.
