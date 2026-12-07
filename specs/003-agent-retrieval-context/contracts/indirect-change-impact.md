# Indirect change impact

An operator can paste a change request in their own words and ask what else
would be affected. They need to see the current rule, the other feature that
uses it, the reason that feature depends on it, and where to check the code.
The request itself remains a proposal until the operator makes a policy decision.

The task-enabled project and MCP instructions apply this distinction to an
ordinary request to change product behavior. Before a code or spec edit, the
client surfaces an open or conflicting choice with the saved rule, attributed
dependencies and enforcing code. It asks which policy to implement and waits
for the answer. The client proceeds on an explicit choice and omits unrelated
decisions when there is no applicable conflict. If meeting accounts occupy
both passage slots, proposal impact can still offer a directly matching saved
decision and its declared dependents. The two-candidate response cap and
explicit scope confirmation still apply.

## Product contract

1. Accept the original words and their attribution at workspace scope. The
   caller supplies no feature or decision ID. Preserve the original and return
   a durable receipt. Repeating the same input and attribution recovers it.
2. Use the existing bounded workspace passage search to locate leads. A
   matching meeting note can lead through its current accepted passage review
   to a decision in that feature. Show the quoted lead, reviewed passage,
   reviewer and candidate rule. If the rule is adjacent in the same indexed
   capture, say so explicitly. Shared words and adjacent sentences can suggest
   applicability. Only the operator can confirm that interpretation.
3. Read the decision's existing dependency declarations and exact adopted
   sources. Name a second feature and quote its own reason with attribution.
   Distinguish this documented dependency from the proposed change's possible
   applicability. Provide a revision-bound context call for locating the
   implementation. A client retrieves the code before describing its behavior.
4. Ask one focused question when the proposal's scope is unclear. An explicit
   answer identifies the relevant decision. A dismissal closes the question.
   Persist the operator's words and identity. Neither action approves a change
   to the rule. A fresh session can reopen the receipt and recover the outcome.
5. Recheck the supporting entries, review and source identities during reads.
   If support expires, keep the original and answer, withdraw the supported
   interpretation and surface the gap. Do not silently transfer an answer to
   a different decision. Report bounded search and pagination limits.

## Implementation sequence

1. Extend the experimental task-context interface with a workspace operation
   to save a proposal and receipt-based operations to revisit and clarify it.
   Use the existing transactional task
   store, size bounds and revision checks. Store operator input separately from
   decisions and feature requirements. Reuse existing source and decision IDs.
2. Follow the current accepted review from a matched note. Match a decision
   against the exact indexed bytes inside the reviewed capture. For adjacency,
   allow only a short whitespace gap. Deduplicate candidate decisions; expose
   alternatives and incomplete discovery. Reuse the shared-decision reader
   for feature impact and scoped context for implementation discovery.
3. Exercise the public request parser and durable store. Check an exact retry,
   ambiguous or missing support, a dismissed or replaced review, a recorded
   choice and a fresh read. Check that the proposal never becomes policy.
4. Replay the saved correction and cleanup features over local MCP. Start with
   the ordinary-language request, quote the second feature's evidence and
   retrieve the current Rust guard. Exercise a recorded answer and dismissal
   in isolated copies, then reconnect. Record what was actually demonstrated.
5. Run the existing repository gates on the code commit. Install the qualified
   desktop executable, replay over a fresh local connection, update the handoff
   and dated evidence and verify the experimental branch by remote readback.

## Acceptance and scope

Completion requires a durable original, a traceable conditional answer about
both saved features, retrieved implementation bytes, one actionable question
and cross-session disposition with stale evidence withdrawn. The negative
control is similar wording without a supported relationship. Missing or
ambiguous evidence must leave the operator in control. Existing task stores
remain readable and ordinary retrieval keeps its existing behavior.

This slice applies the roundup's priorities of useful memory, source-backed
relationships, clarification and continuity. It runs locally with the existing
experimental switch. Broader semantic discovery and automatic capture across
applications remain separate product work.

## Operator interface

With experimental task context enabled, use the workspace ID from status.
Send the following command in `task_context`, without a task ID.

```json
{"op":"propose_change","text":"Someone rewrote the team's shared guidance. Can I clean up the original without losing their work?","source":"Planning chat","author":"Operator"}
```

The receipt gives the proposal's task ID and revision. It includes the original
words, current candidates, the scope question and a separate policy status.
For each candidate, follow its decision and dependent citations. Pass
`impact.implementation_context` to `context`, then pass the returned code
handle to `retrieve`. For subsequent pages of dependents, use `decision_uses`
with the candidate's originating feature, revision, decision ID and cursor.

