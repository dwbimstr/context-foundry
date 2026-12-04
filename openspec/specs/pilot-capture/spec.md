# pilot-capture Specification

## Purpose
Pilot capture is an optional apparatus for running a small, bounded coding experiment on one pinned coding host (OMP) and recording what that host actually sent to its model provider. A Rust capture session owns the credential, the provider connection, the spending ledger, the evidence journal and the host's lifetime; the host itself runs without network access and never holds a real credential. The apparatus records digests, counters and identities, keeps prompts, source and transcripts in owner-only files, and limits what may be claimed from a run to a description of that run.

Terms used below. The *helper* is the `foundry-pilot-capture` binary. The *host* is the pinned OMP executable, identified by its SHA-256 (`policy::OMP_SHA256`). The *bridge* is a small extension the capture loads into the host; it relays each model request to the capture session over private pipes. A *slot* is one fresh host process given one prompt. The *probe* is a single slot that only tests the transport; the *coding* scope is eight slots in a fixed order, two *arms* (A and B) for each of four *pairs*. Arm B's prompt carries a *view* (a frozen Foundry `context` answer); arm A's prompt is the pinned arm-A prompt. The *pilot root* is the private directory that holds seed, workspaces, stores, views, manifests, runs and checks. The *run directory* is the private directory one capture run claims. The *journal* is the run's append-only evidence log, `journal.jsonl`. A *permit* is the right to send one generation (one model request). A *reservation* is the worst-case cost set aside for a permit before anything is sent. A *halt* is a permanent stop of a run. A *seal* is the record that closes a probe or a checked coding slot. *Live* mode talks to the real provider with owner evidence; *verification* mode is a library-only mode that talks to a test fixture on the loopback address with a synthetic credential, and is how the tests named below drive the same session code.

History and rationale: [003 agent retrieval context](../../../specs/003-agent-retrieval-context/spec.md), its frozen [bounded pilot v1 contract](../../../specs/003-agent-retrieval-context/contracts/bounded-pilot-v1.md) and the draft [bounded pilot v2 contract](../../../specs/003-agent-retrieval-context/contracts/bounded-pilot-v2.md).

## Requirements

### Requirement: Opt-in build and a separate helper
Pilot capture SHALL be compiled only when the `pilot-capture` Cargo feature is enabled on a unix platform, and SHALL be reached only through the separate `foundry-pilot-capture` helper. The default build and the `foundry` binary MUST NOT contain it.

Evidence: `Cargo.toml` feature `pilot-capture` and `[[bin]] foundry-pilot-capture` (`required-features`), `src/lib.rs` module gate for `pilot_capture` · `docs/validation.md` "Live-capture implementation and no-provider qualification — 2026-11-05"

#### Scenario: Default build
- **WHEN** the crate is built without `--features pilot-capture`
- **THEN** no `foundry-pilot-capture` binary is produced
- **AND** `foundry` offers no pilot capture command

### Requirement: Six helper commands with named refusals
The helper SHALL accept exactly `preflight`, `render`, `materialize`, `manifests`, `probe` and `coding`. A missing or unknown command, or a missing required flag, MUST print a usage text on standard error and exit with status 2 before reading any input. A refused operation MUST print one JSON object `{"refused": true, "class": …, "code": …}` on standard error and exit with status 2; the object carries a fixed fault class and a fixed code and never upstream bodies, headers, credentials or prompt text.

Evidence: `src/bin/foundry_pilot_capture.rs` `main`, `usage`, `refuse`; `src/pilot_capture.rs` `CaptureFault` · `tests/pilot_capture.rs::authority_manifests_cli_requires_explicit_run_dir_before_inputs`, `src/bin/foundry_pilot_capture.rs::restore_tests::probe_restore_failure_finishes_halted_without_http`

#### Scenario: Missing required flag
- **WHEN** `foundry-pilot-capture manifests --pilot-root DIR --inputs FILE` is run without `--run-dir`
- **THEN** the helper exits with status 2, standard error starts with `usage:` and standard output is empty
- **AND** neither the pilot root nor the inputs file is created or read

#### Scenario: Refused probe
- **WHEN** `foundry-pilot-capture probe` cannot restore the probe workspace from the seed
- **THEN** the helper exits with status 2 and the refusal names its class and code

### Requirement: Preflight reads no credential and uses no network
`foundry-pilot-capture preflight` SHALL report, as one JSON object, the host's SHA-256 and whether it matches the pin, whether `/usr/bin/sandbox-exec` is present, the bridge and helper digests, whether the boot identity and the continuous clock are available and, when `--contract` is given, whether the contract matches its pinned digest. It MUST NOT read a credential or use the network, and it SHALL exit 0 only when the host pin matches and `sandbox-exec` is present.

Evidence: `src/bin/foundry_pilot_capture.rs` `preflight` · no test found

#### Scenario: Host does not match the pin
- **WHEN** `foundry-pilot-capture preflight --omp PATH` names an executable whose SHA-256 differs from the pinned host
- **THEN** the report has `omp_pin_ok: false`, `network_used: false` and `credential_read: false`
- **AND** the helper exits with status 1

### Requirement: Owner-only files, refused rather than repaired
Every directory the capture creates SHALL be mode 0700 and every file mode 0600, owned by the current user, created exclusively and synced, without changing the caller's file-creation mask. Every private document or directory the capture reads (admission file, inputs file, authority receipt, launch manifest, ratecard, views, probe seal, credential file, run directory, workspaces) MUST already be a real file or directory with exactly those modes; a symlink, a special file, a wider mode or another owner MUST be refused with `private_artifact_not_private`, and the capture MUST NOT change the offending entry. A new private file MUST NOT replace an existing entry.

Evidence: `src/pilot_capture.rs` `require_private_metadata`, `create_private_dir`, `write_private_new`, `open_private_file`, `read_private_evidence`; `src/bin/foundry_pilot_capture.rs` `read_private`, `write_private` · `src/pilot_capture.rs::tests::privacy_new_artifacts_establish_exact_modes_without_changing_parent_mask`, `::privacy_private_open_rejects_special_types_modes_and_preserves_opened_identity`, `::privacy_new_artifact_collisions_do_not_replace_or_normalize_existing_entries`, `tests/pilot_capture.rs::privacy_named_admission_documents_refuse_before_claim_without_normalizing_inputs`, `src/bin/foundry_pilot_capture.rs::restore_tests::privacy_cli_writer_is_exact_and_reports_encoding_creation_and_parent_failures`

#### Scenario: Group-readable authority receipt
- **GIVEN** an authority receipt whose mode is 0640
- **WHEN** `foundry-pilot-capture probe --admission FILE` names it
- **THEN** the probe is refused with class `privacy` and code `private_artifact_not_private`
- **AND** the receipt keeps its bytes and its mode, no run directory is created and the authority is not claimed

#### Scenario: Output name already taken
- **WHEN** the helper must write `probe-seal.json` or `coding-report.json` and an entry of that name already exists
- **THEN** the write is refused with `private_output_create_failed` and the existing entry is unchanged

### Requirement: Bounded inspection of private trees
One inspection of private directories SHALL examine at most 16,384 entries, 64 levels of depth and 8 MiB of path bytes in total across all the roots it covers, and MUST stop at its deadline when one is set. Exceeding any bound MUST be refused with `private_tree_limit`; an incomplete inspection is never reported as success.

Evidence: `src/pilot_capture.rs` `PrivateTreeBudget`, `collect_private_tree`, `verify_private_tree` · `src/pilot_capture.rs::tests::privacy_tree_budget_is_shared_and_counts_os_path_bytes_without_lossy_utf8`, `::privacy_tree_depth_deadline_and_missing_entry_refuse_incomplete_success`

#### Scenario: Tree deeper than the bound
- **WHEN** a helper command opens a pilot root that contains a directory chain more than 64 levels deep
- **THEN** the command is refused with class `privacy` and code `private_tree_limit`

