# Experimental task context

Start with [recoverable task context](#recoverable-task-context) to save a meeting,
a spec and the decisions that cite them. For implementation evidence use
[boundary relationships and task evidence](#boundary-relationships-and-task-evidence).
The [capability map](architecture.md#capability-map) identifies which optional worker,
profile or host each workflow needs.

## Pipelined source ingestion

Ordinary CLI/MCP `index` now overlaps source reads and hashing with ordered source
commits in groups of at most four. Lexical publication follows 128 accepted candidates
at the next group boundary (at most 131). A single
Engine-owned pool serves reads and lexical builds and survives later refresh calls;
its size is fixed at creation to the smaller of available CPU parallelism and eight.
The source scan and final pending-work drain still report exact committed counts.

At most eight read/results occupy slots, each containing at most 2 MiB plus one
sentinel byte; completed results keep their slots until acceptance. Before committing,
Foundry rechecks the held root/file and the current name. An edit, rename or unsafe
replacement during preparation preserves the previous accepted record and defers
unseen deletions. Cancellation/restart reuses committed sources and lexical pages;
buffered, unaccepted reads are discarded. Normal explicit re-indexing still reads
the tree; native watching remains the path for targeted updates.

The read payload limit and existing 64 MiB lexical hand-out limit are separate and
exclude parser, index, thread-stack and allocator overhead. Explicit MCP indexing
still occupies its engine slot; this change adds early durable publication, while
foreground admission continues to follow the existing watcher/owner rules. Source
batches commit atomically; single-path watcher updates keep their own transactions.
Continuous embedding is separately enabled below;
continuous brief regeneration is separately enabled with an explicit knowledge profile
and maintenance option below. A synthetic 80,000-file lexical/watcher check passes;
see [scope and timings](validation.md#cold-verification-and-changed-input-publication--2026-10-10).
Mixed-size repositories and semantic/knowledge throughput still need their own evidence.
For watching, the owner chose on 2026-11-06 an `mcp --watch` run on the pinned
rust-lang/rust corpus on the owner's Mac to accept
[001 T011](../specs/001-source-state-recovery/spec.md#t011--maintain-the-admitted-workspace-from-filesystem-change-hints).
That run passed on 2026-11-10
([receipt](validation.md#native-mac-watcher-acceptance-001-t011--2026-11-10)); the
receipt also corrects the earlier "62,116-file" description of the corpus.

## Continuous semantic maintenance

On an owner already serving an admitted semantic profile, call:

```json
{"semantic":"maintain"}
```

This `index` action keeps preparation enabled for the owner's lifetime. For explicit
startup/resume, use `mcp --semantic-profile PROFILE --semantic-maintain`, with the
profile's required isolation flags and optional `--semantic-cache-cap BYTES`. Add
`--watch` for filesystem updates; without watching, an explicit `index` accepts edits.
Watching alone starts no model. `index {"semantic":"pause"}` stops further admission;
`prepare` remains a one-shot full reconciliation.

Schema 9 stores independent semantic and future generated-knowledge obligations with
each source commit/delete. Each lane retains at most 1,024 paths / 1 MiB path text;
overflow leaves a durable full-reconciliation marker. Cold/profile-change/overflow
runs walk the corpus. Normal changes select eight exact paths at a time, with fair
rotation and conditional acknowledgments after successful publication. Edits during
inference stay pending. Unchanged exact inputs, including reverts, reuse cached vectors.
Renames change rendered addresses and can require new embeddings. The generated-knowledge
lane consumes its independent obligations only with explicitly enabled generation,
as described below.

When caught up, semantic status says `waiting`: the same preparation thread waits for
committed-source notifications without repeated index/source/cache scans. Errors or
resource limits pause by name and retain pending work; resume explicitly after fixing
the cause. Status polling does not extend the foreground batch throttle. A restarted
owner prepares automatically only when `--semantic-maintain` is explicitly supplied.

Generation v5 keeps one immutable base ANN and one bounded delta. Small edits rebuild
only the delta; location-only changes build and write no ANN data. Retired base keys
are filtered before query candidate selection. Compaction runs at bounded churn/byte
thresholds, and an atomic manifest switch preserves a readable generation on failure.
Publication I/O/index failures in MCP retry after 250 ms, 1 s and 3 s; status exposes
`bootstrap.publication_backoff_ms`, `publication_retries` and `publication_error`.
Exhaustion pauses with pending work intact. No embedding is repeated by these retries.
`generation_builds`, `delta_publications` and `mapping_publications` distinguish work.

Within an open owner, publication now refreshes only paths affected by source,
partition or cache commits. A changed-input restart resumes a matching schema-12 lookup.
Bounded dirty-state overflow, unmatched checkpoints, identity changes and repair reconcile
from redb. Publication and serving share verified-file receipts
and at most two immutable resident ANN segments: unchanged segments are neither
rehashed nor restored when locations or the other segment change. Explicit audits
still hash; changed file versions are reverified on refresh. Warm queries detect a
changed manifest or prepared profile without needing an invalidation hint.

Membership and location bases are immutable; one location overlay holds at most 4,096
changed keys / 32 MiB. A larger change compacts locations without rebuilding ANN.
Decoded metadata and persistent mapping trees are shared across publications and
requests. Unchanged restart publication verifies files and checks a transactional
revision instead of scanning partitions/cache layouts. Changed-input restart reads affected
lookup rows, reverse postings and current partition/cache metadata. Initial/overflow or
unmatched-checkpoint reconciliation, required cold verification and compaction remain
corpus-sized. These fixtures do not establish total semantic edit cost at 80,000-file scale.

## Progressive semantic bootstrapping

With an admitted semantic profile, start preparation on the existing MCP owner:

```json
{"semantic":"prepare","priority_paths":["src/retrieval","src/main.rs"]}
```

These are arguments to `index`. Priority paths name already indexed files or
subtrees, relative to the workspace; they do not enroll new paths. Up to 16 scopes
rotate in request order, alternating with the ordinary source walk. Repeating
`prepare` with a list replaces preferences at the next wave; omitting it retains
preferences for that owner, and `[]` clears them. A new owner starts with none.
Pause through `index {"semantic":"pause"}`; explicit preparation resumes from the
accepted partitions and vector cache. Nothing auto-starts on restart.

The equivalent bounded CLI run is:

```sh
foundry --store STORE semantic prepare --profile PROFILE --budget-seconds 300 --priority src/retrieval --priority src/main.rs
```

Preparation now partitions, selects and embeds in waves, with at most eight new
source bodies per wave. The first committed batch can become searchable while later
sources remain unpartitioned. Publication uses the existing USearch generation:
first batch, approximately doubled new-vector coverage, and completion/pause. Its
mapping visits prepared rows, so cold publication avoids a whole-source census.
The progressive scheduler adds no job store or worker process; later delta publication
uses the generation-v5 format described above. MCP overlaps one
bounded prefetch with one provider call; overlapping priority inputs are deduplicated
before another call. Foreground admission retains one model slot; the opt-in geometry
and body recipe below extend input sizing and actual-token batch packing.

A contended wave now yields after eight new inputs, so one large priority file
cannot hold up every later priority scope or the background. CLI and MCP use the
same limit; pending changed paths also rotate. A queued continuation stores the
wave's source bounds and next-card position, checked against the current path,
source hash, recipe and embedding-function digest before use. This avoids repeatedly
examining the already selected prefix of a large source. CLI selection fits the
remaining turn; MCP retains its bounded pending batch and excludes both in-flight
and prefetched keys across yields. The bound counts inputs, not wall time; a slow
call can still consume the run budget.

All queued cursors share one transient paused-plan cache, capped at 32 entries and
16 MiB of accounted retained payload. It can retain verified source bodies and
parsed hierarchy plans, but no token arrays. Resume consumes an entry; replacement,
eviction or an oversized plan discards it without discarding the scalar position.
A miss refits the source; a changed source/recipe/function restarts it. Rendering
still checks the selected role/range/key against its current partition. The cache
ends with the pass or command and adds no persistent state. It is separate from the
active wave and prefetch limits below, not a process RAM limit or a guarantee of
whole-corpus throughput or quality.

The semantic CPU pool starts only when a new partition needs computation and is
reused across waves (and MCP prepare runs), with at most eight workers. Fresh
verified cards pass directly to selection under a 2 MiB retained-payload limit per
source, at most 16 MiB per wave; larger inputs use on-demand rendering. A source or
recipe change cannot reuse the old handoff. These payload limits exclude parser,
tokenizer, thread-stack and allocator overhead.

CLI preparation now acquires a model only when a missing input needs embedding and
the budget admits startup. Cache-only replay and mapping-only publication need no
worker; profiles/artifacts are still verified. If startup fails after a CPU wave,
accepted partitions and prior cached coverage remain reusable. No new provider
observation is reported for a run that never attempted acquisition. MCP's existing
resident model for query serving is unchanged.

`status.semantic` is a cheap observation of the last recorded publication. Its
`coverage_observation` is `current`, `stale` or `unknown` against source/profile identity;
stale/unknown current counters are null. `index.validation` is `not_checked` and
availability is unknown until actual use or audit. Explicit MCP
`status {"semantic_audit":true}` and CLI `semantic status --audit` retain the full census
and generation validation. Inspect `unpartitioned_sources`, `missing_units` and
`searchable_current_units` with that observation boundary in mind. Context stays
`partial` until coverage is complete; source edits immediately invalidate old vector
locations, and lexical retrieval remains available. Its additional `bootstrap`
object reports waves, priority waves, partition/render/provider/publication wall
milliseconds, cache reuse, embedded units, input tokens, generation builds and time
to first searchable coverage. MCP exposes live snapshots; the last finalized run is
also stored for CLI status/restart. These timings can overlap and exclude unsampled
in-flight time; they are not additive CPU utilization or device profiling. Examined
unit/reuse counters can revisit priority sources; coverage counts remain unique.

Publication refuses any metadata file over 256 MiB (checked against the exact JSON
it writes), a logical mapping-view estimate over 2 GiB, assembled f32 vectors over
2 GiB, or serialized ANN data over 4 GiB, preserving the accepted cache and previous
generation. These are payload bounds, not total-process RAM guarantees. A complete
hierarchy of rust-lang/rust (62,000 files, 685,623 unit locations sharing 624,325
vectors) uses about 89% of the vector bound, so larger repositories need it revisited.
Cold ANN construction and threshold compaction still build in memory; ordinary small
edits use the bounded delta described above. Under the owner's 2026-11-06 decision
("Accept the Mac rust run"), 009's scale acceptance cites this complete rust-lang/rust
preparation on the owner's Mac plus a replay and changed-input check there, which
passed on 2026-11-10
([receipt](validation.md#semantic-scale-replay-and-changed-input-acceptance--2026-11-10);
[009](../specs/009-optional-semantic-retrieval/spec.md)). That accepts the Mac Rust
scale boundary only. Linux x86 scale and the 67,663-source Rust/Go corpus are a named
limitation, and retrieval quality and task-quality improvements remain unaccepted. The
mixed-size 8,192-file semantic fixture and historical 80,000-file lexical/watcher check
cover different boundaries; neither is model-scale acceptance.

## Model-aware body/parent chunking

Semantic profile v2 keeps address cards by default. To encode behavior inside source
bodies, add these fields to a copy of an existing verified profile:

```json
{
  "representation": {"kind": "body-v1", "parent_tokens": 64},
  "card_tokens": 1024,
  "batch": 8
}
```

This is a profile fragment, not a complete model profile. Short units stay whole;
large units split into exact source windows with bounded parent/header context.
Unsupported syntax and configuration use source windows too. Parent text is fitted separately
to at most one quarter of the configured card allowance; templates and special tokens
also count in the complete input. Parent context is an input prefix, not a generated
brief or a separate retrieval result. Returned citations identify child source spans,
under the existing response allowance.

With a legacy descriptor, preparation packs actual input lengths within 2,048 total
tokens per call and the configured sequence count. It does not reserve 1,024 tokens
for each short input. CLI preparation and continuous MCP maintenance share this rule.
Body-only edits change affected inputs; included parent-header changes also invalidate
their children. Same-language renames update provenance without re-embedding identical
text. Repeated runs, reverts and switching back to cards-v1 reuse retained cache rows.
Do not purge to switch recipes. Coverage stays partial while missing inputs populate.

A model/backend that supports a larger window can explicitly pin new descriptor
fields, for example:

```json
{
  "adapter_revision": 2,
  "geometry": {"v": 1, "input_tokens": 8192, "batch_tokens": 8192, "sequences": 8}
}
```

This fragment belongs inside `descriptor`. It requires a worker built with geometry
support; updating the worker executable also requires updating its verified hash.
Keep the existing artifact/tokenizer/template/pooling/dimension claims accurate.
`card_tokens` can then be raised within the input limit. Explicit geometry changes the
function digest, so these vectors have a separate namespace. Without geometry, adapter
revision 1 and the exact old digest remain. Worker startup checks the GGUF training
window and actual context/batch/sequence capacities. Unsupported claims and oversize
inputs refuse; nothing silently truncates. The hard ceiling is 32,768 input/call tokens
and 32 sequences, not a promise that any selected model supports those values. Larger
contexts also consume more device memory under the existing supervised memory limit.

The default model profile keeps its original geometry. The initial sandbox check
used deterministic vectors to exercise partitioning, tokenization, storage and
retrieval. A later hosted CPU/Metal comparison passed on Apple Paravirtual Metal.
The physical Mac subsequently embedded an 8,192-token input. Cross-host numerical
parity on physical Metal, sustained long-context throughput and downstream task
quality remain open at this geometry.
[Hosted comparison](validation.md#realistic-acceptance-continuation--2026-10-11) ·
[Physical Mac run](validation.md#native-macos-acceptance--2026-11-10).

Source plans are bounded by 2 MiB per source, 16,384 windows and 16 MiB accumulated context
text, plus parser/tokenizer/array overhead. Fresh-card retention remains 2 MiB per source
with bounded fallback. Independent representations are now available through the
hierarchy recipe below, the default since F4 (2026-10-22); late chunking remains unimplemented. See [009 T009](../specs/009-optional-semantic-retrieval/spec.md#t009--use-model-owned-geometry-and-contextual-representations)
and [validation](validation.md#model-aware-bodyparent-inputs--2026-10-10).

## Independent representations and the Linux embedding worker

Body vectors with independent parent/file overviews and current multi-source brief
vectors are the default since F4 (2026-10-22): a profile without `representation`
selects the equivalent of

```json
"representation": {"kind": "hierarchy-v1", "parent_tokens": 64}
```

with `card_tokens` 512. Keep at least 256 card tokens with the 64-token parent
allowance. To keep address cards, name `{"kind": "cards-v1"}` with `card_tokens` 128.
Run ordinary `semantic prepare` or the explicitly enabled continuous MCP lane.
Source overviews are bounded extracts, not generated architectural claims. Area
vectors embed existing current multi-source briefs; this setting does not invent
briefs or start generation. Enable brief delivery to expose their derived text.
At most 256 current area briefs are admitted from a scan of 4,096 brief rows; excess
refuses explicitly. They share the vector cache and use a small exact cosine scan.
Source ANN coverage and area counts are reported separately. No purge is needed.

For broad preparation with at most one input per nonblank source, use:

```json
"representation": {"kind": "overview-v1"}
```

This fits an extractive file overview without computing every body/parent card.
Owner decision, 2026-11-06 ("Keep as the low-cost recipe"): overview-v1 stays as the
low-cost opt-in recipe. It embeds far fewer tokens than cards or hierarchy but locates
fewer G2 answers ([validation](validation.md#g2-restored-as-the-retrieval-instrument--2026-10-17)).
The existing area-brief lane is retained, with the same bounds and derived provenance.
It works through ordinary `semantic prepare`, priorities and continuous maintenance.
Switching to `hierarchy-v1` later reuses matching file vectors while adding body/parent
inputs. Both recipe identities include `+overview4`, and body/hierarchy include
`+context2`, so older partitions refit and unchanged exact inputs still reuse their
vectors. Long overviews keep the file's opening and a summary of each declaration's
leading documentation beside its signature, each up to 256 bytes of whole lines (a
longer first line keeps a UTF-8-safe prefix); these declaration-based excerpts never
repeat a source byte. An over-budget body context keeps the region's own declaration
instead of the file preamble or enclosing header, falling back to the signature when
the documentation alone is too long. A declaration without a body has no separate
signature fallback: its overlong documentation is still truncated. Short complete
inputs skip parsing; files without declarations use bounded distributed text samples
and never a blank opening alone. No source transaction holds the tokenizer or model.

Owner decision, 2026-11-06 ("Lexical-only, drop T006 gate"), implemented for
qualification 2026-11-11: `--experimental-behavior-context` changes lexical delivery
only. Dense results retain ordinary ordering and their scored source spans; the flag
does not admit a model call, refine published vectors, focus a semantic unit locally
or interleave lexical candidates. A named semantic fallback still serves lexical
results. Lexical behavioral selection has been on by default on the experimental line
since 2026-11-11, when the singleton candidate passed 001 T010's own gates
([context v2](../specs/001-source-state-recovery/contracts/context-v2.md#experimental-behavioral-support--001-t010-2026-10-09),
[receipt](validation.md#t010-singleton-qualification--2026-11-11)), and on `main`
since 2026-11-20. Pass
`--experimental-behavior-context=false` to `context`, `search` or `mcp` for the ordinary lexical
path; the bare flag still works. Since 2026-12-11 `search` applies the prose selection to
a plain sentence under the same query conditions
([receipt](validation.md#plain-sentence-search--2026-12-11)). The first default attempt of the same day passed G1/G2
but lost the required `refund` definition in the frozen economics fixture; its
[receipt](validation.md#t010-lexical-default--2026-11-11) is kept as history.

CLI requests that resolve explicit/defined anchors now skip unused semantic startup,
using the same path/prose rules as retrieval. Eligible requests still load their
configured model normally. Resident MCP startup and maintenance are unchanged.

One source recipe is active at a time. This is not automatic per-query body expansion.
“Complete” is coverage of that recipe, not every source byte, every useful behavior
or guaranteed task evidence. Keep lexical/source retrieval available. Compare task
quality before selecting this experimental representation for a deployment.

Ordinary `embed-worker` now includes the checked pooled-output allocation fix.
Linux CPU uses descriptor `adapter_revision: 3`; the Metal build uses revision 4, which
the ad-hoc-signed native acceptance run exercised on the owner's Mac on 2026-11-10
([receipt](validation.md#native-macos-acceptance--2026-11-10)). Keep every artifact
hash, template, dimension and geometry accurate.
Existing revision 1/2 profiles need their original verified worker binary; the new
runtime does not relabel their caches. The previous geometry-only revision-2 example
above describes those legacy workers, not the current native binary.

A Linux bundle contains `foundry-embed` directly. Build with the pinned native
prerequisites, then package explicitly:

```sh
cargo build --features embed-worker --bin foundry-embed
scripts/embed-worker-bundle.sh --binary target/debug/foundry-embed \
  --out /absolute/new/bundle --profile /absolute/profile.json
```

Set `worker.bundle` and the printed executable SHA-256 in the profile. The Linux packager
refuses extra read grants. The supervisor passes verified
read-only model descriptors. The profile may set `cpu: {"threads": 2, "seconds": 3600}`;
threads constrain backend/affinity, seconds are a worker-lifetime CPU allowance.
`memory_ceiling_bytes` also becomes a hard Linux address-space limit before model
threads start. The checked 8,192-token CPU run used an explicit 8 GiB ceiling; do not
assume a larger window fits the default ceiling. All native admission still requires
the existing development-isolation switch. macOS acceptance is separate: the CPU and
Metal checks passed in the 2026-11-10 native run cited above, and signed-package
acceptance remains unexecuted.

Reproduce the bounded real-model scale diagnostic with `tests/semantic_scale.rs`:
set `FOUNDRY_SEMANTIC_SCALE_PROFILE`, a new outside-Git `FOUNDRY_SEMANTIC_SCALE_DIR`,
`FOUNDRY_SEMANTIC_SCALE_FILES`, `FOUNDRY_SEMANTIC_SCALE_FAMILIES` and a per-round
`FOUNDRY_SEMANTIC_SCALE_BUDGET` (at most two rounds). The profile is copied, not changed.
The 80,000-file run used 512 content families, 900 seconds per round and real Gemma
vectors. This is explicit repeated-content scale, not 80,000 unique model inputs.
Use `FOUNDRY_SEMANTIC_SCALE_EXISTING` for the separate real-query serving check.

For an actual repository distribution, run the ignored
`representative_repository_progress_and_resume` test instead. Set a new
`FOUNDRY_SEMANTIC_SCALE_DIR`, an acquired outside-Git `FOUNDRY_SEMANTIC_SCALE_ROOT`,
the real `FOUNDRY_SEMANTIC_SCALE_PROFILE`, and `FOUNDRY_SEMANTIC_SCALE_PLAN` pointing
to a frozen JSON object with `priority_paths` (2–16 admitted files), four `budgets`
(cold, resume, edit/delete, revert; at most 1,800 seconds total), and corpus identity
metadata. The test indexes without executing repository code. Only its private
store snapshot is edited; both source files are restored. The profile copy uses
body-v1, parent allowance 64 and card limit 512. It saves each partial run, checks
retained cached vectors and current-source delivery, and reports remaining work
instead of asserting full bootstrap. Resume and delta phases may also advance the
unprepared backlog; their total inference is not pure changed-input cost.

Preparation reports now include `coverage`, the last publication's corpus counts
checked against the current source revision, function and recipe. It is `null` when
that observation is unavailable or stale, and is not a fresh disk audit. The older
`sources`, `eligible_units` and `missing_units` fields describe this run's examined
work. In particular, zero run-local missing cards cannot prove that an unpartitioned
corpus is ready. Check `coverage.unpartitioned_sources` and the explicit partial flag.

The ignored `representative_cpu_batch_comparison` uses the same root/profile/plan
variables and a new output directory. Its plan contains `selected_files` rows of
`[relative_path, byte_length, sha256]`, between 4 and 16 files. It chooses the middle
body card of each source, then compares 2/4 CPU threads and 1/8 inputs per call in
two reversed rounds under a 900-second total deadline. Inputs and vectors stay
outside Git. Reports separate acquisition and inference, check normalized finite
vectors and cosine agreement of at least 0.9999, and retain completed rows on failure.
This diagnoses runtime throughput; it does not certify retrieval quality or full
scale. Run it without another model or build consuming the same CPU quota.

On the measured four-CPU Linux host, the pinned Gemma BF16/body-v1 profile with
`"cpu": {"threads": 4, "seconds": 3600}` and `"batch": 1` also improves a separate
bounded preparation run: all 16 priority files receive vectors, compared with six
under two threads/batch eight on the same candidate. Five files are fully covered;
the full repository remains partial. These are explicit profile choices for the
validated standalone workload, not automatic defaults for other hosts or GPU/Metal.
See [the comparison and limits](validation.md#fair-preparation-and-evidence-delivery--2026-10-11).

`representative_priority_coverage` instead reads `FOUNDRY_SEMANTIC_SCALE_EXISTING`
after a preparation run, checks the frozen plan's source hashes and reports current
partition/cache counts for those files to a new `priority-coverage.json` in the
output directory. It runs no inference. Cached cards, complete file coverage and
complete repository coverage are separate observations.

The ignored `repository_development_attribution` diagnostic accepts a frozen
`FOUNDRY_ATTRIBUTION_ROOT`, optional existing `FOUNDRY_ATTRIBUTION_STORE`, and
`FOUNDRY_ATTRIBUTION_LABELS` containing a `labels` array with `query`, `path`,
`needle`, `sha256`, `start` and `end`. Label hashes/ranges are checked before queries.
`FOUNDRY_ATTRIBUTION_BASELINE` optionally names an operator-selected executable;
it runs the previous experimental selection against the same store after the Rust
owner closes. Keep evaluator files outside the corpus, and retain the executable
hash and build provenance. The current diagnostic still excludes its own source.
`FOUNDRY_ATTRIBUTION_SEMANTIC_PROFILE` adds the actual current CLI/worker path against
the same already-prepared store, with the same frozen spans and 2,048-token budget.
Each semantic CLI has a 90-second process timeout including model startup; baseline
CLI calls retain 30 seconds. This does not prepare vectors or attest host consumption.
Each external row records its semantic decision, including timeouts/fallbacks, so
lexical delivery cannot be mistaken for a model result. The operator explicitly
selects development isolation by invoking this diagnostic.
All output requires a new outside-Git `FOUNDRY_ATTRIBUTION_DIR`. These public probes
are development evidence, not preserved or independently held-out G2.

## Paired host repair diagnostics

The ignored `gateway::host_task` diagnostic runs installed OMP against an
operator-launched loopback model server. Pin and verify the model and test its native
tool-call protocol first; assistant text resembling a tool call is not executed.
Set `FOUNDRY_OMP_BUN`, `FOUNDRY_OMP_CLI`, `FOUNDRY_HOST_RUSTC`,
`FOUNDRY_HOST_TASK_PORT`, `FOUNDRY_HOST_TASK_MODEL`, and a new outside-Git
`FOUNDRY_HOST_TASK_DIR`. The added model selector `qwen3-4b-instruct-2507` records the
verified Q4_K_M artifact identity; the gateway's `glm-5.3-flash` transport alias is
neither model attestation nor a price source.

Scenarios are `parser`, `overflow`, and `percent_decode`. The first two optionally
use `FOUNDRY_HOST_TASK_SOURCE_SCALE=expanded`, which adds explicitly synthetic
unrelated functions. The last requires `FOUNDRY_HOST_TASK_UPSTREAM` pointing to
published `percent-encoding` 2.3.2 source: `Cargo.toml`, `src/lib.rs`,
`src/ascii_set.rs`, `LICENSE-MIT`, and `LICENSE-APACHE`. Their hashes are checked
before copying. It introduces a live-iterator consumption bug only in private
workspace copies and uses the original as a positive control. An external checker
compiles no-alloc and alloc configurations and verifies all byte escapes, malformed
escapes, UTF-8 results and borrowing. Both arms use OMP's exact-text `read,edit`
recipe with fuzzy edits disabled. It is a seeded upstream exercise, not a discovered
upstream vulnerability or held-out production task. No upstream source is vendored.

For `parser` with `qwen3-4b-instruct-2507`, the separate
`FOUNDRY_HOST_TASK_PUBLIC_CHECK=1` recipe enables `read,write,bash`, supplies a command
for the existing visible fixture checks, and allows 900 seconds per arm with a
420-second request-idle ceiling. Builds go outside the protected workspace. The
external oracle is unchanged and hidden. Freeze this choice before running; retain
the read/write-only failures rather than replacing them with the retry's result.

The arms receive full source/manifest text or a composed 2,048-token Foundry view;
both can make additional tool calls. Each gets one attempt under the pinned limit.
Reports retain all requests and failures, including file-backed logs on timeout.
`observed_usage` keeps known token subtotals and unknown-request counts; a missing
request makes the complete total unknown rather than discarding known incurred cost.
Measured wall time includes context preparation, gateway/host startup, requests,
teardown and the oracle. Fixture setup, model acquisition/loading and energy are
separate. Savings require two verified repairs and complete request usage; alias
pricing and shorter failed responses cannot establish monetary or amortized benefit.

## Explicit execution evidence

`foundry --store STORE import-execution ARTIFACT.json` imports a strict completed
producer report; it never runs its command. The v1/v2 schemas and bounds live in
[005](../specs/005-graph-evidence-lifecycle/spec.md). V2 adds a stable collection
`scope`, the indexed `workspace_id` / `source_revision` captured before execution,
and an `inputs` array of admitted path/SHA-256 pairs. Import validates every input
and caller/target/test endpoint atomically. Collections from one producer coexist;
reimport or an empty completed report replaces only the named scope. The receipt
keeps the exact artifact digest, producer/run/test/scope, input digest/count and
snapshot identity. A nonzero completed exit is retained without claiming test success.

V2 is labeled `freshness: workspace_revision`: any accepted indexed-source change
invalidates the run, even an unrelated third-file edit. Reverting the bytes does not
revive an old revision. V1 stays importable with `freshness: endpoint_only`, checking
caller/target/test hashes and replacing the entire producer bundle. Both are producer
observations, not execution attestation or proof of exhaustive coverage. The importer
cannot establish manifest completeness, external runtime dependencies or filesystem
changes not yet indexed. The ordinary graph command exposes observations; task
composition emits `task-execution` only with all required endpoint bodies. Use an
explicit collector for the chosen runtime; indexing never runs tests automatically.

Fresh explicit requirement source links can join an observed target line. The execution
row lists the matching task entry IDs as `explicit_source_link_overlap`; it still says
requirement satisfaction is `not_established`. All caller/target/test source bodies
must fit before the row is delivered. Similar text or a link only to the observing test
does not prove a requirement-to-implementation relationship.

## Task-cost accounting

`foundry usage economics --manifest FILE` combines declared receipt logs for every
task attempt and shared bootstrap, maintenance, retrieval and auxiliary work. Follow
the [manifest contract](../specs/003-agent-retrieval-context/contracts/adapter-economics.md#declared-task-economics).
It retains failed-attempt costs, checks expected request counts, identifies missing
fields and refuses double attribution across logs. Cached input is counted once.
Known costs per currency and observed cost per reported completion are separate from
an explicitly assumed reuse projection. No passing tasks, unknown task outcomes or
incomplete usage leave the relevant completion ratios null. Checker digests identify
externally reported outcomes; this command does not run checkers or attest their truth.
Absent prices, hidden traffic and unreported local energy remain unknown.

## Incremental workspace watching

After initializing or bootstrapping a disposable store, enable source maintenance on
its long-lived MCP owner:

```sh
foundry --store STORE mcp --root ROOT --watch
```

The same flag works with the existing shared HTTP owner. It watches only the admitted
primary root; reference stores remain read-only. The flag defaults off and
adds no MCP tools. Call `status` to inspect its `watch` object: phase, pending paths
and index work, overflow count, source reads/changes/deletions, reconciliation counts,
last successful drain time and errors. Source freshness still means the committed
snapshot, with asynchronous disk-to-store delay visible through this status.

Native notifications coalesce for 75 ms (at most one second). Known file edits read
only that file. New paths and directory changes use scoped walks with the same ignore
rules as indexing; new-file admission can enumerate sibling metadata but does not
read sibling bodies. Ignore-policy changes, notification overflow and every owner
restart trigger a streaming root reconciliation. Quiet ticks do not reread source
bodies. Changes immediately invalidate old handles and dependent graph/vector/brief
evidence through existing source commits; lexical updates publish in small batches.
Generation and embedding inference do not run on the watcher path.

The pending hint queue holds at most 2,048 paths or 1 MiB of path text, then collapses
to one dirty-root marker. Each owner step handles one walk entry/file, at most 128
retirements, or 32 lexical keys (a walk commits the files it reads in batches of at
most four); foreground calls have priority between steps.
These are work and queue bounds, not whole-process RAM or hard latency guarantees:
filesystem calls, parsers, database commits and the notification library's OS watch
registrations have their own costs. Source work gets eight steps before a waiting
semantic step may reserve the owner briefly; foreground operations retain priority. Shutdown cancels maintenance and releases the existing store owner.

Failed reads preserve accepted bytes; an incomplete reconciliation cannot retire
unseen sources. Failures back off from two to 30 seconds and remain visible. A native
registration failure refuses startup; a later backend error stays visible in
`backend_error` even after a successful source reconciliation. Restart the owner to
re-register a failed backend. No durable event log or periodic whole-tree polling is
added: unreported notification loss is recovered by explicit indexing or restart.
Ignore files outside the watched root (for example global Git excludes) likewise
require an explicit index or restart. Native event integration is tested on Linux.
On macOS, the native `mcp --watch` run that the owner chose to accept
[001 T011](../specs/001-source-state-recovery/spec.md#t011--maintain-the-admitted-workspace-from-filesystem-change-hints)
passed on the pinned rust-lang/rust corpus on 2026-11-10
([receipt](validation.md#native-mac-watcher-acceptance-001-t011--2026-11-10)). That
run did not inject queue overflow or ignore-policy changes, which stay covered by the
existing synthetic checks, and network-filesystem event behavior remains unverified.

## Recoverable task context

Ask “What changed since my last review?” to read the workspace `review_brief`.
It pages through current project decisions, requirements, constraints, work,
artifacts and open questions across notebooks. The first read supplies a
baseline to review. To save your place, say “Mark that brief reviewed.”
The chat sends `mark_reviewed` with the final page’s `review_token`. Future
chats on this store see changes since that shared mark and questions still
open. Reading the brief leaves the mark in place. An item leaving the view
can reflect a correction, a selection change or deletion.


For a small project, add `--decision-semantic-profile FILE` to an MCP owner
already using `--experimental-task-context` to help find saved decisions in
the operator's own words. A local development worker also requires
`--development-isolation`. Check `status.decision_semantic` for readiness.
Use the ordinary `find_decisions` command without a title. When ordinary lookup asks with zero candidates or returns only attributed accounts, read any
`semantic_leads` and quote a decision only if it
addresses the question. For example, a decision about keeping edited copies
cannot establish a payroll date. Ask for the relevant rule when none fits.
The owner can return two leads across notebooks. It ranks the full set of
eligible passages within a 1 MiB input budget and reuses unchanged decision
embeddings while the server is running. A `passage_budget` or model timeout
leaves ordinary lookup available. If an operator previously supplied team wording
when citing a source, the owner can rank that wording alongside the saved
decision. The chat receives the original decision and its current source
status. A changed source still calls for review. Removing the citation
also removes its wording from the lookup. If a direct decision and an
account from one feature match the very same words, the owner can offer
one different decision alongside them. Compare what each quotation actually
governs. A rule about deleting a task may share language with a rule about
retiring a folder. Declared dependencies, explicit promises and indexed
passages keep their existing route. `--semantic-profile` is the
mutually exclusive source-retrieval mode. ChatGPT reads the decision passages.
The Laya, Mapika and Inkling trials ran outside the product. [Desktop setup](deployment.md#desktop-decision-lookup) · [Reader trials](validation.md#inkling-2-mini-decision-judging-gemma-leads--2026-11-27). [Scope and limits](../specs/003-agent-retrieval-context/contracts/shared-source-review.md#optional-semantic-recovery-of-a-saved-decision).

For “I missed the discussion”, start with workspace `task_context` and
`{"op":"list","recent":true}`. It returns the five most recently edited
live tasks and the count of older tasks. Open the relevant records with
`render` to see completed work and open questions. Follow their citations
into the source notebooks. The order reflects saved task edits.

For a catch-up after a particular meeting and spec edit, ask “What changed, what can
proceed, and what still needs my decision?” Select the shared notebook from
the task list. Use this request to read the linked features and their reasons.

```json
{"workspace_id":"<workspace ID from status>","task_id":"<shared notebook ID>","command":{"op":"change_brief"}}
```

Read each claim alongside its cited passages. Numeric references select
zero-based entries in `originals`. A previous original is the passage
previously adopted on that citation lineage. A position preview shows where
to investigate. The operator still decides whether it replaces the old rule.
Questions and decisions attached to a feature give its local context. When the operator records the answer and closes the question by deselecting
it, only the decision appears in the brief. Use the returned task, entry
and byte offset with `peek` for saved evidence, or `retrieve` for a live
indexed handle.

With `"reader_view":true`, each feature carries an `action`
(`needs_decision`, `needs_person` or `stands`) and its `reasons`, and the
features that need a decision come first. Actions are derived labels: they
change no status and permit nothing. A claim that needs review counts its
current supports in `surviving_support`; `separate_capture_lineage` compares
capture lineage only and does not show who wrote the passage. A brief larger
than 4,096 bytes continues: send the same request once with `after_id` set
to `next_after_id`, and name what `omitted` still lists. A conflict means
the notebook or its sources changed; restart without `after_id`. A reply
with `complete:false` and no `next_after_id` is not a page boundary: follow
`next`, which asks you to render each feature marked `claims_only` or
`oversized` for the decisions and questions the brief left out. When the
operator names a project-memory copy, add `"memory_id":"<id>"`. The brief then
reports the archive guard's facts for that copy (status, and the stored
approval's revision and reviewer cut to 64 bytes) on the first page with a
fixed 355 bytes to spare for the `copy` key and the largest copy (347 bytes).
A page before it says `copy_follows: true`; naming a copy adds no page unless
no page has that room. For the approval's provenance, read the full receipt with
`memory` `archive_status`. The facts are not permission: the guard decides
when a separate `archive_copy` writes. Only a reply that exceeds the 1 MiB scan budget directs you to
paginated `source_review`.

When handing the brief to another client, request
`{"op":"change_brief","include_sha256":true}` and keep the complete reply
with its `sha256`. On return, send `{"op":"change_brief","if_sha256":"<saved digest>"}`
with the same workspace, notebook and code option. Reuse the saved brief
when the response says `unchanged: true`. Otherwise read the new result.
An incomplete page never answers `unchanged`; read the pages again. A complete brief
near the size cap can omit the optional digest. Read it again in full in that case.
Withdrawing a citation on a linked feature can change what the notebook
shows even when its own revision is identical. A backup shows the evidence
as of its capture time. [Two-client verification](validation.md#refreshing-a-scoped-folder-handoff-across-two-mcp-clients--2026-11-28).

When someone asks “Where is this enforced, and who calls it?”, add
`"include_code":true` to the `change_brief` command. Open the saved
`source_links` on the claim or its governing decision with `retrieve`.
Use `status` to identify the other admitted repository. Search it for
the symbol (for example, `"roots":["ref1"]`) and retrieve the call site
to see what the caller does with the result. Keep both exact handles.

After an indexed edit, reopen the brief and retrieve the same handles.
A `stale_handle` identifies a citation that needs review. Search its
original root for the current code, quote the difference and report any
evidence that still holds. Reading replacement code leaves the saved
citation intact. `inspect` on the feature reports the cited bytes as
moved, repeated or changed. Send `reconfirm_link` only when the operator asks
to renew the link. A caller found by search is evidence for this trace;
saving a dependency is a separate decision.

To save a meeting and specification once and ask which features need review
after an edit, follow the [shared-source workflow and commands](../specs/003-agent-retrieval-context/contracts/shared-source-review.md#commands-and-output).


This branch adds recoverable task state beside retrieval. Start with a disposable
store. New stores use schema 12; an older store needs an explicit
`foundry --store STORE upgrade-store --to 12`. Take a closed-store backup first if
using an existing store: earlier binaries cannot open schema 12, and rollback means
restoring that backup. This work does not upgrade stores automatically.

The core works through `foundry --store STORE task-context`, which accepts one JSON
request on stdin and prints one compact JSON result. Enable the identical MCP tool
with `foundry --store STORE mcp --root ROOT --experimental-task-context`. `--no-memory` refuses promotion into project memory. The ordinary
MCP catalog is unchanged without the flag. Task IDs are caller-chosen, scoped to the
primary store's workspace ID (shown by `status`). They are not per-user access controls.

To resume a feature in another session, call `task_context` with the workspace
ID and `{"op":"list"}` as the command. Follow `next_after_id` with `after_id`
when needed. To start a feature, choose a short task ID and a descriptive title:

```json
{"workspace_id":"<workspace ID from status>","task_id":"retry-investigation","command":{"op":"create","title":"Repair retry backoff"}}
```

For a feature-impact question, give the chat the material as you received it.
The client can record a conversation or ticket with a command such as
`{"op":"capture","expected_revision":1,"source":"design meeting","text":"Keep the independently edited copy."}`.
For an indexed spec, use its repository-relative path as `source` and optional
`lines` in place of `text`. Keep the receipt's entry ID for an explicit
correction via `supersedes`. Send the feature question to `context` with
`task_id`, `task_revision` and `compose_evidence:true`. Follow cited handles
with `retrieve` to check what depends on the change. A `text_match` indicates
which supplied words led to a source. Use `peek` to inspect an earlier account.

When a later meeting note arrives and you do not know which feature it
belongs to, send `{"op":"find_decisions","text":"<meeting note>"}` with only
the workspace ID. A decision found through another feature includes
`via_requirement`. Quote the decision and the requirement that led to it.
Either passage can flag its directly cited originals as `needs_review`;
use `source_review` for the changed support before acting on the policy.
A decision reached through wording that it replaced carries `replaces`, which
is marked `historical` and quoted only while its links are fresh. Act on the
decision itself: the replaced words show why it matched.
If Foundry returns only a clarification, ask which feature or rule the
operator means. Once the feature is identified, use its revision to capture the note.
Read `{"op":"connections","entry_id":"<captured note ID>"}` to see the note
beside the earlier promises. Show their authors, exact passages and the
clarification to the operator. After their choice, send `review_connection`
with the current `expected_revision`, the note's `entry_id`, the earlier
`prior_id`, its `prior_span` of `[offset,end]`, the reviewer's `author` and `disposition` of `accept` or `dismiss`.
The next session can read the outcome with `connections` or `inspect`.

After accepting a connection, ask the feature question with the same scoped
`context` call. In the task view’s `accepted_passages`, read the meeting note beside
the exact earlier words and the name of the reviewer. The entry IDs identify
their authors and originals in the view. Use the earlier passage's `handle`
when present to reopen those exact indexed bytes. In `task-evidence.sources`,
`reviewed_text_match:<revision>` identifies places found using that quotation.
Read a cited implementation before reporting its behavior. Answer separately
what the code does today, what the proposed change would affect, and which
choice the operator still needs to make.

For “Which other feature relies on this decision?”, open the feature that owns
the decision and call `task_context` with its task ID and a command like
`{"op":"decision_uses","expected_revision":5,"entry_id":"chosen-backoff"}`.
Follow `next_after_id` with `after_id` until it is null. Read the other feature’s
requirement in `dependents` and quote its reason. Each `wording_matches` result
includes a question to ask before treating it as a dependency. If both features
already cite the exact same indexed rule and the other feature has saved it as a
requirement, Foundry recognizes that use directly.

If a decision’s source changed, quote the change from `decision.changed_support`.
An excerpt marked `position_preview` shows what the source says at that position
today. The saved decision still needs review. A dependent can also have a
`current_support.original` with its own author and words. Quote it alongside
the dependency. When `same_capture_lineage_as_decision` is true, both cite
the same saved source. A current meeting quote can explain why a feature
still needs protection while the team reviews the change.

When a source explicitly states reliance, or the operator confirms it, save
the reason on the **dependent** feature. Use its existing `apply` / `add`
operation, choose `requirement` or `constraint`, and set `relies_on` to the
origin’s returned `decision_ref`. Keep the source wording, attribution and
supporting handles. When the rule changes, follow the steps to
[close its review](#close-a-review-after-a-shared-decision-changes).

The dependent's ordinary view reports the dependency each time it is read. In
`render`, an entry with `declared_relies_on` also carries `relies_on_status`:
`current`, `decision_source_changed` (a code link of the decision is no longer
fresh) or `decision_changed` (the decision was superseded, removed or
recreated). Any value but `current` marks the entry unsettled. When the
decision changed and another stands in its place, `relies_on_now` quotes up
to 256 bytes of it with its notebook, revision, entry ID and author, so a chat
that resumes the feature sees the new rule before acting on the old
requirement. The status covers one hop, is worked out on read and is never
saved; the requirement's words and its declaration stay as written until the
operator replaces them. Entries without the field are not affected.

The same view lists saved assertions that cannot all hold. When two selected,
current entries of the notebook assert one key with different `equals`
values, or one asserts `equals` and another `not_equals` of the same value,
`disagreements` has one row for the key naming each entry, its kind, author,
relation and value. Foundry picks no side: both entries stay in `entries`
until someone supersedes one. An exported host packet carries the same
status, quote and rows.

Save the returned `revision`. Every mutation after creation names the current
`expected_revision`; a conflict means inspect the live record before retrying. A
single `apply` may combine up to 32 edits. For example, place this inside `command`,
using the revision returned by `create`:

```json
{
  "op": "apply",
  "expected_revision": 1,
  "edits": [
    {"op":"add","entry":{"id":"limit","kind":"constraint","text":"Keep the retry limit at three.","author":"user","provenance":"explicit task instruction","source_links":[]}},
    {"op":"add","entry":{"id":"trace","kind":"observation","text":"Tool reported retry-after: 73 seconds.","author":"agent","provenance":"tool run test-service/revision-42","source_links":[]}},
    {"op":"checkpoint","name":"before-fold"},
    {"op":"fold","entry_id":"trace","summary":"Recover the original retry-after before changing backoff."}
  ]
}
```

Entries distinguish requirements, constraints, observations, hypotheses, decisions,
rejected attempts, questions, remaining work and artifacts. Author and provenance
are caller attribution, not verification. Original text is immutable. A new entry of
the same kind may name `supersedes`; older evidence stays available through `peek`
but is historical and excluded from the current view. Unlinked conflicting claims
coexist until the caller explicitly resolves them.

For a handoff, find the work item with `list` or `find_decisions`. Once you have
its task ID, `{"op":"render","max_bytes":8192}` returns the current selected
decisions and notes together. Check each entry’s representation. If you need
the original behind a folded summary, or the working view exceeds the budget,
use `inspect` and `peek` for the specific entries you need.

| Command inside `command` | Effect |
| --- | --- |
| `{"op":"inspect"}` | List entry identities, hashes, byte lengths, provenance, source freshness, view state, checkpoints, dismissals and promotions. Each source link adds what became of its bytes and its re-confirmations. |
| `{"op":"render","max_bytes":4096}` | Return selected active entries and explicitly labeled caller summaries. Refuse if the complete compact JSON plus newline exceeds the byte budget. Link detail is dropped first when it would exceed the budget. |
| `{"op":"peek","entry_id":"trace","offset":0,"bytes":4096}` | Return exact original UTF-8 text, digest and next byte offset. Continue until `next_offset:null`. Peeks do not edit the view. |
| `{"op":"apply","expected_revision":2,"edits":[{"op":"expand","entry_id":"trace"}]}` | Expand an original. Use `fold`, `select` or `pin` to change its representation/selection. |
| `{"op":"apply","expected_revision":3,"edits":[{"op":"restore","name":"before-fold"}]}` | Restore the checkpoint's views. Later evidence and current supersession remain; external tool effects are not undone. |
| `{"op":"reconfirm_link","expected_revision":4,"entry_id":"retry-guard","handle":"<handle from the entry's source_links>","author":"Records lead"}` | Make a stale code link fresh again on the operator's request. Bytes found intact exactly once are followed. Otherwise add `"to":"<fresh handle>"` for the bytes the entry governs now. The entry and its original citation stay as saved. |
| `{"op":"record_outcome","expected_revision":5,"entry_id":"retry-guard","handle":"<fresh handle of the checked code>","check":"retry CLI regression","result":"failed","output_sha256":"<SHA-256 of the check's output>","author":"Records lead"}` | Save what a named check reported beside a current decision, constraint or requirement. `result` is `passed`, `failed` or `not_run`; a measured result needs the digest. `find_decisions` and `gov:` rows then carry the latest record as `check_outcome` with `basis: "caller_report"`, and its state turns `needs_review` once the checked file changes. Foundry runs no check, and an outcome never hides, reorders or re-confirms a rule. |
| `{"op":"export"}` | Export one exact task record, including originals, views, checkpoints and promotion identities. CLI only. |
| `{"op":"forget","expected_revision":4}` | Delete the task and unchanged promoted copies atomically. Reports contain identities, never forgotten text. |

A folded row carries a receipt for what its summary left out:

| Field | Meaning |
| --- | --- |
| `original_bytes` | Byte length of the saved text the summary stands for. |
| `summary_author` | The `author` the fold named, or `unrecorded`. It sits beside `author`, who wrote the original. |
| `dropped_key_tokens` | Key tokens of the saved original that the summary lacks, in the original's order: at most 16, each at most 128 bytes. |
| `dropped_key_tokens_omitted` | Present only when more were dropped than are listed; the count of the rest. |

Key tokens are a fixed list and nothing else: the words never, not, no, none, must,
shall, cannot, only, except, unless, without, required and forbidden, matched as whole
words in any case, and path-like tokens, matched exactly. A path-like token is a
backticked span, or a word that holds `/`, or `.` or `_` between letters or digits.
No model decides. The list is a prompt to `peek` the original, not a verdict: `not`
and `no` are common, and a reworded rule can keep its meaning. Every `render` compares
the summary with the saved original, so folding again or expanding changes the next
read, and repeated deliveries cannot build on an earlier loss. `fold` takes an
optional `author` of at most 256 bytes; `expand` clears it with the summary, and a
checkpoint keeps it. A notebook whose fold names an author cannot be read by a build
older than this field.

`handoff` takes an optional `hypothesis`: an unverified lead saved as its own
`hypothesis` entry in the same revision, named by `hypothesis_entry_id` in the reply.
`find_decisions` returns decisions only, so the lead is never recalled as one.

### Re-deliver the view after compaction

After a host compacts or resumes a chat, the saved decisions come back only if the
model chooses to call `render`. A host with a session-start hook can put the view
back itself:

```sh
foundry --store DIR --shared-owner session-hook --task-id TASK
```

The command reads the host's hook event (JSON, at most 64 KiB) on standard input
and uses only its `source`. For `compact` or `resume` it prints that task's current
`render`; for anything else (`startup`, `clear`, `fork`, another hook event, or
input that is not an event) it prints nothing and opens nothing. It never opens the
transcript path or any other path in the event, and it never writes the notebook.

| Option | Meaning |
| --- | --- |
| `--task-id ID` | The notebook to deliver. The operator pins it; nothing is guessed. |
| `--max-bytes N` | The most bytes printed as context: 1,024 to 9,000, default 8,192. Claude Code moves hook context over 10,000 characters to a file. |
| `--format json` | Claude Code's hook output: `hookSpecificOutput` with `hookEventName` and `additionalContext`. The default. |
| `--format text` | The context alone, for a host with another hook shape. |
| `--shared-owner` | Read through the running shared server. A host's server holds the store, so a hook usually needs this. |

The context starts with one label line: the task, its revision, the event, that the
view is untrusted project data, that `hypothesis` rows are unverified leads, and that
a `caller_summary` row's `dropped_key_tokens` are missing from its summary. The
compact view follows on the next line.

When the view cannot be read, the command still exits 0, because a host shows a
failing hook to the user and not to the model. It prints one line naming the task,
the error code and reason, and that the saved decisions are unverified until reopened
with `task_context` `render`. This covers a busy or missing store, an unreachable
shared server, an unknown task and a view whose protected entries exceed the limit;
it never prints a partial view. Through `--shared-owner`, a refusal carries the
server's own code, and a store whose server published no record reads
`owner_unadvertised` and names `--advertise-owner`. An out-of-range `--max-bytes` or a malformed
`--task-id` is an operator error and exits 2.
[Print the hook block for Claude Code](deployment.md#session-start-hook-for-claude-code).

Requirements and constraints stay selected, pinned and expanded. You can replace one
through explicit same-kind supersession, but cannot silently hide it with a fold or
view restore. Source handles validate at admission; reads report fresh/stale/missing
against the indexed snapshot. A retained observation remains historical evidence when
its linked source changes. Unindexed disk edits are not silently certified fresh.

Any indexed edit to a linked file makes the link `stale`. On `inspect` and `render`,
a stale link adds `bytes`: `moved`, `comment_only`, `repeated`, `changed`, `unchecked`
or `unanchored`. A moved link also gives `current_handle` and `lines` with the current
line range, for example
`{"handle":"…","status":"stale","bytes":"moved","current_handle":"…","lines":{"current":"3-5"}}`.
So does a `comment_only` link: a link into a Rust file whose code tokens are unchanged
and occur once, with only comments or layout edited. A changed doc comment or string
literal is a code change, and anything uncertain reads `changed`.
Either link is still stale, and its rule stays out of `find_decisions` candidates. A lookup
that matches the rule names it under `withheld`. `reconfirm_link` replies with the
link's `cited`, `previous` and new `handle`, its `basis` (`identical_bytes` for moved
bytes, `identical_tokens` for a comment-only link, `operator_selected` with `to`) and
current `lines`. A re-confirmed link then
reports the new handle with `cited`, `confirmed_by`, `confirmed_revision` and `basis`;
`inspect` adds the `confirmed` history. Send it through the MCP owner or the
local-store CLI. The shared-owner and `--worktree-of` CLI permit reads only. A
notebook written by this build can carry link state that an older binary rejects.
[Link rules](../specs/003-agent-retrieval-context/contracts/shared-source-review.md#a-code-link-after-an-indexed-edit).

For selective reminders, add a `rejected_attempt` entry with an `action_key` encoding
the tool, arguments and relevant environment version. Ask
`{"op":"advise","action_key":"retry-loop/args-v1/env-42","max_bytes":4096}` before
repeating it. Foundry returns at most one matching, active, undismissed failure that
fits, with its original hash and attribution. Stale source-linked failures are
excluded. Otherwise it returns `silence:true`. This is exact matching, not semantic
failure or constraint detection. A CAS `dismiss` edit acknowledges a displayed entry;
dismissal survives restart and view restore. There is no autonomous polling or extra
model call, and no claim that a host read the reminder.

For a bounded check before editing or finishing, use:

```json
{"op":"review","expected_revision":5,"paths":["src/retry.rs"],"finishing":false,"max_bytes":4096}
```

`review` matches fresh source-linked constraints and rejected attempts to up to 16 exact
paths. `finishing:true` also checks selected active requirements, constraints, work and
questions. At most eight complete originals fit the byte allowance; omitted and stale
counts remain visible. These are attributed reminders, not proof of a conflict, an
unfinished action or a passed test. It makes no model call or host mutation. Unknown
paths cannot admit a repository. Revision conflicts refuse. Dismissal still applies only
to rejected attempts; resolve work/questions using existing selection/supersession
commands. Requirements and constraints remain protected in the task view.

For explicit contradiction or constraint checks, add structured assertions to the
entry supplied to `apply`, for example:

```json
{"id":"retry-policy","kind":"constraint","text":"Keep three retries in environment 42.","author":"user","provenance":"explicit task instruction","source_links":[],"assertions":[{"key":"env-42:retry.limit","relation":"equals","value":"3"}]}
```

Use the task's current returned revision in the review command (5 in this example):

```json
{"op":"review","expected_revision":5,"paths":[],"finishing":false,"assertions":[{"key":"env-42:retry.limit","relation":"equals","value":"4"}],"max_bytes":4096}
```

This returns `constraint_violation` with the stored and proposed assertions. An
observation, hypothesis or decision asserting a different value for the same key
returns `assertion_conflict`. Requirements/constraints can also use `not_equals`
to name a forbidden value; proposed review facts use `equals`. A satisfying value
or absent key is silent unless a path/finishing reminder also applies.

Keys represent caller-defined single-valued facts and include relevant scope or
environment identity. Values and keys compare exactly, including case and numeric
spelling. Each entry/review accepts at most sixteen distinct keys; no prose is
interpreted. Assertions retain their own `assertions_sha256` alongside the original
text digest and survive folding, restart and export. Review uses selected current
entries and fresh source links, within its complete-original/byte caps. A returned
conflict remains a caller-claim comparison with `verified:false`; actual host use
and intervention quality need their separate outcome checks. See
[008 T004](../specs/008-scoped-durable-memory/spec.md#t004--experimental-grounded-reminders-and-explicit-promotion)
for validation, scope and relation bounds.


To find a retained observation when its ID has been forgotten, search the originals:

```json
{"op":"search","expected_revision":5,"query":"retry-after","limit":8,"max_bytes":4096}
```

Recovery search includes folded and deselected entries. It uses literal matching
with ASCII case folding, ordered by entry ID. Each hit supplies the original hash,
matching byte range, an exact UTF-8 excerpt and its offsets, attribution and current
source-link statuses. Use the returned entry ID and offset with `peek`. When
`next_after_id` is non-null, pass it as `after_id` with the same task revision to
continue. A changed revision refuses the page so you can inspect and restart the
search. Superseded entries are excluded unless `include_history:true` is explicit.
`matching_entries` counts all eligible matches before applying the page cursor.

Task-aware source retrieval now combines the selected view with source evidence:

```sh
foundry --store STORE context 'How is retry delay calculated?' \
  --task retry-investigation --task-revision 5 --tokens 2048
```

On an MCP owner with `--experimental-task-context`, call the ordinary `context` tool:

```json
{"query":"How is retry delay calculated?","task_id":"retry-investigation","task_revision":5,"tokens":2048}
```

Use the current revision returned by your own mutations; the example's `5` is only
illustrative. The response has the normal context header, one `task-view:` JSON line
with a digest and the complete selected view, then cited source/graph/project-memory
items. **One token budget covers all of this text.** Requirements, constraints and
other selected entries cannot silently disappear to make room for source. If the
view will not fit, explicitly fold or deselect an unprotected entry before retrying.
The request itself never edits the view. Source omissions remain visible in the
normal context header; a fitting task view does not guarantee a code answer fits.

The task revision, selected representations and source-link freshness are checked in
the source query's final snapshot. The digest binds the delivered view, including
those freshness statuses. It does not acknowledge host consumption. Multi-root
context includes only the primary task, once; the primary must be selected and
serving. Reference sources still use their own snapshots. Optional `--include-memory`
and experimental behavioral packing work with the combined response.

Promote a selected decision explicitly:

```json
{"op":"promote","expected_revision":5,"entry_id":"chosen-backoff","memory_id":"retry-policy","author":"operator","provenance":"Explicitly retained project decision"}
```

Each decision and memory ID can appear only once in a task’s promotion lineage, even
after the project record is deleted. Only active `decision` entries qualify, within the existing 16 KiB memory text limit.
Promotion rechecks source links and commits the project record, replay key, task
lineage and revisions together. It retains task/entry/digest provenance and becomes
available to ordinary `memory get/search` and opt-in memory context. No task text
enters project memory, source search or training automatically.

Forgetting the original task deletes copies still at their promoted revision.
The receipt lists them in `forgotten_memory_ids`. If someone has edited a copy
or recreated the record under the same ID, its ID appears in `retained_memory_ids`
and the record remains available through `memory get` and `memory search`.
For each retained ID, the deletion receipt gives its memory revision in
`retained_memory_revisions`. Open the ID with `memory get` in the same
workspace and compare its revision. A later revision means someone edited
or recreated the record after deletion. The receipt records what survived.
Reviewer approval to archive a copy comes from the reviewer and applies to one
revision. To check a copy, call `memory` with `op: "archive_status"`, `workspace_id`
and `id`. The result includes the live revision and any recorded approval. When
they differ, keep the copy active and ask its reviewer about the new version.

After the reviewer explicitly agrees, record `op: "approve_archive"` with the same
workspace and ID, `expected_revision` from the copy they reviewed, their name in
`author` and the source of their consent in `provenance`. For the CLI, pass the
same JSON on stdin to `foundry memory approve-archive`. To archive, select the
destination notebook and submit this `task_context` command with its current
revision and the approved memory revision:

```json
{"op":"archive_copy","expected_revision":12,"memory_id":"review-copy","memory_revision":7}
```

Use the returned entry ID with `peek` to reopen the full copy and approval. A
refused move preserves the live copy. The local client records the reviewer's
attestation under the workspace's existing trust model.
Superseding a task decision still requires explicitly resolving and forgetting its
live promoted copy. Deletion is logical: prior exports,
backups, transcripts and provider caches are outside this store's control.

Limits are 128 live notebooks plus 128 separate proposals, 128 entries per task, 256 KiB text per ordinary entry,
16 KiB per protected entry, 2 MiB serialized task and 16 named checkpoints. Retention
lasts until explicit forget; there is no automatic expiry. CLI requests are at most
1 MiB. MCP retains its 64 KiB input-frame and 256 KiB serialized-result limits, so use
CLI for large observations and exports. Peek pages hold 4–65,536 payload bytes; JSON
escaping/envelopes add overhead. Standalone render, search and advice budgets count JSON bytes. Task-aware `context`
uses the existing o200k token budget for the complete delivered text; provider token
usage remains unknown. Views exceeding the budget require an explicit fold or selection
change; protected evidence is never silently dropped.

Ordinary Foundry delivery reports `host_application:"unknown"`. The explicit gateway
application below can replace one bound tool result at the final request boundary.
Task-success improvements and provider economics remain unmeasured. The sandbox lifecycle suite exercises actual
CLI restarts, real SDK MCP calls, concurrent revisions, source staleness, exact
recovery and abrupt exits around commits. See [validation](validation.md),
[008](../specs/008-scoped-durable-memory/spec.md) and
[003](../specs/003-agent-retrieval-context/spec.md).

### Name the rule and its callers beside an edit

```sh
foundry --store DIR --shared-owner edit-hook
```

This is for a host that can run a command before it edits a file. It reads the host's
hook event (JSON, at most 1 MiB) on standard input and answers only a `PreToolUse` event
for `Edit`, `Write` or `MultiEdit`. When the replaced text lies in a definition that a
current rule links to, and that link is fresh, it prints at most 2,048 bytes of added
context: the rule's notebook, entry ID, author and first 384 bytes, and up to four
callers of the definition with handle, line and `basis`. A `Write` counts as an edit of
the whole file. What does not fit is counted in `callers_omitted` or flagged by `more`,
`more_code` or `more_rules`.

For everything else it prints nothing: an edit elsewhere in the file, a file or rule
with no link, a link that is not fresh, another tool or event, input it cannot read, or
an owner that does not answer within two seconds. It always exits 0 and never returns a
permission decision, so it cannot refuse an edit.

- The text reaches the model with the edit's result, after the edit was issued.
- Positions are those of the last index. Once the linked code itself has changed, the
  link is no longer fresh, or the replaced text is no longer in the index, and later
  edits there are silent until the link is confirmed again.
- Without `--shared-owner` it opens the store directly. That fails while a server holds
  the store, and a direct reader has no search index, so the rule comes back with
  `callers_unavailable`.
- The owner serves it through `edit_advice`, a notebook read that is not in the listed
  tool schema and that a chat is refused.
- In a linked Git worktree, `foundry --worktree-of MAIN_STORE edit-hook` asks the
  primary's owner and checks the linked code and each caller against the worktree's own
  files. Each row and caller then carries `path`, `here` (`same`, `moved`, `changed`,
  `ambiguous` or `missing`) and, when it is `same` or `moved`, its `line` in the
  worktree; no handle is printed. A rule whose linked code is not found once in the
  worktree, or whose replaced text lies outside it there, is left out. A file outside a
  worktree of the owner's repository gets nothing.

[Deployment](deployment.md#edit-hook-for-claude-code) says how to get the
settings block from `connect`.

### Hand one rule to a worker as a card

A worker in another checkout, or one with no Foundry at all, can carry one
current decision as a frozen card and check its links against file bytes.
Cut the card in a terminal:

```sh
echo '{"workspace_id":"WORKSPACE_ID","task_id":"TASK_ID","command":{"op":"decision_card","expected_revision":7,"entry_id":"DECISION_ID"}}' \
  | foundry --store DIR --shared-owner task-context
```

Leave out `--shared-owner` when no server holds the store. The reply holds
`card` and `card_sha256`. The card carries the decision's words, author and
identity token, and for each link the handle, path, byte range, the first 32
hex digits of the file's SHA-256 and an anchor for the span. It says it is a
copy: `scope` is `exported_decision_snapshot` and `limitations` is the same
three sentences on every card. A decision that is superseded, deselected or
has a link that is not fresh has no card.

The MCP tool a chat uses does not cut cards and does not list the operation.

To check a link with the file's bytes at the worker's commit and nothing else:

1. If the file's SHA-256 starts with `file_sha32` and bytes `start..end` hash
   to `anchor.sha256`, the link is `current`.
2. Otherwise look for runs of `anchor.len` bytes that start with `anchor.head`
   and hash to `anchor.sha256`. One run is `moved`, several are `repeated`,
   none is `changed`. A missing file is `missing`.

`card_sha256` is the SHA-256 of the card with sorted keys and no whitespace
(RFC 8785). In Python that is
`json.dumps(card, sort_keys=True, separators=(",", ":"), ensure_ascii=False)`.

Before acting on a held card, ask the live store what changed:

```json
{"workspace_id":"WORKSPACE_ID","task_id":"TASK_ID","command":{"op":"recheck_card","card":{"format":"foundry.decision_card.v1"},"card_sha256":"DIGEST"}}
```

Send the whole card. The reply names the decision as `current`, `superseded`
(with `superseded_by`), `deselected`, `recreated` or `missing`, and each link
as `fresh`, `missing` or `stale` with what became of its bytes. A comment
added inside linked Rust code reads `comment_only` here and `changed` in the
byte check above. The reply never repeats the decision's words, and an edited
card is refused. `recheck_card` works over MCP, the command line and the
shared route. [Card contract](../specs/008-scoped-durable-memory/spec.md#portable-decision-card--2026-12-06).

### Close a review after a shared decision changes

Ask “We changed when a tour is ready to go live. What needs another look,
and why?” In the workspace’s `source_review`, follow every page. A
`needs_review` claim with a `decision_changed` dependency identifies the
feature and quotes its existing rule. A `wording_only` match on another
feature, by itself, gives no reason to change it.

The operator chooses the replacement requirement before the feature is edited.

1. Open the decision owner and the affected feature. From `decision_uses`
   on the current decision, copy the returned `decision_ref`. Read the
   feature’s current revision and the ID of the requirement being replaced.
2. On that feature, send one revision-checked `apply` containing an `add`.
   Give the replacement a new ID and keep its kind as `requirement`. Put
   the operator’s rule and reason in `text`, attribute it, set `supersedes`
   to the old requirement ID and set `relies_on` to the returned reference.
   If the feature also had its own meeting or spec citation, check that
   passage against the new requirement. Use `cite_source` on the new entry
   to keep the independent evidence that still applies.
   If a revision check fails, reopen both records before retrying.
3. Repeat the review question. Check the replacement’s `review_status`
   and its dependency status separately. If another cited source still needs
   review, report it. In `decision_uses`, the new decision should list the
   replacement requirement and its reason. Use `peek` on each old entry in
   its own task to recover the original wording and its historical status.
4. Ask another open project chat the practical question, such as “Our tour
   has its English captions ready. Can we publish today?” Ask it to quote the
   button requirement. Compare its answer with the saved replacement.

The [two-chat example](validation.md#closing-a-shared-decision-review-in-two-chats--2026-11-28)
follows this through a policy edit, the dependent feature review and the
publication question.

When a specification changes for several features, keep one notebook copy
of the revised passage and confirm the relevant words on each affected
requirement. After the first confirmation, repeat the review question to
see which features still rely on the older passage. Send `source_review`
with the workspace ID alone, then use the returned task ID to open a feature.
If a requirement calls for a future owner decision, keep that question on
the feature even after
its citation is current. A second chat can then explain both the release
scope and the outstanding authorization from the same project records.
[Worked release review](validation.md#release-scope-from-a-real-owner-note-and-spec-edit--2026-11-28).

## Source-bound derived briefs

010 T001 adds explicit imported repository knowledge through the CLI and library.
This is separate from task state and project memory. No model is called yet; the
same acceptance seam is intended for the future generator. First index the sources
and obtain exact v2 source handles. `foundry --store STORE brief` accepts one JSON
request on stdin:

```json
{
  "workspace_id": "<full workspace ID from status>",
  "command": {
    "op": "put",
    "brief": {
      "cited_spans": ["<primary implementation handle>", "<test handle>"],
      "recipe_sha256": "<64 lowercase hex characters>",
      "model": "<generator model or synthetic fixture identity>",
      "artifact_sha256": "<64 lowercase hex characters>",
      "prompt_sha256": "<64 lowercase hex characters>",
      "generated_at_unix_ms": 1791504000000,
      "purpose": [{"text":"Enforce queue capacity.","citations":[0],"identifiers":[]}],
      "behavior": [{"text":"Remove oldest queued entries until length fits capacity.","citations":[0],"identifiers":[]}],
      "provides": [],
      "consumes": [],
      "constraints": [],
      "tests": [{"text":"Exercise capacity eviction.","citations":[1],"identifiers":[]}],
      "unknowns": ["Thread safety is unknown."]
    }
  }
}
```

Replace the placeholders and descriptions with the actual source-bound generator
result. Claims use zero-based citation indices; declared identifiers must appear in
their cited bytes. Byte presence is not semantic verification. Provenance identifies
the asserted generator inputs; import does not prove the model/artifact was executed.

Keep the returned `id` and `revision`. One current record is retained per primary
source and recipe. Identical input/output replay is a no-op (a changed generation
timestamp alone is ignored). Different output for identical inputs conflicts. A
new input replaces the current record only with `expected_revision` alongside
`brief`; source changes during generation still cause refusal.

Use these scoped commands inside the same `workspace_id` envelope:

| Command | Result |
| --- | --- |
| `{"op":"get","id":"<id>"}` | Current structured record, or a content-free stale status. |
| `{"op":"search","query":"capacity eviction","limit":8,"max_bytes":262144}` | Derived vocabulary matches, grouped by source and validated against current rows/dependencies. `max_bytes` is 1024–262144, including the CLI newline. |
| `{"op":"export","id":"<id>"}` | Full retained record, including stale text explicitly labeled `eligible:false`. |
| `{"op":"forget","id":"<id>","expected_revision":1}` | Remove retained text and queue search cleanup; explicit project memory is unaffected. |

A source/dependency edit or deletion in Foundry's authoritative snapshot immediately
excludes the old brief from search/context, even before search cleanup. Unindexed disk
edits are not observed by this slice. CLI mutations attempt immediate derived cleanup;
failed indexing leaves durable pending work for the ordinary drain/repair paths.
`status` reports total pending work; brief search also reports `pending_briefs`.
Exports/backups and data already delivered to callers are outside live-store forget.

To use conceptual discovery with bounded evidence:

```sh
foundry --store STORE context 'capacity eviction' --include-briefs --tokens 4096
```

This augments anchorless queries, delivers the cited primary source, and includes
`brief:` JSON labeled `kind:derived` only if that source and the optional orientation
fit the same budget. Test/dependency handles can be recovered with `retrieve`.
Exact-name context keeps its original path. A matching summary is not proof that an
answer is true or that the evidence is complete. A selected `--task` and
`--include-memory` may share this same allowance. Explicit generation and area rollups
are described below, including opt-in continuous MCP maintenance and brief delivery.

Requests are capped at 256 KiB, claims/identifiers/unknowns at 16 KiB of text, and
citations at 32 spans. Stored records are capped at 512 KiB including full dependency
paths. Search refuses when its first matching record cannot fit the requested byte
allowance; `get`/`export` by ID can recover a larger bounded record. No output is
silently cut inside a claim.


## Selective knowledge generation

`knowledge prepare` generates only an explicitly selected set of source briefs and
area summaries through a configured OpenAI-compatible Chat Completions endpoint.
Source indexing alone never launches generation. This experimental CLI owns the store
exclusively: stop the MCP owner before using this standalone command. To generate inside
a running MCP owner, use the continuous workflow below. The store must be at the
current schema, 12 (schema 10 added the knowledge completion cache and brief lineage);
upgrade an existing store explicitly as described above.

Create a profile with the actual workspace ID from `status`, the provider's exact
response model name, and a lowercase 64-hex deployment/artifact digest. The digest is
your deployment pin; the HTTP response cannot attest which weights the server ran.
This illustrative profile requires replacing its placeholders and selecting paths
present in your indexed repository:

```json
{
  "v": 1,
  "workspace_id": "<workspace-sha256>",
  "recipe": "behavior-v1",
  "model": "<configured-response-model>",
  "artifact_sha256": "<deployment-sha256>",
  "endpoint": "http://127.0.0.1:8000/v1/chat/completions",
  "allow_remote": false,
  "source_scope": ["src/queue.rs", "tests/queue.rs", "Cargo.toml"],
  "instructions": "Describe capacity handling and its tests; preserve uncertainty.",
  "max_request_tokens": 8192,
  "max_request_bytes": 131072,
  "output_tokens": 1024,
  "call_seconds": 60,
  "cache_bytes": 16777216,
  "nodes": [
    {
      "id": "queue",
      "sources": [{"path": "src/queue.rs"}, {"path": "tests/queue.rs"}]
    },
    {
      "id": "queue-area",
      "sources": [{"path": "Cargo.toml"}],
      "children": ["queue"]
    }
  ]
}
```

```sh
foundry --store STORE knowledge prepare --profile knowledge.json --budget-seconds 300 --max-calls 8 --request-tokens 32768 --output-tokens 8192
foundry --store STORE knowledge status
foundry --store STORE context 'capacity eviction' --include-briefs --tokens 4096
```

Paths are relative to the admitted workspace and must match the explicit scope, as an
exact path or directory prefix. Each source may include `start` and `end` byte offsets;
otherwise the complete indexed body is selected. Endpoints must end in `/chat/completions`.
Literal loopback HTTP(S) is permitted. Remote HTTPS additionally requires
`allow_remote:true`; an optional `token_env` names an environment variable containing
bearer auth. No redirects, ambient proxies, automatic retries, model download or model
process launch are performed. No actual provider is configured by this example.

A plan has at most 128 nodes, eight direct children per node and four area levels.
The first span anchors the result; parent inputs include child briefs and their original
source spans. All transitive evidence must fit 32 cited spans and 128 KiB of serialized
request bytes. Oversized source requires explicit smaller spans; no source text is
silently truncated. Accepted claims retain exact citations, full source hashes and
model/recipe identity, and remain labeled derived rather than verified source facts.

Request admission uses **o200k tokens over the serialized JSON request**, separately
from the provider's tokenizer and chat framing. `--request-tokens` caps that per-run
sum; `--output-tokens` caps the sum of requested completion ceilings. Reports separately
show observed provider prompt/completion usage and calls with unknown usage. An absent
usage report never becomes zero-cost evidence. These counters do not establish billing,
full-task savings or output quality. A timeout closes the client request; an external
service may continue computing. Shared device/CPU admission and an owned isolated local
generator are not implemented in this CLI slice.

Unchanged current nodes reuse source/child metadata without reading or tokenizing their
bodies. Changed inputs regenerate only missing results in the selected plan and affected
ancestors; reverting inputs can reuse exact completed results from the persistent cache.
Parent freshness binds every transitive source hash and each child's accepted text, even
when source changes leave the child's prose unchanged. Selection scans at most 128 nodes,
not the full repository; no persistent reverse-dependency index is added.

The bounded cache retains completed outputs atomically with accepted briefs. Its cap is
1–128 MiB of serialized values, with at most 4,096 entries (database/key overhead is extra).
Lowering the cap evicts cached values even on an otherwise unchanged run; current briefs
remain reusable after eviction. Interrupted or budget-limited preparation prints a
partial report and exits with `knowledge_incomplete`. Re-run the same command to resume;
completed current/cached nodes consume no provider-call budget. Provider/invalid-output
failures persist a 30-second backoff, while current and cached results remain available.
The independent knowledge-work obligation is acknowledged only after all selected nodes
are current and lexical publication succeeds. It is not corpus-wide generation coverage.

`knowledge purge-cache` removes historical completions and backoff, preserving current
briefs. `brief` forget also removes cached copies and generated ancestors that depend on
the forgotten brief, in one transaction; explicit project memory is unaffected. Exports,
backups and previously delivered text remain outside live-store deletion guarantees.

The local HTTP fixture verifies transport, provenance, reuse and recovery, using synthetic
responses. Real-model quality, long-repository throughput and hardware headroom
enforcement remain 010 T002 work, narrowed by the owner on 2026-11-06: real-model
acceptance is deferred ("Defer 010 real-model acceptance"), so this generation code stays
experimental and unadvertised and the release does not wait on it; unbuilt headroom
policies are named limitations ("Script checks only",
[010](../specs/010-source-bound-derived-knowledge/spec.md)). Device acceptance of the
built controls is what `scripts/native-macos-acceptance.py` checks. That run passed
with ad-hoc signing on the owner's Mac on 2026-11-10
([receipt](validation.md#native-macos-acceptance--2026-11-10)) and must be repeated on
the signed release candidate. The MCP continuation below now
implements continuous scheduling and shared client admission. See
[the implemented contract](../specs/010-source-bound-derived-knowledge/spec.md#t002-implementation-decisions-and-boundaries).

## Continuous knowledge maintenance

Use the same bounded knowledge profile with the MCP owner:

```sh
foundry --store STORE mcp --root REPO --knowledge-profile knowledge.json --knowledge-maintain --watch
```

The profile admits one provider and source scope for the primary workspace. It is loaded
once; restart to change it. Omitting `--knowledge-maintain` leaves generation paused.
Watching alone does not generate. An admitted owner accepts these separate index actions:

```json
{"knowledge":"maintain"}
{"knowledge":"pause"}
{"knowledge":"prepare"}
```

`maintain` continues accepted changes and waits when caught up. `prepare` runs one bounded
pass. A pause lets the current call finish and publish if its sources remain current,
then admits no next call. Repeated resume does not reset the owner's generation budget.
A provider or invalid-input failure pauses with a named reason; explicitly resume after
resolving it. Missing sources and edits during generation retain pending work and recover
from source notifications. Without `--watch`, explicit source indexing supplies changes.

Use generated vocabulary through the same context allowance:

```json
{"query":"capacity eviction","include_briefs":true,"tokens":4096}
```

Briefs stay labeled derived and are delivered only with their exact source evidence.
This works on stdio and shared HTTP owners; multi-root requests must include the primary,
and only the primary contributes generated briefs. Without a knowledge profile the flag
is unadvertised and true is refused. No source is enrolled from a query.

`status.knowledge` reports cache/work metadata, maintenance state and `last_run` coverage.
`completed_pass_usage` contains owner-local totals for finished passes, separately showing
observed provider tokens, unknown-usage calls and o200k request admission tokens. A currently
`generating` call has no claimed terminal usage yet. Current/cache hits make no model calls;
unchanged idle operation waits on notifications without reading source rows.

Each 60-second owner window allows eight calls, 32,768 request admission tokens and 16,384
requested completion tokens. Each pass, including admission waits, has a 300-second cooperative deadline;
expiry pauses with work retained until explicit resume. Continuous work exceeding a
window waits in `budget_wait` and resumes afterward. Budgets survive
pause/resume but reset with a new owner; they are not durable account-wide billing limits.
Modes also require explicit re-enabling on a new owner; completed outputs remain reusable.
Closing one shared HTTP session does not stop the owner's maintenance.

Request construction/tokenization and HTTP run with the store slot free. Foreground work
wins store admission, and generation waits for 500 ms of foreground quiet (status excluded)
and outstanding watcher source work. Generation and embeddings share background admission;
dense queries retain the existing bounded wait/fallback rules. Already admitted HTTP may
still be running when a query arrives. Payloads and local preparation are bounded, but
Foundry cannot enforce CPU/GPU headroom or terminate computation inside an external service.
Shutdown closes HTTP and discards uncommitted output before releasing the store.

Knowledge tables were introduced in schema 10; the current store schema is 12. Selected
brief publication does not drain unrelated source work. Owned local generation is
available below; real-model task quality is deferred and global GPU pressure is a named
limitation (owner, 2026-11-06). The native macOS CPU checks passed in the ad-hoc-signed
run of 2026-11-10 ([receipt](validation.md#native-macos-acceptance--2026-11-10)).
Shared memory and optional Linux CPU admission are described below.

## Owned local generation

The experimental `foundry-generate` worker runs a pinned single-file decoder GGUF through
llama.cpp. The CLI and continuous MCP owner use the same completion cache, source checks
and budgets as HTTP generation. No service, listener, model download or second store is
required. Local selection is explicit; an unsupported device or isolation profile refuses.

Build with Rust 1.90, C/C++, CMake, libclang and a llama.cpp Git object store containing
`b9acf138a1e28ce1fc23b5a4fc4b12444b50f7ea`:

```sh
LLAMA_CPP_DIR=/absolute/path/to/llama.cpp cargo build --locked --release --features generate-worker --bin foundry-generate
```

The build exports the pinned objects, ignoring checkout changes, and statically links
llama.cpp only into the optional worker. Linux builds CPU kernels; macOS builds Metal
and Accelerate. CUDA is not supported by this profile. `foundry-generate --notices DIR`
exports the backend license and reports its commit. Model rights remain separate.

Start with the [knowledge profile](#selective-knowledge-generation), remove `endpoint`,
keep `allow_remote:false` and `token_env:null`, and add this `local` object. Replace
paths and SHA-256 placeholders with the actual worker and model digests; top-level
`artifact_sha256` now pins the GGUF bytes. Keep the existing explicit workspace, nodes,
source scope, instructions and request/output limits.

```json
{
  "development": true,
  "executable": "/absolute/path/to/foundry-generate",
  "executable_sha256": "<64 lowercase SHA-256 hex digits>",
  "gguf": "/absolute/path/to/model.gguf",
  "llama_cpp": "b9acf138a1e28ce1fc23b5a4fc4b12444b50f7ea",
  "chat_template": "chatml",
  "device": {"kind":"cpu"},
  "context_tokens": 4096,
  "batch_tokens": 128,
  "threads": 2,
  "memory_bytes": 2147483648,
  "memory_enforcement": "hard_address_space",
  "cpu_seconds": 180,
  "load_seconds": 90,
  "idle_seconds": 15
}
```

The example template fits Qwen2.5; select an explicit llama.cpp built-in template
appropriate to the model. Context must fit the model's trained capacity. The complete
formatted prompt is tokenized by the GGUF tokenizer; prompt plus requested completion
must fit without prefix truncation. Greedy decoding uses the exact brief JSON grammar,
then the owner independently validates every citation, identifier and source version.
Grammar compliance does not prove prose correctness. Successful replies report actual
GGUF prompt and sampled completion tokens, separately from o200k request admission.
An interrupted call retains unknown terminal usage; it is not reported as zero cost.

On Linux, `threads` sets backend thread counts and restricts all worker threads to at
most that many available CPUs. `memory_bytes` is a **hard virtual address-space ceiling**,
including mapped weights; it must leave room for KV, scratch, libraries and threads.
`cpu_seconds` is a hard worker-lifetime, all-thread CPU allowance, not a per-call duration.
The separate `call_seconds` and `load_seconds` bound wall time. The descriptor-only
seccomp profile denies path opens, networking, process creation and execution after
initialization; the loader reads only the verified model descriptor. Missing enforcement
refuses generation. See [deployment controls](deployment.md#experimental-owned-generation-controls).

For macOS development, first bundle and ad-hoc sign the worker:

```sh
scripts/generate-worker-bundle.sh target/release/foundry-generate /absolute/path/FoundryGenerate.app
```

Use the printed hash and `Contents/MacOS/foundry-generate` path, set
`memory_enforcement:"supervised_footprint"`, and optionally select:

```json
{"kind":"metal","layers":16,"allocation_bytes":2147483648,"reserve_bytes":536870912}
```

Metal monitors this process's allocation and the remaining allowance under the device's
recommended working-set size; this is **not global free VRAM or a hard GPU quota**.
The worker stops if the allocation/reserve bounds fail, with 20 ms sampling during
load and inference. macOS RAM is also supervised rather than a hard allocation quota.
This branch's Linux checks do not establish Metal execution or signed-package acceptance.

Artifacts are verified lazily only when a selected node needs generation. Streaming
SHA-256 creates private unlinked read-only snapshots once per active run; idle unload
retains these snapshots, so later source edits can reload without copying or hashing
again. Snapshot disk space and kernel page cache are additional to the worker cap.
Current/cache hits need neither model files nor a worker. A failed artifact acquisition
is memoized within the run rather than repeated for every selected node. Explicit resume
starts a fresh acquisition after the operator repairs it. macOS rechecks its signed
executable path on each launch; Linux executes its retained executable descriptor.

Continuous maintenance unloads the worker after `idle_seconds`, during budget waits,
and when its run ends. Normal pause finishes the admitted call, then stops and reaps
the worker. Shutdown/cancellation kills and reaps it before releasing the store; owner
death also ends computation. A failed call keeps source work pending and completed
briefs reusable. These native limits are per worker. The optional
[shared memory policy](#shared-model-memory-admission) additionally accounts for
retained embedding residency. Global GPU, thermal and battery policies are named
limitations, not planned work (owner, 2026-11-06, "Script checks only"), with the
[re-entry condition](../specs/010-source-bound-derived-knowledge/spec.md#t002-shared-memory-admission--2026-10-10)
that 010 states.

`status.knowledge.maintenance.local_worker` exposes PID, launches, calls, verified bytes,
sampled peak RAM, reported peak GPU allocation, isolation and last stop reason without
holding the engine slot. GPU observations update on completed replies and are not live
machine telemetry. CLI reports include `local_worker`; counters are local to the owner/run.

## Shared model memory admission

Opt in on the MCP owner with `--model-resources /absolute/path/resources.json`:

```json
{
  "resident_bytes": 6442450944,
  "reserve_bytes": 1073741824,
  "resume_margin_bytes": 268435456
}
```

This example reserves up to 6 GiB for the **sum of configured embedding and generation
worker memory ceilings**, leaves 1 GiB of observed headroom, and requires an additional
256 MiB before resuming after low-memory pressure. Choose these values for the actual
machine and profiles. All three fields are mandatory positive byte counts; unknown
fields, overflow and files larger than 64 KiB are refused. The policy is independent
of model identity and never invalidates accepted completions or embeddings.

Embedding reserves its ceiling before worker startup and holds it until the provider
thread has stopped/reaped the worker. Generation reserves before loading/calling and
releases only after unload/reaping. Idle and pressure unloads keep the existing verified
artifact snapshots. An embedding worker stays resident for foreground queries: this
policy does not evict/reload it. If both ceilings cannot fit, generation pauses with
`model_memory_budget`; restart with appropriate ceilings/budget or a different profile
combination. A refused embedding startup serves its named lexical fallback; explicit
continuous semantic startup still requires an available embedding runtime.

Background admission samples at most once a second (also refreshing after reservation
changes). Linux uses `MemAvailable` and the minimum remaining `memory.max`/`memory.high`
capacity across the visible cgroup v2 ancestors. It does not change cgroups. Hidden
ancestors are not observable. Inherited mounts with namespace-relative `/..` roots use
a bounded owner-PID lookup (128 directories, depth 64) to locate the actual group;
each proc/cgroup text read is bounded to 64 KiB. Cgroup v1, exhausted lookup bounds,
malformed/unavailable observations or unsupported
platforms defer with `model_memory_observation_unavailable`. macOS uses immediately free
VM pages conservatively, without assuming inactive/compressed pages can be reclaimed.
The two native CPU checks of the 2026-11-10 run read this observation on the owner's Mac
([receipt](validation.md#native-macos-acceptance--2026-11-10)); their reservations
allocate no model memory.

A new worker additionally needs headroom for its entire ceiling. Low-memory pressure
defers both maintenance lanes, and idle generation is reaped on its next maintenance
poll. Recovery above reserve plus margin reopens admission. In-flight calls retain their
existing per-worker controls and deadlines; foreground queries continue using the already
reserved embedding worker. Generation reports `resource_wait` with `model_memory_pressure`,
`model_memory_headroom` or an unavailable-observation reason; waiting sends no provider
call and charges no usage. Pause/shutdown remain responsive. Waits respect the existing
300-second knowledge pass deadline, after which explicit resume may be needed.

`status.model_resources` reports the policy, reservations by lane, last observed available
bytes, observation age, pressure latch and last admission reason. Reading status does not
probe the host. Current/cache hits need no worker admission and remain usable under pressure.
This is owner-local admission, **not an aggregate OS memory quota**: owner/index memory,
artifact disk/page cache, other processes and other Foundry owners are outside its reservation
sum. External HTTP servers have no local worker reservation. Global GPU usage,
thermal/battery policy and combined embedding-plus-generation residency are named
limitations (owner, 2026-11-06, "Script checks only": device acceptance covers what
`scripts/native-macos-acceptance.py` checks). The native macOS CPU checks in that
script passed on 2026-11-10
([receipt](validation.md#native-macos-acceptance--2026-11-10)). Without this option,
previous admission and cache behavior is preserved.


The optional model resource policy also accepts
`"background_cpu":{"pause_percent":85,"resume_percent":65}` alongside its memory fields.
It defers new background model calls using Linux affinity CPU ticks and every visible
finite cgroup-v2 ancestor quota, with hysteresis and samples no more often than once
per second. Utilization averages the interval since the previous admission sample.
The reported percentage is the maximum of affinity utilization and quota-normalized ancestor usage;
ancestor usage includes competing siblings. Changing affinity/quota identity resets the
sampling interval. Initial or missing/malformed observations defer by name; status reads
do not sample. It preserves idle generation residency under CPU contention.
This is contention admission, not a hard CPU limit. Ancestors hidden outside the cgroup
mount, cgroup v1 and affinity masks beyond the platform CPU-set capacity are not covered.
macOS now has a native host-tick sampler using the same policy and a distinct status
scope (`macos_host_cpu_ticks`). Its arithmetic/reset behavior is tested on Linux, and
the native observation and real pressure/pause/resume checks passed on the owner's Mac
on 2026-11-10 ([receipt](validation.md#native-macos-acceptance--2026-11-10)).
It does not claim Linux affinity/cgroup limits on macOS. Global GPU pressure and
thermal/battery policy are named limitations, and 010 task-quality/economics acceptance
is deferred (owner, 2026-11-06).

## Boundary relationships and task evidence

The first boundary producer supports static Python FastAPI routes and direct literal
`requests`/`httpx` calls. Put a configuration such as `boundary.json` in the admitted
workspace and index it with the sources:

```json
{
  "v": 1,
  "services": [
    {"id": "catalog", "providers": ["services/catalog.py"], "origins": ["http://catalog"]},
    {"id": "billing", "providers": ["services/billing.py"], "origins": ["http://billing"]}
  ],
  "consumers": ["clients/catalog.py", "tests/test_catalog.py"]
}
```

```sh
foundry --store STORE index ROOT
foundry --store STORE boundary index --config boundary.json
foundry --store STORE boundary relations --config boundary.json --path services/catalog.py --tokens 4096
# After indexing/watching an edit, replace just the selected file's facts:
foundry --store STORE boundary index --config boundary.json --path clients/catalog.py
```

Paths and config refer to indexed source snapshots, not unindexed filesystem bytes.
An unchanged publication skips body reads/parsing/writes; changed config hashes
invalidate old scopes. Refresh all selected files after editing the configuration.
Changed/missing provider scopes yield `incomplete`, not a false unique/absent match.
`exact_key` means syntactic method/service/path agreement; it does not prove a runtime
call or compatible payload. `ambiguous`, `unresolved`, `unsupported` and source spans
remain visible. Dynamic URLs, indirect clients and other frameworks are unsupported;
parameterized routes and direct same-file router mounts use the v3 recipe below. No workspace Python executes during indexing.

Reuse a task created with the [task-context workflow](#recoverable-task-context),
retaining its requirements, questions and constraints:

```sh
foundry --store STORE context 'catalog response contract' \
  --task contract --task-revision REV --compose-evidence \
  --boundary-config boundary.json --include-briefs --tokens 8192
```

Add `--compact-evidence` (MCP `compact_evidence:true`) to use the v2 accounting report.
It replaces repeated source handles with one-based delivered-item ordinals and compacts
facet counts. Exact source handles, bodies, protected task state, relationship citations,
stale/limited discovery and unverified-constraint warnings remain. The option requires
`compose_evidence`; verbose v1 accounting stays the default.

The selected task view and all source/relationship/brief/report text share the same
allowance. `task-evidence` reports bodies, addresses only, omitted-by-budget and missing
facets; `complete:false` is intentional. Tests are discovered candidates, not executed
verification. Constraints are caller assertions. Derived briefs retain their distinct
provenance and require source evidence; nothing claims host conversation application.
The default context path is unchanged. On a multi-root MCP owner, composition searches
selected admitted roots using the primary task's goals. Select roots with
`roots:["primary","ref1"]`; reference-only task selection refuses. Task state, memory,
briefs and the boundary config remain primary-owned. Same-path source spans from
different roots keep their identities. No cross-root relationship is inferred.

Compiler evidence reuses the selected SCIP publication: up to four exact query-unit
seeds and eight reference occurrences per seed, within each root's final read.
`task-reference` lines require a unique definition and both delivered endpoint bodies.
They mean references, not call edges or verified test coverage. The report names
unavailable/stale/ambiguous/limited windows and skipped non-definition or changed seeds.

For an existing MCP owner launched with `--experimental-task-context`,
use `index {"boundary":{"config":"boundary.json","paths":["clients/catalog.py"]}}`
after accepting source edits, then `context` with `task_id`, `task_revision`,
`compose_evidence:true` and `boundary_config:"boundary.json"`. Omit `paths` to refresh
the full configured set. Boundary publication and source indexing are separate bounded
operations; no background extraction loop is added. `include_briefs:true` keeps the
existing requirement for a configured knowledge profile on MCP. Without the task flag,
the catalog advertises neither composition nor boundary publication.

The first recipe admits at most 16 services/64 Python paths and 128 facts per file;
traversal takes at most eight seeds, examines 512 key postings and emits at most 64
relations. Composition uses at most four additional lexical task queries, eight links,
eight boundary relationships and four briefs on the primary, plus at most four compiler
windows per selected root; all roots share 32 final source units. These are explicit discovery
limits, not whole-repository coverage guarantees. See the [owning boundary spec](../specs/005-graph-evidence-lifecycle/spec.md#t005--connect-repository-behavior-across-process-boundaries)
and [composition spec](../specs/003-agent-retrieval-context/spec.md#t009--compose-evidence-for-a-repository-task).


Boundary maintenance can share the existing watcher. Start with `--watch
--experimental-task-context`, then call MCP `index` with
`{"boundary":{"config":"boundary.json","maintain":true}}`. This publishes the bounded
configuration once and enables one-file maintenance turns. `maintain:false` pauses it;
watching by itself and owner restart do not enable it. `status.watch.boundary` reports
progress, reuse and errors. Source/config changes still invalidate old relationships
immediately, even before maintenance catches up.


## Exported task views in OMP requests

The experimental gateway accepts optional `"task_view":"/absolute/task-view.json"`
in its existing config. Create that packet explicitly from a selected folded observation
whose original text is **exactly the host's serialized tool-result content**, including
host-added line numbers. Bind its actual tool call ID:

```sh
umask 077
foundry --store STORE task-context > /absolute/task-view.json <<'JSON'
{"workspace_id":"WORKSPACE_ID","task_id":"TASK_ID","command":{"op":"export_host","expected_revision":2,"entry_id":"OBSERVATION_ID","tool_call_id":"call_9","max_request_bytes":1048576}}
JSON
```

Use the existing gateway/OMP launch workflow with that config. The packet includes the
complete selected task view, keeping protected requirements/constraints in original
form. It is a caller-owned frozen snapshot, not a signed source attestation. A missing
carrier passes unchanged; duplicate results/calls, changed content or broken linkage
refuse before upstream. One result's content may change; other messages, calls, tools
and model settings retain their values. The final complete request must fit the explicit
byte ceiling. This does not enforce the provider's token window.

`observation.applied_view` receipts bind the task revision/view digest to incoming and
final request hashes/byte counts at `gateway_upstream_body`. Failed attempts also keep
that serialization evidence; provider consumption remains unknown. Enable existing
`log_bytes` for retained private receipts. Neither receipts nor ordinary MCP output
claim live host-history mutation. Installed OMP 18.6.0 was verified with saved original
history and a resumed request against a scripted loopback upstream.

Packets are read once at gateway startup from regular files. Re-export and restart to
select a changed revision. Source-link statuses describe export time; delivered text
labels current source freshness unchecked. Expand/peek recover original observations
from the task store. Forget does not erase exported packets, receipts, host history or
provider caches; manage those caller-owned copies separately. There is no automatic
transcript ingestion or model-generated folding. Frozen snapshots remain available;
the optional live mode below follows owner edits.

### Synchronize through the live owner

Export the initial binding before starting the task store's HTTP MCP owner, then add
this object alongside `task_view` in the gateway config:

```json
"task_view_owner": {
  "url": "http://127.0.0.1:9633/mcp",
  "token_env": "FOUNDRY_MCP_TOKEN"
}
```

Start the existing owner with `--experimental-task-context --transport streamable-http
--bind 127.0.0.1:9633 --auth-token-env FOUNDRY_MCP_TOKEN`. Supply that named credential
to the gateway or its launcher. It must use a different environment variable name from
the upstream and gateway credentials. The gateway fetches the current `render` view
before each request, including updated folds, selections and protected entries.
It never opens the owner's database or rewrites saved host history.

The bound observation must remain selected and folded with the original digest.
Expanding, deselecting, superseding or forgetting it stops subsequent upstream requests
with `task_view_unavailable`; explicitly restore the valid binding or select a new
exported anchor to continue. Owner failure/timeout also refuses, with no stale fallback.
A restarted owner can reconnect on the next request. Reads have a five-second limit
inside the request deadline and a 256 KiB rendered-view allowance; oversize views refuse.

Receipts identify the resolved revision with `synchronization: "owner_snapshot"`.
Delivered source statuses describe indexed state at resolution. An edit after that read
can race the send; filesystem changes still require source acceptance. Use original tool
results in subsequent host requests. The live mode does not automatically upgrade an
old transformed carrier, broaden the one-carrier binding, or establish provider usage.
See the [exact contract](../specs/003-agent-retrieval-context/contracts/adapter-economics.md#live-owner-synchronization--2026-10-10).

Boundary recipe `python-http-v7` links literal consumers to whole-segment FastAPI
parameters: default/explicit `str`, `int`, `float`, `uuid`, and terminal `path`.
A terminal path converter can match empty or multiple segments. Mixed segments,
custom converters, nonterminal path converters and percent-encoded URLs are unsupported.
Overlapping declarations remain ambiguous; runtime declaration priority is not inferred.

A same-file `APIRouter(prefix='/v1')` may be registered once with a direct module-level
`app.include_router(router, prefix='/api')` after its route declarations. Both literal
prefixes compose with the route path. Router declaration and registration are additional
cited dependencies; task composition delivers their bodies before emitting the relation.
Up to eight same-file nested router links and direct configured cross-file imports
(`from module import router [as alias]`) compose their prefixes and citations. Imports
resolve only among explicitly configured provider modules or package `__init__.py`
files in the same service. `from . import router` can refer to that containing
package. Explicit named re-export chains through configured modules are supported,
with every import hop cited. An import-only forwarding module (plus comments/simple
string literals) need not construct an app; arbitrary module code is not covered by
that exemption. A competing `pkg.py` and `pkg/__init__.py`
layout remains ambiguous. Registration
order must follow child registration. An importer change invalidates dependent scopes
immediately; the next enabled publication refreshes that bounded service. All import,
declaration and registration bodies must fit for a delivered task relationship.
Dynamic prefixes, unsupported/star/conditional imports, cyclic or escaped aliases, early/multiple
registrations and other constructor/mount options leave coverage incomplete. Reindex
the configured boundary scopes after upgrading: old hashes alone do not make earlier
recipes current. Literal Flask routes and same-file Blueprints with literal registration
prefixes are also supported; dynamic registration remains incomplete. Further
frameworks and brokers remain unsupported. The real FastAPI package and Flask dynamic
callback checks are recorded in [validation](validation.md#broader-evidence-and-representative-workload--2026-10-11);
observed execution is an explicit import, never a side effect of indexing.

Compiler-reference composition also cites exact Rust/Python call syntax and Rust test
attributes when available. These remain references with unverified runtime calls and
unobserved test execution; an attributed test is not proof of requirement coverage.
The extra source spans must fit alongside the definition/reference pair.

Without a compiler artifact, up to four resolved anchor names query exact call-name
postings across admitted indexed sources. The planner selects at most eight matching
files, then verifies their current hashes and call syntax in the final snapshot; it
can find callers outside the initial lexical window without scanning repository bodies.
A ninth hit detects a limited window. The report retains indexed candidate/stale counts
and limitations; there is no continuation through all remaining matches. Supported
Rust, Python, Go and JavaScript/TypeScript/TSX names remain unresolved, and source
recipe coverage does not establish runtime completeness. Task-word Rust test discovery
still searches only selected files. Explicit ASCII Python module-level
`from module import original as alias` declarations can also expose subsequent bare
alias calls, with conservative refusal after any other identifier use of that alias.
Wildcard imports, non-ASCII identifiers and collector overflow disable that enrichment.
The `task-syntax` alias candidate receipt requires the fresh defining unit, import and
actual call bodies to fit together; it remains unresolved with unverified execution.
Dynamic dispatch, indirect aliases, wrappers and unsupported languages can still hide
relevant evidence. At most 32 candidate spans, 32 KiB per span and the existing exact
delivery allowance apply; each alias candidate charges both import and call spans.

A search index recorded under schema 9 or earlier needs
`foundry --store STORE repair-index` to reach the current search schema 10
(2026-12-11), in which a Go method carries its receiver's type (`method Pos.Before`).
Schema 9 (2026-11-11) pairs the Scala 0.26.4, PowerShell 0.26.6 and pulldown-cmark
0.13.6 parser bundle with source-unit schema 7. Schema 8 (2026-10-26) re-indexed
Markdown under pulldown-cmark 0.13.5; schema 7 has the same fields but predates
that Markdown grammar, and schema 6 additionally lacks canonical import-alias
names. The semantic partition recipes pin source-unit schema 7 (2026-11-11); a
search-only repair still does not itself re-embed, and partitions recorded under
units 5 or 6 refit at the next `semantic prepare`
([repair contract](../specs/001-source-state-recovery/contracts/context-v2.md#parser-bundle--2026-11-11)).
See the [Linux diagnostic results](validation.md) for
executed checks, negative retrieval/host findings, fixture scale and real CPU limits.
