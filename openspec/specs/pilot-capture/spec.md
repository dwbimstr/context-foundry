# pilot-capture Specification

## Purpose
Pilot capture is an optional apparatus for running a small, bounded coding experiment on one pinned coding host (OMP) and recording what that host actually sent to its model provider. A Rust capture session owns the credential, the provider connection, the spending ledger, the evidence journal and the host's lifetime; the host itself runs without network access and never holds a real credential. The apparatus records digests, counters and identities, keeps prompts, source and transcripts in owner-only files, and limits what may be claimed from a run to a description of that run.

Terms used below. The *helper* is the `foundry-pilot-capture` binary. The *host* is the pinned OMP executable, identified by its SHA-256 (`policy::OMP_SHA256`). The *bridge* is a small extension the capture loads into the host; it relays each model request to the capture session over private pipes. A *slot* is one fresh host process given one prompt. The *probe* is a single slot that only tests the transport; the *coding* scope is eight slots in a fixed order, two *arms* (A and B) for each of four *pairs*. Arm B's prompt carries a *view* (a frozen Foundry `context` answer); arm A's prompt is the pinned arm-A prompt. The *pilot root* is the private directory that holds seed, workspaces, stores, views, manifests, runs and checks. The *run directory* is the private directory one capture run claims. The *journal* is the run's append-only evidence log, `journal.jsonl`. A *permit* is the right to send one generation (one model request). A *reservation* is the worst-case cost set aside for a permit before anything is sent. A *halt* is a permanent stop of a run. A *seal* is the record that closes a probe or a checked coding slot. *Live* mode talks to the real provider with owner evidence; *verification* mode is a library-only mode that talks to a test fixture on the loopback address with a synthetic credential, and is how the tests named below drive the same session code.

History and rationale: [003 agent retrieval context](../../../specs/003-agent-retrieval-context/spec.md), its frozen [bounded pilot v1 contract](../../../specs/003-agent-retrieval-context/contracts/bounded-pilot-v1.md) and the draft [bounded pilot v2 contract](../../../specs/003-agent-retrieval-context/contracts/bounded-pilot-v2.md).

## Requirements

### Requirement: Opt-in build and a separate helper
Pilot capture SHALL be compiled only when the `pilot-capture` Cargo feature is enabled on a unix platform, and SHALL be reached only through the separate `foundry-pilot-capture` helper. The default build and the `foundry` binary MUST NOT contain it.

Evidence: Cargo.toml feature `pilot-capture`, `[[bin]] foundry-pilot-capture`; src/lib.rs `pilot_capture` · docs/validation.md "Live-capture implementation and no-provider qualification — 2026-11-05"

#### Scenario: Default build
- **WHEN** the crate is built without `--features pilot-capture`
- **THEN** no `foundry-pilot-capture` binary is produced
- **AND** `foundry` offers no pilot capture command

### Requirement: Six helper commands
The helper SHALL accept exactly `preflight`, `render`, `materialize`, `manifests`, `probe` and `coding`. A missing or unknown command, or a missing required flag, MUST print a usage text on standard error and exit with status 2 before reading any input.

Evidence: src/bin/foundry_pilot_capture.rs `main`, `usage` · tests/pilot_capture.rs::authority_manifests_cli_requires_explicit_run_dir_before_inputs

#### Scenario: Missing required flag
- **WHEN** `foundry-pilot-capture manifests --pilot-root DIR --inputs FILE` is run without `--run-dir`
- **THEN** the helper exits with status 2, standard error starts with `usage:` and standard output is empty
- **AND** neither the pilot root nor the inputs file is created or read

### Requirement: A refusal is one fixed JSON object
A refused helper operation MUST print one JSON object `{"refused": true, "class": …, "code": …}` on standard error and exit with status 2. The class and code are fixed names; the object never carries upstream bodies, headers, credentials or prompt text.

Evidence: src/bin/foundry_pilot_capture.rs `refuse`; src/pilot_capture.rs `CaptureFault` · src/bin/foundry_pilot_capture.rs (restore_tests)::probe_restore_failure_finishes_halted_without_http

#### Scenario: Refused probe
- **WHEN** `foundry-pilot-capture probe` cannot restore the probe workspace from the seed
- **THEN** the helper exits with status 2 and the refusal names its class and code

### Requirement: Preflight reads no credential and uses no network
`preflight` SHALL print one JSON object with the host's SHA-256 and whether it matches the pin, whether `/usr/bin/sandbox-exec` exists, the bridge and helper digests, whether the boot identity and continuous clock are available and, with `--contract`, whether the contract matches its pin. It MUST NOT read a credential or use the network, and exits 0 only when the host pin matches and `sandbox-exec` exists.

Evidence: src/bin/foundry_pilot_capture.rs `preflight` · no test found

#### Scenario: Host does not match the pin
- **WHEN** `foundry-pilot-capture preflight --omp PATH` names an executable whose SHA-256 differs from the pinned host
- **THEN** the report has `omp_pin_ok: false`, `network_used: false` and `credential_read: false`
- **AND** the helper exits with status 1

### Requirement: New private files and directories have exact modes
Every directory the capture creates SHALL be mode 0700 and every file mode 0600, owned by the current user, created exclusively and synced, without changing the caller's file-creation mask. A new private file MUST NOT replace or normalize an existing entry.

Evidence: src/pilot_capture.rs `create_private_dir` · src/pilot_capture.rs (tests)::privacy_new_artifacts_establish_exact_modes_without_changing_parent_mask, ::privacy_new_artifact_collisions_do_not_replace_or_normalize_existing_entries

#### Scenario: Pilot root after materializing
- **WHEN** `materialize` completes
- **THEN** every file under the pilot root is mode 0600 and every directory 0700

### Requirement: Private inputs are refused, never repaired
Every private document or directory the capture reads MUST already be a real file or directory with the exact private mode and owner. A symlink, special file, wider mode or other owner MUST be refused with `private_artifact_not_private`, leaving the entry unchanged.

Evidence: src/pilot_capture.rs `require_private_metadata` · src/pilot_capture.rs (tests)::privacy_private_open_rejects_special_types_modes_and_preserves_opened_identity

#### Scenario: A symlinked ratecard
- **WHEN** the admission file names a ratecard that is a symbolic link
- **THEN** admission is refused with `private_artifact_not_private` and the link is unchanged

### Requirement: Named admission documents are checked before any claim
The admission file and the documents it names (inputs, authority receipt, launch manifest, ratecard, views and probe seal) MUST pass the private-input check before the run directory or authority is claimed.

Evidence: src/pilot_capture.rs `read_private_evidence` · tests/pilot_capture.rs::privacy_named_admission_documents_refuse_before_claim_without_normalizing_inputs

#### Scenario: Group-readable authority receipt
- **GIVEN** an authority receipt whose mode is 0640
- **WHEN** `foundry-pilot-capture probe --admission FILE` names it
- **THEN** the probe is refused with class `privacy` and code `private_artifact_not_private`
- **AND** the receipt keeps its bytes and its mode, no run directory is created and the authority is not claimed

### Requirement: Helper output files never replace an existing entry
The helper SHALL write its own outputs, such as `probe-seal.json` and `coding-report.json`, as new private files. When an entry of that name already exists the write MUST be refused with `private_output_create_failed` and the entry left unchanged.

Evidence: src/bin/foundry_pilot_capture.rs `write_private` · src/bin/foundry_pilot_capture.rs (restore_tests)::privacy_cli_writer_is_exact_and_reports_encoding_creation_and_parent_failures

#### Scenario: Output name already taken
- **WHEN** the helper must write `coding-report.json` and an entry of that name already exists
- **THEN** the write is refused with `private_output_create_failed` and the existing entry is unchanged

### Requirement: Bounded inspection of private trees
One inspection of private directories SHALL examine at most 16,384 entries, 64 levels and 8 MiB of path bytes across its roots, and MUST stop at any set deadline. Exceeding a bound MUST be refused with `private_tree_limit`, never reported as success.

Evidence: src/pilot_capture.rs `PrivateTreeBudget` · src/pilot_capture.rs (tests)::privacy_tree_budget_is_shared_and_counts_os_path_bytes_without_lossy_utf8, ::privacy_tree_depth_deadline_and_missing_entry_refuse_incomplete_success

#### Scenario: Tree deeper than the bound
- **WHEN** a helper command opens a pilot root that contains a directory chain more than 64 levels deep
- **THEN** the command is refused with class `privacy` and code `private_tree_limit`

### Requirement: Two declared executable exceptions only
In private trees only the compiled checker at `out/check` under a checker root and the host's native module at its fixed path under `hosts/<host>` SHALL be allowed mode 0700. Any other executable, or either file elsewhere, MUST be refused.

Evidence: src/pilot_capture.rs `verify_private_run_root` · src/pilot_capture.rs (tests)::privacy_tree_executable_exception_is_only_the_declared_checker_path, ::privacy_host_native_run_exception_requires_exact_path_mode_and_real_file

#### Scenario: Executable file in a workspace
- **WHEN** a slot is started and a file in its workspace has mode 0700
- **THEN** the slot is refused with `private_artifact_not_private` and no host is launched

### Requirement: The native-module exception applies only inside its run
The pilot root SHALL apply the host native-module exception only at the exact versioned path under `runs/<run>/hosts/<host>`, and the checker exception only to checker children.

