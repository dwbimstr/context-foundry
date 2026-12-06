# Tasks

All checks run locally with no model and no paid run. One build or test job at a
time. Focused tests go in one new test,
`tests/task_context.rs::comment_only_links_follow_unchanged_code`, beside
`a_moved_rule_follows_its_bytes_and_other_stale_links_are_never_guessed`, plus
unit tests next to the existing anchor tests in `src/task_context.rs`.

## 1. Record a code digest with the span

- [x] 1.1 Add the first assertion of `comment_only_links_follow_unchanged_code`: a decision linked to a whole Rust function exports an anchor with a `code` digest (count, digest, first token). Verify it fails today (`cargo test --test task_context comment_only_links_follow_unchanged_code`): the anchor has no such field.
- [x] 1.2 Add the Rust code-token walk in `src/syntax` (drop non-doc `line_comment`/`block_comment`, keep doc comments and literals whole, gap check, parse error is uncertain) and the optional `code` field on `Anchor`, recorded by `Anchor::of` when the path is Rust. Verify with unit tests: `//` inside a string, a raw string, a `///` line, a span starting inside a comment, a file with a parse error, and a Markdown span all behave as the spec's "An uncertain span gets no code digest" says; 1.1 passes.
- [x] 1.3 Extend `Task::link_state_valid` to refuse a code digest with a zero count, a bad digest or an empty first token, and accept basis `identical_tokens`. Verify with a unit test that feeds a malformed stored record and expects the read to fail.
- [x] 1.4 Extend `Task::backfill_anchors` so a fresh link whose anchor lacks `code` gains it under the same 32-a-write budget and room check. Verify in the focused test: an unrelated write adds the digest to a fresh link and not to a stale one.

## 2. Classify a comment-only change

- [x] 2.1 In the focused test, add a `//` line inside the linked function, reindex, and assert `render` reports `bytes: "comment_only"` with `current_handle` and `lines.current`. Verify it fails today: the link reads `changed`.
- [x] 2.2 Cache each linked file's token list in `LinkSources` and add the token search after a `Changed` byte result in `located_links`, with the existing 4,096-candidate and 8 MiB limits. Verify 2.1 passes, a re-indented body reads `comment_only`, and an edited string literal, an edited `///` line, an unparseable file and two matching copies each still read `changed`.
- [x] 2.3 Assert in the focused test that `find_decisions` withholds the rule and names `bytes: "comment_only"`, that `review` counts it under `stale`, that `decision_uses` fails with `stale_handle`, and that a previously re-confirmed link reads `comment_only` with its earlier `confirmed_by`. Verify these pass with no change to the existing `status != "fresh"` filters, and that the existing tests `a_moved_rule_follows_its_bytes_and_other_stale_links_are_never_guessed` and `a_link_to_a_missing_damaged_or_repeated_source_waits_for_the_operators_choice` pass unchanged.

- [x] 2.4 Extend the focused test: change `!=` to `<=` inside the linked function, with no other edit, and reindex. Verify the link reads `changed`, its `gov:` row is `stale_link` with no quote, and `reconfirm_link` without `to` is refused.

## 3. Show the rule on the read of its code

- [x] 3.1 In the focused test, `retrieve` the function after the comment edit on an MCP server with `--experimental-task-context` and assert one `gov:` row with `status: "comment_only_link"`, the quote and `current_handle`. Verify it fails today: the row is `stale_link` without a quote.
- [x] 3.2 Add the `comment_only_link` branch to `Engine::governing_entries`, reusing the per-request token cache. Verify 3.1 passes, a read of other bytes at the cited offsets carries no row for the rule, and `source_reads_discover_only_current_linked_rules_and_flag_drift` still passes.
- [x] 3.3 Add `comment_only_link` to `task_aware_instructions` in `src/bootstrap.rs` and to the AGENTS.md sentence about `moved_link`. Verify `experimental_mcp_tool_is_opt_in_and_matches_cli_state` asserts the new wording and passes.

## 4. Re-confirm a comment-only link

- [x] 4.1 In the focused test, send `reconfirm_link` without `to` for the comment-only link. Verify it fails today with a message starting `link is changed:`.
- [x] 4.2 In `Task::reconfirm_link`, follow a `comment_only` result with basis `identical_tokens`, replace the anchor with the current span's, and refuse a different `to` with a message naming the found handle. Verify 4.1 commits, `render` shows the link `fresh` with basis `identical_tokens`, the exported entry differs only by the confirmation and the new anchor, and a mismatching `to` leaves the stored notebook unchanged.

## 5. Contract, replay and receipt

- [x] 5.1 Update the [source review contract](../../../specs/003-agent-retrieval-context/contracts/shared-source-review.md#a-code-link-after-an-indexed-edit) section "A code link after an indexed edit" with the `comment_only` state, the `comment_only_link` row and basis `identical_tokens`, keeping "A moved link is still stale and authorizes nothing" and extending it to comment-only links. Verify `node scripts/check-links.mjs` passes.
- [x] 5.2 Real-consumer replay on a new replay store under `runs/` (never the everyday store): index a scratch checkout of this repository, save a decision linked to `Engine::store_location_id`, commit a comment-only edit inside that function on a scratch branch, reindex, then through a stdio `foundry mcp` server record the `inspect` state, the `retrieve` `gov:` row, `find_decisions` `withheld`, and `reconfirm_link` without `to`. As the control, a link to the dispatcher span that the real `reconfirm_link` merge rewrote must still read `changed`. Verify every row matches the spec.
- [x] 5.3 Run `scripts/gates.sh . OUTDIR` once on the clean tree and record a receipt in docs/validation.md: commit, toolchains, each `GATE` line, test totals, log SHA-256s, the replay table, and "Not done" (no model ran, no ChatGPT chat read the new fields, Rust only, option B not built). Link it from docs/resume-context-ecosystem.md without restating results. Verify `node scripts/check-links.mjs` passes.

- [x] 5.4 The comment-only path is also exercised in the batch's chain ([install-rule-continuity-batch tasks](../install-rule-continuity-batch/tasks.md) 2.1 and 2.3). Verify those steps.
  Done 2026-12-06: the chain's `//` edit reads `comment_only` and re-confirms on identical tokens; its `///` and operator edits read `changed` with no quote ([receipt](../../../docs/validation.md#the-rule-continuity-batch-runs-as-one-chain--2026-12-06)).

## Workflow follow-up

- Owner decision before any follow-up: keep option A (a `comment_only` or `moved` link authorizes nothing until re-confirmed) or choose option B (a uniquely located span counts as fresh). Option B is a separate change that modifies the baseline requirements listed in design.md, Decision 7.
- Owner choice of the next languages after Rust (Go, Java), each with its own certainty rules.
- Archive only after the gates pass and the receipt is recorded in docs/validation.md.
