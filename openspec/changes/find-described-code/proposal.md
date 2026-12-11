# Proposal: find-described-code

## Why

A needle-in-the-haystack check on 2026-12-09 asked Foundry for 60 Go functions in the million-file checkout, each defined once among the Go sources and each in a different file ([receipt](../../../docs/validation.md#needle-lookups-in-the-million-file-checkout--2026-12-09)). Asked by name, Foundry is fast and right. Asked by the function's own doc sentence with the name removed, words that are literally in the indexed comment, it mostly is not:

| Lookup | 3,364 sources | 52,407 sources |
|---|---:|---:|
| `search` by name, first hit | 59 of 60 | 56 of 60 |
| `search` by doc sentence, first hit | 7 of 60 | 5 of 60 |
| `search` by doc sentence, in the ten hits | 31 of 60 | 10 of 60 |
| `context` by doc sentence, first item | 18 of 60 | 27 of 60 |
| `context` by doc sentence, anywhere in 2,048 tokens | 50 of 60 | 42 of 60 |

Every call took under a quarter of a second, so speed is not the problem. Three causes were traced:

1. **`search` puts every definition named after a query word first.** "returns the hash to be signed for TLS Channel ID" lists a constant `tls`, methods `hash` and `Id` and a type `ID`; the function whose comment holds the whole sentence is not in the ten hits. `context` already ranks a plain sentence by how many of its words a unit holds (prose selection), and `search` never does. In the million-file task of the same day, two of the agent's three opening lookups were plain-sentence `search` calls, and neither returned a file the edit needed.
2. **One capitalized word turns prose selection off.** In `context`, 39 of the 60 sentences took prose selection and all 39 were found. Of the 21 that did not, 14 held a capitalized ordinary word that is also some definition's name (`Decoder`, `File`, `Slow`), 4 held a character that is not a letter, and 3 held a routing word. Asking the same 60 sentences in lower case found 59 instead of 50.
3. **A Go method does not carry its receiver type.** `` `Pos.Before` `` on the wider store lists two Rust `PseudoElement::Before` variants ahead of the Go method on `Pos`: the Go definition is labelled `method Before`, so the qualifier `Pos` matches nothing.

## What Changes

- `search` uses prose selection for a plain sentence, under the conditions `context` already applies: no anchor, at least three words of letters only, and not starting with `where`, `find`, `locate`, `show` or `who`. A query with a marked or identifier-shaped name keeps today's order.
- In a query that otherwise qualifies for prose selection, a capitalized word that is neither marked nor identifier-shaped is read as a word. Built for `search` only (see "Owner decision or guard"). A name with exactly one definition is still placed first, as prose selection already does.
- A Go method's definition carries its receiver's type name as its qualifier, as a Rust method and a Kotlin extension function already do.
- `--experimental-behavior-context=false` turns the first two off for `search` as it does for `context`.

Not in this change: a description in words the code does not use. The task's rule text, sent as a query, returned neither needed file on either store. That gap is closed by a saved link from the rule to its code ([decision-lookup-leads-to-code](../decision-lookup-leads-to-code/proposal.md)) or by semantic retrieval, not by ranking.

## Owner decision or guard

Owner decision, 2026-12-11: "Build part 1". Part 1 is built ([receipt](../../../docs/validation.md#plain-sentence-search--2026-12-11)); parts 2 and 3 were built the same day on the owner's "work through these pending ones then" ([receipt](../../../docs/validation.md#capitalized-words-and-go-receivers--2026-12-11)). Part 2 is on for `search` only: the frozen G2 set cannot measure it, so `context` keeps the anchor until the owner decides otherwise. The rule as saved in `openspec/specs/cited-retrieval/spec.md`:

> `search`, and `context` which uses the same ranking, SHALL list definitions whose name equals an identifier in the query before all other matches, and then text matches by score.

and, in `src/store.rs` beside `SearchSelection`: "Context-only intent. Ordinary search retains exact-definition precedence."

The three parts are independent. The choices:

- **Keep today's ranking.** Nothing is built. Described lookups keep failing through `search`; agents that add a path filter or switch to `context` do better.
- **Build part 1 only (recommended in session).** It changes `search` alone, so the frozen G2 set, which makes one `context` call per question, cannot move. The needle check is its evidence.
- **Build parts 1 and 2.** Part 2 changes `context` for questions that hold a capitalized word, which G2 measures. It is enabled only under the G2 rule in AGENTS.md: significantly more definitions located, no net loss of verbatim bodies, within the request cap.
- **Part 3** changes what the index derives for Go files, so stores need a reindex of their Go sources. It can be built with either choice above or alone.

Guards that stay as they are: exact, marked and identifier-shaped names still rank first; every hit is still a current indexed unit cited by handle; the 64-definition and 256-match windows; the header counts.

## Impact

- `src/store/lexical.rs` (`search_candidates_with`, `collect_two_tier`), `src/store.rs` (`incidental_prose_anchor`), `src/cli.rs` (the flag on `search`), `src/syntax.rs` (Go receiver).
- Tests in `tests/core.rs` and the syntax unit tests.
- No stored notebook, memory or handle format changes. Part 3 re-derives Go definitions.
