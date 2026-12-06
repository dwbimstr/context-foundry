# Proposal

## Why

After a host compacts or resumes a chat, Foundry's saved decisions come back only if the model chooses to call `task_context render`. The printed instructions ask it to, and on 2026-11-27 one ChatGPT desktop chat answered once without the newest decision before that guidance landed ([Reopening a Rust review decision saved only in Foundry — 2026-11-27](../../../docs/validation.md#reopening-a-rust-review-decision-saved-only-in-foundry--2026-11-27)). Hosts with a session-start hook, Claude Code first, can put the view back before the next turn without relying on that choice. Two losses then remain on Foundry's own side: a folded entry whose summary dropped a "never" or a path looks like the whole rule, and a handoff has no place for an unverified lead, so it ends up in `decision`.

## What Changes

- New CLI command `foundry session-hook --task-id ID`. A host's session-start hook runs it. It reads the host's hook event on standard input and uses only its `source`. After `compact` or `resume` it prints the current task view for that one task, within 8,192 bytes by default, labelled as untrusted data. It uses the same read path as `task-context` (`--shared-owner` when a shared server holds the store). When the view cannot be read it prints a one-line "unverified" note and exits 0, so the host is never blocked. Any other `source` prints nothing. Foundry never opens the transcript path the host passes; the host calls Foundry, not the reverse.
- `--shared-owner` accepts `session-hook` as a read. `--worktree-of` is unchanged.
- `foundry connect --host claude-code --print-config` with `--experimental-task-context`, shared-connection options and a new `--resume-task ID` also prints a `session_hook` block: a `SessionStart` entry matching `compact|resume` that runs the command above. Connect only prints it and never writes host settings. Its capability note says the hook has not been observed until the replay receipt below exists. Other hosts keep the instruction-based reopen. A host with an equivalent hook can run the same command with `--format text`.
- Excision receipt. A `render` row shown as `caller_summary` also carries `original_bytes`, `summary_author` and `dropped_key_tokens`. `dropped_key_tokens` lists the negation and obligation words and path-like tokens of the saved original that are missing from the summary. Every render, and so every re-delivery, compares against the saved original, so the check holds round after round. `fold` takes an optional `author`; without one the receipt says `unrecorded`.
- `handoff` takes an optional `hypothesis`, saved as a `hypothesis` entry in the same revision. Its reply names `hypothesis_entry_id`. `find_decisions` already returns decisions only, so a hypothesis saved this way is never recalled as a decision. The hook's label says hypothesis rows are unverified leads.

Nothing is **BREAKING** for callers. A notebook whose fold records an author cannot be read by an older binary (see design, Migration).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `task-notebook`: an excision receipt on folded rows, with key-token survival against the saved original; an optional fold author; an optional handoff hypothesis.
- `client-setup`: the `session-hook` command and its refusals; `session-hook` added to the shared route; connect prints a Claude Code `SessionStart` hook block on request.

`host-task-views` keeps its requirements unchanged. Export and the live gateway both build their view with `render`, so a folded bound observation gains the three receipt fields in both, and their digests still match. No gateway code changes.

## Governing decisions and guards

`find_decisions` on the everyday project store was asked about re-delivery after compaction, printing hook configuration, handoff hypotheses and fold excision. No saved decision governs this change. The one relevant lead is from the "Meter-only gateway release" notebook, by Project owner: "Keep the gateway proof deferred." This change does not touch the gateway or its proof. The only effect on gateway packets is the three added fields on the folded row, described above.

Guard: [003, Native source discovery](../../../specs/003-agent-retrieval-context/spec.md) says "Record whether the selected host supports project instructions only or an actual native tool-selection hook … claim enforced routing only when the real hook controls eligible calls and its bypass cases pass." Under that rule, the printed note claims hook delivery only after a real Claude Code replay. The resume clause in [008](../../../specs/008-scoped-durable-memory/spec.md) ("ask a chat resuming a saved work item to read its current view … An unavailable view leaves the current decisions unverified") stays as it is. The hook adds a second delivery path and keeps the same unverified wording.