Evidence: src/pilot_capture/apparatus.rs `PilotRoot::open` · src/pilot_capture/apparatus.rs (tests)::privacy_pilot_root_native_exception_is_limited_to_exact_run_host_locations, ::privacy_pilot_root_applies_the_executable_exception_only_to_checker_children

#### Scenario: Native module under a store
- **WHEN** an executable native module appears under `stores/<pair>/hosts/<host>` or with another host version
- **THEN** the pilot root check refuses it with `private_artifact_not_private`

### Requirement: Pinned inputs are rehashed before use
`materialize`, `manifests`, `probe` and `coding` SHALL read an inputs file naming the operator's evidence roots and executables and SHALL verify the SHA-256 of every pinned input (release, semantic profile, worker, model, tokenizer, host, compiler, task, prompts, oracle, allocation, seed) before use, refusing a missing or changed one in class `pins`.

Evidence: src/pilot_capture/apparatus.rs `EvidenceInputs::verify` · docs/validation.md "Pilot apparatus and frozen launch inputs — 2026-11-06"

#### Scenario: Changed seed file
- **WHEN** `foundry-pilot-capture materialize` is run and one seed file no longer matches its pinned digest
- **THEN** the command is refused with class `pins` (`pinned_input_changed`) and no pilot root is claimed

### Requirement: Materialize claims a fresh pilot root and freezes four views
`materialize --pilot-root DIR --inputs FILE` SHALL claim a new pilot root, create its private layout and install the five-file seed. Per pair it SHALL build a fresh workspace, store and view with the pinned release (`index`, `semantic prepare`, `context` with the pinned query and 2,048 tokens).

Evidence: src/pilot_capture/apparatus.rs `materialize_views` · docs/validation.md "Private full pipeline and preview archival — 2026-11-13"

#### Scenario: Views materialized
- **WHEN** `materialize` completes
- **THEN** standard output lists four views by SHA-256, byte size, delivered token count and header line, not by content

### Requirement: Materialize refuses an unready or slow view
Materialize MUST refuse when a pair's store exists, the index or semantic preparation is incomplete or not ready, the view is empty, over its allowance or not `semantic:ready`, the workspace changed during preparation, or a pair takes over 180 seconds or all pairs over 900.

Evidence: src/pilot_capture/apparatus.rs `materialize_views` · src/pilot_capture/apparatus.rs (tests)::privacy_real_semantic_outputs_from_the_bounded_launcher; the refusals have no test found

#### Scenario: Store already present
- **WHEN** `materialize` finds an existing store for one pair
- **THEN** the command is refused and no view is reported for that pair

### Requirement: The whole apparatus is qualified without a provider
The pipeline from pinned inputs through views, manifests, the sealed probe, the handoff, all eight coding slots, the contained checker and the report SHALL run end to end with the real host and sandbox against the owned fixture, with only the model scripted.

Evidence: src/pilot_capture/apparatus.rs `run_coding` · tests/pilot_capture.rs::full_pilot_pipeline_qualifies_without_provider (ignored by default; needs the private evidence roots)

#### Scenario: Operator runs the qualification
- **WHEN** the ignored qualification test is run with the operator's evidence inputs
- **THEN** every stage completes and no provider request is made

### Requirement: Workspaces are restored from the seed before every slot
Before the probe and each coding slot the capture SHALL rebuild the slot's workspace from the seed, first archiving the previous one unchanged under `archive`. A non-private old workspace MUST be refused before anything is moved, and a restore failure halts the run before any host starts.

Evidence: src/pilot_capture/apparatus.rs `restore_workspace` · src/pilot_capture/apparatus.rs (tests)::privacy_restore_refuses_old_workspace_before_archive_or_seed_replacement

#### Scenario: Restore fails during coding
- **WHEN** `coding` cannot restore the first coding workspace
- **THEN** the run halts before any host is launched and no HTTP request is added

### Requirement: The seed must be exactly the five pinned files
Restoring MUST refuse with `seed_tree_not_exact` when the seed directory does not hold exactly the five seed files and with `seed_changed` when one differs from its pin.

Evidence: src/pilot_capture/apparatus.rs `check_seed_tree` · src/bin/foundry_pilot_capture.rs (restore_tests)::probe_restore_failure_finishes_halted_without_http

#### Scenario: Empty seed directory
- **WHEN** `probe` runs against a pilot root whose seed directory is empty
- **THEN** the run halts with class `pins` and code `seed_tree_not_exact`
- **AND** the journal ends with one `halt` record and a `finished` record, the `hosts` directory is empty, no HTTP request was made and no `probe-seal.json` exists

### Requirement: Preview rendering sends nothing
`render` and the rendering step of `manifests` SHALL launch the actual host, let it serialize its first request, validate it and stop before any count or provider request, reading no credential. The result is commitments only: digests of body, system text, tools, settings, prefix and prompt, plus cache layout and beta value.

Evidence: src/pilot_capture.rs `render_binding` · tests/pilot_capture.rs::preview_render_pairs_match_without_any_request

#### Scenario: Render one slot
- **WHEN** `foundry-pilot-capture render --run-dir DIR --workspace DIR --prompt-file FILE` completes
- **THEN** standard output is one JSON object of digests and layout for that slot
- **AND** no token-count or generation request left the machine

### Requirement: A preview run is archived only after the host is gone
After a preview host stops its run directory SHALL be kept as data, with the native module copy set to mode 0600. Archiving MUST fail when the process group is not confirmed gone, the module is hard-linked elsewhere, or the tree has a wrong mode or undeclared executable.

Evidence: src/pilot_capture.rs `archive_preview_run` · src/pilot_capture.rs (tests)::preview_archive_requires_confirmed_host_shutdown_before_any_change, ::preview_archive_refuses_a_shared_inode_without_changing_either_name

#### Scenario: Module hard-linked elsewhere
- **WHEN** the preview host's native module shares its inode with another name
- **THEN** archiving fails and neither name is changed

### Requirement: An archived preview keeps its bytes
Archiving a preview run SHALL keep every file's bytes and admit only closed data, and MUST refuse wrong modes and undeclared executables.

Evidence: src/pilot_capture.rs `archive_preview_run` · src/pilot_capture.rs (tests)::preview_archive_preserves_bytes_and_admits_only_closed_data, ::preview_archive_refuses_wrong_modes_and_undeclared_executables

#### Scenario: Undeclared executable in a preview
- **WHEN** a preview run directory holds an executable other than the host's native module
- **THEN** archiving fails

### Requirement: Manifests bind every slot and the run directory
`manifests --pilot-root DIR --inputs FILE --run-dir DIR` SHALL render the probe and eight coding slots and write two private manifests binding the contract and host digests, the canonical run directory (never defaulted), every input pin, the four views and each slot's workspace, prompt, sources and render commitments.

Evidence: src/pilot_capture/apparatus.rs `build_manifests` · tests/pilot_capture.rs::authority_manifests_cli_requires_explicit_run_dir_before_inputs

#### Scenario: Manifests written
- **WHEN** `manifests` completes
- **THEN** standard output names the run directory, both manifest paths and their SHA-256 digests

### Requirement: The two arms of a pair render alike
The two arms of a pair MUST render the same system text, tools, settings, beta value, cache layout, bridge and host. A difference outside the initial user prompt MUST be refused with `pair_render_mismatch`.

Evidence: src/pilot_capture.rs `RenderBinding::matches_pair`; src/pilot_capture/apparatus.rs `arm_prompt` · tests/pilot_capture.rs::preview_render_pairs_match_without_any_request

#### Scenario: Arms of one pair
- **WHEN** `manifests` renders both arms of a pair
- **THEN** their commitments differ only in the digest of the initial user prompt

### Requirement: Verification mode is loopback-only and owned
Verification mode SHALL be a library-only admission type. It MUST refuse a credential not starting with `sk-ant-verify-` (`verification_credential_not_owned`) and an endpoint that is not numeric loopback (`verification_endpoint_not_loopback`).

Evidence: src/pilot_capture.rs `check_verification` · tests/pilot_capture.rs::verification_cannot_target_anything_but_numeric_loopback, ::coding_credential_refusal_preserves_the_seal_and_prevents_continuation

#### Scenario: Verification with a non-loopback endpoint
- **WHEN** a verification session is opened through the library with a fixture address that is not loopback
- **THEN** it is refused with `verification_endpoint_not_loopback` and no run directory is claimed

### Requirement: Verification transport trusts one supplied authority
A verification transport SHALL trust only the one certificate authority supplied with it and speak only to the fixture address.

Evidence: src/pilot_capture/wire.rs `Transport::new` · tests/pilot_capture.rs::verification_transport_speaks_only_to_the_owned_fixture, src/pilot_capture/wire.rs (tests)::verification_endpoints_must_be_numeric_loopback_with_one_owned_ca

#### Scenario: Another certificate
- **WHEN** the fixture presents a certificate not issued by the supplied authority
- **THEN** the connection fails and no request is sent

### Requirement: Verification results cannot become live authority
A probe seal from one mode MUST NOT be continued in the other (`probe_handoff_mode_mismatch`), and a check receipt marked as a fixture MUST NOT be accepted in live mode. The helper's `probe` and `coding` commands always use live admission.

