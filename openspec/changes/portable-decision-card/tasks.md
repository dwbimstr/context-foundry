# Tasks

No paid model run is needed for any task. Run one build or test job at a time.

## 0. Order and owner choice

- [x] 0.1 comment-only-link-changes is built on `experimental/store-format-batch` and its focused test passes. Verify with `cargo test --test task_context comment_only_links_follow_unchanged_code`.
- [x] 0.2 The owner has answered choice 1 in proposal.md (A or B). Tasks 2.5 and 2.6 are built only for A.

## 1. Canonical card digest

- [x] 1.1 Add the unit test `a_fixed_card_has_a_pinned_digest` in `src/task_context/card.rs`: a fixed card with keys written in reverse order, a text holding a tab, a U+0001 control and a non-ASCII character, and one link; assert `card_sha256` equals a literal hex string computed by hand from the RFC 8785 bytes. Verify it fails today because `canonical_bytes` does not exist (compile error).
- [x] 1.2 Implement `canonical_bytes` (sorted keys, compact, RFC 8785 string escaping; refuse floats, negatives, integers at or above 2^53, booleans and nulls) and verify 1.1 passes and a second assertion that a card containing `null` is refused passes.

## 2. decision_card on the command line

- [x] 2.1 Write `a_decision_card_is_checked_against_file_bytes_with_foundry_closed` in `tests/task_context.rs`: save a decision linked to a fixture span beside a requirement and an observation, take the card through the engine, drop the engine, then with only the card JSON, the file bytes and `sha2` report `current`; insert two lines above the span and report `moved` with the new range; edit one byte inside the span and report `changed`; reopen, supersede the decision and see `decision_card` refused. Verify it fails today because `decision_card` is an unknown op.
- [x] 2.2 Add `Command::DecisionCard` and `Task::decision_card` in `src/task_context/card.rs`, reusing `current_decision`, the revision check and `source_links`; compute each anchor from indexed bytes; add the fixed label and `limitations`. Verify 2.1 passes, including the scenario that a link without a stored anchor still gets one and the notebook revision is unchanged.
- [x] 2.3 Add `DecisionCard` to the MCP export guard in `src/mcp/tools.rs` and write `a_decision_card_is_taken_only_on_the_command_line`: MCP answers `unsupported_mode` with `task export uses CLI`, and the shared-route check in `src/cli.rs` answers `read operations only`. Verify the test passes.
- [x] 2.4 Add the card contract (fields, label, canonical form, refusals, the offline check) to [008](../../../specs/008-scoped-durable-memory/spec.md) beside the export text, and run `node scripts/check-links.mjs`.

- [x] 2.5 (Choice A only.) Show on a real streamable HTTP server that a tool handler can read a header of its own request, and that a host bridged over standard input cannot make the bridge send that header. Verify with one test for each; if either fails, stop and report, and leave the card command-line only.
- [x] 2.6 (Choice A only.) Mark the terminal route in `shared_owner::read`, accept `decision_card` on it before the export guard, add it to the shared reading list, and replace the delta's requirement with the text in design.md. Extend `a_decision_card_is_taken_only_on_the_command_line`: MCP without the header is refused; `--shared-owner` returns the same card the direct command returns. Verify the test passes.
- [x] 2.7 Extend 2.1: a decision captured with `role: "operator"` gives a card with that role, and one without a role gives a card with no `role` key and the same digest as before this task. Verify both.

## 3. recheck_card

- [x] 3.1 Write `a_card_recheck_names_the_members_that_moved` in `tests/task_context.rs`: hold cards for decisions A and B of one notebook, add an unrelated observation and see both `current` with `fresh` links; supersede A with A2 and move B's span in a reindexed file and see A `superseded` naming A2, B `current` and B's link `moved` with its current handle; alter one character of a card's text and see the recheck refused with no decision text in the reply. Verify it fails today because `recheck_card` is an unknown op.
- [x] 3.2 Implement `Command::RecheckCard` and `Task::recheck_card` using the card's own anchors with `locate_anchor` and the existing `LinkSources` limits. Verify 3.1 passes.
- [x] 3.3 Add `RecheckCard` to the MCP read set in `src/mcp/tools.rs` and to the shared read list in `src/cli.rs`; extend `a_decision_card_is_taken_only_on_the_command_line` to recheck over MCP and see the revision unchanged. Verify the test passes and `a_reconfirmed_link_is_fresh_everywhere_and_leaves_the_entry_untouched` still passes.
- [x] 3.4 Add `recheck_card` to the 008 card contract and to the shared-route list in the client documentation that names the read operations; run `node scripts/check-links.mjs`.

- [x] 3.5 Extend 3.1: add a `//` comment inside B's linked Rust function, reindex and recheck. Verify B's link reads `comment_only` with its current handle, B's decision reads `current`, and the offline checker of 2.1 reports the same edit as `changed`. Verify a card for a Markdown span has no `code` in its anchor.

## 4. Real-consumer replay and receipt

- [x] 4.1 On the existing replay store under `runs/rule-links-2026-12-04/replay` (never the everyday store), with a local debug build: take a card through `foundry task-context` for a decision linked to `Engine::store_location_id` at `2144151`; with Foundry stopped, check it against `git show 2144151:src/store/lifecycle.rs` and `git show 49bbc0a:src/store/lifecycle.rs` using only `shasum -a 256` and a byte search, expecting `current` then `moved`; reindex at `49bbc0a` and run `recheck_card` through a stdio `foundry mcp --experimental-task-context`, expecting the link `moved` and the decision `current`. Record the card's `card_sha256` and recompute it once with `python3 -c` (`json.dumps(sort_keys=True, separators=(",",":"), ensure_ascii=False)`).
  Done 2026-12-06 with one difference: the replay made its own store under `runs/survives-correction-2026-12-04/card-replay`, so the earlier run's evidence stays as it was, and used the gate-built executable. 13 of 13 rows pass ([receipt](../../../docs/validation.md#one-rule-as-a-card-a-worker-can-check--2026-12-06)).
- [x] 4.2 Run `scripts/gates.sh . OUTDIR` on the clean tree and add a dated receipt to `docs/validation.md` with the commit, toolchains, each `GATE` line, test totals, log SHA-256 values, the replay table and what was not done (no Drive consumer, no owner-held card). Run `node scripts/check-links.mjs`.
  Done 2026-12-06. Gates ran once at `7a3032d`, this change plus the owner-record change after it; all eight exit 0 ([receipt](../../../docs/validation.md#one-rule-as-a-card-a-worker-can-check--2026-12-06)).

- [x] 4.3 The card and its recheck are also exercised in the batch's chain ([install-rule-continuity-batch tasks](../install-rule-continuity-batch/tasks.md) 2.2). Verify that task's four results.
  Done 2026-12-06: the standalone check reads `card_sha256 ok` and the span `current`; `recheck_card` reads `current` after an unrelated edit and `superseded` after the rule is replaced ([receipt](../../../docs/validation.md#the-rule-continuity-batch-runs-as-one-chain--2026-12-06)).

## Workflow follow-up

- Drive's use of a card (a bundle item, the offline check in its worker, `recheck_card` at its promotion gate) is proposed in `warp-drive-clone`, not here.

- Owner choice 1 was answered A on 2026-12-06 and its condition (task 2.5) held: the shared route serves `decision_card`; the MCP tool a chat uses does not.
- Archive the change only after the gates pass and the receipt is in `docs/validation.md`.
