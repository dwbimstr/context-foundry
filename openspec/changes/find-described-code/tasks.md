# Tasks

Before 1.1: the owner picks which parts to build (proposal.md, "Owner decision or guard"). Nothing below is built until then.

## 1. `search` uses prose selection for a plain sentence

- [ ] 1.1 Add a failing test to `tests/core.rs`: many functions are named after one word of a plain sentence, and one documented function's comment holds the whole sentence; `search` must list that function first, and with `--experimental-behavior-context=false` must give today's answer.
- [ ] 1.2 Pass prose selection from `search` under the conditions `context` uses, without the strategy condition. Add the flag to `foundry search`; the MCP flag already covers both tools.
- [ ] 1.3 Check that a marked name, an identifier-shaped name and a query starting with `find` give byte-identical `search` output before and after.
- [ ] 1.4 Rerun `needle.py` on both stores under `runs/needle-2026-12-09` with the new binary. Report first-hit and ten-hit counts for the by-name and by-sentence lookups beside the 2026-12-09 figures. By-name counts must not fall.

## 2. A capitalized ordinary word does not turn prose selection off

- [ ] 2.1 Add a failing test: a sentence that holds a capitalized word many types are named after, and one function whose comment holds the sentence; `context` must deliver that function. A marked `` `Decoder` `` and `call Decoder` must keep the anchored answer.
- [ ] 2.2 Treat a group-3 anchor as incidental when the query otherwise qualifies for prose selection.
- [ ] 2.3 Run the frozen G2 set with `scripts/g2.sh` against the current baseline and apply the enable rule. If it does not pass, part 2 stays off and the receipt says so.
- [ ] 2.4 Rerun `context_pass.py` on both stores and report the counts.

## 3. A Go method carries its receiver type

- [ ] 3.1 Add a failing syntax test: `func (p Pos) Before(u Pos) bool` yields a method whose qualifier is `Pos`, with and without a pointer receiver and with a generic receiver.
- [ ] 3.2 Record the receiver type as the qualifier; say in the receipt how existing stores pick it up (a reindex of Go sources).
- [ ] 3.3 On a rebuilt copy of the wider store, `` `Pos.Before` `` lists the method on `Pos` first.

## 4. Receipt

- [ ] 4.1 Run `scripts/gates.sh` once and record the receipt in `docs/validation.md` with the needle and G2 figures. Review is in-session self-review.
