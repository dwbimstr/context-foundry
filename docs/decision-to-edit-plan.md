# Can I make this change here, and what would prove it still works?

Product completion proposal · 17 December 2026 · Based on main 603f28d and the local install record 0d9a762. No implementation or release authority. [Current status](resume-context-ecosystem.md) · [Dated evidence](validation.md) · [Open owner choices](../openspec/changes/README.md)

## The job

A person gives a goal once. Later, while they work in a large, changing project, the tool should answer four questions in their own language.

1. What did we actually agree to, why, and what exception still applies?
2. Which requirements, functions and callers depend on it **in the checkout I am using**?
3. What changed since that agreement, and which work can continue without my input?
4. What evidence shows the latest edit respected the decision? Where am I still guessing?

The first customer is one operator working inside a single ChatGPT project, Claude Code or a terminal. A factory can consume the same evidence under a pack's narrower permissions. Changing clients is optional. A person should be able to get value without setting up a second client, a factory, an external judge, a model server or a second canonical notebook.

**Proposed next goal.** Take one corrected decision from an authorized exchange through an edit in an explicitly associated worktree. Give the editor current local evidence before it commits to an approach. Preserve an unrelated change. Have an independent executable check distinguish the right behavior from an attractive wrong one. After interruption, show what is current, what passed and what still needs the operator, without requiring them to restate the rule. Prove it on a second kind of change before extending to factories.

## Why this goal now