Evidence: src/pilot_capture.rs `CaptureSession::open_after_probe`, `Inner::seal_slot` · no test found

#### Scenario: Verification seal offered to live coding
- **WHEN** a live coding admission presents a probe seal made in verification mode
- **THEN** the handoff is refused with `probe_handoff_mode_mismatch`

### Requirement: Live admission reads an evidence-only admission file
`probe` and `coding` SHALL read an admission file naming evidence paths only: pilot root, inputs, run directory, contract, authority receipt, ratecard, credential file and, for coding only, a probe seal. A scope mismatch MUST be refused with `admission_scope_invalid`.

Evidence: src/bin/foundry_pilot_capture.rs `load_admission` · tests/pilot_capture.rs::live_admission_refuses_by_name_before_credentials_or_claims; the scope refusal has no test found

#### Scenario: Probe admission that names a seal
- **WHEN** `foundry-pilot-capture probe --admission FILE` is run and the file has a `probe_seal` entry
- **THEN** the helper refuses with class `authority` and code `admission_scope_invalid`

### Requirement: Live gates refuse in order before any claim or credential
Before claiming anything or reading the credential, live admission SHALL check in order the contract digest, the host pin, the authority receipt, the launch manifest and the ratecard, then the manifest's pins. A refused admission creates no run directory and claims no authority.

Evidence: src/pilot_capture.rs `validate_live` · tests/pilot_capture.rs::live_admission_refuses_by_name_before_credentials_or_claims, ::live_gates_refuse_in_order_and_claim_the_authority_once

#### Scenario: No authority receipt
- **WHEN** `probe` is run and the authority receipt named by the admission file does not exist
- **THEN** it is refused with class `authority` and code `authority_receipt_missing`
- **AND** the run directory does not exist afterwards

### Requirement: The authority receipt must approve exactly this run
The authority receipt MUST be readable and valid, MUST state that rights were approved (`rights_not_approved`), and MUST name the same contract, the same scope (`authority_scope_mismatch`), this helper's digest (`implementation_digest_mismatch`) and the manifest and ratecard digests.

Evidence: src/pilot_capture.rs `AuthorityReceipt` · tests/pilot_capture.rs::live_gates_refuse_in_order_and_claim_the_authority_once; the scope mismatch has no test found

#### Scenario: Rights not approved
- **WHEN** the authority receipt has `rights_approved: false`
- **THEN** admission is refused with `rights_not_approved` before the credential file is opened

### Requirement: The launch manifest must match its pins
The launch manifest MUST list the slots in the frozen order (`launch_manifest_slot_order`), and its pinned files and views MUST be unchanged (`launch_pin_changed`, `launch_view_changed`).

Evidence: src/pilot_capture.rs `verify_manifest_pins` · no test found

#### Scenario: A view changed after manifests
- **WHEN** a view file differs from the digest its launch manifest recorded
- **THEN** admission is refused with `launch_view_changed` and nothing is claimed

### Requirement: The ratecard must stay within the budget rates
The ratecard MUST name the pinned model and standard service, bind an account and pricing evidence by digest (`ratecard_account_unbound`) and carry no rate above the frozen budget rates (`ratecard_exceeds_budget_rates`).

Evidence: src/pilot_capture.rs `Ratecard` · src/pilot_capture.rs (tests)::ratecards_parse_exactly; the rate refusals have no test found

#### Scenario: A higher output rate
- **WHEN** the ratecard's output rate exceeds the budget output rate
- **THEN** admission is refused with `ratecard_exceeds_budget_rates`

### Requirement: The authorized run directory is the only run directory
A launch manifest SHALL name its run directory as an absolute canonical path. A missing or older binding MUST be refused (`launch_manifest_invalid`), a non-canonical one too (`launch_manifest_run_not_canonical`), and a run directory resolving elsewhere (`run_dir_authority_mismatch`).

Evidence: src/pilot_capture.rs `check_manifest_run_dir` · tests/pilot_capture.rs::authority_missing_or_legacy_run_binding_refuses_before_claim, ::authority_run_mismatch_and_noncanonical_binding_refuse_before_claim

#### Scenario: Run directory differs from the manifest
- **WHEN** the admission file's run directory resolves to a different directory than the manifest authorizes
- **THEN** admission is refused with `run_dir_authority_mismatch` and nothing is claimed

### Requirement: A new run claims a directory that does not exist
A new run MUST claim a run directory that does not exist yet, inside a private parent; an existing directory is refused with `run_dir_claim_failed`. The claimed directory holds a `claim.json`, a `hosts` directory and the journal.

Evidence: src/pilot_capture.rs `claim_run_dir`, `check_claimed_run_dir` · tests/pilot_capture.rs::probe_seal_refuses_changed_journal_and_stays_halted; docs/validation.md "Pilot authority and run-path binding — 2026-11-11"

#### Scenario: Run directory reused
- **WHEN** a second run is opened on a run directory that an earlier run already claimed
- **THEN** it is refused with `run_dir_claim_failed`

### Requirement: One authority receipt admits one run
After every gate passes, the capture SHALL claim the authority receipt by exclusively creating a private `.claim` marker beside it, never removed. A receipt whose marker exists MUST be refused with `authority_already_claimed`; the claim is spent even if the credential is then refused.

Evidence: src/pilot_capture.rs `claim_authority` · src/pilot_capture.rs (tests)::an_authority_receipt_admits_one_run_only, tests/pilot_capture.rs::live_gates_refuse_in_order_and_claim_the_authority_once

#### Scenario: Receipt used twice
- **WHEN** an authority receipt that already admitted a run is presented for a second run
- **THEN** the second admission is refused with class `authority` and code `authority_already_claimed`

### Requirement: The credential is read last
The credential file SHALL be read only after the authority and run directory are claimed and the journal exists. A missing file is refused with `credential_missing`, other text with `credential_shape_invalid`; no host is launched and no HTTP request is made.

Evidence: src/pilot_capture.rs `read_credential` · tests/pilot_capture.rs::live_gates_refuse_in_order_and_claim_the_authority_once, src/pilot_capture/wire.rs (tests)::credentials_are_bounded_and_never_formatted

#### Scenario: Malformed credential
- **WHEN** every gate passes and the credential file holds text that is not a valid credential
- **THEN** admission is refused with `credential_shape_invalid` and the credential text appears in no error

### Requirement: A credential refusal is journaled before it is returned
Because the claim is already spent, a credential refusal MUST be written to the journal as a `halt` record with phase `credential_admission` before it is returned. If that record cannot be written, the journal failure is the reported error and no session is returned.

Evidence: src/pilot_capture.rs `Journal::credential_refusal` · tests/pilot_capture.rs::claimed_credential_refusal_is_durable_and_append_failure_stays_closed, ::coding_credential_refusal_preserves_the_seal_and_prevents_continuation

#### Scenario: Credential file absent
- **WHEN** every gate passes and the credential file does not exist
- **THEN** admission is refused with `credential_missing`
- **AND** the run's journal holds exactly one record, a `halt` with phase `credential_admission`, class `privacy` and that code

### Requirement: Credential file placement
The credential file MUST be a private file of at most 512 bytes in a private directory (`credential_file_not_private`) and MUST lie outside the run directory and every slot workspace (`credential_inside_run_paths`).

Evidence: src/pilot_capture.rs `read_credential` · no test found

#### Scenario: Credential inside the run directory
- **WHEN** the admission file names a credential file located under the run directory
- **THEN** admission is refused with class `privacy` and code `credential_inside_run_paths`

### Requirement: The host holds only a placeholder key
The host SHALL get no provider credential; the bridge presents one fixed synthetic key, which the session checks and replaces with the admitted credential on its own connection. A request carrying `authorization`, `proxy-authorization` or `cookie`, or another key, MUST be refused.

Evidence: src/pilot_capture/wire.rs `admit_request_headers` · src/pilot_capture/wire.rs (tests)::headers_are_refused_by_family, tests/pilot_capture.rs::stage1_probe_end_to_end_and_clean_handoff

#### Scenario: Cookie header from the host
- **WHEN** a relayed request carries a `cookie` header
- **THEN** the request is refused and not sent

### Requirement: Provider errors never reach the host or the evidence
Provider error bodies, error headers and error events MUST NOT be passed to the host, the journal or the slot capture, so a credential echoed by the provider cannot reach them.

Evidence: src/pilot_capture/wire.rs `Transport`, `MessagesStream` · tests/pilot_capture.rs::stage1_upstream_errors_carrying_the_credential_never_reach_the_host

#### Scenario: Provider echoes the key in an error
- **WHEN** the provider answers a generation with a non-success status whose body and headers contain the credential
- **THEN** the slot ends halted
- **AND** the credential text appears nowhere under the run directory, including the host's own root and the journal

### Requirement: Hash-chained private journal
Each run SHALL keep one private `journal.jsonl`. Every record is one JSON line of at most 64 KiB with a sequence number, kind, display time and the previous record's SHA-256, synced before its step continues, and holds digests, counters, identities and codes, not content.

Evidence: src/pilot_capture.rs `Journal::append` · src/pilot_capture.rs (tests)::journal_chains_records_and_detects_tampering, tests/pilot_capture.rs::stage1_probe_end_to_end_and_clean_handoff

