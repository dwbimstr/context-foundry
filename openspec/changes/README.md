# Proposed changes, ranked

**The owner reopened Foundry work on December 31, 2026**, to be done as small iterations.
[Iterations from 2026-12-31](#iterations-from-2026-12-31) is the only list of next steps. Work had
stopped on December 26; the [current status](../../docs/resume-context-ecosystem.md#current-status)
says why. Those test results stand for the setups they tested. Better edits is still not a claim;
lower cost is one only for row 3, in the setting its benchmark tested.

## Iterations from 2026-12-31

One at a time. Each has its fail line written first and needs the owner's yes before code. Both start
from where Foundry's extra $0.426 went in the [joint test](../../docs/validation.md#the-joint-test-on-odoo-misses-both-pass-lines--2026-12-26).

| # | Iteration | Could save, at most | State |
|---|---|---|---|
| 1 | [send-instructions-once](send-instructions-once/proposal.md): Claude Code gets the guidance from one place | About $0.04 | [Built, all three lines passed](../../docs/validation.md#claude-code-gets-the-guidance-once--2026-12-31). [Installed 2027-01-01](../../docs/validation.md#everyday-install-of-the-coding-agent-profile--2027-01-01) |
| 2 | [rules-at-first-read](rules-at-first-read/proposal.md): a saved rule and its callers appear when the agent first reads the code; nearly all other text goes; a small decision lookup | Nothing, where decisions sit in one tidy file | [Closed 2026-12-31](../../docs/validation.md#a-hint-at-the-first-read-saves-no-searching--2026-12-31). Its first step, a 16-run test without product code, met two of its four stop lines |
| 3 | [coding-agent-profile](coding-agent-profile/proposal.md): a small tool set for Claude Code, one hook that names a rule once, decision lookup by code, a smaller `context` | Measured: 0.761 times the cost of plain Claude Code in a large codebase with many written decisions | Built. [Benchmark](../../docs/validation.md#in-a-large-codebase-the-coding-agent-profile-costs-less-but-isnt-shown-to-be-right-more-often--2027-01-01): the cost line passed, the correctness line didn't. [On the everyday server](../../docs/validation.md#everyday-install-of-the-coding-agent-profile--2027-01-01); no project switched to it |

The owner set aside the first list's other three ideas on December 31, because together they could only
trim Foundry's extra text. The edit hook repeating itself and going missing are now part of row 2. A smaller
`context` reply (at most $0.103, all from one job) isn't planned.

**Only row 3 shows that Foundry costs less**, and [only in one setting](../../docs/validation.md#in-a-large-codebase-the-coding-agent-profile-costs-less-but-isnt-shown-to-be-right-more-often--2027-01-01): a large codebase with many
written decisions. For the joint test's jobs, the estimate was 1.01 times plain even with everything Foundry adds made
free, assuming the agent behaves the same. Row 2 found no change in behavior with one tidy decisions file. In row 3's
benchmark the agent did search far less.
A new claim needs a new locked test on fresh jobs, with pass lines the owner agrees first.

## The earlier record

The rest of this page is kept as a dated record. All ten changes in the ranked table are built and
were on `main` by 2026-12-07. Some later proposals were closed, left unfinished or never
built; their sections say which. Words such as "waiting", "not installed" and "left to
do" below were true on the date of their section.

The ranking was made on 2026-12-04 for the owner's goal at the time: the best
code-context and memory tool for a person in ChatGPT, Claude Code or a command line,
which also works for cloud agent factories. It weighed value shown on a real chain, spend
(all ten needed none), size, risk to existing guards and owner decisions. When values were
close, the change the others depended on came first. It was an in-session self-review at
`4128b78`, before anything was built. Sizes are the proposals' estimates.

## Ranked table

| # | Change | What a user sees | Size | Owner decision | First check |
|---|---|---|---|---|---|
| 1 | [name-what-was-left-out](name-what-was-left-out/proposal.md) | Bounded reads say what they cut: short requirements arrive whole, a third match is named, `render`, `gov:` and `diff_impact` say which bound fired | Small-medium, about 120-200 lines | None | Extend `ordinary_discovery_delivers_short_conditions_and_marks_long_excerpts`: a two-sentence constraint is quoted whole |
| 2 | [measure-at-the-host](measure-at-the-host/proposal.md) | Whole-chat tokens and operator turns for the two real desktop chats; a Claude Code usage import; whether a saved rule reached the agent after compaction | Medium, about 450 lines; step 1 is no code | None (one judgment call on unreadable sub-agent files) | Task 1.1: run the existing Codex import on the 11-read desktop chat record |
| 3 | [status-states-capabilities](status-states-capabilities/proposal.md) | `status` says what the owner offers and why memory is off; `doctor` says which layer failed, with a fix; a test catches unrouted operations | Small, about 150-250 lines | Route or keep schema-only seven operations; may `doctor` read a named host file | `status_capabilities_agree_with_the_tool_list` |
| 4 | [what-survives-a-correction](what-survives-a-correction/proposal.md) | After a correction, one paged `change_brief` gives each feature an action, its reasons and the supports that still stand, plus the archive guard's facts for a named copy; the render and save parts moved to [render-dependency-status](render-dependency-status/proposal.md), scheduled after this change's receipt | Medium | Seven gates, listed in its [tasks](what-survives-a-correction/tasks.md#owner-gates) | `editorial_brief_reports_three_features_and_keeps_billing_out` (passes today), then `change_brief_refers_to_an_earlier_claim_instead_of_requoting_it` |
| 5 | [capture-exchange-identity](capture-exchange-identity/proposal.md) | Captures keep turn, speaker role and what they answer; questions close as answered, declined or abandoned; a lost reply can be retried safely | Small-medium, about 200-350 lines | None. Built on `experimental/store-format-batch` ([receipt](../../docs/validation.md#captured-turns-keep-their-identity-speaker-and-answer--2026-12-05)); reaches `main` and the everyday owner with the batch | `exchange_turns_keep_identical_replies_apart_and_retries_single` |
| 6 | [guard-durable-memory-content](guard-durable-memory-content/proposal.md) | A pasted credential is refused at save, hidden characters are flagged, and an owner can serve memory read-only | Medium, one new module of about 200 lines plus hooks | None. The owner confirmed the four defaults on 2026-12-05. Merged to `main` on 2026-12-06 ([receipt](../../docs/validation.md#memory-and-notebook-writes-refuse-credentials--2026-12-06)); not installed on the everyday owner | `credential_shaped_values_are_refused_and_use_no_revision` |
| 7 | [redeliver-after-compaction](redeliver-after-compaction/proposal.md) | After a Claude Code compaction or resume, the pinned task's view comes back before the next turn; folded rows say what their summary dropped | Medium, about 300-450 lines | None. The owner confirmed the three defaults on 2026-12-06. Built on the batch branch at `ee7ec02`; no Claude Code chat has run the hook yet | Extend the fold lifecycle test with `original_bytes` and `summary_author` |
| 8 | [comment-only-link-changes](comment-only-link-changes/proposal.md) | A comment or whitespace edit inside linked Rust code reads `comment_only` with the new handle, and one `reconfirm_link` renews it | Medium, mostly `src/task_context.rs` | Option A is what the change builds and needs no decision; B needs the owner. Built 2026-12-06 | `comment_only_links_follow_unchanged_code` |
| 9 | [portable-decision-card](portable-decision-card/proposal.md) | One rule and its code bytes as a small self-checking file a worker can verify against Git; `recheck_card` says what moved | Small, about 200-300 lines | Milestone choice 1: command line only, or also the terminal's shared route. Built after row 8, on the batch branch | Unit test `a_fixed_card_has_a_pinned_digest` |
| 10 | [record-decision-outcomes](record-decision-outcomes/proposal.md) | A rule shows whether someone checked its code and the result: passed, failed, inconclusive or needs review | Small, about 250-350 lines | Built 2026-12-07, merged to `main` as `2123383` and installed on the everyday owner the same day (owner: annotate only, any attributed caller). Open: another model or chat host reading the field | `recorded_outcomes_annotate_rules_and_go_stale_with_the_checked_code` |

An eleventh change, [render-dependency-status](render-dependency-status/proposal.md), was split from row 4 on 2026-12-04. It is not ranked; it starts after row 4's receipt (its gate R1).

A twelfth change, [install-rule-continuity-batch](install-rule-continuity-batch/proposal.md), was added on 2026-12-06. It is not ranked: it comes last, because it installs what the batch's changes build.

Two more were added on 2026-12-09 after the million-file run: [find-described-code](find-described-code/proposal.md) and [decision-lookup-leads-to-code](decision-lookup-leads-to-code/proposal.md). The second was built on 2026-12-12; the [section below](#milestone-2026-12-09-find-it-in-a-million-file-checkout) places them.

Three more came from the branch `experimental/cheaper-than-plain-tools` and are on `main` since [pull request 97](https://github.com/dwbimstr/context-foundry/pull/97): [cheaper-than-plain-tools](cheaper-than-plain-tools/proposal.md) (2026-12-11; measured to its stop check, then closed), [rules-check-themselves](rules-check-themselves/proposal.md) (2026-12-12; its test ran and met its stop line, then closed by the owner, nothing built) and [priced-place-map](priced-place-map/proposal.md) (2026-12-12; proposed, not built, waiting for the owner's go). The [section below](#milestone-2026-12-12-the-endpoint-study-and-the-novelty-study) places them.

Why this order:
- 1 to 3 need no store format change and no owner choice that blocks building. They
  touch every host's read path or the measurement every later claim needs.
- 4 changes no stored data. 5 is valuable to factories but is one-way for the store and
  changes one documented refusal.
- 6 to 10 each wait on an owner choice or a one-way store step. 7 is high value for
  Claude Code users but should follow 2, which can show whether rules survive compaction.
  9 and 10 have the least shown value so far; 10 needs the owner to pick the slice first.

## Owner decisions, 2026-12-04

The owner answered the two blockers below: "raise the cap, batch the store upgrades".

- **Catalog cap raised.** The `task_context` entry may now serialize to fewer than
  20,000 bytes (was 15,000; the new figure was chosen in session). Conflict 1 no longer
  blocks schema growth.
- **One-way store steps are batched.** capture-exchange-identity,
  record-decision-outcomes, redeliver-after-compaction and comment-only-link-changes
  land on one branch and reach the everyday owner in one backup and one install
  (conflict 7).
  The branch is `experimental/store-format-batch`. capture-exchange-identity is built
  on it ([receipt](../../docs/validation.md#captured-turns-keep-their-identity-speaker-and-answer--2026-12-05)),
  and so are redeliver-after-compaction, comment-only-link-changes and
  portable-decision-card (all 2026-12-06). The batch ran as one chain on a throwaway
  store the same day ([receipt](../../docs/validation.md#the-rule-continuity-batch-runs-as-one-chain--2026-12-06)).
  record-decision-outcomes has its stored shape in the batch since 2026-12-07
  (milestone choice 4); its operation and reads were built the same day on
  `experimental/record-decision-outcomes` and are not in the installed build. The batch reached the everyday
  owner in one backup and one install on 2026-12-07
  ([receipt](../../docs/validation.md#the-rule-continuity-batch-on-the-everyday-project-owner--2026-12-07)).

## Milestone, 2026-12-06: a rule stays connected to its code

The owner sent a milestone document on 2026-12-06 (`NEXT-MILESTONE.md`, kept with the
research library outside Git) and asked that every evolution in it be planned here
before anything more is built. Its goal: in a large local repository, a person or an
agent recovers the exact decision and who agreed to it, keeps seeing the rule on the
code it governs after a comment or formatting edit, gets the pinned task back after a
compaction, and can hand one self-checking rule to a command-line check or a factory
worker. All of it reaches the everyday store in one backup and one install.

### Every evolution and the change that owns it

| Evolution in the milestone document | Owning change | State on 2026-12-06 | Left to do |
|---|---|---|---|
| Keep who agreed and what was answered ("Keep that one") | [capture-exchange-identity](capture-exchange-identity/proposal.md) | Built on the batch branch, 17 of 17 tasks. `main` is merged in at `e0fa1a8`; a retried write is content-checked before it is answered | Ships with the batch |
| A comment or formatting edit keeps the rule's quote on its code | [comment-only-link-changes](comment-only-link-changes/proposal.md) | Built 2026-12-06 at `a07c173`; gates and replay pass ([receipt](../../docs/validation.md#a-comment-edit-keeps-a-rule-on-its-code--2026-12-06)). Not installed | Installs with the batch |
| The pinned task returns after compaction; a fold names what it dropped; a lead is not a decision | [redeliver-after-compaction](redeliver-after-compaction/proposal.md) | Built at `ee7ec02`, self-reviewed with 49 mutations. A real Claude Code 2.1.339 chat showed both rounds on 2026-12-08 ([receipt](../../docs/validation.md#a-pinned-task-comes-back-after-a-real-claude-code-compaction--2026-12-08)) | [Terminal resume and edit observed](../../docs/validation.md#a-resumed-claude-code-edit-preserves-historical-receipts--2026-12-08). [Automatic compaction and edit observed](../../docs/validation.md#a-claude-code-edit-follows-a-correction-after-automatic-compaction--2026-12-08). A Claude desktop-app chat remains open. |
| One rule as a self-checking card, rechecked before use | [portable-decision-card](portable-decision-card/proposal.md) | Built 2026-12-06 at `32f64bc`; gates and replay pass ([receipt](../../docs/validation.md#one-rule-as-a-card-a-worker-can-check--2026-12-06)). Choice 1 built as A after its header check held. Not installed | Installs with the batch; no consumer uses a card yet |
| Whether a rule's code was checked, and the result | [record-decision-outcomes](record-decision-outcomes/proposal.md) | Built 2026-12-07 ([receipt](../../docs/validation.md#a-rule-shows-what-a-check-reported-about-its-code--2026-12-07)): `record_outcome` saves a caller's report and lookups and `gov:` rows show the latest as `check_outcome`. Read so far only by two subagents of the building session | Merged 2026-12-07 as `2123383` and installed on the everyday owner ([receipt](../../docs/validation.md#outcome-recording-on-the-everyday-project-owner--2026-12-07)). One real report recorded on the owner's word and read by two fresh subagents as a caller's report. Five more read a failed, a stale and a passed report on a throwaway store ([receipt](../../docs/validation.md#fresh-readers-on-a-failed-and-a-stale-check-report--2026-12-07)). A no-report control found the same defects by reading the source; with source barred, only readers shown the failed report warned. Open: another model or chat host, and open source too large to judge by reading |
| Terminal reads fail with a clear reason; the everyday server advertises itself; one backup and one install; the pieces proven together first | [install-rule-continuity-batch](install-rule-continuity-batch/proposal.md) | Groups 1 to 3 built 2026-12-06 at `7a3032d`: the clear error, a 27-row chain on a throwaway store and the gates ([receipt](../../docs/validation.md#the-rule-continuity-batch-runs-as-one-chain--2026-12-06)). Merged as `08f021a` and installed on the everyday owner 2026-12-07 ([receipt](../../docs/validation.md#the-rule-continuity-batch-on-the-everyday-project-owner--2026-12-07)) | The `/compact` round passed on 2026-12-08 and the note names the version ([receipt](../../docs/validation.md#a-pinned-task-comes-back-after-a-real-claude-code-compaction--2026-12-08)). The hook is now enabled in the operator's local project settings ([terminal resume](../../docs/validation.md#a-resumed-claude-code-edit-preserves-historical-receipts--2026-12-08)) |
| The six uncommitted research files in the main checkout | No change: they alter no behavior | Copied outside Git 2026-12-26; the originals are untouched. `main` cites one of them as untracked | Nothing; choice 5 is answered |

Outside this milestone and still open: [render-dependency-status](render-dependency-status/tasks.md)
group 3 (`possible_conflicts`, gate R2), [status-states-capabilities](status-states-capabilities/tasks.md)
task 2.3, Drive's use of a card (another repository), the paid pilot (003 T006),
Developer ID signing and the 0.2.0 release.

### Build order

1. comment-only-link-changes, on `experimental/store-format-batch`. Built 2026-12-06.
2. portable-decision-card, on the same branch, because its recheck reports `comment_only`.
   Built 2026-12-06.
3. record-decision-outcomes group 0, only if the owner picks that answer to choice 4.
   Picked and built 2026-12-07.
4. install-rule-continuity-batch groups 1 to 3: the clear error, the chain on a
   disposable store, the gates and one pull request to `main`. Built 2026-12-06;
   [dwbimstr/context-foundry#84](https://github.com/dwbimstr/context-foundry/pull/84) was merged on
   the owner's word on 2026-12-07.
5. install-rule-continuity-batch group 4, with the owner present, then its receipt.
   The milestone stops at that receipt. Installed 2026-12-07; the Claude Code
   compaction round (tasks 4.7 and 4.8) passed on 2026-12-08.

The Claude Code check for redeliver-after-compaction (its task 5.3) ran the same
day on a throwaway store ([receipt](../../docs/validation.md#a-pinned-task-comes-back-after-a-real-claude-code-compaction--2026-12-08)).

### Choices that are the owner's

| # | Choice | Milestone document recommends | Note from this session |
|---|---|---|---|
| 1 | May a card be taken through the terminal's shared route while the server holds the store, still refused for chat tools? | Yes | The terminal and the chat hosts present the same bearer, so the server needs another way to tell them apart. The plan uses a request header and first proves the server can see it ([design](portable-decision-card/design.md#milestone-alignment-2026-12-06)); if it cannot, the card stays command-line only |
| 2 | Does a comment-only link stay stale until one explicit re-confirmation (A), or count as fresh (B)? | A | A is what the change builds and keeps every guard. Only B needs a decision |
| 3 | redeliver-after-compaction's three defaults | Confirm | Answered by the owner on 2026-12-06 ("Yes, build it"); built |
| 4 | Is record-decision-outcomes in the single install? | Leave it out | Leaving it out reverses part of the saved 2026-12-04 decision. Recommended here: admit only its stored shape now ([tasks](record-decision-outcomes/tasks.md) group 0), so the later operation needs no second one-way step |
| 5 | The six uncommitted research files | **Answered 2026-12-26: none of them goes on `main`.** Research stays out of the public repository (owner: "none of our research need to be part of public repo"). Copies are in a private folder on the owner's Mac | Closed. Design notes already here keep their paper and source citations |

Owner, 2026-12-06: "accept all recommended choices and build next". Recorded as:

- **Choice 1: yes.** A card may be taken through the terminal's shared route and stays
  refused for chat tools, on the condition in the note above: the header check in
  [portable-decision-card tasks](portable-decision-card/tasks.md) 2.5 has to pass first.
- **Choice 2: A.** A comment-only link stays stale until one explicit re-confirmation.
- **Choice 4: admit the stored shape now.** On 2026-12-06 the answer did not say
  which of the row's two recommendations it accepted. Owner, 2026-12-07: "yes, add the
  decision-outcomes stored shape to this batch before the install, as you recommended".
  [record-decision-outcomes tasks](record-decision-outcomes/tasks.md) group 0 is built
  on the batch branch; the operation that writes a record is a later build and needs no
  second one-way step.
- **Choice 5: not acted on.** The files are another writer's and uncommitted. Landing
  any of them still waits for the owner to read them and say so.

### Where the milestone document was a day behind

It was written from `origin/main` and the pushed batch branch. Three things it lists as
to do were already done in the working tree:

- The batch branch already holds `main` (a merge at `e0fa1a8`, not a rebase; this
  repository never force-pushes).
- redeliver-after-compaction was built after the owner confirmed its defaults.
- Its finding that the everyday server runs without `--advertise-owner` is correct, and
  it changed the plan: every terminal read through that server fails with the operating
  system's "No such file or directory". The hook now names the cause, and
  install-rule-continuity-batch makes every shared read do the same.

## Milestone, 2026-12-09: find it in a million-file checkout

The owner sent the report of the million-file formatter run on 2026-12-09 and asked for
the work to be checked, for what is left, and for a needle-in-the-haystack test. The
check and the test are in one
[receipt](../../docs/validation.md#needle-lookups-in-the-million-file-checkout--2026-12-09).
Every evolution in the report, and each one the test added, has a place here:

| Evolution | Planned in | State |
|---|---|---|
| The watcher refreshes an edited file the walk already visited, one source step in eight | [spec 001](../../specs/001-source-state-recovery/spec.md), edited in place on `codex/million-file-workflow` | Built on that branch (`f5bd16c`) and merged to `main` on 2026-12-17 with its original commits ([receipt](../../docs/validation.md#codexs-unmerged-december-8-and-9-work-brought-onto-main--2026-12-17)). Its three changed tests pass. A second file edited at the same moment waits for its own turn; the run's record shows the maintenance note still at its old revision when the watcher was stopped. |
| Read-only guidance tells the agent to re-read changed code and callers before resuming an edit | The `guard-durable-memory-content` delta on the same branch | Built there; merged to `main` on 2026-12-17. In the matched pair the agent still saw the changed caller after its first write. |
| Once the rule is found, go straight to the guard and its callers before the first write, for fewer whole-task tokens | [decision-lookup-leads-to-code](decision-lookup-leads-to-code/proposal.md) | Step 1 ran on 2026-12-12 ([receipt](../../docs/validation.md#a-linked-decision-on-the-million-file-task--2026-12-12)): the link was used, whole input fell from 746,061 to 470,675 tokens in one run, and the changed caller was still read only after the first write. Group 2 was built the same day ([receipt](../../docs/validation.md#callers-on-a-found-rule--2026-12-12)): the reply names the callers, and in one rerun the agent still read the changed caller only after its first write, 6 of 7 checks passed and whole input was 532,194. |
| A function described in words is found as reliably as one asked for by name | [find-described-code](find-described-code/proposal.md) | Proposed. It changes a saved ranking requirement, so it waits for the owner's choice; part 2 needs the frozen G2 run. |
| The whole 1,136,313-file checkout indexed and searched | No change | Unverified. The unfiltered index stopped at 405,630 sources and 9.5 GB when 20 GB of disk was left. At the two measured sizes per source (23 KB and 32 KB) the whole checkout needs about 27 to 36 GB for the store alone. |

Order: decision-lookup-leads-to-code step 1 first, because it costs one rerun and tells
whether a saved link alone fixes the task that prompted this (run on 2026-12-12: it does
not; the caller was still missed). find-described-code part 1
next: it is the largest measured gap and touches `search` only. Parts 2 and 3 and the
caller list follow their gates.

## Milestone, 2026-12-12: the endpoint study and the novelty study

The owner pasted two documents on 2026-12-12: the endpoint study ("where it stands and
where to stop", 2026-12-11, read from `main` at `9caf988`) and the full record of the
novelty study ("three ideas that would make it new", 2026-12-11). Both were written
before the cost program was measured and closed. Every evolution in them has a place
below. Nothing in this section is a go: the novelty study's own rule is that none of its
ideas starts, no place-map test runs and nothing on its cut list is removed until the
owner says so.

### The endpoint study

| Evolution | Owning change | State on 2026-12-12 | Left to do |
|---|---|---|---|
| M0: freeze the benchmark and measure the cost ratio on a store of 50,000 or more files | [cheaper-than-plain-tools](cheaper-than-plain-tools/tasks.md) M0 | Measured 2026-12-11 on rust-lang/rust (60,739 sources), ten tasks, one run each: 1.20 times plain tools ([receipt](../../docs/validation.md#foundry-beside-plain-tools-on-a-60739-source-repository--2026-12-11)). The study asked for 6 tasks on the 52,407-source store | Nothing |
| M0: a per-request cost ledger | The same change | Not built. The runner records tokens and cost per chat, and the receipts price a chat's first request apart | Unplanned |
| M1: one or two tools, a small catalog that stays byte-stable | The same change, M1 | Built on the branch as `--tools`; 0.99 times ([receipt](../../docs/validation.md#a-small-catalog-loaded-up-front--2026-12-11)). Kept only on the old branch; removed 2026-12-16 (owner, "Remove them") | Nothing |
| M2: one call returns the code, its callers, its tests and its rule; unsure results come back as a short list | The same change, M2 | Built on the branch as `find`; 1.05 times on single-question chats ([receipt](../../docs/validation.md#one-find-call-beside-plain-tools--2026-12-11)). Kept only on the old branch; removed 2026-12-16 (owner, "Remove them") | Nothing |
| M2: rules carry links to their code | [decision-lookup-leads-to-code](decision-lookup-leads-to-code/proposal.md) | 7 of 7 tasks done on 2026-12-12. A found rule names its callers or says `unlinked`. The one rerun did not improve: caller read after the first write, 6 of 7 checks, 532,194 tokens against 470,675 | Keep or revert is the owner's call; not merged |
| M2: plain-sentence search parts 2 and 3 | [find-described-code](find-described-code/proposal.md) | Merged ([receipt](../../docs/validation.md#capitalized-words-and-go-receivers--2026-12-11)) and running on the everyday owner | Nothing |
| The stop-or-continue point after M2 | cheaper-than-plain-tools | Reached and failed. Owner, 2026-12-11: "Yes, close it" | Nothing |
| On a failed stop check, "position Foundry as the decision-memory layer, sold on correctness after corrections, not on price" | No change: wording in `README.md` and `docs/roadmap.md` | Not done | Owner choice 3 |
| M3 replace grep, M4 no context fatigue, M5 the full benchmark (three repositories, 30 tasks, 60 pairs, late-session probes) | cheaper-than-plain-tools M3 to M5 | Closed, not built. One repository and ten tasks are frozen | Only if the owner reopens the program |
| The paused list (gateway, owned learning, generated briefs, local judges, decision cards, outcome recording, the full million-file index) | No change | No decision recorded. Nothing on the list has been worked on since | Owner choice 4 covers the same items |
| The accuracy and fatigue margins | cheaper-than-plain-tools | Not confirmed. They only matter if M5 runs | With a reopening |
| Stable release after signed semantic search, or after M5 | No change | The 2026-11-06 decision stands (owner, 2026-12-13: "Run choice 7"). [Release checklist](../../docs/release.md) | Nothing here. The release itself still waits on 003 T006 and signing |

### The novelty study

| Evolution | Owning change | State on 2026-12-12 | Left to do |
|---|---|---|---|
| Idea 1: a scope line on every reply, a competence table, certified absence only where planted probes pass | cheaper-than-plain-tools [section C](cheaper-than-plain-tools/tasks.md) | Built on the branch and tested once (owner, 2026-12-12: "Yes, test idea 1"). No false certified absence on 20 planted callers. Searches after a certified reply did not fall, so the pass line failed ([receipt](../../docs/validation.md#certified-answers-on-find--2026-12-12)) | Nothing; removed 2026-12-16 (owner, "Remove them") |
| Idea 1: a third answer, "outside competence", that names the grep to run | The same section | Partly: an unsupported language reads `complete:false` with the reason. No grep is named | Unplanned; follows choice 5 |
| Idea 1: a five-line reply shape; up to 8 questions in one `find` call; a competence row from compiler references | No change | Not built. The one row is lexical | Unplanned |
| Idea 2: a rule is one line with anchors, a check and a separate rationale; it is served without a recheck until an anchor changes | [rules-check-themselves](rules-check-themselves/proposal.md), over the installed [rule-code-links](../specs/rule-code-links/spec.md) | Anchors, fresh and stale links, no advice from a stale rule and explicit re-confirmation are installed. The study's test ran on 2026-12-12 and met its stop line ([receipt](../../docs/validation.md#rules-that-check-themselves--2026-12-12)). The owner closed the change the same day ("Yes, end it"); a stored check will not be built under it | Closed |
| Idea 2: a rule with no anchor is not served | rules-check-themselves, closed | Today an unlinked decision is quoted, and that stays. [decision-lookup-leads-to-code](decision-lookup-leads-to-code/proposal.md) marks it `"code": "unlinked"` since 2026-12-12 | Closed; the mark is built |
| Idea 2: promotion only after the check passes and independent sources agree; never automatic | rules-check-themselves, and the installed guard "Nothing re-confirms a link automatically" | The guard holds. Promotion by check is not built | Closed with the change |
| Idea 2: one record shared with Gapline | rules-check-themselves, closed | Not decided: it waits for the Gapline study, and would need a new change | Owner choice 8 |
| Idea 3: a byte-stable map of 20 to 40 places in the cached prefix, built from git co-change and finished tasks, each place priced | [priced-place-map](priced-place-map/proposal.md) | Proposed, not built. Nothing reads git history today. The preregistration is unsigned | Owner choice 2 |
| Foundry advises and never decides; two model-visible tools; capabilities earned by probes | Installed guards, and `--tools` on the old branch | Holds for rules. The two-tool surface exists only on the old branch. The planted-caller probe is the one capability probe | Nothing new |
| The cut list: owned learning, generated knowledge, the model gateway, local judges and decision cards, all tools but two, rule rationale in replies, notebook rereads, the full million-file index, leftover Laya references | No change | Nothing removed. Of these, `src/learning` is about 9,400 lines, `src/gateway` 4,200 and `src/knowledge` 3,500 | Owner choice 4 |
| What other projects can share (a cache-priced cost ledger, prefix-stability rules, a small search worker, a place-predicting model, a factory's task trails) | The ledger: cheaper-than-plain-tools M0. The stability rules: priced-place-map. The rest: no change | Not built | Unplanned |
| First-week tests | Days 1 and 2: section C, run. Days 3 and 4: rules-check-themselves group 1. Day 5 on: priced-place-map group 1 | Two run (days 1 and 2 failed the pass line; days 3 and 4 met the stop line), one waiting | Owner choice 2 |

### Where the documents were behind

Checked against the repository on 2026-12-12.

- Plain-sentence search and its parts 2 and 3 are merged and run on the everyday owner. Both documents say they are not installed.
- M0 to M2 are measured and the program is closed. Both documents plan them.
- The endpoint study says the hook that brings a pinned task back after a compaction is in nobody's settings, and the handoff's 2026-12-08 paragraph still says so. A project-local Claude hook has been installed since 2026-12-09, and on 2026-12-12 the desktop-app session that wrote this section received a pinned task from it after a compaction and again after a resume. That is one session's observation, not a receipt.
- The novelty study expects a certified reply to halve repeat searches. In the M2 chats one search in sixteen repeated a card's own search; the rest looked for something a caller list does not hold.
- `codex/million-file-workflow` was merged to `main` on 2026-12-17. Still true: nothing mines git co-change.

### Choices that are the owner's

| # | Choice | Recommended here | Why |
|---|---|---|---|
| 1 | Start the test of idea 2 ([rules-check-themselves](rules-check-themselves/tasks.md) group 1)? **Answered 2026-12-12: "Yes, start it". It ran: stop line met (no check for 10 of 18 rules); on the 8 with a check, 10 of 10 breaks and 1 of 10 neutral changes flagged. Asked whether the stop line ends the idea, the owner answered "Yes, end it": the change is closed** | Yes | No product code, no paid model runs, and it measures what is already installed. It is also the half of the product the endpoint study says to lead with after a failed stop check |
| 2 | Start the map experiment of idea 3 ([priced-place-map](priced-place-map/tasks.md) group 1)? | Not now | It reopens closed cost work after three measurements near 1.0 and one failed test, and its preregistration is unsigned |
| 3 | Reword `README.md` and `docs/roadmap.md` to lead with decision memory, not price? | Yes | The endpoint study's own rule for a failed stop check. Documents only |
| 4 | Remove the cut list's code, or keep it switched off? | Keep it switched off | Removal is one-way and touches active specs 010 and 013; take one item at a time, each on the owner's word |
| 5 | Merge `--tools`, `find` and the scope line to `main` as opt-in, or leave them on the branch? **Answered 2026-12-16: "Remove them".** They had reached `main` in [pull request 97](https://github.com/dwbimstr/context-foundry/pull/97) (merge `b4f9e0f`) without this recommendation being put to the owner first; the removal is its own pull request, and the code stays in `main`'s history at merge `b4f9e0f`; the branch `experimental/cheaper-than-plain-tools` was deleted on 2026-12-17 after each of its commits was matched on `main` | Leave them | No measured saving, three open faults in `find`, and the scope line's known holes |
| 6 | Run [decision-lookup-leads-to-code](decision-lookup-leads-to-code/tasks.md) step 1? **Answered 2026-12-12: "Run choice 6". It ran once: the link was used, the changed caller was still read only after the first write, 7 of 7 checks pass, whole input 470,675 against 746,061. Group 2 was then built on the owner's "Yes, build it"; its rerun got 6 of 7 checks and 532,194 tokens, with the caller still read after the first write** | Yes | One rerun, no product code, and it answers whether a link alone leads to the code |
| 7 | Stable release after signed semantic search, or on another gate? **Answered 2026-12-13: "Run choice 7", read as taking the answer recommended here. No document or code changed: the [release checklist](../../docs/release.md) already says it. Read the same day at `e25f25b`: 003 T006 is open and pilot v2 is unfunded; the Mac has no Developer ID signing identity, so no signed candidate, installed-artifact check or signed native acceptance has run; the six format numbers in the draft compatibility statement match the code; `Cargo.toml` is `0.1.0` until the release commit; the only tag is `v0.2.0-alpha.1`** | No change | The 2026-11-06 decision stands; M5 will not run |
| 8 | One expected-behavior record shared with Gapline, and who owns its format? | Wait | It needs the Gapline study |

Order, if the owner says go: choices 1, 6 and 7 are answered; choice 3 next;
choice 2 last and only with a signed preregistration.

## Milestone, 2026-12-13: the branch revisited

Owner, 2026-12-13: revisit what the commits on `experimental/cheaper-than-plain-tools`
were for, rebase first, then find a different approach that does not regress behavior.
The rebase, the purpose of each commit and the comparison with `main`'s build are in the
[receipt](../../docs/validation.md#the-branch-rebased-and-what-it-changes-by-default--2026-12-13).

| Evolution | Owning change | State on 2026-12-13 | Left to do |
|---|---|---|---|
| Rebase the branch onto `main` | No change | Done as `experimental/cheaper-than-plain-tools-rebased`: 26 commits, the same code. Merged to `main` 2026-12-16 as pull request 97 | Nothing |
| Know what the branch changes for a caller who asks for nothing new | [callers-arrive-at-the-edit](callers-arrive-at-the-edit/tasks.md) task 1.1 | Measured: 12 of 15 replies the same; only `find_decisions` differs, by the caller list | Nothing |
| A found rule's callers reach the agent without changing any default reply | callers-arrive-at-the-edit groups 1 to 3 | Group 1 done 2026-12-13: the hook's text reaches the model on Claude Code 2.1.340, the hook reads through a running owner, and five tests fail as intended ([receipt](../../docs/validation.md#the-edit-hooks-two-unknowns-and-its-failing-tests--2026-12-13)). Group 2 built 2026-12-15 in `851c614`: 15 of 15 default replies the same; all eight gates have passed ([receipt](../../docs/validation.md#the-edit-hook-built--2026-12-15)) | Group 3 ran once on 2026-12-16 and met its pass line: caller named with the first write, 7 of 7 checks, 393,156 tokens ([receipt](../../docs/validation.md#the-edit-hook-on-the-million-file-task--2026-12-16)). On `main` since 2026-12-16 ([pull request 97](https://github.com/dwbimstr/context-foundry/pull/97)). Installed on the owner's Mac 2026-12-17 ([receipt](../../docs/validation.md#everyday-install-of-the-edit-hook--2026-12-17)) |
| `--tools`, `find` and the completeness line | [cheaper-than-plain-tools](cheaper-than-plain-tools/tasks.md) | Removed from `main` 2026-12-16 (owner, "Remove them"); kept on the old branch | Nothing |

### Choices that are the owner's

| # | Choice | Recommended here | Why |
|---|---|---|---|
| 9 | Push the rebased branch under its new name? **Answered 2026-12-16: "Yes, push and open PR", then "Yes, merge"** ([pull request 97](https://github.com/dwbimstr/context-foundry/pull/97)) | Yes | It needs no force-push and leaves the pushed branch and its cited commit ids alone |
| 10 | Go ahead with callers-arrive-at-the-edit, starting with its two unknowns (tasks 1.2 and 1.3)? | **Answered 2026-12-13: "Yes, start".** Both unknowns hold | It removes the branch's one measured change to a default reply and tests the callers at the step the agent cannot skip |
| 11 | In that change, advise beside the edit, or hold the first edit until the callers are read? | Advise | Foundry advises and never decides, and a refused edit costs a request. Task 1.2 confirmed that advice arrives after the first edit was issued |
| 12 | Build group 2 as now planned: an unlisted `edit_advice` read on the owner, the hook printed only for a shared connection, and a rerun whose Foundry arm starts an advertised owner with its bridge? | **Answered 2026-12-15: "Yes, build", for the build only.** The rerun: "Yes, run it once", 2026-12-16 | Each follows from what tasks 1.2 and 1.3 measured. The rerun's server arrangement differs from the earlier runs and its record will say so |

## Milestone 2026-12-17: from decision to verified edit

Owner, 2026-12-17: "Make the full milestone the next goal and work through it, starting with P0."
The plan is [decision-to-edit-plan](../../docs/decision-to-edit-plan.md); the phases and their
checks are in [decision-to-verified-edit](decision-to-verified-edit/proposal.md).

| Phase | Evolution | Owning change | State on 2026-12-18 |
|---|---|---|---|
| P0 | A linked worktree gets advice checked against its own files | [checkout-aware-evidence](checkout-aware-evidence/proposal.md) | Accepted at its scope; merged in [pull request 100](https://github.com/dwbimstr/context-foundry/pull/100) and installed |
| P1 | A replayed exchange saves a clear choice once and asks about an ambiguous one | [decision-to-verified-edit](decision-to-verified-edit/tasks.md) on capture-exchange-identity | Executed through a real host in CP1: it asks about an untargeted reply, and Foundry now refuses a decision by nobody; choice 15 answered in the guidance |
| P2 | Foundry's evidence changes an edit in a matched pair of runs | decision-to-verified-edit | CP2: with a policy paragraph every case is at parity; no Foundry win, and no Foundry defect |
| P3 | An external check's result sits beside the rule and goes stale with the code | decision-to-verified-edit on record-decision-outcomes | Met on today's code; to repeat on CP2's candidate |
| P4 | A worker refuses a superseded card with Foundry closed | decision-to-verified-edit on portable-decision-card | Met as scoped: the worker reports, holds nothing (CP4) |

**Finish line, 2026-12-18.** Owner: "here is the finishline assesment - follow this through". The milestone is finished in [checkpoints CP0 to CP3](decision-to-verified-edit/proposal.md#finish-line-owner-2026-12-18) on the laptop, then CP4 for a factory consumer. Each is pushed when its check passes; merge and installation wait for the owner's word.

**Stopped, 2026-12-26.** The [joint test](../../docs/validation.md#the-joint-test-on-odoo-misses-both-pass-lines--2026-12-26) missed both pass lines, so by the rule the owner agreed before the runs, building stops and both claims (better edits, no extra cost) are dropped. No change on this page is a next step unless the owner says so. A [follow-up check](../../docs/validation.md#a-short-notice-meets-the-stop-line-without-foundry--2026-12-26) the same day met its stop line without Foundry, so Foundry work stops for good.

| # | Choice | Answer | Why |
|---|---|---|---|
| 14 | May the edit hook ask before a governed edit lands? | **Answered 2026-12-18: no, it stays advisory** (the adopted assessment) | Its requirement says it advises and never blocks. A conflict is resolved before the write in the client's ordinary conversation; guaranteed prevention is a host's or factory's write boundary |
| 15 | Does a correction that supersedes an answer keep its question answered? | **Answered 2026-12-18: keep the rule and say it in the guidance** (owner: "Say it in guidance") | A correction reopens the question unless it names it again, as `questions_close_as_answered_declined_or_abandoned_and_keep_identity_when_reworded` pins with "Signing is postponed.". The `supersedes` description and the tool guidance now say so; in a matched replay corrections named the question in 0 of 3 chats before and 3 of 3 after |

## The model worker that stopped unnoticed, 2026-12-17

| Evolution | Owning change | State on 2026-12-17 | Left to do |
|---|---|---|---|
| A harmless touch of the model file does not stop decision leads, and `status` names a model worker that stopped | [status-tells-when-the-model-stopped](status-tells-when-the-model-stopped/proposal.md) | Merged ([pull request 99](https://github.com/dwbimstr/context-foundry/pull/99)) and [running on the everyday owner](../../docs/validation.md#everyday-install-of-the-touched-model-file-fix--2026-12-17) | Nothing |

| # | Choice | Recommended here | Why |
|---|---|---|---|
| 13 | Build all three parts, only the status word and the log line, or nothing? **Answered 2026-12-17: "Yes, build all three"** | All three | The first part makes a saved rule precise about what counts as a changed file; changed bytes still stop the worker |

## Conflicts and dependencies found

1. **The `task_context` catalog cap blocks five changes.** `tests/task_context.rs`
   asserts the whole served tool, description plus schema, is under 15,000 bytes. The
   compact schema is 11,194 bytes (measured offline here), and
   [status-states-capabilities design](status-states-capabilities/design.md) puts the
   entry at about 14,990. Schema growth in
   [capture-exchange-identity tasks](capture-exchange-identity/tasks.md) 1.4,
   [record-decision-outcomes tasks](record-decision-outcomes/tasks.md) 1.5,
   [redeliver-after-compaction tasks](redeliver-after-compaction/tasks.md) 1.3 and 2.2, and
   `recheck_card` on MCP in [portable-decision-card](portable-decision-card/proposal.md)
   each expects that assertion to keep passing. None plans the bytes. The owner needs to
   choose between raising the cap and trimming text before the first of these lands.
2. **Routing test versus new operations.** status-states-capabilities adds a test that
   fails for any `op` the description does not name, unless it is on the unrouted list.
   `record_outcome` and `recheck_card` would each need description bytes (see 1) or an
   unrouted entry. If status-states lands first, each later change must add one; if it
   lands last, its list of seven is out of date.
3. **Two ways to report memory state in `status`.**
   [guard-durable-memory-content mcp-server delta](guard-durable-memory-content/specs/mcp-server/spec.md)
   adds a top-level `memory_access: "read_only"`.
   [status-states-capabilities mcp-server delta](status-states-capabilities/specs/mcp-server/spec.md)
   adds `capabilities.memory` with only `on` or `off`, and a scenario saying no other
   `status` key changes. A read-only owner would report memory `on` in one place and
   `read_only` in the other. Also, a read-only owner's `task_context` description names no
   write operation, so the routing test fails for that launch unless the write operations
   leave the enum too. Settle one field before building the second change.
4. **Handoff is extended by four changes.**
   [capture-exchange-identity task-notebook delta](capture-exchange-identity/specs/task-notebook/spec.md)
   adds `role`, `answers` and an identical retry that compares the decision, question and
   original. [redeliver-after-compaction task-notebook delta](redeliver-after-compaction/specs/task-notebook/spec.md)
   rewrites the handoff field list with `hypothesis` but without `role` or `answers`, and
   the retry rule does not mention a hypothesis.
   [render-dependency-status task-notebook delta](render-dependency-status/specs/task-notebook/spec.md)
   adds `possible_conflicts` to the handoff reply without saying what an `existing` retry
   returns (it could name its own saved decision as a lead). guard-durable-memory-content
   adds `content_flags` and a refusal. Whichever lands second must amend the others' text
   and the spec 008 handoff paragraph. The guard and capture-exchange-identity now agree
   (conflict 5). `hypothesis` is settled as built on 2026-12-06: the handoff field list
   names it beside `role` and `answers`, and an identical retry returns the same
   `hypothesis_entry_id`. `possible_conflicts` is still open here.
5. **Retry versus refusal on old captures.** capture-exchange-identity keeps "an exact
   retry returns `existing`". guard-durable-memory-content refuses a replay of a pre-guard
   capture that holds a credential. The guard's check runs first, so the guard's scenario
   wins. Settled on the batch branch on 2026-12-06: the
   [capture-exchange-identity task-notebook delta](capture-exchange-identity/specs/task-notebook/spec.md)
   now says a retried write is content-checked before it is answered, with a test for a
   retried turn. A retry of a write saved before the check existed is refused by the same
   order of steps; it has no test of its own.
6. **A new link word other changes do not know.** comment-only-link-changes modifies
   "Repeated, changed and unanchored bytes are named and never guessed" and adds
   `comment_only`. [portable-decision-card decision-recall delta](portable-decision-card/specs/decision-recall/spec.md)
   lists the link states a worker and `recheck_card` can reach, and
   [record-decision-outcomes rule-code-links delta](record-decision-outcomes/specs/rule-code-links/spec.md)
   lists the `bytes` details an outcome can show. Neither included `comment_only`.
   Settled in text on 2026-12-06: both deltas now name it, `recheck_card` reports it
   with the current handle, and an outcome over such code stays `needs_review`.
7. **Four one-way store steps.** capture-exchange-identity (entry fields),
   record-decision-outcomes (outcome list), redeliver-after-compaction (fold author) and
   comment-only-link-changes (code digest on the anchor) each make notebooks unreadable by
   an older binary. Batch them behind one store copy and one install on the everyday owner.
   [install-rule-continuity-batch](install-rule-continuity-batch/tasks.md) now owns that
   copy and install (group 4) and the single byte measurement conflict 8 asks for (2.4).
8. **Several changes grow the same bounded replies.** `render` grows in
   name-what-was-left-out (marker), render-dependency-status (status and disagreements),
   redeliver-after-compaction (three fields per folded row), capture-exchange-identity
   (role and question state) and comment-only-link-changes. The hook in
   redeliver-after-compaction reads `render` at 8,192 bytes, so each of these makes its
   "unverified" fallback more likely. `gov:` rows grow in record-decision-outcomes and
   comment-only-link-changes, which name-what-was-left-out's `token_limit` reason would
   expose. Measure bytes once after these land, not per change.
9. **Shared route allowlist.** portable-decision-card (adds `recheck_card`),
   redeliver-after-compaction (adds `session-hook`) and status-states-capabilities
   (refuses `--host-config`) all edit `shared_read` in `src/cli.rs` under different
   client-setup requirements. They are compatible; expect a merge edit.
10. **Dependencies.** redeliver-after-compaction's "not yet observed" note needs a replay;
    measure-at-the-host's `--rules` presence verdict is the cheap way to show it, and
    both planned replays use it
    ([redeliver-after-compaction tasks](redeliver-after-compaction/tasks.md) 5.3,
    [install-rule-continuity-batch tasks](install-rule-continuity-batch/tasks.md) 4.7).
    record-decision-outcomes and measure-at-the-host both separate "delivered" from
    "checked" (notebook record versus economics manifest) and use the same digest rule;
    they overlap in purpose, not in code. No two changes modify the same baseline
    requirement.

## Recommended first change

**name-what-was-left-out.** It is the only change that needs no owner decision, no store
format step and no schema bytes, so it can land before the catalog-cap choice and roll
back by installing the previous binary. Every host benefits at once: ChatGPT desktop,
Claude Code, the command line and a factory worker all read `find_decisions`, `render`,
`gov:` lines and `diff_impact`, and today those cut rules or skip evidence without saying
so. It is also upstream of the others. What-survives, redeliver, capture-exchange and
comment-only all grow `render`, and record-outcomes and comment-only grow `gov:` rows;
with this change in place, any budget those additions exceed is named instead of silent.
Its main risk, that delivering a requirement whole changes which candidates are chosen,
is checked by task 1.2 before anything else proceeds. Run measure-at-the-host's step 1
alongside it, since that step is no code, and ask the owner about the catalog cap
(conflict 1) before starting any change that adds schema.
