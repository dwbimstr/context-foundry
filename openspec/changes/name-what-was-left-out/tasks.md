# Tasks

Run one heavy build at a time. No task needs a paid model run. Self-review is labelled as such.

## 1. Requirement and constraint candidates are delivered whole or flagged

- [x] 1.1 Write the smallest check that fails today: in `tests/task_context.rs`, extend `ordinary_discovery_delivers_short_conditions_and_marks_long_excerpts`. Save "Keep the reviewer's copy. Obtain fresh approval after an edit." as kind `constraint` and call `find_decisions` with "reviewer copy". Assert that `quote` is the whole entry at offset 0 with no `quote_complete`. Add a 600-byte requirement and assert `quote_complete: false` and `original_bytes: 600`. Run `cargo test --test task_context ordinary_discovery` and confirm it fails on the constraint quote.
- [x] 1.2 In the same test, assert that the candidates' entry ids, their order, `matching`, `stale_omitted` and each `shared_words` equal the values recorded before the change. Recording means one run at the current head, with the values pasted as literals. Also run `first_encounter_follows_only_current_declared_reasons_and_separates_loose_wording` unchanged.
- [x] 1.3 Implement D1 in `src/task_context/connections.rs` and D2 in `src/task_context/connections/discovery.rs` (the declared reason keeps its matched passage for `admits`). Verify that 1.1 and 1.2 pass, and that all `tests/task_context.rs` tests pass.
- [x] 1.4 Amend in place [the delivery paragraph](../../../specs/003-agent-retrieval-context/contracts/shared-source-review.md#delivering-the-condition-that-governs-an-action) so that it covers decisions, requirements and constraints. Verify with `node scripts/check-links.mjs`.

## 2. source_review flags a cut claim and dependency quote

- [x] 2.1 Write the smallest check that fails today: add `source_review_marks_a_cut_claim_and_dependency` to `tests/task_context.rs`. Give a 600-byte constraint a citation, edit the cited original, and assert that the returned `claim` has `original_bytes: 600` and `quote_complete: false`. A requirement that relies on a decision of more than 512 bytes must show the same keys on `declared_dependency.decision`. A short claim must show neither. Confirm it fails.
- [x] 2.2 Implement D3 in `src/task_context/connections/source_review.rs`. Verify that 2.1 and `shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit` pass.
- [x] 2.3 Add one sentence on the two keys to the source-review part of `specs/003-agent-retrieval-context/contracts/shared-source-review.md`. Verify with `node scripts/check-links.mjs`.

## 3. Matches beyond the two candidates are named

- [x] 3.1 Write the smallest check that fails today: add `a_third_matching_rule_is_named_without_its_text` to `tests/task_context.rs`. Save three entries that each meet the bar for one question. Assert two `candidates`, `matching: 3`, and `more_matches` naming the third entry with `task_id`, `title`, `entry_id` and `kind`, and that the third entry's text does not appear anywhere in the serialized reply. Add cases for seven matches (four names, strongest first), two matches (no key) and a stale-linked match (in `withheld`, not in `more_matches`). Confirm it fails.
- [x] 3.2 Implement D4 in `src/task_context/connections.rs`. Verify that 3.1, `a_rule_withheld_for_its_link_is_named_without_its_text`, `later_note_finds_two_promises_and_reviews_only_the_connection` and the semantic tests in `src/task_context/connections/semantic_decisions.rs` pass.
- [x] 3.3 Add `more_matches` to the withheld paragraph of `specs/008-scoped-durable-memory/spec.md`, beside "Keep the two-result limit.". Verify with `node scripts/check-links.mjs`.

## 4. The semantic path counts its stale skips

- [x] 4.1 Write the smallest check that fails today: add `counts_decisions_skipped_for_a_stale_link` to the test module of `src/task_context/connections/semantic_decisions.rs`, which injects scores through a closure. Save one decision linked to code and reindex the file so that a line is added above the linked bytes. Call `semantic_decision_leads` with a lookup that has no `withheld` key and a recovery question. Assert no lead and `semantic_stale_omitted: 1`. With all links fresh, assert no key and an unchanged reply. With a `passage_budget` stop, assert no key. Confirm it fails.
- [x] 4.2 Implement D5. Verify that 4.1 and `ranks_only_current_decisions_and_rechecks_after_scoring` pass.
- [x] 4.3 Add one sentence on `semantic_stale_omitted` beside "The owner ranks only selected, current decisions with valid indexed links." in `specs/003-agent-retrieval-context/contracts/shared-source-review.md`. Verify with `node scripts/check-links.mjs`.

## 5. render marks the plain-link fallback

- [x] 5.1 Write the smallest check that fails today: extend `a_moved_rule_follows_its_bytes_and_other_stale_links_are_never_guessed`. Render with a `max_bytes` that fits the plain view plus 40 bytes but not the detailed view, and assert `link_detail: "omitted_for_max_bytes"`. At the detailed size, assert no key. At the plain size minus one byte, assert the existing refusal. Confirm the first assertion fails.
- [x] 5.2 Implement D6 in `src/task_context.rs`. Verify that 5.1 and `atomic_edits_cas_protection_and_scope_survive_failed_batches` pass.
  - Note (apply, 2026-12-04): the gateway's live task view (`src/task_host/live.rs` `plain_links`) renders at 262,144 bytes and digests the view against what `export_host` carries. It now drops `link_detail` with the link detail, so the live view stays unchanged as the proposal requires; `a_resolved_view_keeps_the_links_an_export_digests` covers it.
- [x] 5.3 Add the marker to the link section of `specs/003-agent-retrieval-context/contracts/shared-source-review.md` (anchor `#a-code-link-after-an-indexed-edit`). Verify with `node scripts/check-links.mjs`.

## 6. The gov partial line names its reasons

- [x] 6.1 Write the smallest check that fails today: extend `source_reads_discover_only_current_linked_rules_and_flag_drift`. Link 17 current rules to one function and retrieve it with a budget that holds every row. Parse the last line after `gov: partial ` as JSON and assert `{"reasons":["row_limit"],"shown":16,"found":16}`. Add a case with three linked rules and a small budget that asserts `token_limit`, `shown` 2 and `found` 3. Confirm it fails on the old literal.
  - Deviation (apply, 2026-12-04): `{"reasons":["row_limit"],"shown":16,"found":16}` cannot occur. A `gov:` row with a real handle costs about 75 tokens, so sixteen rows exceed the 1,024-token cap and the cap cuts first (13 rows shown in the test). The test asserts the reachable line instead: `reasons` `["row_limit","token_limit"]`, `found` 16 and `shown` equal to the printed rows. The delta scenario "The row limit stops the scan" is amended to match. Each row now reserves the tokens of the longest closing line (all three reasons), so a read can show one row fewer than before near the cap.
- [x] 6.2 Implement D7 in `src/task_context/governance.rs` and `src/mcp/tools.rs`. Verify that 6.1 and every `gov:` test in `tests/task_context.rs` pass.

## 7. diff_impact names why it is partial

- [x] 7.1 Write the smallest check that fails today: add `diff_impact_names_why_it_is_partial` to `tests/task_context.rs`, using the stdio MCP client the existing `diff_impact` calls use. Name one modified indexed file and one path that is not indexed, and assert `partial: true` and `partial_reasons.not_indexed == 1`. For a single small edit with no bound fired, assert `partial: false` and no key. Confirm it fails.
- [x] 7.2 Implement D8 in `src/diff_impact.rs`, with the governance codes taken from group 6. Verify that 7.1 and the existing `diff_impact` assertions in `source_reads_discover_only_current_linked_rules_and_flag_drift` and `a_moved_rule_follows_its_bytes_and_other_stale_links_are_never_guessed` pass.
- [x] 7.3 Amend in place the sentence "Bounded evidence windows set `partial`" in `specs/003-agent-retrieval-context/contracts/indirect-change-impact.md` so that it lists the reason codes. Verify with `node scripts/check-links.mjs`.

## 8. Real-consumer replay, gates and receipt

- [ ] 8.1 Run one replay on a disposable store under `runs/<date>-name-what-was-left-out/replay`, never the everyday store, through `foundry task-context` and a stdio `foundry mcp`, first on the current head and then on the change. Use one question that hits a short constraint, a third match and a stale-linked rule. Then run `render` at 8,192 bytes on a notebook over that size with detail. Retrieve a function with more linked rules than fit, and call `diff_impact` with one path that is not indexed. Record delivered bytes, the new keys and an unchanged candidate set before and after. Optional, unpaid: repeat the semantic question on the owner's local decision profile.
- [ ] 8.2 Run `scripts/gates.sh . OUTDIR` on the clean tree and confirm every `GATE` line reads `exit=0`.
- [ ] 8.3 Add a dated receipt to `docs/validation.md`. It records the commit, the toolchains, each `GATE` line, the test totals, the log SHA-256 values, the replay table from 8.1, and what was not done (no ChatGPT readback, no model run, self-review only). Link it from `docs/resume-context-ecosystem.md`. Verify with `node scripts/check-links.mjs`.

## Workflow follow-up

- Archive the change only after the gates pass and the receipt is in `docs/validation.md`.
- Joint packing (a reserved slot for a rule's limiting entry) is the next slice, and only if the replay in 8.1 or a later one shows a real miss.