Owner choices this proposal needed. The owner confirmed all three defaults on 2026-12-06 ("Yes, build it"); [design](design.md#owner-choices-confirmed-2026-12-06) records them:

1. Which task the hook delivers. This proposal requires the operator to pin one with `--resume-task`. The alternative is the most recently edited task.
2. Whether Foundry may print hook configuration for a host at all. Today it prints MCP settings and instructions only.
3. Whether the saved 008 handoff contract may grow an optional `hypothesis` field.

## Baseline

The baseline is [Code and notebook review on one owner — 2026-12-03](../../../docs/validation.md#code-and-notebook-review-on-one-owner--2026-12-03) for the shared route and connect. For instruction-only recovery it is [Foundry decision recovery after automatic desktop compaction — 2026-11-27](../../../docs/validation.md#foundry-decision-recovery-after-automatic-desktop-compaction--2026-11-27): the first tool call reopened the item, and the decision first appeared in that tool result.

Unchanged:

- the instruction block and its compaction clause
- every write operation's refusal through the shared route
- render's byte budget and its refusal
- protected entries, which cannot be folded
- peek
- the gateway
- MCP catalog size, apart from two optional fields in the `task_context` schema

## Upstream patterns

The ids below are mechanism records in `runs/pattern-audit-2026-12-04/all-mechanisms.json`. Each upstream file was reopened at its local pin for this proposal.

- **Gitlawb/openclaude @ `7f971ac024` (m0188)**
  - Code: `src/services/compact/compact.ts`, the `processSessionStartHooks('compact', …)` call after a successful compaction; `src/utils/sessionStart.ts`, where `source` is one of `'startup' | 'resume' | 'clear' | 'compact'` and `additionalContexts` become a `hook_additional_context` attachment.
  - Test: `src/services/compact/compact.test.ts`, "skips SessionStart hooks when the compaction is aborted mid-flight". No upstream test asserts that the injected text arrives.
  - Difference: Foundry supplies the command and leaves the host's hook mechanism alone. A failure produces a note, not an error.
- **Claude Code hooks reference (m0616)**, local copy `foundry-library/source/publishers/code-claude-com-hooks.md`, a documentation-only source.
  - `source` is `startup`, `resume`, `clear`, `compact` or `fork`, and `additionalContext` is added before the first prompt.
  - The host caps hook strings at 10,000 characters and moves a longer string to a file, keeping only a preview. Foundry's limit stays under that cap.
- **gopherbone/al-jaffee @ `d413dd9452` (m0212)**
  - Code: `index.ts`, the fold receipt: excised count, "Summary (yours, written at fold time)", and the route back via `return_to_fold`.
  - Tests: `test/mechanics.test.mjs`, "receipt records the excision count"; `test/e2e.test.mjs`.
  - Difference: Foundry reports bytes rather than message counts. It records who wrote the summary, and its route back is the existing `peek`.
- **searchsim-org/cikm26-knowledge-triage @ `a6ceb01a33` (m0380)**
  - Code: `knowledge_triage/preservation.py`: `CONSTRAINT_KEY_TOKEN_RE`, `constraint_key_tokens`, `constraint_preserved`. `experiments/multiturn_stability.py` scores against the original after every round. The upstream repository has no test.
  - Differences: the word list is fixed and documented, with no capital-letter or word-length heuristic. Foundry reports the missing tokens instead of a yes or no. The check runs against the stored original on every render, so lossy rounds cannot build on one another.
- **compaction-eval/CompAct-Bench @ `138e4e42f1` (m0108)**
  - Source: a paper result plus the illustration `js/cases.js` case 01, where "may be a different review" became "This confirmed". There is no evaluation code.
  - Difference: Foundry keeps the lead as a typed `hypothesis` entry and does not judge wording.
- **Considered and left out.**
  - anomalyco/opencode @ `ba9db8e755` (m0052): `instruction-state.ts` `advanceEpoch`; test "moves the epoch at compaction and narrates later changes". It would add an "unchanged since digest" reply and retirement notices; that is a separate change.
  - letta-ai/letta-code @ `232d1d579a` (m0259): test "limits the combined root memory while excluding deferred child files". It would add a write-time budget on protected entries. Here an over-budget view yields the hook's unverified note naming `render`'s refusal.
  - facebookresearch/context-language-models (m0176): would add a ruled-out attempt to handoff; it is outside this brief.

## Cost

Building and checking this change needs no paid model run. The focused tests are local. The real-consumer replay uses the owner's existing Claude Code sign-in on the Mac with a manual `/compact` and one neutral prompt. It makes no API-key call and adds no spend.

## Impact

- Code:
  - `src/cli.rs`: a new `SessionHook` command; `shared_read` accepts it.
  - `src/task_context.rs`: `View` gains an optional summary author; `Edit::Fold` gains an optional `author`; `render_view` writes the receipt fields; a key-token function; `Handoff` gains `hypothesis`.
  - `src/mcp/task_context.schema.json`.
  - `src/bootstrap.rs`: `connect` and `ConnectInfo`.
  - `src/adapter_cli.rs`: a `--resume-task` flag.
- Tests: `tests/task_context.rs`, `tests/cli.rs` and `tests/mcp.rs`, extending existing cases.
- Docs:
  - `docs/experimental-context.md`, one section on the hook.
  - `docs/validation.md`, one receipt.
  - `docs/resume-context-ecosystem.md`, one status line.
  - `AGENTS.md`, adding `hypothesis` to the handoff line.
  - The 008 handoff contract text.
