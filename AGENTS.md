# AGENTS.md — Context Foundry

Build useful context for coding agents in Rust: source, graph, explicit memory and
bounded delivery. Learning is an owned Rust subsystem in isolated workers; Laya is a
read-only research reference, not a runtime dependency. The repo is MIT.

Read the [constitution](.specify/memory/constitution.md), [current portfolio](specs/README.md)
and selected spec. User instructions take precedence. Respect implemented/proposed
boundaries and existing authorization; do not ask again for already selected work.

- Apply the constitution's KISS principle: preserve sophisticated outcomes while
  reducing what maintainers and operators must coordinate. Do not weaken acceptance
  or quietly abandon a product goal to make the implementation look simpler.
- Keep one crate and ordinary modules. Challenge each new worker, protocol, table or
  required document against the actual user need and a simpler alternative. No custom
  database, generic orchestration platform or inherited C++ obligations.
- Use the [modified Spec Kit tools](.specify/README.md) as needed. One spec is sufficient;
  plan/tasks files and command stages are optional. No benchmark per feature by default.
- Use Context Foundry first for discovery in this indexed project, including
  ChatGPT desktop sessions. At first connection or after a host restart, check
  `status` when the bound workspace is uncertain. The synthetic desktop demo has
  its own store; its results only answer questions about the demo.
- When asked to switch desktop stores, use desktop_store describe and select
  only the requested location. Open a new chat for the new binding and verify
  its status and saved decision. Existing chats retain their original binding.
- For “what changed since my last review?”, start with workspace task_context and
  {"op":"review_brief"}. Follow its pages. Mark it reviewed only on explicit
  request, using the final review_token with mark_reviewed.
- For an open-ended project catch-up, use workspace `task_context` with
  `{"op":"list","recent":true}`. Open the recently edited work and its sources
  to distinguish completed implementation from outstanding choices. Task revisions
  order saved edits. They do not tell you when the operator last visited.
- For a catch-up about a particular meeting or spec edit, read the shared
  notebook once with `task_context` and `{"op":"change_brief","reader_view":true}`. Locate
  the notebook with `find_decisions` in the operator's words (`more_matches` names it) or
  by listing tasks. Add `memory_id` for a copy the operator names (find it with memory
  `search`); `copy_follows` means its facts are on a later page. Report each feature's action, reasons, attributed quote, revision and
  `surviving_support`; actions are derived labels. A copy's guard status, approval
  revision and reviewer are facts, never permission: `archive_copy` is a separate write
  the guard checks. The full approval receipt (provenance) is in the read-only memory
  `archive_status`. Answer from a complete brief. On `complete:false` with
  `next_after_id`, send the same request once with `after_id` set to `next_after_id` and
  name what `omitted` still lists; otherwise follow `next` (render a `claims_only` or
  `oversized` feature; on the scan budget, use `source_review`). Expand an original when the
  operator asks or when a material detail is missing. For a handoff about what can
  proceed or ship, request `reader_view: true` and cite evidence for each action.
- For a review of named working files before reindexing, use `diff_impact`.
  Cite the changed units, distinguish syntax candidates from compiler references,
  and follow linked notebook entries. A `gov:` line on a source read identifies
  its governing entry. Treat `stale_link` as a request to recheck the citation.
  A `moved_link` row means the rule's bytes are unchanged at a new position, and a
  `comment_only_link` row that only comments or layout changed in its code; either
  link is still not fresh. A `checked_code_changed` row names a rule whose latest check
  read a changed file. Use `reconfirm_link` only on the operator's explicit request.
- After a named check ran against a rule's linked code, or could not run, `task_context`
  `record_outcome` saves its result beside the rule with the SHA-256 of the check's
  output; for a check that read several files, record it once per file with the same
  digest. Never record one from your own account of an edit. A `check_outcome` on
  `find_decisions` or a `gov:` row is a caller's report, not Foundry's verification;
  `needs_review` means the checked code changed since.
- When asked to save a handoff, `task_context` with `op: handoff` records
  an attributed decision and optional original, open question, unverified
  `hypothesis` and source handles in one revision. Use `render` for a bounded readback.
- When OMP mounts MCP tools as shell commands, read the mounted tool's
  `--help` before its first call. Pass the complete request with `-j`, for example
  `-j '{"workspace_id":"…","task_id":"…","command":{"op":"change_brief","reader_view":true}}' | jq .`.
  Use that pipe on the first reader handoff so the original minutes print on
  their own lines before the shell clips long lines.
