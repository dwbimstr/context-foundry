# Design: portable decision card

## Context

See proposal.md for why. What exists today:

- A decision has an identity token, `Task::decision_ref` in
  `src/task_context/connections/dependents.rs`: the digest of workspace, notebook,
  decision revision and the entry. `Task::current_decision` already refuses a
  superseded, deselected or non-decision entry, and `decision_uses` refuses a decision
  whose links are not fresh.
- Each link has an effective handle (`StoredEntry::link_handles`) and, since
  2026-12-04, usually an `Anchor` (length, SHA-256 of the span, first 48 bytes) in
  `src/task_context.rs`. `source_links` gives `fresh`/`stale`/`missing`;
  `locate_anchor` gives moved, repeated, changed or unchecked within fixed work limits.
- A handle names path, byte range and the first 32 hex digits of the file's SHA-256
  (`store::HandleRef`).
- The MCP tool refuses `export` and `export_host` ("task export uses CLI"); the shared
  route forwards an allow-listed read to the owner's MCP tool.
- `src/task_host.rs` labels a frozen task view `exported_task_snapshot` and digests it
  with `serde_json::to_vec`, with no stated byte form.

## Goals / Non-Goals

**Goals:**

- One read that returns exactly one decision and the facts needed to check its links,
  in bytes any language can digest the same way.
- One read that answers, for a held card, which members changed in the live store.
- No store write, no new table, no new flag.

**Non-Goals:**

- Serving the card over MCP or the shared route (an owner choice; see Risks).
- Assertions, dependents, originals or connections of the decision. A worker that needs
  them asks a later change.
- Signing the card, a retention deadline, a rubric, or any Drive admission. Drive is
  not changed.
- Changing `export_host`'s digest to the canonical form. It has one consumer, this
  binary, and is left alone.

## Decisions

**One module beside `dependents.rs`.** `src/task_context/card.rs` holds
`Task::decision_card`, `Task::recheck_card` and `canonical_bytes`. Two command variants
are added to `Command`: `DecisionCard { expected_revision, entry_id }` and
`RecheckCard { card, card_sha256 }`. Both run in the existing read transaction.
Alternative considered: extend `decision_uses` with a `card: true` switch. Rejected
because `decision_uses` also scans every other notebook for dependents, which a worker
card must not carry, and because its MCP availability differs.

**Reuse the decision_uses gate.** `decision_card` calls `current_decision`, checks the
notebook revision like `decision_uses`, and requires every effective link to be `fresh`
through `source_links`. A card is never issued for a rule whose code needs review; that
matches how `find_decisions` withholds such a rule.

**Anchors are computed from indexed bytes at read time.** For a fresh link the indexed
file has exactly the hash the handle names, so `Anchor::of(&body[start..end])` is the
same anchor a write would store. This covers links that predate anchors without a write
inside a read. When a stored anchor exists, a debug assertion checks equality.