### Requirement: Two declared executable exceptions only
The only files allowed mode 0700 inside private trees SHALL be the compiled checker at `out/check` under a checker root and the host's own native module at its fixed path under a run's `hosts/<host>` directory. Any other executable, or either file at any other location, MUST be refused with `private_artifact_not_private`.

Evidence: `src/pilot_capture.rs` `verify_private_run_root`, `verify_private_isolation_root`; `src/pilot_capture/host.rs` `is_run_native_module`; `src/pilot_capture/apparatus.rs` `PilotRoot::open` · `src/pilot_capture.rs::tests::privacy_tree_executable_exception_is_only_the_declared_checker_path`, `::privacy_host_native_run_exception_requires_exact_path_mode_and_real_file`, `src/pilot_capture/apparatus.rs::tests::privacy_pilot_root_native_exception_is_limited_to_exact_run_host_locations`

#### Scenario: Executable file in a workspace
- **WHEN** a slot is started and a file in its workspace has mode 0700
- **THEN** the slot is refused with `private_artifact_not_private` and no host is launched

### Requirement: Pinned inputs are rehashed before use
`materialize`, `manifests`, `probe` and `coding` SHALL read an inputs file that names the owner's evidence roots and executables, and SHALL verify the SHA-256 of every pinned input (the Foundry release, its semantic profile, the embedding worker, model and tokenizer the profile names, the host, the compiler, the task, the arm-A prompt, the oracle, the allocation and the five seed files) before using any of them. A missing or changed input MUST be refused with a `pins` class code such as `pinned_input_missing` or `pinned_input_changed`.

Evidence: `src/pilot_capture/apparatus.rs` `EvidenceInputs::verify`, `require_pin` · `tests/pilot_capture.rs::full_pilot_pipeline_qualifies_without_provider` (ignored by default; needs the private evidence roots), `docs/validation.md` "Pilot apparatus and frozen launch inputs — 2026-11-06"

#### Scenario: Changed seed file
- **WHEN** `foundry-pilot-capture materialize` is run and one seed file no longer matches its pinned digest
- **THEN** the command is refused with class `pins` and no pilot root is claimed

### Requirement: Materialize claims a fresh pilot root and freezes four views
`foundry-pilot-capture materialize --pilot-root DIR --inputs FILE` SHALL claim a pilot root that does not yet exist, create its fixed private layout, install the five-file seed, and for each of the four pairs build a fresh workspace from the seed, a fresh store and one view by running the pinned Foundry release (`index`, `semantic prepare`, `context` with the pinned query and a 2,048-token allowance). It MUST refuse when a pair's store already exists, the index is incomplete, semantic preparation is incomplete or not ready, the view is empty, over its allowance or not marked `semantic:ready`, the workspace changed during preparation, or a pair takes longer than 180 seconds or all pairs longer than 900 seconds. Each view and its record are written as private files and reported on standard output by digest, size and token count, not by content.

Evidence: `src/pilot_capture/apparatus.rs` `PilotRoot::create`, `install_seed`, `materialize_views` · `tests/pilot_capture.rs::full_pilot_pipeline_qualifies_without_provider` (ignored by default), `src/pilot_capture/apparatus.rs::tests::privacy_real_semantic_outputs_from_the_bounded_launcher`, `docs/validation.md` "Private full pipeline and preview archival — 2026-11-13"

#### Scenario: Views materialized
- **WHEN** `materialize` completes
- **THEN** standard output lists four views with their SHA-256, byte size, delivered token count and header line
- **AND** every file under the pilot root is mode 0600 and every directory 0700

### Requirement: Workspaces are restored from the seed before every slot
Before the probe and before each coding slot the capture SHALL rebuild the slot's workspace from the installed seed, first archiving the previous arm's workspace unchanged under the pilot root's `archive` directory. It MUST refuse with `seed_tree_not_exact` when the seed directory does not hold exactly the five seed files and with `seed_changed` when one of them differs from its pin, and it MUST refuse an existing workspace that is not private before archiving or replacing anything. A restore failure halts the run before any host is launched.

Evidence: `src/pilot_capture/apparatus.rs` `restore_workspace`, `check_seed_tree`, `copy_tree`, `run_probe`, `run_coding` · `src/bin/foundry_pilot_capture.rs::restore_tests::probe_restore_failure_finishes_halted_without_http`, `::coding_restore_failure_after_fixture_probe_retains_all_rows_and_fails_cli`, `src/pilot_capture/apparatus.rs::tests::privacy_restore_refuses_old_workspace_before_archive_or_seed_replacement`

#### Scenario: Empty seed directory
- **WHEN** `probe` runs against a pilot root whose seed directory is empty
- **THEN** the run halts with class `pins` and code `seed_tree_not_exact`
- **AND** the journal ends with one `halt` record and a `finished` record, the `hosts` directory is empty, no HTTP request was made and no `probe-seal.json` exists

### Requirement: Preview rendering sends nothing
`foundry-pilot-capture render` and the rendering step of `manifests` SHALL launch the actual host for a slot, let it serialize its first model request, validate that request, and stop before any token count or provider request; no credential is read. The result SHALL be request commitments only: SHA-256 digests of the body, system text, tools, settings, stable prefix and initial user prompt, the cache-marker layout, the beta header value, the count projection digest, and the bridge and host digests. After the preview host has stopped, its run directory is kept as data: the host's native module copy is changed to mode 0600, and the preview MUST fail when the host's process group is not confirmed gone, when that file is hard-linked elsewhere, or when the tree holds a wrong mode or an undeclared executable.

Evidence: `src/pilot_capture.rs` `render_binding`, `archive_preview_run`, `RenderBinding` · `tests/pilot_capture.rs::preview_render_pairs_match_without_any_request`, `src/pilot_capture.rs::tests::preview_archive_preserves_bytes_and_admits_only_closed_data`, `::preview_archive_requires_confirmed_host_shutdown_before_any_change`, `::preview_archive_refuses_a_shared_inode_without_changing_either_name`, `::preview_archive_refuses_wrong_modes_and_undeclared_executables`

#### Scenario: Render one slot
- **WHEN** `foundry-pilot-capture render --run-dir DIR --workspace DIR --prompt-file FILE` completes
- **THEN** standard output is one JSON object of digests and layout for that slot
- **AND** no token-count or generation request left the machine

### Requirement: Manifests bind every slot and the run directory
`foundry-pilot-capture manifests --pilot-root DIR --inputs FILE --run-dir DIR` SHALL render the probe and all eight coding slots with the actual host and write a probe manifest and a coding manifest as private files under the pilot root. Each manifest SHALL bind the contract digest, the host digest, the canonical run directory, the pilot root as the host's isolation root, every verified input pin, the four views and, per slot, its workspace, prompt digest, source digests and render commitments. `--run-dir` is required and never defaulted. The two arms of a pair MUST render the same system text, tools, settings, beta value, cache layout, bridge and host; a difference outside the initial user prompt MUST be refused with `pair_render_mismatch`.

Evidence: `src/pilot_capture/apparatus.rs` `build_manifests`, `arm_prompt`; `src/pilot_capture.rs` `LaunchManifest`, `RenderBinding::matches_pair` · `tests/pilot_capture.rs::authority_manifests_cli_requires_explicit_run_dir_before_inputs`, `::preview_render_pairs_match_without_any_request`, `::full_pilot_pipeline_qualifies_without_provider` (ignored by default)

#### Scenario: Manifests written
- **WHEN** `manifests` completes
- **THEN** standard output names the run directory, both manifest paths and their SHA-256 digests
- **AND** the two arms of each pair differ only in the digest of the initial user prompt

