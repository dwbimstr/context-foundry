# Proposal

## Why

Foundry can say what it delivered, but not what a whole chat cost at the host or whether the operator had to repeat themselves. `foundry usage import` reads only OMP and Codex records, has never been run on a real ChatGPT desktop record, cannot read Claude Code at all and counts no operator turns. The read counts behind the 57-to-11 desktop result therefore carry no tokens, bytes or turns. Separately, a pilot or trial outcome is scored even when the governing rule never reached the agent, and a decision that happens to match the model's default earns full credit. The usefulness-measure gap audit (2026-12-04, verdict "partial") names both holes; this change closes them with the existing offline commands.

## What Changes

- **Step 1, no code.** Run the existing `foundry usage import --host codex` on the session records of the two recorded desktop chats (57 reads and 11 reads on the 128-notebook store) and record whole-chat input, cached and output tokens, per-tool calls and result bytes beside the read counts, labelled descriptive. A mismatch with the 11 recorded reads, or `usage_unavailable`, is itself the finding and is recorded as such.
- **Operator turns.** Every import recipe reports `operator_turns`: the number of messages the operator typed in the main chat, not tool results, injected context or compaction summaries.
- **Claude Code recipe.** `foundry usage import --host claude-code --session FILE` reads a Claude Code session transcript with recipe `claude-code-v1`: each provider message counted once although its usage repeats on several lines, differing usage under one message refused as `usage_conflict`, the session's sub-agent transcripts included, compaction boundaries counted, Foundry MCP calls named `foundry.<op>`, and the totals labelled as excluding host side requests the transcript does not record.
- **Presence gate.** `--rules FILE` on a Claude Code import reports, per operator-named rule, whether its exact text reached the main agent after the last compaction (`live`), only before it (`compacted`), or not at all (`not_seen`). Ids and verdicts only; no rule text is printed.
- **Scoring in the economics report.** An attempt in `foundry usage economics --manifest` may declare `rule_reached` and a minimal-pair id. The report scores rule outcomes only over attempts whose rule reached the agent, lists the others as delivery misses instead of failures, and credits a pair (two tasks identical except one earlier fact) only when both members passed. Cost and token figures are unchanged.
- Existing import outputs gain one field (`operator_turns`); this amends the documented v1 object in place. Not **BREAKING** for readers that ignore unknown fields; the contract lists the field.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `usage-and-receipts`: the import gains a `claude-code` host and recipe, an `operator_turns` counter for every recipe, sub-agent and compaction handling, a combined input bound and a `--rules` presence verdict; the economics manifest gains optional `rule_reached` and `pair` fields and the report gains an `outcome_scoring` block.

## Owner decisions and guards

