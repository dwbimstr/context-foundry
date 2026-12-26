# Tasks

No paid model run is needed for any task. Run one build or test job at a time.
Groups 1 to 3 need no one but the session. Group 4 needs the owner present.

## 0. Before starting

- [x] 0.1 (Settled 2026-12-07: the owner put record-decision-outcomes' stored shape in the batch, and its tasks group 0 is built. Its groups 1 to 3 are outside the batch.) The owner has answered the milestone's open choices in the [queue](../README.md#milestone-2026-12-06-a-rule-stays-connected-to-its-code), and every change the answers put in the batch is built on `experimental/store-format-batch` with its own receipt. Verify by reading each change's tasks file: no unchecked build task remains.
- [x] 0.2 (Copied outside Git 2026-12-26, as the owner chose; the originals are untouched.) The six uncommitted research files in the main checkout are either landed by their own pull request or copied outside Git, as the owner chooses. This session does not touch them. Verify with `git status --short` in the main checkout.

## 1. A shared read names a missing owner record

- [x] 1.1 Add `a_shared_read_names_a_missing_owner_record` to `tests/mcp.rs`: with no server, and again with a server started without `--advertise-owner`, `--shared-owner status` and `--shared-owner task-context` (a `render` request) fail with code `owner_unadvertised`, name `--advertise-owner`, and contain neither `os error` nor `store_busy`. Verify it fails today with code `internal`.
- [x] 1.2 Return `owner_unadvertised` from `shared_owner::Record::load` when the record is absent, keeping every other refusal. Remove the special case and `shared_owner::advertised` from `src/cli.rs` `session_hook`. Verify 1.1 passes and `session_hook_reads_through_the_shared_owner` passes unchanged.
- [x] 1.3 Extend 1.1: a record that is a directory, and one over 8,192 bytes, keep today's refusal. Verify both.
- [x] 1.4 Say in `docs/deployment.md`, under terminal access, what `owner_unadvertised` means and that the launcher must pass `--advertise-owner`. Verify `node scripts/check-links.mjs`.
  Done 2026-12-06. The test failed first with code `internal` and "No such file or directory (os error 2)"; it passes with `FoundryError::OwnerUnadvertised` returned from `Record::load`, and `session_hook_reads_through_the_shared_owner` passes unchanged. The test also covers the `owner-stdio` bridge and a missing store directory, which reads `store_not_found`.

## 2. The batch works as one chain

One script under `runs/`, on a store made for the run, driving the gate-built executable. No model.

- [x] 2.1 Positive chain. Capture two options and an operator's "Keep that one" with `role` and `answers`; link the decision to a Rust function in a scratch checkout; add a `//` comment inside it and reindex; `retrieve` shows a `comment_only_link` row with the rule's quote; `reconfirm_link` without `to` makes it fresh; fold an observation so its summary loses `never` and a path; pipe a `compact` event to the printed hook command. Verify each step against its change's spec, and that the hook's text is at most 8,192 bytes and names the dropped tokens.
  Done 2026-12-06 ([receipt](../../../docs/validation.md#the-rule-continuity-batch-runs-as-one-chain--2026-12-06)). The store was made by the build the everyday server runs (`6d5fb1b`) and then opened by the gate build, which is the order of the install. The hook's text was 3,934 bytes.
- [x] 2.2 Card. Export one `decision_card` for that decision, stop every Foundry process, and check `card_sha256` and the span's bytes with a standalone script of about twenty lines. Then `recheck_card` reads `current` after an unrelated edit and `superseded` after the rule is replaced. Verify all four results.
  Done 2026-12-06. `lsof` listed no holder of the store when the 23-line `check_card.py` ran.
- [x] 2.3 Negative controls in the same run. A retried handoff holding a credential-shaped value (assembled at run time) is refused with `sensitive_content`, not answered `existing`. A `///` edit and a changed operator inside the linked function each read `changed` with no quote. An ambiguous approval is asked about, not saved. A question about billing returns no decision. Verify each.
  Done 2026-12-06, with one limit: asking about an ambiguous approval is a chat model's behavior and no chat ran. The chain shows that an operator's "ok" naming no question is kept as a turn, closes no question and creates no decision.
- [x] 2.4 Measure once what the batch adds to bounded replies ([queue](../README.md) conflict 8): the byte size of `render` at 8,192 and of a `gov:` row, before and after, on the chain's notebook. Record the four figures in the receipt.
  Done 2026-12-06: `render` 909 bytes under both builds and a `gov:` row 276 bytes under both, on the same two-rule notebook; the receipt also gives the sizes at the end of the chain.

## 3. Gates and the merge to main

- [x] 3.1 Run `scripts/gates.sh . OUTDIR` on the clean batch head. Verify eight `GATE` lines exit 0; keep totals and log digests.
  Done 2026-12-06 at `7a3032d`: eight `GATE` lines exit 0; 1,449 passed, 0 failed, 35 ignored.
- [x] 3.2 Open one pull request from `experimental/store-format-batch` to `main`. Merge it only on the owner's word, with a merge commit. Never push `main` directly.
  Opened 2026-12-06 as [dwbimstr/context-foundry#84](https://github.com/dwbimstr/context-foundry/pull/84). Merged 2026-12-07 as `08f021a` with a merge commit, on the owner's word ("merge the PR and go for whatever is needed to make progress"), after the gates at `425a290`.

## 4. One install on the everyday owner (owner present)

- [x] 4.1 With the owner's go-ahead, stop the everyday server. Verify `lsof -nP .context-foundry/knowledge.redb` lists nothing.
- [x] 4.2 Identify what starts `~/.local/share/context-foundry-desktop/bin/foundry` (by path and option names only). Replace it in this install only if it serves the project store; otherwise record what it is and leave it.
- [x] 4.3 Copy the store outside `/private/tmp` following [recovery and rollback](../../../docs/release.md#recovery-and-rollback). Verify the copy by file count and the SHA-256 of `knowledge.redb`, and record the path and digest.
- [x] 4.4 Install the merged build beside the current one in the project's `bin` directory. Add `--advertise-owner` to the project launcher's arguments and show the owner that one-option difference; print nothing else from the launcher.
- [x] 4.5 Start the server with the launcher. Verify `foundry --store .context-foundry doctor` reads connected with an advertised owner, and `--shared-owner status` answers.
- [x] 4.6 Read back, without writing: the notebook list, one saved decision by `find_decisions`, the `review_brief` marker and the memory record count. Verify each equals the value read from the copy with the previous binary.
  Done 2026-12-07 for 4.1 to 4.6 ([receipt](../../../docs/validation.md#the-rule-continuity-batch-on-the-everyday-project-owner--2026-12-07)). For 4.2: that executable serves the demo snapshot's store and was left running. For 4.6: the before values were read through the earlier listener just before it was stopped, and the memory count from a copy with the earlier build.
- [x] 4.7 Print the hook block for one pinned task with `connect --resume-task`; the owner merges it into Claude Code's settings. In a signed-in Claude Code chat the owner saves nothing new, runs `/compact` and sends one neutral prompt. Verify the pinned decision's ID is in context before any Foundry call, and that `usage import --rules` on that session reads the rule `live` after the compaction.
  Open on 2026-12-07: the hook block for `restore-location-handoff` is printed for the owner, and the hook command answered a hand-fed `compact` event against the everyday listener. The merge into Claude Code's settings and the `/compact` round are the owner's.
  Done 2026-12-08 on the owner's word ("Run the compact round"), on Claude Code 2.1.339, in a print-mode chat and an interactive terminal chat reading the everyday store: both pass ([receipt](../../../docs/validation.md#a-pinned-task-comes-back-after-a-real-claude-code-compaction--2026-12-08)). The hook was passed with `--settings` for each process and a script typed the messages, so the owner's settings still hold no hook.
- [x] 4.8 Only after 4.7 passes, change the claude-code capability note from `not yet observed` to the observed Claude Code version, and update its test ([redeliver-after-compaction tasks](../redeliver-after-compaction/tasks.md) 5.4).

## 5. Receipt

- [ ] 5.1 Add one dated section to `docs/validation.md`: commit, toolchains, `GATE` lines, totals, log digests, the chain's table, the four byte figures, the copy's path and digest, the before-and-after read-back, the Claude Code version and both hook rounds, and "Not done". Add one status line to `docs/resume-context-ecosystem.md`. Verify `node scripts/check-links.mjs`.

  Written 2026-12-07 without the Claude Code version and hook rounds, which wait for 4.7; this task stays open until then.

## Workflow follow-up

- Archive this change and the batch's changes only after 5.1.
- Stop at that receipt. The paid pilot (003 T006), Developer ID signing, the 0.2.0 release and Drive's use of the card are outside this change.