#### Scenario: Reading a finished run's journal
- **WHEN** an operator reads `journal.jsonl` of a finished run
- **THEN** each request appears as digests, lengths, counters and identities
- **AND** no record contains the prompt, the model's reply or the credential

### Requirement: The first journal record binds the admission
The first record of a new run SHALL be `admitted` and bind the mode, the scope, the run directory, the authority receipt's digest (null in verification) and the contract, host and bridge digests.

Evidence: src/pilot_capture.rs `CaptureSession::open` · tests/pilot_capture.rs::authority_probe_admission_is_chained_before_a_session_is_returned

#### Scenario: Probe admission
- **WHEN** a probe session is opened
- **THEN** the journal's first record is `admitted` and names the run directory and the authority receipt's digest

### Requirement: Journal tampering is detected on readback
When the journal is read back, any edit, truncation, replacement of the file or record-count mismatch MUST be detected and refused.

Evidence: src/pilot_capture.rs `Journal::reopen`, `Journal::digest` · src/pilot_capture.rs (tests)::journal_readback_validates_committed_chain, ::journal_readback_binds_the_original_writer_inode, ::journal_readback_finish_refuses_unowned_history, tests/pilot_capture.rs::probe_seal_refuses_changed_journal_and_stays_halted

#### Scenario: Journal edited before sealing
- **WHEN** a probe finishes and its journal file is then edited, replaced or truncated before the seal is taken
- **THEN** sealing fails with class `persistence`, the run is halted and finishing the run fails

### Requirement: Nothing is sent when the journal cannot record it
Permit, reservation and attempt identity SHALL be journaled before any provider byte; if that fails, nothing is sent. If `admitted` or `coding_handoff` cannot be written no session is returned, and an append failure after host launch halts the run.

Evidence: src/pilot_capture.rs `Inner::record_or_halt` · tests/pilot_capture.rs::journal_failure_prevents_any_transmission, ::authority_journal_admission_append_failure_returns_no_session, ::authority_journal_handoff_append_failure_returns_no_session

#### Scenario: Append fails before the first request
- **WHEN** the journal append that starts the paid phase fails
- **THEN** the provider receives no request and the slot ends halted or the run reports a `persistence` fault

### Requirement: Each slot runs in a fresh, network-denied host
Per slot the capture SHALL re-verify the host digest, create a fresh private host root under `hosts` and start the host via `/usr/bin/sandbox-exec` denying all network and the real home, run directory and pilot root, re-allowing only host root, workspace and executable, and denying the credential file. No stronger isolation is claimed.

Evidence: src/pilot_capture/host.rs `sandbox_policy` · src/pilot_capture/host.rs (tests)::sandbox_policy_denies_home_and_run_then_allows_host_root

#### Scenario: Host tries the network itself
- **WHEN** the host attempts its own network connections during a probe
- **THEN** the only requests the provider endpoint receives are the capture session's one count request and one generation request
- **AND** the host's own log shows its attempts failed

### Requirement: The host is started with a minimal fixed configuration
The host SHALL run in RPC mode with only the `read` and `edit` tools; extensions, skills, rules, context files, titles, language servers and terminals off; the bridge as its only trusted extension; a fixed minimal environment with home and temporary directories inside the host root; and retries, model fallback, compaction and cache warming disabled.

Evidence: src/pilot_capture/host.rs `omp_args`, `host_env`, `CONFIG_YML` · tests/pilot_capture.rs::stage1_probe_end_to_end_and_clean_handoff

#### Scenario: Launch is journaled
- **WHEN** a slot's host is started
- **THEN** the journal gains a `host_launched` record with digests of the arguments, sandbox profile, bridge and configuration files and the names of the environment variables

### Requirement: The bridge must report the frozen configuration before the prompt
The capture SHALL send the slot's prompt only after the bridge reports ready with the pinned provider and model, a 4,096-token output cap, the pinned thinking level and exactly `read` and `edit`. Otherwise the slot halts with `bridge_ready_not_frozen`; a model request before the prompt halts it with `fetch_before_prompt`.

Evidence: src/pilot_capture.rs `Inner::on_bridge` · tests/pilot_capture.rs::stage1_probe_end_to_end_and_clean_handoff; the two halts have no test found

#### Scenario: Ready before prompt
- **WHEN** a probe slot runs to completion
- **THEN** the journal shows `bridge_ready` before `prompt_sent`

### Requirement: Bridge frames are private, ordered and bounded
Session-bridge frames SHALL use private inherited pipes with session and host identities, a per-direction sequence number and at most 1 MiB of payload. Unknown fields or types and out-of-order, duplicate, stale, oversize or truncated frames MUST be refused.

Evidence: src/pilot_capture/protocol.rs `InboundState` · src/pilot_capture/protocol.rs (tests)::out_of_order_duplicate_and_stale_frames_are_refused, ::unknown_fields_types_and_payload_misuse_are_refused, ::truncation_and_oversize_fail_closed

#### Scenario: A replayed frame
- **WHEN** a frame with an already used sequence number arrives from the bridge
- **THEN** the frame is refused and not acted on

### Requirement: Bridge loaders share one sequence
When more than one bridge loader writes to the session, they SHALL share one sequence, and truncated or replayed input MUST be refused.

Evidence: src/pilot_capture/protocol.rs `OutboundState` · tests/pilot_capture/channel.rs::two_loaders_share_sequence_and_reject_truncated_or_replayed_input

#### Scenario: Replayed loader input
- **WHEN** a loader replays a frame another loader already sent
- **THEN** the frame is refused

### Requirement: Slots run in the frozen order, one at a time
A probe run SHALL admit only slot `probe` with the fixed transport prompt; a coding run only `1B, 1A, 2B, 2A, 3A, 3B, 4A, 4B` in that order. Refusals, which launch no host: `slot_out_of_order`, `previous_slot_unsealed` before the prior slot is sealed, `session_halted` after a halt.

Evidence: src/pilot_capture.rs `Inner::check_slot_admission` · tests/pilot_capture.rs::coding_slot_tool_followup_seal_and_order, ::stage1_messages_failure_halts_without_any_second_request

#### Scenario: Second slot before the first is checked
- **WHEN** slot `1B` has closed and slot `1A` is offered before `1B` is sealed
- **THEN** the offer is refused with `previous_slot_unsealed`

### Requirement: A slot's workspace must be private before launch
Before a host is launched the slot's workspace and its files MUST be private. A privacy failure here halts the run before any host, permit or HTTP request.

Evidence: src/pilot_capture.rs `Inner::run_admitted_slot` · tests/pilot_capture.rs::privacy_prelaunch_refusal_consumes_no_fixture_http_or_permit

#### Scenario: Workspace file with a wider mode
- **WHEN** a coding slot is started and one workspace source file has mode 0640
- **THEN** the run halts with `private_artifact_not_private`, all counters stay zero and the file is unchanged
- **AND** the journal has one `halt` record and no `host_launched`, `reservation` or `http_begin` record

### Requirement: A slot's workspace must be the frozen seed
The workspace MUST be canonical, outside the run directory, with exactly the five frozen files at the slot's digests and, with a manifest, equal to its entry. Codes: `workspace_not_canonical`, `workspace_overlaps_run`, `slot_sources_not_frozen_set`, `slot_sources_changed`, `slot_workspace_not_seed`, `slot_manifest_mismatch`, `probe_instruction_mismatch`.

Evidence: src/pilot_capture.rs `Inner::check_slot_admission` · no test found

#### Scenario: A source file changed
- **WHEN** a slot is offered and one workspace source file differs from the digest the slot declares
- **THEN** the slot is refused with `slot_sources_changed` and no host is launched

### Requirement: Only the frozen request route and headers are admitted
The capture SHALL validate the exact bytes of every model request before anything is sent, admitting only `POST` to the provider's messages URL with a fixed header list, the pinned API version and an allowed, complete, duplicate-free beta list.

Evidence: src/pilot_capture/wire.rs `admit_request_headers` · src/pilot_capture/wire.rs (tests)::only_the_messages_route_is_admitted, ::beta_tokens_must_be_allowed_unique_and_complete

#### Scenario: Request body is the host's own bytes
- **WHEN** a probe generation is sent
- **THEN** the journal's `request_validated` record carries the SHA-256 of exactly the body the provider received

### Requirement: The request body must be bounded strict JSON
A request body MUST be a strict JSON object of at most 1 MiB with no duplicate keys, no unknown or missing top-level fields and at most 64 levels of nesting.

Evidence: src/pilot_capture/wire.rs `validate_request` · src/pilot_capture/wire.rs (tests)::body_must_be_bounded_strict_json_object, ::json_depth_is_bounded_at_64_containers, ::unknown_or_missing_fields_refuse

#### Scenario: Duplicate key
- **WHEN** a request body repeats a top-level key
- **THEN** the request is refused and not sent

### Requirement: Only the frozen settings, tools and prompt are admitted
A request SHALL carry the pinned model, output cap, thinking, effort and service settings; exactly `read` then `edit`; text-only system blocks; short-lived cache markers; and the slot's exact prompt in the first user message.

Evidence: src/pilot_capture/wire.rs `admit_settings` · src/pilot_capture/wire.rs (tests)::settings_are_frozen, ::tools_must_be_exactly_read_then_edit, ::cache_markers_must_be_short_ephemeral, ::the_initial_user_prompt_is_bound_to_its_slot

