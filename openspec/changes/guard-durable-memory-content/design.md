# Design: guard durable memory content

## Context

See proposal.md for the motivation. The facts that shape the approach:

- Every memory record write passes through `Engine::validate_record_fields` in
  `src/memory.rs`: `memory_put`, `memory_update` and the `promote` branch of
  `Engine::task_mutate` all call it before `write_revision`. Archive approvals are written by
  `Engine::memory_approve_archive` in `src/memory/archive.rs`, which checks its own reviewer
  and provenance fields.
- Every `task_context` request, from MCP or `foundry task-context`, enters
  `Engine::task_context` in `src/task_context.rs`. `ProposeChange` and `MarkReviewed` are
  handled there; the other writes are routed to `task_mutate` by one match. `Command` derives
  `Serialize`, so every string a request carries can be walked with its JSON path.
- `entry_valid` also runs when a stored notebook is decoded (`Task::valid`). A content rule
  placed there would turn existing notebooks that hold a matching value into
  `corrupt_store` errors on read, so it must not go there.
- `capture` without `text` builds its original from indexed bytes in
  `Engine::capture_original` (`src/task_context/capture.rs`); that text is not in the
  request.
- `--no-memory` already gates the `memory` tool and two `task_context` commands in
  `FoundryMcp::for_session` and `FoundryMcp::task_context` (`src/mcp/tools.rs`); the option
  is declared in `src/adapter_cli.rs` and carried in `ServerOptions` (`src/mcp.rs`).
- The crate has no direct regex dependency.

## Goals / Non-Goals

**Goals:**

- One pure check, used by every memory and notebook write, that refuses known credential
  shapes and counts hidden characters, with errors that never carry the value.
- A wiring test that cannot fall behind when a write command is added.
- A per-launch read-only memory view for a worker or second client.

**Non-Goals:**

- No retroactive scan, withholding on export, or repair of rows saved before the check.
  `get`, `render`, `peek`, `export` and `archive_copy` return stored bytes as today.
- No change to source indexing, its exclusions or `retrieve`; the code-read side of hidden
  characters (bidi overrides in indexed source) is a separate delivery change.
- No general secret or PII detection, entropy heuristics or keyword rules such as
  `password=`. The SECURITY.md limitation stays true.
