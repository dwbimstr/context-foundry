# worker-isolation Specification

## Purpose
Foundry never loads a model inside the process that owns the project store. Embedding, local generation and learning each run in a separate helper process, and this capability describes how those helpers are started, what they are denied, how their memory, CPU, output and lifetime are bounded, and how they are stopped. It also covers the optional memory and CPU admission policy shared by the model helpers of one MCP server, and the limits of what Foundry calls isolation. History and rationale: [009 optional semantic retrieval](../../../specs/009-optional-semantic-retrieval/spec.md), [010 source-bound derived knowledge](../../../specs/010-source-bound-derived-knowledge/spec.md), [013 owned learning](../../../specs/013-owned-learning/spec.md) and its [learning-loop contract](../../../specs/013-owned-learning/contracts/learning-loop.md), and the [deployment guide](../../../docs/deployment.md#isolation-is-an-enforced-profile).

Terms used below. A *worker* is one of the helper processes: the *embedding worker* (turns text into vectors for semantic retrieval), the *generation worker* (writes derived briefs with a local model) and the *learning worker* (trains or serves the research routing policy). The *owner* is the Foundry process that started a worker: a CLI command or the MCP server. The *supervisor* is the code in the owner that launches, watches and stops a worker. A *profile* is the file that names a worker executable, its SHA-256 and its limits. The *scratch root* is the one directory a worker may write, and a *run directory* is the private directory one launch creates under it. The *liveness pipe* is a pipe whose write end the owner keeps open; when it closes, the worker knows its owner is gone. A *ceiling* is a configured maximum. A limit is *hard* when the operating system enforces it and *supervised* when the owner measures the worker and stops it after a breach. *Development isolation* is the owner-authorized, ad-hoc-signed isolation profile used today; it is not a production isolation claim.

## Requirements

### Requirement: Workers start only under explicit development isolation
The embedding worker and the learning worker SHALL start only when the caller passes `--development-isolation`. Without the flag the start MUST be refused with `isolation_unavailable` before any worker process is created, and the refusal MUST NOT be replaced by running the model unconfined.

Evidence: `src/neural/supervisor.rs` `acquire_until`, `src/learning/train.rs` `train` · `tests/embed_worker.rs::without_the_development_flag_admission_is_isolation_unavailable`, `tests/learning_worker.rs::without_development_isolation_training_is_isolation_unavailable`

#### Scenario: Training without the flag
- **WHEN** `foundry learning train --input MANIFEST --policy POLICY --out DIR` is run without `--development-isolation`
- **THEN** the command exits with status 2 and error code `isolation_unavailable`
- **AND** the output directory is not created

#### Scenario: Embedding without the flag
- **WHEN** `foundry semantic prepare --profile FILE --budget-seconds N` is run without `--development-isolation`
- **THEN** preparation fails with `isolation_unavailable` and `foundry semantic status` records the worker as `refused` with that code

### Requirement: The development-isolation flag needs a worker to isolate
`--development-isolation` SHALL be refused, before anything is launched or configured, unless the same command also selects a worker it admits: on `foundry mcp` a `--semantic-profile`, `--decision-semantic-profile` or `--policy-config`; on `foundry context` a `--semantic-profile` or `--policy-config`; on `foundry search` a `--semantic-profile`; on `foundry bootstrap` a `--semantic-budget-seconds`; on `foundry connect` a semantic or decision semantic profile. A knowledge profile alone does not satisfy it, because the local generation worker is admitted by its own profile field `development: true`, not by this flag.

Evidence: `src/adapter_cli.rs` `AdapterCommand::Mcp` argument group `isolated_workers`, `src/cli.rs` `Command::Context` argument group `isolated_workers`, `src/bootstrap.rs` `launch_args` · `tests/mcp.rs::connect_forwards_profiles_without_loading_or_maintaining` (the `connect` path); no test found for the `mcp`, `context`, `search` and `bootstrap` argument rules

#### Scenario: Flag alone on connect
- **WHEN** `foundry connect --host omp --root ROOT --print-config --development-isolation` is run with no semantic profile
- **THEN** the command exits unsuccessfully and writes no configuration

#### Scenario: Flag with only a knowledge profile on connect
- **WHEN** `foundry connect` is given `--knowledge-profile FILE --development-isolation` and no semantic profile
- **THEN** the command exits unsuccessfully and prints no launch configuration

### Requirement: The policy worker is refused without development isolation
When a policy configuration is supplied without `--development-isolation`, the owner MUST NOT start the learning worker. It SHALL report the policy as `unavailable` with reason `isolation_unavailable` and keep its deterministic routing. A build or platform that cannot run the worker's isolation profile reports the same way.

Evidence: `src/policy.rs` `Policy::start` · `tests/policy.rs::invalid_configs_and_failed_starts_keep_deterministic_routing`

#### Scenario: Policy configuration without the flag
- **WHEN** an owner is started with `--policy-config FILE` and no `--development-isolation`, and a client asks for context with automatic routing
- **THEN** the policy status shows state `unavailable` and reason `isolation_unavailable`
- **AND** the response is routed with `fallback:policy_unavailable`

### Requirement: A generation worker must declare development admission and an enforceable profile
A local generation profile (the `local` object of a knowledge profile) SHALL be accepted only with `development: true`, an absolute worker executable and model path, a 64-hex executable SHA-256 and limits inside their ranges (1 to 64 threads, 128 MiB to 128 GiB of memory, 1 to 86400 CPU seconds, 1 to 300 load seconds, 1 to 300 idle seconds); anything else MUST be refused with `knowledge_profile_invalid`. Foundry SHALL then launch the worker only where it can enforce the selected memory mode: `hard_address_space` with the CPU device on Linux, `supervised_footprint` on macOS. Any other combination MUST be refused with `knowledge_isolation_unavailable` before the worker or model file is read; there is no unconfined fallback.

Evidence: `src/knowledge/local/mod.rs` `Config::validate`, `Config::platform` · `tests/knowledge.rs::local_unsupported_gpu_and_memory_profiles_refuse_without_loading_artifacts` (Linux-only); `knowledge_profile_invalid` range and admission refusals: no test found

#### Scenario: Unsupported device on Linux
- **WHEN** `foundry knowledge prepare --profile FILE` is run on Linux with a local profile whose device is `metal`
- **THEN** the affected nodes are reported with reason `knowledge_isolation_unavailable`
- **AND** the worker observation shows zero launches and zero verified bytes

### Requirement: The worker executable is verified before every launch
Before launching a worker the supervisor SHALL compute the SHA-256 of the worker executable and compare it with the profile. A mismatch MUST be refused before any process starts: `profile_invalid` for the embedding and learning workers, `knowledge_artifact_invalid` for the generation worker.

Evidence: `src/neural/supervisor.rs` `WorkerProvider::launch_with`, `src/learning/supervisor.rs` `spawn`, `src/knowledge/local/supervisor.rs` `snapshot` · `tests/embed_worker.rs::executable_hash_mismatch_is_refused_before_launch`, `tests/knowledge.rs::local_worker_memory_limit_and_invalid_artifacts_preserve_pending_work` (Linux-only); learning worker mismatch: no test found

#### Scenario: Embedding worker executable changed
- **WHEN** the profile's `worker.executable_sha256` does not match the bundle's executable and a command needs the worker
- **THEN** the start fails with `profile_invalid` naming the SHA-256 mismatch and no worker process runs

### Requirement: The embedding worker loads only verified, single-file model artifacts
The supervisor and the embedding worker SHALL both refuse, before any model is loaded, a profile whose function descriptor (the profile section that fixes everything that changes a vector) claims a recipe the worker does not implement or omits a file the worker reads from its verified inventory. The worker MUST also refuse a model file that is split into several shards, because the other shards were never hashed.

Evidence: `src/neural/worker_runtime.rs` `check_real_descriptor`, `refuse_split_gguf` · `tests/embed_worker.rs::the_supervisor_refuses_a_foreign_adapter_recipe_before_launching_anything`, `::every_file_the_worker_reads_must_be_in_the_verified_inventory`, `::the_real_worker_refuses_a_split_gguf_before_loading` (needs the `embed-worker` build feature)

#### Scenario: Tokenizer missing from the inventory
- **WHEN** a profile's descriptor no longer lists `tokenizer.json` among its hashed files and a command needs the worker
- **THEN** the start fails with `profile_invalid` naming that file
- **AND** the scratch root is not created

#### Scenario: Split model file
- **WHEN** the embedding worker is given a model file whose header declares two shards
- **THEN** the worker answers `load_failed` naming `split.count` and exits without loading the model

### Requirement: Embedding and learning workers start with a clean environment
The embedding and learning workers SHALL be started with the inherited environment cleared. They receive only `PATH` (`/usr/bin:/bin`), `HOME` and `TMPDIR` inside their run directory, and for the learning worker `OMP_NUM_THREADS`. The run directory is their working directory. No credential, proxy or agent-socket variable of the owner reaches them.

Evidence: `src/neural/supervisor.rs` `jailed_command`, `src/learning/supervisor.rs` `spawn` · `tests/learning_worker.rs::the_worker_inherits_no_environment_or_descriptors_and_cannot_spawn`

#### Scenario: Environment seen by a training worker
- **WHEN** `foundry learning train ... --development-isolation` runs a worker that reports its environment
- **THEN** the reported variable names are exactly `HOME`, `OMP_NUM_THREADS`, `PATH` and `TMPDIR`, apart from names macOS itself injects
- **AND** the reported working directory lies under the profile's scratch root

### Requirement: Embedding and learning workers inherit no stray descriptors
Before the worker executable runs, the supervisor SHALL close every inheritable file descriptor beyond standard input, output and error, except the liveness pipe and, for the embedding worker, the already verified model file.

Evidence: `src/neural/supervisor.rs` `child_setup_with_fds` · `tests/learning_worker.rs::the_worker_inherits_no_environment_or_descriptors_and_cannot_spawn`

#### Scenario: A descriptor left open by the owner
- **WHEN** the owner holds an extra inheritable descriptor while it starts a training worker
- **THEN** the worker reports only three descriptors beyond standard input, output and error: the liveness pipe and two it opened itself

### Requirement: Embedding and learning workers cannot create processes
On macOS the supervisor SHALL set the soft and hard process-count limit to zero before the worker executable runs, so the worker can create threads but no child process. On Linux the embedding worker MUST install a system-call filter that denies process creation while still allowing threads.

Evidence: `src/neural/supervisor.rs` `child_setup_with_fds`, `src/knowledge/local/resources.rs` `install_cpu` · `tests/learning_worker.rs::the_worker_inherits_no_environment_or_descriptors_and_cannot_spawn`, `tests/embed_linux.rs::supervised_linux_worker_enforces_isolation_and_serves_then_reaps`

#### Scenario: Worker tries to spawn on macOS
- **WHEN** a training worker attempts to start a child process
- **THEN** the attempt fails with `EAGAIN` and the worker reports a process-count limit of 0

### Requirement: The Linux embedding worker confines itself before loading the model
On Linux the embedding worker SHALL, before it loads the model, pin itself to at most the profile's CPU thread count, set hard address-space and CPU-time limits from the profile, forbid new privileges and install a system-call filter that denies opening paths, creating sockets and creating processes. It reads the model only through the read-only descriptor the supervisor passed. If any of this cannot be applied, the worker MUST exit instead of serving.

Evidence: `src/neural/worker_runtime.rs` `serve`, `src/knowledge/local/resources.rs` `install_cpu` · `tests/embed_linux.rs::supervised_linux_worker_enforces_isolation_and_serves_then_reaps`

#### Scenario: Probing the confined worker
- **WHEN** a Linux embedding worker is started with a probe that tries to open a file, create a socket and fork, and checks its own limits
- **THEN** all three attempts are denied, the limits equal the profile's, and the worker still returns finite vectors

### Requirement: On macOS the embedding and learning workers are confined by their signed development bundle
On macOS the embedding and learning workers SHALL run from an App Sandbox bundle that `scripts/embed-worker-bundle.sh` or `scripts/learn-worker-bundle.sh` builds and signs ad hoc from the worker profile. The bundle grants read-only access to exactly the model directory (embedding, plus each `--extra-read` directory) or the checkpoint and LibTorch library directories (learning), read-write access to exactly the scratch root, and no network. The supervisor does not create or inspect this sandbox at launch: it relies on the bundle by pinning the signed executable's SHA-256 in the profile. This is a development profile, not a distributed or production isolation package.

Evidence: `scripts/embed-worker-bundle.sh`, `scripts/learn-worker-bundle.sh`, `src/neural/supervisor.rs` `WorkerProvider::launch_with` · `tests/embed_worker.rs::dev_sandbox_negative_probes`, `tests/learning_worker.rs::dev_learn_sandbox_negative_probes` (both ignored; they need a built bundle); `docs/validation.md` "009 T001 semantic preparation and supervised worker — 2026-10-05" (sandbox negative probes) and "Measurement phase — 2026-10-06" (signed-bundle negative probes)

#### Scenario: Probing the sandboxed embedding bundle
- **WHEN** the signed embedding bundle, started with the supervisor's own child setup, tries to read or write a file outside its grants, read the project store, or write into the model directory
- **THEN** each attempt is denied with `EPERM` or `EACCES`
- **AND** reading a model file and writing under the scratch root still succeed

### Requirement: Each launch gets a private run directory that is removed afterwards
For an embedding or learning worker the supervisor SHALL create a run directory named `w-<owner pid>-<nanoseconds>` with a `tmp` directory inside it under the profile's scratch root. The scratch root (when the supervisor creates it), the run directory and its `tmp` MUST have mode 0700 whatever the caller's umask. The run directory MUST be removed only after the worker process is gone; the scratch root stays.

Evidence: `src/neural/supervisor.rs` `prepare_run_scratch_at`, `WorkerProvider::shutdown` · `tests/embed_worker.rs::the_scratch_root_and_run_directories_are_owner_private_whatever_the_umask`

#### Scenario: Launch under a wide-open umask
- **WHEN** an embedding worker is started with umask 0 and a scratch root that does not exist yet
- **THEN** the scratch root, the one run directory and its `tmp` all have mode 0700
- **AND** after the worker is stopped the scratch root is empty and still exists

### Requirement: An unsafe scratch root is refused before anything starts
The supervisor MUST refuse with `isolation_unavailable` a scratch root that is a symbolic link, is not a directory, is owned by another user, is writable by group or others, or whose parent directory does not exist. Nothing is created and no worker starts.

Evidence: `src/neural/supervisor.rs` `prepare_run_scratch_at` · `tests/embed_worker.rs::an_unsafe_scratch_root_is_refused_before_anything_starts`

#### Scenario: Group-writable scratch root
- **WHEN** the profile's scratch root exists with mode 0770 and a command needs the worker
- **THEN** the start fails with `isolation_unavailable` naming the scratch root and no worker process is started

#### Scenario: Scratch root without a parent
- **WHEN** the profile's scratch root lies under a directory that does not exist
- **THEN** the start fails with `isolation_unavailable` and the missing parent is not created

### Requirement: The scratch root may not overlap a read-only grant
A profile whose scratch root equals, contains or lies inside a directory the worker may only read (the model directory for the embedding worker; the checkpoint and library directories for the learning worker) MUST be refused with `profile_invalid`, with symbolic links resolved first, and nothing may be created inside the read-only tree. The embedding bundle script `scripts/embed-worker-bundle.sh` MUST likewise refuse to sign a bundle whose scratch root overlaps any read-only grant, including each `--extra-read` directory.

Evidence: `src/neural/profile.rs` `check_scratch_disjoint`, `src/learning/profile.rs` `check_scratch_disjoint`, `scripts/embed-worker-bundle.sh` · `tests/embed_worker.rs::the_scratch_root_may_not_overlap_any_read_only_grant`, `::the_bundle_script_refuses_a_scratch_grant_overlapping_an_extra_read`; learning profile overlap: no test found

#### Scenario: Scratch root reached through an alias of the model directory
- **WHEN** the scratch root is a not-yet-existing directory beneath a chain of symbolic links that resolves into the model directory
- **THEN** the start fails with `profile_invalid` naming the overlap, nothing is created in the model directory and no worker starts

#### Scenario: Bundle script with an overlapping extra read
- **WHEN** `scripts/embed-worker-bundle.sh` is run with an `--extra-read` directory equal to, above or below the profile's scratch root
- **THEN** the script exits with status 66 and writes no bundle

### Requirement: Files a worker creates in its scratch are owner-only
The supervisor SHALL set the file-creation mask to 0077 in the worker process only, so files the worker creates with ordinary defaults are readable and writable by the owner alone. The owner's own mask and its existing files MUST stay unchanged.

Evidence: `src/neural/supervisor.rs` `child_setup_with_fds` · `tests/embed_worker.rs::worker_created_scratch_files_are_private_without_changing_the_caller_mask`; `docs/validation.md` "Worker scratch creation defaults — 2026-11-13"

#### Scenario: Caller with a permissive mask
- **WHEN** an owner running with umask 0000 or 0022 starts an embedding worker that writes files in its run directory
- **THEN** those files have mode 0600
- **AND** a file the owner created keeps the mode its own mask gave it

### Requirement: A launch reclaims run directories that dead owners left behind
Before creating its own run directory, a launch SHALL remove each entry under the scratch root that is a real directory owned by the current user, is named exactly `w-<pid>-<nanoseconds>`, and whose pid names no process. It MUST NOT touch anything else: a live owner's run directory, any other name, a regular file, or a symbolic link and its target.

Evidence: `src/neural/supervisor.rs` `reclaim_dead_runs`, `run_owner_pid` · `tests/embed_worker.rs::a_launch_reclaims_run_directories_of_dead_owners_and_nothing_else`, `tests/learning_worker.rs::a_training_run_reclaims_the_scratch_run_directory_of_a_dead_owner`, `src/neural/supervisor.rs::only_exact_run_directory_names_carry_an_owner_pid`

#### Scenario: Training after a killed owner
- **WHEN** `foundry learning train ... --development-isolation` completes under a scratch root that holds one run directory of a dead process and one of a live process
- **THEN** only the live process's run directory remains under the scratch root

#### Scenario: Look-alike entries
- **WHEN** the scratch root also holds directories named `w-<pid>`, `w-0<pid>-1` and `x-<pid>-1`, a regular file named like a run directory and a symbolic link named like a run directory
- **THEN** a launch leaves all of them, and the link's target, unchanged

### Requirement: Reclamation never removes a directory it did not validate
A dead run directory SHALL first be renamed to a quarantine name `.reclaim-<pid>-<nanoseconds>` and removed only when the renamed entry is the very directory that was validated. If something else took the name meanwhile, it gets its name back untouched. An entry that cannot be given back, or whose removal stopped, MUST stay under its quarantine name, be reported on standard error, and never be removed by a later launch.

Evidence: `src/neural/supervisor.rs` `reclaim_dead_runs`, `claim_name`, `left_behind` · `tests/embed_worker.rs::a_dead_run_replaced_after_validation_is_never_removed`, `::a_claim_that_cannot_be_given_back_is_never_removed`

#### Scenario: Directory swapped after validation
- **WHEN** a validated dead run directory is replaced under the same name by another directory before the launch claims it
- **THEN** the replacement keeps its name and contents and the launch still starts its worker

#### Scenario: Quarantined entry from an earlier launch
- **WHEN** a later launch finds a `.reclaim-<pid>-<nanoseconds>` entry, even one whose pid names no process
- **THEN** the entry and its contents are left in place

### Requirement: A stopped launch starts nothing
Reclamation and launch SHALL run under the caller's deadline and cancellation, checked before every filesystem step and again immediately before the worker is started. A launch that is stopped MUST start no worker, create no run directory and leave unreclaimed directories for a later launch. A caller that is already cancelled or past its deadline gets `cancelled` or a timeout before anything is spawned.

Evidence: `src/neural/supervisor.rs` `prepare_run_scratch_at`, `entries_under`, `WorkerProvider::launch_with` · `tests/embed_worker.rs::a_launch_stopped_during_reclamation_leaves_the_rest_and_starts_nothing`, `::a_launch_cancelled_while_listing_the_scratch_root_stops_at_that_step`, `::a_launch_cancelled_while_listing_a_claimed_run_stops_at_that_step`, `::acquire_until_refuses_a_stopped_caller_before_spawning_anything`

#### Scenario: Cancelled during reclamation
- **WHEN** a launch is cancelled while it is reclaiming two dead run directories
- **THEN** the launch fails with `cancelled`, both directories still hold their files, no run directory was created and no worker process ran

### Requirement: One time bound covers the whole embedding worker start
Verification, launch, the first exchange and the model load of an embedding worker SHALL together take no longer than the earlier of the caller's deadline and the profile's `load_timeout_seconds`. When the bound passes or the caller cancels, the start MUST fail with a timeout or `cancelled`, and the half-started worker MUST be stopped and gone before the failure is returned. A readiness message that arrives after the bound MUST NOT be accepted.

Evidence: `src/neural/supervisor.rs` `WorkerProvider::launch_with` · `tests/embed_worker.rs::load_deadline_expires_and_the_worker_is_stopped`, `::acquire_until_stops_a_slow_starting_worker_at_the_control_deadline`, `::cancellation_aborts_a_starting_worker_promptly`, `::the_profile_load_timeout_bounds_verification_from_the_entry_of_the_acquisition`, `::a_ready_crossing_the_deadline_inside_one_receive_slice_is_never_accepted`, `::a_ready_crossing_a_cancellation_inside_one_receive_slice_is_discarded`, `::verifying_a_large_artifact_stops_at_the_control_deadline`, `::cancelling_stops_the_verification_of_a_large_artifact`

#### Scenario: Model load slower than the profile allows
- **WHEN** a profile sets `load_timeout_seconds` to 1 and the worker needs eight seconds to load
- **THEN** the start fails with a timeout within a few seconds and the worker process is gone

#### Scenario: Readiness just after the deadline
- **WHEN** the worker reports ready a moment after the caller's deadline passed
- **THEN** the start still fails with a timeout and the worker is stopped

### Requirement: The load timeout is capped
A profile whose `load_timeout_seconds` is zero or greater than 3600 MUST be refused with `profile_invalid`, for both the embedding and the learning worker.

Evidence: `src/neural/profile.rs` `SemanticProfile::validate`, `src/learning/profile.rs` `LearnProfile::validate` · `tests/embed_worker.rs::an_overlarge_load_timeout_is_refused`; learning profile cap: no test found

#### Scenario: Load timeout of 3601 seconds
- **WHEN** a semantic profile sets `load_timeout_seconds` to 3601 and a command needs the worker
- **THEN** the start fails with `profile_invalid` naming the 3600 second maximum

### Requirement: A worker ends when its owner dies
Every embedding and learning worker SHALL watch for the death of its owner from before it loads a model, through the liveness pipe and, on macOS, a process-exit notification for the owner's pid. When either reports the owner gone, during load, during a call or while blocked writing a reply, the worker MUST exit at once without cleanup, and be gone within two seconds. A worker whose parent is not the pid it was told, or that cannot set up the watch, MUST exit before serving.

Evidence: `src/neural/worker_runtime.rs` `serve`, `arm_owner_death_watcher` · `tests/embed_worker.rs::owner_death_on_liveness_pipe_eof_ends_the_worker`, `::owner_death_during_load_ends_the_worker`, `::owner_death_during_long_call_ends_the_worker`, `::owner_death_while_ipc_blocked_ends_the_worker`, `::an_owner_gone_before_the_watcher_armed_is_found_by_the_registration_itself`, `tests/learning_worker.rs::owner_death_ends_the_worker_within_two_seconds`, `tests/embed_linux.rs::owner_death_closes_linux_worker_liveness`

#### Scenario: Owner killed during a long embedding call
- **WHEN** the owner of an embedding worker is killed with SIGKILL while the worker is computing
- **THEN** the worker process is gone within two seconds

#### Scenario: Owner killed while a training worker loads
- **WHEN** the owner of a learning worker is killed while the worker is still loading its checkpoint
- **THEN** the worker process is gone within two seconds

### Requirement: The embedding worker's memory is supervised and fails closed
The supervisor SHALL repeatedly measure the embedding worker's resident memory against the profile's `memory_ceiling_bytes`. On a breach, during load or during a call, it MUST kill the worker and report `resource_limit`. If the memory of a live worker cannot be measured, the worker MUST be stopped the same way, because the ceiling can no longer be enforced.

Evidence: `src/neural/supervisor.rs` `WorkerProvider::launch_with` (memory poll), `physical_footprint` · `tests/embed_worker.rs::memory_ceiling_breach_during_load_stops_with_resource_limit`, `::memory_ceiling_breach_during_a_call_stops_with_resource_limit`, `tests/neural_retrieval.rs::a_failed_footprint_measurement_of_a_live_worker_stops_it_with_resource_limit`

#### Scenario: Breach during a call
- **WHEN** an embedding worker allocates far more than its ceiling while serving a call
- **THEN** the call fails with `resource_limit` naming the ceiling and the worker is stopped

#### Scenario: Measurement lost
- **WHEN** the memory of a live embedding worker can no longer be read during `foundry semantic prepare`
- **THEN** preparation stops with reason `resource_limit` and commits nothing from the stopped call

### Requirement: The embedding worker runs one call and never queues
The embedding worker SHALL hold one admission slot. A request that arrives while the slot is held MUST be answered `busy` at once and never queued. The slot is released only when the work has truly ended and its reply is written; a caller that stops waiting does not release it.

Evidence: `src/neural/worker_runtime.rs` `serve`, `Engine::finish_job` · `tests/embed_worker.rs::worker_admission_slot_refuses_second_embeds_and_frees_on_completion`

#### Scenario: Second request during a slow call
- **WHEN** a second embedding request reaches the worker while the first is still computing
- **THEN** the second is answered `busy` immediately, the first reply arrives only when its work ends, and a request sent after that is served

### Requirement: A caller that gives up does not free the worker early
When the caller of a document batch reaches its deadline or cancels while the batch is in the worker, the supervisor SHALL wait up to 30 seconds for the work to end and discard the reply; if the work has not ended by then it MUST stop the worker and report a timeout. When a query reaches its deadline, the supervisor SHALL return a timeout at once, leave the worker running, and answer every later call `provider_busy` until the late reply arrives and is discarded. No request is sent for a caller that already stopped waiting, and a reply that arrives after the caller stopped is never returned as success.

Evidence: `src/neural/supervisor.rs` `WorkerProvider::in_flight_grace`, `abandon_query`, `request` · `tests/embed_worker.rs::in_flight_call_gets_30s_grace_then_the_worker_is_stopped`, `::caller_timeout_waits_for_the_in_flight_reply_and_discards_it`, `::query_past_its_deadline_times_out_promptly_and_the_slot_stays_busy_until_the_late_reply`, `::a_budget_that_expires_between_busy_and_the_retry_sends_nothing_more`, `::a_reply_that_crosses_the_deadline_inside_one_receive_slice_is_discarded`

#### Scenario: Batch that never finishes
- **WHEN** a document batch's caller gives up after 300 ms and the worker would compute for a minute
- **THEN** the call fails with a timeout after about 30 seconds, the worker process is gone, and a later launch starts a new worker

#### Scenario: Query past its deadline
- **WHEN** a query's deadline passes while the worker is still computing it
- **THEN** the query fails promptly with a timeout and the next call is refused `provider_busy` until the late reply has arrived

### Requirement: Embedding replies are validated before use
The supervisor SHALL accept a reply only if it answers the current request with the expected number of vectors, the profile's dimension and finite values. A reply with the wrong count, the wrong dimension or a non-finite value MUST be refused with `provider_malformed`. A frame that is oversized or of an unexpected kind MUST end the session: the worker is stopped and later calls fail with `provider_exited`.

Evidence: `src/neural/supervisor.rs` `WorkerProvider::launch_with` (reply reader), `broken_error` · `tests/embed_worker.rs::reply_faults_are_refused_as_malformed`, `::oversize_reply_breaks_and_stops_the_worker`

#### Scenario: Non-finite vector
- **WHEN** the worker returns a vector containing a NaN
- **THEN** the call fails with `provider_malformed` and no vector is delivered

#### Scenario: Oversized reply
- **WHEN** the worker sends a reply larger than the frame limit
- **THEN** that call fails, and the following call fails with `provider_exited`

### Requirement: Model files are rechecked around every embedding call
The supervisor SHALL recheck the verified model files before and after each embedding call. If a file changed since verification, the call MUST fail and the worker MUST be stopped.

Evidence: `src/neural/supervisor.rs` `WorkerProvider::check_artifacts` · `tests/embed_linux.rs::linux_worker_rejects_changed_artifacts_and_corrupt_replies`

#### Scenario: Model file rewritten while the worker is resident
- **WHEN** the model file is overwritten after the worker started and a document batch is then requested
- **THEN** the call fails and the worker is stopped

### Requirement: The embedding worker refuses requests it cannot trust
The embedding worker MUST answer a request that names another function descriptor with `descriptor_mismatch` and a request with a token outside its vocabulary with `input_invalid`, and keep serving. It MUST answer a frame that is oversized, malformed, of the wrong protocol version or of an unexpected kind with `frame_invalid` and then exit with status 101, because the stream can no longer be trusted.

Evidence: `src/neural/worker_runtime.rs` `serve` · `tests/embed_worker.rs::worker_rejects_invalid_frames_from_the_supervisor`

#### Scenario: Stale descriptor
- **WHEN** a request carries a descriptor digest that is not the worker's
- **THEN** the worker answers `descriptor_mismatch` for that request and serves the next valid request

#### Scenario: Wrong protocol version
- **WHEN** the first frame names a protocol version the worker does not speak
- **THEN** the worker answers `frame_invalid` and exits with status 101

### Requirement: Worker chatter cannot corrupt replies and is kept bounded
The embedding and learning workers SHALL move their reply channel to a private descriptor and point standard output at standard error, so text a library prints cannot corrupt a reply. The supervisor SHALL drain the worker's standard error continuously and retain at most 64 KiB of it for diagnostics.

Evidence: `src/neural/worker_runtime.rs` `take_ipc_stdout`, `src/neural/supervisor.rs` `drain_stderr`, `keep_bounded` · `tests/embed_worker.rs::stray_stdout_writes_never_corrupt_the_frame_channel`, `::stderr_is_drained_continuously_into_a_bounded_buffer`

#### Scenario: Library prints to standard output
- **WHEN** code inside the embedding worker writes a line to standard output
- **THEN** the worker still starts and answers calls correctly, and the line appears in the retained diagnostic text

#### Scenario: Worker floods standard error
- **WHEN** the worker writes one megabyte to standard error
- **THEN** calls still succeed and at most 64 KiB is retained

### Requirement: A worker is stopped, killed if needed, and gone before it is replaced
To stop an embedding or learning worker the supervisor SHALL close the worker's input, send SIGTERM, wait up to 5 seconds, send SIGKILL if the worker is still alive, and collect its exit status. It MUST report the worker stopped only after the process is gone, MUST signal only the process it started while that process is still uncollected, and MUST NOT start a replacement before then.

Evidence: `src/neural/supervisor.rs` `terminate_and_reap`, `WorkerProvider::shutdown` · `tests/embed_worker.rs::term_ignoring_worker_is_reaped_after_the_5s_kill`, `::no_replacement_worker_before_the_old_one_disappeared`, `tests/learning_worker.rs::a_term_ignoring_hung_worker_is_killed_after_the_grace_and_reaped`

#### Scenario: Worker ignores SIGTERM
- **WHEN** an embedding worker that ignores end of input and SIGTERM is stopped
- **THEN** the stop returns after about 5 seconds and the process no longer exists

### Requirement: The generation worker runs from private verified copies
The owner SHALL copy the generation worker executable and the model file into private, unlinked, read-only snapshots while hashing them, refuse with `knowledge_artifact_invalid` a file that is empty, not a regular file, over its size bound or not matching its pinned digest, and hand the worker only those snapshots. Later changes or removal of the original paths MUST NOT affect a session that already verified them, and the snapshots are reused across worker restarts without hashing again. Verification alone starts no worker.

Evidence: `src/knowledge/local/supervisor.rs` `snapshot`, `Provider::new` · `tests/knowledge.rs::local_mcp_unloads_idle_models_and_reuses_verified_snapshots_after_edits`, `::local_artifact_failure_is_not_repeated_for_every_selected_node` (both Linux-only)

#### Scenario: Original files removed after verification
- **WHEN** the model and executable paths are deleted after an MCP server verified them, and a source edit then needs new generation
- **THEN** the server launches the worker again and completes the work, and `status` shows the same `verified_bytes` as before

### Requirement: The generation worker gets no ambient access
The generation worker SHALL be started with a cleared environment (`LANG`, `PATH`, and `HOME` and `TMPDIR` pointing at a path that does not exist), working directory `/`, and only the model snapshot, its own executable snapshot and the liveness pipe beyond its input and output pipes. Its standard error is discarded, and worker failure text MUST NOT be echoed to the caller. On Linux, before loading the model, the worker MUST confine itself so that opening a path, creating a socket, starting a process and requesting asynchronous signals to another process are all denied, while reading the model descriptor and creating threads still work.

Evidence: `src/knowledge/local/supervisor.rs` `Provider::spawn`, `child_setup`, `worker_failure`, `src/knowledge/local/resources.rs` `install` · `tests/knowledge.rs::local_worker_enforces_os_denials_and_reuses_source_bound_outputs` (Linux-only); `docs/validation.md` "Owned local generation and resource controls"

#### Scenario: Worker probes its confinement
- **WHEN** `foundry knowledge prepare --profile FILE` runs a Linux generation worker that tries to read a private file outside its grants, open a socket and execute a program
- **THEN** each attempt is denied, the model descriptor is still readable, and the run completes

### Requirement: The generation worker reports the isolation it applied
The generation worker SHALL apply its confinement before loading the model and name it in its readiness message: `linux-seccomp-fd-v1` on Linux, `macos-app-sandbox-development-v1` on macOS. The owner MUST refuse a worker whose readiness names another label or another configuration with `knowledge_provider_malformed`. A worker that cannot apply its confinement, or cannot watch its owner, MUST answer `knowledge_isolation_unavailable` and exit. On macOS the worker MUST also refuse to run as root or without network access denied by its sandbox.

Evidence: `src/knowledge/local/runtime.rs` `serve`, `src/knowledge/local/resources.rs` `install`, `src/knowledge/local/supervisor.rs` `Provider::generate_inner` · `tests/knowledge.rs::local_mcp_unloads_idle_models_and_reuses_verified_snapshots_after_edits` (Linux-only); macOS path: `docs/validation.md` "Native macOS acceptance — 2026-11-10"; refusal paths: no test found

#### Scenario: Isolation label in status
- **WHEN** a client calls `status` on a Linux MCP server after its generation worker has served calls
- **THEN** `knowledge.maintenance.local_worker.isolation` is `linux-seccomp-fd-v1`

### Requirement: The Linux generation worker carries hard operating-system limits
On Linux the generation worker SHALL run with a hard address-space limit equal to the profile's `memory_bytes`, a hard CPU-time limit equal to `cpu_seconds`, CPU affinity restricted to at most `threads` processors, no core dumps, no file writes and new privileges forbidden.

Evidence: `src/knowledge/local/resources.rs` `install_cpu` · `tests/knowledge.rs::local_mcp_reports_live_limits_and_reaps_an_inflight_worker_on_shutdown` (Linux-only)

#### Scenario: Inspecting a live worker
- **WHEN** an operator reads the process limits of the worker whose pid `status` reports while it serves a call
- **THEN** the CPU-time limit and the address-space limit equal the profile's values, one processor is allowed for a one-thread profile, and new privileges are forbidden

### Requirement: The generation worker's memory and CPU time are bounded
The owner SHALL measure the generation worker's memory while it exchanges messages and while it idles. A worker over the profile's `memory_bytes`, or stopped by its own resource monitor, MUST be killed and the call reported as `knowledge_resource_limit`; a worker whose memory cannot be measured MUST be killed with `knowledge_resource_unavailable`. A worker that exhausts its CPU-time limit is killed by the operating system and the call is reported as `knowledge_worker_exited`. In every case nothing from the call is published and the work stays pending.

Evidence: `src/knowledge/local/supervisor.rs` `Provider::exchange`, `Provider::idle` · `tests/knowledge.rs::local_worker_memory_limit_and_invalid_artifacts_preserve_pending_work`, `::local_cpu_time_limit_terminates_compute_and_keeps_generation_pending` (both Linux-only); unmeasurable memory: no test found

#### Scenario: Allocation beyond the ceiling
- **WHEN** a generation call makes the worker allocate past its memory ceiling
- **THEN** the node is reported with reason `knowledge_resource_limit` and no brief is stored

#### Scenario: CPU time exhausted
- **WHEN** a generation call spins past a one-second CPU-time limit
- **THEN** the node is reported with reason `knowledge_worker_exited` well before the call's own time limit, and no brief is stored

### Requirement: Generation worker load and calls are time-bounded and replies are checked
Starting the generation worker and loading its model SHALL take at most the profile's `load_seconds`, and each call at most the profile's call time, both also bounded by the caller's deadline and cancellation. A reply that is oversized, answers another request, or reports output or token usage beyond what was admitted MUST be refused with `knowledge_provider_malformed`. After any failed call the worker MUST be killed and collected before another may start.

Evidence: `src/knowledge/local/supervisor.rs` `Provider::generate`, `Provider::generate_inner`, `Provider::exchange`, `Worker` drop · `tests/knowledge.rs::local_worker_rejects_bad_frames_identities_and_usage_before_publication` (Linux-only)

#### Scenario: Reply for another request
- **WHEN** the worker answers with a request number that is not the one outstanding
- **THEN** the node is reported with reason `knowledge_provider_malformed`, the worker observation shows no live pid, and no brief is stored

### Requirement: The generation worker is unloaded when idle and reported in status
The owner SHALL stop a generation worker that has been idle for the profile's `idle_seconds` and keep its verified snapshots. With a local profile, the MCP `status` tool SHALL report the worker under `knowledge.maintenance.local_worker`: its `pid` (null when none is running), `launches`, `calls`, `verified_bytes`, `peak_memory_bytes`, `peak_gpu_bytes`, `isolation` and `last_stop`. Starting the server or reading status launches nothing.

Evidence: `src/knowledge/local/supervisor.rs` `Provider::idle`, `src/knowledge/local/mod.rs` `Observation`, `src/knowledge/maintenance.rs` `Maintenance::status` · `tests/knowledge.rs::local_mcp_unloads_idle_models_and_reuses_verified_snapshots_after_edits` (Linux-only)

#### Scenario: Worker idle after a pass
- **WHEN** a client polls `status` after maintenance finished a four-node pass and the idle time elapsed
- **THEN** `local_worker.pid` is null, `launches` is 1, `calls` is 4 and `last_stop` is `idle`

#### Scenario: Status before any generation
- **WHEN** a client calls `status` right after the server started with a local profile
- **THEN** `local_worker.launches` is 0

### Requirement: The generation worker never outlives its owner or a shutdown
On shutdown the owner MUST kill and collect an in-flight generation worker before it releases the store. If the owner itself dies, the worker MUST stop computing: on Linux through a parent-death signal and the liveness pipe, on macOS through the same watch the embedding worker uses. The interrupted work stays pending and a later run completes it.

Evidence: `src/knowledge/local/supervisor.rs` `Worker` drop, `child_setup`, `src/knowledge/local/runtime.rs` `arm_owner` · `tests/knowledge.rs::local_mcp_reports_live_limits_and_reaps_an_inflight_worker_on_shutdown`, `::local_owner_death_stops_the_worker_and_leaves_generation_recoverable` (both Linux-only)

#### Scenario: Server stopped during a hung call
- **WHEN** the MCP server is stopped while its generation worker hangs in a call
- **THEN** the server stops within two seconds, the worker process no longer exists, and no brief was stored

#### Scenario: Owner killed during generation
- **WHEN** `foundry knowledge prepare` is killed while its worker is computing
- **THEN** the worker stops running within two seconds, the store reopens with the work still pending, and a new run completes it

### Requirement: A training policy may not ask for more than the profile enforces
Before a learning worker is launched, the policy's requested ceilings (memory, wall-clock seconds, output bytes, CPU threads) MUST each be at most the profile's, and its requested enforcement level per resource MUST NOT exceed what the profile provides: hard for process count, CPU and output, supervised for memory. Anything more MUST be refused with `enforcement_unavailable`; the run is never started at a weaker level.

Evidence: `src/learning/profile.rs` `LearnProfile::admit`, `check_enforcement`, `PROVIDED` · `tests/learning_worker.rs::a_requested_enforcement_above_the_profile_is_refused_never_downgraded`, `src/learning/profile.rs::a_request_above_the_provided_level_is_refused_never_downgraded`; ceilings above the profile: no test found

#### Scenario: Policy asks for hard memory enforcement
- **WHEN** `foundry learning train ... --development-isolation` is run with a policy that requests `hard` memory enforcement
- **THEN** the command exits with status 2 and error code `enforcement_unavailable`, and no worker is started

### Requirement: The learning worker carries hard CPU and output limits
The supervisor SHALL give a training worker, before its executable runs, a hard CPU-time limit of the policy's wall-clock seconds multiplied by its CPU threads and a hard per-file size limit equal to the policy's output bytes, in addition to the zero process-count limit.

Evidence: `src/learning/supervisor.rs` `spawn`, `LearnWorker::launch`, `src/neural/supervisor.rs` `child_setup_limited` · `tests/learning_worker.rs::the_worker_inherits_no_environment_or_descriptors_and_cannot_spawn`

#### Scenario: Limits seen by a training worker
- **WHEN** a training worker started under a policy of 120 wall-clock seconds, 2 CPU threads and 128 MiB of output reports its limits
- **THEN** its CPU-time limit is 240 seconds, its file-size limit is 128 MiB and its process-count limit is 0

### Requirement: A learning worker that breaks a ceiling is stopped by name
The supervisor SHALL stop a training worker and fail the run with a named code when the wall clock or the load timeout expires (`worker_timeout`), its measured memory exceeds the ceiling (`memory_limit`), its memory cannot be measured (`memory_unmeasurable`), a file exceeds the per-file limit or the run directory's total exceeds the output ceiling (`output_limit`), or the CPU-time limit is exhausted (`cpu_limit`). A worker that crashes or misbehaves is `worker_failed`. The imposed stop MUST be reported in preference to the symptom it caused, and the command exits with status 1 leaving no output directory.

Evidence: `src/learning/supervisor.rs` `Limits::measure`, `LearnWorker::check_stops`, `LearnWorker::imposed_stop` · `tests/learning_worker.rs::the_wall_clock_stops_and_reaps_a_hanging_worker`, `::the_output_quota_is_enforced_per_file_and_in_total`, `::losing_the_memory_measurement_stops_the_worker_by_name`, `::a_crashing_worker_is_a_named_failure`; `memory_limit` and `cpu_limit`: no test found

#### Scenario: Worker hangs past the wall clock
- **WHEN** a training worker hangs and the policy's wall-clock seconds pass
- **THEN** the run fails with `worker_timeout` and exit status 1

#### Scenario: Memory cannot be measured
- **WHEN** the supervisor can no longer read the memory of a live training worker
- **THEN** `foundry learning train` exits with status 1 and error code `memory_unmeasurable`, and nothing is left at the output path

#### Scenario: Output over the ceiling
- **WHEN** a training worker writes one file larger than the output ceiling, or many small files whose total exceeds it
- **THEN** the run fails with `output_limit`

### Requirement: Learning worker replies must answer exactly the request that was sent
Every reply from the learning worker MUST carry the outstanding request's number and the identity the owner holds for the loaded model. A reply with another number, a duplicate, an unsolicited message, a different identity or a result computed on another input MUST stop the worker with `worker_failed`, and nothing the worker produced is used. A reply that arrives after the wall clock, the load timeout or the caller's cancellation MUST be refused, not consumed.

Evidence: `src/learning/supervisor.rs` `LearnWorker::request`, `check_input` · `tests/learning_worker.rs::duplicate_stale_or_drifted_replies_are_terminal`, `::a_valid_final_saved_reply_after_the_wall_clock_is_refused`, `::a_loaded_reply_after_the_load_timeout_is_refused`

#### Scenario: Duplicate reply
- **WHEN** the worker sends one reply twice during training
- **THEN** the run fails with `worker_failed` and no candidate is published

#### Scenario: Valid reply after the wall clock
- **WHEN** the final reply of a run arrives just after the wall clock expired
- **THEN** the run fails with `worker_timeout` naming the wall clock

### Requirement: A training run is published only after a checked worker exit
Before anything a training worker produced is published, the supervisor SHALL take one last measurement of the live worker, close its input, wait for it to exit on its own, and verify that it exited successfully, that no ceiling breach was recorded and that nothing followed its last reply. Any failure of these checks MUST fail the run and publish nothing.

Evidence: `src/learning/supervisor.rs` `LearnWorker::finish` · `tests/learning_worker.rs::a_duplicate_final_saved_reply_publishes_nothing`, `::a_measurement_lost_after_the_final_save_publishes_nothing`

#### Scenario: Extra message after the last reply
- **WHEN** the worker repeats its final reply after the run's last request was answered
- **THEN** the run fails with `worker_failed` naming the extra message and no candidate is published

#### Scenario: Last measurement fails
- **WHEN** the worker's memory cannot be read at the end of an otherwise complete run
- **THEN** the run fails with `memory_unmeasurable` and no candidate is published

### Requirement: Cancelling a training run stops the worker and leaves nothing
When a training run is cancelled, the supervisor MUST stop the worker and the command SHALL exit with status 130 and error code `cancelled`, leaving nothing at the output path.

Evidence: `src/learning/supervisor.rs` `LearnWorker::check_stops`, `LearnWorker::shutdown` · `tests/learning_worker.rs::cancellation_exits_130_with_no_output`

#### Scenario: Cancelled mid-training
- **WHEN** `foundry learning train ... --development-isolation` is cancelled before a training step
- **THEN** the command exits with status 130 and error code `cancelled` and the output path does not exist

### Requirement: A failed policy worker start leaves nothing running
When the learning worker cannot be started for policy serving (a slow load past the profile's timeout, an invalid checkpoint, a refused profile), the owner MUST stop whatever it launched, report the policy `unavailable` with the named reason, and leave no run directory behind.

Evidence: `src/policy.rs` `Policy::start`, `src/learning/supervisor.rs` `Supervised::reap` · `tests/policy.rs::invalid_configs_and_failed_starts_keep_deterministic_routing`

#### Scenario: Policy worker loads too slowly
- **WHEN** a policy worker needs longer to load than its profile's load timeout
- **THEN** the policy status shows state `unavailable` with reason `worker_timeout` and the scratch root is empty

### Requirement: The shared resource policy is opt-in and strict
The MCP server SHALL apply a shared memory and CPU admission policy to its embedding and generation workers only when started with `--model-resources FILE`. The file MUST be a JSON object of at most 64 KiB with positive `resident_bytes`, `reserve_bytes` and `resume_margin_bytes`, no unknown keys, and optionally `background_cpu` with `pause_percent` from 1 to 100 and `resume_percent` below it. An invalid file MUST stop the server from starting with `invalid_argument`.

Evidence: `src/model_resources.rs` `Config::load`, `Config::validate`, `src/adapter_cli.rs` `AdapterCommand::Mcp` · `src/model_resources.rs::cpu_observation_validates_counters_and_policy_without_double_counting_guests` (CPU thresholds); byte limits, unknown keys and the size cap: no test found

#### Scenario: Resume threshold not below the pause threshold
- **WHEN** `foundry mcp --model-resources FILE` is started with `background_cpu` set to pause at 80 percent and resume at 80 percent
- **THEN** the server does not start and the error code is `invalid_argument`

### Requirement: Worker ceilings are reserved against one budget
Under the resource policy, each model worker's configured memory ceiling SHALL be reserved before the worker is loaded: one reservation for the embedding worker and one for the generation worker. A reservation that would take the total above `resident_bytes`, or a second reservation for the same kind of worker, MUST be refused with `model_memory_budget`. A reservation is held until its worker is gone.

Evidence: `src/model_resources.rs` `Resources::reserve`, `Reservation` · `src/model_resources.rs::aggregate_ceiling_is_held_until_residency_ends`, `src/mcp.rs::model_memory_reservation_precedes_embedding_load_and_lasts_through_provider_shutdown`; `docs/validation.md` "Shared model memory admission — 2026-10-10"

#### Scenario: Embedding ceiling does not fit
- **WHEN** an MCP server is started with a semantic profile whose memory ceiling does not fit in the remaining budget
- **THEN** no embedding worker is loaded and semantic requests fall back with `model_memory_budget`

#### Scenario: Generation ceiling does not fit
- **WHEN** an MCP server with a local generation profile is started under a policy whose `resident_bytes` is smaller than the profile's memory ceiling
- **THEN** `status` shows knowledge maintenance `paused` with reason `model_memory_budget` and zero worker launches
- **AND** restarting without the policy completes the pending work

### Requirement: Loading and background work need observed memory headroom
Under the resource policy, the owner SHALL sample available memory at most once a second. Background model work and new loads MUST be deferred with `model_memory_pressure` while available memory is below `reserve_bytes`, and stay deferred until it is back at `reserve_bytes` plus `resume_margin_bytes`. A load MUST also be deferred with `model_memory_headroom` when the memory available above the reserve is smaller than the worker's ceiling.

Evidence: `src/model_resources.rs` `Resources::check`, `Resources::background` · `src/model_resources.rs::pressure_has_hysteresis_and_load_requires_additional_headroom`

#### Scenario: Memory recovers past the margin
- **WHEN** available memory drops below the reserve and later rises to the reserve plus the resume margin
- **THEN** `status` reports `model_resources.pressure` true with reason `model_memory_pressure` until the margin is reached, and background work resumes after it

### Requirement: Unknown memory is treated as no headroom
When available memory cannot be observed, the owner MUST defer background work and refuse new loads with `model_memory_observation_unavailable`. On Linux the observation SHALL be the smaller of the host's available memory and the headroom under every memory limit of the process's control group and its visible ancestors; a control-group layout that cannot be read, a missing or malformed limit file, or the older version 1 layout counts as unknown. On macOS it is the immediately free memory. Other platforms are always unknown.

Evidence: `src/model_resources.rs` `available_memory`, `cgroup_headroom`, `cgroup_location` · `src/model_resources.rs::unknown_observation_refuses_and_status_does_not_probe`, `::linux_observation_honors_nested_limits_and_refuses_unknowns` (Linux-only), `::darwin_memory_accepts_older_kernel_prefixes_and_rejects_invalid_counts`

#### Scenario: Observation unavailable
- **WHEN** an MCP server runs under the policy on a host whose available memory cannot be read
- **THEN** `status` reports reason `model_memory_observation_unavailable` and no worker is loaded

### Requirement: Background model work pauses under CPU pressure
With `background_cpu` configured, background model work SHALL be deferred with `model_cpu_pressure` once CPU use reaches `pause_percent`, and stay deferred until it falls to `resume_percent` or below. Until two samples at least a second apart exist, or when a sample is unusable (a counter reset, a changed processor set or changed quota), CPU use is unknown and background work MUST be deferred with `model_cpu_observation_unavailable`. CPU pressure alone MUST NOT unload a resident generation worker.

Evidence: `src/model_resources.rs` `Resources::check_cpu`, `Resources::memory_background`, `CpuSample::percent_since` · `src/model_resources.rs::cpu_pressure_defers_background_with_hysteresis_without_evicting_memory`, `::cpu_affinity_and_ancestor_quotas_expose_container_contention` (Linux-only), `::darwin_cpu_accounting_includes_nice_and_refuses_counter_reset`; `docs/validation.md` "Native macOS acceptance — 2026-11-10" (CPU admission row)

#### Scenario: CPU between the thresholds
- **WHEN** CPU use reached 90 percent under a policy that pauses at 80 and resumes at 60, and then falls to 70 percent
- **THEN** background work stays deferred with `model_cpu_pressure`, and resumes once use is at or below 60 percent

#### Scenario: Resident worker during CPU pressure
- **WHEN** CPU pressure begins while a generation worker is resident and idle
- **THEN** `status` still shows its memory reserved

### Requirement: Pressure defers background work but not foreground queries
Under memory or CPU pressure the owner SHALL admit no new background embedding batch and no new generation call, keep the pending work, and resume it when pressure ends. A foreground query MUST still be embedded by the resident worker, and source retrieval MUST keep working. Results that are already current or cached MUST be served without a worker even under pressure.

Evidence: `src/mcp/owners.rs` `try_model`, `src/knowledge/local/mod.rs` `Session::admit_resources`, `src/knowledge/maintenance.rs` (the `resource_wait` state) · `src/mcp.rs::model_memory_pressure_defers_semantic_batches_but_serves_queries_and_resumes`, `tests/knowledge.rs::local_mcp_memory_policy_defers_without_calls_and_pause_keeps_work`, `::local_mcp_memory_policy_tracks_residency_and_cached_replay_bypasses_pressure` (both Linux-only)

#### Scenario: Generation waiting for memory
- **WHEN** an MCP server with pending generation runs under a policy whose reserve exceeds available memory
- **THEN** `status` shows knowledge maintenance in state `resource_wait` with reason `model_memory_pressure`, zero worker launches and zero reserved generation bytes
- **AND** a `context` call still returns source text

#### Scenario: Cached results under pressure
- **WHEN** the server is restarted under the same pressure after all briefs were generated, with the model files removed
- **THEN** maintenance completes with zero calls and zero worker launches

### Requirement: An idle generation worker is unloaded under memory pressure
When memory pressure is observed while a generation worker is resident and idle, the owner SHALL stop the worker, wait until its process is gone, and only then release its reservation. The verified snapshots are kept, and the worker's `last_stop` names the pressure reason.

Evidence: `src/knowledge/local/mod.rs` `Session::idle`, `Session::unload` · `src/knowledge/local/supervisor.rs::pressure_reaps_idle_child_before_releasing_reservation_and_keeps_snapshots` (Linux-only)

#### Scenario: Pressure while idle
- **WHEN** available memory falls below the reserve while a generation worker is resident between calls
- **THEN** the worker process no longer exists, `status` shows zero reserved generation bytes, and `local_worker.last_stop` is `model_memory_pressure`

### Requirement: Status reports the resource policy without sampling
With `--model-resources`, the MCP `status` tool SHALL include a `model_resources` object: the `policy`, `reserved_semantic_bytes`, `reserved_generation_bytes`, the last `available_bytes` and its `observation_age_ms`, the last deferral `reason`, `pressure`, a `scope` of `embedding_and_generation_worker_ceilings`, and a `background_cpu` object with `enabled`, `busy_percent`, `pressure` and the platform's measurement `scope`. Reading status MUST NOT take a new memory or CPU sample. The reported reservations are configured ceilings, not measured allocations or an operating-system quota.

Evidence: `src/model_resources.rs` `Resources::status`, `src/mcp/tools.rs` `status` · `src/model_resources.rs::unknown_observation_refuses_and_status_does_not_probe`, `::cpu_pressure_defers_background_with_hysteresis_without_evicting_memory`, `tests/knowledge.rs::local_mcp_memory_policy_tracks_residency_and_cached_replay_bypasses_pressure` (Linux-only)

#### Scenario: Reservation follows residency
- **WHEN** a client polls `status` while a generation worker is resident and again after it was unloaded for idleness
- **THEN** `model_resources.reserved_generation_bytes` equals the profile's memory ceiling the first time and 0 the second

#### Scenario: Repeated status calls
- **WHEN** a client calls `status` many times within one second
- **THEN** no additional memory or CPU sample is taken
