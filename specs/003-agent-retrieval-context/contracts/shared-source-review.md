# From two originals to a feature review after an edit

## Operator workflow and acceptance

Give a project a meeting export and a specification once, before deciding which
features need them. Use a stable project notebook and the existing create and
capture operations. Supply the original text with its attributed source label
or capture an admitted, indexed file. The receipt identifies its owner, entry
and revision. Retrying a capture returns the same entry. A change to a pasted
document explicitly supersedes its preceding capture. Its lineage survives a
change of label. Indexed evidence becomes stale when the indexed file changes.

A feature's current requirement, constraint or decision can cite an exact
passage of either original. Two features may cite the same passage. Each
citation identifies who confirmed it and which claim it supports. The feature
stores a reference to the passage. Both original documents remain recoverable
through inspect and peek. A source edit never rewrites a feature's claim.

An operator may teach Foundry a phrase when confirming the citation. From a
fresh client, ask in team language which features need review. The answer
names features, quotes the claim, distinguishes each changed or missing support
from every surviving independent support for that claim, and points to the
original, its successor when available, and any linked code. A wording-only
match asks whether the cited claim is what the operator means. Only an explicit
choice can create or replace a citation. The workspace review queue remains
available when the question uses entirely new vocabulary. A matching billing
term supplies no evidence that a billing feature depends on the same decision.

### One change brief from a shared notebook

When a returning operator gives no notebook or feature name, workspace
`list` with `recent: true` returns the five most recently edited live tasks
in descending task revision, with the count of older tasks. Read the current
records for implementation evidence, questions and cited notebook identities.
The revision orders saved task edits. It says nothing about the operator's
last visit, source-index changes or a task that was forgotten. The ordinary
alphabetical list and its cursor remain available for browsing the workspace.

A returning operator can ask for a single brief from a named meeting and
spec notebook. The read takes the notebook's task ID and one consistent
workspace snapshot. Include a feature through its recorded citation or
declared decision dependency. Nearby wording alone never includes a feature.
Return the quoted claims, changed and surviving support, earlier adopted
passages after a correction, and the current questions and decisions saved on
each included feature. Identify the original behind each quote so the operator
can open it. Label previews and stale dependencies. A question deselected after an answer drops out of the open questions.
Its original remains available.

The brief gives the client evidence to distinguish local work from release
permission. A current citation alone cannot authorize either. Each page
permits 4,096 UTF-8 result bytes. In a single read transaction, scan
up to 1 MiB of serialized notebook and proposal records, checking the request
deadline between records and entries. A workspace can use all its notebook
slots and still receive a complete brief. If the scan budget is exhausted,
return an incomplete reply without features, with that reason, and direct the
client to paginated source review and the feature originals. Linked evidence
larger than one page continues on later pages of the same brief, described
below; it never sends the reader to `source_review`. Acceptance uses the recorded release
meeting, both versions of spec 003 and two affected features. First verify
the outstanding choice as of the handoff, then read again after its recorded
answer. Billing wording alone must produce no additional dependency.

#### Pages of one brief

A page holds whole features, or a feature shortened to its claims. A page
that does not finish the brief has `complete: false`, a `reason` and
`next_after_id`. Send the same request with `after_id` set to that value for
the next page. The cursor is scoped to the notebook: a write to the notebook
or a linked feature, a reindexed source, a changed option (`reader_view`,
`include_code`, `memory_id`) or, with `memory_id`, a change to the copy or its
approval refuses the continuation with a conflict that says to restart
`change_brief`. A write to an unlinked notebook does not.
A malformed cursor is an invalid argument. Page 1 alone carries the
notebook's own decisions and questions; when they would leave room for no
feature they are cut, with `notebook_questions_complete: false` and the
count left out.

