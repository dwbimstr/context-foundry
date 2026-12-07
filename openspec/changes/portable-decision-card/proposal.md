# Proposal: portable decision card

## Why

A factory worker runs offline against one Git commit and cannot ask Foundry anything.
Today the only way to carry a saved rule and the code it governs out of the store is
the whole-notebook `export`, which copies every original, view and checkpoint of the
notebook, and whose bytes nobody outside this binary can re-derive a digest for. The
link anchors that landed on 2026-12-04 already let a person check a rule against Git
alone; this change packages exactly one current decision so a worker can do the same,
and lets the factory ask at use time which parts of what it holds have moved.

## What Changes

- New read `decision_card` in `task_context` (command line only): for one current,
  selected decision whose links are all fresh, return a card holding the decision's
  words, author, source, identity token and revision, and for each link its handle,
  path, byte range, file digest prefix and anchor (length, SHA-256, first bytes).
  Nothing else from the notebook is included.
- The card is labelled `scope: "exported_decision_snapshot"` with a fixed
  `limitations` list saying it is a frozen copy, not the live store, and not proof
  that anyone read it.
- The reply carries `card_sha256`, the SHA-256 of the card's canonical bytes, stated
  as RFC 8785 (JCS) for a card made only of objects, arrays, strings and integers. A
  reader in any language can recompute it.
- The card states how a worker checks each link against its own commit with Foundry
  closed, using only SHA-256 and byte search, and which of `current`, `moved`,
  `repeated`, `changed` or `missing` it reaches. These are the words reads already use.
- New read `recheck_card`: given a held card, Foundry answers per member whether the
  decision is still current (or superseded, deselected, recreated or gone) and whether
  each link is fresh or moved, repeated, changed, missing or unchecked. An unrelated
  edit in the same notebook leaves the card's members current.
- `decision_card` is refused by the MCP tool with the existing `task export uses CLI`
  answer and by the shared-owner route with `read operations only`. `recheck_card`
  returns no decision text and is accepted on all three routes.
- Not changed: `export`, `export_host`, `decision_uses`, link state and
  `reconfirm_link`, `find_decisions`, the store format and Drive. No Drive change is
  proposed here.

## Milestone alignment, 2026-12-06

The [milestone plan](../README.md#milestone-2026-12-06-a-rule-stays-connected-to-its-code)
places this change after comment-only-link-changes on `experimental/store-format-batch`.
It still adds no stored field. It moves there because two of its answers depend on
changes that live only on that branch:

- **`recheck_card` knows `comment_only`.** A card link's anchor carries the span's
  code-token digest when the notebook has one, and `recheck_card` reports a link whose
  code changed only in ordinary comments or whitespace as `comment_only` with its
  current handle. This settles conflict 6 of the queue for this change.
- **The offline check stays bytes only.** A worker with SHA-256 and a byte search
  cannot tokenize Rust, so offline a comment-only edit reads `changed`. Only
  `recheck_card`, inside Foundry, can say `comment_only`. The card's check text says so.
- **The card names the speaker.** When the decision was captured with a `role`
  (capture-exchange-identity), the card carries it. The question it answered is
  another entry and stays out of the card.

**Owner choice 1, answered: A, on its condition.** The owner accepted the recommended
option on 2026-12-06 ("accept all recommended choices and build next"). The question
was: may the card be taken while the everyday server holds the store?

- **A (recommended by the milestone document).** Keep `decision_card` refused for the
  MCP tool that chat models call, and allow it on the terminal's `--shared-owner`
  route. This is not enforceable by the bearer alone, because the terminal and the
  chat hosts present the same one. The design below marks the terminal route with a
  request header, which a model cannot set. If the server cannot see that header, A is
  not built and the answer stays B until another marker is chosen.
- **B (what the spec delta says today).** The card is taken only by a direct command,
  so the operator stops the server or works on a copy.

The spec delta is written for B, today's guard. Design.md holds the replacement
requirement for A, and tasks 2.5 and 2.6 build it only on the owner's choice.

**Evidence named by the milestone document and not reopened in this session:**
`strands-agents/stash` at `d2de98fba4`, `scope.rs` `NamespaceScope::Exact` (a grant
narrowed to one item) and `R0k1e/perdura-agent` at `23a60fd71c`,
`context_receipt_projection.py` (delivered apart from waiting). They motivate the
one-decision scope and the text-free recheck already proposed here; no behavior was
taken from them.

**Outside this repository.** Drive placing a card in its context bundle and calling
`recheck_card` at its promotion gate is work in `warp-drive-clone`. Nothing here
changes Drive.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `decision-recall`: adds the decision card, its canonical digest, its frozen-copy
  label, its refusals, the offline link check and `recheck_card`.
- `client-setup`: the shared route's list of reading operations gains `recheck_card`.

## Owner decision or guard touched

- **Saved decisions.** `find_decisions` on the project workspace was asked four
  questions: "May a single decision be exported with its link anchors for a factory
  worker to check outside Foundry?", "Is task export allowed over MCP or the shared
  owner read path, or only through the CLI?", "least-privilege decision export opt-in
  for factory packs" and "Should Foundry deliver saved decisions to Drive factory pack
  workers?". None returned a governing decision. The only candidate, "Prepare the core
  CLI and MCP package only." (explicit promise, Context Foundry release review), is
  about release packaging and does not govern exports.
- **Guards in code.** The MCP tool refuses whole-task exports with "task export uses
  CLI" (`src/mcp/tools.rs`, `task_context`), and the shared route answers "shared
  notebook CLI permits read operations only" (`src/cli.rs`, `shared_read`). This change
  keeps both: the card is command-line only, and only the text-free recheck joins the
  shared route's read list.
- **Brief, not a saved decision.** The untracked brief `docs/local-and-factory-context.md`
  in the main checkout says "Treat the least-privilege decision export as a separate
  opt-in capability." The card is opt-in per request (the operator names one entry on
  the command line) and least privilege (one decision, no other entry).