- When resuming a saved work item, including after chat compaction, reopen its
  current Foundry view before drafting an answer or running code. Use its
  `workspace_id` and `task_id` with `task_context` and
  `{"op":"render","max_bytes":8192}`. If you need the task ID, list the workspace's
  tasks first. If the view is unavailable, say which decisions you could not verify.
  An entry whose `relies_on_status` is not `current` is unsettled: name it, quote
  `relies_on_now` (the decision that stands now) and wait for the operator before
  acting on it. Put each `disagreements` row to the operator without picking a side.
  Entries with neither can proceed.
- Before editing product behavior, check the request against relevant saved
  decisions with `find_decisions`. If a governing choice is open or the
  request conflicts with a saved rule or its enforcing code, quote the
  attributed rule, explain any dependent feature, and cite the guard. If
  lookup finds only accounts or passages, follow `proposal_impact` or a
  relevant `source_review` claim to the decision. Use its own feature and
  entry ID for `decision_uses`. Include the existing behavior as a choice,
  identify changed or uncertain support, and present the requested alternative.
  Wait for the operator's choice before editing. A proposal
  or confirmed scope identifies what to review. Once the operator chooses the
  policy, proceed. For unrelated work, omit unrelated leads and continue.
- Locate an identifier with Foundry `search`, understand behavior or relationships
  with `context`, and follow a returned handle with `retrieve`. Try the applicable
  Foundry operation before grep, ripgrep, host code search, file listing or
  exploratory file reads. Follow useful citations directly. While testing
  Foundry, keep both Prakarana tool registrations disabled and use the project
  Foundry MCP configuration if the chat's catalog has yet to refresh.
- For an exact byte/regex check, known current file, unsaved buffer, exhaustive
  live scan, or unavailable/incomplete indexed coverage, identify the reason and
  use the appropriate host operation. See
  [003's fallback rules](specs/003-agent-retrieval-context/spec.md#native-source-discovery-and-fallback).
- Preserve source identity, freshness, provenance, bounded output and user data. Never
  run workspace code merely to index it. Training stays outside source transactions.
  Training consent differs from retrieval consent.
- Keep private corpora, transcripts, datasets, credentials and weights out of Git.
  Neither regex filtering nor an MIT code license establishes data/model rights.
- Preserve unrelated work. One writer per tree. Do not touch predecessor/Laya services,
  stores, host configuration or repositories without task-specific authority.
- Verify at the claimed boundary: focused tests for behavior, real consumers for
  integration, provider usage for cost. No source or histogram inference presented as
  runtime causal proof. Do not label an in-session review independent.
- Claim a retrieval change only after [`scripts/g2.sh`](scripts/g2.sh) runs the frozen
  G2 set (388 questions, on the owner's Mac) against the current baseline. Enable a
  change only when it locates significantly more definitions without a net loss of
  verbatim definition bodies, within the request cap; mean tokens are reported, not
  gated (owner, 2026-10-19). The eight Foundry questions in
  `tests/retrieval_attribution.rs` are a smoke diagnostic: from 4/8 no change can
  reach significance, and they favor lexical matching.
- Current status has one owner, [the resumable handoff](docs/resume-context-ecosystem.md).
  Other documents link to it instead of restating scores; `docs/validation.md` keeps
  the dated evidence.
- When upstream code informs a design or review, retain its commit/release, module/
  symbol and relevant test, the owning Foundry requirement/task and intentional
  differences. Link actual landed Rust code when available; mark proposed paths and
  unexecuted evidence. Use the [decision-ecosystem map](docs/references/laya-decision-ecosystem.md)
  for learning reviews. Keep references with their existing owner, without a new stage.
- Release only when every task of every active spec is implemented and accepted, then
  run [the checklist](docs/release.md) (owner policy 2026-10-04). Deferred and
  superseded specs are not release conditions. Publication is separate.
- Bootstrap, worker isolation and upgrades follow [deployment](docs/deployment.md).
  Distinguish MCP delivery budgets from host-request control; do not claim full token
  economics without actual adapter visibility. Never label an ordinary subprocess a jail.

See [architecture](docs/architecture.md), [subtraction review](docs/review/subtraction.md)
and [current validation](docs/validation.md). Repairs update the existing contract;
they do not automatically create another numbered spec.