### Requirement: Verification mode cannot become live authority
Verification mode SHALL be a separate admission type available only through the library. It MUST refuse a credential that does not start with `sk-ant-verify-` (`verification_credential_not_owned`) and an endpoint that is not a loopback address (`verification_endpoint_not_loopback`), and its transport SHALL trust only the one supplied certificate authority. A check receipt marked as a fixture MUST NOT be accepted in live mode, and a probe seal from one mode MUST NOT be continued in the other (`probe_handoff_mode_mismatch`). The helper's `probe` and `coding` commands always use live admission.

Evidence: `src/pilot_capture.rs` `VerificationAdmission`, `check_verification`, `CaptureSession::open_after_probe`, `Inner::seal_slot`; `src/pilot_capture/wire.rs` `Endpoint`, `Transport::new` · `tests/pilot_capture.rs::verification_cannot_target_anything_but_numeric_loopback`, `::verification_transport_speaks_only_to_the_owned_fixture`, `::stage1_probe_end_to_end_and_clean_handoff`, `::coding_credential_refusal_preserves_the_seal_and_prevents_continuation`, `src/pilot_capture/wire.rs::tests::verification_endpoints_must_be_numeric_loopback_with_one_owned_ca`; no test found for the fixture-receipt refusal in live mode

#### Scenario: Verification with a non-loopback endpoint
- **WHEN** a verification session is opened through the library with a fixture address that is not loopback
- **THEN** it is refused with `verification_endpoint_not_loopback` and no run directory is claimed

### Requirement: Live gates refuse by name before any claim or credential
`probe` and `coding` SHALL read an admission file that names evidence paths only: pilot root, inputs, run directory, contract, authority receipt, ratecard, credential file and, for coding only, a probe seal. Before claiming anything or reading the credential, the capture SHALL check in order: the contract digest (`contract_digest_mismatch`); the host pin; the owner's authority receipt (`authority_receipt_missing`, `authority_receipt_invalid`), which MUST state that rights were approved (`rights_not_approved`) and MUST name the same contract, the same scope, this helper's own digest (`implementation_digest_mismatch`) and the digests of the launch manifest and ratecard; the launch manifest, including its slot order, its run directory, every pinned file and every view (`launch_view_changed`); and the ratecard, which MUST name the pinned model and standard service, bind an account and pricing evidence by digest (`ratecard_account_unbound`) and carry no rate above the budget rates. A refused admission creates no run directory and leaves the authority unclaimed.

Evidence: `src/pilot_capture.rs` `validate_live`, `verify_manifest_pins`, `AuthorityReceipt`, `Ratecard`; `src/bin/foundry_pilot_capture.rs` `AdmissionFile`, `load_admission` · `tests/pilot_capture.rs::live_admission_refuses_by_name_before_credentials_or_claims`, `::live_gates_refuse_in_order_and_claim_the_authority_once`, `src/pilot_capture.rs::tests::ratecards_parse_exactly`

#### Scenario: No authority receipt
- **WHEN** `probe` is run and the authority receipt named by the admission file does not exist
- **THEN** it is refused with class `authority` and code `authority_receipt_missing`
- **AND** the run directory does not exist afterwards

#### Scenario: Rights not approved
- **WHEN** the authority receipt has `rights_approved: false`
- **THEN** admission is refused with `rights_not_approved` before the credential file is opened

### Requirement: Admission scope and untested live refusals
A probe admission file MUST NOT name a probe seal and a coding admission file MUST name one; otherwise the helper refuses with `admission_scope_invalid`. An authority receipt for one scope MUST NOT admit the other (`authority_scope_mismatch`), a manifest whose slots are not the frozen order MUST be refused (`launch_manifest_slot_order`), a ratecard rate above the budget rates MUST be refused (`ratecard_exceeds_budget_rates`), a changed pinned file MUST be refused (`launch_pin_changed`), and a fresh coding session that cites a probe seal without continuing that probe MUST be refused (`coding_requires_probe_handoff`).

Evidence: `src/bin/foundry_pilot_capture.rs` `load_admission`; `src/pilot_capture.rs` `validate_live`, `verify_manifest_pins`, `CaptureSession::open` · no test found

#### Scenario: Probe admission that names a seal
- **WHEN** `foundry-pilot-capture probe --admission FILE` is run and the file has a `probe_seal` entry
- **THEN** the helper refuses with class `authority` and code `admission_scope_invalid`

### Requirement: The authorized run directory is the only run directory
A launch manifest SHALL name its run directory as an absolute canonical path; a manifest without one or of an older kind MUST be refused (`launch_manifest_invalid`), a non-canonical one with `launch_manifest_run_not_canonical`, and a declared run directory that resolves elsewhere with `run_dir_authority_mismatch`. A new run MUST claim a directory that does not exist yet, inside a private parent; an existing directory is refused with `run_dir_claim_failed`. The claimed directory holds a `claim.json`, a `hosts` directory and the journal.

Evidence: `src/pilot_capture.rs` `check_manifest_run_dir`, `resolved_run_dir`, `claim_run_dir`, `check_claimed_run_dir`, `LAUNCH_MANIFEST_KIND` · `tests/pilot_capture.rs::authority_missing_or_legacy_run_binding_refuses_before_claim`, `::authority_run_mismatch_and_noncanonical_binding_refuse_before_claim`, `::probe_seal_refuses_changed_journal_and_stays_halted`, `docs/validation.md` "Pilot authority and run-path binding — 2026-11-11"

#### Scenario: Run directory differs from the manifest
- **WHEN** the admission file's run directory resolves to a different directory than the manifest authorizes
- **THEN** admission is refused with `run_dir_authority_mismatch` and nothing is claimed

#### Scenario: Run directory reused
- **WHEN** a second run is opened on a run directory that an earlier run already claimed
- **THEN** it is refused with `run_dir_claim_failed`

### Requirement: One authority receipt admits one run
After every gate has passed, the capture SHALL claim the authority receipt by exclusively creating a private `.claim` marker beside it, and SHALL never remove that marker. A receipt whose marker exists MUST be refused with `authority_already_claimed`. The claim is consumed even when the credential is then refused.

Evidence: `src/pilot_capture.rs` `claim_authority` · `src/pilot_capture.rs::tests::an_authority_receipt_admits_one_run_only`, `tests/pilot_capture.rs::live_gates_refuse_in_order_and_claim_the_authority_once`

#### Scenario: Receipt used twice
- **WHEN** an authority receipt that already admitted a run is presented for a second run
- **THEN** the second admission is refused with class `authority` and code `authority_already_claimed`

### Requirement: The credential is read last and its refusal is recorded
The credential file SHALL be read only after the authority and the run directory are claimed and the journal exists. A missing file is refused with `credential_missing`, and text that is not a bounded credential with `credential_shape_invalid`. Because the claim is already spent, the refusal MUST be written to the journal as a `halt` record with phase `credential_admission` before it is returned; if that record cannot be written, the journal failure is the reported error and no session is returned. No host is launched and no HTTP request is made.

Evidence: `src/pilot_capture.rs` `read_credential`, `Journal::credential_refusal`; `src/pilot_capture/wire.rs` `Credential::new` · `tests/pilot_capture.rs::claimed_credential_refusal_is_durable_and_append_failure_stays_closed`, `::coding_credential_refusal_preserves_the_seal_and_prevents_continuation`, `::live_gates_refuse_in_order_and_claim_the_authority_once`, `src/pilot_capture/wire.rs::tests::credentials_are_bounded_and_never_formatted`, `docs/validation.md` "Pilot credential-refusal durability — 2026-11-11"

#### Scenario: Credential file absent
- **WHEN** every gate passes and the credential file does not exist
- **THEN** admission is refused with `credential_missing`
- **AND** the run's journal holds exactly one record, a `halt` with phase `credential_admission`, class `privacy` and that code

### Requirement: Credential file placement
The credential file MUST be a private file of at most 512 bytes in a private directory (`credential_file_not_private`) and MUST lie outside the run directory and every slot workspace (`credential_inside_run_paths`).

Evidence: `src/pilot_capture.rs` `read_credential` · no test found

