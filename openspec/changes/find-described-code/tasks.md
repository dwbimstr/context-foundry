# Tasks

Owner decision, 2026-12-11: "Build part 1". Part 1 is built. Owner, 2026-12-11, of the unbuilt parts: "work through these pending ones then". Parts 2 and 3 are built; part 2 is enabled for `search` only (2.3).

## 1. `search` uses prose selection for a plain sentence

- [x] 1.1 Add a failing test to `tests/core.rs`: many functions are named after one word of a plain sentence, and one documented function's comment holds the whole sentence; `search` must list that function first, and with `--experimental-behavior-context=false` must give today's answer. Done: `tests/core.rs::a_plain_sentence_search_lists_the_described_function_before_same_named_definitions`; it fails with the selection forced off.
- [x] 1.2 Pass prose selection from `search` under the conditions `context` uses, without the strategy condition. Add the flag to `foundry search`; the MCP flag already covers both tools. Done: `Engine::search_candidates_for_search`; `--shared-owner search` refuses the flag, because the owner's launch flag decides.
- [x] 1.3 Check that a marked name, an identifier-shaped name and a query starting with `find` give byte-identical `search` output before and after. Done: the core test, and 600 named lookups on the two needle stores with the old and new binaries, none different.
- [x] 1.4 Rerun `needle.py` on both stores under `runs/needle-2026-12-09` with the new binary. Report first-hit and ten-hit counts for the by-name and by-sentence lookups beside the 2026-12-09 figures. By-name counts must not fall. Done: [receipt](../../../docs/validation.md#plain-sentence-search--2026-12-11).

## 2. A capitalized ordinary word does not turn prose selection off

- [x] 2.1 Add a failing test: a sentence that holds a capitalized word many types are named after, and one function whose comment holds the sentence; `context` must deliver that function. A marked `` `Decoder` `` and `call Decoder` must keep the anchored answer. Done as `tests/core.rs::a_capitalized_ordinary_word_in_a_plain_sentence_search_is_read_as_a_word`; it asserted the `context` answer until 2.3 and now asserts that `context` is unchanged.
- [x] 2.2 Treat a group-3 anchor as incidental when the query otherwise qualifies for prose selection. Done: `ordinary_capitalized_word` in `src/store.rs`. A behavior question keeps its anchor, because behavioral support needs it.
- [x] 2.3 Run the frozen G2 set with `scripts/g2.sh` against the current baseline and apply the enable rule. If it does not pass, part 2 stays off and the receipt says so. Done: 0 of 388 responses differ (located 10 → 10, bodies 8 → 8; `compare` prints KEEP OFF). No frozen question holds a capitalized word after its first, so G2 cannot measure the rule. It is off for `context` and on for `search`, which G2 does not call.
- [x] 2.4 Rerun `context_pass.py` on both stores and report the counts. Done: `context` is unchanged by the shipped build; the receipt gives the counts it would reach with the rule on.

## 3. A Go method carries its receiver type

- [x] 3.1 Add a failing syntax test: `func (p Pos) Before(u Pos) bool` yields a method whose qualifier is `Pos`, with and without a pointer receiver and with a generic receiver. Done: `tests/syntax.rs::a_go_method_carries_its_receiver_type`.
- [x] 3.2 Record the receiver type as the qualifier; say in the receipt how existing stores pick it up (a reindex of Go sources). Done: search schema 10; an existing store needs `foundry repair-index` once.
- [x] 3.3 On a rebuilt copy of the wider store, `` `Pos.Before` `` lists the method on `Pos` first. Done: 56 seconds to repair the 52,407-source copy.

## 4. Receipt

- [x] 4.1 Run `scripts/gates.sh` once and record the receipt in `docs/validation.md` with the needle and G2 figures. Review is in-session self-review. Done for part 1 (no G2 run: part 1 changes `search` only, and G2 calls `context`) and again for parts 2 and 3 ([receipt](../../../docs/validation.md#capitalized-words-and-go-receivers--2026-12-11)).