#### Scenario: A third tool
- **WHEN** the host serializes a request that offers a tool besides `read` and `edit`
- **THEN** the request is refused and nothing is sent

### Requirement: A follow-up must continue the settled generation
A first request with history MUST be refused. A follow-up SHALL be admitted only as a continuation of the settled generation with the same system text, tools, settings and beta value and results for exactly its tool calls. A refused request is journaled as `request_refused` and halts the run.

Evidence: src/pilot_capture/wire.rs `admit_followup` · src/pilot_capture/wire.rs (tests)::history_on_a_first_request_refuses, ::followup_refusals

#### Scenario: History on a first request
- **WHEN** a slot's first request already contains an assistant turn
- **THEN** the request is not sent and the run halts

### Requirement: First request must match the frozen render
When a run was admitted with a launch manifest, the first request of each slot MUST match that slot's render commitments (system text, tools, settings, stable prefix, beta value, cache layout and initial prompt digests); otherwise it is refused with `render_not_frozen` and the run halts.

Evidence: src/pilot_capture.rs `Inner::on_fetch`, `RenderCommitments` · no test found for the refusal

#### Scenario: Host renders a different system text
- **WHEN** a slot's first request has a system text digest that differs from the manifest's commitment
- **THEN** the request is not sent and the run halts with class `request_binding` and code `render_not_frozen`

### Requirement: One token count, then one unchanged generation request
Per permit the capture SHALL send one token-count request built from the validated request's byte slices without output, streaming, tier, context-management and metadata controls, then at most one generation carrying the host's body unchanged, both direct over HTTPS without proxy, redirect, retry or compression.

Evidence: src/pilot_capture/wire.rs `build_count_projection` · src/pilot_capture/wire.rs (tests)::the_count_projection_reuses_exact_slices, ::count_responses_are_strict

#### Scenario: Requests of one probe
- **WHEN** a probe completes
- **THEN** the provider received one count request and one generation request

### Requirement: A failed count sends no generation
A failed token count MUST halt the run with class `counting`, send no generation request, release the reservation and leave the permit consumed.

Evidence: src/pilot_capture.rs `Inner::on_fetch` · tests/pilot_capture.rs::count_failure_halts_before_messages

#### Scenario: Count request fails
- **WHEN** the provider answers the token count with a server error
- **THEN** the provider receives no generation request, the run is halted with class `counting`, the outstanding reservation is zero and one permit is recorded as used

### Requirement: Input cap before generation
A generation MUST NOT be sent when its token count is above 30,720 input tokens. In a coding slot this closes the slot as partial with reason `input_cap_refusal`, releases the reservation and does not halt the run; in the probe it halts the run with `probe_input_cap_refusal`.

Evidence: src/pilot_capture.rs `Inner::on_fetch`, `INPUT_ADMISSION_THRESHOLD` · tests/pilot_capture.rs::input_cap_refusal_closes_the_slot_without_messages

#### Scenario: Coding request over the cap
- **WHEN** the count for a coding slot's request is 30,721 tokens
- **THEN** only the count request reaches the provider, the slot's disposition is partial with reason `input_cap_refusal`, the run is not halted and the outstanding reservation is zero

### Requirement: Full reservation before sending
Before any provider byte of a generation is sent, the capture SHALL reserve the full worst-case cost of one generation (32,768 input and 4,096 output tokens at the frozen budget rates) against both the slot's and the run's envelope, with checked integer arithmetic.

Evidence: src/pilot_capture.rs `Inner::on_fetch`, `budget_cost_micro`, `reservation_fits` · src/pilot_capture.rs (tests)::frozen_reservation_arithmetic, tests/pilot_capture.rs::stage1_probe_end_to_end_and_clean_handoff

#### Scenario: Reservation precedes the send
- **WHEN** a generation is sent
- **THEN** the journal shows `reservation` and `paid_phase_started` before `http_begin`

### Requirement: A reservation is reconciled only from observed usage
When a generation ends with complete usage, its reservation SHALL be replaced once by the cost of the observed tokens. A generation that was sent but did not end with complete, verified usage MUST keep its full reservation; a reservation is released only when no generation byte was sent.

Evidence: src/pilot_capture.rs `Inner::settle` · tests/pilot_capture.rs::stage1_messages_failure_halts_without_any_second_request, ::missing_final_output_counter_retains_the_reservation_and_halts

#### Scenario: Generation fails after being sent
- **WHEN** the provider answers a generation request with a non-success status
- **THEN** the run halts and the outstanding amount equals one full reservation

#### Scenario: Generation settles
- **WHEN** a generation ends with complete usage
- **THEN** the outstanding amount returns to zero and the spent amount equals the observed tokens at the budget rates

### Requirement: Coding slot limits close the slot
A coding slot SHALL be limited to six permits, its own cost envelope and a 600-second wall clock. Reaching one closes the slot as partial (`slot_permits_exhausted`, `slot_budget_exhausted`, `slot_wall_exhausted`) without halting the run. The probe is limited to one permit and a smaller envelope, and reaching a limit there halts the run.

Evidence: src/pilot_capture.rs `Inner::on_fetch`, `Inner::run_admitted_slot` · no test found

#### Scenario: Seventh request in a coding slot
- **WHEN** the host in a coding slot asks for a seventh generation
- **THEN** the request is not sent and the slot closes as partial with reason `slot_permits_exhausted`

### Requirement: Run limits halt the run
A run SHALL be limited to 49 permits, 49 count calls, 107 provider HTTP attempts, one run envelope and a 7,200-second paid phase starting at the first reservation; reaching one halts the run (`pilot_permits_exhausted`, `pilot_count_calls_exhausted`, `pilot_http_attempts_exhausted`, `pilot_budget_exhausted`, `paid_wall_exhausted`, `pilot_bounds_exhausted`). Each generation has a 120-second deadline.

Evidence: src/pilot_capture.rs `Inner::on_fetch` · no test found

#### Scenario: Paid phase over
- **WHEN** a generation is requested after the paid phase's 7,200 seconds have passed
- **THEN** nothing is sent and the run halts with `paid_wall_exhausted`

### Requirement: Usage above the reserved bounds halts the run
A settled generation that reports more input or output tokens than the reserved bounds MUST halt the run with `provider_limit_breach`.

Evidence: src/pilot_capture.rs `Inner::settle` · no test found

#### Scenario: Output above the cap
- **WHEN** a generation's final usage reports more than 4,096 output tokens
- **THEN** the run halts with `provider_limit_breach`

### Requirement: No retries and one generation at a time
The capture SHALL allow one model request per host invocation and one generation in flight, and MUST NOT resend a failed generation. A second request in one invocation halts with `retry_within_invocation`; host signals of retry, model fallback or compaction halt the run.

Evidence: src/pilot_capture.rs `Inner::on_host_event` · tests/pilot_capture.rs::stage1_messages_failure_halts_without_any_second_request, src/pilot_capture/host.rs (tests)::rpc_lines_are_summarized_without_content

#### Scenario: Provider overloaded
- **WHEN** a generation request is answered with status 529
- **THEN** the provider has received exactly one count and one generation request, the run is halted with class `transport` and a further slot is refused with `session_halted`

### Requirement: Response events are judged before they reach the host
The capture SHALL judge each complete server-sent event before releasing it to the host, and MUST withhold an error event even when coalesced or split across chunks. The model MUST be the pinned one and a reported tier `standard`.

Evidence: src/pilot_capture/wire.rs `SseJudge` · src/pilot_capture/wire.rs (tests)::an_error_event_is_withheld_even_when_coalesced_with_a_valid_event, tests/pilot_capture.rs::stage1_upstream_errors_carrying_the_credential_never_reach_the_host

#### Scenario: Error event inside a stream
- **WHEN** a generation's stream contains an error event after a valid event
- **THEN** the run halts with class `transport` and code `upstream_error_event`, the host's prompt does not complete, no second request is made and the error text appears nowhere under the run directory

### Requirement: A complete stream is released unchanged
A stream whose events all pass SHALL reach the host byte for byte as the provider sent it.

Evidence: src/pilot_capture/wire.rs `MessagesStream::next_event` · src/pilot_capture/wire.rs (tests)::a_complete_stream_is_released_unchanged_and_observed, ::a_streamed_response_is_relayed_event_by_event

#### Scenario: A clean probe stream
- **WHEN** a probe generation's stream completes cleanly
- **THEN** the host receives exactly the bytes the provider sent

### Requirement: A damaged stream is a failure, never a clean end
Malformed, unknown or out-of-order events, anything but whitespace after the stop event, more than 1 MiB of stream, a truncated stream or a read failure MUST end the generation as a failure and never as a clean end of stream.

Evidence: src/pilot_capture/wire.rs `SseJudge` · src/pilot_capture/wire.rs (tests)::malformed_unknown_and_out_of_order_events_refuse, ::only_whitespace_may_follow_message_stop, ::sse_bytes_are_bounded, ::stream_failures_are_sticky_and_never_clean

#### Scenario: Text after the stop event
- **WHEN** a stream carries a data line after its stop event
- **THEN** the generation ends as a failure

### Requirement: Usage is observed, never inferred
The capture SHALL read uncached, cache-creation, cache-read and output counters as the provider's exact integer text, the final update replacing earlier ones, and reasoning tokens only when reported. An absent counter stays unknown, never zero.