#### Scenario: Credential inside the run directory
- **WHEN** the admission file names a credential file located under the run directory
- **THEN** admission is refused with class `privacy` and code `credential_inside_run_paths`

### Requirement: The host never sees the credential
The host SHALL be configured with no provider credential and the bridge SHALL present only one fixed synthetic placeholder key; the capture session checks for that placeholder and substitutes the admitted credential on its own connection. A relayed request that carries an `authorization`, `proxy-authorization` or `cookie` header, or any key other than the placeholder, MUST be refused. Provider error bodies, error headers and error events MUST NOT be passed to the host, the journal or the capture, so a credential echoed by the provider cannot reach them.

Evidence: `src/pilot_capture/host.rs` `MODELS_YML`; `src/pilot_capture/wire.rs` `admit_request_headers`, `Transport`, `MessagesStream`; `src/pilot_capture.rs` `policy::BRIDGE_SYNTHETIC_KEY` · `tests/pilot_capture.rs::stage1_probe_end_to_end_and_clean_handoff`, `::stage1_upstream_errors_carrying_the_credential_never_reach_the_host`, `src/pilot_capture/wire.rs::tests::headers_are_refused_by_family`

#### Scenario: Provider echoes the key in an error
- **WHEN** the provider answers a generation with a non-success status whose body and headers contain the credential
- **THEN** the slot ends halted
- **AND** the credential text appears nowhere under the run directory, including the host's own root and the journal

### Requirement: Hash-chained private journal
Each run SHALL keep one private journal, `journal.jsonl`, in its run directory. Every record is one JSON line of at most 64 KiB carrying a sequence number, a kind, a display timestamp and the SHA-256 of the previous record, and is synced to disk before the step it describes continues. The first record of a new run is `admitted` and binds the mode, the scope, the run directory, the digest of the authority receipt (null in verification), and the contract, host and bridge digests. Records carry digests, counters, identities and status codes, not request or response content. When the journal is read back, any edit, truncation, replacement of the file or record count mismatch MUST be detected and refused.

Evidence: `src/pilot_capture.rs` `Journal::create`, `Journal::append`, `Journal::digest`, `Journal::reopen`, `CaptureSession::open` · `src/pilot_capture.rs::tests::journal_chains_records_and_detects_tampering`, `::journal_readback_validates_committed_chain`, `::journal_readback_binds_the_original_writer_inode`, `tests/pilot_capture.rs::probe_seal_refuses_changed_journal_and_stays_halted`, `::stage1_probe_end_to_end_and_clean_handoff`

#### Scenario: Journal edited before sealing
- **WHEN** a probe finishes and its journal file is then edited, replaced or truncated before the seal is taken
- **THEN** sealing fails with class `persistence`, the run is halted and finishing the run fails

### Requirement: Nothing is sent when the journal cannot record it
The permit, the reservation and the attempt identity SHALL be written to the journal before any provider byte is sent. When a journal append fails before transmission, the request MUST NOT be sent. When the `admitted` or `coding_handoff` record cannot be written, no session is returned. When an append fails after a host was launched, the run halts.

Evidence: `src/pilot_capture.rs` `Inner::on_fetch`, `Inner::record_or_halt`, `CaptureSession::open` · `tests/pilot_capture.rs::journal_failure_prevents_any_transmission`, `::authority_journal_admission_append_failure_returns_no_session`, `::authority_journal_handoff_append_failure_returns_no_session`

#### Scenario: Append fails before the first request
- **WHEN** the journal append that starts the paid phase fails
- **THEN** the provider receives no request and the slot ends halted or the run reports a `persistence` fault

### Requirement: Each slot runs in a fresh, network-denied host
For each slot the capture SHALL re-verify the host's digest, create a fresh private host root under the run's `hosts` directory, and start the host through `/usr/bin/sandbox-exec` with a profile that denies all network access, denies reading and writing the user's real home, the run directory and the pilot root, re-allows only the host's own root, the slot workspace and the host executable, and then denies the credential file again. The host is started in RPC mode with only the `read` and `edit` tools, with extensions, skills, rules, context files, titles, language servers and terminals turned off, the bridge as its only trusted extension, a fixed minimal environment whose home and temporary directories are inside the host root, and settings that disable retries, model fallback, compaction and cache warming. The launch is journaled as `host_launched` with digests of the arguments, sandbox profile, bridge and configuration files and the names of the environment variables. The profile is what was supplied to `sandbox-exec`; no stronger isolation is claimed.

Evidence: `src/pilot_capture/host.rs` `sandbox_policy`, `omp_args`, `host_env`, `CONFIG_YML`, `Host::launch`; `src/pilot_capture.rs` `Inner::run_admitted_slot` · `src/pilot_capture/host.rs::tests::sandbox_policy_denies_home_and_run_then_allows_host_root`, `tests/pilot_capture.rs::stage1_probe_end_to_end_and_clean_handoff`

#### Scenario: Host tries the network itself
- **WHEN** the host attempts its own network connections during a probe
- **THEN** the only requests the provider endpoint receives are the capture session's one count request and one generation request
- **AND** the host's own log shows its attempts failed

### Requirement: The bridge must report the frozen configuration before the prompt
The capture SHALL send the slot's single prompt only after the bridge has reported ready with the pinned provider and model, a 4,096-token output cap, the pinned thinking level and exactly the `read` and `edit` tools. A different report MUST halt the slot with `bridge_ready_not_frozen`, and a model request that arrives before the prompt MUST halt it with `fetch_before_prompt`. Frames between the session and the bridge travel on private inherited pipes, carry the session and host identities and a per-direction sequence number, and are limited to 1 MiB of payload; an unknown field or type, an out-of-order, duplicate or stale frame, an oversize frame or a truncated frame MUST be refused.

Evidence: `src/pilot_capture.rs` `Inner::on_bridge`; `src/pilot_capture/protocol.rs` `InboundState`, `OutboundState`, `MAX_CAPTURE_PAYLOAD_BYTES` · `tests/pilot_capture.rs::stage1_probe_end_to_end_and_clean_handoff` (ready precedes the prompt), `src/pilot_capture/protocol.rs::tests::out_of_order_duplicate_and_stale_frames_are_refused`, `::unknown_fields_types_and_payload_misuse_are_refused`, `::truncation_and_oversize_fail_closed`, `tests/pilot_capture/channel.rs::two_loaders_share_sequence_and_reject_truncated_or_replayed_input`; no test found for `bridge_ready_not_frozen` and `fetch_before_prompt`

#### Scenario: Ready before prompt
- **WHEN** a probe slot runs to completion
- **THEN** the journal shows `bridge_ready` before `prompt_sent`

### Requirement: Slots run in the frozen order, one at a time
A probe run SHALL admit exactly one slot, `probe`, whose prompt MUST be the fixed transport instruction. A coding run SHALL admit the eight slots only in the order `1B, 1A, 2B, 2A, 3A, 3B, 4A, 4B`. A slot offered out of order MUST be refused with `slot_out_of_order`, a slot offered while the previous coding slot has not been sealed with `previous_slot_unsealed`, and any slot offered after a halt with `session_halted`; these refusals launch no host.

Evidence: `src/pilot_capture.rs` `Inner::check_slot_admission`, `Inner::expected_slot`, `policy::SLOT_ORDER` · `tests/pilot_capture.rs::coding_slot_tool_followup_seal_and_order`, `::stage1_messages_failure_halts_without_any_second_request`

#### Scenario: Second slot before the first is checked
- **WHEN** slot `1B` has closed and slot `1A` is offered before `1B` is sealed
- **THEN** the offer is refused with `previous_slot_unsealed`

### Requirement: A slot's workspace must be the frozen seed
Before a host is launched the slot's workspace MUST be a canonical private directory that does not overlap the run directory, MUST contain exactly the five frozen source files, and each MUST match the digest the slot declares; with a launch manifest, the slot's workspace, prompt digest and source digests MUST equal the manifest's entry. A privacy failure here halts the run before any host, permit or HTTP request. Other mismatches are refused with `workspace_not_canonical`, `workspace_overlaps_run`, `slot_sources_not_frozen_set`, `slot_sources_changed`, `slot_workspace_not_seed`, `slot_manifest_mismatch` or `probe_instruction_mismatch`.