**Canonical bytes are produced by a short explicit function, not by serde defaults.**
`canonical_bytes(&Value)` walks the value, sorts object keys (all card keys are ASCII,
so byte order equals RFC 8785's UTF-16 order), writes strings with RFC 8785 escaping
(`\"`, `\\`, `\b`, `\f`, `\n`, `\r`, `\t`, other controls as lowercase `\u00xx`,
everything else as UTF-8) and refuses floats, negatives, integers at or above 2^53,
booleans and nulls. Alternative considered: rely on `serde_json::to_vec` over a
`BTreeMap`. Rejected because the key order of `serde_json::Map` depends on whether
another dependency turns on `preserve_order` (Cargo.lock lists `indexmap` under
`serde_json`), which is what m0022 warns about. Alternative considered: a JCS crate.
Rejected; the card's value set makes the full number algorithm unnecessary, and the
project avoids a dependency for about forty lines.

**Labels follow `task_host.rs`.** `scope: "exported_decision_snapshot"` mirrors
`exported_task_snapshot`; `source_freshness: "fresh_at_export"` states the one thing the
card proves at the moment it was cut. `limitations` is a fixed `const` array, so it
never varies between cards and its wording is reviewed once.

**recheck_card compares with the live store and reuses the link vocabulary.** It
re-derives `card_sha256` from the parsed card and refuses a mismatch, then:

- decision: notebook or entry gone → `missing`; superseded → `superseded` with the
  superseding entry's ID; not selected → `deselected`; `decision_ref` token differs from
  the card's → `recreated`; otherwise `current`.
- links: for each card link by its handle, `source_links`-style freshness against the
  live index; when stale, `locate_anchor` with the anchor *from the card*, within the
  existing `LinkSources` limits, giving `moved` (with current handle), `repeated`,
  `changed` or `unchecked`.

It requires no `expected_revision`, because its point is that unrelated edits leave
members current. It returns states and handles only, never the decision text, so it
joins the shared read list and the MCP read set without widening what a client can read.
Alternative considered: no recheck op, only a documented recipe over `inspect`.
Rejected: `inspect` lists every entry of the notebook, which is wider than the card, and
it does not compare a held token.

**The offline check is a test helper, not shipped code.** The spec states the
algorithm. The focused test implements it in about twenty lines with `sha2` over the
card JSON and the fixture file after the engine is dropped, which is the evidence that
Foundry is not needed for it. No checker binary or script is added.

**Surfaces.** `decision_card` joins `Export` and `ExportHost` in the MCP guard and stays
off the shared read list. `recheck_card` is added to the MCP `read` match and the shared
read list.

## Risks / Trade-offs

- [The card cannot be taken while the project owner holds the store; the direct command
  answers `store_busy`.] → The proposal keeps the existing "task export uses CLI" guard
  and names this as an owner choice. Taking a card from the replay store or after
  stopping the owner works today.
- [Foundry's indexed bytes may differ from the Git blob, for example line-ending
  conversion or files Foundry does not index as text.] → `current` then fails on
  `file_sha32`, and the anchor search still finds identical span bytes as `moved`.
  Evidence that indexed bytes equal blob bytes is Drive's three spans and the
  2026-12-04 replay; the new replay adds one more commit pair.
- [A frozen card is mistaken for live policy.] → The label, the `limitations` list and
  `recheck_card`; Foundry does not enforce use at the factory.
- [Card size.] A decision's text is bounded at 256 KiB and its links at eight, so a
  card is bounded by the existing entry limits; no new cap is introduced.
- [The canonical function drifts from RFC 8785.] → The pinned-digest unit test includes
  a control character, a non-ASCII character and keys given out of order.

## Migration Plan

Additive. No stored format changes, so an older binary reads the same store. Rollback
is reverting the commit.

## Milestone alignment (2026-12-06)

**The card anchor carries the code digest.** When the stored anchor has the
code-token digest that comment-only-link-changes records, the card link's `anchor`
includes it (`code`: token count, digest, first token). A link without one omits the
key, so cards for non-Rust spans are unchanged. `recheck_card` then runs the same two
searches a notebook read runs, bytes first and tokens second, with the card's anchor
and the existing work limits. The canonical byte form is unaffected: the digest adds
only strings and integers.

**`role` is copied, `answers` is not.** `role` is a field of the decision's own entry.
`answers` names another entry, and following it would put a second entry's words in a
card that promises one.

**Choice A, if the owner takes it.** The requirement "Only the command line produces a
card" would read:

> The MCP `task_context` tool SHALL refuse `decision_card` with `unsupported_mode` and
> `task export uses CLI` unless the request arrives on the terminal route. `foundry
> task-context` SHALL answer it directly, and through `--shared-owner` or
> `--worktree-of` after the checks every shared read makes.

and the shared route's reading list in the client-setup delta would gain
`decision_card`. The terminal route is marked by a request header that
`shared_owner::read` adds and the server checks before the export guard. A chat model
chooses tool arguments, never transport headers, so it cannot reach the card; an
operator who configures a host to send the header has used the operator's own
authority. Two things must be shown before A is built (task 2.5): that a tool handler
on the streamable HTTP transport can read a header of its own request, and that the
standard-input bridge does not forward the header for a bridged host. If either fails,
A is not built.

**Order.** Built after comment-only-link-changes and before
install-rule-continuity-batch, whose chain exports and rechecks one card.


## As built, 2026-12-06

Choice A was built after both conditions of task 2.5 held in one test,
`a_decision_card_is_taken_only_on_the_command_line`: an HTTP client that sends
`x-foundry-route: terminal` gets the card and one that sends no header, or
another value, is refused by the same server; and an MCP client of
`foundry owner-stdio` is refused.

Choices made in session, none a saved owner decision:

- **The card computes the code digest; it does not copy a stored one.** Each
  anchor, with its code digest when the span's tokens are certain, is read from
  indexed bytes when the card is cut (`Anchor::cited`). A link stored before
  code digests existed therefore still gets `code` in its card, and its recheck
  can read `comment_only`. The spec said "when recorded"; it now says "for a
  Rust span whose code tokens are certain".
- **The token is compared first.** `recheck_card` reads `missing`, then
  `recreated`, then `superseded`, `deselected`, `current`. The design listed
  `recreated` last. Superseding or deselecting a decision does not change its
  token, so a differing token always means the IDs now name something else,
  and calling that `superseded` or `deselected` would describe a decision the
  card never held.
- **`superseded_by` is the direct successor**, the entry whose `supersedes`
  names the card's decision, not the head of the chain.
- **A notebook that is gone is a state.** `recheck_card` answers `missing`
  with no `revision` instead of `not_found`, and still reports the links.
- **The reply.** `entry_id`, `card_sha256`, `card_task_revision`, `decision`
  and `links`, with the usual notebook header. `decision_card` adds `card` and
  `card_sha256` to that header.
- **An empty span** gets an anchor of length 0 with the digest of no bytes and
  an empty head. `recheck_card` reads such a link `unchecked` when stale.
- **Key order.** `canonical_bytes` sorts keys by UTF-16 code unit as RFC 8785
  says, although a card's own keys are ASCII, because `recheck_card` digests
  whatever card it is sent.
- **Well-formed.** A card with an unknown field, changed labels or
  limitations, more than eight links, or a link whose handle disagrees with
  its own `path`, `start`, `end`, `file_sha32`, anchor length or the
  workspace is refused. The digest proves a card is self-consistent, not that
  Foundry cut it: a card is not signed.
- **The header.** `x-foundry-route: terminal`, set by
  `Config::connect_terminal`, which only `shared_owner::read` calls. The stdio
  bridge and the live task host keep `connect`. The header opens
  `decision_card` only; `export` and `export_host` stay refused over MCP on
  every route.
- **The chat tool's listing.** The MCP schema offers `recheck_card` and never
  `decision_card`; the description gains one sentence for a card the operator
  supplies.
- **One freshness check.** A link is fresh when the indexed file is the one its
  handle names; that is all `source_links` reports. The card reads each linked
  file to compute its anchor, so it makes that comparison there and does not
  also call `source_links`. A first version did both; removing the separate
  call changed no test, and a missing or changed file still refuses the card
  with `stale_handle`.
- **Bodies read for a card** are not charged to `LinkSources`: a card has at
  most eight links and a damaged source must fail the card, where link detail
  on a read only goes `unchecked`.