- Saved-decision lookup. I asked `find_decisions` three questions ("Should foundry usage import read Claude Code session transcripts, count operator turns, and score a rule only if it reached the agent, with minimal-pair outcome scoring in the economics report?", "usage import host session record counters only", "measure whole chat token usage and operator turns at the host"). Each returned `matching: 0` and no candidate. The nearest semantic lead is the Project owner's T006 decision of 2026-11-30: "Go with the bundled design. Make the next goal verifying one reminder before an edit and one case that should stay silent on the actual pilot host. Keep the sample size open, no provider calls or spend, gateway deferred, and push once green." This change makes no provider call, spends nothing, does not size or freeze T006 and does not touch the gateway.
- Guard on claims, [adapter economics contract](../../../specs/003-agent-retrieval-context/contracts/adapter-economics.md#acceptance-and-improvement-claims): "For an improvement claim, predeclare the task/correctness check and compare matching source/graph/model/profile/budget, actual complete-request usage and latency." The step 1 figures compare two chats on different binaries and catalogs; they are a before-and-after of a repair, never a saving. The presence gate and pair scoring report counts; they do not turn any run into an improvement claim.
- Guard on data, [AGENTS.md](../../../AGENTS.md): "Keep private corpora, transcripts, datasets, credentials and weights out of Git." Transcripts and rules files stay where they are; receipts carry counters, verdicts and SHA-256 digests only.
- Owner, 2026-10-12, GitHub Actions unavailable ([CLAUDE.md](../../../CLAUDE.md)): verification is local gates plus a focused test and one real-consumer replay.

## Baseline and what stays unchanged

Baseline receipt: [Rule links on the everyday project owner — 2026-12-04](../../../docs/validation.md#rule-links-on-the-everyday-project-owner--2026-12-04), local gates on `6c4d2d5` (1,367 passed, zero failed). The only real-host import receipt is [Paired coding task and actual host usage — 2026-10-28](../../../docs/validation.md#paired-coding-task-and-actual-host-usage--2026-10-28) (OMP). The read counts come from [Bounded follow-ups on the grown store — 2026-12-01](../../../docs/validation.md#bounded-follow-ups-on-the-grown-store--2026-12-01) and [Full notebook store and reader catalog — 2026-12-01](../../../docs/validation.md#full-notebook-store-and-reader-catalog--2026-12-01).

Unchanged: `omp-v1` and `codex-v1` token arithmetic, deduplication and refusals; every existing error code and exit status; the 512 MiB and 32 MiB bounds for a single file; counters-only output; the economics cost, token and projection figures and every existing manifest refusal; receipts, budgets and traces. No store is opened and no provider is contacted.

## Upstream patterns and intended differences

Each record below was marked "per-source study, not separately verified" in the pattern audit; I reopened the pinned local checkout and read the cited code and test before citing it.

- **Claude Code usage, count each message once, sub-agents included** (m0137). DietrichGebert/ponytail at `ebd8654c2c627f721eb8f9c0d1bd4090a29f9e10`, `hooks/ponytail-band-import.js` `sessionStats` (dedupe by `message.id` across main and `subagents/*.jsonl` records), test `tests/band-import.test.js` ("each message counts once, subagents included"; "one unreadable subagent transcript does not discard the other subagents"). Differences: Foundry refuses differing usage under one message id (`usage_conflict`, as `omp-v1` does) where ponytail keeps the first; an unreadable sub-agent file refuses the import instead of being skipped, so no total is silently low; no price table, cost estimate or agent-time figure, because the output is counters only.
- **Compaction-aware reading** (m0216). IngressionLabs/contextual-memory-virtualisation at `59d699da906796408d440dc118fecc7aeb7b81db`, `src/core/analyzer.ts` (input = `input_tokens + cache_creation_input_tokens + cache_read_input_tokens`; reset at `system`/`compact_boundary`) and `src/core/trimmer.ts` `isCompactionBoundary` (a `summary` with `leafUuid` is a title), tests `tests/analyzer.test.ts` ("resets counters on compact_boundary", "uses the last compaction boundary") and `tests/trimmer.test.ts`. Differences: Foundry deduplicates by message id instead of CMV's "input changed" heuristic, never resets usage totals at a boundary (whole-chat cost includes pre-compaction requests) and uses the boundary only to count compactions and to split the presence verdict into `live` and `compacted`.
- **Presence gate** (m0096). bupterlxp/ANCHOR at `106bb78172fed991769e937444c55e8efd795fe4`, `prompts/checklist_generation_prompt.txt` "Ground Truth Verification Rule" (present, altered, absent; `skipped_constraints`). Prompt template only, no code or test upstream. Differences: Foundry decides presence by an exact byte match in the recorded transcript, not by an LLM judge, so it reports no `altered` state; a rule delivered only as a summary is `not_seen` and is therefore excluded from scoring rather than blamed.
- **Where the evidence was lost** (m0056). affaan-m/ECC at `4adeee6732a12d1540f49a4d50a38ce8c97f9a53`, `docker/gateguard-effectiveness/coverage.js` `classify`, test `tests/docker/gateguard-intent.test.js` ("classify maps each behaviour to its hole", "a right outcome reached without asking is lucky, not working"). Borrowed idea only: a treated trial whose treatment never reached the agent is a delivery miss, not a failure. Not borrowed: the seven-class taxonomy, the simulated user and the placebo arm.
- **Minimal pairs** (m0601). arXiv 2612.01503, Sec. 3.3 and 5.2 (paired accuracy far below per-item accuracy). Paper result, no code. Difference: Foundry records the pair as an externally declared label and counts both-passed pairs; it does not build the twin histories.
- **Turns as a cost driver** (m0530). arXiv 2610.15093, Sec. 5.6. Motivates `operator_turns` beside tokens; Foundry adds no regression model.

## Paid model run

None. Every step reads files already on the Mac (host records, receipts, fixtures). Step 1 uses two desktop chats that were already run. No provider call, no spend, no live host is needed; if the two desktop records are gone, step 1 records that and stops.

## Impact

- Code: `src/usage.rs` (new recipe, `operator_turns`, sub-agent reading, rules verdicts), `src/adapter_cli.rs` (`--host claude-code`, `--rules`), `src/usage/economics.rs` (two optional attempt fields, `outcome_scoring`).
- Tests: `tests/usage.rs`, `tests/usage_economics.rs`, new synthetic fixtures under `tests/fixtures/usage/`.
- Docs: the Usage import and Claims sections of [adapter-economics.md](../../../specs/003-agent-retrieval-context/contracts/adapter-economics.md), a dated receipt in [docs/validation.md](../../../docs/validation.md), one status line in [docs/resume-context-ecosystem.md](../../../docs/resume-context-ecosystem.md).
- No new dependency, worker, table, protocol or store change.