To reopen, use the proposal's task ID and `{"op":"proposal_impact"}`. To
answer, use `clarify_proposal` on that same task with `expected_revision`,
`author`, the operator's verbatim answer in `text` and `disposition`. An
acceptance includes the chosen candidate's `scope_token`; dismissal omits it.
The response acknowledges the write. Reopening returns the current impact.
On a revision conflict, reopen before retrying. After an interrupted
acknowledgement the same answer may be sent again unchanged: when it equals the
proposal's latest saved answer the reply is `outcome: existing` and nothing is
recorded. Any other answer at an old revision is a conflict.
Prior answers travel with the ordinary task export. Explicit task forget
removes the proposal and its answers together.

Each distinct original, source and author uses one of 128 live proposal slots.
The workspace also has 128 notebook slots. Dismissing a proposal preserves it
in its slot for history. Forgetting a record frees a slot of its own kind. A proposal accepts 4,096 UTF-8
bytes, stores up to 128 attributed responses and shares the existing task size
limit. Initial discovery examines the two leading passages and returns up to
two distinct candidate decisions. Each dependency page returns up to eight dependent features and wording
leads combined. It skips proposals and scans up to 1 MiB of serialized task
records under the request deadline. A confirmed scope is checked directly by its original
identities even when new text outranks it.

## From a source read to a reviewed change

With experimental task context enabled, an ordinary code read should quote the
selected decision, constraint or requirement whose explicit source link overlaps
the delivered bytes. Include the notebook, entry, revision, author and citation.
An unrelated source read stays quiet. A changed digest makes the old citation a
review item. Linked bytes found intact exactly once are followed to their current
position as `moved_link` under the
[link rules](shared-source-review.md#a-code-link-after-an-indexed-edit).
Superseded or deselected entries cannot govern a read. References
keep their own workspace identity. The client can request `no_governance: true`.
Budget and charge the actual text sent, including each annotation.

The paired change review takes a bounded set of changed paths and ranges and
names evidenced callers, test candidates and linked rules under one output
allowance. Report missing coverage explicitly. One MCP owner can serve both
code and decision queries through one resident embedding worker when the
operator explicitly selects the same profile for both purposes.

Use `foundry --store DIR diff-impact --path src/file.rs` or MCP
`diff_impact({"paths":["src/file.rs"]})` before refreshing the index. The
baseline is the admitted source snapshot and the comparison reads named
working files. A staged Git index and files changed after a watcher has
already refreshed the baseline need a different comparison. The response
identifies indexed and working units, compiler coverage, syntax call/test
candidates, and linked notebook entries to review. A syntax unit such as a
Rust `impl` may lack an exact compiler definition. Its indexed row reports
`compiler_coverage: "no_compiler_definition"` and the comparison continues
with the methods and other affected units. A missing source has its
own status. Multi-line insertions and deletions can yield a conservative
range. Each report accepts one to eight paths and up to 1 MiB of source per
file. Bounded evidence windows set `partial`. Whenever `partial` is true,
`partial_reasons` counts how often each bound fired, by fixed code:
`not_indexed`, `file_budget`, `unit_limit` (16 touched units in a file or 32
changed names), `references_more`, `caller_limit`, `candidate_limit`,
`candidate_source_unavailable` (a candidate file missing, over budget or
changed), `candidate_hits_limit`, `governance_scan_limit` and
`governance_row_limit`. The key is absent when nothing was cut. Insufficient
output budget returns a retry threshold. Use `boundary_config` for published boundary facts.

The notebook command `handoff` takes a title, author, source, decision and
expected revision. Zero creates a notebook. A current revision updates it.
An optional question, original and source handles join the same transaction.
A stale handle or invalid entry rolls back the whole change. Open the task
once with `render` to recover its attributed contents. An optional `role`
applies to every entry the handoff saves and `answers` to its decision. An
identical handoff whose decision, question and original are all already saved
writes nothing and returns `outcome: existing` with the same entry IDs,
whatever its expected revision; any difference is a conflict.

The same delivery covers authenticated shared-owner CLI reads, explicit
worktree association and moving an existing checkout, a diagnostic read,
managed JSON client configuration, and an atomic attributed notebook handoff.
Acceptance uses disposable stores and client configurations. The stable
release and funded pilot decisions remain separate.
