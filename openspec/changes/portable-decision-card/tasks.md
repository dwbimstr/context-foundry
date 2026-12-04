# Tasks

No paid model run is needed for any task. Run one build or test job at a time.

## 1. Canonical card digest

- [ ] 1.1 Add the unit test `a_fixed_card_has_a_pinned_digest` in `src/task_context/card.rs`: a fixed card with keys written in reverse order, a text holding a tab, a U+0001 control and a non-ASCII character, and one link; assert `card_sha256` equals a literal hex string computed by hand from the RFC 8785 bytes. Verify it fails today because `canonical_bytes` does not exist (compile error).
- [ ] 1.2 Implement `canonical_bytes` (sorted keys, compact, RFC 8785 string escaping; refuse floats, negatives, integers at or above 2^53, booleans and nulls) and verify 1.1 passes and a second assertion that a card containing `null` is refused passes.

## 2. decision_card on the command line

- [ ] 2.1 Write `a_decision_card_is_checked_against_file_bytes_with_foundry_closed` in `tests/task_context.rs`: save a decision linked to a fixture span beside a requirement and an observation, take the card through the engine, drop the engine, then with only the card JSON, the file bytes and `sha2` report `current`; insert two lines above the span and report `moved` with the new range; edit one byte inside the span and report `changed`; reopen, supersede the decision and see `decision_card` refused. Verify it fails today because `decision_card` is an unknown op.
- [ ] 2.2 Add `Command::DecisionCard` and `Task::decision_card` in `src/task_context/card.rs`, reusing `current_decision`, the revision check and `source_links`; compute each anchor from indexed bytes; add the fixed label and `limitations`. Verify 2.1 passes, including the scenario that a link without a stored anchor still gets one and the notebook revision is unchanged.
- [ ] 2.3 Add `DecisionCard` to the MCP export guard in `src/mcp/tools.rs` and write `a_decision_card_is_taken_only_on_the_command_line`: MCP answers `unsupported_mode` with `task export uses CLI`, and the shared-route check in `src/cli.rs` answers `read operations only`. Verify the test passes.
- [ ] 2.4 Add the card contract (fields, label, canonical form, refusals, the offline check) to [008](../../../specs/008-scoped-durable-memory/spec.md) beside the export text, and run `node scripts/check-links.mjs`.

## 3. recheck_card

- [ ] 3.1 Write `a_card_recheck_names_the_members_that_moved` in `tests/task_context.rs`: hold cards for decisions A and B of one notebook, add an unrelated observation and see both `current` with `fresh` links; supersede A with A2 and move B's span in a reindexed file and see A `superseded` naming A2, B `current` and B's link `moved` with its current handle; alter one character of a card's text and see the recheck refused with no decision text in the reply. Verify it fails today because `recheck_card` is an unknown op.
- [ ] 3.2 Implement `Command::RecheckCard` and `Task::recheck_card` using the card's own anchors with `locate_anchor` and the existing `LinkSources` limits. Verify 3.1 passes.
- [ ] 3.3 Add `RecheckCard` to the MCP read set in `src/mcp/tools.rs` and to the shared read list in `src/cli.rs`; extend `a_decision_card_is_taken_only_on_the_command_line` to recheck over MCP and see the revision unchanged. Verify the test passes and `a_reconfirmed_link_is_fresh_everywhere_and_leaves_the_entry_untouched` still passes.
- [ ] 3.4 Add `recheck_card` to the 008 card contract and to the shared-route list in the client documentation that names the read operations; run `node scripts/check-links.mjs`.

## 4. Real-consumer replay and receipt

- [ ] 4.1 On the existing replay store under `runs/rule-links-2026-12-04/replay` (never the everyday store), with a local debug build: take a card through `foundry task-context` for a decision linked to `Engine::store_location_id` at `2144151`; with Foundry stopped, check it against `git show 2144151:src/store/lifecycle.rs` and `git show 49bbc0a:src/store/lifecycle.rs` using only `shasum -a 256` and a byte search, expecting `current` then `moved`; reindex at `49bbc0a` and run `recheck_card` through a stdio `foundry mcp --experimental-task-context`, expecting the link `moved` and the decision `current`. Record the card's `card_sha256` and recompute it once with `python3 -c` (`json.dumps(sort_keys=True, separators=(",",":"), ensure_ascii=False)`).
- [ ] 4.2 Run `scripts/gates.sh . OUTDIR` on the clean tree and add a dated receipt to `docs/validation.md` with the commit, toolchains, each `GATE` line, test totals, log SHA-256 values, the replay table and what was not done (no Drive consumer, no owner-held card). Run `node scripts/check-links.mjs`.

## Workflow follow-up

- Owner choice before any wider surface: whether `decision_card` may be served over MCP or the shared route while the project owner holds the store. Until then it stays command-line only.
- Archive the change only after the gates pass and the receipt is in `docs/validation.md`.
