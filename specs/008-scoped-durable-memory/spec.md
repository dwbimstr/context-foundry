# 008 — Explicit project memory

The primary store also owns original captures,
feature decisions, explicitly confirmed relationships and per-claim citation
history. The client can inspect, peek, promote and forget under the existing
task and memory lifecycle. 003 owns the desktop delivery and optional semantic
lookup. T004 structured assertion review remains deterministic.
[Shared-source contract](../003-agent-retrieval-context/contracts/shared-source-review.md) · [Operator guide](../../docs/experimental-context.md#recoverable-task-context).

Status: T001 and T002 implemented locally 2026-10-04 and unreleased (see
[validation](../../docs/validation.md)). T003–T005 are experimental and unaccepted.
Owner decision, 2026-11-06, "Measure them in pilot v2": their acceptance bar stays,
their outcome tasks join the [003 T006](../003-agent-retrieval-context/spec.md#t006--validate-retrieval-repairs-in-real-coding-tasks)
task suite and pilot v2. T004's owner-selected structured triggers are implemented
locally under the no-model rule (2026-11-13); real-host outcomes remain open. All three stay
open until an authorized run passes; pilot v2 is unfunded until the owner authorizes a
key, rights and a budget ([record](../../docs/validation.md#owner-decisions--2026-11-06)).
Depends: 001 authoritative ownership, repair and
context contract; MCP extension only if 003 is available.
Authorization: specification/task refinement. Ordinary indexed Markdown notes remain
supported; this feature adds explicit record lifecycle rather than replacing them.
Spec-pass decisions recorded 2026-10-03: one MCP `memory` tool, compact memory lines in
context and search, content-free forget/export reports and refusal of contradictory
input before commit. No external prerequisite.

The following schema-3 implementation decisions are historical. The current
upgrade target is 12. [Compatibility table](../../docs/release.md#what-is-compatible).

- **Store schema 3.**
  - `upgrade-store --to 3` upgrades a v1 or v2 store in one write transaction, and
    `--to 2` is refused.
  - It adds the `memory` table and the never-reset `memory_revision` counter.
  - Every pending-index key becomes typed, `source:<path>` or `memory:<id>`. A raw path
    such as `memory:x` therefore cannot collide with a record; migration removes every
    raw key before inserting typed ones.
- **Search documents.** Memory search documents reuse the existing Tantivy fields with
  `kind:"memory"`, so there is no search-schema change. Source tiers exclude that kind,
  and source deletes and repair never touch memory documents.
- **Inputs.**
  - `workspace_id` is required on every operation.
  - Field bounds are enforced at the engine mutation boundary, not only by the request
    parser.
  - Put/update decide idempotence, CAS and `not_found` against the live row first.
    Only an actual create or replace validates source links, inside the same write
    transaction.
- **Index drain.** After a committed mutation, its own `memory:<id>` key is drained
  best-effort. A failure leaves the key pending and never alters the result.
- **Pending counts.** Pending memory work counts in status `pending_count` and in the
  `lagging` state. Source headers and `drained_sources` count only `source:` work;
  repair reports `drained_memory` separately.
- **Memory search output.** v2 text with header segment 1 `foundry memory` and
  search's other segments, including `stale:` and `candidates:full` (256-document
  window), followed by compact `mem:` lines.
- **Context.** `include_memory` validates memory rows inside the context's one final
  read, so memory stale drops count in `stale:`.
  - In a multi-root owner, memory lines come only from the primary root, and only when
    it is selected and serving. Memory trouble never fails a multi-root response.
- **MCP `memory` tool.**
  - Description: `Explicit project memory records.`
  - Schema: `required ["op","workspace_id"]`, `additionalProperties:false`, with no
    `limit`/`tokens`. Search uses 10 hits and search's effective budget.
  - The six-tool `tools/list` measures 793 o200k tokens against the 800 ceiling.
  - `mcp --no-memory` removes the tool and refuses `include_memory:true` with
    `unsupported_mode`. The static `context` schema still lists that optional
    property.
- **Reports and export.**
  - Forget reports are content-free: `{id, outcome, removed_revision?, memory_revision,
    live_records}`.
  - Export pages stop at 128 rows or 4 MiB, whichever comes first, with a cursor. Rows
    carrying eight long source links reach the byte cap before the row cap.
  - An undecodable row stays `corrupt_memory` for get, forget, export and search
    validation.

## Outcome and requirements

Remember a project decision, retrieve it with attribution, correct it without losing
another edit, export it and forget it. Source re-indexing and model failure cannot
rewrite or delete it. No automatic transcripts, reflection, consolidation, decay or
autonomous model writes. Explicit task-decision promotion and tracked-copy forgetting
are authorized by T004 below; model workers do not read or write this table.

- **FR-001 / SC-001:** Create/update/read semantics and revision checks below survive
  restart and response retry. Conflicts and contradictory input do not mutate records.
- **FR-002 / SC-002:** Workspace scope and evidence kind are explicit. Source links
  expose fresh/stale/missing against the indexed snapshot and never imply revalidation
  of the memory's statement. Budgeted delivery cannot present memory as compiler fact.
- **FR-003 / SC-003:** Exact export and committed forget affect future read/search/export
  even during index lag; source repair/re-index preserves all live memory records.
- **FR-004 / SC-004:** All records are retrieval-only. No memory is a 013 training row;
  future training use would require a separate explicit contract and permission.

## Inputs and operations

One record: `{id,workspace_id,revision,text,author,provenance,source_links}`. Caller
provides `id` matching `[A-Za-z0-9_-]{1,128}`; scope must equal the bound workspace ID;
revision is a checked u64 allocated from one store-owned memory revision counter,
initially 0; each new create or successful update increments it and uses the new value. A
record's revisions need not be consecutive. Text is nonblank UTF-8 up to 16 KiB; author
1..256 bytes; provenance is a nonblank caller attribution string up to 1024 bytes,
not a server certification. Source links is an array of 0..8 full source handles
from 001; an empty array is required when none exist. Entire request <=64 KiB. Reject
unknown fields/null/type mismatches, oversize and wrong scope before mutation.

The MCP surface is one tool, `memory {op, …}`, with `op` one of `put`, `update`, `get`,
`forget` or `search`; the remaining fields are those of the matching CLI command below.
It replaces the separately named `remember`, `memory_update`, `memory_get`, `forget`
and `memory_search` tools; there are no aliases. Export stays CLI-only.

| Proposed operation | Preconditions | Commit/result |
| --- | --- | --- |
| `memory put` / MCP `memory {op:"put"}` | full creation fields, no caller revision | absent ID→new revision; identical fields→existing row unchanged; different existing fields→`conflict` |
| `memory update` / `memory {op:"update"}` | full replacement fields plus `expected_revision` | exact current revision→one atomic replacement with new revision; otherwise `conflict`; missing ID→`not_found` |
| `memory get` / `memory {op:"get"}` | ID and workspace ID | exact live record including its full text, source-link statuses and `kind:memory`; absent→`not_found` |
| `memory forget` / `memory {op:"forget"}` | ID, workspace ID and `expected_revision` | exact revision→delete live row and queue index deletion; missing→`already_absent`; mismatch→`conflict` |
| `memory search` / `memory {op:"search"}` | query and workspace ID | compact memory lines (below) for matching live rows |
| `memory export` (CLI only) | workspace ID; optional `after_id`, limit default 128, 1..128 | sorted JSONL page of live records on stdout plus next-cursor metadata on stderr |

Contradictory input is refused before commit: a request whose fields contradict its
`op` (for example `put` with `expected_revision`, or `update`/`forget` without it) is
`invalid_argument`, and a `put` whose fields differ from the live record with the same
ID is `conflict`. Like every other refusal, nothing is written and no revision is
consumed.

CLI mutating inputs are one bounded JSON object on stdin. Memory reads/exports are
capped at 4 MiB per page and 128 rows, stopping earlier with a cursor if needed. Wrong
workspace always fails, including forget of an absent ID. Source handles validate
on creation/update; any stale/missing link refuses the whole mutation. On later read,
a changed/deleted source updates the reported link status without editing the record.
`get` returns the stored text exactly, not a generated summary.

Reports are content-free. A forget result carries the ID, the outcome (`deleted`,
`already_absent` or `conflict`), the removed revision when deleted and counts, never
record text, author or provenance. Export's stderr metadata carries row and byte counts
and the next cursor; the exported records themselves are the requested JSONL page on
stdout, which is the purpose of export and not a report.

Update retry after a lost response: read the current row. If expected revision was
already consumed, return conflict even when replacement text happens to match; the
caller can confirm current fields/revision. A successful identical create is idempotent.
An ID can be explicitly reused after forget: a stale concurrent create can therefore
recreate it. No tombstone history is promised; callers must stop outstanding writes
before treating forgetting as final. Document this limitation, not an exactly-once claim.
Recreation always receives a fresh revision, so an old update/forget or stale search
document cannot match the new record by ID/revision. Commit the counter and changed
row together; conflicts, identical create and failed transactions consume no revision.
Counter exhaustion is `revision_exhausted` before mutation. Preserve the counter
through repair, restart and deletion of the last memory; never reset it on an empty
table. This single metadata value avoids per-ID tombstones or incarnation histories.

## Ownership, search and deletion

Use one memory table in the authoritative store. Atomically commit the row/revision
and a typed pending-index key `memory:<id>`; source work uses a distinct namespace.
Derived search documents carry `kind`, ID and memory revision/hash. Validate against
the live memory row before delivery so a forgotten or old revision never leaks through
stale search. A validated hit also carries its links' statuses, evaluated against the
source rows of the same read transaction — one snapshot per hit — and links are read
only for hits inside the accepted limit, never for candidates beyond it. Reuse 001's
index replay/repair; do not create another database or queue.
Code `source_revision` is unaffected by memory edits.
Memory get/export uses 001's authoritative-only open and is available when lexical
search is broken. A corrupt memory record is named; it cannot silently become absent
or prevent unrelated valid source retrieval. Memory schema changes follow the one
store-owned upgrade sequence; disabling memory never removes its records.

Source search remains source-only by default. Add `include_memory` default false to
context and the bounded `memory search` (`memory {op:"search"}`) for explicit memory
queries. Both render a memory as one compact line,
`mem:<id>@r<revision> [links:<status>] <author>: <first line>`, where the first line
is the record text's first line cut at a UTF-8 boundary to at most 120 bytes; the
`mem:` prefix is the kind, and the line carries ID, revision, attribution and link
freshness. `<status>` is computed for the hit in the same final read that validated
its row: `none` when the record has no links, otherwise each present link status
exactly once in fixed fresh+stale+missing order joined by `+` (for example
`fresh+missing`). It names the linked sources only — no revalidation claim and no
invented timestamp — and it is part of the line itself, so a budget cut cannot drop
it independently of the line. Stale or missing links never remove a record from
search or context. Full text comes only from `get`, which keeps the exact per-link
handles and statuses. Memory search uses shared query/hit limits; context with
memory enabled obeys the same complete-output budget and keeps a fitting source
span first. Plain memory get/export are bounded by bytes, not advertised as
provider-token-budgeted. The MCP `memory` tool uses the existing serialized worker.

Forget is logical removal from this store, not forensic disk erasure, deletion from
old exports/backups, or untraining model weights. No model reads this table in 013.
An export is a read snapshot **per page**; concurrent changes between pages can produce
a mixed revision export. For a consistent full export, run the CLI with sole ownership
and no intervening mutations. Store/schema upgrades preserve records or refuse before
writing with export instructions. No predecessor knowledge migration is included.

## Tasks

### T001 — Store, correct and retrieve an attributed memory

- **Depends:** 001 accepted, and 003 only for the advertised MCP tool. **Scope:** new
  `src/memory.rs`, existing store schema/index/packing, CLI commands and the MCP
  `memory` tool above, new `tests/memory.rs`. Do not alter Laya training or add
  automatic ingestion.
- **Outcome/acceptance (FR-001, FR-002 / SC-001, SC-002):** implement create/update/get,
  explicit memory search and opt-in context inclusion, using exact request limits,
  conflict rules, compact memory lines and source-link statuses above.
- **Verification:** restart read-back; same-ID same-content create preserves revision;
  conflicting create changes nothing; two updates expecting the same revision yield
  one newer revision and one conflict; empty/oversize/null/unknown fields and
  contradictory `op` fields fail before write without consuming a revision. Wrong
  workspace cannot read/write. Edit/delete linked source and assert stale/missing
  status while memory bytes persist, in `get` and in the search/context hit marker
  (fresh, stale, missing, mixed and `none` for unlinked). Source-only search/context
  exclude memory; enabled context
  includes compact `mem:` lines, a multi-line text and a first line longer than 120 bytes
  cut at a UTF-8 boundary, without violating token budget; `get` returns the full text.
  The MCP catalog names `memory` and none of the five replaced tool names.
  Disable/re-enable memory across reopen and preserve exact rows. Break lexical
  search and still read/export them; malformed memory data names corrupt_memory
  while a healthy source record remains retrievable.
- **Review/cutover:** one explicit schema upgrade transaction preserves old source,
  graph and feedback rows and refuses old readers after version change. Check typed
  index identities cannot collide with paths. Roll back only with the prior backup;
  do not ask old binaries to open the new schema. No ephemeral parallel memory store.

### T002 — Export and forget without stale retrieval or training leakage

- **Depends:** T001. **Scope:** memory export/forget and shared index-repair interactions,
  CLI/MCP parity tests, future-learning exclusion fixture. No full-history/tombstone API.
- **Outcome/acceptance (FR-003, FR-004 / SC-003, SC-004):** page export losslessly;
  forget removes live read/search/export eligibility at authoritative commit, before
  derived deletion drains. Return correct conflicts/already-absent outcomes.
- **Verification:** interrupted pre/post forget commit; stale Tantivy document after
  forget; source re-index and full derived repair; two export pages and restart.
  Before forget commit, the exact prior row remains; after commit, get is not_found
  and search/export omit it. Other records retain their bytes/revisions. Forget results
  and export stderr metadata contain no record text, author or provenance. Memory text
  is never in `export-training`/013 preparation even if its provenance mentions a
  successful task.
  Test explicit recreation after forget, including same text with different attribution:
  the new revision is greater; old update/forget requests conflict and stale search
  documents fail validation. Delete the last row, restart and recreate without revision
  reuse; exhaustion/failed commit leaves the counter and records unchanged. Document
  that a late create can still recreate an absent ID under the supported semantics.
- **Review/cutover:** verify logical-deletion disclosure, no forgotten live rows and
  preservation of unrelated knowledge. Exercise put→update→export→forget→reopen
  through CLI and, if advertised, the same MCP owner. Remove owned temporary exports
  only; user backups remain. These functional tests close the spec without a benchmark.

SC-001–SC-004 were verified on 2026-10-04 by the T001/T002 functional tests in
`tests/memory.rs` and the cutover tests ([validation](../../docs/validation.md)). The
limits are input contracts, not memory throughput or outcome-improvement measurements.

### T003 — Experimental task state and recoverable working context

Status: implemented locally on the experimental branch; sandbox validation recorded
in [validation](../../docs/validation.md). The later T003 continuation verifies one explicit OMP application boundary; broader
real-host interventions remain unexecuted.

Authorized 2026-10-09: build and test on an experimental branch without waiting for
external measurements. This amendment allows **explicit caller-written task records**;
the project-memory table retains its existing contract. No automatic transcript
capture, model certification, training, background worker or implicit root admission.

Present failure: a compacted tool observation, rejected attempt or user constraint
cannot currently be recovered after restart. Ordinary notes can retain text, but
cannot atomically compare revisions, preserve original observations and restore a
view together. Add one `task_context` table to the existing redb owner, with bounded
JSON records containing immutable entries and editable views. One never-reset task
revision counter prevents stale writes after forget/recreation. Schema 7 creates
both atomically; upgrades are explicit and older binaries must refuse this store.
This adds one migration and one record validator, without another index or queue.

- `task-context` CLI accepts one JSON request on stdin. An optional MCP tool uses
  the same engine operations; it is omitted unless explicitly enabled at launch.
  Every request names `workspace_id` and `task_id`; the primary root owns the record.
- `create` names a title. `apply` names `expected_revision` and a bounded sequence of
  edits, all validated and committed together. The MCP catalog describes the exact
  read commands. `{"op":"inspect"}` returns metadata and view. A `peek` command
  requires `op`, `entry_id`, `offset` and `bytes` (4–65,536). Start at byte zero
  and use the returned `next_offset` for the next UTF-8 page of the original.
  Each page carries the payload digest. `render` returns the selected working view
  within a complete serialized **byte** budget, or refuses without truncating protected
  entries. For a handoff, locate the work item, then use its `task_id` and
  `{"op":"render","max_bytes":8192}` to read its selected decisions and notes
  together. An over-budget view can be inspected and individual originals
  reopened with `peek`. The byte allowance applies to Foundry output.
  With task context enabled, the printed project instructions and MCP startup
  instructions ask a chat resuming a saved work item to read its current view
  before answering or running code, including after chat compaction. An
  unavailable view leaves the current decisions unverified. A host with a
  session-start hook can run `foundry session-hook --task-id ID` to put the same
  view back after a compaction or resume without a model-chosen call; a view it
  cannot read yields one line with the same unverified wording.
- A `render` row shown as a caller summary also states `original_bytes`,
  `summary_author` (`unrecorded` when the fold named none) and
  `dropped_key_tokens`: the fixed negation and obligation words and the path-like
  tokens of the saved original that the summary lacks.
- `handoff` saves an attributed decision with an optional original, open question
  and `hypothesis` in one revision. The hypothesis is its own entry of that kind
  and is never recalled as a decision.
- Entry kinds distinguish requirement, constraint, observation, hypothesis, decision,
  rejected attempt, question, work and artifact. Author/provenance and optional exact
  source handles accompany each entry. Entries are immutable; a new entry may
  explicitly supersede an earlier one. Conflicting claims otherwise coexist.
  `render` keeps such a conflict visible: when selected, non-superseded entries of one
  notebook assert one key with values that cannot all hold (`equals` with different
  values, or `equals` and `not_equals` of one value), it lists the key once under
  `disagreements`, naming each entry's ID, kind, author, relation and value. It picks
  no side and supersedes, deselects or dismisses nothing; the field is absent when
  nothing disagrees. An entry that declares `relies_on` carries `relies_on_status`,
  computed at read time over that one hop and never stored: `current`,
  `decision_source_changed` (a code link of the decision is not fresh) or
  `decision_changed` (superseded, removed or recreated). When the decision changed and
  another selected decision stands in its place (the head of its `supersedes` chain, or
  one recreated under the same ID), `relies_on_now` quotes at most 256 bytes of it with
  its notebook, revision, entry ID and author; the declaration itself is not repointed.
  An exported host packet and the packed task view carry the same fields, and the
  render budget still refuses a view that does not fit rather than shortening it.
  Source links validate inside commit and report current indexed freshness on reads.
  A link whose file changed stays stale until `reconfirm_link` records an attributed,
  revisioned confirmation beside its entry. The entry itself stays immutable and keeps
  its original citation, ID and digest.
  [Link rules](../003-agent-retrieval-context/contracts/shared-source-review.md#a-code-link-after-an-indexed-edit).
  A write records the length, digest and first bytes of each fresh code link's span
  in the same task record, which `export` includes. A captured original saved before
  this record existed keeps none. Use the updated experimental
  reader for records containing link state. An older binary rejects them.
  `record_outcome` saves an attributed check result beside a current decision,
  constraint or requirement: the checked handle with its anchor, a check label,
  `passed`, `failed` or `not_run`, the SHA-256 of the check's output (required for a
  measured result) and the author. It consumes one revision, leaves the entry, its
  digest and its links unchanged, and keeps the latest eight records per entry. Reads
  report the latest record as `check_outcome` with `basis: "caller_report"`. Foundry
  runs no check and does not verify the digest; an outcome never selects, hides or
  re-confirms a rule.
  [Outcome rules](../003-agent-retrieval-context/contracts/shared-source-review.md#outcome-records).
- Edits add, select, pin, fold, expand, checkpoint and restore. Requirements and
  constraints stay selected, pinned and expanded. A folded summary is explicitly a
  caller claim; original bytes remain retrievable. Restoring a view never undoes tool
  side effects, deletes later evidence, or revives superseded constraints.
- Limits: 128 entries, 256 KiB text per entry, 2 MiB serialized task, 32 edits per
  request, 16 named checkpoints, 128 live notebooks plus 128 separate proposals, 1 MiB request and 64 KiB peek page.
  Protected text has a 16 KiB entry limit. No automatic expiry; explicit forget removes
  the record, all originals, summaries and checkpoints in one transaction. Old exports,
  backups and host/provider copies remain outside logical deletion.
- `export` returns one exact bounded task record. Task entries never enter source
  search, project-memory search, feedback or training. No implicit promotion.
- Verification: CLI and enabled MCP parity; restart with exact observation recovery;
  failed multi-edit rollback, concurrent revision conflicts, protected-entry refusal,
  UTF-8 paging, byte budget, source staleness, supersession/restore, export/forget,
  revision nonreuse, schema preservation and pre/post commit fault recovery.

Host application and quality/economics measurements remain pending acceptance
evidence, not blockers to this sandbox implementation. Pilot v2 (to draft, unfunded)
is to measure them (owner, 2026-11-06, Status above); T003 stays open until an
authorized run passes. 003 owns
the delivery boundary.

#### Capturing sources for a feature question

A client can rediscover a feature in the primary workspace with `list`. It
returns up to eight task IDs, titles and current revisions per page. A
`capture` records supplied text under its source label, or captures a passage
from an indexed repository path with an optional line range. Preserve the
original bytes, provenance, author when known and the exact indexed citation.
Assign the entry ID in Foundry. An exact retry returns the existing receipt,
including whether the entry has since been superseded. Other writes require
the current task revision. All existing workspace and size limits apply.

A capture may state its place in an exchange: `turn_id` (the client's own
identity for the turn, such as a host message ID), `role` (`operator`,
`assistant` or `tool`) and `answers` (an earlier entry of the same notebook
that the turn replies to). Each joins the capture's identity only when
supplied. A capture without them keeps the ID it always had, and the same words
answering two entries are kept twice. One turn ID holds one text: other words
under it are refused unless the capture names the earlier one in `supersedes`.
A role is the caller's statement and certifies nothing. An omitted role stays
absent and is never filled in. Readbacks report a saved role beside the author.

Any entry may name the earlier entry it answers. A decision that names a
question answers it. A non-decision entry that names a question with `closes`
set to `declined` or `abandoned` closes it without an answer. Readbacks give
each question a `question_state` (`open`, `answered`, `declined` or
`abandoned`) and the closing entry, and a finishing review leaves closed
questions out. A question is closed once; a correction supersedes the closing
entry. A question that supersedes an open question keeps the first wording's
ID as `question_id`, and a closed question cannot be reworded. Deselecting a
question hides it and does not answer it. Capture remains an explicit caller
write: no hook or transcript reader saves a turn.

Keep separately attributed accounts visible until an explicit correction names
the earlier capture. Show the correction in the current view and make the
earlier original available by ID. A long capture initially displays a verbatim
excerpt of up to 1,024 bytes. The client can open the full original. During
task-scoped evidence composition, selected captures can supply search terms
within the existing four-query limit, after requirements and questions.
When the operator supplies a current indexed passage, deliver its citation and
related leads ahead of incidental question matches. Report text matches as
candidates and explicit stored citations separately.
The host can inspect the evidence to explain impact and ask about an unresolved
choice. An informal capture carries no authority to change a project decision.

### T004 — Experimental grounded reminders and explicit promotion

Status: exact-action and grounded path/finishing reminders are implemented locally on
the experimental branch. The owner selected explicit structured assertions under the
existing no-model rule on 2026-11-13. The continuation below is implemented with
real-store/CLI/MCP focused checks and all eight local gates passing on `ea33a2e`
([receipt](../../docs/validation.md#structured-task-assertions-008-t004--2026-11-13)).
Pilot v2 still owns measured agent outcomes, and T004 stays open until an authorized
run passes.

Build the next stages in the same task record, with no model or background loop.
`advise {action_key,max_bytes}` returns only active rejected attempts whose optional
caller-supplied `action_key` exactly matches the proposed action. The key must include
relevant tool, arguments and environment version; Foundry does not infer semantic
equivalence or unchanged conditions. Advice carries the entry ID, payload hash and
attribution. Unmatched, dismissed or oversized advice produces explicit silence.
`dismiss {entry_id}` is a CAS edit acknowledging a reminder; dismissal survives restart
and restoring a view. Read-only advice does not pretend the host consumed it. A caller
that needs reminders again records a new failed attempt with a new identity.

`promote {expected_revision,entry_id,memory_id,author,provenance}` explicitly copies
one active decision into 008 project memory. It revalidates links, uses memory's field
limits and commits the record, index replay key, task lineage and both revisions in
one transaction. An existing memory ID conflicts. Attribution names the task, entry
and original digest; the result is a caller claim, never verified success or training
consent. At most one promotion per decision, at most 128 tracked copies per task.
A task never reassigns a memory ID already present in its promotion lineage.

Task forget atomically removes its originals, views, checkpoints and unchanged live
promoted copies, queuing index deletions for those copies. The owner chose on
2026-11-27 to keep an independently edited copy when deleting the original task.
Forget compares the live memory revision with the revision recorded at promotion.
It deletes an exact match and leaves a newer revision intact, including its author,
provenance, source links and index work. Recreating a record under the same ID also
gives it a newer revision. The deletion receipt keeps both ID lists,
`forgotten_memory_ids` and `retained_memory_ids`. Each retained ID maps to
its memory revision at deletion in `retained_memory_revisions`. Compare that
revision with a later `memory get` in the same workspace to check whether the
editor is reviewing the version that survived. An absent copy appears in
neither list nor the map. Superseding a task decision still requires first resolving and
forgetting its live promotion. Export includes promotion identities/revisions;
project-memory export provides the exact promoted records. Logical deletion cannot
erase prior exports, backups or host/provider copies.

**Reviewer approval for an archive (owner decision, 2026-11-29).** A reviewer
approves one live project-memory ID and revision in one workspace. The trusted
local client records explicit consent using `memory approve_archive`, naming the
reviewer and the source of consent. Foundry records that attribution. The local
workspace has no per-person authentication. A policy about approval, a note asking
for approval, and a task-deletion receipt are insufficient to authorize an archive.

`memory archive_status` compares the current memory revision with its recorded
approval. Identical retried puts keep their revision. An update, including an edit
by a different author, requires fresh approval from the original reviewer. Forget
and recreation start a new copy. Approval metadata belongs to the active copy in
the same redb store, outside its content revision. Older stores need no migration.

`task_context archive_copy` names the destination notebook, its expected revision,
the memory ID and the revision to move. In one write transaction the owner checks
both revisions and the recorded consent, adds the full original record and consent
to a notebook artifact, removes the active copy and approval, and queues its search
deletion. Any refusal leaves both sides intact. After a lost reply, inspect the
notebook for `archived-copy-<memory revision>` and peek its original. A later
explicit forget of that notebook removes its archived artifacts. Keeping an
active copy, exporting a backup and deleting an original task retain their existing
contracts.

Tests must exercise silence, exact-match advice, persistent dismissal, promotion and
indexed retrieval, revision collision, stale source refusal, supersession conflicts,
and abrupt exit before and after promotion or mixed-copy deletion commits. Broader contradiction or
constraint-violation detection uses the owner-selected structured contract below;
pilot v2 is to measure real-host benefit (owner, 2026-11-06).


T004 grounded review continuation (2026-10-10): read-only
`review {expected_revision,paths,finishing,max_bytes}` checks up to sixteen explicit
paths against fresh links on active selected constraints/rejected attempts. Finishing
also selects requirements, constraints, work and questions. It delivers at most eight
complete attributed originals, with explicit silence, omitted/stale counts and
`verified:false`. It does not infer an actual conflict, repeated action equivalence,
completion or host consumption. Exact-action `advise` remains available.

This uses the existing task record and source snapshot, without a new field/table,
background loop or model call. Revision mismatches refuse. Existing rejection dismissal
persists through restart/restore; work/question selection controls their review presence,
and view restoration may select them again. Protected task entries cannot be hidden.
Focused tests cover relevance, silence, stale sources, bounds, revision/path refusal
and CLI restart behavior. Measured unnecessary interventions and verified host outcomes
remain pending; source-linked reminders are not semantic contradiction reasoning.

T004 structured assertion continuation (owner, 2026-11-13): contradiction and
constraint reminders compare explicit caller assertions, without interpreting prose.
Keep the existing task row, CAS edits, source snapshot and bounded review operation.
A separate rule store, solver, worker or model would add ownership without improving
the selected literal comparison. This is task state, not a source retrieval ranking
change or proof of real-host benefit.

- An entry optionally carries `assertions`, at most sixteen
  `{key,relation,value}` objects. Keys name caller-defined **single-valued** facts,
  including scope/environment identity when relevant; they match
  `[A-Za-z0-9][A-Za-z0-9_.:/-]{0,127}`. Values are nonblank UTF-8 strings of at most
  512 bytes. Match keys and values exactly; do not normalize case, numbers, units,
  aliases or prose. Duplicate keys within one entry/request refuse. Empty/missing
  arrays preserve existing behavior; null, unknown fields/relations and oversized
  inputs refuse before mutation.
- `relation` is required: `equals` or `not_equals`. Observations, hypotheses and
  decisions may assert `equals` only. Requirements and constraints may use either
  relation. Other entry kinds cannot carry assertions. These are attributed caller
  claims, not inferred facts or proof that a constraint is valid.
- `review` optionally accepts up to sixteen proposed `assertions`, all `equals`.
  For an active selected observation/hypothesis/decision, the same key with a
  different value produces `assertion_conflict`. For a requirement/constraint,
  a different value violates `equals`, and the same value violates `not_equals`;
  either produces `constraint_violation`. Missing keys and satisfying values are
  silent. Existing path/finishing reminders still apply independently. A matching
  structured trigger takes precedence over a path/finishing trigger for that entry,
  so it is delivered once, with every conflicting stored/proposed assertion.
- Preserve freshness, revision/workspace checks, supersession, selection, protected
  entries, eight complete originals, byte caps and omitted/stale counts. Folded
  entries retain their assertions; no summary changes an asserted value. No review
  writes state, certifies truth, blocks an action or claims host consumption.
- Hash the exact canonical serialized assertion array separately from the existing
  text digest. Validate both on every task decode. Include assertions and their
  digest, only when nonempty, in inspect/peek/render and structured advice; rendered
  task views retain them within the existing shared delivery budget. Existing rows
  need no rewrite; missing fields decode as empty. Older readers refuse unfamiliar
  task fields rather than silently discarding them. No new table or index is needed.
  Export/forget and fault recovery retain the same transaction. Project-memory
  promotion still copies decision prose and links; its attribution also binds the
  assertion digest when present, without introducing task rules into memory search.
- Verification: real store comparisons and silence; exact scope/value matching;
  malformed/duplicate/oversized input rollback and revision preservation; source
  staleness; fold/select/supersede/restart; digest corruption refusal; abrupt exit
  before/after commit; real CLI/opt-in MCP parity and catalog; mandatory task-view
  token/byte caps. Real-agent intervention quality and task outcomes remain open
  for the separately authorized pilot v2.


### T005 — Recover evidence by content and compose task-aware retrieval

Status: implemented locally in the experimental branch. Sandbox verification and
remaining host-outcome limits are recorded in [validation](../../docs/validation.md#task-aware-retrieval-and-recovery-search--2026-10-09).
Pilot v2 is to measure its host outcomes (owner, 2026-11-06, Status above); T005
stays open until an authorized run passes.

Authorized continuation on the experimental branch: connect retained task state to
source retrieval. Current failure: `peek` needs a remembered entry ID, and separate
`render` and `context` calls have independent snapshots and budgets. Add read-only
search over one bounded task and select its view inside source retrieval's final
read transaction. Reuse the existing table, revision, tokenizer and packing ladder;
no new schema, index, worker or background capture. A separate task index would add
replay and deletion machinery for at most 128 entries / 2 MiB per task.

- `task-context` command `search` takes `expected_revision`, `query` (1..256 nonblank
  bytes), `limit` (1..32), `max_bytes` (512..65536), optional `after_id` and
  `include_history` (default false). It searches original text, including folded and
  deselected entries. Matching is literal UTF-8 with ASCII case folding; it does not
  infer semantic equivalence. Sort by entry ID, return one first-match excerpt per
  entry with original byte offsets/digest, attribution and source-link freshness.
  A cursor is valid only against the same requested task revision; active entries
  are the default. Byte-limited pages identify continuation or refuse if no hit fits.
- Source `context` optionally names a task ID and expected revision together. The
  task belongs to the primary store. Task revision, immutable entry bytes, current
  view, supersession and source-link statuses validate in the **same final read** as
  that root's source/graph/project-memory evidence. Missing/forgotten/stale-revision
  task state fails the request rather than silently dropping its constraints.
- Every selected active entry is mandatory, with its current original/summary
  representation and attribution. Requirements and constraints remain expanded.
  A `task-view:` JSON line carries the view plus its SHA-256; the hash binds the exact
  canonical serialized view, including freshness. It identifies delivered content,
  not host consumption or verified truth. No stored state is edited by retrieval.
- The ordinary source ladder consumes the remaining shared token/byte allowance.
  Every packing trial counts the task line too. Source items may be omitted visibly;
  task entries cannot be silently omitted or newly folded. A view too large to fit
  requires an explicit fold/selection edit. Optional project memory retains normal
  source-first packing after the mandatory task view.
- Multi-root queries retain per-root snapshots; only the primary task state is
  included, once. Selecting a task requires the primary to be selected and serving.
  Reference-root text is never interpreted as primary task state. No global snapshot
  or cross-root admission is implied.
- Verify folded/deselected observation discovery and UTF-8 exact recovery after
  restart; pagination/conflicts/forget; final-read task change and source staleness;
  protected entries and exact token/serialized-byte caps under anchored, unanchored
  and multi-root retrieval. Keep default source-context responses byte-identical.

#### T003 exported host application continuation — 2026-10-10

Implement an explicit frozen `export_host` packet from one revision's complete
selected view, binding one selected folded observation to its original hash and
host tool_call_id. Protected entries retain the existing mandatory-original rules.
The existing Rust gateway applies it under the [adapter contract](../003-agent-retrieval-context/contracts/adapter-economics.md#experimental-exported-task-view-application--2026-10-10).
This avoids a new host extension runtime or store-owning service. Retained originals
support expand/re-export/restart; packets and host history remain caller-owned and
must be deleted separately after forgetting a task. Ordinary MCP application remains
unknown. The following continuation implements live synchronization. Applying a view
through ordinary MCP and broader host-region selection are named limitations (owner,
2026-11-19; see below).

### Portable decision card — 2026-12-06

One current decision can be handed to a reader that has no Foundry, as a frozen
card, and a held card can be rechecked against the live store. Neither read
writes the notebook. The requirements are the OpenSpec change
[`portable-decision-card`](../../openspec/changes/portable-decision-card/specs/decision-recall/spec.md).

**`decision_card`** takes the notebook's current `expected_revision` and a
decision's `entry_id`, and returns `card` and `card_sha256`.

| Card field | Value |
| --- | --- |
| `format`, `scope`, `source_freshness` | `foundry.decision_card.v1`, `exported_decision_snapshot`, `fresh_at_export` |
| `limitations` | Three fixed sentences: a copy at the named revision and not the live store; later changes show only through `recheck_card`; not proof that anyone read or applied it |
| `workspace_id`, `task_id`, `task_revision`, `entry_id` | Where the decision was read and at which notebook revision |
| `decision_revision` | The decision's own number; omitted for a decision saved before decisions were numbered |
| `decision_token` | The `decision_ref` token `decision_uses` returns |
| `text`, `author`, `source`, `sha256` | The decision's words, its author, its recorded provenance and its entry digest |
| `role` | The decision's own speaker when one was recorded; otherwise the key is absent. `answers` is never copied |
| `links` | One object per link: the effective `handle` (as last re-confirmed, otherwise as cited), `path`, `start`, `end`, `file_sha32` and `anchor` |

An `anchor` holds the span's `len`, the SHA-256 of its bytes and its first 48
bytes cut at a character boundary. For a Rust span whose tokens are certain it
also holds `code`, the [code digest](../003-agent-retrieval-context/contracts/shared-source-review.md#a-code-link-after-an-indexed-edit).
Anchors are read from the indexed bytes when the card is cut, so a link saved
before anchors existed still carries one. Nothing else from the notebook is in
the card: no other entry, assertion, dependent or original.

**Canonical bytes.** `card_sha256` is the SHA-256 of the card written by
RFC 8785: object keys sorted, no whitespace, strings escaped as `\"`, `\\`,
`\b`, `\f`, `\n`, `\r`, `\t` and lowercase `\u00xx` for other controls, all
else as UTF-8. A card holds only objects, arrays, strings and integers from 0
to 2^53-1. An absent field is omitted, never `null`.

**Refusals.** As `decision_uses`: `conflict` for a stale `expected_revision`,
`invalid_argument` for a superseded decision or an entry that is not a selected
decision, `not_found` for an unknown entry, and `stale_handle` when any link is
not fresh. A card is never cut for a rule whose linked source needs review.

**Checking a link without Foundry.** With the file's bytes at the reader's own
commit: `current` when the file's SHA-256 starts with `file_sha32` and bytes
`start..end` have the anchor's digest; otherwise `moved` when exactly one run
of `len` bytes that starts with the anchor's head has that digest, `repeated`
when several do, `changed` when none does, and `missing` when the file is
absent. This check compares bytes only, so a comment added inside the span
reads `changed`.

**`recheck_card`** takes the `card` and its `card_sha256` on the card's
notebook, with no `expected_revision`. It reports the decision as `current`,
`superseded` (with `superseded_by`), `deselected`, `recreated` (the same IDs
now name a decision with another token) or `missing`, and each link by handle
as `fresh`, `missing`, or `stale` with `bytes`: `moved` or `comment_only` (each
with `current_handle` and `lines`), `repeated`, `changed` or `unchecked`. It
searches for the card's own anchors within the limits every notebook read
keeps. The reply carries states and handles and never the decision's words. It
refuses, with `invalid_argument`, a card whose digest does not match, one that
is not a well-formed `foundry.decision_card.v1` and one for another notebook,
and with `wrong_workspace` one for another workspace.

**Routes.** `recheck_card` is a read on the command line, the MCP tool and the
terminal's shared route. `decision_card` is answered by `foundry task-context`
directly and through `--shared-owner` or `--worktree-of`. The MCP tool refuses
it with `unsupported_mode` and `task export uses CLI`, and its schema does not
offer it: the shared route marks each of its requests with the header
`x-foundry-route: terminal`, and the server cuts a card only for a request that
carries it. A chat model chooses tool arguments, never headers, and the
standard-input bridge forwards tool calls only. An operator who configures a
host to send that header has used the operator's own authority.

A card proves what the store held when it was cut. It is not signed, and
Foundry does not enforce its use by any consumer.

### Live host continuation — 2026-10-10

003's [live synchronization contract](../003-agent-retrieval-context/contracts/adapter-economics.md#live-owner-synchronization--2026-10-10)
now consumes this owner's existing atomic `render` read over authenticated loopback MCP.
Task edits require no file projection or second store owner. The gateway pins an
explicit exported binding, resolves the current selected view for each request and
refuses a revoked/unavailable binding. Folding stays caller-authored, original history
stays recoverable, and a concurrent edit after resolution is outside that snapshot.
Real-provider task outcomes remain open for pilot v2 (Status above). Owner decision,
2026-11-19: three task-view host extensions are named limitations, with no work
planned: applying a view through ordinary MCP, broader or multiple host regions beyond
the one tool result the gateway replaces, and automatic selection (the exported
binding names that result explicitly today). They re-enter when a supported host
acknowledges applying a view delivered through ordinary MCP, or when an authorized
real-host run, such as pilot v2, fails because one explicitly named region could not
carry the view ([record](../../docs/validation.md#owner-decisions--2026-11-19)).

### Freshness visibility on compact memory lines — 2026-10-25

Validated search/context hits carry their source-link statuses from the same final
read transaction that validated the row: one `MemoryHit.source_links` vector of
handle/status pairs plus a fixed-order `links_status()` name. The compact line gains
a `[links:<status>]` marker — `none` for an unlinked record, otherwise each present
status once in fresh+stale+missing order joined by `+` — rendered by the one shared
`memory_line` for every compact consumer, CLI and MCP alike. Status reporting is
read-only: no pruning, no revision consumption, no claim that the record itself was
revalidated, no invented timestamp, and `get`'s exact per-link handles/statuses are
unchanged. Stale or missing links never affect a record's eligibility.

### Later notes and earlier decisions

For a meeting note or ticket of up to 4,096 bytes, `find_decisions {text}`
searches current selected entries in the admitted workspace without a task ID.
Keep the original in the chosen feature with `capture`. Read `connections
{entry_id}` to see which earlier passages the saved note may affect. Give
the note and each suggested passage a verifiable entry ID, attribution,
hash and byte range. Source-backed passages retain their indexed citations.
A decision, an explicit requirement or constraint, and a captured account
keep their original kinds. Shared words indicate a possible connection.
Two plausible passages produce one clarification naming both.

Only `review_connection {expected_revision,entry_id,prior_id,prior_span,disposition,author}`
records an operator's choice and the exact byte range they saw. A later read
returns the two most recently reviewed passages with their attributions and
current source status. The full history keeps every reviewed range. Accept attaches the earlier entry to the note's
current view. Dismiss removes the pair from suggestions. Both originals stay
available. Every changed disposition is attributed and revisioned in the
owning task's transaction. Restoring a view preserves the review history.
A superseded or stale source cannot authorize a current connection. The
review applies to the relationship alone. Decisions, promotions and project
memory continue to use their existing explicit operations.

The local search returns at most two source passages with qualifying word
overlap using English word stems in one or two adjacent sentences, bounded
to a contiguous 512-byte window. It reports matching and stale
counts. Captures longer than the query limit use the first 4,096 bytes for
discovery and retain the entire original. The task owns up to 128 review
events. Older task records start with an empty history. Use the updated
experimental reader for records containing reviews.

Workspace decision discovery also follows one explicitly declared requirement
or constraint to the saved decision it relies on. This lets someone find a
decision using the dependent feature's explanation on their first encounter.
Return both attributed passages with exact byte ranges. Recheck the declaration,
decision identity, selection and indexed handles in the same transaction.
A changed or forgotten decision cannot be revived by an old declaration.

Keep the two-result limit. A workspace lookup names up to four further
entries that met the bar but fell outside the two in `more_matches`, strongest
first. Each carries `task_id`, `title`, `entry_id` and `kind`, as in `withheld`,
and never its text. The key is absent when nothing was displaced, and
`matching` still counts every match. Check at most eight wording-matched declarations,
report how many fell outside the shortlist, and count each admitted entry once.
Prefer a lead covering more distinct query terms. Two terms in a long question
need a matching phrase, sufficient query coverage, or additional evidence
across the declared relationship. Weak wording alone asks for the relevant
feature or rule. Both passages report `directly_cited_originals` when they
have explicit source citations. A changed original marks the passage
`needs_review`. An operator can open source_review for the full comparison.
The task-scoped connection review and saved proposal operations retain their existing contracts.

A workspace lookup names a rule it withholds. A decision, requirement or
constraint that met the bar for a candidate while one of its source links was
not fresh appears in `withheld`. The list holds at most four entries, best
match first, each with `task_id`, `title`, `entry_id`, `kind` and its `links`
with their [located state](../003-agent-retrieval-context/contracts/shared-source-review.md#a-code-link-after-an-indexed-edit).
It never includes the entry's text, and the key is absent when nothing is
withheld. A wording match below the candidate bar is counted without being
named. A lookup scoped by `feature_title` lists up to four of that feature's
withheld decisions. `stale_omitted` is unchanged. It counts each skip, so it
can exceed the number of withheld entries. With no candidate and a withheld
rule, the clarification says a matching saved rule was withheld because its
code link needs review, and optional semantic ranking adds no lead. A
withheld rule is not authority until `reconfirm_link` makes its link fresh.

If a workspace lookup offers a `recovery_question`, a client helping the
operator recover a saved decision asks it. After the operator supplies the
title or the part they remember, repeat `find_decisions` with the original
`text` and their words in `feature_title`. An exact title takes priority,
ignoring surrounding whitespace and ASCII case. A unique exact title scopes
the read to at most two current decisions, with wording matches first.
Duplicate exact titles remain unresolved.

When there is no exact match, a fragment can match a contiguous sequence of
whole title words in order, ignoring case. It must include a distinctive
word. Short or common function words alone cannot suggest a title. The
response gives the total `matching_feature_titles`, up to three saved title
strings in `feature_title_options`, and an empty decision candidate list.
Ask the operator to choose an exact title, even when only one is offered.
If the desired title is outside the shown options, ask for a longer fragment.
Retry with the original question and the title the operator selected.
An unknown title returns a clarification and an empty decision candidate list.

Ask which quoted decision applies. A decision with changed supporting
evidence includes one `changed_support` example from the existing review
operation. Its current excerpt retains its role as an exact quote or position
preview when available. The full set of supports remains in source_review. Naming
a feature establishes the search scope. Applicability remains the operator's
judgment. This lookup writes nothing.

The second route applies the bounded candidate selection studied in
[Hindsight’s fusion implementation](https://github.com/vectorize-io/hindsight/blob/550ef5e304623be2a456913acbac1b1a834fb2c3/hindsight-api-slim/hindsight_api/engine/search/fusion.py#L29)
and its [cap tests](https://github.com/vectorize-io/hindsight/blob/550ef5e304623be2a456913acbac1b1a834fb2c3/hindsight-api-slim/tests/test_fusion_cap.py).
Foundry ranks distinct question terms across one human-declared dependency
and reopens the referenced decision locally. [Implementation](../../src/task_context/connections/discovery.rs).

### Shared originals across features

A project notebook can hold a meeting and a specification independently of any
feature. Each feature can retain its own attributed reliance on a quoted range
of a shared original. Preserve the original capture, supersession history and
confirmed wording. Resolve each support separately on read so an operator can
see both an edited specification and a still-current independent meeting
record. See the [operator contract and implementation plan](../003-agent-retrieval-context/contracts/shared-source-review.md).

#### What changed since the last project review

An explicit review mark is shared by the trusted clients of one local project
store. Reading a brief never marks it. Before the first mark, show the current
material entries as a first review. After a mark, show new or changed decisions,
requirements, constraints, work, implementation artifacts and outstanding
questions across live notebooks. A question stays open after acknowledgment.
A view-only housekeeping edit does not make a completed change new again.
Fingerprint the selected entries and their current evidence, including the
decision a requirement relies on. Retain only digests in the mark so forgetting
a notebook does not leave a second copy of its contents. Identify withdrawals
as leaving the reviewed view. Do not infer a deletion or a resolution.

The workspace commands are `review_brief` and `mark_reviewed`. Page through
the same snapshot before explicitly marking its token. A concurrent material
edit requires a fresh brief. For restore work compare the CLI and desktop
`status.store_location_id` as well as the workspace ID. The location ID names
the canonical directory on the local machine. It does not certify the bytes
in it or grant permission to switch the desktop connection.

#### Explicit desktop store switch

A shared HTTP owner can admit one operator-verified recovery directory for the
same workspace. Its launch manifest pins the restored location and a current
saved decision by task, revision, entry, author and digest. Verify the closed
backup and extracted files before admission. An explicit switch reopens the
pinned decision on the restored engine before selecting it. A mismatch refuses
the switch. Returning to the original requires no acknowledgment or mutation
in the recovery store. An MCP client cannot supply a filesystem path.

A new desktop connection binds to the selected store for its entire session.
Existing requests and sessions keep their store. Status identifies the actual
session location. Restarting the owner selects the original. The restored
connection serves core source and task tools from its own directory, with the
same delivery limits. The original keeps its own configured runtime.