`omitted` names each linked feature not delivered so far: task ID, title,
revision, action and reasons, at most eight rows within 1,024 bytes, with
`omitted_count` when more remain and `reasons_cut` on a row whose reasons
were shortened. A feature too large for an empty page is delivered with
`claims_only: true` and the count of what was left out. If its claims alone
do not fit, it appears only in `omitted` with `oversized: true`, and no page
of that brief is `complete`. Every page that is not the last delivers at
least one feature or one `oversized` row. Only the last page of a brief that
delivered every feature in full is `complete`. `include_sha256` and
`if_sha256` apply to a complete single page; an incomplete page never answers
`unchanged`.

#### An action and its reasons

Features are ordered by action, `needs_decision`, then `needs_person`, then
`stands`, and then by task ID, across every page. Each feature and each
`omitted` row carries `action` and one to four `reasons`, each an entry ID
and a `why`:

| Action | When | Reasons |
| --- | --- | --- |
| `needs_decision` | a claim is `needs_review` | `support_changed`, `link_not_fresh`, `decision_changed`, `decision_source_changed` |
| `needs_person` | no claim needs review and the feature lists a selected open question | `open_question` |
| `stands` | neither | `support_revised_and_recited` (with `original` and `previous_original` passage indices) for each support carrying `previous_original`, then `supports_current` |

The action is a derived label. It changes no status, permits nothing and
never says that a copy may be archived. `evidence_key.actions` in the reader
view repeats that definition.

#### A decision quoted once per page

When a claim relies on a decision that is an earlier claim on the same page,
its dependency carries `claim: [feature_index, claim_index]` pointing at that
claim instead of an `original` passage, so the decision's words appear once.
A decision on another page, or in a feature listed later, is still quoted as
an `original` passage. A dependency passage cut from a record longer than 512
bytes keeps `quote_complete: false` and `original_bytes`.

#### The archive guard's facts for one named copy

With `memory_id`, one page of the brief, or a scan-budget reply, carries `copy`: the ID,
its live revision, the guard `status` (`approved` or `approval_required`)
and the stored `approval` (revision, and reviewer cut to 64 bytes with
`reviewer_complete: false` when cut), or `{id, status: "not_live"}` when no
live copy has the ID. The brief leaves out the approval's provenance; the
read-only `memory archive_status` returns the full receipt. These are facts,
not permission: `copy` carries no action and no feature link, and the brief
never writes, approves or archives. Archiving is a separate `archive_copy`
that the guard checks at write time. The copy rides on the first page that has
a fixed 355 bytes to spare (the `copy` key and the largest copy, 347 bytes)
beside the features that page delivers anyway, and each page before it carries
`copy_follows: true`, so naming a copy adds no page and moves no feature. The
reservation is the same whatever the copy's state, so page boundaries and the
copy's page are the same for a copy that is not live, approved or edited after
approval. Only when no page has that room does page 1 reserve it: features
that no longer fit move on, and a first feature that fits an empty page but
not beside the reservation starts page 2 whole.

For an action handoff, request `reader_view: true`. The brief explains which
fields identify records, what current support means, and how to distinguish
permitted preparation from proof that shipping conditions have been met.
An original marked `in_notebook: true` takes its task ID and revision from
the enclosing brief. A later passage with `same_source_as` reuses the earlier
passage’s record address and attribution, with its own offset and quote.
A dependency with an `original` points to that decision’s address. An absent
feature question and decision list is empty. Selected claims carry any explicit
assertions grouped under `asserted.equals` or `asserted.not_equals`. The author
supplies those values. Check the claim’s source status before using them.
The view preserves passage numbers, exact quotes, dependencies and freshness
under the same byte limit. Refresh the same view when comparing digests.

Across clients, a notebook revision identifies edits to that task. A linked
feature can withdraw a citation while the notebook revision stays the same.
Request `include_sha256: true` to get a content digest with a complete
brief, then pass it as `if_sha256` on a subsequent read. Equal content
returns a small `unchanged: true` response. Changed content returns the
current brief. Compare the complete serialized view, including scope, code
links when requested, current source status and feature questions. An
incomplete scan cannot establish equality. Evidence takes precedence if
adding the digest would exceed the existing byte cap. A matching restored
backup establishes equality with that saved view at the time of the read.

### Trace a claim to code in an admitted repository

