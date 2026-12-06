# Proposal

## Why

Since the rule-link change of 2026-12-04 a saved rule follows its code when the
cited bytes move intact, but any edit inside the cited span, even a new `//`
comment or re-indentation, makes the link `changed`. The rule is then withheld
from `find_decisions`, its `gov:` row loses its quote, and the operator has to
find the new bytes by hand and pass them as `to`. A comment or formatting edit
inside governed code is the most common harmless edit, so it is the most common
false alarm, and it trains the operator to re-cite without reading.

## What Changes

- A notebook link's recorded span also keeps a digest of its code tokens (the
  span's tokens with ordinary comments and whitespace removed), recorded only
  when Foundry can tokenize the span with certainty. The first slice covers Rust
  files only. Doc comments (`///`, `//!`, `/** */`, `/*! */`) count as code.
- When a stale link's exact bytes are not found, `inspect`, `render`, a
  `source_review` claim and the `withheld` list of `find_decisions` report a new
  byte state `comment_only` when exactly one run of the current file has the same
  code tokens, with `current_handle` and `lines.current`. Anything uncertain
  (other language, parse error, span cut inside a token or comment, no recorded
  code digest, more than one match, search limit) stays `changed`.
- On a source read with `--experimental-task-context`, a rule whose code is
  unchanged apart from comments and whitespace gets a `gov:` row with status
  `comment_only_link`, the rule's quote and `current_handle`, at the code's
  current position. It is no longer a `stale_link` row.
- `reconfirm_link` without `to` follows a `comment_only` link and records basis
  `identical_tokens`; the recorded span becomes the current bytes. A `to` that
  names other bytes is refused, as for a moved link.
- A later write records the code digest for fresh links whose span was recorded
  before this change, under the existing bound of 32 a write.
- **Owner decision, not built here: does a confirmation survive such a change?**
  This change implements option A below, which keeps every current guard. Option
  B is the open owner choice the brief names, and it would change baseline
  requirements.
  - **A — keep the strict rule (built by this change).** A `comment_only` link is
    stale and authorizes nothing, exactly like a `moved` link: the rule stays out
    of decision candidates, `review` and `advise`, and `decision_uses` refuses it.
    One explicit, attributed `reconfirm_link` without `to` makes it fresh. An
    earlier confirmation does not carry over; it stays in the link's history.
  - **B — count an unchanged or uniquely located span as fresh.** A link whose
    bytes moved intact, or whose code tokens are unchanged and found exactly
    once, would be treated as fresh by every reader without a stored write, so
    the original citation or last confirmation survives comment-only and
    move-only edits (as `git-ai` keeps an approval across comment-only commits).
    This removes most re-confirmations, but it relaxes "Nothing re-confirms a
    link automatically" and "A moved link is still stale and authorizes nothing",
    and a rule whose meaning lives in a plain comment inside the span (a
    `SAFETY:` note, for instance) would stay in force after that comment changed.
    If the owner chooses B, a follow-up change modifies the baseline requirements
    named in design.md; the classification built here is needed by both options.

**Saved decisions and guards.** `find_decisions` on the project store was asked
"Should a linked rule whose code changed only in comments or whitespace stay
fresh, or count as fresh when its span is unchanged or uniquely located, without
an explicit re-confirmation?", "Does a moved or relocated rule link count as
fresh before reconfirm_link re-confirms it?" and "code link stale after file edit
reconfirmation". None returned a candidate; the semantic leads were unrelated
archive, restore and gateway decisions. The governing guards are in code and
contract, not in a saved decision:

- The [source review contract](../../../specs/003-agent-retrieval-context/contracts/shared-source-review.md#a-code-link-after-an-indexed-edit):
  "A moved link is still stale and authorizes nothing." and "Nothing re-confirms
  a link automatically." (added in `c5fd142`, 2026-12-04), and "Replacing the
  saved citation requires an explicit edit." (added in `ad97940`, 2026-11-28).
  These are project contract text; no owner attribution is recorded with them.
- Baseline requirements "Nothing re-confirms a link automatically" and "A rule
  whose link is not fresh gives no advice" in `openspec/specs/rule-code-links`,
  enforced by `Task::reconfirm_link` and the `status != "fresh"` filters in
  `src/task_context.rs`.

Option A stays inside all of them. Option B needs the owner.

**Baseline receipt.** [A saved rule stays attached to moved code — 2026-12-04](../../../docs/validation.md#a-saved-rule-stays-attached-to-moved-code--2026-12-04)
(gates at `6c4d2d5`, 1,367 passed) and [Rule links on the everyday project owner — 2026-12-04](../../../docs/validation.md#rule-links-on-the-everyday-project-owner--2026-12-04).
The latter predicts that the dispatcher link into `src/task_context.rs` will read
`changed` after the next reindex; that edit added match arms, so it must stay
`changed` under this change too. Unchanged: link `status` (`fresh`, `stale`,
`missing`), the `moved`, `repeated`, `unchecked` and `unanchored` states and their
precedence, every bound (64 links and 8 MiB of bodies per request, 4,096
candidates, 16 `gov:` rows), the plain `handle` and `status` in byte-capped
views and the live host view, entry identity, and the refusals of
`reconfirm_link`.

**Upstream pattern.** `feder-cr/git-ai` at `a17ad0f7f489ddcfd08c0ecde7e4bd975cb2c2b6`
(mechanism m0172, reopened for this proposal):
`internal/graft/review/classify/classify.go` `commentOnlyClass` compares the
token streams of the old and new file and returns `COMMENT_ONLY` only when both
lex with certainty and the streams are equal; `internal/gitaly/service/review/review.go`
`onlyCommentOrDocs` keeps an approval current only while every changed file is
comment-only. Tests: `classify_spec_test.go` `TestSpecGoCommentOnlyAndStrings`,
`TestSpecLexerUncertaintyIsCode`; `review_test.go`
`TestSpecUpdateReviewCommentOnlyKeepsApproval`,
`TestSpecUpdateReviewCommentThenCodeNeedsApproval`. Its Rust rules
(`doc/graft/REVIEW.md`): `//` and `/* */` dropped, doc comments are code.
Intended differences: Foundry compares one cited span, not a whole file, so it
stores a token digest at citation time (the old bytes are no longer indexed) and
searches the current file for one matching run; it reuses its tree-sitter Rust
grammar instead of a hand lexer; and under option A the approval does not survive
by itself, the operator re-confirms. Related, not built here: m0128
(`dream-num/univer` at `52944306ec49db2b40580c81dbf2769d4eee1020`,
`ref-range.service.ts` `skipIntersects`) carries a range through an edit inside
`diff_impact`; m0008 (`alibaba/open-code-review` at
`9007ae84e0de7b84d72f9833f6b12a2a731d5cbd`, `internal/diff/resolver.go`
`RelocateAcrossFiles`, `relocate_across_files_test.go`) searches other files.
Both are separate slices.

**Cost.** Built and checked with no paid model run and no model at all: fixture
tests and one replay on a local replay store.

## Milestone alignment, 2026-12-06

This is the next change to build on `experimental/store-format-batch`
([milestone plan](../README.md#milestone-2026-12-06-a-rule-stays-connected-to-its-code)).

- **Owner choice 2, open.** The milestone document recommends option A, which is what
  this change builds. Option A needs no owner decision to build, because it keeps
  every guard; the owner's word is needed only to choose B. Building starts under A.
- **The upstream code was checked again on 2026-12-06.** The milestone document notes
  that the research library's copy of `feder-cr/git-ai` holds only its README. The
  code this proposal cites is in a separate local checkout at the pinned commit
  `a17ad0f7f489ddcfd08c0ecde7e4bd975cb2c2b6`, where
  `internal/graft/review/classify/classify.go` defines `commentOnlyClass` and
  `classify_spec_test.go` is beside it. The citation stands.
- **Other changes now know the word.** [portable-decision-card](../portable-decision-card/proposal.md)
  reports `comment_only` from `recheck_card`, and
  [record-decision-outcomes](../record-decision-outcomes/proposal.md) lists it among
  an outcome's byte states. Conflict 6 of the queue is settled in their text.
- **Named by the milestone document, not reopened here:** `xiaoqi-7/tether-fallout`
  at `5997c7348c` (`invalidations.py`) and `colbymchenry/codegraph` at `f580bd4452`
  (`bounded-source.test.ts`). No behavior is taken from them.
- **One more control.** The milestone's stopping point asks that a changed operator
  inside the span still reads `changed`. Task 2.4 adds it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `rule-code-links`: a new `comment_only` byte state, a `comment_only_link`
  governed-read row, `reconfirm_link` basis `identical_tokens`, a code digest on
  the recorded span and its backfill; the `changed`, `stale_link`, server
  instruction and malformed-record requirements change to admit them.

## Impact

- Code: `src/task_context.rs` (`Anchor`, `locate_anchor` caller in
  `located_links`, `reconfirm_link`, `backfill_anchors`, `link_state_valid`),
  `src/task_context/governance.rs` (row status), `src/bootstrap.rs` (server
  instructions), a small token walk over the existing tree-sitter Rust grammar in
  `src/syntax`.
- Stored notebooks: the recorded span gains an optional field. An older binary
  already rejects a notebook carrying link state, so rollback is the existing
  store backup.
- Documents: the source review contract, AGENTS.md line on `moved_link`, a
  receipt in docs/validation.md.
- No new table, worker, protocol, dependency or MCP field outside the existing
  `bytes`, `status` and `basis` values.