- **Owner choice 1 is answered (A, above).** Without it, a command-line-only card
  cannot be taken while the project owner holds the store (`store_busy`). Serving it over MCP or
  the shared route would change the "task export uses CLI" guard; this proposal does
  not do that and asks the owner.

## Baseline and what stays unchanged

Baseline receipt: [A saved rule stays attached to moved code — 2026-12-04](../../../docs/validation.md#a-saved-rule-stays-attached-to-moved-code--2026-12-04)
(gates at `6c4d2d5`, 1,367 tests passed). Its "Export checked with Git alone" row
already showed a person finding the cited bytes with `git show` from the exported
record's path, length, digest and first bytes. The everyday owner runs that code
([rule links on the everyday project owner](../../../docs/validation.md#rule-links-on-the-everyday-project-owner--2026-12-04)).
Stored records, anchors, freshness, the identity token and every existing operation
keep their behavior.

## Upstream patterns and intended differences

Each upstream file below was reopened at its pinned commit for this proposal.

- **m0168, recheck at use naming moved members.** `dwbimstr/warp-drive-clone` at
  `52605e72c3d267bcda26c03dae488af4b582a474`, `src/store_sdlc_context.rs`
  `sdlc_recheck` (line 833), tests in `src/store_sdlc_context_tests.rs`:
  `a_superseded_parent_refuses_its_reservation_and_an_unrelated_one_succeeds` (line
  453) and `a_source_change_notice_between_assembly_and_reservation_refuses` (line 532),
  both `#[ignore]` (live Postgres), read and not run. Difference: Drive compares
  generation counters under share locks and returns blocked IDs; Foundry compares the
  card's identity token and anchors with the live notebook and index and names each
  member's state. Foundry does not refuse or reserve anything; the factory decides.
- **m0022, a stated canonical byte form.** `a2aproject/A2A` at
  `34a8c6aa169773f502528ff281a99d2bd34baee4`, `docs/specification.md` §8.4.1
  (lines 1993-2064). Documentation only, no test upstream. Difference: no signature, no
  protobuf presence rules; the card never holds floats, booleans or nulls, and an
  absent optional field is omitted, so RFC 8785 reduces to sorted keys, compact output
  and its string escaping. A Foundry test pins one literal digest.
- **m0084, label the frozen copy.** `daytonaio/daytona` at
  `ec4c21b2d597091ac09ecc278f3bcc172575a987`, `README.md` lines 36-40 and 47
  (sandbox versus snapshot). Naming only; no code or test upstream. Foundry already
  labels `exported_task_snapshot` in `src/task_host.rs`; the card follows that.
- **m0399, stated limitations.** `mikamikasuki/ECC` at
  `76aaa77df6adc5b889e689007bf99b9a4f74af34`, `scripts/lib/context-carriers.js`
  `planContextCarrier` (lines 133-172), tests in `tests/lib/context-carriers.test.js`
  (line 191, stable portable digests; line 220, registry drift fails closed).
  Difference: one decision, not a bundle of skills; the card has no excluded-ID list,
  because it holds one named entry and nothing is filtered out of it.

The pattern catalogue at `agent-architecture-patterns/patterns` has no page yet that
fits (it holds only its README and template).

## Spend

No paid model run. The change is built and checked with a focused test, a unit test
with a literal digest and one replay on the existing replay store with a local build.

## Impact

- Code: a new module under `src/task_context/` for the card and recheck, two command
  variants in `src/task_context.rs`, the MCP guard in `src/mcp/tools.rs` and the shared
  read list in `src/cli.rs`.
- Tests: `tests/task_context.rs` and one unit test.
- Documents: [008](../../../specs/008-scoped-durable-memory/spec.md) gains the card
  contract; `docs/validation.md` gains the receipt.
- No new table, worker, protocol, dependency or flag. Drive is not touched.