For a code question, request the notebook's `change_brief` with
`include_code: true`. A linked claim and its governing decision expose their
saved source handles with current index status. Retrieve the guard. Use its
identifier to search the other explicitly admitted root and retrieve the
production call site. A search hit is a lead until the retrieved caller
shows the call and how it handles the result. Keep the two root identities.
After an indexed edit, report a stale or missing saved handle, any surviving
evidence and what the new bytes show. A newly found handle can support the
current explanation. Replacing the saved citation requires an explicit edit.
Spec 007 owns admission and routes each retrieval to the handle's workspace.

### A code link after an indexed edit

A notebook entry's source link names a byte range in one version of a file,
so an indexed edit anywhere in that file makes the link stale. When a link is
written, the entry records the length, digest and first bytes of the linked
span. For a span of a Rust file it also records a code digest: the count,
SHA-256 and first of the span's code tokens, which are the leaves of its
syntax tree without ordinary comments and whitespace. A doc comment and a
string, raw string, byte string or char literal each count as one token of
their whole text. No code digest is recorded when the file does not parse
cleanly, when an edge of the span falls inside a token or a comment, or when
the span holds no code token. A later write to the same notebook records the
span for earlier links that are still fresh, and the code digest for fresh
Rust links that lack one, at most 32 a write and only while the record has room.
A captured original saved before this record existed never gains one. A
stale link without that record is `unanchored`, and Foundry cannot say what
became of its bytes.

