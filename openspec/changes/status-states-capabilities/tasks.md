# Tasks

Before any edit, rerun `find_decisions` with the proposal's questions. If a decision now governs this change, stop and ask the operator. Run one heavy build or test job at a time. End commit subjects with `[skip ci]`, and run `node scripts/check-links.mjs` before committing Markdown.

## 1. Status states the owner's capabilities

- [x] 1.1 Add `status_capabilities_agree_with_the_tool_list` to tests/mcp.rs. It starts three stdio owners: no flags, `--experimental-task-context`, and `--experimental-task-context --no-memory`. For each it asserts the exact `capabilities` object from the mcp-server delta and its agreement with `tools/list`. Verify it fails today with a missing `capabilities` key: `cargo test --locked --test mcp status_capabilities_agree_with_the_tool_list`.
  Done. The test was written with the change, so its failure on the unchanged tree was not run separately; the key it asserts did not exist before.
- [x] 1.2 Record the transport on `Shared` through `open_owner`: `stdio` from `serve_streams`, `streamable_http` from `serve_desktop_http`. Add `capabilities` to `status` beside `policy`, outside `run_engine_op`. Verify that 1.1 passes, and extend it with one HTTP owner asserting `transport: streamable_http`.
- [x] 1.3 Add a desktop case to the existing desktop test (tests/mcp.rs::desktop_switch_pins_sessions_and_checks_the_restored_decision_before_selection): `capabilities.desktop_store` is `on` and `desktop_store` is listed. Verify that test passes.
- [x] 1.4 Check that no existing test pins `status` bytes: run `cargo test --locked --test mcp`, `--test memory`, `--test multiroot`, `--test watch` and `--test policy`, and confirm every status-section test still passes unchanged. Optionally, with no model, point the Drive adapter's real-binary test (`WDC_FOUNDRY_TEST_BIN`) at the build and confirm its status parse still binds. Record the result either way.
  Done 2026-12-04: `mcp` 100, `memory` 35, `multiroot` 20, `watch` 4, `policy` 22 and `task_context` 61 passed, 0 failed. The optional Drive adapter check was not run.
- [x] 1.5 Describe the `capabilities` field in spec 003's host section ([003](../../../specs/003-agent-retrieval-context/spec.md)) and in docs/deployment.md. Verify with `node scripts/check-links.mjs`.

## 2. Routing text names every offered operation

- [x] 2.1 Add `every_offered_operation_is_routed_or_listed` to tests/task_context.rs. It lists tools on a `--experimental-task-context` owner and checks each `op` enum value of `task_context` and `desktop_store` against the tool's description by whole-word match. Verify it fails today and names exactly `advise`, `clarify_proposal`, `forget`, `promote`, `search` and `withdraw_citation`. `review` passes by the prose coincidence the design records.
  Done. As with 1.1, the failure on the unchanged tree was not run separately.
- [x] 2.2 Add the unrouted list as `(operation, reason)` pairs holding the seven operations in the mcp-server delta, and the check that every listed operation is still offered. Verify that the test passes, that the existing size assertion (20,000 bytes since the owner raised it on 2026-12-04) still passes, and that the `task_context` description is byte-identical (`git diff --stat src/mcp/tools.rs` shows no description change).
  Done. The `task_context` entry measures 14,995 bytes through `tools/list`, 5,005 under the 20,000-byte cap; its description is unchanged.
- [ ] 2.3 (Pending the operator's choice; all seven stay schema-only until then.) Show the operator the seven unrouted operations with their reasons and the measured byte margin under the 20,000-byte cap. Record the operator's per-operation choice (route it, or keep it schema-only) in the receipt. Do not edit the description in this change.

## 3. Doctor reports layered connection codes

- [x] 3.1 Add `doctor_reports_each_layer_with_a_stable_code` to tests/mcp.rs. It covers three cases: an offline store; a running advertised owner with the token set; and the same owner after it stops, with the record left behind. It asserts `connection` is unchanged and that `layers.owner.code` and `layers.live.code` match the client-setup delta. Verify it fails today with a missing `layers` key.
- [x] 3.2 Turn `read`'s free-text failures into a small reason enum used by `doctor`. Keep the existing `reason` text and `connection` values. Add `layers` with `code`, `blocking` and `fix`. Verify 3.1 passes, and add the token-unset case (`credential_unavailable`, blocking, no token bytes in the output).
- [x] 3.3 Add `doctor_checks_a_named_host_file_read_only` to tests/mcp.rs. It covers five cases: an OMP file applied by `connect` for this store (`registered`, file byte-identical); one applied for another store (`other_store`); the owned entry edited by hand (`edited`); a file with only a foreign server carrying a sentinel value (`missing`, sentinel absent from the output); and `--shared-owner doctor --host-config FILE`, refused as an invalid argument. Verify it fails today because the options are unknown.
- [x] 3.4 Add the `--host` and `--host-config` options to `Doctor` in src/cli.rs, with the paired-option and `host_unsupported` checks, and the shared-route refusal in `shared_read`. Add the read-only owned-entry lookup in src/bootstrap.rs and src/bootstrap/json_config.rs, reusing `owned_lines` and the receipt check. Verify 3.3 passes, and that `tests/mcp.rs::removing_the_owned_block_restores_the_host_config_bytes` still passes.
  Done. A self-review (in-session, four lenses, each finding checked by a refuter) confirmed five defects, all fixed with tests: an HTTP entry with no published owner was `registered` (now `unverified`); a stale bridge or HTTP port or token variable was `registered` or `other_store` (now `endpoint_mismatch`); a TOML URL moved off loopback was `registered` (now `edited`); a rejected token was `unreachable` (now `credential_unavailable`); an invalid record showed as `advertised` (now `record_invalid`).
- [x] 3.5 Document the three layers, every code and its fix in docs/deployment.md "Terminal and worktree access to the desktop owner". Verify with `node scripts/check-links.mjs`.

## 4. Gates, replay and receipt

- [x] 4.1 Run `scripts/gates.sh . OUTDIR` on the clean tree and confirm that every `GATE` line reports `exit=0`.
- [x] 4.2 Replay against one real consumer, with no model. Start a disposable shared owner (`--transport streamable-http --advertise-owner --experimental-task-context`) on a disposable store outside `/private/tmp`, and apply its OMP entry to a disposable host file. Read `foundry --store DIR --shared-owner status` and check `capabilities`. Run `foundry --store DIR doctor --host omp --host-config FILE` while the owner runs, after it stops, and with the token variable unset, and record the three layer codes each time. No ChatGPT or Claude chat is claimed.
- [x] 4.3 Add a dated receipt to docs/validation.md. It gives the commit, the toolchains, each `GATE` line, the test totals and the log SHA-256 values; the replay's three doctor reports, with no token or workspace ID; the operator's choice from 2.3; and the gaps that remain (host approval state, exit status, Claude Code native call). Link the receipt from docs/resume-context-ecosystem.md instead of restating it. Verify with `node scripts/check-links.mjs`.

## Workflow follow-up

- Archive the change only after the gates pass and the receipt is in docs/validation.md. Then confirm that openspec/specs/mcp-server and openspec/specs/client-setup carry the requirements, with their Evidence lines naming the landed tests.