Evidence: `src/pilot_capture.rs` `Inner::check_slot_admission`, `Inner::run_admitted_slot` · `tests/pilot_capture.rs::privacy_prelaunch_refusal_consumes_no_fixture_http_or_permit` for the privacy halt; no test found for the other named codes

#### Scenario: Workspace file with a wider mode
- **WHEN** a coding slot is started and one workspace source file has mode 0640
- **THEN** the run halts with `private_artifact_not_private`, all counters stay zero and the file is unchanged
- **AND** the journal has one `halt` record and no `host_launched`, `reservation` or `http_begin` record

### Requirement: Only the frozen request shape is admitted
The capture SHALL validate the exact bytes of every model request the host serializes before anything is sent. It admits only `POST` to the provider's messages URL; a fixed list of headers with the pinned API version and an allowed, complete, duplicate-free beta list; a strict JSON object of at most 1 MiB with no duplicate keys, no unknown or missing top-level fields and at most 64 levels of nesting; the pinned model, output cap, thinking, effort and service settings; exactly the `read` then `edit` tools; text-only system blocks; short-lived cache markers only; and the slot's exact prompt in the first user message. A first request with earlier history is refused, and a follow-up is admitted only as a continuation of the previously settled generation with the same system text, tools, settings and beta value and results for exactly its tool calls. A refused request is not sent; its refusal is journaled as `request_refused` with the body's digest and the run halts.

Evidence: `src/pilot_capture/wire.rs` `validate_request`, `admit_request_headers`, `admit_beta`, `admit_settings`, `admit_tools`, `bind_initial_user`, `admit_followup` · `src/pilot_capture/wire.rs::tests::only_the_messages_route_is_admitted`, `::headers_are_refused_by_family`, `::beta_tokens_must_be_allowed_unique_and_complete`, `::body_must_be_bounded_strict_json_object`, `::json_depth_is_bounded_at_64_containers`, `::unknown_or_missing_fields_refuse`, `::settings_are_frozen`, `::tools_must_be_exactly_read_then_edit`, `::cache_markers_must_be_short_ephemeral`, `::the_initial_user_prompt_is_bound_to_its_slot`, `::history_on_a_first_request_refuses`, `::followup_refusals`

#### Scenario: Request body is the host's own bytes
- **WHEN** a probe generation is sent
- **THEN** the journal's `request_validated` record carries the SHA-256 of exactly the body the provider received

### Requirement: First request must match the frozen render
When a run was admitted with a launch manifest, the first request of each slot MUST match that slot's render commitments (system text, tools, settings, stable prefix, beta value, cache layout and initial user prompt digests); otherwise it is refused with `render_not_frozen` and the run halts.

Evidence: `src/pilot_capture.rs` `Inner::on_fetch`, `RenderCommitments` · `tests/pilot_capture.rs::full_pilot_pipeline_qualifies_without_provider` (ignored by default) for the matching path; no test found for the refusal

#### Scenario: Host renders a different system text
- **WHEN** a slot's first request has a system text digest that differs from the manifest's commitment
- **THEN** the request is not sent and the run halts with class `request_binding` and code `render_not_frozen`

### Requirement: One token count, then one unchanged generation request
For each permit the capture SHALL first send one token-count request built from the same byte slices as the validated request, without the output, streaming, service-tier, context-management and metadata controls, and then at most one generation request whose body is the host's serialized body unchanged. Both go directly to the provider over HTTPS with the admitted credential, without proxy, redirect, automatic retry or compression. A failed count MUST halt the run with class `counting`, send no generation request, release the reservation and leave the permit consumed.

Evidence: `src/pilot_capture.rs` `Inner::on_fetch`; `src/pilot_capture/wire.rs` `build_count_projection`, `Transport::count`, `Transport::messages` · `tests/pilot_capture.rs::stage1_probe_end_to_end_and_clean_handoff`, `::count_failure_halts_before_messages`, `src/pilot_capture/wire.rs::tests::the_count_projection_reuses_exact_slices`, `::count_responses_are_strict`

#### Scenario: Count request fails
- **WHEN** the provider answers the token count with a server error
- **THEN** the provider receives no generation request, the run is halted with class `counting`, the outstanding reservation is zero and one permit is recorded as used

### Requirement: Input cap before generation
A generation MUST NOT be sent when its token count is above 30,720 input tokens. In a coding slot this closes the slot as partial with reason `input_cap_refusal`, releases the reservation and does not halt the run; in the probe it halts the run with `probe_input_cap_refusal`.

Evidence: `src/pilot_capture.rs` `Inner::on_fetch`, `policy::INPUT_ADMISSION_THRESHOLD` · `tests/pilot_capture.rs::input_cap_refusal_closes_the_slot_without_messages`

#### Scenario: Coding request over the cap
- **WHEN** the count for a coding slot's request is 30,721 tokens
- **THEN** only the count request reaches the provider, the slot's disposition is partial with reason `input_cap_refusal`, the run is not halted and the outstanding reservation is zero

### Requirement: Full reservation before sending, reconciled once from observed usage
Before any provider byte of a generation is sent, the capture SHALL reserve the full worst-case cost of one generation (32,768 input tokens and 4,096 output tokens at the frozen budget rates) against both the slot's envelope and the run's envelope, using checked integer arithmetic. When a generation ends with complete usage, the reservation is replaced once by the cost of the observed tokens. A generation that was sent but did not end with complete, verified usage MUST keep its full reservation; a reservation is released only when no generation byte was sent.

Evidence: `src/pilot_capture.rs` `Inner::on_fetch`, `Inner::settle`, `Inner::release`, `budget_cost_micro`, `reservation_fits` · `src/pilot_capture.rs::tests::frozen_reservation_arithmetic`, `tests/pilot_capture.rs::stage1_probe_end_to_end_and_clean_handoff`, `::stage1_messages_failure_halts_without_any_second_request`, `::missing_final_output_counter_retains_the_reservation_and_halts`

#### Scenario: Generation fails after being sent
- **WHEN** the provider answers a generation request with a non-success status
- **THEN** the run halts and the outstanding amount equals one full reservation

#### Scenario: Generation settles
- **WHEN** a generation ends with complete usage
- **THEN** the journal shows `reservation` and `paid_phase_started` before `http_begin`, the outstanding amount returns to zero and the spent amount equals the observed tokens at the budget rates

### Requirement: Slot and run limits
A coding slot SHALL be limited to six permits, its own cost envelope and a 600-second wall clock; reaching one closes the slot as partial (`slot_permits_exhausted`, `slot_budget_exhausted`, `slot_wall_exhausted`) without halting the run. The probe is limited to one permit and a smaller envelope, and reaching a limit there halts the run. The whole run SHALL be limited to 49 permits, 49 count calls, 107 provider HTTP attempts, one run envelope and a 7,200-second paid phase that starts with the first reservation; reaching one halts the run (`pilot_permits_exhausted`, `pilot_count_calls_exhausted`, `pilot_http_attempts_exhausted`, `pilot_budget_exhausted`, `paid_wall_exhausted`, `pilot_bounds_exhausted`). Each generation has a 120-second deadline. A settled generation that reports more input or output tokens than the reserved bounds halts the run with `provider_limit_breach`.

Evidence: `src/pilot_capture.rs` `Inner::on_fetch`, `Inner::run_admitted_slot`, `Inner::settle`, `policy` limits · `src/pilot_capture.rs::tests::frozen_reservation_arithmetic` for the envelope arithmetic; no test found for the limit refusals

#### Scenario: Seventh request in a coding slot
- **WHEN** the host in a coding slot asks for a seventh generation
- **THEN** the request is not sent and the slot closes as partial with reason `slot_permits_exhausted`