For a recorded span, compare its bytes with the complete current indexed
file at the link's path. `moved` means they occur exactly once, at the cited
offsets or elsewhere. The link then reports `current_handle` and the current
`lines`. The cited line numbers are not kept. `repeated` means more than one
occurrence, including overlaps, and no occurrence is chosen. `comment_only`
means the bytes do not occur and exactly one run of the current file's code
tokens has the recorded code digest: comments or layout changed and the code
did not. The link reports `current_handle`, from the run's first to its last
token, and `lines`. `changed` means the bytes do not occur and the link is not
`comment_only`. That includes a link without a code digest, a file that is
not Rust or no longer parses cleanly, no matching run or more than one, and a
token search that reached the work limit; an edited string literal, doc
comment, attribute or identifier is a code change. `unchecked` means the
byte search reached its work limit first. `inspect`,
`render`, a `source_review` claim and the `withheld` list of `find_decisions`
report this state in `bytes` beside the link's `stale` status. A link whose
file has left the index has status `missing` and no `bytes`. A stale link
into a file whose stored chunks are damaged is `unchecked`. Byte-capped
briefs, review digests and the gateway's
[live task view](adapter-economics.md#live-owner-synchronization--2026-10-10)
keep the handle and status alone. When the view with link detail does not fit
`render`'s `max_bytes`, `render` returns each link with its handle and status
alone and adds `link_detail: "omitted_for_max_bytes"`. The marker counts
against the budget; when the plain view and its marker do not fit, `render`
refuses. The live task view drops the marker with the detail.

A moved link is still stale and authorizes nothing, and so is a
comment-only link. Its rule stays out of decision candidates, and every
operation that requires a fresh link still refuses it. An earlier
confirmation does not make it fresh. On a `context` or `retrieve` read and in
`diff_impact`, a selected decision, constraint or requirement whose moved
bytes overlap the delivered range has a `gov:` row with status `moved_link`;
one whose comment-only code overlaps it has status `comment_only_link`. The
row quotes the rule and gives `source_link`, `current_handle` and `lines`. It
is not attached to whatever now occupies the cited offsets. Repeated, changed,
unchecked and unanchored links keep a `stale_link` row at their cited
offsets, without a quote.

`reconfirm_link` is the explicit edit. It takes expected_revision, entry_id,
the link's `handle` and an author, and a change consumes a notebook revision.
Nothing re-confirms a link automatically. For a moved link it records the
handle of the same bytes at the current file hash with basis
`identical_bytes`. An optional `to` must equal that handle. For a
comment-only link it records the handle of the unchanged code with basis
`identical_tokens`, and the recorded span becomes that of the current bytes;
an optional `to` must equal that handle too. For a repeated,
changed, unchecked, unanchored or missing link the operator supplies `to`, a
fresh handle that passes the checks of a new citation and may name another
path for a renamed file. The basis is `operator_selected` and the recorded
span becomes that of `to`. A fresh link has nothing to confirm: one without a
recorded span gains it, and a different `to` is refused because citing other
bytes takes a superseding entry. A captured original and a superseded entry
refuse the operation.

The original citation is kept. The entry, its ID, digest and decision
reference stay the same, so a dependency declared on the decision still
resolves. Reads use the confirmed handle from then on. `inspect` and `render`
show it with the `cited` handle and the author, revision and basis of the
latest confirmation. `inspect` also lists up to eight confirmations per link,
oldest first. This state describes an entry's own code link. The
`quote_match` status under [Commands and output](#commands-and-output)
describes a cited passage of a captured original and is unchanged.

### Outcome records

`record_outcome` saves what a named check reported about code a rule governs.
It takes expected_revision, entry_id, a fresh `handle` for the checked bytes,
a `check` label of at most 128 bytes, a `result` of `passed`, `failed` or
`not_run`, an author and `output_sha256`, the SHA-256 of the check's output. A
`passed` or `failed` result needs the digest; a `not_run` result may omit it.
The entry must be a selected, current decision, constraint or requirement, and
the handle must pass the checks of a new citation. It need not be one of the
rule's own links. A commit consumes one notebook revision and replies with the
record. An exact repeat of the latest record replies `existing` and consumes
none. An entry keeps its latest eight records, and `inspect` and CLI `export`
list them under `outcomes`, oldest first. A read-only owner and the shared
command-line route refuse the write.

Foundry runs no check and does not verify the digest. Every read labels the
record `basis: "caller_report"`. A `find_decisions` candidate and a `gov:` row
carry the latest record as `check_outcome`, with `state`, `result`, `check`,
`handle`, `author`, `revision` and the digest when one was given. While the
checked file is unchanged the state is the result, and `not_run` reads
`inconclusive`. Once the file's indexed hash differs, the state is
`needs_review` and `bytes` says what became of the checked bytes, as for a
stale link: `moved`, `comment_only`, `changed`, `repeated`, `unchecked` or
`missing`. Only a new record against fresh bytes makes the state measured
again.

An outcome is an annotation. It never adds, removes, reorders or withholds a
candidate or a `gov:` row, never changes a row's status and never re-confirms
a link. A rule with no record reads exactly as before. A rule withheld for a
stale link stays withheld whatever its outcome, and a withheld rule shows no
`check_outcome`. The row is counted whole against the read's `gov:` budget:
a row that does not fit is left out and the `gov: partial` line names the
cut; no row is sent with its outcome removed.

## Implementation plan

1. Extend 008's existing task record with optional, attributed citation
   history. Stamp new captured entries with the existing workspace monotonic
   revision so deleting and recreating the same bytes cannot revive a link.
   Older captures have their original legacy identity. Read them in place.
   Use the existing writer, optimistic feature and source revisions, size and
   capacity limits. Compare the selected quote and current source during the
   write. An exact replay is idempotent. Reconfirmation explicitly selects the
   corrected passage, and withdrawal retires the citation. Keep the history.
2. Add cite_source on the feature and source_review at workspace scope to the
   experimental task_context interface. Read both ends in one snapshot,
   following explicit capture supersession. Display old and current evidence,
   marking excerpts clearly when a passage has changed. Verify indexed handles.
   Enumerate bounded pages of claims with continuation and honor cancellation.
   Resolve source identity before using any learned wording. Reuse Foundry's
   local passage matching. Report wording leads separately from established
   feature dependencies and review state.
3. Use two features with shared spec support, one independently supported by
   a meeting, and an unrelated billing feature. Exercise capture replay,
   cross-feature confirmation, a fresh process, an edit, correction, and
   missing or recreated evidence. Verify recovered quotations, authors and
   revision identities. Open the cited code through existing context/retrieve
   when a claim has code links. The client can use natural questions without
   supplying a feature or source ID for discovery.
4. Run the local repository gates on the implementation and exercise the
   installed executable through fresh local MCP sessions using isolated
   operator data. Record the actual boundary, update the handoff and publish
   the green commits to the experimental branch with remote readback.

The durable record and original capture remain in 008. This contract owns MCP
delivery in 003. The first implementation uses explicit source attribution
and confirmation, with no external service, model, background worker or
new store. The review reflects the latest committed Foundry index or supplied
correction. Source text outside those boundaries is unknown.

## Commands and output

### Optional semantic recovery of a saved decision

For a title-blind workspace `find_decisions`, an MCP owner launched with
`--experimental-task-context` and `--decision-semantic-profile FILE` may add
up to two `semantic_leads` when ordinary lookup asks for more information
with zero candidates, or when every candidate is an attributed account.
Keep the ordinary candidates and clarification intact. When a direct
decision and an attributed account from the same feature fill both slots
using exactly the same matched words, they can repeat the same scope error.
Offer at most one different saved decision for comparison. A decision
reached through a declared requirement, independently matched candidates,
an explicit promise or an indexed passage keeps the ordinary route.
The owner ranks only selected, current decisions with valid indexed links.
When its scan finishes, `semantic_stale_omitted` counts the decisions it
skipped, before or after scoring, for a link that is not fresh; it names none
of them and is absent when the count is zero or on `passage_budget`.
It compares the operator’s unchanged question to the first 512 UTF-8 bytes
of each decision, ending at a character boundary. A decision may offer one
additional passage for ranking. Use the newest active citation bearing the
operator's wording, provided its original is identifiable and its source
is current or explicitly revised. The
higher score belongs to the same decision. Return its saved quotation and
current source status. Withdrawal removes the wording from subsequent
lookups. Never use a position preview as team wording. The local profile supplies
the tokenizer, query and document templates, and a single resident worker.
This mode leaves source retrieval on its ordinary path and needs no prepared
source vectors, task vector store, network request or write to project memory.

Scan the current decisions across notebooks under the request deadline. Collect
up to 1 MiB of decision addresses, quotes and confirmed wording per question.
Return the ordinary lookup with `passage_budget` if the full pool exceeds that
bound. A busy or unavailable worker also leaves ordinary lookup available.
The resident worker's owner caches up to 8 MiB of decision embedding values in
memory, keyed by the exact passage digest under that owner's verified profile.
Each scoring call discards keys outside its current pool and computes missing
vectors in bounded batches. Repeated text needs one vector. Recompute question
scores on every lookup. A restarted owner starts cold. Model work shares one
1.5-second ceiling. Publish leads only after scoring the complete pool.
Before returning a quote, validate its saved identity, feature revision,
selected state, linked sources and changed support again.
The reader can reopen it through `peek`. An explicit feature or title fragment
always uses the ordinary scoped lookup.

A lead is a suggestion for the reader. Show a quote only when it addresses
both the proposed action and the thing the operator is asking about. Ask the
operator which feature or rule they mean when none fits. Preserve source
review flags and ask for confirmation before treating a lead as applicable.
Acceptance uses the predecessor/collaborator question with its feature name
withheld, plus separate billing and payroll questions in a fresh project chat.

Choose a notebook task ID and create it once. For each original use capture
with its title or indexed path in source. Preserve its receipt. For local
pasted text keep a stable source label and author on retries. Send supersedes
with the old entry ID when explicitly recording an edited or renamed version.
A project notebook can contain many independent originals.

On the feature task, put the decision inside `edits[].entry`. Use the
feature's latest revision for `expected_revision` in each write.

```json
{
  "op": "apply",
  "expected_revision": 6,
  "edits": [{"op": "add", "entry": {
    "id": "preserve-copy", "kind": "decision",
    "text": "Cleanup preserves the editor's separate amendments.",
    "author": "Project owner", "provenance": "Feature decision", "source_links": []
  }}]
}
```

To declare reliance from another feature, use the same nesting with
`kind: "requirement"` and set `entry.relies_on` to the complete
`decision_ref` returned by `decision_uses`. Once a supporting passage is
documented or confirmed, cite it on the feature. Take `origin_entry_id`
and `capture_revision` from the original capture receipt.

```json
{"op":"cite_source","expected_revision":7,"entry_id":"preserve-copy","origin_task_id":"notebook","origin_entry_id":"<capture entry>","capture_revision":3,"quote":"Preserve an independently edited copy.","author":"Project owner","wording":"Can we retire the parent?"}
```

The optional wording is an explicit clarification. The optional offset
disambiguates repeated text by its UTF-8 byte position. An existing
decision_uses declaration lets a second feature inherit the decision's
citations and quote its own reason. It can cite the meeting separately.
Read with workspace_id alone and the following command.

```json
{"op":"source_review","text":"Can we retire the parent?"}
```

When an operator returns after someone else changes a decision, open the
current feature with `render`. Trace the new rule to its original, and use
`peek` on the superseded entry for the previous words. Ask `source_review`
at workspace scope and follow its pages. A claim with
`declared_dependency.status = decision_changed` still relies on a retired
decision. Quote that claim and identify the old entry it references. A
replacement can have zero current dependents while an older rule still has
work awaiting review. The operator decides whether to revise that work.
A claim, or the decision under `declared_dependency.decision`, quotes at most
its first 512 bytes; a longer entry adds `original_bytes` and
`quote_complete: false`, and `peek` reads the rest.

When the operator starts with one current decision, `decision_uses`
shows its directly cited originals' status and one changed source when
available. Each confirmed dependent quotes its own requirement. If the
requirement directly cites a current original, show one `current_support`
with its attribution and exact range. Prefer a capture lineage the decision
does not already cite. `same_capture_lineage_as_decision` compares the
notebook and original capture lineage. Distinct lineages alone do not
establish independent authorship. `needs_source_review` flags a change in
the decision's direct citations or the returned requirement's direct
citations. Wording-only leads remain clarification questions. The complete
support comparison is available in `source_review`.

A `needs_review` claim in `source_review` or `change_brief` carries
`surviving_support`: `current`, the number of its direct and inherited
supports whose status is `current`, and `separate_capture_lineage`, true
when a current support cites an original whose capture lineage no changed
support of the claim shares. A missing or recreated original has no lineage,
and a retired decision passes on no inherited support. Like
`same_capture_lineage_as_decision`, the flag compares capture lineage only;
it does not establish independent authorship and never changes the claim's
status. A correction that contradicts the decision leaves the decision in
place and its claim `needs_review`: the operator decides. Other claims carry
no `surviving_support`.

Read every page using `next_after_id`. Each page scans up to 1 MiB of
serialized task records under the request deadline and returns up to four
matching or reviewable claims. Only another qualifying claim or unexamined
records beyond the byte budget cause a continuation. If a single task exceeds
the page scan budget, the operation names it and directs the reader to inspect
it. It never skips an oversized task or returns a cursor that repeats it. A change to the question,
task records or indexed sources requires a new first page. Each claim names
its feature and review status, the basis of a question match, any declared
dependency and the quoted sources for direct and inherited support. A needs_review
row without a question match belongs to the workspace queue. Current describes
the recorded source revision.

After an edit, compare the exact bytes of the originally cited passage with
the current supplied capture or the complete current indexed file at its path.
A unique occurrence returns `quote_match.status = unique` and a current
excerpt limited to those exact bytes. Its handle or capture byte range lets
the operator reopen it. `moved` compares the byte positions within the two
supplied captures, or within the same indexed file. A change of origin with no
comparable position leaves `moved` null. Zero occurrences give `absent` and
multiple occurrences, including overlaps, give `repeated`. In those two cases
the current excerpt has role `position_preview`. A unique match has role
`exact_quote`. Missing or inaccessible evidence
cannot establish absence. Each independently cited source retains its own
status. Every changed source still needs review because intervening edits
can change the meaning of a verbatim passage.

Each claim can cite four distinct source lineages directly and inherit the
cited decision's direct sources. A new confirmation on the same lineage
replaces that claim's active citation. Withdraw it with withdraw_citation,
expected_revision, citation_revision and author. Inspect shows the full
attributed history, with up to 128 citation events per feature. Ordinary
task export and forget retain their existing ownership boundaries.

For a new change proposal, propose_change can also find a decision through
a previously confirmed question or answer. It rechecks up to four matching
examples when ordinary discovery leaves an open candidate slot. It returns
the prior question and answer with attribution and asks whether the decision
applies to the new proposal. Dismissed examples and changed supporting
evidence cannot establish that interpretation.

## Delivering the condition that governs an action

A saved decision, requirement or constraint can match the user's question in
one sentence and establish the required approval in the next. For
`find_decisions`, preserve the existing candidate selection and matched words:
the matched passage, not the delivered quote, decides admission and rank, also
for a declared reason. Deliver the complete original for a current decision,
requirement or constraint of at most 512 UTF-8 bytes, including its source and
revision; the same applies to a requirement under `via_requirement`. For longer
entries, identify a partial quotation with `original_bytes` and
`quote_complete: false`, keep its exact byte range and give the reader the
coordinates to `peek` the original within the usual budget. Preserve existing source-review flags and the matched spans used to
confirm connections. An unrelated quote can never authorize an action.

The client chooses its answer model. A core installation can return the same
stored evidence with ordinary retrieval alone. On a shared owner that enables
local decision embeddings, a client can set `core_only:true` on its own
lookup. Omitting that preference retains the owner's
configured behavior. The lookup must preserve the user's records on an
unavailable profile or reader. The
[delivery plan and acceptance cases](../../../docs/context-ecosystem-plan.md#from-a-saved-decision-to-the-next-correct-action)
identify the current baseline, client boundaries and real handoff.

## Design references and compatibility

WikiTrace's turn_main recovers original words from a derived view. Foundry
keeps the referenced capture in its existing task record and supports exact
byte reads. [Renderer](https://github.com/yukyeongleee/wikitrace/blob/dc06570f2fc69e20d36fede62128a806e35edfcd/src/wikitrace/memory/rawturns.py#L115) and [traversal test](https://github.com/yukyeongleee/wikitrace/blob/dc06570f2fc69e20d36fede62128a806e35edfcd/tests/unit/test_traverse_generic.py).

Graphiti's resolve_edge_contradictions retains temporal evidence. Foundry
uses a human-confirmed source range, explicit supersession and transactional
revalidation on read. [Resolver](https://github.com/getzep/graphiti/blob/231ebdcf6409c7e9bcf57bea328108cd64297777/graphiti_core/utils/maintenance/edge_operations.py#L795) and [associated tests](https://github.com/getzep/graphiti/blob/231ebdcf6409c7e9bcf57bea328108cd64297777/tests/utils/maintenance/test_edge_operations.py).

Hindsight's reciprocal_rank_fusion and candidate caps motivated keeping a
bounded second source of wording leads. Foundry considers prior human answers
locally and verifies the original decision identity. [Fusion](https://github.com/vectorize-io/hindsight/blob/550ef5e304623be2a456913acbac1b1a834fb2c3/hindsight-api-slim/hindsight_api/engine/search/fusion.py#L29) and [cap tests](https://github.com/vectorize-io/hindsight/blob/550ef5e304623be2a456913acbac1b1a834fb2c3/hindsight-api-slim/tests/test_fusion_cap.py).

Older stores open without a migration. Use an updated reader after writing
new capture stamps or citation history. An older binary rejects unfamiliar
task fields. Historical readback and the existing task export remain available
in the updated reader.


Deterministic decision lookup also matches an active citation's explicitly
confirmed wording by trimmed, case-insensitive equality. The candidate quotes
the saved decision and identifies the confirming author, original entry and
revision. This works with core-only lookup and an operator-selected feature
title. Review revised support and ask on ambiguous features. Wording does not
declare a feature dependency. With no saved wording the normal lexical and
optional semantic rules apply.
