# Design

## Context

See proposal.md for the motivation. Today a recorded span (`Anchor` in
`src/task_context.rs`) holds the span's length, SHA-256 and first 48 bytes.
`locate_anchor` finds those exact bytes in the current indexed file and returns
`Moved`, `Repeated`, `Changed` or `Unchecked`. Three readers act on the result:
`located_links` (notebook `inspect`/`render`, the `withheld` list of
`find_decisions`, `source_review` claims), `Engine::governing_entries` in
`src/task_context/governance.rs` (`gov:` rows on `context`/`retrieve`/`diff_impact`)
and `Task::reconfirm_link`. The cited version of the file is not kept after a
reindex, so any comparison with the old code must use something recorded at
citation time. `located_links` is display only: freshness filters, review
fingerprints and digested views use the cheap `source_links` (file-hash check)
and must keep doing so.

Foundry already links the tree-sitter Rust grammar (pinned fork in
`Cargo.toml`) and already recognises Rust comment nodes and the `outer` doc
marker (`leading_kind` in `src/syntax/extract.rs`).

## Goals / Non-Goals

**Goals:**

- Name a comment- or whitespace-only edit inside a linked Rust span as its own
  byte state, with the code's current position, without guessing.
- Let the operator renew such a link with one explicit `reconfirm_link` and no
  `to`, as for a moved link.
- Keep every existing guard (option A in proposal.md) and every existing bound.

**Non-Goals:**

- Languages other than Rust. Python is excluded on purpose: indentation is
  syntax there. Go and Java can follow once the owner asks; each needs its own
  certainty rules (upstream treats Javadoc and `\u` escapes as code).
- Carrying a range through an edit in `diff_impact` before reindexing (m0128)
  and searching other files for moved bytes (m0008). Separate slices.
- Option B (a link counting as fresh without a stored confirmation). It needs
  the owner; see Decision 7.
- Comparing whole files. Only the cited span matters.

## Decisions

**1. Store a code-token digest at citation time.** The anchor gains an optional
`code` field: token count, SHA-256 over the length-prefixed token texts, and the
first token (cut to 48 bytes at a character boundary). Length-prefixing keeps
`a b` and `ab` apart. Alternatives: keeping the cited bytes (up to 4,200-byte
handles times eight links per entry, inside a 2 MiB notebook record, and private
code copied into the notebook) or keeping old file versions in the index (a store
change for one feature). The digest is 64 hex bytes plus a short head.

**2. Tokens come from the tree-sitter parse, with a strict certainty check.**
Walk the parse tree; a `line_comment` or `block_comment` without a doc marker is
dropped; a doc comment, a string, raw string, byte string or char literal is one
token of its full text; every other leaf is one token. Then check that every byte
between two consecutive kept tokens is ASCII whitespace or part of a dropped
comment. Any parse error or missing node in the file, a span edge inside a
token or comment, or a failed gap check gives no digest at citation time and no
match at search time. Alternative: a hand lexer per language, as upstream does
(`lex.go`); it duplicates a grammar Foundry already ships and upstream itself
records that only its Go lexer has a reference oracle. The gap check is what
stands in for that oracle here: a token the walk missed shows up as a
non-whitespace gap and turns the answer into `changed`.

**3. Precedence and ambiguity.** The byte search runs first and keeps its
meaning: `moved` (exact bytes once), `repeated` (exact bytes more than once),
`unchecked`. Only a finished byte search that found nothing tries the token
search. Exactly one matching run gives `comment_only`; zero or several give
`changed`. Several matches are not reported as `repeated`, because `repeated`
promises that the exact bytes occur more than once and callers already act on
that. The token search has the same work limit as `locate_anchor` (4,096
candidate positions, 8 MiB hashed); hitting it leaves `changed`, which is still
true of the bytes and claims nothing about comments.

**4. Bounded reuse of what a request already reads.** `LinkSources` already
caches each linked file's body per request under 8 MiB and 64 links. It also
caches the file's token list, so a file is parsed at most once per request. The
parse runs under the existing parser budget in `src/syntax/parser.rs`; a stopped
parse is uncertain. No new table, cache or worker.

**5. A new row status instead of reusing `moved_link`.** AGENTS.md and the
server instructions tell clients "A moved_link row means the rule's bytes are
unchanged at a new position". A comment-only link breaks that sentence, so it
gets `comment_only_link`, with the same fields (`quote`, `source_link`,
`current_handle`, `lines`) and the same rule that the old offsets are not
governed. Instructions and AGENTS.md gain one clause each.