Evidence: src/pilot_capture/wire.rs `WireUsage` · src/pilot_capture/wire.rs (tests)::usage_counters_are_parsed_from_raw_lexemes, ::the_final_delta_replaces_earlier_evidence_completely, ::reasoning_is_an_optional_subset_of_output

#### Scenario: Two usage updates
- **WHEN** a stream carries an early usage update and a final one
- **THEN** the recorded counters are exactly the final update's

### Requirement: Incomplete usage halts the run
A generation without a terminal event, a message identity or complete usage MUST halt the run (`stream_not_terminal`, `message_id_missing`, `usage_incomplete`).

Evidence: src/pilot_capture.rs `UsageRecord`, `Inner::settle` · tests/pilot_capture.rs::missing_final_output_counter_retains_the_reservation_and_halts

#### Scenario: Final usage lacks output tokens
- **WHEN** a generation's final usage update has no output-token counter
- **THEN** the run halts with class `usage` and code `usage_incomplete`, the generation's usage is marked incomplete with an unknown output count, nothing is added to spent and the full reservation stays outstanding

### Requirement: Tool calls are admitted one by one
Before any host tool call runs, the bridge SHALL ask the session, which admits only `read` on the five frozen files and `edit` on `src/lib.rs` in the workspace; the probe admits none. A refused call is blocked, journaled as `tool_check` and reported; it does not halt the run.

Evidence: src/pilot_capture/host.rs `admit_tool` · tests/pilot_capture.rs::forbidden_edit_is_blocked_and_recorded_without_effect, ::coding_slot_tool_followup_seal_and_order

#### Scenario: Edit of a protected file
- **WHEN** the model asks to edit `Cargo.toml` in a coding slot
- **THEN** the call is recorded as not admitted with refusal `path_not_admitted` and outcome `blocked`, the workspace files are unchanged and the run is not halted

#### Scenario: Admitted read with a follow-up
- **WHEN** the model reads `src/lib.rs` and the host sends a follow-up request with the result
- **THEN** the follow-up uses a fresh permit and the slot records two generations and one admitted tool call with outcome `ok`

### Requirement: Tool call refusals by name and path
A call MUST be refused when the tool is not `read` or `edit` (`tool_not_allowed`), its arguments are not an object or have an extra key, or its path is outside the admitted set (`path_not_admitted`), unnormalized, home-relative, a URI or device, a symlink (`path_symlink`), not a regular file, or has an unsafe line selector.

Evidence: src/pilot_capture/host.rs `admit_path` · src/pilot_capture/host.rs (tests)::admits_only_the_frozen_read_and_edit_sets, ::symlinks_and_non_files_are_refused

#### Scenario: Read through a symlink
- **WHEN** the model asks to read a frozen file name that is a symbolic link
- **THEN** the call is refused with `path_symlink`

### Requirement: Read selectors follow the host's guard
A `read` call's line selector and any shadowing path forms SHALL be judged as the host's own guard would judge them, and an unsafe selector MUST be refused.

Evidence: src/pilot_capture/host.rs `admit_tool` · src/pilot_capture/host.rs (tests)::selectors_and_shadows_follow_the_guard

#### Scenario: Unsafe selector
- **WHEN** the model asks to read a frozen file with a malformed line selector
- **THEN** the call is refused and blocked

### Requirement: An unadmitted tool effect halts the run
A tool that reports success without having been admitted, or an outcome that contradicts the capture's decision, MUST halt the run.

Evidence: src/pilot_capture.rs `Inner::on_bridge` · no test found

#### Scenario: Blocked edit reported as done
- **WHEN** the bridge reports success for a tool call the capture refused
- **THEN** the run halts

### Requirement: The host must stop cleanly after each slot
After each slot the capture SHALL close the bridge, wait for the host to exit and check the outcome. It MUST halt the run when the host did not exit normally or its process group is not gone (`host_cleanup_unresolved`), or it asked for a model request or tool call after its turn ended.

Evidence: src/pilot_capture/host.rs `Host::finish` · tests/pilot_capture.rs::stage1_probe_end_to_end_and_clean_handoff (normal exit); the halts have no test found

#### Scenario: Clean probe
- **WHEN** a probe slot completes
- **THEN** its capture shows the host exited normally without being forced and with its process group gone

### Requirement: Workspace effects outside the edit set halt the run
After the host stops, the run MUST halt when the workspace gained or lost a file (`workspace_effect_out_of_scope`) or a file outside the edit set changed (`protected_file_changed`).

Evidence: src/pilot_capture.rs `Inner::run_admitted_slot` · no test found

#### Scenario: A new file appears
- **WHEN** a slot's workspace holds a file after the host stops that the seed did not have
- **THEN** the run halts with `workspace_effect_out_of_scope`

### Requirement: The host's own session file must agree with the capture
The run MUST halt when the host's session file names a response the capture did not observe (`native_unobserved_generation`), cannot be fully parsed or reports usage outside its transcript, or is missing after a generation was sent (`native_session_missing`).

Evidence: src/pilot_capture/host.rs `read_native_session` · src/pilot_capture/host.rs (tests)::native_session_identity_is_read_back, tests/pilot_capture.rs::stage1_probe_end_to_end_and_clean_handoff

#### Scenario: One-to-one join
- **WHEN** a probe slot completes
- **THEN** the provider's message identity is joined to exactly one entry of the host's session file, with no unmatched entries

### Requirement: The host's session file is read only as a private file
The capture SHALL read the host's session file back only when it is a private regular file.

Evidence: src/pilot_capture/host.rs `read_native_session` · src/pilot_capture/host.rs (tests)::privacy_native_session_readback_requires_private_regular_files

#### Scenario: Session file widened
- **WHEN** the host's session file has mode 0644 after the host stops
- **THEN** the capture refuses to read it

### Requirement: A workspace that loses privacy ends evidence collection
When the run directory or workspace is no longer private after the host stops, the run SHALL halt, and the capture MUST NOT read the host session or publish a candidate inventory.

Evidence: src/pilot_capture.rs `Inner::run_admitted_slot` · tests/pilot_capture.rs::privacy_send_gates_preserve_observed_http_and_refuse_the_next_send

#### Scenario: Workspace loses privacy during a slot
- **WHEN** a workspace file's mode is widened while a generation is in progress
- **THEN** the run halts with `private_artifact_not_private`, the slot capture has no host-session evidence and an empty candidate inventory, and no further request is sent

### Requirement: What a slot capture records per generation and tool call
A slot capture SHALL record per generation the body and count digests, attempt numbers, HTTP statuses, sanitized request and message identities, model, tier, stop reason, usage, tool names, cost and outcome; per tool call its id, name, decision, refusal, outcome and result digest and size.

Evidence: src/pilot_capture.rs `GenerationRecord` · tests/pilot_capture.rs::coding_slot_tool_followup_seal_and_order, src/pilot_capture/wire.rs (tests)::request_ids_are_sanitized

#### Scenario: A coding slot with one read
- **WHEN** a coding slot makes one admitted read and two generations
- **THEN** its capture holds two generation records and one tool record with outcome `ok`

### Requirement: What a slot capture records about the host and workspace
A slot capture SHALL also hold the candidate inventory as relative paths with SHA-256 digests, the digest and size of the host's session file and its joins to provider message identities, the host's exit status with the digest and size of its standard error, and the slot's disposition: completed, partial with a reason, or halted with class and code.

Evidence: src/pilot_capture.rs `NativeEvidence` · tests/pilot_capture.rs::stage1_probe_end_to_end_and_clean_handoff

#### Scenario: A completed probe
- **WHEN** a probe completes
- **THEN** its capture's disposition is completed and its host exit record carries the standard-error digest

### Requirement: Captures and the journal hold no content
Neither the slot capture nor the journal SHALL contain prompt text, request or response bodies, tool arguments or results, file contents or the credential. The host's session file, its logs and the edited workspace stay in the private run directory, pilot root and workspace.

Evidence: src/pilot_capture.rs `SlotCapture`, `Journal::append` · tests/pilot_capture.rs::stage1_upstream_errors_carrying_the_credential_never_reach_the_host, ::stage1_probe_end_to_end_and_clean_handoff

#### Scenario: Searching the evidence for the prompt
- **WHEN** an operator searches a finished slot capture for the slot's prompt text
- **THEN** the prompt text is not found

### Requirement: A halt is permanent and is itself recorded
The first fault that halts a run SHALL be written to the journal as one `halt` record with its class and code; later faults do not replace it and no later evidence resumes the run. After a halt no slot is admitted and no probe can be sealed (`session_halted`, `probe_session_halted`).

Evidence: src/pilot_capture.rs `Inner::enter_halt` · tests/pilot_capture.rs::stage1_messages_failure_halts_without_any_second_request, ::probe_seal_refuses_changed_journal_and_stays_halted

#### Scenario: Slot offered after a halt
- **WHEN** a run has halted and another slot is offered
- **THEN** the offer is refused with `session_halted` and the provider receives no further request

### Requirement: Finishing a run records its end
Finishing a run SHALL append a `finished` record with the counters, any halt and every planned slot's state, and return a receipt with the journal's digest and record count. If the `halt` record could not be written, finishing MUST fail.

