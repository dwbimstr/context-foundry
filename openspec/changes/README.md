# Proposed changes, ranked

Ten OpenSpec change proposals are waiting here. This page ranks them for the owner's
goal: the best code-context and memory tool for a person in ChatGPT, Claude Code or a
command line, which also works for cloud agent factories. Ranking weighs value shown on
a real chain, spend (all ten need none), size, risk to existing guards and owner
decisions. When values are close, the change the others depend on comes first.

In-session self-review at `4128b78`; nothing was built or run. Sizes are the proposals' estimates.

## Ranked table

| # | Change | What a user sees | Size | Owner decision | First check |
|---|---|---|---|---|---|
| 1 | [name-what-was-left-out](name-what-was-left-out/proposal.md) | Bounded reads say what they cut: short requirements arrive whole, a third match is named, `render`, `gov:` and `diff_impact` say which bound fired | Small-medium, about 120-200 lines | None | Extend `ordinary_discovery_delivers_short_conditions_and_marks_long_excerpts`: a two-sentence constraint is quoted whole |
| 2 | [measure-at-the-host](measure-at-the-host/proposal.md) | Whole-chat tokens and operator turns for the two real desktop chats; a Claude Code usage import; whether a saved rule reached the agent after compaction | Medium, about 450 lines; step 1 is no code | None (one judgment call on unreadable sub-agent files) | Task 1.1: run the existing Codex import on the 11-read desktop chat record |
| 3 | [status-states-capabilities](status-states-capabilities/proposal.md) | `status` says what the owner offers and why memory is off; `doctor` says which layer failed, with a fix; a test catches unrouted operations | Small, about 150-250 lines | Route or keep schema-only seven operations; may `doctor` read a named host file | `status_capabilities_agree_with_the_tool_list` |
| 4 | [what-survives-a-correction](what-survives-a-correction/proposal.md) | After a correction, one paged `change_brief` gives each feature an action, its reasons and the supports that still stand, plus the archive guard's facts for a named copy; the render and save parts moved to [render-dependency-status](render-dependency-status/proposal.md), scheduled after this change's receipt | Medium | Seven gates, listed in its [tasks](what-survives-a-correction/tasks.md#owner-gates) | `editorial_brief_reports_three_features_and_keeps_billing_out` (passes today), then `change_brief_refers_to_an_earlier_claim_instead_of_requoting_it` |
| 5 | [capture-exchange-identity](capture-exchange-identity/proposal.md) | Captures keep turn, speaker role and what they answer; questions close as answered, declined or abandoned; a lost reply can be retried safely | Small-medium, about 200-350 lines | None for the slice; accept the one-way store format | `exchange_turns_keep_identical_replies_apart_and_retries_single` |
| 6 | [guard-durable-memory-content](guard-durable-memory-content/proposal.md) | A pasted credential is refused at save, hidden characters are flagged, and an owner can serve memory read-only | Medium, one new module of about 200 lines plus hooks | None. The owner confirmed the four defaults on 2026-12-05. Merged to `main` on 2026-12-06 ([receipt](../../docs/validation.md#memory-and-notebook-writes-refuse-credentials--2026-12-06)); not installed on the everyday owner | `credential_shaped_values_are_refused_and_use_no_revision` |
| 7 | [redeliver-after-compaction](redeliver-after-compaction/proposal.md) | After a Claude Code compaction or resume, the pinned task's view comes back before the next turn; folded rows say what their summary dropped | Medium, about 300-450 lines | Three: which task, whether Foundry prints hook settings, `hypothesis` in handoff | Extend the fold lifecycle test with `original_bytes` and `summary_author` |
| 8 | [comment-only-link-changes](comment-only-link-changes/proposal.md) | A comment or whitespace edit inside linked Rust code reads `comment_only` with the new handle, and one `reconfirm_link` renews it | Medium, mostly `src/task_context.rs` | Option A (built) or B; languages after Rust | `comment_only_links_follow_unchanged_code` |
| 9 | [portable-decision-card](portable-decision-card/proposal.md) | One rule and its code bytes as a small self-checking file a worker can verify against Git; `recheck_card` says what moved | Small, about 200-300 lines | Command line only, or also MCP and shared route | Unit test `a_fixed_card_has_a_pinned_digest` |
| 10 | [record-decision-outcomes](record-decision-outcomes/proposal.md) | A rule shows whether someone checked its code and the result: passed, failed, inconclusive or needs review | Small, about 250-350 lines | Yes, before building: select the slice, one-way format, annotate only, who may record | `recorded_outcomes_annotate_rules_and_go_stale_with_the_checked_code` |

An eleventh change, [render-dependency-status](render-dependency-status/proposal.md), was split from row 4 on 2026-12-04. It is not ranked; it starts after row 4's receipt (its gate R1).

Why this order:
- 1 to 3 need no store format change and no owner choice that blocks building. They
  touch every host's read path or the measurement every later claim needs.
- 4 changes no stored data. 5 is valuable to factories but is one-way for the store and
  changes one documented refusal.
- 6 to 10 each wait on an owner choice or a one-way store step. 7 is high value for
  Claude Code users but should follow 2, which can show whether rules survive compaction.
  9 and 10 have the least shown value so far; 10 needs the owner to pick the slice first.

## Owner decisions, 2026-12-04

The owner answered the two blockers below: "raise the cap, batch the store upgrades".

- **Catalog cap raised.** The `task_context` entry may now serialize to fewer than
  20,000 bytes (was 15,000; the new figure was chosen in session). Conflict 1 no longer
  blocks schema growth.
- **One-way store steps are batched.** capture-exchange-identity,
  record-decision-outcomes, redeliver-after-compaction and comment-only-link-changes
  land on one branch and reach the everyday owner in one backup and one install
  (conflict 7).
  The branch is `experimental/store-format-batch`. capture-exchange-identity is built
  on it ([receipt](../../docs/validation.md#captured-turns-keep-their-identity-speaker-and-answer--2026-12-05));
  the other three are not started and nothing is installed.

## Conflicts and dependencies found

1. **The `task_context` catalog cap blocks five changes.** `tests/task_context.rs`
   asserts the whole served tool, description plus schema, is under 15,000 bytes. The
   compact schema is 11,194 bytes (measured offline here), and
   [status-states-capabilities design](status-states-capabilities/design.md) puts the
   entry at about 14,990. Schema growth in
   [capture-exchange-identity tasks](capture-exchange-identity/tasks.md) 1.4,
   [record-decision-outcomes tasks](record-decision-outcomes/tasks.md) 1.5,
   [redeliver-after-compaction tasks](redeliver-after-compaction/tasks.md) 1.3 and 2.2, and
   `recheck_card` on MCP in [portable-decision-card](portable-decision-card/proposal.md)
   each expects that assertion to keep passing. None plans the bytes. The owner needs to
   choose between raising the cap and trimming text before the first of these lands.
2. **Routing test versus new operations.** status-states-capabilities adds a test that
   fails for any `op` the description does not name, unless it is on the unrouted list.
   `record_outcome` and `recheck_card` would each need description bytes (see 1) or an
   unrouted entry. If status-states lands first, each later change must add one; if it
   lands last, its list of seven is out of date.
3. **Two ways to report memory state in `status`.**
   [guard-durable-memory-content mcp-server delta](guard-durable-memory-content/specs/mcp-server/spec.md)
   adds a top-level `memory_access: "read_only"`.
   [status-states-capabilities mcp-server delta](status-states-capabilities/specs/mcp-server/spec.md)
   adds `capabilities.memory` with only `on` or `off`, and a scenario saying no other
   `status` key changes. A read-only owner would report memory `on` in one place and
   `read_only` in the other. Also, a read-only owner's `task_context` description names no
   write operation, so the routing test fails for that launch unless the write operations
   leave the enum too. Settle one field before building the second change.
4. **Handoff is extended by four changes.**
   [capture-exchange-identity task-notebook delta](capture-exchange-identity/specs/task-notebook/spec.md)
   adds `role`, `answers` and an identical retry that compares the decision, question and
   original. [redeliver-after-compaction task-notebook delta](redeliver-after-compaction/specs/task-notebook/spec.md)
   rewrites the handoff field list with `hypothesis` but without `role` or `answers`, and
   the retry rule does not mention a hypothesis.
   [render-dependency-status task-notebook delta](render-dependency-status/specs/task-notebook/spec.md)
   adds `possible_conflicts` to the handoff reply without saying what an `existing` retry
   returns (it could name its own saved decision as a lead). guard-durable-memory-content
   adds `content_flags` and a refusal. Whichever lands second must amend the others' text
   and the spec 008 handoff paragraph. The guard and capture-exchange-identity now agree
   (conflict 5); `hypothesis` and `possible_conflicts` are still open here.
5. **Retry versus refusal on old captures.** capture-exchange-identity keeps "an exact
   retry returns `existing`". guard-durable-memory-content refuses a replay of a pre-guard
   capture that holds a credential. The guard's check runs first, so the guard's scenario
   wins. Settled on the batch branch on 2026-12-06: the
   [capture-exchange-identity task-notebook delta](capture-exchange-identity/specs/task-notebook/spec.md)
   now says a retried write is content-checked before it is answered, with a test for a
   retried turn. A retry of a write saved before the check existed is refused by the same
   order of steps; it has no test of its own.
6. **A new link word other changes do not know.** comment-only-link-changes modifies
   "Repeated, changed and unanchored bytes are named and never guessed" and adds
   `comment_only`. [portable-decision-card decision-recall delta](portable-decision-card/specs/decision-recall/spec.md)
   lists the link states a worker and `recheck_card` can reach, and
   [record-decision-outcomes rule-code-links delta](record-decision-outcomes/specs/rule-code-links/spec.md)
   lists the `bytes` details an outcome can show. Neither includes `comment_only`.
7. **Four one-way store steps.** capture-exchange-identity (entry fields),
   record-decision-outcomes (outcome list), redeliver-after-compaction (fold author) and
   comment-only-link-changes (code digest on the anchor) each make notebooks unreadable by
   an older binary. Batch them behind one store copy and one install on the everyday owner.
8. **Several changes grow the same bounded replies.** `render` grows in
   name-what-was-left-out (marker), render-dependency-status (status and disagreements),
   redeliver-after-compaction (three fields per folded row), capture-exchange-identity
   (role and question state) and comment-only-link-changes. The hook in
   redeliver-after-compaction reads `render` at 8,192 bytes, so each of these makes its
   "unverified" fallback more likely. `gov:` rows grow in record-decision-outcomes and
   comment-only-link-changes, which name-what-was-left-out's `token_limit` reason would
   expose. Measure bytes once after these land, not per change.
9. **Shared route allowlist.** portable-decision-card (adds `recheck_card`),
   redeliver-after-compaction (adds `session-hook`) and status-states-capabilities
   (refuses `--host-config`) all edit `shared_read` in `src/cli.rs` under different
   client-setup requirements. They are compatible; expect a merge edit.
10. **Dependencies.** redeliver-after-compaction's "not yet observed" note needs a replay;
    measure-at-the-host's `--rules` presence verdict is the cheap way to show it.
    record-decision-outcomes and measure-at-the-host both separate "delivered" from
    "checked" (notebook record versus economics manifest) and use the same digest rule;
    they overlap in purpose, not in code. No two changes modify the same baseline
    requirement.

## Recommended first change

**name-what-was-left-out.** It is the only change that needs no owner decision, no store
format step and no schema bytes, so it can land before the catalog-cap choice and roll
back by installing the previous binary. Every host benefits at once: ChatGPT desktop,
Claude Code, the command line and a factory worker all read `find_decisions`, `render`,
`gov:` lines and `diff_impact`, and today those cut rules or skip evidence without saying
so. It is also upstream of the others. What-survives, redeliver, capture-exchange and
comment-only all grow `render`, and record-outcomes and comment-only grow `gov:` rows;
with this change in place, any budget those additions exceed is named instead of silent.
Its main risk, that delivering a requirement whole changes which candidates are chosen,
is checked by task 1.2 before anything else proceeds. Run measure-at-the-host's step 1
alongside it, since that step is no code, and ask the owner about the catalog cap
(conflict 1) before starting any change that adds schema.