**6. Re-confirmation basis `identical_tokens` re-anchors.** Unlike
`identical_bytes`, the confirmed bytes differ from the recorded ones, so the
anchor (bytes and code digest) is replaced by that of the current span, as
`operator_selected` already does. A `to` other than the found handle is refused,
as for a moved link. The recorded confirmation keeps author and revision; the
entry is untouched (baseline "Re-confirmation leaves the entry and its citation
untouched").

**7. Option A now; option B is the owner's.** Under A a `comment_only` link is
stale for every filter that already says `status != "fresh"`; nothing in those
filters changes. Option B would make a uniquely located span (`moved` or
`comment_only`) count as fresh. If the owner chooses B, a follow-up change would
modify these baseline requirements in `rule-code-links`: "A rule whose link is
not fresh gives no advice", "Dependents of a rule are not listed while its link
is not fresh", "Nothing re-confirms a link automatically", and this change's "A
comment-only link authorizes nothing until re-confirmed"; plus the contract
sentence "A moved link is still stale and authorizes nothing", the server
instructions and AGENTS.md. B has a design cost the owner should see: freshness
today is a file-hash comparison that scans, review fingerprints and digested
host views can afford. Deciding "uniquely located" needs the file body and a
search, so B either reads source bodies inside every freshness filter (bounded
views and digests would then depend on a search that can stop at its limit) or
writes a confirmation during reindex (an automatic re-confirmation, which the
contract forbids). Under A neither is needed.

**8. Backfill rides the existing write path.** `Task::backfill_anchors` already
recomputes the anchor of a fresh link from its verified span. A fresh link whose
anchor lacks `code` gets it there, counted against the same budget of 32 and the
same room check. A stale link never gains one, so a digest always describes the
cited (or last confirmed) bytes.

## Risks / Trade-offs

- [A rule whose meaning lives in a plain comment inside the span, such as a
  `SAFETY:` note, reads `comment_only` after that comment is rewritten] →
  Under option A this only offers a handle; the operator still re-confirms and
  should read the span. The row and the `inspect` state name the change class so
  the reader knows comments changed. Doc comments are code and read `changed`.
- [A grammar gap drops a meaningful token silently] → the gap check (Decision 2)
  turns any unaccounted byte into uncertainty; focused tests cover `//` inside a
  string, raw strings, doc comments and a parse error.
- [Upgrading the pinned tree-sitter-rust fork changes token boundaries] → a
  changed boundary changes the digest, so recorded spans read `changed` until
  re-cited, and the gap check catches a token the new grammar fails to produce.
  A grammar that newly calls code a comment would not be caught; the focused
  tests must run on every grammar upgrade. Say so in the
  existing comment beside the tree-sitter-rust pin in `Cargo.toml`.
- [Older binaries] → an older binary already rejects a notebook carrying link
  state (`deny_unknown_fields`); the new optional field keeps that one-way step.
  Rollback is the existing store backup, as in the 2026-12-04 rollout.
- [Cost per read] → at most one parse per linked file per request, inside the
  existing 8 MiB and 64-link bounds.

## As built, 2026-12-06

Choices made in session; none is a saved owner decision.

- **Where a comment-only span ends.** `current_handle` runs from the first to the
  last code token. A comment or blank line at either edge of the cited span is left
  outside it, so a re-confirmed link can be a few bytes narrower than the citation.
- **The digest's exact form** is SHA-256 over each token's length as eight
  little-endian bytes followed by its text. Two tests compute it independently, so a
  change of form fails them.
- **The gap check has no known trigger.** With literals and doc comments taken
  whole, no source that parses cleanly leaves a byte outside a token or a comment
  that is not ASCII whitespace; the grammar rejects a no-break space as a parse
  error. The check guards a grammar change, such as a node that hides part of its
  text, and is tested directly on hand-made ranges.
- **Four slashes.** `//// text` is an ordinary comment, as in the compiler.
- **Backfill cost.** A fresh Rust link whose span stays uncertain (it starts inside a
  comment, or its file does not parse) is read again by each later write. Each such
  read counts against the 32-a-write budget whether or not it adds a digest, and a
  file is parsed once per write. A link that gains a digest keeps its recorded bytes;
  the digest is added only when the recomputed length and SHA-256 equal the stored ones.
- **A validity bound.** A stored code digest with more tokens than the span has bytes
  is refused, with the zero count, bad digest and empty or over-long first token.
- **The refusal for a different `to`** reads "the linked code is unchanged apart from
  comments at HANDLE; omit `to` or pass that handle".
- **The lookup hint.** The `find_decisions` clarification for a withheld rule now says
  `reconfirm_link` resolves "a moved or comment-only link".
- **`diff_impact`** shows the new row without its own code: it lists the rows of
  `Engine::governing_entries`. No test covers it for a comment-only link.
- **The replay's control** follows the task: the scratch checkout starts at
  `48885e4^`, before `reconfirm_link` existed, and moves to the change's commit, so
  the control link to `located_links` crosses real rewrites and the link to
  `Engine::store_location_id` crosses only the added comment.

## Migration Plan

Ship on the experimental branch with the gates. Existing anchors gain the code
digest on the next write while their links are fresh. On the everyday project
owner, back up the store as in the 2026-12-04 rollout before installing; links
re-cited on 2026-12-04 are fresh and will gain the digest on the next notebook
write. No reindex is required.

## Open Questions

- Whether Go and Java follow Rust, and in which order. This adds a language
  without changing the specs' shape.