Evidence: src/pilot_capture.rs `Inner::finish` · src/pilot_capture.rs (tests)::restore_halt_append_failure_cannot_be_hidden_by_a_later_successful_finish; docs/validation.md "Pilot workspace restoration and halt persistence — 2026-11-11"

#### Scenario: Halt record lost
- **WHEN** the `halt` append of a restore failure fails and the run is then finished
- **THEN** finishing fails instead of returning a receipt

### Requirement: Only a clean probe is sealed
A probe SHALL be sealed only with exactly one settled generation that used no tools, has complete usage and the pinned model and joins once to the host's session file, with the host exited normally, its process group gone and nothing outstanding; otherwise `probe_not_successful` and the run halts.

Evidence: src/pilot_capture.rs `Inner::seal_probe` · tests/pilot_capture.rs::stage1_probe_end_to_end_and_clean_handoff; `probe_not_successful` has no test found

#### Scenario: Probe that used a tool
- **WHEN** a probe's generation asked for a tool call
- **THEN** sealing is refused with `probe_not_successful` and the run halts

### Requirement: The probe seal closes the journal
The seal SHALL be the journal's last record, `probe_sealed`, carrying the journal digest and record count, the counters, the paid-phase start and deadline, the boot identity, the run directory and the probe's message identity.

Evidence: src/pilot_capture.rs `Inner::seal_probe`, `ProbeSeal` · tests/pilot_capture.rs::stage1_probe_end_to_end_and_clean_handoff, ::probe_seal_refuses_changed_journal_and_stays_halted

#### Scenario: Sealed probe
- **WHEN** a probe is sealed and the run is finished
- **THEN** finishing appends nothing, and the receipt's journal digest and record count equal the seal's

### Requirement: The probe command publishes the seal
`foundry-pilot-capture probe` SHALL write the seal to `probe-seal.json` in the run directory as a private file and report success only when both that write and the run's finish succeeded.

Evidence: src/bin/foundry_pilot_capture.rs `probe_session`, `probe_publication_result` · src/bin/foundry_pilot_capture.rs (restore_tests)::privacy_cli_probe_publication_does_not_hide_real_finish_failure

#### Scenario: Seal file cannot be written
- **WHEN** `probe` seals successfully but `probe-seal.json` already exists
- **THEN** the helper exits with status 2 and code `private_output_create_failed`, and the existing file and the sealed journal are unchanged

### Requirement: Coding continues the sealed probe's run
`coding` SHALL continue a sealed probe's run in the same directory and journal, carrying over counters, spend, sequences and deadline, and append one `coding_handoff` record binding the coding authority's digest and the run directory, claimed after the sealed journal is verified.

Evidence: src/pilot_capture.rs `CaptureSession::open_after_probe` · tests/pilot_capture.rs::stage1_probe_end_to_end_and_clean_handoff, ::authority_live_shaped_handoff_is_chained_to_exact_coding_authority

#### Scenario: Clean handoff
- **WHEN** coding is opened after a sealed probe
- **THEN** its counters equal the seal's, the journal begins with the sealed bytes and gains exactly one `coding_handoff` record

### Requirement: The seal must match its journal
A handoff MUST be refused when the journal's digest or record count differs from the seal (`journal_digest_mismatch`, `journal_record_count_mismatch`), or a sealed field disagrees with the journal, the journal has a halt or a live admission lacks its bindings (`probe_seal_not_journaled`).

Evidence: src/pilot_capture.rs `verify_seal_against_journal` · src/pilot_capture.rs (tests)::live_probe_seal_requires_chained_authority_and_run_binding

#### Scenario: Seal with an extended deadline
- **WHEN** the presented seal's paid-phase deadline is later than the one the journal recorded
- **THEN** the handoff is refused with `probe_seal_not_journaled`

### Requirement: A refused handoff leaves the sealed journal unchanged
A refused coding handoff, including a refused credential, MUST leave the sealed journal's bytes as they were, apart from a credential-refusal `halt` record, and MUST prevent any continuation.

Evidence: src/pilot_capture.rs `CaptureSession::open_after_probe` · tests/pilot_capture.rs::coding_credential_refusal_preserves_the_seal_and_prevents_continuation

#### Scenario: Credential refused at handoff
- **WHEN** coding is opened after a sealed probe with a malformed credential
- **THEN** the journal is the sealed bytes plus one `halt` record and no coding slot can run

### Requirement: The handoff must use the sealed run directory
A handoff MUST be refused with `probe_run_dir_mismatch` when the declared or authorized run directory is not the sealed one, leaving the sealed journal's bytes unchanged and sending nothing.

Evidence: src/pilot_capture.rs `check_handoff_run_dir` · tests/pilot_capture.rs::authority_handoff_path_mismatch_preserves_sealed_bytes_and_requests

#### Scenario: Coding names another run directory
- **WHEN** the coding admission's run directory differs from the sealed probe's
- **THEN** the handoff is refused with `probe_run_dir_mismatch` and the sealed journal is unchanged

### Requirement: Handoff refusals for time, reboot and identity
A handoff MUST be refused when the seal's kind, contract, host or bridge is not current or it has an outstanding reservation (`probe_seal_invalid`), after a reboot (`probe_seal_boot_changed`), with a clock before the probe (`probe_seal_clock_mismatch`) or after the paid phase (`paid_wall_exhausted`).

Evidence: src/pilot_capture.rs `CaptureSession::open_after_probe` · src/pilot_capture.rs (tests)::continuous_clock_and_boot_identity_are_available; the refusals have no test found

#### Scenario: Paid phase expired
- **WHEN** `coding` is run after the sealed probe's paid-phase deadline has passed
- **THEN** it is refused with class `deadline` and code `paid_wall_exhausted`

### Requirement: Coding compatibility evidence must be this probe
A coding admission MUST cite a live probe seal as compatibility evidence, and the handoff MUST be refused with `compatibility_evidence_not_this_probe` when that seal is not the probe being continued.

Evidence: src/pilot_capture.rs `validate_live`, `CaptureSession::open_after_probe` · no test found

#### Scenario: Another probe's seal
- **WHEN** coding cites one probe's seal as compatibility evidence while continuing another probe
- **THEN** the handoff is refused with `compatibility_evidence_not_this_probe`

### Requirement: Candidates are checked outside the model's reach
After each coding slot that did not halt, the capture SHALL copy the stopped candidate's sources and the pinned oracle into a fresh private checker root under `checks` and run the fixed four-step recipe (two library compiles, oracle compile, oracle run) with the pinned compiler, stopping at the first failing step.

Evidence: src/pilot_capture/apparatus.rs `run_independent_check` · src/pilot_capture/apparatus.rs (tests)::checker_real_step_preserves_complete_stderr_and_ordinary_nonzero

#### Scenario: Candidate that does not compile
- **WHEN** a coding slot's candidate fails its first compile step
- **THEN** the receipt holds that one step with its non-zero exit and its retained standard error, and no later step ran

### Requirement: Checker diagnostics are kept privately
Each checker step's complete standard error SHALL be kept as a private file of at most 1 MiB and its standard output hashed, and the check receipt SHALL be written as a private file beside the checker root.

Evidence: src/pilot_capture/apparatus.rs `retain_check_stderr` · src/pilot_capture/apparatus.rs (tests)::checker_stderr_retention_is_private_exact_and_exclusive; docs/validation.md "Pilot checker provenance and retained diagnostics — 2026-11-11"

#### Scenario: A failing compile
- **WHEN** a compile step exits non-zero
- **THEN** its whole standard error is kept in a private file the receipt names

### Requirement: Checker steps are sandboxed and share one deadline
Each checker step SHALL run through `sandbox-exec` with a profile that denies network access and the real home and allows reading and writing only the checker root, with a fixed minimal environment holding no credential. All four steps share a 60-second limit.

Evidence: src/pilot_capture/apparatus.rs `run_check_step` · src/pilot_capture/apparatus.rs (tests)::checker_policy_denies_network_and_home_but_allows_its_root, ::privacy_actual_checker_steps_create_private_rlib_and_executable

#### Scenario: Checker profile
- **WHEN** the checker's sandbox profile is generated for a checker root
- **THEN** it denies network access and the home directory and allows only that root

### Requirement: A checker capture failure is not a failing check
Output beyond the bound, a read error or a child still holding the pipe at the deadline MUST be reported as a capture failure, not as a failing check, and the step's process group is cleaned up.

Evidence: src/pilot_capture/apparatus.rs `run_check_step` · src/pilot_capture/apparatus.rs (tests)::checker_real_step_overflow_is_not_a_nonzero_result_and_cleans_owned_group, ::checker_real_step_deadline_covers_descendant_held_pipe_after_leader_exit

#### Scenario: Step floods its output
- **WHEN** a checker step writes more than the bound to standard error
- **THEN** the check reports a capture failure and no fail outcome

### Requirement: A slot is sealed only from a verified check receipt
The session SHALL seal a coding slot as pass or fail only from an independent check receipt, never running the checker or trusting the model. The receipt MUST name the awaiting slot and its exact candidate inventory, the pinned oracle and compiler, and a canonical private checker root outside the run and workspaces.

Evidence: src/pilot_capture.rs `Inner::seal_slot` · src/pilot_capture.rs (tests)::checker_receipt_root_requires_canonical_private_directory_identity