### Requirement: No retries and one generation at a time
The capture SHALL allow one model request per host invocation and one generation in flight. A failed generation MUST NOT be sent again, whether the capture or the host's own recovery asks for it; a second request within one invocation halts the run with `retry_within_invocation`, and host signals of automatic retry, model fallback or compaction halt the run.

Evidence: `src/pilot_capture.rs` `Inner::on_fetch`, `Inner::on_host_event`, `halt_class`; `src/pilot_capture/host.rs` `parse_rpc_line` · `tests/pilot_capture.rs::stage1_messages_failure_halts_without_any_second_request`, `::stage1_upstream_errors_carrying_the_credential_never_reach_the_host`, `src/pilot_capture/host.rs::tests::rpc_lines_are_summarized_without_content`

#### Scenario: Provider overloaded
- **WHEN** a generation request is answered with status 529
- **THEN** the provider has received exactly one count and one generation request, the run is halted with class `transport` and a further slot is refused with `session_halted`

### Requirement: Response events are judged before they reach the host
The capture SHALL judge each complete server-sent event of a generation before releasing any byte of it to the host. An error event MUST be withheld, including when it shares a chunk with a valid event or is split across chunks; malformed, unknown or out-of-order events, anything but whitespace after the stop event, more than 1 MiB of stream, a truncated stream or a read failure MUST end the generation as a failure and never as a clean end of stream. The reported model MUST be the pinned model and a reported service tier MUST be `standard`.

Evidence: `src/pilot_capture/wire.rs` `MessagesStream::next_event`, `SseJudge`; `src/pilot_capture.rs` `Inner::settle` · `src/pilot_capture/wire.rs::tests::a_complete_stream_is_released_unchanged_and_observed`, `::an_error_event_is_withheld_even_when_coalesced_with_a_valid_event`, `::malformed_unknown_and_out_of_order_events_refuse`, `::only_whitespace_may_follow_message_stop`, `::sse_bytes_are_bounded`, `::stream_failures_are_sticky_and_never_clean`, `tests/pilot_capture.rs::stage1_upstream_errors_carrying_the_credential_never_reach_the_host`

#### Scenario: Error event inside a stream
- **WHEN** a generation's stream contains an error event after a valid event
- **THEN** the run halts with class `transport` and code `upstream_error_event`, the host's prompt does not complete, no second request is made and the error text appears nowhere under the run directory

### Requirement: Usage is observed, never inferred
The capture SHALL read uncached input, cache-creation input, cache-read input and output token counters from the provider's stream as the exact integer text it sent, with the final usage update replacing earlier values, and SHALL record reasoning tokens only when reported. A counter that is absent stays unknown and is never treated as zero. A generation without a terminal event, a message identity or complete usage MUST halt the run (`stream_not_terminal`, `message_id_missing`, `usage_incomplete`).

Evidence: `src/pilot_capture/wire.rs` `WireUsage`, `Observation`; `src/pilot_capture.rs` `UsageRecord`, `Inner::settle` · `src/pilot_capture/wire.rs::tests::usage_counters_are_parsed_from_raw_lexemes`, `::the_final_delta_replaces_earlier_evidence_completely`, `::reasoning_is_an_optional_subset_of_output`, `tests/pilot_capture.rs::missing_final_output_counter_retains_the_reservation_and_halts`

#### Scenario: Final usage lacks output tokens
- **WHEN** a generation's final usage update has no output-token counter
- **THEN** the run halts with class `usage` and code `usage_incomplete`, the generation's usage is marked incomplete with an unknown output count, nothing is added to spent and the full reservation stays outstanding

### Requirement: Tool calls are admitted one by one
Before any host tool call runs, the bridge SHALL ask the capture session, which admits only `read` on the five frozen files and `edit` on `src/lib.rs` inside the slot workspace; the probe admits no tool call. A call MUST be refused when the tool is not `read` or `edit` (`tool_not_allowed`), when its arguments are not an object or carry a key outside the allowed set, when the path is outside the admitted set (`path_not_admitted`), not normalized, home-relative, a URI or device, a symlink (`path_symlink`) or not a regular file, or when a read's line selector is unsafe. A refused call is blocked, journaled as `tool_check` with its refusal code, and reported in the slot capture; it does not halt the run. A tool that reports success without having been admitted, or an outcome that contradicts the decision, halts the run.

Evidence: `src/pilot_capture/host.rs` `admit_tool`, `admit_path`, `verify_admitted_file`, `ToolPolicy::pilot`; `src/pilot_capture.rs` `Inner::on_bridge` · `src/pilot_capture/host.rs::tests::admits_only_the_frozen_read_and_edit_sets`, `::selectors_and_shadows_follow_the_guard`, `::symlinks_and_non_files_are_refused`, `tests/pilot_capture.rs::forbidden_edit_is_blocked_and_recorded_without_effect`, `::coding_slot_tool_followup_seal_and_order`

#### Scenario: Edit of a protected file
- **WHEN** the model asks to edit `Cargo.toml` in a coding slot
- **THEN** the call is recorded as not admitted with refusal `path_not_admitted` and outcome `blocked`, the workspace files are unchanged and the run is not halted

#### Scenario: Admitted read with a follow-up
- **WHEN** the model reads `src/lib.rs` and the host sends a follow-up request with the result
- **THEN** the follow-up uses a fresh permit and the slot records two generations and one admitted tool call with outcome `ok`

### Requirement: Checks after the host stops
After each slot the capture SHALL close the bridge, wait for the host to exit, and examine what happened. It MUST halt the run when the host did not exit normally or its process group is not gone (`host_cleanup_unresolved`); when the host asked for a model request or a tool call after its turn ended; when the workspace gained or lost a file (`workspace_effect_out_of_scope`) or a file outside the edit set changed (`protected_file_changed`); when the host's own session file names a response the capture did not observe (`native_unobserved_generation`), cannot be fully parsed, or reports usage outside its transcript; or when a generation was sent and no host session file exists (`native_session_missing`). When the run directory or workspace is no longer private after the host stops, the run halts and the capture MUST NOT read the host session or publish a candidate inventory.

Evidence: `src/pilot_capture.rs` `Inner::run_admitted_slot`; `src/pilot_capture/host.rs` `read_native_session`, `Host::finish` · `tests/pilot_capture.rs::stage1_probe_end_to_end_and_clean_handoff` (normal exit, one-to-one join), `::privacy_send_gates_preserve_observed_http_and_refuse_the_next_send`, `src/pilot_capture/host.rs::tests::native_session_identity_is_read_back`, `::privacy_native_session_readback_requires_private_regular_files`; no test found for `host_cleanup_unresolved`, `workspace_effect_out_of_scope`, `protected_file_changed` and `native_unobserved_generation`

#### Scenario: Clean probe
- **WHEN** a probe slot completes
- **THEN** its capture shows the host exited normally without being forced and with its process group gone
- **AND** the provider's message identity is joined to exactly one entry of the host's session file, with no unmatched entries

#### Scenario: Workspace loses privacy during a slot
- **WHEN** a workspace file's mode is widened while a generation is in progress
- **THEN** the run halts with `private_artifact_not_private`, the slot capture has no host-session evidence and an empty candidate inventory, and no further request is sent

### Requirement: What a slot capture and the journal contain
A slot capture SHALL contain, for each generation, the request body digest, count projection digest, attempt numbers, HTTP statuses, sanitized request and message identities, returned model, service tier, stop reason, usage counters, tool names used, cost at the budget rates and outcome; for each tool call its identifier, name, decision, refusal code, outcome and the digest and size of its result; the candidate inventory as relative paths with SHA-256 digests; the digest and size of the host's session file and its joins to provider message identities; the host's exit status with the digest and size of its standard error; and the slot's disposition (completed, partial with a reason, or halted with class and code). Neither the slot capture nor the journal SHALL contain prompt text, request or response bodies, tool arguments or results, file contents or the credential. The host's session file, its logs and the edited workspace stay in the private run directory, pilot root and workspace.

