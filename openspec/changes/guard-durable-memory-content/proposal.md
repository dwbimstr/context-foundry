# Proposal: guard durable memory content

## Why

Project memory records, notebook captures and handoffs are kept durably, read back by every
client of the owner, exported and copied into backups. Today their only content checks are
length and blankness (`Engine::validate_record_fields` in `src/memory.rs`, `entry_valid` and
`text` in `src/task_context.rs`), so a pasted API key or a hidden tag-character instruction
saves like any other text and is then served to later readers. Indexing already refuses
private-key files (`source_content` in `src/ingest.rs`), but the write doors of memory and
notebooks have no matching rule, and a worker that should only consult memory cannot be
given less than full write access: `--no-memory` is all or nothing.

## What Changes

- Every write to project memory or a task notebook is checked against a short, fixed list of
  credential patterns that carry a distinctive prefix (for example a GitHub token, an AWS
  access key id, a PEM private-key header). A match refuses the whole write with the new
  error code `sensitive_content`, which names the rule and the request field and never the
  matched value. Nothing is written and no revision is used. Text is never redacted or
  altered: refusing keeps the promise that a saved original is its exact bytes.
- The same check runs on every write entry point: `memory` `put`, `update` and
  `approve_archive` (MCP and CLI), every `task_context` command that writes (including
  `handoff`, `capture`, `apply`, `propose_change` and `promote`), the text a `capture` copies
  from an indexed file, and the record a `promote` writes into memory. One focused wiring test
  pushes the same synthetic token through each of them.
- A write whose text contains invisible characters that hide or reorder what a reader sees
  (Unicode tag characters outside a valid subdivision flag, bidirectional overrides and
  isolates, zero-width characters inside a word) is saved unchanged, and its success reply
  carries `content_flags`: the field, the class and a count. The flag never quotes or decodes
  the hidden text.
- A new launch option, `foundry mcp --memory-read-only`, gives an owner a read-only memory
  view: `memory` `get`, `search` and `archive_status`, `context` with `include_memory`,
  and every reading `task_context` command keep working; every memory and notebook write is
  refused with `unsupported_mode` and writes nothing. The tool descriptions name no write
  operation and `status` reports `memory_access: "read_only"`. It cannot be combined with
  `--no-memory`.
- `SECURITY.md` states the narrower guarantee: a fixed credential list is refused on memory
  and notebook writes; arbitrary prose secrets and PII are still not detected.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `project-memory`: adds the credential refusal on record and approval writes, the
  invisible-character flag on the write reply, and the refusals of a read-only owner.
- `task-notebook`: adds the credential refusal on every notebook write, including text copied
  by `capture` from an indexed file, the flag on capture and handoff replies, and the
  refusals of a read-only owner.
- `mcp-server`: adds the `--memory-read-only` launch option, its tool descriptions, its
  `status` field and its conflict with `--no-memory`.

## Owner decisions and guards