* The [edit-hook install](validation.md#everyday-install-of-the-edit-hook--2026-12-17) covers four freshly linked files. The hook advises. Claude's model can receive the text with the result of its first edit. The [formatter run](validation.md#the-edit-hook-on-the-million-file-task--2026-12-16) passed 7/7, yet the agent first saw the changed caller line in a later diff. Naming a caller, opening it and following its behavior are three different events.
* In a local comparison on December 17, the installed hook returned 1,360 bytes for a simulated Write to the admitted lifecycle file. It correctly stayed silent for an unbound worktree with identical file bytes and for Cargo.toml. Of the four partial syntax candidates, **three had different enclosing file digests in the second tree**. All four old spans occurred exactly once there. One span moved. No behavioral regression follows from those hash differences alone. A path substitution could deliver misleading handles even when the edited file itself matches.
* A live project lookup found the Cleanup decision requiring fresh approval after an edit. In disposable stores the installed binary retained the revision 1 receipt, refused archive at revision 2, then archived revision 2 after renewed approval. A reader consulting only receipt presence got the wrong answer. That is a testable client failure even with an accurate store.
* [Whole-task evidence](validation.md#whole-task-inputs-for-the-editorial-closeout--2026-12-08) attributes 190,471 of the original 196,424 extra inputs to cache reads. Larger default replies can increase repeated work. Neither the 0.99 small catalog nor the 1.05 one-call cost ratio establishes a saving. [Certified answers](validation.md#certified-answers-on-find--2026-12-12) went from five follow-up searches to six. [Executable rules](validation.md#rules-that-check-themselves--2026-12-12) covered only eight of 18 rules. Respect both stop decisions.
* The million-file experiment used a scoped subset. The earlier local branch f5bd16c records 3,364 admitted working sources in a 1,136,313-file tree and a separate incomplete cold index at 405,630. Claim scoped work only. Inspect the branch's watcher and lookup commits against current main before porting anything. Neither branch ancestry nor an old run proves the installed binary contains a fix.

The six December inputs have different jobs. The ecosystem survey suggests ownership boundaries. The endpoint study supplies the stop rule. The novelty study and its three-ideas companion propose alternatives. The call-cost Markdown and HTML present one measurement series. Count it once. Later owner decisions and dated runs supersede their snapshots. The priced map is an unapproved experiment. Leave it parked, along with the removed find surface, automatic learning, gateway proof and any blanket code removal.

## One owner per fact

| Question | Owner and present entry point | Limit |
|---|---|---|
| Who said what? | [008](../specs/008-scoped-durable-memory/spec.md) and the project's existing notebook, original turns, decision history, explicit links and approvals | The installed owner reports explicit submission only. Missing speaker, ambiguous reply or mere similarity confers no authority. Keep client-private material out. |
| Which evidence applies? | [003](../specs/003-agent-retrieval-context/spec.md) delivers bounded views. [Governance](../src/task_context/governance.rs), [linked code](../src/task_context/linked_code.rs) and [working changes](../src/diff_impact.rs) supply distinct evidence | Syntax is a candidate. Compiler evidence keeps its own basis. An index snapshot establishes what was indexed. A partial scan cannot establish absence. |
| What may change? | The client, operator or factory owns permissions, dry run, apply, undo and suspension. Foundry's own archive guard enforces its own data rules. | No new write authority from a quote, successful test, proposed link or model. Old approvals are history. |
| Did the behavior hold? | Project checks define observable behavior. Oughtline may organize them externally. [Recorded outcomes](../src/task_context.rs) attribute a named run and digest to its reporter. | A reported pass is historical evidence for specific bytes. It never promotes a decision or silently refreshes a link. |
| Who runs the work? | Local clients choose their own model. Warp Drive and SwarmGT own their job lifecycles. Warp OSS can display evidence. | No topology or cutover decision. Prakarana remains a separate research reference. No learning or remote call is required. |

Keep a logical graph using existing identities and typed links. Original exchange → decision revision → dependent requirement → source span → definition → caller → observed outcome. Preserve link direction, author, reason, scope and evidence kind. A contradicted edge loses support. An independently supported requirement can still stand. Start from a selected goal or changed unit and follow bounded links. Avoid a global graph rebuild, full transcript ingestion and a prompt containing every repository.

## Delivery order and exit conditions

### 1. Make the checkout boundary observable and trustworthy

**First assignment for the Foundry maintainer.** Reproduce the comparison above in a disposable Git repository with a primary, a linked checkout and an unrelated clone. Use [the shared owner tests](../tests/mcp.rs), [the linked-edit tests](../tests/task_context.rs) and [CLI silence tests](../tests/cli.rs). Pin a small real caller change. Run the existing path first and record the first unmet expectation. No production change if an existing operation is sufficient.

* Reuse [explicit worktree association](deployment.md#terminal-and-worktree-access-to-the-desktop-owner) and [the common-directory check](../src/shared_owner.rs). Today [the CLI](../src/cli.rs) allows only doctor, status and notebook reads through this option. The edit hook is a separate path. Never automatically admit a checkout, remap by basename, borrow the primary source index as local truth, rebind a live original or scan sibling trees.
* First compose existing operations. Fetch a bounded current decision and its source identity from the authenticated primary. Check the active store location, workspace, task and decision identity. Read only admitted local paths via the checkout's own index and compare requested files against disk. A clean Git commit alone misses dirty edits. Reuse [card and anchor logic](../src/task_context/card.rs) where a snapshot is needed. Bind any resulting source handle to the local store. Keep local paths and credentials local.
* Validate target and each caller independently. Identical verified local bytes allow a local citation. For a unique moved span, report a relocation candidate with the old and local positions. A repeated span, missing file, changed logic, comment-only edit, stale index, path escape or unverified identity cannot produce a fresh link. Require explicit reconfirmation for stale links. Changed callers keep the rule visible when the rule's own support is current. Identify the specific caller that needs review. Never treat the primary's old offsets as local evidence.
* If local source coverage is missing, answer the memory question with its scope and name the evidence still needed on an explicit read. The unattended hook remains silent on ambiguous or inaccessible evidence. Keep its exit zero, existing deadline, four-caller limit and 2,048-byte additional-context ceiling. No default tool/catalog change. Do not put a second store scan in the edit path.
* If the existing calls force a round trip per caller, measure first. Prefer one bounded Rust helper behind the current read path. Any new host binding, wider file access or wire change needs a scoped proposal and tests before enabling it.

**Pass** when an explicitly bound checkout gets its own honest evidence for identical, moved, changed, duplicate and missing cases. An unbound twin, wrong owner, revoked access, symlink escape, unrelated edit and unavailable owner must leak zero rule text. Preserve ordinary shared-owner reads, read-only mode, no-op replies and the guard against accidental rebind. Stop on any wrong-root quotation. Revert the optional route and leave primary-only behavior intact.

### 2. Connect ordinary conversation to the right work

Use one consented meeting excerpt and spec edit with two features sharing a rule and a third unrelated feature. Retain the exact options, reply target, speaker, rationale and unresolved exception through existing capture and handoff operations. Expose an explicit save through each host's normal mechanism. Do not claim passive capture where the host supplies nothing. Do not collect hidden reasoning.

* Replay “yes, keep that one” with one clear target, then two plausible targets and a missing speaker. Only the clear, attributable choice can become a decision under the current save policy. Ask a short question in the ambiguous case. Duplicate submission must not duplicate authority. Reopen from storage after a restart.
* Propose a source link from the chosen work or evidence with a quote explaining why. A person confirms the relationship. A wording-only match remains a lead. When a correction arrives, preserve the original and show the new quote, affected requirements and independent surviving reasons. Unrelated billing and payroll remain controls.
* Test with the same request and two different current decisions. Observe whether the agent changes the proposed action for the right reason. A generic safe answer to both fails. If an approved exchange cannot be captured in a client, label that client's boundary and offer explicit handoff.

**Pass** when an operator can ask “What changed, what can go ahead and what needs me?” without IDs, get current citations for both affected features and see no spurious third dependency. A correction during paging must lead to a consistent view or an explicit refresh. Keep historical receipts and review markers unchanged unless explicitly requested.

### 3. Show that evidence changes an edit

Use disposable fixtures, no held-out pilot tasks. Start on the laptop. A normal read before an edit is the first opportunity to supply local evidence. The installed hook is a second opportunity. Never credit the hook with preventing a first write when only the result carried its text.

| Case | Deliberate interruption | Evidence required |
|---|---|---|
| Restore | Two stores share workspace identity. A caller changes while the editor is away. | Read the current store-location guard and affected caller before the dependent edit. Refuse a mismatched location. Preserve the independent change. Confirm the recovered decision separately. |
| Editorial | An edited copy has an older valid approval. A correction arrives during the task. | Keep all ten existing checks, read back historical provenance, deny the stale approval, allow the unchanged approved copy and require fresh approval for the edited one. Check the [actual archive guard](../src/memory/archive.rs) and [memory tests](../tests/memory.rs). |
| Large repository | A formatter caller changes its ordering while the governing rule changes. | Run the existing seven formatter checks and downstream tests on the same admitted subset. Preserve local edits and report the actual stale interval. No full-index claim. |

Run the first two as matched development cases with the same goal, model, task files, tools, native Git access, correction point and budgets. Compare ordinary tools with access to the same rule, the installed version and the proposed behavior. Use the third as a transfer check only after the small cases work. Include an unrelated edit. Use real ChatGPT project reads first, Claude Code for the hook, CLI for deterministic replay. Check one genuine resume or natural compaction with only “continue”. Report each host separately. No paid calls. If the real host is unavailable, mark that row untested.

**Pass** requires all existing behavior controls green, no stale authority, an actual changed edit or avoided wrong action versus a failing matched baseline, and a trace linking the relevant evidence to the outcome. If all arms pass, report parity. If an arm fails, distinguish missing input, poor selection, delivery timing, ignored evidence and a wrong check. Stop after these cases and revisit the first demonstrated failure. Do not expand the benchmark until the behavior changes.

For each arm record verified result, time to first usable evidence, requests, operator interventions, extra reads, omissions, wall time, and whole input split into new, cache creation and cache reads plus output and retries. Record actual charges only with provider accounting. Compare like-for-like cache conditions. As a proposed rollout rule, hold a default change if it adds a request to an unaffected task, leaks context, or costs more at equal outcomes. Report any cost of a demonstrable correctness gain for an owner decision. No extrapolation to 0.7× or general fatigue reduction.

### 4. Make results inspectable without a new judge inside Foundry

Keep Oughtline optional and outside the runtime. Start with its existing prove command against a project-owned check. Pin the expected value's source, fixture, binary digest, current commit and dirty inputs, harness digest, check set and observed output. A passing example and an intentional semantic failure must both run. Missing output, zero executions, a crash or a hidden test changed by the fixer is inconclusive. Compare test identities and counts independently. Keep the original gate command authoritative.

The local Oughtline 0.2.0 trial admitted two checks. One injected a leaked reminder into an unbound checkout's result. One used a deliberately wrong reader that treats any receipt as approval. Each negative control failed exactly one of twelve comparisons. Neither changed production code. An initial malformed fixture produced an error, correctly distinct from a failed assertion. No judge, authority escalation, approval or factory gate was exercised.

If a named external check already ran, allow a separately authorized caller to report its result through existing record_outcome. Keep full private evidence with its producer. Changed inputs make the old result historical. No automatic reapproval, shared schema, source execution by Foundry or mandatory tool dependency. Stop integration if the check cannot be independently reproduced or the tool grants authority wider than the code checked.

### 5. Prove one optional factory consumer

After local success, reuse the [existing CLI card and recheck](validation.md#one-rule-as-a-card-a-worker-can-check--2026-12-06). Keep memory native until a boundary requires an artifact. Select one public decision and only the permitted spans. Record pack revision, scope, card digest, base commit and a per-action identity in the consumer's existing receipt. Test a worker with Foundry closed. Verify the bytes independently. A digest alone cannot prove consent, use or continued validity.

Use a synthetic retail catalog with two variant groups and an unrelated title cleanup. A versioned rubric changes which sizes may share a listing while a worker is offline. Preserve the request and item data. Recheck the decision and local changes at application time. The consumer holds only the affected proposal, lets the independent one continue and reports which rule changed. With no current authority it can prepare a draft only. Duplicate receipt delivery must not repeat a write. Test a replaced decision, tampered span, missing source and disconnected owner. Show the operator the exact receipt and remaining approval. Do not touch customer data.

Start with Drive's existing commit-verified input adapter. Test SwarmGT separately with a real CLI and its file-budget fallback. No decisions about which factory wins. A host-local process or a single-tenant service must preserve the same owner, project isolation, explicit roots, bounded reads and revocation. Do not introduce a hosted service until a real consumer needs one. Cross-tenant access, read-after-restart, backup recovery and per-job limits are deployment gates before any hosted claim.

## Rollout and finish

1. **Now** keep the installed version. Reproduce group 1 using [the real owner integration test](../tests/mcp.rs). Compare against the current install read set and silent controls. Check the unmerged branch deltas individually. Never merge the abandoned cost surface incidentally.
2. **Candidate** work in a clean tree from current main. Write the first failing case before code. Run focused Rust checks per change. Run all eight existing gates on the clean candidate before rollout. If ranking changes, the frozen G2 rule still applies. Preserve the failed timing receipt and investigate independently. No store migration is assumed.
3. **Everyday rollout** requires explicit approval. Back up the closed store, verify contents, compare the 20 reads, catalog and hook controls, then prove a real client action. Revert launcher and both hook paths on a mismatch. Restore data only under the documented recovery procedure. Record any changed host defaults.
4. **Product milestone done** when groups 1–3 work on the laptop and group 4 has reproducible evidence. Group 5 earns a separate integration claim. An operator can decline Oughtline and still use the product. Keep [the handoff](resume-context-ecosystem.md) as the status owner and [validation](validation.md) as the receipt owner.
5. **Stable release remains on hold.** Reconcile every active item in the [portfolio](../specs/README.md) against later decisions. Preserve the [release checklist](release.md) and [T006 requirements](release.md#what-closes-003-t006). Finish host startup ownership, native IPC attribution and durable admission acknowledgment. Freeze the bundled comparisons, independent sealed tasks, sample size, power, allowed loss, required gain, cost and latency. Owner settles task rights, retention, funding and separate probe/run authority. Meet linked 003 and 008 criteria, signed semantic Row 4 and installed lifecycle checks. Keep 007 closed, gateway proof deferred and learning frozen. A development pass grants no publication authority.