Evidence: `src/pilot_capture.rs` `SlotCapture`, `GenerationRecord`, `ToolRecord`, `NativeEvidence`, `HostExitRecord`, `Disposition` · `tests/pilot_capture.rs::stage1_probe_end_to_end_and_clean_handoff`, `::coding_slot_tool_followup_seal_and_order`, `::stage1_upstream_errors_carrying_the_credential_never_reach_the_host`, `src/pilot_capture/wire.rs::tests::request_ids_are_sanitized`

#### Scenario: Reading a finished run's journal
- **WHEN** an operator reads `journal.jsonl` of a finished run
- **THEN** each request appears as digests, lengths, counters and identities
- **AND** no record contains the prompt, the model's reply or the credential

### Requirement: A halt is permanent and is itself recorded
The first fault that halts a run SHALL be written to the journal as one `halt` record with its class and code; later faults do not replace it, and no later evidence resumes the run. After a halt no slot is admitted and no probe can be sealed (`session_halted`, `probe_session_halted`). Finishing a run SHALL append a `finished` record with the counters, the halt if any, and the state of every planned slot, and return a receipt with the journal's digest and record count. If the `halt` record itself could not be written, finishing MUST fail rather than report a clean close.

Evidence: `src/pilot_capture.rs` `Inner::enter_halt`, `Inner::finish`, `CaptureReceipt` · `tests/pilot_capture.rs::stage1_messages_failure_halts_without_any_second_request`, `::probe_seal_refuses_changed_journal_and_stays_halted`, `src/pilot_capture.rs::tests::restore_halt_append_failure_cannot_be_hidden_by_a_later_successful_finish`, `src/bin/foundry_pilot_capture.rs::restore_tests::probe_restore_failure_finishes_halted_without_http`, `docs/validation.md` "Pilot workspace restoration and halt persistence — 2026-11-11"

#### Scenario: Slot offered after a halt
- **WHEN** a run has halted and another slot is offered
- **THEN** the offer is refused with `session_halted` and the provider receives no further request

### Requirement: Only a clean probe is sealed
A probe SHALL be sealed only when it completed with exactly one settled generation that used no tools, has complete usage and the pinned model, is joined exactly once to the host's session file, the host exited normally with its process group gone, and nothing is outstanding. Otherwise sealing is refused with `probe_not_successful` and the run halts. The seal is written as the journal's last record, `probe_sealed`, and carries the journal digest and record count, the counters, the paid-phase start and deadline, the boot identity, the run directory and the probe's message identity. `foundry-pilot-capture probe` SHALL write the seal to `probe-seal.json` in the run directory as a private file and report success only when both that write and the run's finish succeeded.

Evidence: `src/pilot_capture.rs` `Inner::seal_probe`, `ProbeSeal`; `src/bin/foundry_pilot_capture.rs` `probe_session`, `probe_publication_result` · `tests/pilot_capture.rs::stage1_probe_end_to_end_and_clean_handoff`, `::probe_seal_refuses_changed_journal_and_stays_halted`, `src/bin/foundry_pilot_capture.rs::restore_tests::privacy_cli_probe_publication_does_not_hide_real_finish_failure`, `::coding_restore_failure_after_fixture_probe_retains_all_rows_and_fails_cli`; no test found for `probe_not_successful`

#### Scenario: Sealed probe
- **WHEN** a probe is sealed and the run is finished
- **THEN** finishing appends nothing, and the receipt's journal digest and record count equal the seal's

#### Scenario: Seal file cannot be written
- **WHEN** `probe` seals successfully but `probe-seal.json` already exists
- **THEN** the helper exits with status 2 and code `private_output_create_failed`, and the existing file and the sealed journal are unchanged

### Requirement: Coding continues the sealed probe's run under its own authorization
`foundry-pilot-capture coding` SHALL continue the run of a sealed probe: same run directory and journal, with the probe's counters, spend, identity sequences and original paid-phase deadline carried over, and a `coding_handoff` record appended that binds the coding authority receipt's digest and the run directory. It requires a separate coding authority receipt, claimed after the sealed journal has been verified. The handoff MUST be refused when the journal's digest or record count differs from the seal (`journal_digest_mismatch`, `journal_record_count_mismatch`); when any sealed field is not what the journal's own records state, the journal has a halt, or a live probe's admission record lacks its authority digest and run directory (`probe_seal_not_journaled`); when the declared or authorized run directory is not the sealed one (`probe_run_dir_mismatch`); and when the seal's mode differs from the admission's (`probe_handoff_mode_mismatch`). A refused handoff leaves the sealed journal's bytes unchanged.

Evidence: `src/pilot_capture.rs` `CaptureSession::open_after_probe`, `verify_seal_against_journal`, `check_handoff_run_dir`, `Journal::reopen` · `tests/pilot_capture.rs::stage1_probe_end_to_end_and_clean_handoff`, `::authority_probe_admission_is_chained_before_a_session_is_returned`, `::authority_handoff_path_mismatch_preserves_sealed_bytes_and_requests`, `::authority_live_shaped_handoff_is_chained_to_exact_coding_authority`, `::coding_credential_refusal_preserves_the_seal_and_prevents_continuation`, `src/pilot_capture.rs::tests::live_probe_seal_requires_chained_authority_and_run_binding`

#### Scenario: Clean handoff
- **WHEN** coding is opened after a sealed probe
- **THEN** its counters equal the seal's, the journal begins with the sealed bytes and gains exactly one `coding_handoff` record

#### Scenario: Seal with an extended deadline
- **WHEN** the presented seal's paid-phase deadline is later than the one the journal recorded
- **THEN** the handoff is refused with `probe_seal_not_journaled`

### Requirement: Handoff refusals for time, reboot and identity
A handoff MUST also be refused when the seal's kind, contract, host or bridge digest is not current or it has an outstanding reservation (`probe_seal_invalid`), when the machine has rebooted since the probe (`probe_seal_boot_changed`), when the clock is earlier than the probe's start (`probe_seal_clock_mismatch`), when the paid phase has expired (`paid_wall_exhausted`), and when the probe seal cited as compatibility evidence is not this probe (`compatibility_evidence_not_this_probe`).

Evidence: `src/pilot_capture.rs` `CaptureSession::open_after_probe`, `boot_identity`, `continuous_nanos` · `src/pilot_capture.rs::tests::continuous_clock_and_boot_identity_are_available` for the clock and boot identity; no test found for the refusals

#### Scenario: Paid phase expired
- **WHEN** `coding` is run after the sealed probe's paid-phase deadline has passed
- **THEN** it is refused with class `deadline` and code `paid_wall_exhausted`

### Requirement: Candidates are checked outside the model's reach
After each coding slot that did not halt the run, the capture SHALL copy the stopped candidate's source files and the pinned oracle into a fresh private checker root under the pilot root's `checks` directory and run a fixed four-step recipe there (two library compiles, the oracle compile and the oracle run) with the pinned compiler. Each step runs through `sandbox-exec` with a profile that denies network access and the user's real home and allows reading and writing only the checker root, with a fixed minimal environment that holds no credential, and all four steps share a 60-second limit. The recipe stops at the first failing step. Each step's complete standard error is kept as a private file of at most 1 MiB and its standard output is hashed; output that is too large, a read error, or a child still holding the pipe at the deadline MUST be reported as a capture failure, not as a failing check, and the step's process group is cleaned up. The check receipt is written as a private file beside the checker root.