`find_decisions` was asked three questions: whether saving a memory record, capture or
handoff should refuse credential-shaped text or flag invisible Unicode and whether a client
may get read-only memory access; whether a saved original must keep its exact bytes or may
be redacted; and who may write project memory. It returned only unrelated decisions about
keeping an edited memory copy when a notebook is deleted (Project owner, "Let me delete the
original task and keep the independently edited copy intact.") and archive approval per
revision. No saved decision governs this change.

Written guards it touches:

- `SECURITY.md`: the tool "does not sanitize arbitrary prose secrets or PII" and
  "Filename and private-key-marker exclusions are narrow deny rules." The change keeps both
  statements true and adds one narrow rule list on the memory and notebook write doors; the
  wording is updated, not removed.
- AGENTS.md: "Neither regex filtering nor an MIT code license establishes data/model
  rights." This check is a leak guard on known credential shapes, not a rights or consent
  check, and the documentation will say so.
- The task-notebook baseline promises that `capture` saves text "verbatim" and that a
  repeated capture returns `outcome: existing`. Refusal keeps the first; the second changes
  for a pre-guard capture that matches a rule (its replay is now refused, and still writes
  nothing).

Owner choices this proposal made a default for, all four confirmed by the owner on
2026-12-05 (see design.md): refuse rather than allow an attributed override; one read-only
option per owner launch rather than per-client grants on a shared owner; a read-only owner
also refuses `propose_change` and `mark_reviewed`; flags go to the writer only, not to later
readers.

## Baseline and what stays unchanged

Baseline: the gated commit in [A saved rule stays attached to moved code — 2026-12-04](../../../docs/validation.md#a-saved-rule-stays-attached-to-moved-code--2026-12-04)
(all eight `scripts/gates.sh` gates passed at `6c4d2d5`) and the owner rollout in
[Rule links on the everyday project owner — 2026-12-04](../../../docs/validation.md#rule-links-on-the-everyday-project-owner--2026-12-04).
Unchanged: stored records and notebooks (no migration, no retroactive scan, export and reads
return stored bytes as today), source indexing and its exclusions, `--no-memory`, response
shapes when no flag is present, retrieval and ranking (no G2 run is needed because nothing
about retrieval changes), and the gateway's own credential handling.

## Research basis

All five records below were per-source studies; each upstream file and test was reopened at
the pinned commit before citing.

- Gitlawb/openclaude `7f971ac`: `src/services/teamMemorySync/teamMemSecretGuard.ts`
  (`checkTeamMemSecrets`, label-only message) called from `FileWriteTool.ts:157` and
  `FileEditTool.ts:144`; rule list in `secretScanner.ts` (gitleaks, distinctive prefixes
  only); test `src/services/teamMemorySync/index.test.ts` ("keeps learned-cap truncation
  deterministic after secret filtering", which reports `{path, ruleId, label}`). Differences:
  Foundry refuses on every write operation instead of on two file tools and an upload skip;
  it names the request field as well as the rule; it takes a subset of the prefix rules as
  plain Rust matchers with no regex dependency.
- mem0ai/mem0 `8096993`: `integrations/agent-plugin-core/python/memory_core.py`
  (`SECRET_PATTERNS`, `redact`); tests `test_secrets_are_redacted_from_commands_and_results`,
  `test_common_tokens_and_private_keys_are_redacted`. Difference: mem0 rewrites the text;
  Foundry refuses so originals stay exact.
- google-research/harness2 `6868817`: `harness2/core/context.py`
  (`assert_tree_has_no_grader_verdicts`, the same refusal on the store door as on the read
  door); test `tests/test_workflow.py` asserting the write-side raise. Same idea as reusing one
  check on every way in.
- MadsLorentzen/ai-job-search `f9aabf5`: `tools/posting_guard.py` (character classes and the
  valid-flag pattern, lines 137-160); tests in `tests/test_posting_guard.py`
  (`test_tag_character_payload_is_removed_counted_and_flagged`,
  `test_uk_subdivision_flag_emoji_are_kept_and_not_flagged`,
  `test_zero_width_laced_instruction_is_normalised_and_flagged`) and the every-door test
  `tests/test_posting_gate_wiring.py`. Differences: Foundry never strips or normalises the
  text and never decodes the hidden payload into a reply; it skips variation-selector runs;
  its wiring test is an exhaustive Rust match over write commands, not phrase pinning.
- crewAIInc/crewAI `e35890d`: `lib/crewai/src/crewai/tools/memory_tools.py`
  (`create_memory_tools` omits the save tool when memory is read-only); tests in
  `lib/crewai/tests/memory/test_unified_memory.py`
  (`test_memory_slice_remember_is_noop_when_read_only`, `test_update_is_noop_when_read_only`).
  Differences: Foundry refuses with a named error instead of a silent no-op, refuses forget
  too (crewAI still deletes), and changes the one `memory` tool's description because reads
  and writes share a tool name.

The pattern catalogue at `agent-architecture-patterns/patterns` has no page for these yet.

## Cost

Built and checked with no paid model run and no network: a pure function, an error code, a
launch option, focused `cargo test` cases and one local MCP replay on a replay store.

## Impact

Code: `src/memory.rs` (`validate_record_fields`), `src/memory/archive.rs`
(`memory_approve_archive`), `src/task_context.rs` (`task_mutate` and its dispatcher),
`src/task_context/capture.rs`, `src/error.rs` (code `sensitive_content`, exit status 2),
`src/mcp/tools.rs`, `src/mcp.rs`, `src/adapter_cli.rs`, and one new module for the check.
Tests: `tests/memory.rs`, `tests/task_context.rs`. Docs: `SECURITY.md`, `docs/deployment.md`
(the launch option), a receipt in `docs/validation.md`. A client that writes a matching value
gets a new refusal where it used to succeed; this is intended.