#### Scenario: Receipt for another slot
- **WHEN** a check receipt names a slot other than the one awaiting its check
- **THEN** sealing is refused, the run halts and no outcome is recorded

### Requirement: A check receipt must show the exact checker environment
A check receipt MUST record the exact environment, sandbox profile and executable observations of the fixed recipe; a receipt without them is not accepted.

Evidence: src/pilot_capture.rs `IndependentCheckReceipt` · src/pilot_capture.rs (tests)::checker_receipt_metadata_requires_exact_environment_profile_and_executable_observations, ::checker_receipt_schema_does_not_default_new_required_provenance

#### Scenario: Environment differs
- **WHEN** a check receipt records an environment other than the fixed minimal one
- **THEN** sealing is refused and the run halts

### Requirement: Pass and fail follow the recipe exactly
A slot SHALL pass only when all four steps exited zero and the oracle ran the checker its compile step built and printed the pinned completion output; it SHALL fail only when the recipe stopped at a non-zero step.

Evidence: src/pilot_capture.rs `Inner::seal_slot` · tests/pilot_capture.rs::coding_slot_tool_followup_seal_and_order, ::oracle_zero_exit_without_exact_completion_is_a_terminal_provenance_fault, ::oracle_executed_checker_must_match_the_compiled_checker

#### Scenario: Receipt stops at a failing step
- **WHEN** a receipt holds one step that exited 1
- **THEN** the slot is sealed with outcome `fail` and the run continues

### Requirement: Any other receipt is a provenance fault
Any other receipt MUST be a provenance fault: journaled as `check_refused` with its digest, the run halts, no outcome is recorded. Early-ending all-success receipts are `check_steps_truncated`; receipts whose arguments differ from the recipe are `check_recipe_mismatch`.

Evidence: src/pilot_capture.rs `Inner::seal_slot` · tests/pilot_capture.rs::truncated_all_success_check_receipt_is_a_provenance_fault, ::checker_stderr_tampering_is_terminal_before_another_fixture_request

#### Scenario: Receipt shortened without a failure
- **WHEN** a receipt holds two successful steps and nothing else
- **THEN** sealing is refused with class `checker_provenance` and code `check_steps_truncated`, the run halts and the remaining slots stay `not_started`

### Requirement: Checker artifacts must be the exact named outputs
A pass MUST rest on the exact named checker artifact, and a bound success SHALL stay distinct from an observed non-zero exit.

Evidence: src/pilot_capture.rs `Inner::seal_slot` · tests/pilot_capture.rs::oracle_successful_steps_require_the_exact_named_artifact, ::oracle_bound_success_and_observed_nonzero_keep_distinct_outcomes

#### Scenario: Successful steps without the named artifact
- **WHEN** a receipt reports successful compile steps but not the named checker artifact
- **THEN** sealing is refused, the run halts and no outcome is recorded

### Requirement: Checker artifacts must keep owner-only modes
A check receipt whose checker-owned artifact is not private MUST NOT seal a pass or an ordinary fail; the run halts with one `halt` record, no `slot_sealed` record and the artifact's bytes unchanged.

Evidence: src/pilot_capture.rs `Inner::seal_slot` · src/pilot_capture.rs (tests)::privacy_checker_owned_artifact_modes_cannot_seal_as_pass_or_ordinary_fail

#### Scenario: Group-readable checker artifact
- **WHEN** the receipt's compiled artifact has mode 0640
- **THEN** the run halts, no slot is sealed and the artifact is unchanged

### Requirement: The coding report keeps every planned slot
`coding` SHALL write `coding-report.json` privately to the run directory and print its path. It SHALL hold one row per planned slot, unstarted ones included, with state, disposition, check result, generation and tool counts, tokens where complete, cost and wall time, plus the run's receipt.

Evidence: src/pilot_capture/apparatus.rs `slot_row` · src/bin/foundry_pilot_capture.rs (restore_tests)::privacy_cli_report_publication_requires_a_real_write_and_preserves_finished_history

#### Scenario: Run halts before the first coding slot
- **WHEN** `coding` halts while restoring the first workspace
- **THEN** `coding-report.json` lists all eight slots as `not_started`
- **AND** the journal still begins with the sealed probe's bytes and no HTTP request was added

### Requirement: The coding report summarizes pairs and arms
The report SHALL give one row per pair with each arm's pass or fail and their difference only when both arms were checked, and per-arm counts of checked and passed slots with the median and range of wall time and tokens. Once the run halts, no further slot is started.

Evidence: src/pilot_capture/apparatus.rs `summarize` · src/pilot_capture/apparatus.rs (tests)::slot_ids_map_to_pairs_and_arms, ::spreads_report_medians_and_ranges, ::oracle_checker_chain_error_halts_before_any_later_slot

#### Scenario: Halted before any check
- **WHEN** the run halts before any coding slot is checked
- **THEN** every pair is marked not valid and each arm reports zero checked slots

### Requirement: The coding command's exit status
The helper SHALL exit 0 when the coding run did not halt, 1 when the report was written for a halted run, and 2 when the report could not be written.

Evidence: src/bin/foundry_pilot_capture.rs `coding_session`, `publish_coding_report` · src/bin/foundry_pilot_capture.rs (restore_tests)::coding_restore_failure_after_fixture_probe_retains_all_rows_and_fails_cli

#### Scenario: Halted run with a report
- **WHEN** `coding` halts while restoring the first workspace and the report is written
- **THEN** the helper exits with status 1

### Requirement: The report states its claim ceiling
The coding report SHALL carry a fixed `claim_ceiling` stating that it is descriptive only and makes no significance, interval, noninferiority, causal savings, generalization, acceptance, default-promotion or invoiced-cost claim.

Evidence: src/pilot_capture/apparatus.rs `summarize` · src/bin/foundry_pilot_capture.rs (restore_tests)::coding_restore_failure_after_fixture_probe_retains_all_rows_and_fails_cli

#### Scenario: Reading the report's claim ceiling
- **WHEN** an operator opens a `coding-report.json`
- **THEN** its `claim_ceiling` field states that the report is descriptive only and lists the claims it does not make

### Requirement: Evidence scope
A run's output SHALL describe that run only. Usage is the capture's own observation and costs use frozen budget rates; no receipt or report is an invoice or an authorization. Verification results MUST NOT be presented as provider results or live compatibility evidence, and nothing here trains a model or grants rights over task data.

Evidence: src/pilot_capture.rs `validate_live` · docs/validation.md "Paid transport probe and bounded coding pilot — 2026-11-06"

#### Scenario: A verification seal as compatibility evidence
- **WHEN** a live admission cites a probe seal made in verification mode as compatibility evidence
- **THEN** admission is refused

### Requirement: Startup observation never admits a generation
The library SHALL offer a startup observation that runs a separately pinned diagnostic host under a profile killing it on any network use, journaling network attempts as refused and reported startup components as retired. It builds no provider transport, permit or counter; the helper has no command for it.

Evidence: src/pilot_capture/startup.rs `CaptureSession::observe_startup` · src/pilot_capture/host.rs (tests)::startup_observation_policy_suffix_is_fatal_network_denial_with_syslog_carve_out

#### Scenario: Complete observation
- **WHEN** a startup observation receives every expected report
- **THEN** the journal contains no ready, prompt, permit or provider-attempt record

### Requirement: A startup observation always ends in a refusal
Even when every expected report arrives, a startup observation MUST end with a `halt` record of code `startup_inventory_unqualified` naming the observed journal prefix's digest; its result is a refusal receipt, never a seal.

Evidence: src/pilot_capture/startup.rs `record_inventory_hold` · src/pilot_capture/startup.rs (tests)::inventory_hold_refuses_uncertain_journal_prefixes, tests/pilot_capture.rs::source_startup_refusal_is_durable_and_incomplete_inventory_never_admits (ignored)

#### Scenario: Last records of an observation
- **WHEN** a startup observation ends
- **THEN** its journal ends with a `halt` record of code `startup_inventory_unqualified` followed by the host's exit record

### Requirement: A startup network attempt ends the host
Under the startup profile any network use SHALL end the host, and the observation MUST then fail closed rather than return its refusal receipt.

Evidence: src/pilot_capture/host.rs `STARTUP_OBSERVATION_POLICY_SUFFIX` · tests/pilot_capture.rs::source_startup_signal_listener_fails_closed (ignored by default; needs the diagnostic host)

#### Scenario: Inspector listener at startup
- **WHEN** the startup host tries to open a loopback listener
- **THEN** the host ends and the observation fails instead of returning a receipt

### Requirement: Startup observation bounds and strict reports
A startup observation SHALL allow at most 20 attempts and 30 seconds. A report out of order, an attempt outside the frozen routes, a truncated or stale startup frame, a failed journal append or an unclean host shutdown MUST be an error.

Evidence: src/pilot_capture/startup.rs `ObservedOwners` · src/pilot_capture/startup.rs (tests)::startup_owner_order_rejects_duplicates_and_attempts_after_settlement, ::startup_shutdown_requires_both_clean_stream_ends, ::startup_routes_and_attempt_ids_fail_closed

#### Scenario: A twenty-first attempt
- **WHEN** the host reports a twenty-first network attempt during startup
- **THEN** the observation fails with an error