Evidence: `src/pilot_capture/apparatus.rs` `run_independent_check`, `run_check_step`, `check_policy`, `check_environment`, `retain_check_stderr`, `finish_candidate_check` · `src/pilot_capture/apparatus.rs::tests::checker_policy_denies_network_and_home_but_allows_its_root`, `::checker_real_step_preserves_complete_stderr_and_ordinary_nonzero`, `::checker_real_step_overflow_is_not_a_nonzero_result_and_cleans_owned_group`, `::checker_real_step_deadline_covers_descendant_held_pipe_after_leader_exit`, `::checker_stderr_retention_is_private_exact_and_exclusive`, `::privacy_actual_checker_steps_create_private_rlib_and_executable`, `tests/pilot_capture.rs::oracle_actual_producer_binds_completion_binary_and_owned_sources` (ignored by default), `docs/validation.md` "Pilot checker provenance and retained diagnostics — 2026-11-11"

#### Scenario: Candidate that does not compile
- **WHEN** a coding slot's candidate fails its first compile step
- **THEN** the receipt holds that one step with its non-zero exit and its retained standard error, and no later step ran

### Requirement: A slot is sealed only from a verified check receipt
The capture session SHALL seal a coding slot as pass or fail only from an independently produced check receipt; it never runs the checker itself and never accepts the model's own judgment. The receipt MUST name the awaiting slot and exactly its candidate inventory, the pinned oracle and compiler, a canonical private checker root that does not overlap the run directory or any workspace, the exact environment and sandbox profile, and steps that follow the fixed recipe with bound output digests, retained standard error and artifacts. A slot passes only when all four steps exited zero and the oracle run used the checker binary its compile step produced and printed the pinned completion output; it fails only when the recipe stopped at a step that did not exit zero. Anything else is a provenance fault: the refusal is journaled as `check_refused` with the receipt's digest, the run halts, and no pass or fail is recorded. A receipt that stops early although every present step succeeded is refused with `check_steps_truncated`, and one whose arguments differ from the recipe with `check_recipe_mismatch`.

Evidence: `src/pilot_capture.rs` `Inner::seal_slot`, `validate_check_stderr`, `IndependentCheckReceipt`, `CHECK_RECEIPT_KIND` · `tests/pilot_capture.rs::coding_slot_tool_followup_seal_and_order`, `::forbidden_edit_is_blocked_and_recorded_without_effect`, `::truncated_all_success_check_receipt_is_a_provenance_fault`, `::oracle_zero_exit_without_exact_completion_is_a_terminal_provenance_fault`, `::oracle_successful_steps_require_the_exact_named_artifact`, `::oracle_executed_checker_must_match_the_compiled_checker`, `::oracle_bound_success_and_observed_nonzero_keep_distinct_outcomes`, `::checker_stderr_tampering_is_terminal_before_another_fixture_request`, `src/pilot_capture.rs::tests::checker_receipt_metadata_requires_exact_environment_profile_and_executable_observations`, `::checker_receipt_schema_does_not_default_new_required_provenance`, `::privacy_checker_owned_artifact_modes_cannot_seal_as_pass_or_ordinary_fail`, `docs/validation.md` "Pilot checker completion and artifact binding — 2026-11-11"

#### Scenario: Receipt stops at a failing step
- **WHEN** a receipt holds one step that exited 1
- **THEN** the slot is sealed with outcome `fail` and the run continues

#### Scenario: Receipt shortened without a failure
- **WHEN** a receipt holds two successful steps and nothing else
- **THEN** sealing is refused with class `checker_provenance` and code `check_steps_truncated`, the run halts and the remaining slots stay `not_started`

### Requirement: The coding report keeps every planned slot and states its own limits
`foundry-pilot-capture coding` SHALL write `coding-report.json` to the run directory as a private file and print its path. The report SHALL hold one row for each of the eight planned slots, including slots that never started, with the slot's state, disposition, check outcome or check refusal, generation and tool-call counts, summed token counters where usage was complete, cost at the budget rates and host wall time; one row per pair with each arm's pass or fail and their difference only when both arms were checked; per-arm counts of checked and passed slots with median and range of wall time and tokens; the run's receipt; and a fixed statement that the report is descriptive only and makes no significance, interval, noninferiority, causal savings, generalization, acceptance, default-promotion or invoiced-cost claim. Once the run halts, no further slot is started. The helper exits 0 when the run did not halt, 1 when the report was written for a halted run, and 2 when the report could not be written.

Evidence: `src/pilot_capture/apparatus.rs` `run_coding`, `slot_row`, `summarize`, `PilotReport`; `src/bin/foundry_pilot_capture.rs` `coding_session`, `publish_coding_report` · `src/bin/foundry_pilot_capture.rs::restore_tests::coding_restore_failure_after_fixture_probe_retains_all_rows_and_fails_cli`, `::privacy_cli_report_publication_requires_a_real_write_and_preserves_finished_history`, `src/pilot_capture/apparatus.rs::tests::slot_ids_map_to_pairs_and_arms`, `::spreads_report_medians_and_ranges`, `::oracle_checker_chain_error_halts_before_any_later_slot`

#### Scenario: Run halts before the first coding slot
- **WHEN** `coding` halts while restoring the first workspace
- **THEN** the helper exits with status 1 and `coding-report.json` lists all eight slots as `not_started`, marks every pair as not valid and reports zero checked slots per arm
- **AND** the journal still begins with the sealed probe's bytes and no HTTP request was added

### Requirement: Evidence scope
What a run produces SHALL be treated as a private description of that run and nothing more. Usage figures are the capture's own observation of the provider's stream, costs are computed at frozen budget rates, and neither the receipt nor the report is an invoice or a statement that a live run is authorized or ready. Results obtained in verification mode against a fixture MUST NOT be presented as provider results or as compatibility evidence for a live run, and no command in this capability trains a model or grants any right over the task data.

Evidence: `src/pilot_capture.rs` `CaptureReceipt`, `UsageRecord`, `validate_live` (live compatibility evidence must be a live-mode probe seal); `src/pilot_capture/apparatus.rs` `summarize` (`claim_ceiling`) · `docs/validation.md` "Paid transport probe and bounded coding pilot — 2026-11-06", "Private full pipeline and preview archival — 2026-11-13"

#### Scenario: Reading the report's claim ceiling
- **WHEN** an operator opens a `coding-report.json`
- **THEN** its `claim_ceiling` field states that the report is descriptive only and lists the claims it does not make

### Requirement: Startup observation never admits a generation
The library SHALL offer a startup observation that launches a separately pinned diagnostic build of the host under a profile that kills the host on any network use, journals each network attempt the host makes while starting as refused, and journals each startup component the host reports as retired. It constructs no provider transport, permit or counter. Even when every expected report arrives it MUST end with a `halt` record of code `startup_inventory_unqualified` that names the digest of the journal prefix it observed, and its result is a refusal receipt, never a seal. It allows at most 20 attempts and 30 seconds; a report out of order, a failed journal append or an unclean host shutdown is an error. The helper has no command for it.

Evidence: `src/pilot_capture/startup.rs` `CaptureSession::observe_startup`, `ObservedOwners`, `record_inventory_hold`, `check_startup_shutdown`; `src/pilot_capture/host.rs` `STARTUP_OBSERVATION_POLICY_SUFFIX` · `tests/pilot_capture.rs::source_startup_refusal_is_durable_and_incomplete_inventory_never_admits` and `::source_startup_signal_listener_fails_closed` (both ignored by default; need the diagnostic host), `src/pilot_capture/startup.rs::tests::startup_owner_order_rejects_duplicates_and_attempts_after_settlement`, `::startup_shutdown_requires_both_clean_stream_ends`, `::inventory_hold_refuses_uncertain_journal_prefixes`, `src/pilot_capture/host.rs::tests::startup_observation_policy_suffix_is_fatal_network_denial_with_syslog_carve_out`, `docs/validation.md` "Durable startup observation prefix — 2026-11-19"

#### Scenario: Complete observation
- **WHEN** a startup observation receives every expected report
- **THEN** its journal ends with a `halt` record of code `startup_inventory_unqualified` followed by the host's exit record
- **AND** the journal contains no ready, prompt, permit or provider-attempt record