- No per-client grants on a shared HTTP owner, no second credential, no change to the stdio
  bridge, the CLI (the operator's own surface) or `desktop_store`.
- Pilot capture, learning feedback and derived knowledge stores are out of scope; they are
  private measurement or training data with their own contracts.

## Decisions

**1. One small module, `src/content_guard.rs`.** It exposes two pure functions over
`(field, &str)` pairs: `credentials`, returning `(field, rule)` matches, and `hidden`,
returning `(field, class, count)`. Memory and notebooks both call it, so a module of its own
avoids a dependency from `memory` into `task_context` or into `ingest`. Alternative: extend
`source_content` in `src/ingest.rs`. Rejected: that predicate decides indexing exclusion and
its two markers are part of the source-indexing contract, which this change leaves alone.
No table, worker, protocol or document is added.

**2. Hand-written prefix matchers, no regex crate.** Each of the twelve rules is a prefix,
an alphabet and a length or minimum length, copied from Gitlawb/openclaude `7f971ac`
`src/services/teamMemorySync/secretScanner.ts` (itself the gitleaks rules, MIT): for example
`github-pat` is `ghp_` plus 36 ASCII letters or digits, `aws-access-token` is one of
`AKIA`, `ASIA`, `ABIA`, `ACCA` or `A3T` plus one character, then 16 characters from `A-Z2-7`,
with no letter or digit on either side, and `private-key` is a `-----BEGIN ` line ending in
`PRIVATE KEY-----`. Only rules with a distinctive prefix are taken, so SHA-256 digests,
commit ids and source handles, which Foundry stores everywhere, cannot match. Rules whose
upstream shape needs case-insensitive groups or long alternations (OpenAI, Azure, Slack user
tokens) are left out rather than approximated. Alternative: add `regex` as a direct
dependency and copy the expressions. Rejected for one more dependency to pin and a second
translation step (Go regex to JavaScript upstream, then to Rust) that is harder to review than
twelve explicit matchers with one test row each.

**3. Refuse; never redact.** A match refuses the whole write with the new error
`FoundryError::SensitiveContent`, code `sensitive_content`, exit status 2, listing up to eight
`(field, rule)` pairs. The value is never formatted into the error. Redaction (mem0's choice)
would break the notebook promise that `capture` saves text verbatim and that `sha256`
identifies it. Alternative: reuse `invalid_argument`. Rejected because a caller, such as a
host that pasted a transcript, needs to tell "remove the credential" apart from a malformed
request without parsing the message.

**4. Where the check runs.**

- Memory: inside `validate_record_fields` (covers `put`, `update` and the record `promote`
  writes, including its copied decision text) and in `memory_approve_archive` after its
  existing bound checks. Fields are named `id`, `text`, `author`, `provenance` and
  `source_links[i]`; `id` is included because the id alphabet admits a 40-character
  `ghp_` token.
- Notebooks: at the top of `Engine::task_context`, for every command that writes, the command
  is serialized and every string leaf is checked with its path (`command.original`,
  `command.edits[0].entry.text`). Walking the serialized command means a field added later is
  covered without editing the guard. `capture_original` checks the indexed text it builds
  under the field name `indexed_text`.
- Not in `entry_valid` or `decode_row`, so stored rows stay readable (Context).

**5. One write classification.** `Command::writes(&self) -> bool` is an exhaustive match with
no wildcard arm: `create`, `handoff`, `apply`, `capture`, `propose_change`,
`clarify_proposal`, `cite_source`, `withdraw_citation`, `review_connection`,
`reconfirm_link`, `promote`, `archive_copy`, `forget` and `mark_reviewed` write; the rest read.
The content check and the read-only refusal both use it. A new `Command` variant does not
compile until it is classified.

**6. The wiring test proves every door.** `tests/task_context.rs::every_write_door_refuses_the_same_token`
builds one request per writing command and per writing memory operation (`put`, `update`,
`approve_archive`), each carrying the same synthetic token in a stored field. Every call must
fail with `sensitive_content` naming `github-pat`, and the notebook and memory revisions must
not move. The test contains its own exhaustive match over `Command` that maps each variant to
its row, so adding a command breaks the test's compilation until a row is added. Commands that
carry no free text of their own (`forget`, `archive_copy`, `mark_reviewed`,
`withdraw_citation`) take the token in a field that is still walked, such as `author` or the
review token, which proves the hook runs before their routing. A second case covers
`promote` of a pre-guard decision: the test rewrites one stored decision's text through `redb`
directly, as other tests in that file already open the store, and expects the promotion to be
refused with nothing written to either table. The token is assembled at run
time from pieces so the test source never holds a complete credential shape; this keeps
Foundry's own source indexable and capturable, and keeps host secret scanners quiet.

**7. Hidden-character flags on the write reply only.** Classes follow
MadsLorentzen/ai-job-search `f9aabf5` `tools/posting_guard.py` lines 137-160, with three
intended differences: the bidi class is the full Trojan Source set (U+202A to U+202E,
U+2066 to U+2069) rather than only overrides and isolates; variation-selector runs are not
flagged; and nothing is stripped, normalised or decoded. The reply gains `content_flags`
(`PutReport` and the `task_context` write reply) only when a count is non-zero, so existing
replies are byte-identical. Showing flags to later readers in `get` or `render`, and whether an
agent should see them, is an owner choice (Open questions); it can be added later as a pure
function over stored text without changing what is stored.

**8. Read-only owner.** `foundry mcp --memory-read-only` sets `ServerOptions` and `Shared`
like `--no-memory` and conflicts with it in clap. `FoundryMcp::memory` refuses `put`,
`update`, `forget` and `approve_archive`; `FoundryMcp::task_context` refuses any command for
which `writes()` is true; both use `unsupported_mode` with the message
"memory is read-only on this owner", the code `--no-memory` already uses for its refusals.
`for_session` replaces the `memory` and `task_context` descriptions with read-only versions and
`status` adds `memory_access: "read_only"`. Unlike crewAI `e35890d`
(`create_memory_tools` dropping `RememberTool`), the tool cannot be removed because reads and
writes share a name, and writes are refused with a named error instead of a silent no-op.
`index`, `diff_impact` and source reads are unaffected: this is a read-only memory view, not a
read-only owner. Alternative: per-client grants on the shared HTTP owner. Deferred; it needs a
second credential, and the one-laptop case is served by launching a second owner or bridge.

## Risks / Trade-offs

- [A documented example key, such as the AWS documentation's sample access key id, matches
  and is refused] → The error names the rule and field so the operator can rewrite it; an
  attributed override is an owner choice, not built.
- [A replayed capture or identical `put` from before the check, holding a matching value, now
  gets `sensitive_content` instead of `existing` or `unchanged`] → Nothing is written either
  way; the release note and the receipt state it.
- [Rows saved before the check still hold credentials and are still exported] → Stated as a
  non-goal; the operator can find them with `memory search` or notebook `search` for the
  prefixes and `forget` them. A withholding export is a follow-up if a receipt shows the need.
- [Flags only reach the writer] → Recorded as an open owner choice; the stored bytes allow
  adding read-side flags later without migration.
- [A read-only option applies to every client of that owner] → Documented; a second owner or
  bridge is the workaround until per-client grants are chosen.
- [False sense of safety] → SECURITY.md keeps "does not sanitize arbitrary prose secrets or
  PII" and adds the fixed rule list, described as a leak guard, not a rights or consent check.

## Migration Plan

No store format change: nothing new is stored, and no schema version moves. Rollout is a
binary swap of the owner; rollback is the previous binary on the same store. The receipt
records the binary digest and confirms workspace, store id, schema and revisions are unchanged
across the swap, as in the 2026-12-04 rule-link rollout.

## Owner choices (confirmed 2026-12-05)

The owner confirmed all four defaults on 2026-12-05 ("Yes, build it", answering "Build
guard-durable-memory-content with its four proposed defaults?"). Each can be loosened later
without a store format change.

- A credential-shaped value is refused outright. There is no attributed override.
- Read-only is one option per owner launch, not per-client grants on a shared owner.
- A read-only owner also refuses `propose_change` and `mark_reviewed`.
- Hidden-character flags go to the writer only. `get`, `render` and briefs do not show them.

## As built (2026-12-05)

Choices made while building, each covered by a test and stated in the delta specs:

- `private-key` matches the upper-case header line alone (a label of at most 100 characters,
  optionally `BLOCK`), as source indexing does on its marker. Upstream also requires a body of
  64 characters and a footer, and ignores case.
- `anthropic-api-key`, `huggingface-access-token` and `npm-access-token` must stand alone: no
  letter, digit or underscore on either side. Upstream ends them only at a quote, whitespace
  or semicolon, which would let a token followed by a full stop in prose through.
- A writing command's `task_id` is checked as well as its command, because a notebook ID is
  stored and its alphabet admits a token. This is also the field that proves the check runs
  for `forget`, which carries no other string.
- A run of zero-width characters between two letters counts every character in the run.
- On a read-only owner `memory` and `task_context` are annotated read-only, so a host need
  not ask for approval before a call that cannot write.
- `MemoryRequest::writes` classifies memory operations with no wildcard arm, as
  `Command::writes` does for notebook commands.
- The check runs in `Engine::task_context` before routing, in a new `Engine::task_route`
  split, not inside `task_mutate`; `mark_reviewed` and `propose_change` never reach
  `task_mutate` directly.

Not built: a hidden-character flag for text a `capture` copies from an indexed file (only
its credential check). The request-side flag covers supplied text.
