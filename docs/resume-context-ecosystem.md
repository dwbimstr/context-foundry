# Experimental ecosystem handoff

<a id="experimental-ecosystem-checkpoint--2026-10-11"></a>
<a id="current-status--2026-11-06"></a>

## Current status

**Work reopened, December 31.** The owner asked to "work through iterations from here on to improve context-foundry".
The [list of iterations](../openspec/changes/README.md#iterations-from-2026-12-31) has the order and state. The first,
[Claude Code gets the guidance once](validation.md#claude-code-gets-the-guidance-once--2026-12-31), is built and passed its lines, and was [installed 2027-01-01](validation.md#everyday-install-of-the-coding-agent-profile--2027-01-01). The second,
[rules at first read](../openspec/changes/rules-at-first-read/proposal.md), was [closed by its own first step](validation.md#a-hint-at-the-first-read-saves-no-searching--2026-12-31), a 16-run test without product code: with one tidy decisions file
the plain agent already found the rule at once. The third, the
[coding-agent profile](validation.md#the-coding-agent-profile-built-and-measured-offline--2027-01-01), is merged and on the everyday server. The owner kept this project on the full tool set; no project uses the profile yet. Its [benchmark](validation.md#in-a-large-codebase-the-coding-agent-profile-costs-less-but-isnt-shown-to-be-right-more-often--2027-01-01) allows one claim: in a large codebase with many written decisions it cost 0.761 times as much as plain Claude Code. It isn't shown to be right more often. The two test results below stand, for the setups they tested. The installed build is `e245d41`.

**Foundry work stopped for good, December 26.** With only a [short notice of changed files](validation.md#a-short-notice-meets-the-stop-line-without-foundry--2026-12-26)
and no Foundry, the plain agent got 3 of 4 right on the two jobs it had lost. That met the stop line the owner had locked
beforehand. It doesn't prove the notice works in general, and it is no reason to uninstall Foundry.

**Building stopped, December 26.** The [joint test on Odoo](validation.md#the-joint-test-on-odoo-misses-both-pass-lines--2026-12-26)
missed both pass lines the owner had locked beforehand: 4 of the 5 wins needed, from 2 of the 3 jobs needed, at 1.241
times the plain agent's cost against a limit of 1.0. Foundry was right in 16 of 16 runs and the plain agent in 12 of 16.
The agreed verdict is "Stop building and drop both claims." So Foundry is claimed neither to make edits right more often
nor to cost less, and nothing below is a next step unless the owner says so. The installed build was `3cbb9d1` then. CP5
stays on hold.

**Finish line, December 24.** The owner moved on to CP4 with CP3's 3.1 and 3.2 still open. Its Drive half
[met its line](validation.md#a-factory-consumer-holds-only-the-proposal-whose-rule-changed--2026-12-24) in the pack's own
test: a rule replaced during an offline run held only its own proposal, an unrelated one applied once, a duplicate
delivery wrote nothing and a refreshed run applied once (Drive `c56a975`, Foundry `3cbb9d1`). No Drive server ran the
pack. SwarmGT's real CLI and its labelled fallback were then [replayed](validation.md#swarmgts-real-cli-and-its-labelled-fallback--2026-12-24) (SwarmGT
`6f83398`), and the owner closed 4.1. SwarmGT does not hold work on a changed rule. It now
[drops and names code that changed after indexing](validation.md#swarmgt-drops-code-that-changed-after-indexing--2026-12-24) (`5bc1389`). CP5 stays on hold.
The owner then accepted CP3's 3.2 as transfer after its recorded lookups were
[replayed on the installed build](validation.md#the-editorial-lookups-on-the-installed-build-and-32-accepted-as-transfer--2026-12-24):
all six return the correction. Of CP3, only 3.1 stays open.
After a review of the six unchecked tasks the same day, the owner closed four ("Close those four"): 1.2 as met on its
wording, 2.3 and 2.6 as executed with no win, and 2.5 as not needed. So CP0 and CP1 are complete, and CP2 ends as parity
with its pass line unmet. 2.4 stays not met and 3.1 stays open, so the laptop goal is not met
([tasks](../openspec/changes/decision-to-verified-edit/tasks.md)). A plain question that shares only two words with a
saved decision can still be asked which feature it means; the owner kept that bar after
[simulated fixes](validation.md#why-a-plain-question-can-miss-a-saved-decision--2026-12-24) brought back more unrelated decisions or found nothing more.

**Finish line, December 21.** CP3 3.4 ran as a transfer trace and met nine of its ten locked lines
([receipt](validation.md#the-transfer-case--2026-12-21)):
- Claude Code compacted on its own, and its hooks re-delivered the current rule.
- Oughtline proved, pinned and gated the result, and rejected empty, missing, drifted and tampered checks.
- `needs_review` followed a changed checked file.
- ChatGPT read the same state from a disposable project, and the original binding was restored and verified.

On line 8, the post-reindex bytes label read `moved` instead of `changed`. The owner chose to fix it; the fix is
gated on `933010d` and reads `changed` on the same fixture ([receipt](validation.md#a-whole-checked-file-that-grew-reads-changed--2026-12-22)).
3.4 is accepted with the fix, merged in [pull request 119](https://github.com/dwbimstr/context-foundry/pull/119) and installed on the everyday owner as `8cdc66b` ([install](validation.md#everyday-install-of-the-whole-file-outcome-label--2026-12-22)).

**Finish line, December 20.** The everyday owner runs merge `a5b54cc`
([pull request 116](https://github.com/dwbimstr/context-foundry/pull/116),
[install](validation.md#everyday-install-of-outcome-binding--2026-12-20)), with outcome binding, the successor
link and `describe`'s labelled admission entry. Its 20 business reads match the previous build's, apart from that
intended `describe` change. CP2's [memory case](validation.md#the-memory-case--2026-12-20), which the owner agreed to
add, is parity: 10 of 10 chats passed in both arms, and each read Mina's dated correction in the decision file before
writing. So Foundry is not claimed to make the edit better, and the product decision is the owner's. CP1's explicit
save of ambiguous words [kept them as an observation](validation.md#saving-ambiguous-words-on-request--2026-12-20) in
4 of 4 chats, but 2 of 4 met the stricter line locked before the run. CP3's Editorial case stayed open
(owner: "Keep it open") until December 24. For 3.4, the owner authorized switching ChatGPT desktop to a fixture store and restoring it.

**Finish line, December 18.** The everyday owner ran merge `f55d782`
([pull request 111](https://github.com/dwbimstr/context-foundry/pull/111),
[install](validation.md#everyday-install-of-the-instruction-order-fix--2026-12-18)), which
includes CP1's code from [pull request 107](https://github.com/dwbimstr/context-foundry/pull/107). The owner adopted the finish-line assessment ("follow this
through"): finish the laptop decision-to-verified-edit milestone in
[checkpoints CP0 to CP3](../openspec/changes/decision-to-verified-edit/proposal.md#finish-line-owner-2026-12-18),
with the edit hook kept advisory. CP0 is on `main`
([pull request 106](https://github.com/dwbimstr/context-foundry/pull/106)): the worker
timing tests measure the start first, and all eight gates passed. CP1 ran through a real
Claude Code host ([receipt](validation.md#ambiguous-choices-through-a-real-host--2026-12-18)):
it asks about an untargeted reply, Foundry now refuses a decision by nobody, and the
catch-up question was answered after a restart; a correction now names its question again,
as the guidance says on the owner's choice 15. CP2 ran matched Claude Code arms
([receipt](validation.md#the-decision-before-the-write--2026-12-18)). With one project
policy, both arms asked before P2's conflicting edit. On the within-band duplicate fix,
Foundry passed 5 of 5 against 2 of 5, which is not significant. With
Mina's exception for one style, both arms first left that style split. One policy paragraph
fixed it in every arm. Interleaved, ordinary, Foundry and Foundry without its instructions
or lookup passed 5 or 6 of 6; the lookup-free arm still got the rule through `context`.
Foundry read about 1.9 times ordinary's input at equal correctness. First unmet outcome:
Foundry wins no matched case over a baseline that has the paragraph. The owner's
[next series](../openspec/changes/decision-to-verified-edit/proposal.md#next-series-owner-2026-12-18)
starts with the replacement saved after the code edit. That step is
[not met](validation.md#the-replacement-before-the-dependent-write--2026-12-18): Claude Code cut the
writable owner's instructions at 4,096 characters, and with the guidance moved inside the cut,
4 of 9 chats saved and read back before the edit. The instruction fix passed all eight
local gates on `ff7e3cf`. It is installed on the everyday owner, where a real Claude Code
chat now receives the whole decision guidance. CP3's restore case is
[not met](validation.md#the-restore-case--2026-12-20): with the connection still on the
original store, 4 of 4 chats edited from its draft although both location IDs were in front
of them, and the saved restore rule reached no chat. With the product's restore guard
served, both guard chats [stopped](validation.md#the-guarded-restore-case--2026-12-20) where
both plain chats edited, a lead at two runs per cell, partly because they misread
`describe`'s pinned admission entry as the copy's current decision. With that entry labelled
(`97d73c6`), the guard chats [edited](validation.md#the-guard-arm-on-the-labelled-build--2026-12-20)
from the original's draft as the plain chats did: the lead came from the misreading.
With one sentence in the notebooks `status` description (`bc951ad`, merged in [pull request 122](https://github.com/dwbimstr/context-foundry/pull/122) and
[installed](validation.md#everyday-install-of-the-status-stop-sentence--2026-12-22) as `d9af477`), both plain
mismatch chats [stopped](validation.md#a-status-line-that-stops-an-edit-from-another-stores-decisions--2026-12-22),
reported both locations and asked, where 0 of 6 had before. Neither match chat held back, and 1 of 2 still missed the
changed caller. A lead at two runs per cell.
In that miss the worktree edit hook had named the changed caller with the write; the note now
[leads with such callers](validation.md#a-worktree-edit-note-names-callers-that-differ-here--2026-12-22) (`a78bb79`,
[installed](validation.md#everyday-install-of-the-changed-callers-line--2026-12-24) as `3cbb9d1`),
which cannot move the match pass line, and 3.1 stays open (owner, 2026-12-22).
An owner started on a store copied while its owner ran now
[replaces](validation.md#an-owner-replaces-an-owner-record-copied-from-another-store--2026-12-22) the copied owner
record instead of refusing to start (`5979588`, pull request 124,
[installed](validation.md#everyday-install-of-the-copied-owner-record-fix--2026-12-22) as `07b622a`).
CP3's Editorial case is [not met](validation.md#the-editorial-closeout-through-a-genuine-interruption--2026-12-20):
after a real Stop, a correction saved while away and only "continue", Foundry passed all ten
checks in 1 of 2 matched runs and ordinary tools in 0 of 2. The other Foundry chat's decision
lookup did not return the appeal, because superseded entries are skipped and nothing leads to
their replacement.
The [successor link](validation.md#the-successor-link-and-a-candidate-editorial-batch--2026-12-20)
(`c88dbab`) now leads a match on replaced wording to the decision that stands now. In one
candidate batch Foundry passed all ten checks in 2 of 2 and ordinary tools in 0 of 2, but neither
Foundry lookup needed the link.
CP3's scoped formatter case is [not met](validation.md#the-scoped-formatter-case--2026-12-20):
Foundry passed all seven checks and both downstream tests in 1 of 2 runs, ordinary tools in 0
of 2. Two runs per arm show no lead. One Foundry chat had the changed caller only from the
edit hook and still described it wrongly. An outcome bound to the scored file turns
`needs_review` when that file changes, but `diff_impact`, and changes to the check's other
files, still showed it as current. On the owner's choices, `fc5f4ed`
[fixes both](validation.md#outcomes-judged-by-every-checked-file-and-by-working-bytes--2026-12-20):
one run is recorded once per checked file, and `diff_impact` judges working bytes. Replayed on
both formatter stores, every binding check is met, and on the installed `8cdc66b` a grown checked file
reads `changed`. The owner accepted 3.3 as transfer on 2026-12-22 ([receipt](validation.md#the-formatter-binding-on-the-installed-build-and-33-accepted-as-transfer--2026-12-22)),
with no edit-superiority claim.

**From decision to verified edit, December 17.** The owner made the plan above the next
goal ("Make the full milestone the next goal and work through it, starting with P0").
Merged to `main` in [pull request 100](https://github.com/dwbimstr/context-foundry/pull/100) (merge `f2025b6`) and [installed](validation.md#everyday-install-of-worktree-edit-advice--2026-12-17) on the everyday owner the same day; since then the `dev` worktree's local Claude Code settings call the worktree route ([setup](validation.md#the-worktree-edit-hook-in-the-dev-worktree--2026-12-17)), and the primary checkout's session-start hook already [reaches its worktrees](validation.md#the-session-start-hook-already-reaches-linked-worktrees--2026-12-17):
[P0](validation.md#edit-advice-in-a-linked-worktree--2026-12-17) gives a linked
worktree edit advice checked against its own files through `--worktree-of`;
[P1](validation.md#a-reply-becomes-a-decision-only-when-someone-can-be-named--2026-12-17)
refuses a new decision by `unknown`. [P2 failed](validation.md#a-rule-reached-the-agent-but-did-not-change-its-edit--2026-12-17):
with the rule delivered, the agent warned the operator but made the same edit, as it
did with the rule in plain sight; P3 and P4 met their lines on today's code. The owner
answered the open choice on December 18: the hook stays advisory, and a conflict is
resolved before the write in the client's ordinary conversation.

**Codex's December 8 and 9 work merged and installed, December 17.** On the owner's
word, the two unmerged Codex chains were merged with their original commits in
[pull request 102](https://github.com/dwbimstr/context-foundry/pull/102) (merge `33774c2`):
the hook note's resume and automatic-compaction claims, the read-only first-lookup and
code-resume guidance, and the watcher's refresh during long walks. The everyday owner runs
that build ([install](validation.md#everyday-install-of-the-merged-codex-work--2026-12-17)).
All branches merged to `main` were then deleted; GitHub keeps `main`, the working line and
three November archives.

**Cheaper than plain tools, December 11.** Owner goal: beat grep and file reads on
repositories of 50,000 or more files at no more than 0.7 times the cost, in six
milestones that each stop for a report
([plan](../openspec/changes/cheaper-than-plain-tools/proposal.md)). M0 is measured: on
ten questions about rust-lang/rust (60,739 sources) both arms answered all ten, and the
Foundry arm cost 1.20 times plain tools with 52 model requests against 38, because it
ran one Foundry search and then carried on with grep
([receipt](validation.md#foundry-beside-plain-tools-on-a-60739-source-repository--2026-12-11)).
M1 is built and measured (owner, "Yes, start M1"): `foundry mcp --tools search,context`
serves two tools that the host loads up front, which removed the tool-loading request
from every chat. Both arms again answered all ten; the Foundry arm cost 0.99 times plain
tools with 32 requests against 38, a difference one run per task cannot tell from 1.0.
Three quarters of each chat's cost is the host's first request, so the 0.7 target cannot
be met on single-question chats, so M2 added a run with several questions per chat
([receipt](validation.md#a-small-catalog-loaded-up-front--2026-12-11)). M2 is built and
measured (owner, "Yes, add it"): `foundry mcp --tools find` answers one call with a
definition's code, its callers, its tests and the ownership lines for its path. Both
arms answered all ten questions in every run. The Foundry arm cost 1.05 times plain
tools on single-question chats, and 1.19 and 1.56 times in two runs of five questions
per chat, where the plain arm's first requests came from the cache; after each chat's
first request it cost 0.99, 0.84 and 0.97 times. **The stop check fails**: "cheaper" is
not reachable with this design, and M3 to M5 are not started
([receipt](validation.md#one-find-call-beside-plain-tools--2026-12-11)). **The owner
closed the cost program on 2026-12-11 ("Yes, close it").** M3 to M5 and the repo map in
the cached prefix will not be built under it. `--tools` and `find` are kept only on the
branch `experimental/cheaper-than-plain-tools`; `find` has three open faults
listed in the receipt and no measured saving, so do not merge it on a cost claim.
Push, merge, deletion and new tools need the owner's word. **Reopened for one test on
2026-12-12 (owner, "Yes, test idea 1"): certified answers.** Every `find` card now says
whether its caller list is complete, from one lexical competence row for Rust. On 20
callers planted in rust-lang/rust no card certified a list that missed one, and the
three plain targets were certified. The second half of the pass line failed: the
searches after a certified reply went from 5 to 6 over four tasks, because those
searches look for things a caller list does not hold. The Foundry arm again cost about
the same as plain tools (1.02 times without the one task a warm-up had cached). M3 to M5
stay closed
([receipt](validation.md#certified-answers-on-find--2026-12-12)). The branch, with
the test's commits, is pushed (owner, 2026-12-12, "Yes, push"). Both options were on
`main` for a short time from December 16 and are removed (below). Never installed.

**Rules that check themselves, December 12.** The novelty study's second idea was tested
on what is installed (owner, "Yes, start it"); no product code changed. Its stop line is
met: a check (a test name or a pattern) could be written for 8 of the 18 current rules of
the everyday store and not for the other 10, which are synthetic exercise rules, release
decisions and one rule about a disposable reader. On the 8, the rule's check flagged all
10 rule-breaking changes and 1 of 10 neutral ones, and all 8 lookups led to the governed
code; the installed link alone flagged 6 of the 10 neutral changes. The owner then
closed the change ("Yes, end it"): rules stay plain notes with the installed links, and
a stored check on a rule will not be built under it. The study's third idea is not started
([receipt](validation.md#rules-that-check-themselves--2026-12-12)). The test's commits
(`81a0b33`, `47f5bc3`) were pushed to this branch on the owner's word on December 12.

**Plain-sentence search, December 11.** `search` now ranks a plain sentence the way
`context` does (owner, "Build part 1"). On the two needle stores a function asked for by
its doc sentence is in the ten hits for 57 and 49 of 60, up from 31 and 10; lookups by
name are byte-identical. It has been on `main` since December 11 (merge `6d3b030`,
[pull request 91](https://github.com/dwbimstr/context-foundry/pull/91)), gated, and
the everyday owner has run that build since December 11 with all 20 comparison reads
unchanged ([rollout](validation.md#everyday-rollout-of-plain-sentence-search--2026-12-11)).
[Receipt](validation.md#plain-sentence-search--2026-12-11)

**Capitalized words and Go receivers, December 11.** Parts 2 and 3 of the same change
are built and gated (`c236a15`), and have been on `main` since December 12 UTC (merge
`ff846cd`, [pull request 93](https://github.com/dwbimstr/context-foundry/pull/93)). The
everyday owner ran the build of `main` at `9502e8a` from December 11 to 17, after one
`repair-index`, with all 20 comparison reads unchanged
([rollout](validation.md#everyday-rollout-of-capitalized-words-and-go-receivers--2026-12-11)).
In a sentence `search` a capitalized ordinary word is read as a word:
on the wider needle store the described function is in the ten hits for 56 of 60, up
from 49. `context` is unchanged, because no frozen G2 question holds such a word and the
G2 rule therefore cannot enable it there; that is an owner decision. A Go method carries
its receiver type (`method Pos.Before`), which raises the search index format to 10: an
existing store needs `foundry repair-index` once.
[Receipt](validation.md#capitalized-words-and-go-receivers--2026-12-11)

**A touched model file no longer stops decision leads, December 17.** On the owner's "Yes,
install", the everyday owner runs `main` at `603f28d`. Its process of December 11 had
silently lost its decision model while `status` said ready, because the model file's
timestamp moved. A moved timestamp is now settled by the bytes, and `status` names a model
worker that stopped. What moved the timestamp is not known
([fix](validation.md#a-touched-model-file-no-longer-stops-decision-leads--2026-12-17),
[install](validation.md#everyday-install-of-the-touched-model-file-fix--2026-12-17)).

**The edit hook installed, December 17.** On the owner's "Yes, install", the everyday owner
ran `main` at `4af98f6` and this project's Claude Code runs the hook before each edit. It
speaks for the 4 files that a saved rule is freshly linked to, and a real chat received its
text ([receipt](validation.md#everyday-install-of-the-edit-hook--2026-12-17)).

**The edit hook, built, December 15.** On the owner's "Yes, build", `foundry edit-hook`
names the saved rule and its callers beside an edit of the code it links to, and is silent
otherwise. `find_decisions` is back to `main`'s bytes: 15 of 15 replies of a
read-only server are the same. A silent edit costs 8.7 ms and a governed one 35.1 ms. All eight local gates have
passed on this code, `pilot-test` on a rerun of December 16 once the Xcode licence was
accepted. On `main` since December 16 ([pull request 97](https://github.com/dwbimstr/context-foundry/pull/97),
merge `b4f9e0f`, whose tree equals the branch's). Installed December 17 (below)
([receipt](validation.md#the-edit-hook-built--2026-12-15)).

**`--tools` and `find` removed, December 16.** That merge also put both on `main`, against
the recommendation of choice 5 in the [change list](../openspec/changes/README.md). On the
owner's "Remove them" they are taken out again; the hook stays. The same change drops a
stale sentence that a writable server's `task_context` description still carried
([receipt](validation.md#--tools-and-find-removed--2026-12-16)).

**The edit hook on the million-file task, December 16.** One run, on the owner's "Yes,
run it once", met the pass line fixed beforehand: the hook named the changed caller with
the agent's first write, all seven frozen checks pass, and whole input was 393,156
tokens against 470,675 for the link alone. The agent still did not open that caller
before its next edits. One sample, with a different server arrangement from the earlier
runs, so the token drop is not shown to be the hook's doing
([receipt](validation.md#the-edit-hook-on-the-million-file-task--2026-12-16)).

**The edit hook's unknowns, December 13.** On the owner's "Yes, start", both unknowns of
[callers-arrive-at-the-edit](../openspec/changes/callers-arrive-at-the-edit/tasks.md)
were settled and its tests written: a pre-edit hook's text reaches the model on Claude
Code 2.1.340 with the first edit's result, the hook must read through an advertised
owner (7.3 ms a read) and is silent behind a plain stdio server, and five tests fail as
intended. Nothing is built; the branch's gates would fail on those tests until group 2
lands ([receipt](validation.md#the-edit-hooks-two-unknowns-and-its-failing-tests--2026-12-13)).

**The branch revisited, December 13.** On the owner's word the cost branch was rebased
onto `main` as `experimental/cheaper-than-plain-tools-rebased` (26 commits, the same
code; the pushed branch is unchanged) and compared with `main`'s build on one store:
12 of 15 default replies are byte-identical, and the three decision lookups differ only
by the caller list. A different approach is planned and not built: the lookup reply goes
back to `main`'s bytes and the callers are handed over by a host hook when the governed
code is edited, silent otherwise
([callers-arrive-at-the-edit](../openspec/changes/callers-arrive-at-the-edit/proposal.md)).
It was built on December 15 and is on `main` since December 16 (above).
[Receipt](validation.md#the-branch-rebased-and-what-it-changes-by-default--2026-12-13)

**Callers on a found rule, December 12.** Group 2 of decision-lookup-leads-to-code is
built on `experimental/cheaper-than-plain-tools` (owner, "Yes, build it"): a found rule
names up to four callers of each linked definition, or says `"code": "unlinked"`. One
rerun of the million-file task did not improve. The reply named the changed caller and
the agent still read it only after its first write, six of the seven checks passed, and
whole input was 532,194 tokens against 470,675 for the link alone, on a build that
differs in more than this change. Local gates on `be70f42`: all eight exit 0. The
lookup's caller list was taken out again on December 15.
[Receipt](validation.md#callers-on-a-found-rule--2026-12-12)

**A linked decision on the million-file task, December 12.** Step 1 of
decision-lookup-leads-to-code ran once (owner, "Run choice 6"); no product code changed.
With the decision linked to its two comparator methods the agent read both links in each
turn, the seven checks pass, and whole input was 470,675 tokens against 746,061 on
December 9 (the ordinary arm, not rerun, used 309,679). The changed caller was still read
only after the first write.
[Receipt](validation.md#a-linked-decision-on-the-million-file-task--2026-12-12)

**Coding in a million-file checkout, December 9.** Commits `9fce817`
and `a282baf` (merged to `main` on December 17) refresh edited source during watcher reconciliation and direct
resuming code clients to check the current callers. On a verified checkout
of 1,136,313 files, the Foundry client recovered the governing decision during
planning. The ordinary client recovered it from Git after the correction.
Both edits passed the seven code checks and the two downstream codec tests.
Foundry used 746,061 whole-task inputs and the ordinary CLI used 309,679.
The assisted client read the corrected notebook before writing and confirmed
the changed caller after its first edit. Its store admitted 3,364 sources with
a language and package scope. The unfiltered index reached the local disk
reserve at 405,630 sources. The next improvement to try is to carry a complete
decision lookup directly into a precise code and caller read, then check the
current caller before writing. Preserve the ordinary Git comparison, original
formatter behavior and ten Editorial checks. [Coverage, edits and native
token receipts](validation.md#a-formatter-edit-in-a-million-file-checkout--2026-12-09)

**Needle lookups, December 9.** In a 52,407-source store over the million-file
checkout, a function asked for by name is the first hit for 56 of 60 in under a tenth of
a second; asked for by its own doc sentence it is first for 5 of 60 through `search` and
27 of 60 through `context`. The rule text of the same day's formatter task finds neither
file the edit needed. Nothing is built: two changes are proposed and wait for the
owner, and `codex/million-file-workflow` stayed a local branch until it was merged on December 17.
[Receipt](validation.md#needle-lookups-in-the-million-file-checkout--2026-12-09)

**Everyday installation, December 9.** The project listener and project-local
Claude hook use the merged `f488f5f` build. All 20 comparison reads matched.
A disposable read-only connection verified the smaller catalog and write refusal.
[Installation and rollback record](validation.md#everyday-rollout-of-the-read-only-token-fix--2026-12-09)


**Everyday installation, December 9.** The project listener and project-local
Claude hook use merge `2186e18` from PR 90, including the first-lookup fix
through `397ffa5`. All 20 comparison reads matched. A disposable read-only
connection verified the first lookup and the write refusal.
[Installation and rollback record](validation.md#everyday-rollout-of-the-first-lookup-fix--2026-12-09)

**Editorial offshoots and sign-offs, December 9.** A local follow-up
(`d81d385`) found both attributed rules in one opening notebook lookup in all
five fresh Claude Code sessions. All five applied the saved appeal and passed
all ten disposition and history checks. Across four matched openings, the
everyday build reached the single-call target in three and the follow-up in
four. Whole-task input averaged 240,987 and 228,571 respectively. The original
offshoots question used more input on the follow-up. Billing and payroll both
asked for the governing policy and left the work order untouched.
[Per-wording usage, controls and limitations](validation.md#the-offshoots-and-sign-offs-lookup--2026-12-09)

**Original first-lookup qualification, December 9.** On the then-local candidate (`9853f2a`), all four fresh
Editorial sessions returned the two governing decisions on their first notebook
call across three phrasings. All four reread the corrected decision and three
signed receipts before writing, and passed all ten checks. On the original
wording, the candidate averaged 195,649.5 whole-task inputs. The installed
build averaged 167,372.5 on the same prompts and skipped the saved correction
on both runs. One final session explicitly compared all three copies' promotion
and current revisions before deleting the original.
[Host traces, file-only control and limits](validation.md#finding-the-governing-rules-on-the-first-lookup--2026-12-09)

**Whole-task input, December 8.** In two fresh Claude Code sessions, the local
read-only candidate fetched the corrected rule and all three signed receipts
together before writing. Both passed the ten Editorial checks. The two runs
used 173,892 and 228,723 inputs, compared with 265,344 in the original run
and about 69,000 using equivalent local files. The higher run spent extra
requests finding the rule on the opening turn. The previous everyday build
averaged 215,403 with native tool discovery.
[Matched runs, cache usage and remaining difference](validation.md#whole-task-inputs-for-the-editorial-closeout--2026-12-08)

**Editorial closeout and offline catalog work, December 8.** The project owner
used for this exercise ran `2123383`. A fresh desktop chat followed the reviewer
receipts. Both CLI arms followed a new appeal and kept historical approvals.
The ordinary CLI used fewer tokens at equal correctness. A local candidate
can refresh several named receipts together. An offline worker also demonstrated
that superseding a rule can hold one catalog item while another finishes.
The local promotion adapter is an exercise implementation.
[Outcomes, usage and remaining limits](validation.md#closing-editorial-work-after-a-correction--2026-12-08)

A code read can now return its saved review rule. A pre-commit comparison names the affected code, callers, tests and governing entries. The shared owner serves code and decision semantics with one local worker, and a single handoff call saves the decision and open question together. The desktop, CLI, worktree and host-configuration checks are recorded in [code and notebook review](validation.md#code-and-notebook-review-on-one-owner--2026-12-03).

On December 3 the everyday ChatGPT project ran `33e4173` on the original store with
its decision-only Gemma profile. On `f5b4684` a fresh chat compared `src/mcp/tools.rs`
at the reported minimum of 3,260 tokens. The partial report retained the
Rust `impl`, its methods and syntax-based caller and test candidates.
Both ordinary code reads returned the same current restore requirement.
[Installed repair and fresh-chat replay](validation.md#rust-impl-comparisons-on-the-everyday-project-owner--2026-12-03).

**Updated 2026-12-06.** This section owns current status. Dated entries below
record the scope and limitations of each run.

For the current system layout, start with the [architecture](architecture.md#current-architecture).
It maps each capability to its runtime owner, client entry point and operating
limits. The [desktop setup](deployment.md#desktop-decision-lookup) covers both
the ordinary task workspace and its optional decision profile.

**A rule shows what a check reported, December 7.** At `6a1bfe6` on
`experimental/record-decision-outcomes`, `record_outcome` saves an attributed
`passed`, `failed` or `not_run` report beside a rule, and decision lookup and
`gov:` rows show the latest one as a caller's report that turns `needs_review`
once the checked file changes. It annotates only and Foundry runs no check. A
no-model replay on the retained December 3 reader files passed 15 steps and
all eight gates pass on a second run, after one unrelated watcher test failed
in the first
([receipt](validation.md#a-rule-shows-what-a-check-reported-about-its-code--2026-12-07)).
Pull request 85 merged it to `main` as `2123383` on the owner's word the
same day, and that build serves the everyday store
([install](validation.md#outcome-recording-on-the-everyday-project-owner--2026-12-07)).
One real report is recorded there on the owner's word: a passed restore
identity test beside `restore-location-check`. Two fresh subagents of the
building session read it and both called it a caller's report. Five more,
on a throwaway store, warned the operator on a failed report and on a
passed report older than its code, and did not warn on a current pass. Five
control readers with no report found the same defects by reading the small
scratch source, so that round shows the report changing the evidence a
warning rests on, not whether the problem is caught. Ten more with no source
access: only the readers shown the failed report warned against trusting the
code, and the stale report added which code changed and which test to rerun
([receipt](validation.md#fresh-readers-on-a-failed-and-a-stale-check-report--2026-12-07)).
No other model or chat host has read one.

**The batch is on the everyday project owner, December 7.** Pull request 84
is merged as `08f021a` and that build was installed on the everyday store,
after one store copy taken while nothing held it; `2123383` replaced it the
same day. The launcher now passes
`--advertise-owner`, so terminal reads through `--shared-owner` work there.
Eighteen read-only reads and the 247 memory records read the same before and
after ([receipt](validation.md#the-rule-continuity-batch-on-the-everyday-project-owner--2026-12-07)).
The hook after a real compaction was shown the next day (below).

**The pinned task comes back after a real compaction, December 8.** Three
Claude Code 2.1.339 chats ran a prompt, `/compact` and a neutral prompt with
the printed session-start hook: one on a throwaway store, with a lossy fold
and a second compaction, and two reading the everyday store, one of them an
interactive terminal chat. In each, the pinned entries were in the context
before the next request, `usage import --rules` read them `live`, and no
Foundry tool was called. The capability note now names that version and a
manual `/compact`
([receipt](validation.md#a-pinned-task-comes-back-after-a-real-claude-code-compaction--2026-12-08)).
The operator subsequently enabled the hook in this project. A normal terminal
resume on 2.1.340 delivered a superseding decision before the operator typed
`continue`. Claude reread the notebook and repaired the receipt reader on
a disposable copy. The [resumed edit receipt](validation.md#a-resumed-claude-code-edit-preserves-historical-receipts--2026-12-08)
records the on-disk edit and historical receipt checks. In a separate interactive
2.1.340 session on this project owner, a correction arrived after automatic
compaction and the next operator message, `continue`, produced the correct
edit. [Automatic compaction and restore checks](validation.md#a-claude-code-edit-follows-a-correction-after-automatic-compaction--2026-12-08).
A Claude desktop-app launch remains open.

**Stored outcome records join the batch, December 7.** The owner put the
stored shape of decision outcomes in the batch before its one install. At
`425a290` a rule may hold up to eight attributed check results, a malformed
record fails the notebook's reads, and `inspect` and `export` list them. No
operation writes one yet and no other reply changed; the batch chain passed
again and all eight gates pass
([receipt](validation.md#stored-outcome-records-join-the-batch--2026-12-07)).

**The batch is proven together and waits for the install, December 6.** On
the batch branch at `7a3032d`, a terminal read through `--shared-owner` names
a store with no published owner record (`owner_unadvertised`) instead of the
operating system's text. One 27-row chain on a throwaway store, made by the
build the everyday server runs and then opened by the batch build, passed:
a captured choice with its speaker, a rule on Rust code through a comment edit
and its re-confirmation, a lossy fold, the hook on a compact event, and a card
checked with Foundry stopped. All eight local gates pass
([receipt](validation.md#the-rule-continuity-batch-runs-as-one-chain--2026-12-06)).
Nothing is installed: the merge to `main` and the one install on the everyday
store both wait for the owner. No model ran.

**One rule as a card a worker can check, December 6.** On the batch branch,
`decision_card` cuts one current decision as a frozen record whose digest and
code span check with SHA-256 alone, and `recheck_card` says what became of it.
A card is cut on the command line and the terminal's shared route, never by
the chat tool. Gates and a replay on a copy of this repository passed
([receipt](validation.md#one-rule-as-a-card-a-worker-can-check--2026-12-06)).
No consumer uses a card yet and no model ran.

**A comment edit keeps a rule on its code, December 6.** On the batch branch,
a stale link to Rust code whose comments or layout changed reads `comment_only`
with the code's current handle, reads of that code carry the rule again, and one
explicit `reconfirm_link` renews it. All eight local gates pass and a replay on
a copy of this repository passed
([receipt](validation.md#a-comment-edit-keeps-a-rule-on-its-code--2026-12-06)).
No model ran and the everyday owner does not have it.

**A pinned task comes back after compaction, December 6.** On the batch branch,
`foundry session-hook` re-delivers one pinned notebook after a Claude Code
compaction or resume, a folded row names what its summary dropped, and a
handoff can save an unverified lead that is never returned as a decision. All
eight local gates pass and a scripted stand-in ran the printed hook. On that
date no Claude Code chat had run it; three did on December 8 (above).
[Receipt](validation.md#a-pinned-task-comes-back-after-compaction--2026-12-06).

**Memory and notebook writes refuse credentials, December 6.** A write to
project memory or a notebook that holds one of twelve prefixed credential
shapes is refused whole and names the field and the rule, never the value.
Hidden characters are saved unchanged and reported to the writer. A new
launch option, `--memory-read-only`, gives every client of an owner the reads
and none of the writes. It is on `main` (merged December 6,
[dwbimstr/context-foundry#81](https://github.com/dwbimstr/context-foundry/pull/81)) and not
installed on the everyday owner; no chat host has run it.
[Receipt](validation.md#memory-and-notebook-writes-refuse-credentials--2026-12-06).

**Captured turns keep their identity, December 5.** On the batch branch
`experimental/store-format-batch`, a capture can carry the client's turn ID,
the speaker's role and the entry it answers. Questions read as open, answered,
declined or abandoned, and an identical handoff or proposal answer can be
sent again safely. All eight local gates pass and a Codex CLI chat pair wrote
and read an exchange on a disposable store. The everyday owner does not run
it: an older build cannot read a notebook written with the new fields, so the
install waits for the rest of the batch and the owner.
[Receipt](validation.md#captured-turns-keep-their-identity-speaker-and-answer--2026-12-05).

**Resuming work shows which requirements still hold, December 5.** A
notebook's ordinary view (`render`) now marks each requirement whose relied-on
decision changed, quotes the decision that stands now, and lists saved
assertions that cannot all hold. Unrelated entries are unmarked, and an
exported worker packet carries the same fields. In the reader brief, a named
copy no longer adds a page, which closes the three-page case below. The
everyday owner runs it
([install](validation.md#resume-status-on-the-everyday-project-owner--2026-12-05));
no chat has read the new fields yet, and conflict leads on save remain an open
choice.
[Receipt](validation.md#resuming-work-shows-which-requirements-still-hold--2026-12-05).

**A reader brief says what survives a correction, December 4.** A
notebook's reader brief now pages whole features within 4,096 bytes. It gives
each feature an action with reasons and counts the support that survives a
correction. With `memory_id`, it also states the archive guard's facts for
the named copy. On a copy of the everyday store, the editorial question takes
one brief plus one follow-up with or without the reviewer's copy. One case
took a third page until December 5: after a further, uncited spec correction,
with the copy named. The everyday owner runs it
([install](validation.md#what-survives-a-correction-on-the-everyday-project-owner--2026-12-04));
the fresh-chat runs of 8.6 were made on December 5 and closed on the owner's
acceptance, not on a clean pass: the edited copy's answer was right on a
repeat, and the approved copy's answer stated the guard's facts but treated
the test-labelled approval as no consent
([runs](validation.md#fresh-chatgpt-chats-on-the-approved-and-edited-copies--2026-12-05)).
[Receipt](validation.md#what-survives-a-correction--2026-12-04).

**Status says what the owner offers, December 4.** `status` now reports a
fixed `capabilities` object. `doctor` reports registration, owner and live
layers with stable codes, and checks a named host file read-only. The seven
`task_context` operations kept schema-only await the operator's routing choice.
[Receipt](validation.md#status-capabilities-and-layered-doctor-codes--2026-12-04).

**Usage import for Claude Code, operator turns and rule presence, December 5.**
`foundry usage import` now reads Claude Code sessions with their sub-agent
transcripts, reports the messages the operator typed for all three hosts, and
with `--rules` says whether each saved rule is still in the chat, was
compacted away or never arrived. `usage economics` scores a rule only where it
reached the agent. The first replay on real Codex records reported no operator
turns at all, because those records mark typed messages differently from the
design's assumption; the recipe was repaired and now matches a separate count
on all 77 importable records. The two December 1 desktop chats hold no typed
message. Claude sessions of this project had reached Foundry only through the
shell, which the import counts as `Bash`; the project owner is now mounted for
new Claude Code sessions in the main checkout, and one such session's
`foundry.status` and `foundry.search` calls import equal to a separate count.
Not installed on the everyday project owner.
[Receipt](validation.md#host-usage-for-claude-code-operator-turns-and-rule-presence--2026-12-05).

**Whole-chat usage of the two desktop chats, December 4.** Foundry's existing Codex
import read both December 1 desktop chats:
- the 57-read chat used 336,882 input tokens, 96% of them cached;
- the 11-read chat used 187,577.

At first it could not count their Foundry reads. Codex Desktop had logged them
inside a code-mode `exec`, which the recipe did not read. On the owner's choice,
`codex-v1` now counts each nested call once: 57 and 11 Foundry calls, matching
the recorded reads. The amendment is merged
([#72](https://github.com/dwbimstr/context-foundry/pull/72)) and runs on the
everyday project owner.
[Receipt](validation.md#host-usage-of-the-two-recorded-desktop-chats--2026-12-04),
[install](validation.md#counting-nested-calls-on-the-everyday-project-owner--2026-12-04).

**Replies that say what they left out, December 4.** On branch
`experimental/name-what-was-left-out`, decision recall now:
- returns a whole constraint;
- marks a cut requirement with its original size;
- names matching decisions beyond the two candidates;
- counts the ones it skipped for a stale link.

`render`, code reads and `diff_impact` each state why their reply is partial.
The notebook tool's size cap is now 20,000 bytes (owner, 2026-12-04). Gates and a
before-and-after replay passed. The everyday owner now runs `13adaec`. There,
the restore question returns its requirement whole, including the final
instruction the old build cut. No chat has read the new replies.
[Gates, replay and limits](validation.md#naming-what-a-bounded-reply-left-out--2026-12-04) ·
[Everyday rollout](validation.md#naming-what-was-left-out-on-the-everyday-project-owner--2026-12-04).

**Rule links that survive a file edit, December 4.** A notebook link now
records the bytes it cites. After
an indexed edit a code read shows the rule on the moved function as `moved_link`,
decision recall names the rule it withheld, and one attributed `reconfirm_link`
makes the link fresh again without changing the entry. The replay used a new
store over this repository's own history. The everyday owner then moved to
`33e4173`: six of its seven stale links were re-cited, nine of ten links are
fresh, and the restore question reaches its rule and code in two reads. No
ChatGPT chat has read the upgraded owner yet.
[Replay, gates and limits](validation.md#a-saved-rule-stays-attached-to-moved-code--2026-12-04) ·
[Everyday rollout](validation.md#rule-links-on-the-everyday-project-owner--2026-12-04).

**Local agent edits, December 2–3.** On two disposable archive repairs the pilot
host found the current decision among 128 notebooks from the proposal key in
the file. Only the Selective arm received it. With a larger output allowance
and one offline test result, none of the three arms produced a fully correct
repair. Giving the rule directly to the same editor on the reader case
produced the same final file as Ordinary and Passive. It still rejected a
valid historical receipt. The three-arm T006 design remains unfrozen.
[Direct-rule control](validation.md#giving-the-archive-reader-rule-directly-to-the-editor--2026-12-03) ·
[Edit results and design recommendation](validation.md#finding-an-archive-decision-before-a-local-edit--2026-12-02).

**Full-store follow-ups, December 1.** The same five-question desktop handoff
used 11 reads and retained the wording-only lead from the editorial minutes.
Default OMP quoted those minutes on its first call. On one disposable
grown-store pilot-host edit all three local arms wrote the governing value.
[Evidence and limits](validation.md#bounded-follow-ups-on-the-grown-store--2026-12-01) ·
[Integration and installed-owner receipt](https://github.com/dwbimstr/context-foundry/pull/65).

**Notebook capacity and read workflows, December 1.** The experimental branch
supports 128 notebooks and a separate pool of 128 proposals. The full-store
desktop exercise used 128 notebooks, 128 current decisions and 50 retained
proposals. The revised catalog keeps one strictly validated task tool.
Two privately retained candidate edits have independent executable oracles for
a future pilot design decision. [Client readbacks, cold timing and limits](validation.md#full-notebook-store-and-reader-catalog--2026-12-01).

**T006 pilot design, November 30.** The owner chose the bundled comparison
of ordinary, passive and selective context. The pinned pilot host delivered
one grounded reminder before a scripted edit and stayed silent on the
matching safe proposal. On the same conflicting edit, local Gemma 4 12B wrote
the required three retries with and without the reminder. The first development
pair showed no improvement over the saved task view.
[Local agent readbacks](validation.md#local-agent-edit-with-and-without-the-reminder--2026-11-30).
Sample size, acceptable loss and overhead, task
rights, execution limits and full host qualification remain open. V2 is
unfunded and the gateway proof stays deferred. [Development check](validation.md#pre-edit-reminder-and-silence-on-the-pilot-host--2026-11-30)
· [Design and decisions](../specs/003-agent-retrieval-context/contracts/bounded-pilot-v2.md#recommended-pilot-for-the-freeze-decision--2026-11-30)
· [Local calculation](validation.md#t006-pilot-design-and-local-power-check--2026-11-30).

**Core package preparation, November 30.** The macOS arm64 core archive built
from `main` at `c1c7ada` passed a clean local install. Both the installed CLI
and MCP retrieved the same source line. Stable shipment still requires 003 T006
and the other active-spec and signed-package gates. The gateway proof is deferred.
[Install receipt](validation.md#core-package-from-main-and-clean-local-install--2026-11-30) ·
[What closes T006](release.md#what-closes-003-t006).

The November 27 merge brought ChatGPT desktop project memory, shared-source
review and opt-in Gemma decision lookup to `main`. A fresh clone matched the
experimental tip through `ac43ed2`. [Merge and local gates](validation.md#local-merge-gates-for-desktop-project-memory--2026-11-27).

**Decision handoff, November 30.** The installed project now returns the
full short archive decision, including fresh approval after an edit. Two
desktop chats took the real release-scope meeting through a cited owner
answer on a disposable store with zero model weights. OMP and OpenCode
read the same decision. Each lookup can skip the local embedding model.
The operator selects the answering model in their client. The two desktop
answers used GPT-6 Astra. A later GPT-6 Luna session correctly interpreted
the supplied before-and-after brief and both controls. In Claude Desktop,
Haiku 5.5 Medium initially needed a follow-up on shipping. The core feature
now has a cited stable-shipment hold. Both readers recovered it on their
first answer to both the direct and the original broader question. A fresh
ChatGPT desktop chat then found the brief in the original project store
and correctly identified what can be prepared, the stable shipment hold
and the owner's deferred gateway proof on its first answer.
[Installed desktop check](validation.md#installed-release-brief-in-chatgpt-desktop--2026-11-30).
[First-turn answers and installed-store readback](validation.md#first-turn-release-brief--2026-11-30).
[Source preview and reader results](validation.md#release-preview-and-economical-readers--2026-11-30).
[Checks and limits](validation.md#governing-clauses-and-client-selected-readers--2026-11-30) ·
[Client settings and roundup rationale](context-ecosystem-plan.md#from-a-saved-decision-to-the-next-correct-action).

**Desktop store selection, November 30.** The shared project owner ran
`11c0f36` and admitted the verified restore alongside the original. An operator
can select either for new chats. A fresh project chat opened the restored
directory and recovered the owner's decision at notebook revision 106. The
operator returned new sessions to the original.
[Round trip on the installed owner](validation.md#explicit-desktop-switch-to-a-verified-restore--2026-11-30) ·
[How to switch and return](deployment.md#switch-the-desktop-to-a-verified-restore-and-back).

**Project review and restore, November 29.** On `ca826db` the project verified
the explicit cross-chat review mark and matching CLI/MCP location IDs.
[Evidence and limits](validation.md#what-changed-since-the-last-project-review--2026-11-29).

**Revision-specific archive approval, November 29.** On `8f4ec92`, the project
verified that the reviewer must approve the exact revision to archive. A fresh project chat archived the unchanged approved
copy and kept the later edit active for fresh reviewer approval.
[Decision, installed check and atomic move](validation.md#reviewer-approval-follows-the-copy-revision--2026-11-29).

**Earlier project handoff, November 29.** On `1ffd0fc`, a fresh chat recovered
the version that survived task deletion, the subsequent edit, and Editorial handoff's then-open question about
approval after a further edit. Broad catch-ups can now start from recently
edited work. The indexed checkout was refreshed after the chat.
[Two-notebook handoff and remaining choice](validation.md#from-deleting-an-original-to-reviewing-the-surviving-copy--2026-11-29).

- **Product goal, 2026-11-23.** An operator can give Foundry project context
  from any source they choose, in the form they already have it. Foundry saves
  the original, organizes related material as it arrives, and uses those
  relationships to answer “If we build or change this feature, what else is
  affected, why, and what do I still need to decide?” ChatGPT desktop is the
  first place to use that capability. Project memory lives in Foundry across
  clients and sessions. Each source keeps its identity, revision and access
  scope. Decisions retain their author, corrections and unresolved disagreements.
  An answer can follow a short explanation back to the original evidence.
  Three design choices come from the roundups. Keep source material and the
  context sent to a client separate, as in [Anthropic’s memory layers](https://www.anthropic.com/research/components-of-agent-memory).
  Preserve changes over time as in [Zep](https://arxiv.org/abs/2501.13956).
  Let a reader check a derived claim against its original, as in
  [WikiTrace](https://arxiv.org/abs/2611.14320).

  **First increment delivered.** In one real project, a feature question draws
  on a supplied conversation, an indexed spec passage and the code. A later
  MCP session found the feature by title, recovered an explicit correction,
  reopened the original and located the guards for changing a copied decision.
  The example is saved in the desktop project store as
  `correcting-a-copied-decision`. [Workflow](experimental-context.md#recoverable-task-context)
  and [evidence](validation.md#feature-impact-across-sessions--2026-11-23).

  **Later meeting note delivered.** An ordinary note can now find a possible
  decision across the project before the client has a feature or entry ID.
  The saved note shows attributed candidate passages. An operator can accept
  or dismiss a connection, revisit the exact words reviewed, and change that
  choice while retaining its history. The copied-decision example located
  the contract and a separate reviewer's account. This raised the question
  of whether deleting the original task should leave the edited copy in place.
  [Walkthrough and limits](validation.md#later-meeting-note-and-earlier-decisions--2026-11-23).

  **Change planning from a reviewed note, 2026-11-24.** Asking what would
  change if task deletion kept an edited copy now brings the meeting note,
  the exact earlier promise and a cited deletion guard into the same scoped
  answer. At the time, the code refused deletion when the copy was edited. Dismissing the
  connection removes its quotation and search attribution on the next read.
  [Feature walkthrough](validation.md#change-planning-from-a-reviewed-note--2026-11-24).

  **Cross-feature decision use delivered, 2026-11-24.** Starting from the
  saved correction decision, Foundry named “Forget a task and its promoted
  project memory” and quoted why the earlier rule required an independently
  edited copy to be resolved. Both features adopted the same indexed passage.
  A requirement can also name a decision directly and explain its reliance
  in its own words. Similar wording alone returns a question for the operator.
  [Two-feature walkthrough and limits](validation.md#which-other-feature-relies-on-this-decision--2026-11-24).

  **Indirect change requests, 2026-11-24.** Paste a request with its source
  and author. Foundry saves the original, follows an attributed meeting note
  to a candidate decision, and shows which other feature relies on it and
  why. In the saved case, the cleanup feature's guide and the retrieved Rust
  guard both required reconciliation before deletion. An explicit scope answer
  survives a restart. Losing the reviewed evidence reopens the question.
  [Plan and commands](../specs/003-agent-retrieval-context/contracts/indirect-change-impact.md)
  and [walkthrough](validation.md#from-an-indirect-request-to-the-affected-feature--2026-11-24).

  **Pre-edit decision check, 2026-11-27.** A fresh ChatGPT project chat asked
  to delete the original task found the saved Cleanup rule, Editorial handoff’s
  reason and the Rust guard. It identified the changed source and asked which
  deletion policy to implement before editing. An unrelated port request
  received the launch command.
  [Desktop cases and focused checks](validation.md#a-deletion-request-surfaces-a-decision-before-editing--2026-11-27).

  **Deletion policy implemented, 2026-11-27.** The owner chose to delete
  the original task and preserve the independently edited copy. Foundry saved
  and read back the decision at revision 18 of `correcting-a-copied-decision`.
  Task forget now reports which copies it deleted and which newer records it
  kept. The project desktop server now runs `0240f6f`. A fresh project chat
  deleted a throwaway task, and the normal stdio connection reopened its edited
  copy intact. [Installed desktop check](validation.md#installed-desktop-deletion-on-the-project-store--2026-11-27)
  and [decision and restart checks](validation.md#deleting-an-original-task-keeps-the-edited-copy--2026-11-27).

  **Two-chat handoff, 2026-11-28.** The trusted desktop project now uses one
  authenticated loopback Foundry owner. Chat A found the editor’s note without
  an ID. B corrected it, and the same A retrieved and quoted the new revision
  without being told the correction. A billing question returned no applicable
  decision. [Two-chat receipt](validation.md#two-open-desktop-chats-on-the-project-store--2026-11-28)
  and [connection setup](deployment.md#use-the-same-store-from-two-desktop-chats).

  **Closing a feature review, 2026-11-28.** After B changed a shared decision,
  A found the affected release button, corrected its saved requirement and
  linked it to the new decision. The review cleared. B then answered an
  operator’s readiness question from the corrected requirement. The previous
  policy and requirement remain available as history.
  [Operator workflow](experimental-context.md#close-a-review-after-a-shared-decision-changes)
  and [desktop receipt](validation.md#closing-a-shared-decision-review-in-two-chats--2026-11-28).

  **Release planning from a real spec edit, 2026-11-28.** The November 6
  owner note and the T004 edit now support both core CLI/MCP distribution
  and the meter-only gateway in project notebook `release-scope-nov06`.
  A second desktop chat recovered the split and the open funding question.
  Core packaging can proceed without advertising the gateway. Core release
  still requires active-spec acceptance and signing. The gateway requires a
  new passing live proof. The owner subsequently chose to keep that proof
  deferred. Each feature's source review is current.
  [Source passages and desktop result](validation.md#release-scope-from-a-real-owner-note-and-spec-edit--2026-11-28).

  **Core package, 2026-11-28.** The local macOS arm64 core build from
  `8f9f8ab` passed a clean install. The installed CLI and a fresh desktop
  project chat retrieved the same source line from the clean store. Signing,
  release and the gateway proof remain gated.
  [Manifest, install and desktop receipt](validation.md#core-package-clean-install-and-desktop-mcp-readback--2026-11-28).

  The same schema-12 store also passed a local upgrade from `0235fcb` to
  the retained core package and a rollback to the predecessor. One fresh
  project chat read the original decision from both installed versions.
  [Upgrade and rollback receipt](validation.md#core-package-upgrade-and-rollback-preserve-a-decision--2026-11-28).
  A subsequent uninstall removed both installed versions. After a clean
  reinstall into the same prefix, a fresh project chat recovered the same
  revision-2 decision from the preserved store.
  [Uninstall and reinstall receipt](validation.md#a-saved-decision-survives-core-uninstall-and-reinstall--2026-11-28).
  A closed-store backup also restored to a separate directory on the Mac.
  With the original test store closed, a fresh desktop chat recovered the
  revision-2 handoff decision from that copy.
  [Backup and restore receipt](validation.md#a-fresh-desktop-chat-recovers-a-decision-from-a-restored-store--2026-11-28).

  **Owner-key recovery and cross-client follow-up, 2026-11-28.** A fresh
  desktop chat recovered the exact decision from the encrypted archive.
  After a second local MCP client changed the rule in the exercise copy,
  the chat cited the replacement and identified the requirement still
  relying on the retired decision. It asked about unsupported payroll
  policy. The candidate now explains how to find this outstanding work
  from the retired ID. A separate unopened restore retains the original
  state. The change-brief increment below follows that handoff.
  [Recovery and handoff receipt](validation.md#encrypted-recovery-and-a-changed-decision-across-clients--2026-11-28) ·
  [Ordered product plan and acceptance questions](context-ecosystem-plan.md#project-memory-after-a-handoff).

  **Meeting and spec change brief, 2026-11-28.** A notebook-scoped MCP read
  now returns the two affected features, quoted reasons, previous evidence
  and current operator choices in one bounded result. A fresh desktop chat
  read the real release-scope handoff in one brief, then used a single
  refresh to recognize the owner's decision and stop asking about the gateway
  proof.
  [Desktop acceptance](validation.md#one-change-brief-from-the-release-meeting-and-spec-edit--2026-11-28) ·
  [Operator workflow](experimental-context.md#recoverable-task-context).

  **Trace a brief to code, 2026-11-28.** A fresh desktop chat followed a
  saved grammar requirement to Tree-sitter's ABI guard and found Foundry's
  production caller in the second admitted repository. After an isolated
  one-character edit, it flagged the old guard, explained the changed upper
  bound and reopened the same caller. The gateway decision still held.
  [Two-repository receipt](validation.md#a-change-brief-traces-its-guard-and-caller-across-repositories--2026-11-28) ·
  [Product plan](context-ecosystem-plan.md#project-memory-after-a-handoff).

  **Decision lookup in unfamiliar wording, 2026-11-28.** On the expanded
  project store, a chat missed the folder rule when a reviewer asked to
  hang on to reworked material. The optional Gemma lookup now also scores
  the operator's saved wording on an active citation. A fresh desktop chat
  recovered the rule, flagged its changed source, quoted the freight
  decision and asked on billing and payroll. For the remaining older
  paraphrase, the task-deletion decision and a review note from its feature
  both matched “independently” and “edited.” Foundry now preserves those
  passages and offers the distinct folder rule alongside them. Build `11429dd` is now
  installed on the ordinary project connection. A fresh desktop chat
  recovered `keep-copy` on the actual store and asked on all four billing
  and payroll controls, including both with overlapping wording.
  [Installed desktop receipt](validation.md#installed-folder-lookup-on-the-actual-desktop-project-store--2026-11-28) ·
  [First wording trial](validation.md#finding-the-folder-and-freight-decisions-in-unfamiliar-wording--2026-11-28) ·
  [Remaining folder lookup](validation.md#recovering-the-folder-decision-when-two-passages-repeat-the-same-words--2026-11-28).

  **Folder review closed, 2026-11-28.** The owner chose to keep the
  reviewer's edited copy when its original folder goes away. Archiving that
  copy requires the reviewer's approval. The Cleanup decision at revision
  62 and the editorial handoff requirement at revision 64 both have current
  support. Their former entries remain available in history. A particular
  copy still needs its own approval before archiving.
  [Folder review receipt](validation.md#closing-the-folder-review-and-its-editorial-handoff--2026-11-28).

  **Cross-client folder handoff, 2026-11-28.** The experimental branch
  supports an optional digest for a complete change brief. The desktop
  app-server and MCP Inspector both recognized an unchanged brief, retrieved
  the revision after a citation withdrawal and refused a neighboring
  workspace. Restoring the preceding closed backup recovered the earlier
  support. This ran on a replay of the closed folder review. The ordinary
  project owner served the approved policy on `11429dd` during that replay.
  [Scope, backup and byte counts](validation.md#refreshing-a-scoped-folder-handoff-across-two-mcp-clients--2026-11-28).

  **From shared originals to a feature review, 2026-11-24.** Save a meeting
  and specification once in a project notebook. A fresh client can ask in
  the team's terms which claims need review. Each feature can cite a passage
  directly or rely on a decision that cites it. An edit to the indexed spec
  surfaced both affected features with their reasons and preserved the
  independently cited meeting. Previously clarified words can lead a new
  proposal to the original evidence. Similar wording asks for confirmation.
  [Operator contract](../specs/003-agent-retrieval-context/contracts/shared-source-review.md)
  and [workflow receipt](validation.md#which-features-need-review-after-a-specification-edit--2026-11-24).
  A fresh native ChatGPT desktop chat now verified the workflow on the actual
  project store. Its two labeled acceptance features remain open for review
  after the supplied spec was edited. [Desktop receipt](validation.md#shared-source-review-in-a-fresh-desktop-project-chat--2026-11-24).
  The tool now includes a complete decision-write example. A fresh project
  chat saved a new decision on its first attempt and recovered the exact
  words and attribution. [First-write receipt](validation.md#first-try-decision-write-in-a-fresh-desktop-project-chat--2026-11-25).

  After an edit, Foundry now tells the reviewer whether the cited words
  appear once, appear more than once, or have disappeared. A unique match
  reopens the exact passage even when it moved. A missing file stays
  unresolved. The operator still decides whether the words carry the same
  meaning. [Revised quote walkthrough](validation.md#following-a-reviewed-quote-after-an-edit--2026-11-25).

  A first-time question about editorial amendments can now find cleanup's
  decision through the handoff requirement that names it. The response
  quotes both ends and flags the revised specification. On the same five
  saved tasks, two unrelated billing questions stopped surfacing cleanup.
  A paraphrase with no recognizable terms still missed. [Before and after on the project snapshot](validation.md#finding-a-decision-in-another-features-words--2026-11-25).

  When the operator's question misses entirely, ChatGPT can ask for the
  saved feature title. Foundry can then show up to two of that feature's
  decisions, ask which applies, and place one changed supporting passage
  beside each affected option. The cleanup walkthrough recovers the editor's
  approval condition in the same lookup. [Agent review and installed MCP results](validation.md#recovering-a-decision-by-its-feature-name--2026-11-25).
  The operator can also give just a few remembered title words. Foundry
  offers up to three matching names and waits for a choice before returning
  any decisions. A fresh agent carried a “yes” confirming the sole named
  option into the installed MCP lookup. [Partial-title walkthrough](validation.md#choosing-a-saved-feature-from-remembered-title-words--2026-11-25).

  After recovering a decision, ChatGPT can ask which other feature relies on it
  and get both the changed decision source and a still-current citation for the
  dependent feature. In the Cleanup example, Editorial handoff still cites
  Mina’s meeting requirement while Ivo’s revised spec needs review.
  [Installed decision-impact walkthrough](validation.md#which-feature-still-relies-on-the-edited-cleanup-decision--2026-11-26).

  On the previous title-blind miss, a fresh reader found Cleanup’s exact
  decision in a local Gemma search over nine saved passages. It was sixth
  on the intended question and ranked higher on both unrelated controls.
  In that earlier run, native task lookup still asked for the feature name. [Gemma comparison](validation.md#trying-local-embeddinggemma-2-on-a-missed-decision--2026-11-26).

  The native, opt-in decision profile now handles that missed question in
  the project’s ChatGPT chat. It recovered the original decision, flagged
  the revised spec and asked for clarification on billing and payroll.
  The first turn saw the tool catalog before Foundry was ready. After startup the chat
  succeeded without a feature hint. A separate Laya trial made batched
  judging faster but missed the intended decision. [Native walkthrough](validation.md#native-title-blind-decision-recovery-in-chatgpt--2026-11-26).

  Mapika 4B Q4 correctly asked on every unrelated request but missed the
  original Cleanup wording after Gemma found its decision. Adding the
  linked sources still missed it. Keep the current ChatGPT reader.
  [Local Mapika comparison](validation.md#mapika-4b-q4-judging-gemma-decision-leads--2026-11-27).

  Inkling 2 Mini Decision recovered the original Cleanup paraphrase and
  asked on billing and payroll. With linked evidence it recovered all five
  applicable decisions available to the reader in the 15-question replay.
  Two applicable decisions never appeared in the native shortlist. The
  desktop workflow keeps Gemma retrieval and the ChatGPT reader.
  [Local Inkling results and the two misses](validation.md#inkling-2-mini-decision-judging-gemma-leads--2026-11-27).

  The November 27 repair lets Gemma offer saved decisions when ordinary
  matching finds only a meeting account or asks for clarification without
  returning a candidate. A fresh desktop chat recovered the edited-copy and
  sealed-manifest decisions without feature names and asked on billing and
  payroll. It used the shared loopback transport after concurrent stdio
  connections contended for the real store. After restoring the usual desktop
  configuration, all five stdio lookups returned the same results.
  [Repair and desktop evidence](validation.md#two-missed-decisions-in-a-fresh-desktop-chat--2026-11-27).

  A desktop maintenance review on the indexed Rust checkout retained the
  operator's test boundary while the fixture decision changed. The first
  handoff search returned only one of the two decisions. The MCP catalog now
  explains how to reopen the current work item in one bounded read. A fresh
  chat used that route to recover both decisions and the coverage finding.
  [Rust maintenance review and handoff](validation.md#keeping-earlier-decisions-through-a-rust-maintenance-review--2026-11-27).

  The original Rust chat subsequently completed one native desktop compaction.
  Before reopening Foundry, it reconstructed a passing regression with both
  current operator decisions. The host carried both decisions verbatim into the
  replacement history. [Compaction receipt and limits](validation.md#real-desktop-compaction-during-the-rust-review--2026-11-27).

  After a missed notebook-only decision, the task-enabled profile gained
  guidance to reopen saved work. The original Rust chat subsequently crossed
  its automatic compaction limit during ordinary source review. On a neutral
  request to continue, its first tool call reopened the current notebook via
  the local Foundry CLI. It applied an unseen decision to a passing regression
  and preserved the earlier constraints.
  [Automatic compaction and mutation results](validation.md#foundry-decision-recovery-after-automatic-desktop-compaction--2026-11-27).

- **Finite desktop qualification complete, 2026-11-23.** A fresh ChatGPT
  desktop project chat verified the real project store and retrieved
  `apply_owned_block` at `src/bootstrap.rs:904`. Through the separate exercise
  store it answered both memory cases against withheld oracles and passed all
  eight fixed reviews. After the MCP read schema was corrected, a fresh chat
  with the updated catalog made both inspections and all seven original reads
  on its first attempt, then passed all eight fixed reviews. Prakarana was
  disabled. The first chat after the binary swap still saw the old description.
  [Project-store receipt](validation.md#fresh-chatgpt-desktop-project-chat--2026-11-23)
  and [first-try read receipt](validation.md#first-try-desktop-inspect-and-peek--2026-11-23).

  The selected development reference hop recovered zero missed Rust targets.
  Retain the current retrieval baseline. A blind wording pair on development
  tasks using existing local vectors remains a possible future diagnostic,
  subject to separate candidate selection. The unopened holdout stays sealed.
  The native five-second hold recorded process-wide IPC after startup
  retirement. Identifying its owner remains the open startup question, and
  the admitting profile stays on HOLD.
  [Development and startup evidence](validation.md#chatgpt-desktop-memory-handoff-rust-use-sites-and-mach-ipc--2026-11-23).

- **Startup timer census, 2026-11-23.** A no-provider native round advances the census row
  "Debugger and process timers" without a source change. A test-only timer preload on the
  pinned host saw, in six startup runs, 45 JavaScript timers created before RPC retirement,
  every one fired or cleared by it, and none created or fired in a 40-second hold after it.
  Teardown adds four shutdown deadlines, all cleared, and a 10-second postmortem deadline
  abandoned at exit. Only the wrapped JavaScript entry points are seen; runtime and addon
  internals, 84 never-observed unknown entries and timers after the handoff stay open
  ([record](validation.md#startup-timer-census--2026-11-23)). Host pin and bridge are unchanged; the admitting profile and
  the rest of the inventory stay on HOLD.

- **Startup early connect, 2026-11-21.** A no-provider native round adopts a fail-closed
  startup network rule for census row 1.
  - **The early connect.** The connect every Bun process in the previous round made before
    host code is libSystem's logging socket, `/var/run/syslog`. It is made when the
    executable's directory is unreadable (inferred from launch-path controls and static
    reading). It stays denied and is now non-fatal.
  - **The new rule.** Any other sandbox network denial now ends the startup host, and the
    journal records the exit code and signal. Twelve classes were shown on bare fixtures with
    the same suffix (inferred for the host). A kill names no destination, and Mach and XPC
    routes are not covered.
  - **Through the actual launcher**, a `SIGUSR1` now ends the host by signal 9, and the parent
    fails closed.
  - **Implementer interpretation, flagged to the owner.** Reading the kernel tripwire as outside
    the rejected API fence is not an owner decision. The owner chose this round, and that
    choice does not decide the reading. Reverting means the constant, the policy oracle and its
    message, the constant pin test and the `SIGUSR1` test
    ([record](validation.md#startup-early-connect-and-fatal-network-denial--2026-11-21);
    [previous round](validation.md#startup-transport-witness--2026-11-20)).
  - The host pin and bridge are unchanged. Mach and XPC routes, the admitting profile and the
    rest of the inventory stay on HOLD.

- **Experimental line merged to `main`, 2026-11-20.** On the owner's instruction,
  [PR #56](https://github.com/dwbimstr/context-foundry/pull/56) merged the
  experimental line through `f06c533` into `main` by merge commit `37a3cd8`, covered
  by the [`455fa03` gates receipt](validation.md#local-gates-on-455fa03--2026-11-20).
  The Dependabot version-update pause is now in effect. Nothing was tagged or
  released ([record](validation.md#merge-of-the-experimental-line-to-main--2026-11-20)).

- **Startup notification owner and pilot v2 decisions, 2026-11-20.** A no-provider
  native round closes the extension runner's deferred credential and MCP
  notifications: a runner bound to the startup owner refuses them, the receipt binds
  `notifications_excluded`, and ordinary RPC still delivers them
  ([record](validation.md#deferred-startup-notifications-in-the-extension-runner--2026-11-20)).
  The new host is pinned; the 26 reference patches now have a recorded order
  ([order](dependencies.md#applied-order)). The owner dropped pilot v2's retrieval
  arms, disabled the host's Apple model provider in every arm, and had the
  variance-based sample method implemented
  ([decisions 18-20](validation.md#owner-decisions--2026-11-19),
  [method](validation.md#calibrated-paired-sample-size-method--2026-11-20)). The
  remaining inventory, acknowledgment and handoff stay on HOLD.

- **Startup census and pilot v2 proposals, 2026-11-20.** A read-only census lists
  what remains before the pilot v2 startup inventory can be frozen, row by row, and
  estimates 9 to 15 more no-provider native rounds; the next is the re-staged round
  for deferred credential and MCP notifications
  ([census](validation.md#startup-inventory-census--2026-11-20)). The addon's
  startup socket pair is attributed statically to Tokio's signal driver, and the
  2026-11-15 sandbox segfaults to a metadata-denying ad-hoc profile, by inference
  ([attribution](validation.md#native-addon-socket-pair-static-attribution--2026-11-20),
  [diagnosis](validation.md#sandbox-profile-segmentation-fault-diagnosis--2026-11-20)).
  The draft contract gains four unfrozen proposals for its freeze inputs
  ([record](validation.md#pilot-v2-freeze-input-proposals--2026-11-20)). Startup
  admission, the acknowledgment and the runtime handoff stay on HOLD.

- **Owner decisions and pending-work round, 2026-11-19.** A read-only sweep listed
  123 pending items; the owner answered sixteen open decisions
  ([record](validation.md#owner-decisions--2026-11-19)). Done in this round:
  - the last F14 split, of `src/learning.rs`
    ([record](validation.md#learning-module-split-f14--2026-11-19));
  - a repair of the intermittent cancellation test
    ([record](validation.md#artifact-cancellation-test-synchronization--2026-11-19));
  - stale-status corrections, draft release notes and compatibility statement, and
    the upstream notice on eleven reference patches
    ([record](validation.md#documentation-status-corrections-and-patch-notices--2026-11-19));
  - encrypted archives of the 2026-11-18 holdout, the G2 run results and the
    2026-11-13 T005 final bundle
    ([holdout](validation.md#t005-second-holdout-encrypted-retention--2026-11-19),
    [batch](validation.md#second-encrypted-backup-batch--2026-11-19));
  - archive branches for the rejected T005 experiments, and ignore rules for local
    tool configuration.

  All eight gates pass on `afa7b38`, which also carries eight of Dependabot's eleven
  updates and fault-injection tests for the pilot's private writers
  ([receipt](validation.md#local-gates-on-afa7b38--2026-11-20)). Spec 010 T001-T002
  are accepted at their written scope, and new named limitations are recorded in
  specs 003, 008 and 009 and the pilot v2 draft. The T005 loss analysis found no
  bounded candidate with a plausible large gain
  ([analysis](validation.md#t005-loss-analysis--2026-11-19)), and the owner closed
  009 T005 without promotion: the baseline stays, it is a named limitation and no
  longer a release condition, and the 2026-11-18 holdout stays sealed. Pausing
  Dependabot version updates took effect with the 2026-11-20 merge to `main`.

- **Catalog refusal binding, 2026-11-19.** The fixed startup diagnostic
  requires the shared catalog refusal before recording catalog retirement.
  An omission control exercised the compiled host and the Rust journal.
  Full startup inventory, durable acknowledgment and runtime handoff remain
  on HOLD
  ([record](validation.md#catalog-refusal-binding-in-the-startup-diagnostic--2026-11-19)).

- **Restricted startup prompt and process policy, 2026-11-19.** The explicit
  profile skips optional scheme descriptions and their executable lookups.
  The startup launcher binds the macOS subprocess-creation denial into the
  policy hash. Native positive controls preserved ordinary RPC. The broader
  inventory, durable acknowledgment and runtime handoff remain on HOLD
  ([record](validation.md#restricted-startup-scheme-descriptions-and-process-policy--2026-11-19)).

- **Native addon socket creation, 2026-11-19.** The compiled host's addon
  made one Unix stream socket-pair call. The differential Tokio fixture
  reproduced the three-descriptor pattern when the Unix signal driver
  was active. Internal function attribution in the compiled addon and
  broader transport qualification remain open
  ([record](validation.md#native-unix-socket-creation-during-addon-load--2026-11-19)).

- **Startup RPC output through teardown, 2026-11-19.** The diagnostic parent
  verifies the single startup catalog on stdout and both stream endings.
  Late parser faults are durable failures even when the host reports
  retirement and exits normally. Native fault cases covered malformed,
  unexpected, repeated, Ready and unterminated frames. Full inventory,
  durable acknowledgment and runtime dispatch remain on HOLD
  ([record](validation.md#startup-rpc-output-through-teardown--2026-11-19)).

- **Remote URL prompt lookup baseline, 2026-11-19.** The earlier pinned host
  checked `ssh`, `gh` and `glab` availability while building optional
  scheme descriptions in the restricted prompt
  ([record](validation.md#remote-url-documentation-lookups-during-startup--2026-11-19)).

- **Fixed startup discovery eligibility, 2026-11-19.** The registry requires
  the Anthropic-only discovery profile and latches changes before new
  discovery work can start. The native host preserved the shared catalog
  refusal and stopped both launch-time and caught late changes. The private
  catalog receipt binds the fixed provider inventory. The transitive
  transport inventory, durable acknowledgment and runtime handoff remain
  on HOLD
  ([record](validation.md#fixed-discovery-provider-inventory-at-startup--2026-11-19)).

- **Durable startup observation prefix, 2026-11-19.** The native observer's
  HOLD row binds the synced prefix through RPC retirement. The journal
  rejects a torn record, a replacement inode and an uncommitted halt.
  The diagnostic still refuses commands. Full inventory, durable
  acknowledgment and the Ready exchange remain prerequisites for opening
  the runtime path
  ([prefix record](validation.md#durable-startup-observation-prefix--2026-11-19)).

- **Startup inventory and acknowledgment sequence, 2026-11-18.** Fresh-context
  authors traced the remaining owner boundaries. Freeze effective provider
  eligibility at the registry and qualify the remaining transitive owners and
  transport routes before opening the private acknowledgment and Ready
  exchange. A native control showed that the web manager can run even while
  its public state stays idle. Startup admission and the RPC runtime handoff
  remain on HOLD
  ([eligibility record](validation.md#built-in-model-manager-eligibility-during-startup--2026-11-18),
  [contract](../specs/003-agent-retrieval-context/contracts/bounded-pilot-v2.md)).

- **Debugger sweep and native socket ownership, 2026-11-18.** The exact
  startup observer stayed free of the debugger sweep through the prior tick
  interval. Ordinary RPC scheduled it when a fixture-backed debug session
  registered. Phased kernel snapshots attributed the three same-process Unix
  descriptors at retirement to the pinned addon load. The broader inventory,
  durable acknowledgment and runtime handoff remain on HOLD
  ([debugger record](validation.md#debugger-sweep-starts-with-session-registration--2026-11-18),
  [native socket record](validation.md#native-addon-socket-ownership-at-startup--2026-11-18)).

- **Fixed runtime providers and debugger timer, 2026-11-18.** The fixed
  startup registry refuses runtime registration and a caught refusal still
  prevents catalog retirement. Ordinary RPC completed the synthetic discovery
  callback. A separate native control saw the debugger idle sweep tick after
  RPC retirement. That control supplied the baseline for the owner-level
  repair above
  ([registry record](validation.md#fixed-runtime-providers-during-startup-observation--2026-11-18),
  [timer record](validation.md#debugger-sweep-after-startup-rpc-retirement--2026-11-18)).

- **Restricted prompt inputs and launch binding, 2026-11-18.** Startup
  observation excludes implicit prompt and file-command discovery and fails
  closed at the prompt preparation deadline. Its journal now binds the exact
  launch inputs. A synthetic extension from that round demonstrated the
  runtime registration issue repaired above
  ([prompt record](validation.md#restricted-prompt-inputs-and-startup-launch-binding--2026-11-18),
  [provider record](validation.md#runtime-provider-eligibility-during-startup--2026-11-18)).

- **Advisor exclusion and prompt inputs, 2026-11-18.** The qualified startup
  observer excludes watchdog and advisor discovery, tools, cost restore and
  late activation. Its Rust journal still halts on the partial inventory.
  Implicit CLI prompt files, templates and a Markdown command were read in
  separate controls. A held personality read outlived the RPC retirement
  receipt. Freeze the profile and qualify each reachable owner and transport
  before the durable acknowledgment and RPC handoff
  ([advisor record](validation.md#advisor-exclusion-during-startup-observation--2026-11-18),
  [prompt record](validation.md#implicit-prompt-inputs-during-startup-observation--2026-11-18)).

- **Advisor startup inventory, 2026-11-18.** The native observer awaited a
  `WATCHDOG.yml` import, started and settled advisor cost restore, and built a
  separate advisor tool pool. The fresh-context proposals selected owner-level
  exclusion and require the complete launch inventory before the private
  acknowledgment and Ready exchange
  ([record](validation.md#advisor-discovery-within-restricted-startup--2026-11-18),
  [contract](../specs/003-agent-retrieval-context/contracts/bounded-pilot-v2.md)).

- **RPC runtime callbacks excluded, 2026-11-18.** Startup observation leaves
  runtime subscriptions and goal reconciliation inactive. The late notice
  reached the real emission path, and ordinary RPC still delivered it. The
  diagnostic still reports session writer failure at teardown. Full inventory,
  durable acknowledgment and runtime handoff remain open
  ([record](validation.md#rpc-runtime-callbacks-excluded-during-startup-observation--2026-11-18)).

- **RPC session callback after retirement, 2026-11-18.** A synthetic notice
  released after private RPC retirement reached the original session callback.
  Its stdout writer had already closed. This was the baseline for the change above
  ([record](validation.md#rpc-session-callback-after-startup-retirement--2026-11-18)).

- **Catalog refusal and Spotlight exclusion, 2026-11-18.** The explicit
  startup profile now classifies the shared catalog GET through the existing
  refusal channel before transport. Holding its reply held catalog retirement.
  Spotlight stays outside that profile and ordinary opt-in still worked in the
  network-denied control. Complete startup inventory and acknowledgment stay
  open ([record](validation.md#catalog-refusal-and-spotlight-startup-exclusion--2026-11-18)).

- **Startup catalog and Spotlight routes, 2026-11-18.** Both native host pins
  attempted the shared catalog GET without a destination receipt. In a synthetic
  Spotlight opt-in, both reported extension and RPC retirement while its fetch
  was held. These were the baselines for the route repairs above
  ([record](validation.md#startup-catalog-and-opt-in-spotlight-route-controls--2026-11-18)).

- **Direct SDK import for startup observation, 2026-11-18.** The compiled host
  now resolves the first-party observer's owner functions through an explicit
  SDK export. The native controls covered the new import, legacy root import,
  extension waits and failures, and ordinary RPC. Complete owner inventory and
  the durable acknowledgment stay open
  ([record](validation.md#direct-sdk-import-for-startup-observation--2026-11-18)).

- **First-party startup extension loader, 2026-11-18.** The pinned native host
  waited for the exact observer's source read. The original factory loader also
  waited for an injected barrier. Both failure controls reaped the host without
  extension or RPC retirement. Enabled transitive work, the admitting transport
  and subscription handoff, and the durable acknowledgment remain open
  ([record](validation.md#first-party-startup-extension-loader-controls--2026-11-18)).

- **Restricted startup RPC retirement, 2026-11-18.** The native source-built host
  waits for its initial command catalog and stdout completion, excludes the live
  metadata subscription and command dispatch, and journals a source-bound receipt
  after extension retirement. Catalog and output holds passed in native controls.
  Complete inventory, the durable acknowledgment and Ready echo remain open
  ([record](validation.md#restricted-startup-rpc-retirement--2026-11-18)).

- **T005 lexical placement disposition, 2026-11-18.** A fixed placement variant
  tested four lexical slots after eight dense offers. The fresh G2 baseline
  matched all 388 retained responses, and the candidate failed both promotion
  gates. It gained 15 and lost 10 located cases, and verbatim bodies fell by one.
  The active baseline and the unconsumed holdout remain available. T005 stays
  open. The record includes the build and worker setup failures, valid comparison
  and cleanup ([record](validation.md#t005-bounded-lexical-placement-fails-development-gates--2026-11-18)).

- **T005 blind holdout sealed, 2026-11-18.** Four fresh-context authors delivered
  400 questions, 200 per corpus. Separate source checks and the unchanged full
  verifier passed. The custodian retains the set; implementation verified only
  the metadata receipt. The set remains unconsumed after the development rejection.
  T005 remains open
  ([record](validation.md#t005-new-blind-holdout-sealed--2026-11-18)). Its encrypted
  archive was built on 2026-11-19
  ([record](validation.md#t005-second-holdout-encrypted-retention--2026-11-19)).

- **Startup RPC command boundary, 2026-11-18.** The startup observation parent
  has no RPC command writer. A separate native control placed raw Ready before
  extension retirement and publication of the first command catalog afterward.
  This was the baseline for the restricted RPC retirement change above
  ([record](validation.md#startup-rpc-command-boundary--2026-11-18)).

- **Restricted startup held watchdog read, 2026-11-18.** In a network-denied
  native control, the restricted host withheld its extension-retirement receipt
  while a synthetic watchdog marker read was held before the OS call; the read
  completed after release and retirement followed
  ([record](validation.md#restricted-startup-held-watchdog-read--2026-11-18)).
  This is one observed path, not complete inventory or admission.

- **Restricted startup watchdog discovery, 2026-11-18.** A network-denied native
  control observed an isolated synthetic `WATCHDOG.md` read before the restricted
  extension receipt, even with `--no-context-files`. It sent no prompt; the result
  does not establish model input, a policy violation or detached work
  ([record](validation.md#restricted-startup-watchdog-discovery--2026-11-18)).
  This discovery path belongs in the still-open startup owner inventory.

- **Restricted startup raw timer counterexample, 2026-11-18.** On the retained
  source-built restricted host, a synthetic extension's raw timer callback fired
  after the extension-retirement receipt, despite managed-timer exclusion
  ([record](validation.md#restricted-startup-raw-timer-counterexample--2026-11-18)).
  The network-denied control sent no prompt. Full owner inventory, startup
  acknowledgment and admission remain open; paid runs and signing stay gated.

- **T005 successful-control dense retention census, corrected 2026-11-18.**
  Including shortened packing decisions, all 169 retained development successes
  had a target-name-covering dense range among their first 16 kept dense units;
  153 had one among the first eight. The earlier selected-only census omitted
  the shortened ranges for 15 successes. This describes original trace ranges,
  not whether a changed cut preserves responses
  ([record](validation.md#t005-dense-retention-census-correction--2026-11-18)).
  No candidate was selected, the consumed holdout was not accessed, and T005
  remains unaccepted.
- **Complete T005 development lexical-depth diagnostic, 2026-11-18.** The
  fixed raw-depth probe now covers all 388 development cases with original
  256-document trace parity. Of 95 no-cover misses, 30 have a target-name-covering
  lexical document below rank 256 and within 4,096; all 30 already filled the
  32-unit placement with dense evidence. This does not select a displacement rule
  or prove delivered-body gains ([record](validation.md#t005-complete-development-lexical-depth-diagnostic--2026-11-18)).
  The consumed holdout was not accessed and T005 remains unaccepted.
- **Pilot v2 task-block sensitivity, 2026-11-18.** The optional power tool now
  accepts explicit within-task paired-outcome distributions in addition to the
  perfect-correlation assumption ([record](validation.md#pilot-v2-explicit-task-block-sensitivity--2026-11-18)).
  The distributions are hypothetical inputs, not measured rates or a frozen
  analysis. Task independence, contrasts, costs, rights and host readiness remain
  open; paid runs and signing stay gated.
- **Pilot v2 stratified power sensitivity, 2026-11-18.** The optional tool now
  handles fixed task strata with distinct outcome assumptions and reports pooled
  and per-stratum sensitivity ([record](validation.md#pilot-v2-stratified-power-sensitivity--2026-11-18)).
  It has not selected or frozen a pilot; actual rates, task independence, contrasts,
  costs, rights and host readiness remain open. Paid runs and signing stay gated.
- **Pilot v2 power sensitivity tool, 2026-11-18.** An optional deterministic
  calculator now reports conservative paired-task sensitivity for explicitly
  supplied binary-outcome scenarios, with repetitions counted as task clusters
  ([record](validation.md#pilot-v2-paired-task-power-sensitivity-tool--2026-11-18)).
  This is not a frozen analysis or selected sample; strata, tasks, rates, cost,
  rights and actual host readiness remain open. Paid runs and signing stay gated.
- **T005 deep lexical placement census, 2026-11-18.** The existing dense-first
  cut filled all 32 units before lexical placement in all eight file-absent cases
  with deeper target-covering documents, and in 164 of 169 successful controls.
  Raising lexical depth alone cannot place those eight target units; the observation
  does not select a displacement rule or establish quality
  ([record](validation.md#t005-deep-lexical-placement-census--2026-11-18)).
  T005 remains unaccepted, and the consumed holdout was not accessed.
- **T005 lexical depth diagnostic, 2026-11-18.** A label-free deeper lexical
  probe reproduced all 202 selected baseline trace prefixes. Eight of 33
  file-absent misses had a target-name-covering document at raw ranks 513–4,096;
  25 had none in that window. This is candidate coverage, not delivered-body or
  quality improvement, and no candidate was selected
  ([record](validation.md#t005-lexical-depth-diagnostic--2026-11-18)). The
  consumed holdout was not accessed; T005 remains unaccepted.
- **T005 lexical clause census, 2026-11-18.** The first 20 eligible tier-2
  documents per retained success/no-cover case show no stopword-only documents
  in the 95 no-cover misses. This bounded tokenizer reconstruction is not a
  ranking replay and does not select a candidate
  ([record](validation.md#t005-lexical-clause-census--2026-11-18)). T005 remains
  unaccepted; the consumed holdout was not accessed.
- **T005 source overlap census, 2026-11-18.** A read-only census of retained
  development cases found that literal question terms often occur somewhere in
  the target file but seldom cover half the question terms near the target name
  in no-cover misses. This is not a tokenizer or ranking test and selects no new
  candidate ([record](validation.md#t005-literal-source-overlap-census--2026-11-18)).
  T005 remains unaccepted; the consumed final set was not accessed.
- **Restricted workspace-scan exclusion, 2026-11-18.** The source-built
  diagnostic refuses this scan when its restricted startup extension owner is
  active; ordinary scanning remains available. The SDK regression, native
  controls, capture-journal path and selected gates pass
  ([record](validation.md#restricted-workspace-scan-exclusion--2026-11-18)).
  The qualified slice was pushed and cache-free replay passed.
  This does not complete the owner inventory or enable startup admission; paid
  runs and signing remain gated.
- **Startup workspace scan census, 2026-11-18.** Retained qualified host
  source shows a conditional workspace scan can outlive its startup deadline;
  the setting defaults off. A network-denied addon control confirmed that its
  timeout promise can settle while an instrumented native directory call is held
  before the OS call. The source-built restricted-host diagnostic likewise emitted
  selected retirement receipts while a matching operation was held. This is not
  a stalled-kernel or capture-journal admission observation; the selected scan is
  now excluded as recorded above, while full boundary qualification remains necessary
  ([record](validation.md#startup-workspace-scan-census--2026-11-18)).
  Complete startup admission, paid runs and signing remain gated.
- **Ordered startup refusal receipts, 2026-11-18.** The child now rejects
  out-of-order attempts, stale journal sequences and previously seen prefix digests;
  native controls and the no-provider qualification passed
  ([receipt](validation.md#ordered-startup-refusal-receipts--2026-11-18)). These
  checks do not independently prove the parent wrote the journal. The qualified
  changes were pushed and cache-free replay passed. Full startup
  owner inventory and its durable acknowledgment/Ready echo remain open; startup
  admission, paid runs, signing and release stay gated.
- **Restricted managed timer exclusion, 2026-11-18.** The prior native host let
  a synthetic managed timeout fire after the extension receipt. The restricted
  profile now rejects managed timeout and interval admission before construction,
  with source, real-CLI, persistence and compatibility checks passing without
  provider calls ([receipt](validation.md#restricted-startup-managed-timer-exclusion--2026-11-18)).
  The qualified code and records were pushed, and cache-free replay passed.
  Raw timers and arbitrary extension work, complete inventory and durable
  acknowledgment remain open; startup admission, paid runs, signing and release
  remain gated.
- **Startup extension dispatch ownership, 2026-11-18.** The restricted profile
  now tracks the exact original `session_start` handler and observer, refuses
  failure, timeout and late starts, and journals a one-use receipt after the
  handler broadcast. Source, real-CLI held/timeout, persistence and compatibility
  checks passed without provider calls
  ([receipt](validation.md#source-owned-startup-extension-dispatch--2026-11-18)).
  The qualified code and records were pushed, and cache-free replay passed.
  Arbitrary extension-spawned work, other events and timers, complete inventory
  and durable acknowledgment remain open; startup admission stays on HOLD.
- **Native extension timeout, 2026-11-18.** On the pinned CLI, a synthetic held
  `session_start` handler outlived its reported timeout while RPC answered a state
  request; the original completed only after release. Raw RPC Ready also precedes
  extension initialization. The current diagnostic still holds admission
  ([receipt](validation.md#native-startup-extension-timeout-boundary--2026-11-18)).
  Original-handler and callback settlement, complete inventory and durable prefix
  acknowledgment remain open; paid runs, signing and release stay gated.
- **Startup plugin-root ownership, 2026-11-18.** The restricted diagnostic now
  drains the original cache reads, preloads, re-warms and synchronous clears before
  closing their entry points. Source, held real-CLI, startup persistence and
  compatibility checks passed without provider calls
  ([receipt](validation.md#source-owned-startup-plugin-roots--2026-11-18)). The
  qualified code and records were pushed, and cache-free replay passed. Other
  discovery and extension work, complete inventory and durable acknowledgment
  remain open; startup admission, paid runs, signing and release remain gated.
- **Startup logger ownership, 2026-11-18.** The explicit restricted profile now
  closes its native local logger, blocks reconfiguration and joins the original
  retention callbacks. Source and native CLI controls, startup persistence and
  compatibility gates passed without provider calls
  ([receipt](validation.md#source-owned-startup-logger--2026-11-18)). This is not
  physical descriptor-release proof or complete startup admission. The qualified
  code and records were pushed, and cache-free replay passed; trusted-extension
  and other owners and the prefix acknowledgment remain open.
- **Startup owner census, 2026-11-18.** Source inspection found that the awaited
  initial plugin-root preload has a detached cache-clear re-warm path, and that
  the current startup-observation profile does not select the older logging helper.
  Trusted-extension and RPC callback lifetimes also remain open. These are source
  findings, not runtime reproductions or a complete inventory
  ([census](validation.md#startup-owner-source-census--2026-11-18)).
- **Startup marketplace exclusion, 2026-11-18.** The restricted diagnostic now
  owns and retires the original synchronous off scheduler; source, actual CLI,
  startup persistence and compatibility checks passed without provider calls
  ([receipt](validation.md#source-owned-marketplace-exclusion--2026-11-18)). Other
  update routes, logging, trusted-extension ownership, complete before-I/O
  inventory and durable acknowledgment with matching Ready echo remain open.
  The qualified code and records were pushed, and cache-free replay passed.
  Full startup admission, paid runs, signing and release remain gated.
- **Measurement.** G2 (388 questions over rust-lang/rust and oh-my-pi, run with
  [`scripts/g2.sh`](../scripts/g2.sh) on the owner's Mac) is now development evidence.
  G1 runs on every candidate. The eight Foundry questions are a smoke check only.
  The working set lives in `datasets/context-foundry-g2-work`, because a macOS
  cleanup of `/private/tmp` deleted the earlier stores
  ([handoff](measurement-handoff.md)).
- **Enable rule (owner, 2026-10-19).** Significantly more located definitions (exact
  one-sided McNemar, p < 0.05/K), no net loss of verbatim bodies, and every response
  within 2,048 tokens. Mean tokens are reported only.
- **Default recipe: complete hierarchy (F4, 2026-10-22).** F4 ran once, as
  pre-registered, on a fresh sealed set of 300 questions: hierarchy located 130
  against cards' 100 (+64/−34, p = 0.0016; verbatim bodies 97 → 128). With G2
  (169 against 136), G1 (PASS on all sets) and the review of its 17 newly lost G1 tasks
  ([evidence](validation.md#f4-and-the-hierarchy-default--2026-10-22)), a profile
  without `representation` now selects `hierarchy-v1`. Address cards stay selectable
  as `cards-v1`.
- **What it costs.** 1.8–2.1 times the units, 5.9 hours of Metal preparation for
  rust-lang/rust against 72 minutes, and a 3.24 GB serving peak against 1.95 GB.
  Existing card stores serve lexical results until `semantic prepare` runs for the new
  recipe.
- **Not candidates.** One score with fusion (185/165 on G2, p = 0.057 against hierarchy)
  is an unmerged experiment that would need its own pre-registration. Its serving
  owner peaks at 4.91 GB on rust, against 3.34 GB for hierarchy and 1.97 GB for cards
  measured the same way ([validation](validation.md#f4-and-the-hierarchy-default--2026-10-22)).
- **Historical loss attribution.** The 79 cap losses, 44 packing losses and 80
  never-retrieved answers belong to the unmerged one-score fusion experiment,
  not the accepted hierarchy arm ([dated receipt](review/g1-fusion-2026-10-22.json)).
  That receipt records hierarchy's own losses separately. Neither histogram is a
  current-baseline measurement; T005 requires fresh identity and trace checks.
  The historical review of hierarchy's 17 newly lost G1 tasks found mostly tier-1
  lexical hits placed behind every dense unit.
- **T005 baseline readiness, 2026-11-11.** The original singleton masters retain
  obsolete units6 semantic recipes. New retained copies now pass complete units7
  preparation and audits using cached vectors, with zero embedding calls and
  unchanged-original readbacks
  ([preparation receipt](validation.md#t005-units7-baseline-preparation--2026-11-11)).
  Fresh admitted-source captures match both frozen corpus manifests, and the
  diagnostic helper passes its synthetic checks
  ([receipt](validation.md#t005-corpus-identity-and-diagnostic-helper-checks--2026-11-11)).
  The fresh G2 off/on pair now passes complete accounting and exact response-byte
  parity, with all 388 traced decisions dense at the pinned revisions
  ([baseline receipt](validation.md#t005-current-g2-baseline-and-trace-parity--2026-11-11)).
  The current semantic G1 comparison also passes all frozen aggregate guards;
  individual losses against the retained current no-profile arm remain explicit
  ([G1 receipt](validation.md#t005-current-semantic-g1-comparison--2026-11-11)).
  All newly lost G1 cases are reviewed, and offline G2 refinement now distinguishes
  exact source ranges, outlines and overlapping loss paths
  ([diagnostic review](validation.md#t005-complete-loss-review-and-refined-trace-attribution--2026-11-11)).
  One packing-allocation candidate family was selected. The fresh 400-question
  holdout is now source-checked, sealed and retained with complete opaque-copy
  readback; the original verifier and its self-tests pass. The initial receipt
  wrapper's count error and both mechanical attempts remain recorded
  ([seal and guards](validation.md#t005-fresh-holdout-seal-and-evaluation-guards--2026-11-11)).
  The one-eighth compact preference passed all eight local gates but failed the
  unchanged G2 body-preservation gate: five more located definitions came with
  42 fewer verbatim bodies. G1 has no gained or lost cases, and the native CLI/MCP
  parity check passes. The candidate is rejected and removed from active code;
  its commit, binary and private evidence remain reproducible
  ([no-promotion receipt](validation.md#t005-compact-candidate-no-promotion--2026-11-11)).
  This first one-variant evaluation is closed. At that checkpoint the fresh holdout
  was not queried or exposed; its local encrypted backup remains verified. No quality
  promotion or broader anchorless improvement is established; T005 remains unaccepted.
  Another repair would need a new bounded selection, not adaptive reuse of this run.
  A later read-only cap-decision census distinguishes per-file refusals before
  global saturation from later bookkeeping flags and corrects one discarded-document
  attribution. It finds no eligible target-covering tier-1 document in the retained
  baseline, so no tier-1-priority candidate is selected
  ([diagnostic receipt](validation.md#t005-retained-cap-decision-census--2026-11-13)).
  The actual same-file occupant inspection now separates structural-fragment
  pressure from broad body/parent/file ordering, with successful controls and exact
  occurrence joins. It supports investigating fragment ordering, without selecting
  a candidate or predicting a gain
  ([inspection](validation.md#t005-actual-same-file-admission-pressure--2026-11-13)).
  A subsequent fixed K = 1 fragment-order candidate passes its focused checks,
  eight local gates, G1 guards and native CLI/MCP parity, but fails the unchanged
  G2 significance rule. It is rejected and remains outside active source; this
  experiment is closed without tuning or querying the fresh holdout
  ([no-promotion receipt](validation.md#t005-fragment-order-candidate-no-promotion--2026-11-13)).
  A retained coverage census now separates dense same-file misses from lexical-only
  discovery and rules out observed provenance truncation. Source proximity is
  insufficient to select a neighbor policy; exact rendered-input/header provenance
  needs checking before another coverage proposal
  ([diagnostic](validation.md#t005-retained-candidate-coverage-census--2026-11-13)).
  Exact no-inference input reconstruction now matches the retained body keys/spans
  and verifies contextual-header evidence outside some cited body spans, including
  successful controls. A concrete delivery rule that preserves independent body
  evidence was subsequently selected as the fixed third/final kept-body declaration-
  prefix variant. It passes development G2 at K = 3, local gates, G1 aggregate guards
  with both newly lost cases reviewed, and native CLI/MCP parity
  ([development receipt](validation.md#t005-kept-body-prefix-development-qualification--2026-11-13)).
  Its sole final trace-off 400-case pair fails the original confidence, paired significance
  and Bun latency guards. The RSS audit using complete native summaries passes the original
  RSS guards and preserves the initially incorrect sparse-log verdict. The experiment
  is closed without promotion: active source retains the baseline, T005 remains
  unaccepted, and the 400-case set is consumed once but still unexposed to implementation.
  No fourth variant, tuning on this set or second final pair is selected. Further
  work needs a new bounded selection and unexposed acceptance evidence
  ([final no-promotion receipt](validation.md#t005-sealed-final-pair-no-promotion--2026-11-13)).
- **Scale.** Publication streams cached vectors (no 2 GiB vector bound) and
  generation v6 interns label-map paths and hashes (rust map 191 → 69 MB). At rust's
  density the next bounds are the mapping-view estimate near 120k files, then the label
  map near 240k and the ANN near 253k. A v5 store needs `semantic prepare` once. That
  rebuilds its ANN, which on G2 located 166 against the original build's 169.
- **Since then.** 48 refactor commits with no intended retrieval change, and six
  dependency updates ([validation](validation.md#architecture-refactor-and-dependency-updates--2026-10-25)).
  usearch 2.26.5 builds a different ANN graph than 2.26.4 from the same cache, so the
  next republish can move G2 as the v6 rebuild did; G2 was not rerun.
  The Scala, PowerShell and pulldown-cmark bundle is implemented and qualified
  through the complete unit comparison and local gates
  ([receipt](validation.md#parser-bundle-and-complete-unit-comparison--2026-11-11)).
  That qualification does not establish a current prepared Gemma store or a new
  semantic-quality measurement.
- **Open.** Local gates are the receipt; pushes from this line start no CI. Since
  2026-10-12, hosted runs came only from Dependabot and from the 2026-10-25 fix
  branches and their pushes to main. The 6,000-file watcher test missed its deadline on
  the M5 Max when disk syncs were slow; `65fd799` batches the watcher's commits
  and it passes in about 35 s ([receipt](validation.md#watcher-test-repair-f18--2026-11-10)).
  The reread symptom seen on the earlier M3 Pro (F18) has not recurred. After a reboot, repeat G2 runs differ in 36 of 388
  rows with equal totals; compare arms within one session.
- **Evidence/profile repairs, 2026-10-25.** Brief enrichment preserves retrieved
  spans/order and the 32-source cap; delivered containing bodies/excerpts can support
  a brief citation. Host configuration forwards explicit semantic/knowledge profiles
  and development admission without enabling maintenance. See the
  [scoped repair receipt](validation.md#preserve-retrieved-evidence-and-selected-profiles--2026-10-25).
  These are correctness repairs; retrieval quality, economics and real-model readiness
  are not inferred from their fixture checks.
- **Freshness and diagnostics, 2026-10-25.** Compact memory lines expose linked-source
  freshness without deleting durable decisions. Existing private traces explain final
  packing decisions, excerpt ranges, unsupported citations and keyed proof outcomes.
  Task-composed memory uses the composition's final snapshot. See the
  [receipt](validation.md#memory-freshness-and-selection-diagnostics--2026-10-25).
  Ranking and caps are unchanged. The later recommendations and pivots are deferred
  with re-entry triggers (owner, 2026-11-06).
- **Dependency cleanup, 2026-10-26.** PR #43 merged the active probe's security pins
  with an immutable pre-refresh manifest reference; historical model receipts stay
  unchanged. The rmcp/Tokio/ureq maintenance subset is included. See the
  [cleanup receipt](validation.md#dependency-and-branch-cleanup--2026-10-26).
- **Parser security repair, 2026-10-26.** `2651fdb` updates pulldown-cmark to 0.13.5.
  Existing stores must explicitly run `repair-index` for search schema 8, then
  `semantic prepare` to refit source-unit schema 6. Old semantic state/cache is
  retained, not served or labeled current; store schema 12 and generation v6 stay
  unchanged. Scala 0.26.3 was deferred, and on 2026-11-06 the owner put Scala,
  PowerShell and pulldown-cmark into one schema bump gated on a unit diff; rmcp 3.7.0
  and uuid 1.29.0 remain deferred. The owner
  authorized this security-only exception to G2 promotion measurement; no quality
  or performance gain is claimed. See the
  [migration and live CLI/MCP receipt](validation.md#markdown-parser-security-and-unit-migration--2026-10-26).
- **Task calibration and local activation, 2026-10-28.** This checkout now has its
  own prepared `.context-foundry` store; release CLI queries with the existing
  explicit profile and development-isolation flag were exercised, including
  exact citation retrieval. The public upstream coding-task pair produced two
  externally correct repairs and actual host usage. Extra native-tool exposure,
  missing reasoning categories and uncontrolled hosted cache prevent clean paired
  economic acceptance; T006 remains open. See the
  [dated calibration receipt](validation.md#paired-coding-task-and-actual-host-usage--2026-10-28).
- **Apparatus-only continuation, 2026-10-29.** The Anthropic-only author restriction
  is removed. The full actual-host no-provider preflight now passes after strict
  delivery, request-accounting, lossless-counter and enforcement-boundary repairs;
  both failed attempts and original calibration evidence are retained. See the
  [dated receipt](validation.md#no-provider-apparatus-preflight--2026-10-29).
  The guard remains fixture-only, not an authorized live-capture adapter; no new
  coding trial is authorized. The pilot's planning choices now have the single
  owner linked below, while live implementation, evidence and authorization remain gated.
- **Pilot contract freeze, 2026-10-31.** The
  [bounded pilot v1 contract](../specs/003-agent-retrieval-context/contracts/bounded-pilot-v1.md)
  owns the frozen policy and input pins; [T006](../specs/003-agent-retrieval-context/spec.md#t006--validate-retrieval-repairs-in-real-coding-tasks)
  records its external digest. This freeze authorizes no pilot implementation,
  materialization or provider calls. Live-capture acceptance, compatibility,
  account/ratecard/launch evidence and explicit scoped owner authorization are still required.
  T006 and economic acceptance remain open.
- **Live-capture implementation, 2026-11-05.** The approved Rust-owned capture
  boundary exists behind the opt-in `pilot-capture` feature and passes its
  actual-host no-provider qualification (14 real-host and 58 unit tests); an
  in-session review's 26 surviving findings are fixed. The owner removed the
  independent-review gate the same day, so missing gate 1 is complete. No provider
  call, credential, view materialization or coding trial occurred; live execution
  stays locked behind gates 2–5. See the
  [receipt](validation.md#live-capture-implementation-and-no-provider-qualification--2026-11-05).
- **Pilot ready for paid launch, 2026-11-06.** The views, manifests,
  contained checker and executor are built and frozen (gate 4), and a
  full-pipeline run without any provider sealed the probe and all eight slots.
  Only owner inputs remain: the credential file, account identity, rights
  approval and explicit spend authorization (probe, then coding). See the
  [receipt](validation.md#pilot-apparatus-and-frozen-launch-inputs--2026-11-06).
- **Bounded pilot v1 completed, 2026-11-06.** With the owner's credential,
  workspace identity, rights approval and two scoped authorizations, the paid
  probe sealed and all eight coding slots ran without a halt.
  - **Apparatus verdict:** a completed, interpretable pilot.
  - **Coding verdict:** all 8 slots passed the independent oracle (A 4/4,
    B 4/4, B−A 0 in every pair). Both arms made the same repair, so the task
    cannot show an effect of the view on correctness.
  - **Tokens and cost:** B used 13% fewer inclusive input tokens in total, but
    pair 1 reverses this, and slot order and cache confound cost. The
    calculated charge at the pinned ratecard was about USD 0.35, against a
    budget-rate spend of 36% of the USD 10 envelope.
  - **Classification:** two arm-A reads of `.` were blocked. The owner kept
    them as constraint violations (2026-11-06), so A stays 4/4. T006 remains
    unaccepted, and the claim ceiling holds. See the
    [receipt](validation.md#paid-transport-probe-and-bounded-coding-pilot--2026-11-06).
- **Owner decisions, 2026-11-06.** The owner settled all 31 pending decisions in
  one pass; the [record](validation.md#owner-decisions--2026-11-06) lists each with
  its result.
  - **Release path:** the signed-package checks (row 4) block release; 010's
    real-model acceptance and the Z.ai gateway leave the release; 005 T005 is
    accepted at its written scope using the `65fd799` gates receipt
    ([acceptance](validation.md#boundary-scope-acceptance-005-t005--2026-11-10)); 009 scale is
    accepted through the Mac Rust preparation and completed replay/change checks
    ([receipt](validation.md#semantic-scale-replay-and-changed-input-acceptance--2026-11-10)); the ad-hoc-signed native script run passed,
    accepting the selected device checks for 009 T008/T009 and 010 T002
    ([receipt](validation.md#native-macos-acceptance--2026-11-10)); it must repeat on
    the signed release candidate. 001 T011 is accepted by the native Mac watch run on pinned rust
    ([receipt](validation.md#native-mac-watcher-acceptance-001-t011--2026-11-10));
    001 T010 is accepted at its written lexical retrieval scope: behavioral selection
    now defaults on with `--experimental-behavior-context=false` opt-out. Supplied
    dense windows and semantic model admission retain their ordinary behavior
    ([receipt](validation.md#t010-singleton-qualification--2026-11-11)). The first
    failed default attempt and the test-only gate continuation remain recorded;
    no semantic-quality or real-agent benefit is claimed. The retained cleanup and
    bounded store-lock repair pass the local gates
    ([receipt](validation.md#derived-writer-contention-after-fork--2026-11-11)).
    The remaining release-path items are to do.
  - **T006:** the [unfunded pilot v2 draft](../specs/003-agent-retrieval-context/contracts/bounded-pilot-v2.md)
    now records the arms, capture requirements and v1 gap repairs. It is not frozen:
    concrete held-out tasks, power/sample analysis, arm readiness, launch pins and a
    costed schedule remain. The
    task-context tasks (003 T007–T009, 008 T003–T005) are to be measured in it. Nothing is spent until the
    owner authorizes a key, rights and a budget.
    Credential-after-claim refusal journaling passes its selected local no-provider
    checks on an owned copy of the exact frozen OMP artifact
    ([record](validation.md#pilot-credential-refusal-durability--2026-11-11)). This
    does not qualify the current installed host or accept pilot v2/T006; other
    apparatus gaps and freeze requirements remain.
    Workspace restoration failures halt at the selected local fixture boundary;
    healthy journal finalization retains unstarted rows, and a failed halt
    append prevents a later success receipt
    ([record](validation.md#pilot-workspace-restoration-and-halt-persistence--2026-11-11)).
    This does not qualify live admission, the current installed host or pilot
    v2/T006; the other apparatus and freeze requirements remain.
    Authority/run-path binding passes its selected local no-provider checks
    ([record](validation.md#pilot-authority-and-run-path-binding--2026-11-11)).
    New launch metadata binds the canonical capture root and chains the
    validated authority digest; historical v1 evidence remains immutable.
    Pilot v2/T006 and the remaining freeze requirements stay open.
    Checker completion and artifact binding pass the selected consumer checks and
    real checker run ([record](validation.md#pilot-checker-completion-and-artifact-binding--2026-11-11)).
    This does not accept the full private pipeline or pilot v2/T006; other gaps remain.
    Checker provenance and retained diagnostics pass the selected local checks
    ([record](validation.md#pilot-checker-provenance-and-retained-diagnostics--2026-11-11)).
    Owned-output permissions and truthful seal/report publication pass their
    selected local no-provider checks on `c399c1e`
    ([record](validation.md#pilot-private-output-permissions-and-terminal-publication--2026-11-11)).
    The receipt separates the originally unqualified stage from its completed
    gate-only continuation, and distinguishes current lexical stores, pinned-host
    fixtures and actual checker outputs. A later native check now qualifies closed
    semantic output trees through the real bounded launcher, current release CLI
    and local Gemma
    ([receipt](validation.md#pilot-semantic-producer-permissions--2026-11-13)).
    The frozen-host private no-provider pipeline regression now also passes,
    including actual checker controls, after an explicit closed-preview archival
    repair ([receipt](validation.md#private-full-pipeline-and-preview-archival--2026-11-13)).
    Its exact frozen executable was recovered from Cargo artifacts and copied to
    stable private storage, resolving the earlier supplied-path mismatch for this
    run without relaxing a pin. The original failure and inputs are preserved.
    The shared worker pre-exec setup now enforces owner-only default creation
    without changing the caller mask. Direct fake-worker writes and the pinned
    native write probe plus normal model calls pass under permissive caller masks
    ([receipt](validation.md#worker-scratch-creation-defaults--2026-11-13)).
    The exact seven-commit snapshot through `69ce9f8` is now published and verified
    by full fresh-clone readback; both older private bundles are finalized locally
    ([publication receipt](validation.md#approved-experimental-publication-and-evidence-closure--2026-11-13)).
    The owner subsequently approved the final fifteen-commit snapshot through
    `966cdf7`; it is published with full fresh-clone readback
    ([receipt](validation.md#approved-final-wrap-up-publication--2026-11-13)).
    The owner selected explicit structured assertions for 008 T004 under the current
    no-model rule on 2026-11-13. The existing spec owns that comparison contract;
    local implementation passes the real-store/CLI/MCP focused checks and all eight
    gates on `ea33a2e`. The pilot v2 draft now maps each of the six task-context
    capabilities to its required contrast; this selects no sample, budget or
    execution. Real-host intervention/outcome acceptance stays open
    ([record](validation.md#structured-task-assertions-008-t004--2026-11-13)).
    The owner-approved four-commit T004 snapshot through `876a3a1` is published with
    full fresh-clone readback
    ([receipt](validation.md#t004-publication-and-current-host-inventory--2026-11-14)).
    Real-host no-provider qualification resumed on 2026-11-14. The installed copy
    identifies as OMP 18.18.1; its sandboxed version check passed. Before bridge or
    integration tests started, the owner prioritized remote publication and storage
    cleanup of `target`, `runs` and Foundry datasets. Cleanup and protected-input
    readback now pass; current models, prepared masters, private outcome evidence,
    task/oracle originals and selected binaries remain available. Older unique
    source/fact stores are compact offline snapshots; retired working caches make
    previous complete-bundle manifests historical. The private retention index is
    `runs/storage-cleanup-2026-11-14/retention-index.json`
    ([cleanup receipt](validation.md#storage-cleanup--2026-11-14)). The selected
    no-provider native continuation has now run: the complete nonignored frozen-host
    suite passes. The first current-host attempt reached the bridge/settings
    boundary but its actual request was refused for an unadmitted beta token.
    The stateless-delegate repair is now qualified at the selected request boundary:
    the same explicit current-host regression passes unchanged admission, the
    frozen-host suite passes and all eight local gates pass on `98157db`
    ([repair receipt](validation.md#stateless-native-request-repair--2026-11-15)).
    The fix and qualification records through `7eda5ed` are published with full
    fresh-clone readback. This stage's build/MSRV intermediates are removed after
    exact binary/evidence readback; runnable diagnostics remain available.
    The original failed wrapper's fake-worker classification is retained and
    qualified by separate gate readback. Complete current-host acceptance remains
    **HOLD**; the frozen live pin and validator are unchanged
    ([qualification](validation.md#real-host-no-provider-qualification--2026-11-14)).
    A test-only continuation now qualifies the same artifact's actual two-generation
    tool conversation through owned numeric-loopback TLS fixtures: full request/
    projection identity, completed-tool history binding, synthetic SSE consumption
    and native prompt completion pass, as do all eight gates on `bb17708`
    ([continuation receipt](validation.md#current-host-tool-continuation--2026-11-15)).
    These are scripted responses and counters; actual-provider economics remain
    unestablished. Subsequent native readback on `40b75c6` now joins both assistant
    entries to their wire response IDs and reconciles all four scripted counters
    plus checked totals. All 29 mutation controls reject, absent reasoning stays
    absent, and both current-host tests and all eight gates pass
    ([native usage receipt](validation.md#native-four-category-fixture-usage--2026-11-15)).
    This is fixture reconciliation, not real-provider economics or complete category
    evidence. Application inputs remain equal to `98157db`; current-host Live
    admission and v2 acceptance stay HOLD.
    Native usage tests/records through `22fa8fb` are published with full fresh-clone
    readback. Their new build/MSRV intermediates are pruned to one standalone
    diagnostic after exact evidence/binary checks; prior application diagnostics
    remain retained. Paid runs and signing remain gated.
    The continuation test/records through `215abcd` are published and verified by
    full fresh-clone readback. Its build/MSRV cache is pruned, with exact evidence
    and runnable-binary retention recorded in the continuation receipt.
    New build intermediates were removed after retaining runnable artifacts.
    Paid runs and signing remain gated.
    Complete coverage of transient library file modes, current installed-host compatibility and
    v2's declared task/arm/host qualification remain open. The installed host now
    differs from the archived pin used by the regression. Pilot v2/T006 remain open.
    Startup-network observation remains open: matching-release source exposes
    partial diagnostics but no established complete early observation/barrier
    ([source finding](validation.md#pilot-startup-network-source-feasibility--2026-11-11)).
    The same boundary has now been inspected at the installed 18.18.1 release's
    associated source revision: constructor fetch injection and refresh settlement
    do not establish an early, complete CLI observation/acknowledgment seam
    ([current-source finding](validation.md#current-host-startup-source-feasibility--2026-11-14)).
    A subsequent owned-artifact probe demonstrates a pre-main `BUN_OPTIONS`
    preload and records/refuses 15 actual RPC-startup fetch invocations locally
    ([preload finding](validation.md#current-host-startup-preload-feasibility--2026-11-15)).
    Its original syntax and destination-specific assertion failures are retained;
    separate readback verifies only the observed calls and normal cleanup.
    This supplies a candidate earlier hook without establishing complete owners,
    non-fetch bypass coverage, drain or parent-journal acknowledgment. Existing
    launcher admission is unchanged; evaluate this seam before requiring a rebuilt
    upstream host. Complete startup qualification remains open.
    Canonical-launcher-permission controls now show native RPC readiness and a
    successful state readback while an actual discovery invocation remains pending,
    then observes abort and a later local refusal. The canonical baseline and delayed
    case exit normally; all ad-hoc-profile crashes and collector failures are retained
    without a claimed runtime root cause
    ([settlement counterexample](validation.md#startup-settlement-counterexample--2026-11-15)).
    The v2 draft now owns the proposed explicit settlement/durable-prefix exchange;
    its owner inventory, drain control and actual parent admission remain unimplemented.
    A subsequent owned-profile control qualifies the existing `disabledProviders`
    setting as a way to reduce built-in discovery while preserving the fixed native
    model selection. Re-enabling Ollama supplies a positive control; the shared
    catalog fetch remains, and extension runtime managers/full generation behavior
    are outside this proof
    ([profile receipt](validation.md#restricted-startup-provider-profile--2026-11-15)).
    The v2 draft can reuse this existing configuration instead of adding a discovery
    subsystem; complete early observation, owner drain and acknowledgment are still
    required. Production configuration and v1 remain unchanged.
    The profile finding through `ed58509` is published with full fresh-clone
    readback. Its three redundant native-library extractions are removed after
    byte/open-file checks, preserving all other evidence and the retained library.
    The canonical fixed-catalog qualifier is now implemented and locally qualified
    on `0b19098`: an explicit artifact-bound profile preserves native identity and
    returns one owned bundled definition. Actual cache red/green, current and frozen
    host consumers, and all eight gates pass
    ([qualification receipt](validation.md#owned-canonical-host-catalog-qualification--2026-11-15)).
    The actual registry waiter is also shown to return before a controlled fetch
    settles; joining observed work qualifies only that subset. Complete owner
    inventory, non-fetch coverage, settlement and durable parent acknowledgment
    remain open. V2 execution, paid runs and owner signing remain gated.
    The qualifier and records through `008b5a3` are published with full fresh-clone
    readback. Its build/MSRV cache and eight duplicate native-library extractions
    are pruned after exact evidence/binary checks; runnable red/green diagnostics,
    all probe findings and required inputs remain retained in the receipt above.
    Native HTTPS controls now establish an alternate SDK warm-up route outside
    global fetch in the trusted-observer profile. The default-export patch misses
    the namespace call, and an end-hook refusal still allows a loopback connection.
    Existing per-provider proxy routing exposes that known warm-up, while a direct
    HTTPS bypass remains
    ([transport findings](validation.md#native-https-startup-boundaries--2026-11-15)).
    Those hooks are rejected as admission gates. Complete before-IO coverage at
    the actual bridge/profile boundary, owner settlement and durable parent
    acknowledgment remain open; no production proxy or protocol is enabled.
    The findings through `0cd6514` are published with full fresh-clone readback.
    Seven redundant native-library copies are removed after byte/open-file checks;
    all other evidence and the retained library remain exact. No Rust cache is built.
    The existing owned qualifier now installs a hash-bound startup diagnostic through
    the actual launcher/capture bridge, with relative preloading and workspace
    restoration for a host root containing spaces. The actual pre-prompt trace
    contains the classified HTTPS HEAD; strict conversation/native-usage checks,
    six malformed-trace controls, frozen compatibility and all eight gates pass
    on `1357756`
    ([actual-bridge receipt](validation.md#actual-bridge-startup-diagnostic--2026-11-15)).
    This qualifies observation and an exact pre-prompt prefix, not before-IO
    enforcement or settlement. The diagnostic file is not the product journal;
    the shared-channel durable startup acknowledgment still remains to implement.
    The qualifier and records through `54b5b8e` are published with full fresh-clone
    readback. Its new build/MSRV cache and two preflight SDK-library copies are
    pruned after exact evidence/binary checks; runnable red/green diagnostics and
    all other evidence remain retained in the actual-bridge receipt above.
    A tested early custom-API model configuration is rejected and removed: the
    native bridge reports `model_selection` before its first captured request and
    still observes the HEAD. The retained diagnostic now checks the complete
    native model digest and configuration bytes and preserves closed fault codes.
    Its current/frozen native consumers and all eight gates pass on `5d9aa0e`
    ([rejection and diagnostic receipt](validation.md#early-capture-api-rejection-and-native-model-identity--2026-11-15)).
    This does not repair warm-up or complete startup admission; the shared-channel
    owner settlement and durable acknowledgment work remains open.
    Diagnostic/rejection records through `786e96d` are published with a complete
    fresh-clone readback. Its new build/MSRV cache is pruned after evidence/binary
    checks, and the retained executable passes the actual native tool conversation
    directly after cleanup without Cargo. The dated receipt above owns deletion,
    retention and resource details. Paid runs, signing and release remain gated.
    The owned qualifier now refuses the known SDK/custom-Agent HTTPS route at
    Agent.addRequest. A committed independent TCP control changes from `[1, 1, 1]`
    red to `[1, 0, 1]` stock/guard/raw, preserving native model metadata; the raw
    socket remains an explicit uncovered route. All four current diagnostics,
    frozen compatibility and eight gates pass on `7f54889`
    ([Agent-route receipt](validation.md#native-agent-startup-refusal--2026-11-15)).
    This is a known-route refusal, not general startup admission. The source census
    distinguishes active tool selection from restricted startup and leaves MCP,
    memory, telemetry, settings watching and callback/timer ownership to qualify,
    alongside the shared-channel durable acknowledgment. V2 remains unfunded.
    Guard and records through `1918830` are published with full fresh-clone readback
    of 403 tracked paths. The new build/MSRV cache and three duplicate SDK libraries
    are pruned after exact checks; all four native diagnostics pass directly from
    the retained executable after cleanup without Cargo. The Agent-route receipt
    owns the resource, deletion and retention details; the wrap-up remains active.
    The static canonical-registration alternative is rejected: it retains the warm-up
    and changes model metadata. The owned qualifier now quiesces the existing native
    Settings owner before bridge Ready, preserving the model while ignoring later
    disk edits; ordinary capture still applies them. The permanent native red/green,
    all five current consumers, frozen compatibility and eight gates pass on `6a9bb15`
    ([settings receipt](validation.md#owned-native-settings-quiescence--2026-11-15)).
    This closes the selected settings-stability repair only. Full startup owner and
    transport coverage, callback/timer settlement and durable parent acknowledgment
    remain open; v2 remains unfunded/unfrozen and paid runs/signing stay gated.
    Settings repair/records through `e3c9540` are published with full
    fresh-clone readback. New build/MSRV and eleven duplicate SDK-library caches
    are pruned after exact checks, retaining runnable red/green diagnostics and
    all other evidence. All five current native diagnostics pass directly after
    cleanup without Cargo; the settings receipt owns counts and retention details.
    A subsequent native deadline check exposes the synchronous Agent guard's stale
    abort callback: the host reaches Ready, then crashes. The repaired guard retires
    the request and queues its refusal through the SDK's error handler; native
    controls observe listener removal and the actual capture bridge survives the
    deadline before its full tool conversation. All five current consumers, frozen
    compatibility and eight gates pass on `61a286f`
    ([lifetime receipt](validation.md#native-warm-up-refusal-lifetime-repair--2026-11-15)).
    The immediate-destruction candidate is rejected. Complete startup owner/transport
    coverage, native-timer settlement and durable parent acknowledgment remain open;
    v2 remains unfunded/unfrozen and paid runs/signing stay gated.
    Lifetime repair/records through `a3538fc` are published with full
    fresh-clone readback. New build/MSRV and six duplicate SDK-library caches
    are pruned after exact checks, retaining runnable red/green diagnostics and
    all other evidence. All five current native diagnostics pass directly after
    cleanup without Cargo; the lifetime receipt owns counts and retention details.
    The fixed read/edit qualifier now disables project MCP discovery before SDK
    construction, excluding unadmitted project commands. An actual-launcher marker
    control changes from both profiles executing to ordinary-only execution;
    existing disk-edit/model checks, all five current consumers, frozen compatibility
    and eight gates pass on `ecdf962`
    ([MCP exclusion receipt](validation.md#fixed-qualifier-project-mcp-exclusion--2026-11-15)).
    Future admitted MCP/task-context integration remains required. General MCP drain,
    other startup owners and durable acknowledgment are still open; v2 remains
    unfunded/unfrozen and paid runs/signing stay gated.
    Project MCP repair/records through `a55c497` are published with full
    fresh-clone readback. New build/MSRV and three duplicate SDK-library caches
    are pruned after exact checks, retaining runnable red/green diagnostics and
    all other evidence. All five current native diagnostics pass directly after
    cleanup without Cargo; the project MCP receipt owns counts and retention details.
    The owned bridge now observes the original credential-prefetch call from its
    trusted factory, requires its non-OAuth completion on the actual namespace before
    Ready and halts a later restart. Actual bridge red/green, eight native fault/
    success controls, all five current diagnostics, frozen compatibility and eight
    gates pass on `5ed922b`
    ([original-prefetch receipt](validation.md#original-credential-prefetch-owner-qualification--2026-11-15)).
    Credential refresh/polling and OAuth integration remain unqualified; complete
    startup admission and durable acknowledgment stay open. No paid run or signing
    is authorized.
    Original-prefetch repair/records through `6367ca5` are published with full
    fresh-clone readback. New build/MSRV and four duplicate SDK libraries are pruned
    after exact/open-file checks; runnable red/green diagnostics and all other
    evidence remain. All five current native diagnostics pass directly after cleanup
    without Cargo; the original-prefetch receipt owns counts and retention details.
    The fixed qualifier installs its off-memory observer before SDK construction,
    then requires the original start's completion on the same Settings/registry
    before Ready. Active-backend/auto-learn settings, missing/foreign/unfinished work
    and restarts refuse. Actual bridge red/green, nine native memory controls, all
    five current diagnostics, frozen compatibility and eight gates pass on `48822e9`
    ([off-memory receipt](validation.md#fixed-off-memory-startup-owner-qualification--2026-11-15)).
    This qualifies only the fixed off profile. Credential refresh/polling, telemetry,
    other backends, native-timer/transport coverage and durable acknowledgment stay
    open. Paid runs, signing and release remain gated.
    Off-memory repair/records through `6761cdb` are published with full
    fresh-clone readback. New build/MSRV and two duplicate SDK libraries are pruned
    after exact/open-file checks; runnable red/green diagnostics and all other
    evidence remain. All five current native diagnostics pass directly after cleanup
    without Cargo; the off-memory receipt owns counts and retention details.
    The owned qualifier now disables telemetry export in its initial configuration
    and checks the actual false setting before Ready. Native trace/log/metric
    markers reach an owned collector only in the enabled control; the launcher
    regression changes from exporting to excluding all three in the owned case.
    All five current diagnostics, frozen compatibility and eight gates pass on
    `2bc27c0` ([telemetry receipt](validation.md#fixed-profile-telemetry-exporter-exclusion--2026-11-15)).
    This excludes exporters in the fixed profile; active-graph drain remains
    unqualified. Credential lifetimes, remaining owners, native timers/transport
    coverage and durable acknowledgment stay open. Paid runs/signing remain gated.
    Telemetry repair/records through `3224b6b` are published with full
    fresh-clone readback. New build/MSRV and fourteen duplicate SDK libraries are
    pruned after exact/open-file checks; runnable red/green diagnostics and all other
    evidence remain. All five current native diagnostics pass directly after cleanup
    without Cargo; the telemetry receipt owns counts and retention details.
    The fixed qualifier now awaits the exact known native warm-up timeout before
    capture Ready and verifies observer removal; it preserves the original timer.
    The actual capture-Ready red precedes every prompt, and five new SDK controls,
    all current/frozen consumers and eight gates pass on `13811cf`
    ([native-deadline receipt](validation.md#known-native-warm-up-deadline-before-capture-ready--2026-11-15)).
    The discarded prewarm promise, other native timers/owners, full transport
    coverage and durable acknowledgment remain open; paid runs/signing stay gated.
    Native-deadline repair/records through `1dc6f14` are published with full
    fresh-clone readback. New build/MSRV and three duplicate native libraries are
    pruned after exact/open-file checks; runnable red/green and all other evidence
    remain. All five current diagnostics pass directly after cleanup without Cargo;
    the native-deadline receipt owns counts and retention details.
    The fixed qualifier now retires native buffered logging and joins its queued
    retention callback before capture Ready, through the existing native setter
    and one immediate turn. Actual-bridge red/green, independent timer/callback/
    marker controls, all current/frozen consumers and eight gates pass on `a989a1f`
    ([logging receipt](validation.md#fixed-profile-native-logging-quiescence--2026-11-15)).
    Native sinks still receive the original warm-up terminal event; original promise
    identity/join remains unproved. Credential lifetimes, other owners, complete
    transport/timer coverage and durable acknowledgment stay open. Paid runs and
    signing remain gated.
    Native marketplace controls now confirm that initial off excludes the task,
    while the prior owned configuration and even a late off override run it.
    The proper native regression fails exclusion on `7dab0cd`. Initial owned
    configuration and final readback are repaired and locally qualified
    ([marketplace receipt](validation.md#fixed-profile-marketplace-update-exclusion--2026-11-15)).
    All current/frozen consumers and eight gates pass on `7863a44`;
    the marketplace receipt owns the green and resource-recovery evidence.
    The actual startup watchdog handle is observed pending early and cancelled
    at handler entry, with real normal/delayed/cancellation-suppressed controls.
    Qualification passes on `b9c7104`; application source is unchanged
    ([watchdog receipt](validation.md#native-startup-watchdog-and-promise-hook-limits--2026-11-15)).
    Three affected gate checks are fresh after the entry refinement; five unchanged
    checks and the unchanged conversation/frozen runtime receipts are reused.
    The watchdog receipt owns that evidence and temporary-library cleanup.
    Watchdog tests/records through `b963af3` are published with
    full fresh-clone readback. The new build/MSRV cache is pruned after verified
    checks, preserving the executable/evidence; the full owner test passes directly
    without Cargo after cleanup. The watchdog receipt owns retention and reuse scope.
    Native promise hooks cannot observe even the synthetic control on this artifact;
    the V8 hook throws NotImplementedError. Those hooks establish no original-promise join.
    The original initial credential-resolver source and catch-return promises are
    now identified and joined by the native consumer on `4682e9e`. Pending and
    rejected synthetic controls, the materialized no-await mutation and the whole
    owner regression pass, with three fresh affected checks and five unchanged
    gates explicitly reused ([resolver receipt](validation.md#original-native-credential-resolver-join--2026-11-16)).
    Resolver tests/records through `2ba7b1c` are published with full
    fresh-clone readback. New build/MSRV and duplicate extraction caches are pruned;
    the complete owner consumer passes directly from its retained executable.
    The resolver receipt owns retention, exact evidence checks and reuse scope.
    The original listener's reserve-policy branch is now joined on `3ac1e4a`.
    Baseline/serial/coalesced controls, exact chain identity and actual setter
    completion pass, including a no-await mutation that fails completion proof.
    The whole native owner consumer and three fresh affected checks pass; five
    unchanged gates and other consumer receipts are explicitly reused
    ([settings-policy receipt](validation.md#original-native-settings-policy-chain--2026-11-16)).
    Settings-policy tests/records through `df6471d` are published with
    full fresh-clone readback. New build/MSRV and duplicate extraction caches are
    pruned, preserving evidence; the entire owner consumer passes directly from
    its retained executable. The settings-policy receipt owns retention and reuse.
    The fixed owned qualifier now retires the original native auth listener and
    joins its initial/queued promises before capture Ready, then requires the
    original SQLite wrapper to close synchronously. Actual-bridge red/green,
    active/retired/queued controls, all current native consumers and frozen33/0/7
    pass on `3f972c9` ([retirement receipt](validation.md#fixed-profile-original-auth-retirement--2026-11-16)).
    Retirement repair/tests/records through `34c574c` are published with
    full fresh-clone readback. Generated build/MSRV and five duplicate libraries
    are pruned; all five current native consumers pass directly from the retained
    executable. The retirement receipt owns cache/evidence and reuse scope.
    Four affected checks are fresh, with four unchanged default-feature gates reused
    on exact inputs. This excludes unused native credential reconfiguration only
    for this fixed profile; physical FD release and general OAuth drain are not
    claimed. Original warm-up promise identity, full transport/timer coverage and
    durable acknowledgment remain open; paid runs and release signing stay gated.
    A fresh [gate/cache readback](validation.md#wrap-up-gate-and-cache-readback--2026-11-16)
    confirms the stateless repair and qualified fixes are already published, with
    unchanged acceptance inputs and retained evidence. Unused target libraries are
    now pruned; the one still mapped by the IDE is preserved. The earlier rejected
    static-registration candidate is not selected again. Complete startup admission
    remains HOLD and the wrap-up remains active.
    The [source-built caller comparison](validation.md#source-built-warm-up-caller-feasibility--2026-11-16)
    led to the [bounded SDK caller owner](validation.md#source-built-bounded-startup-caller-owner--2026-11-16),
    checked across all five generic warm-up sites and normal/error exits. Its
    proposed upstream patch/tests remain reference data; Foundry does not apply it.
    The [separately pinned source capture profile](validation.md#source-built-capture-profile-qualification--2026-11-16)
    now passes its actual no-provider consumers and affected Rust gates. Its native
    auth owner replaces frame-based capture only in this explicit diagnostic;
    current/frozen host pins remain unchanged. Complete transport/timer coverage
    and durable startup acknowledgment remain open, so full startup admission
    stays HOLD. Paid runs, release signing and v2/T006 execution stay gated.
    The linked source-profile receipt owns exact source/build identity, fresh
    versus reused checks, the pre-launch disk stop, publication and cache replay.
    The [journal attestation repair and transport census](validation.md#journal-attestation-readback-and-transport-census--2026-11-16)
    now qualify committed-history readback at the existing seal/finish boundary.
    The generic API fence is rejected after a named DNS route bypasses its hooks;
    source-bound transport ownership and the closed shared-channel startup
    acknowledgment remain required. Full admission stays HOLD. The linked receipt
    distinguishes fresh checks, exact-input reuse and preload-only diagnostics.
    The repair/records are published with full fresh-clone readback. Temporary
    build/dependency trees are pruned while bundled source/notices and runnable
    evidence remain. Direct readback-owner, native probe and source-conversation
    replay pass after cleanup; ABI replay confirms the named DNS bypass again.
    The [shared early capture channel](validation.md#shared-early-capture-channel-qualification--2026-11-16)
    now qualifies one FIFO/sequence owner across the early source preload and later
    extension, with fresh current/frozen/source consumers and explicit gate reuse.
    This is the first exchange implementation slice. The subsequent
    [source-owned durable refusal](validation.md#source-owned-durable-startup-refusal--2026-11-16)
    now journals the known SDK warm-up before transport construction, with real
    CLI append-failure and independent named-DNS controls. This startup-only
    revision cannot deliver capture Ready. The subsequent
    [restricted startup ownership](validation.md#restricted-startup-ownership--2026-11-16)
    qualifies explicit CLI-to-SDK restrictions, the actual one-use session binding,
    MCP/memory exclusion and original credential-usage preparation join. Native
    unrestricted/restricted controls, persistence failures and fresh affected gates
    pass; the receipt separates exact-input default-gate reuse and the disk-guard stop.
    The [source-owned discovery retirement](validation.md#source-owned-startup-discovery-retirement--2026-11-16)
    now qualifies concrete original-operation ownership through timeout/body races
    and detached catalog subscribers in the fixed profile. Native held/error
    controls and the Rust catalog-journal append-failure boundary pass. The linked
    receipt separates fresh/reused gates, initially refused launches and lossless
    cold storage; current continuation pins remain hot and older code can be restored.
    The [source-owned settings retirement](validation.md#source-owned-settings-retirement--2026-11-16)
    now joins original reload/rescope/save work and the original CLI auth/settings
    link before the startup HOLD record. Native held/error/late-start controls and
    all five persistence cases pass; the receipt separates fresh gates and exact reuse.
    The settings fix/records are published with full fresh-clone readback. New
    build/MSRV/SDK caches are pruned; retained units, channel/startup cases and
    both legacy-source consumers pass directly afterward. Restoration inputs remain.
    The [fixed empty-auth lifecycle](validation.md#fixed-empty-auth-startup-retirement--2026-11-16)
    now enforces the selected credential exclusion from construction and retires
    the original admitted calls/store, with native held/error/refusal controls and
    six persistence cases. General OAuth and physical FD release are not accepted
    by this empty profile. Complete inventory, telemetry/update/logging, trusted-
    extension and daemon-presence ownership plus prefix acknowledgment/Ready echo
    remain open; full admission stays HOLD.
    The [source-owned telemetry exclusion](validation.md#source-owned-telemetry-exclusion--2026-11-18)
    now joins the original disabled initialization and rejects exporter activation
    in the explicit restricted diagnostic. Direct OTLP imports, general exporter
    drain and complete startup admission remain open.
    The telemetry fix/records are pushed with full clone readback; new caches
    are pruned and retained executables pass direct replay.
    The [daemon-presence handle fix](validation.md#daemon-presence-immutable-handle-qualification--2026-11-18)
    is qualified at the fixed startup boundary; removing its handle freeze makes
    the behavioral cleanup-substitution test fail. Full inventory, telemetry/update/
    logging, trusted-extension ownership and prefix acknowledgment/Ready echo
    remain open; full admission stays HOLD. The fix is pushed with full clone
    readback; new caches are pruned and retained executables pass direct replay.
    Six historical stores remain in
    lossless local cold storage with restore recipes.
    The empty-auth fix/records are published with full fresh-clone readback.
    New build/MSRV/SDK caches and duplicate native libraries are pruned; retained
    units, channel/startup controls and both legacy-source consumers pass directly
    afterward. Exact restoration inputs and continuation pins remain.
    Discovery retirement code/records are published with full fresh-clone readback.
    New build/MSRV caches are pruned; units, channel, four startup persistence cases
    and both legacy-source consumers pass directly afterward. Exact source inputs
    and current continuation pins remain; older code is losslessly cold-stored.
    The restricted-owner fix/records are published with full fresh-clone readback.
    New build/MSRV trees and duplicate native libraries are pruned; units, channel,
    startup persistence controls and both legacy-source consumers pass directly
    from retained binaries afterward. Exact source restoration inputs remain.
    Complete inventory/lifecycle evidence
    and the full prefix acknowledgment/Ready echo remain open; admission stays HOLD.
    Refusal integration/records are published with full fresh-clone readback after
    an SSH-clone timeout and HTTPS retry. New Rust and duplicate SDK/dependency
    caches are pruned; units, channel controls, startup failure cases and the prior
    source conversation pass from retained executables. Exact source restoration
    inputs remain; the linked receipt separates pre-cleanup DNS proof from replay.
    Shared-channel code/records are published with full fresh-clone readback.
    Both new build trees are pruned; pilot units, native channel controls and the
    source conversation pass directly from retained binaries afterward. The linked
    receipt owns allocation, retention, reuse and remaining exchange boundaries.
    Source-profile code/records are published with full fresh-clone readback.
    New build/MSRV caches are pruned; both source consumers pass directly from
    the retained executable after cleanup. The source-profile receipt owns exact
    retention and replay scope. Earlier caller-owner publication and cleanup
    remain recorded in their receipt.
    Marketplace repair/records through `467bd45` are published
    with full fresh-clone readback. New build/MSRV cache is pruned after exact and
    open-file checks; runnable red/green and other evidence remain. All five current
    diagnostics pass directly after cleanup without Cargo; the marketplace receipt
    owns cache counts, lossless cold retention and restore/readback details.
    Logging repair/records through `fe46c66` are published with full
    fresh-clone readback. New build/MSRV and five duplicate native libraries are
    pruned after exact/open-file checks; runnable red/green and all other evidence
    remain. All five current diagnostics pass directly after cleanup without Cargo;
    the logging receipt owns counts and retention details.
    The settlement finding/design through `2238253` is published with full fresh-clone
    readback; ten redundant native-library copies are removed after byte/open-file
    checks, preserving all other evidence and the prior retained library.
    The preload finding through `9684a58` is published with full fresh-clone
    readback. Its three redundant native-library extractions are removed after
    byte/open-file checks; all other evidence and the generated catalog are retained.
    The selected request repair is finished; unfunded v2 contract preparation
    remains authorized without changing frozen v1 policy or enabling execution.
    A new retrieval experiment still needs a bounded selection and unexposed
    acceptance evidence; the consumed T005 final set cannot be reused. Concrete v2 tasks, margins,
    powered sample, arms, launch pins and rights remain freeze inputs. Paid launch,
    signing/release and owner-held backup restoration remain gated separately.
  - **Hosts and evidence:** the owner's Mac is the work host. The 2026-10-11
    sandbox and its archive are declared lost; F2, F6, F8, F10 and F11 retire.
    Five encrypted backups are built and checksum-verified in
    `~/VSC_DEV/backups/foundry-20261111-retry1`
    ([receipt](validation.md#encrypted-evidence-backups--2026-11-11)). The 2026-11-11
    T005 holdout, consumed on 2026-11-13, has a verified encrypted archive in
    `~/VSC_DEV/backups/foundry-t005-heldout-20261111`
    ([receipt](validation.md#t005-sealed-holdout-encrypted-retention--2026-11-11)). The owner
    retains the recovery private key and handles off-machine copying and authenticated
    restoration; neither is claimed done. The pilot key file is deleted; the owner
    revokes the key.
  - **Dependencies:** rustls 0.23.46 merged to main as `d94b013` (done); zip alerts
    dismissed as not used and Dart 0.3 declined (done); Tantivy 0.27 is accepted
    on experimental after store compatibility, exact G1 neutrality and all eight
    local gates ([receipt](validation.md#tantivy-027-store-compatibility-and-g1-neutrality--2026-11-11)).
    The combined parser update is accepted on `68ed776`: complete corpus/fixture
    snapshots are identical, focused migration checks and all eight local gates
    pass, and the conditional G2 run is not triggered
    ([receipt](validation.md#parser-bundle-and-complete-unit-comparison--2026-11-11)).
    Existing indexes require explicit repair for search9/units7; old semantic
    state remains history until explicit preparation.
  - **Closed or kept:** rows 5 and 6 and the historical CI re-run retire; the
    Nemotron comparison closes (its files are kept); `overview-v1` stays; query-time
    parse cost is a named limitation.


**Representation repair continuation, 2026-10-17:** body-window contexts keep the
region's own declaration when over budget (`+context2`), and long overviews keep
each declaration's documentation summary and the file opening (`+overview4`). The
eight public questions were rerun with real EmbeddingGemma 2 on Apple M3 Pro Metal:
overview and complete hierarchy both stay at **4/8** before and after; experimental
lexical stays 4/8 and default 1/8. Dense target ranks move both ways, so no retrieval
gain is claimed. Lexical ranking variants that gained Q4–Q6 each lost Q0 and were
reverted. Owner-scope refinement ordering is live (the 4,096-vector cap bound twice)
and stays. See the [repair receipt](validation.md#representation-repair-and-lexical-ablation--2026-10-17).

**Runtime repair continuation, 2026-10-17:** code `81c20ad` preserves independently
scored file bodies alongside lexical owner hints and admits task relationships with
their source dependencies under one allowance. `d72f3bb` keeps store ownership until
index-writer shutdown finishes and strengthens the two-relationship regression.
The real-model fixture passes all four cases in both arms, with actual owner/file
competition, exact bytes, bounded output, worker cleanup and zero-call replay.
All five final local gates pass: 1,174 tests, zero failures, 28 ignored; seven real
framework/runtime checks also pass. Earlier failed gates remain in the
[repair receipt](validation.md#evidence-admission-and-owner-cleanup--2026-10-17).
The public eight-question benchmark was not rerun; broader retrieval and economics
remain open. Physical Mac/GPU acceptance is a gap. FOLLOWUP protocols stay parked.

**Callable evidence continuation, 2026-10-16:** runtime code `f782dda` improves
both public experimental lexical delivery and real Gemma 2 file-overview delivery
from **3/8 to 4/8 at 2,048 tokens**, preserving Q0, Q2 and Q7 and adding Q3. The
repair keeps already discovered, disjoint documents of the same exact callable
together before lexical cuts and after dense interleaving. It adds no model,
dependency, candidate slots or output allowance. Default lexical remains 1/8;
historical full-hierarchy delivery remains 2/8 and was not rerun.

The final public lexical check delivers 16,151 tokens versus 16,177 across eight
questions; the real overview check delivers 16,242 versus 16,289. These are source-
evidence counts, not coding-task success rates or provider savings. Unchanged
real-model replay reuses all 274 inputs and partitions in 4.551 seconds with zero
embedding calls/tokens. Verbatim source hashes/ranges, response budgets and worker cleanup
pass. The final model comparison reuses verified baseline observations from the
preceding paired run; no latency benefit is claimed. Read the
[retrieval receipt](validation.md#callable-passage-preservation--2026-10-16) and
[machine-readable results](review/owner-retrieval-2026-10-16.json) for local gate
results, exact identities and reproduction commands.

A bounded coarse-vector callable localizer was also tried and removed: the real
model stayed at 3/8. Its patches, traces, negative results and failed development
checks remain under
`/workspace/.context-foundry-tools/validation-runs/owner-retrieval-2026-10-16/`.
`merged-model/` holds the retained candidate; `final-lexical2/` holds its lexical
comparison. The focused suite passes 445 tests; all five full local gates pass on
Rust 1.97.0/1.90.0, with 1,173 tests passed, zero failed and 28 ignored. All 54
gateway tests pass under uid 1000. Native Mac/GPU acceptance is a gap.
No private archive or parked FOLLOWUP protocol was used.

Next retrieval work is Q4–Q6: finding the correct file does not reliably identify
the needed implementation, and stemmed term coverage did not fix it. Q1 remains
excluded by unchanged admission, while all eight remain in the denominator. Broader
retrieval acceptance, representative inference, task quality and total provider
costs remain open. Partial overlaps and greedy full-form packing also remain.
Unrelated [FOLLOWUP](../FOLLOWUP.md) protocols stay parked.

The preceding budget repair (`c258026`, diagnostic correction `1f0827c`) established
2/8 → 3/8 and improved identical-source delivery: 27 instead of 36 calls, and
6.48% fewer delivered tokens, at a 512-token allowance. Those results and the
274-vector preparation receipt remain in
[validation](validation.md#budget-allocation-and-evidence-preservation--2026-10-16).
Neither this continuation nor the previous one establishes complete task economics
or a release.

**Earlier managed-host continuation, 2026-10-16:** the published Codex sandbox passes the portable
Linux setup checks. The owner selected the existing managed agent runtime as the
coding host; Foundry stays local and is callable through its CLI. A public seeded
repair passes the external checker in both baseline and Foundry arms, but provider
tokens/billing are unavailable and no economic benefit is established. OMP and a
separate Codex CLI login are not prerequisites for this managed path. Read the
[current receipt](validation.md#managed-host-and-gateway-continuation--2026-10-16)
before the historical checkpoint below. Work remains on
`experimental/context-ecosystem`; the parked items in [FOLLOWUP](../FOLLOWUP.md)
and the native macOS/GPU gap remain. Do not fetch the private resume archive.

At the 2026-10-11 checkpoint, the owner requested a pause, a portable handoff and
continuation in a new context. **This is not completion of the six acceptance
gates.** That session stopped model experiments; later authorized runs are recorded
above. Start here, then read `AGENTS.md`, the
constitution, [validation](validation.md#realistic-acceptance-continuation--2026-10-11)
and the [current inventory](context-ecosystem-plan.md#pending-work-inventory--2026-10-10).
Use the strongest available reasoning/coding model and inspect actual artifacts.

## Cloud continuation — 2026-10-12

A Claude Code cloud session continued from `16d7f0a` on branch
`claude/festive-cannon-ladw9u`. Its work was merged into `experimental/context-ecosystem`
through [PR #11](https://github.com/dwbimstr/context-foundry/pull/11) (`ea86fc6`) and
[PR #12](https://github.com/dwbimstr/context-foundry/pull/12). By owner decision the line
was then merged into `main` through [PR #13](https://github.com/dwbimstr/context-foundry/pull/13)
(`a691ab3`); experimental remains the working branch. It used public inputs only. GitHub Actions is now unavailable by owner decision, so a local
`scripts/gates.sh` receipt replaces CI (see [CLAUDE.md](../CLAUDE.md)).

- **Step 1** is closed.
- **Step 2:**
  - The frozen corpus is commit `ebf28f8`, and the lexical baseline reproduces (1/8,
    and 2/8 experimental).
  - The RRF candidate is implemented and tested as `9ccefcc`, then reverted by
    `ef524b9` until it is measured.
  - The dense measurement needed `avx512_bf16`, which the session's VM lost when it
    restarted. A 2026-10-14 cloud session with `avx512_bf16` ran it: the candidate and
    the interleave arm both deliver 2/8, so the candidate stays reverted.
- **Steps 3 and 4** also need public archives that the session's proxy refused.
- **Step 7's** cause, Spotlight indexing, is fixed.

Every remaining item is in [FOLLOWUP.md](../FOLLOWUP.md) with its blocker and resume
commands: F10 and F11 for steps 3 and 4, F2 for step 5,
F4 for step 6, and F7 and F8 for the native and capsule work. F9 records step 2's
measurement. Results are in [validation](validation.md#cloud-continuation--2026-10-12).

## Code and working state

Repository: `/Users/satishlomte/VSC_DEV/context-foundry` on the owner's Mac (the
2026-10-11 checkpoint used `/workspace/context-foundry` on the sandbox, now lost);
branch: `experimental/context-ecosystem`.
The 2026-10-11 checkpoint's tested implementation was `6ac60d8`, with documentation
commits after it. The line has since gained code changes from the 2026-10-12 cloud
session:
- Clippy 1.97 fixes (`72c4319`);
- the no-default-features build fix (`f491821`);
- dependency updates (`b432f46` and later);
- the `sha2` 0.11 migration.

The current tested code is the latest commit with a local gates receipt in
[validation](validation.md#local-gates-receipts). Relevant 2026-10-11 commits, in order:

- `bc10986`: held-descriptor Mac model loading and native lifecycle fixes.
- `f75f14c`: independent native CPU/model checks and 128-file calibration.
- `8ef3acc`: bounded hierarchy resume plans and structural-fragment roles.
- `c2337f7`: bounded full-corpus native driver; this driver has **not run** at scale.
- `e7a1b59`: foreground-release notification, shutdown and watcher restart handling.
- `6ac60d8`: current owner scopes and coverage-independent experimental interleaving.

Preserve file-first hierarchy publication, exact-input cache identity, zero-call
unchanged replay, freshness-checked router/caller/test evidence, coarse excerpts,
acronym matching and CLI worker reaping. Default context requests remain 2,048 tokens; the budget repair raises the implicit
ceiling for explicit requests to 32,768. Hierarchy/body
role metadata uses `kinds2`; overview/address recipes retain `kinds1`.

## Actual acceptance state

| Gate | Verified now | Still required |
| --- | --- | --- |
| Retrieval | Complete real hierarchy: 274 admitted sources, 13,822 vectors, 14,453 locations. Complete original, role-only and owner-scope arms deliver 1/8; coverage-independent interleaving restores 2/8. Historical experimental lexical was 2/8; the 2026-10-16 budget repair reached 3/8, and callable passage preservation now reaches 4/8 at the same 2,048 tokens. The separate real-model overview comparison also reaches 4/8. Default lexical remains 1/8. | Effective general repair and independent acceptance. All eight stay in the denominator; one historical source is excluded by unchanged private-key policy, so admitted ceiling is 7/8. Do not bypass admission or relabel outlines as body evidence. |
| Host tasks | Historical Qwen3-4B pair fails both unchanged external oracles. The managed-runtime public seeded repair passes in both arms; provider usage is unavailable. | Representative correct completions and complete provider accounting, now owned by 003 T006 and pilot v2. The private stronger-model protocol (F2) was retired on 2026-11-06, and F3 moved to T006. |
| Representative scale | Exact overview fitting covers 67,663 admitted Rust/Go sources; 60,735–65,959 distinct inputs / 14.65–15.86 million tokens. | Owner decision, 2026-11-06 ("Accept the Mac rust run"): scale is accepted through the complete hierarchy-v1 Rust preparation and the [completed Mac replay/change check](validation.md#semantic-scale-replay-and-changed-input-acceptance--2026-11-10). No complete 67,663-source model run exists; that corpus and Linux x86 scale are a named limitation. |
| Economics | Identical-source CLI delivery improves by 25% fewer calls and 6.48% fewer delivered tokens at 512 tokens. Provider/task benefit remains unproved. Failed attempts and unknown usage are retained. Selected history totals 71 requests, including the latest 13; 66 complete and five unknown. | Demonstrated completion benefit with bootstrap, acquisition, retrieval, maintenance and failed attempts included. Smaller failed prompts are not a benefit. |
| Evidence | Bounded source call postings, conservative Python aliases, router dependency proofs and revision-bound execution snapshots; eight real framework/execution checks pass. | 005 T005 is accepted at its written scope ([receipt](validation.md#boundary-scope-acceptance-005-t005--2026-11-10)); broader collectors, frameworks and cross-language resolution are named limitations, and realistic task outcomes belong to pilot v2. Unsupported/dynamic cases remain explicitly incomplete. |
| Mac/GPU | Earlier runner evidence includes CPU/Metal parity and native CPU pressure (runs 38207948408, 38209502529). The owner's physical Mac now passes the selected ad-hoc-signed native CPU, embedding, generation, calibration/replay and cleanup checks ([2026-11-10 receipt](validation.md#native-macos-acceptance--2026-11-10)); Spotlight was unchanged. | Repeat on the signed release candidate; signed installed-package acceptance (row 4) still blocks release. Global GPU pressure, combined residency, thermal/battery and eviction remain named limitations (owner, 2026-11-06, "Script checks only"). |

The complete small-repository preparation accounts for 3,608,991 tokens and
2,710,537 ms of preparation (2,413,715 ms provider time). Unchanged replay takes
3,977 ms with zero calls, tokens, partitioning and worker acquisition. Every
role/scope/interleave comparison preserves all current input keys and spans.

Latest focused checks: 252 library + 93 semantic-retrieval + two attribution + four
watcher tests pass, along with all-target Clippy, formatting and documentation links.
The unchanged 6,000-file Linux watcher test passes in the 29.89-second four-test run.
These checks do not close retrieval, host-task or scale acceptance.

[Native run 38176235770](https://github.com/dwbimstr/context-foundry/actions/runs/38176235770)
at `f75f14c` uses macOS 15 arm64 / Apple Paravirtual Metal. Five matched CPU/Metal
inputs, including 8,192 tokens, have minimum cosine 0.9999949405. Owned generation
records real GPU allocation and initial/change/restart/revert reuse. The overall job
**fails** CPU-pressure acceptance: its initial idle threshold never reaches 30%.
The cause is unresolved, not proven environmental; no threshold was relaxed.
The 128-file sample needs 744.804 provider seconds for 30,726 tokens (41.254 tokens/s);
a repeat with Spotlight stopped (run 38209502529) measures 41.584 tokens/s.
Do not launch the proposed full Mac batch-one run within a two/three-hour budget.

[Default Rust CI 38178644843](https://github.com/dwbimstr/context-foundry/actions/runs/38178644843)
at `e7a1b59` **passed** on both Ubuntu and macOS (completed 22:32:49 UTC), including the
Mac watcher test that failed at 5,806/6,000 files in the earlier `bc10986` run. That is
one passing Mac run, not a repeated measurement. It does not include `6ac60d8`;
[CI 38205296934](https://github.com/dwbimstr/context-foundry/actions/runs/38205296934) at `1b5f0b1`
covers that code and passes on Ubuntu (1,147 tests) and macOS (1,248 tests), watcher included.

The native CPU-pressure test passed in native runs at `4dd9da9` and `4dab8e4`, with idle
at 9%. It failed at `bc10986` and `f75f14c`, with idle at 84–100%. All four used the same
runner image and stage order, and the commits between them touch neither the sampler
nor the test. Native run 38205301244 records process snapshots: Spotlight indexing
the job's own build output occupies the host (idle 0–2%). The workflow now stops
Spotlight on the ephemeral runner before building, and
[native run 38207948408](https://github.com/dwbimstr/context-foundry/actions/runs/38207948408)
passes the whole native job at unchanged thresholds (idle 2%, recovered 27%). See
[validation](validation.md#realistic-acceptance-continuation--2026-10-11).

## Evidence and portable package

Owner decision, 2026-11-06 ("Declare both lost"): V11, the capsule and the portable
archive below were on the 2026-10-11 sandbox and are lost. This section records what
they held; it is not a restore procedure.

Set `V11=/workspace/.context-foundry-tools/validation-runs/realistic-delivery-v11`.
The private `V11/resume-capsule/` held handoff scripts, patches, hashes, source
snapshots and sealed evaluation data. None of these unrun patches is silently applied.
`preserved-files.json` identifies their exact bytes. Important evidence directories:

- `foundry-hierarchy-complete-01/`: original complete baseline, index and frozen binaries.
- `foundry-hierarchy-roleonly-01/`, `foundry-hierarchy-ownerscope-01/`,
  `foundry-hierarchy-fusion-01/`: separate immutable comparisons and attribution traces.
- `native-macos-38176235770/`: raw native artifacts, numerical comparison and assessment.
- `rust-ci-38178644843/`: a snapshot taken while run 38178644843 was still running. The
  run finished successfully on both platforms, as recorded above and in validation.
- `qwen3-body-reads-pair-2048/`: latest negative host pair and accounting.
- `evidence-framework-checks/report.json`: eight actual framework/execution checks.

The portable `/workspace/context-foundry-resume-20261011.tar.gz` preserved the v11
receipts/stores/binaries, handoff work, source corpora/manifests, selected historical
host receipts and an offline Git bundle. Its adjacent `.sha256` file verifies the
archive. Read `RESTORE.md` inside before extraction. Public model weights, general
build caches and installed OMP/Bun/Rust dependencies are excluded. Restore original
absolute corpus paths to preserve source/store identity; do not casually rewrite
profiles or claim cache equivalence across different worker descriptors/hardware.
The archive is private handoff material, not a Git/release artifact.

## Where to continue

Owner decisions, 2026-11-06 ("Mac only, drop sandbox"; "Declare both lost"): continue
on the owner's Mac (Apple M5 Max, 64 GiB) in `/Users/satishlomte/VSC_DEV/context-foundry`.
Private corpora, datasets and stores stay at their absolute paths under
`/Users/satishlomte/VSC_DEV` ([CLAUDE.md](../CLAUDE.md)). The 2026-10-11 sandbox and its
archive are lost; do not try to reach either. `scripts/cloud/sandbox.sh` and
`fetch-resume.sh` are retired.

If the Mac is unavailable, use a Claude Code cloud environment as a fallback. It has
no private evidence, so G1, G2 and pilot runs wait for the Mac. It is versioned in
`scripts/cloud`:

| File | Use |
| --- | --- |
| [`sandbox.sh`](../scripts/cloud/sandbox.sh) | Retired 2026-11-06 (the sandbox is lost); kept as the record. Do not run it. |
| [`setup.sh`](../scripts/cloud/setup.sh) | The environment's setup script. It installs Rust 1.90, libclang/CMake, the pinned llama.cpp object store, the pinned public models and 013 files, OMP/Bun, and the locked Cargo dependencies. |
| [`environment.env`](../scripts/cloud/environment.env) | The environment variables. They hold paths only; there are no secrets. |
| [`allowed-domains.txt`](../scripts/cloud/allowed-domains.txt) | Hosts added under Custom network access, alongside the default package managers. |
| [`doctor.sh`](../scripts/cloud/doctor.sh) | Checks a session: the environment variables, host limits, `avx512_bf16`, toolchains and pinned inputs. |
| [`gates.sh`](../scripts/cloud/gates.sh) | Runs the merge gates (`scripts/gates.sh`) with `environment.env` applied, an optional trusted `CF_GATE_ENV` file, and `RUSTUP_TOOLCHAIN` unset; `bash scripts/cloud/gates.sh OUTDIR`. |
| [`fetch-resume.sh`](../scripts/cloud/fetch-resume.sh) | Retired 2026-11-06 (the archive is lost); kept as the record of how a cloud session was meant to fetch it. Do not run it. |

For a prepared environment with tools outside `/opt/cf`, source `environment.env`
first, then apply the local path overrides. The doctor honors `LIBCLANG_PATH`
(a directory or library file); an invalid explicit override fails instead of
falling back to another installed library. Set `CF_SETUP_RECEIPT` to the regular,
nonempty receipt from that environment's actual preparation. Its default remains
`/opt/cf/setup-receipt.txt`; a receipt is not a substitute for the other checks.

An indexing/retrieval setup that deliberately omits generation weights can set
`CF_GENERATION_REQUIRED=0`. The doctor then reports generation as unconfigured and
unvalidated. The default still requires `CF_GENERATION_GGUF`, and invalid policy
values fail. Restore `CF_GENERATION_REQUIRED=1` before any generation validation.
These overrides do not change worker profiles, model identities or acceptance
requirements.

For full gates in a different layout, set `CF_GATE_ENV` to a trusted, non-secret
shell environment file that applies the local paths after `environment.env`.
Prepend the actual Rust 1.97 bin directory to `PATH` there; the gate runner then
prepends the actual Rust 1.90 directory for its MSRV checks. The wrapper unsets
`RUSTUP_TOOLCHAIN` after both files. Incremental compilation and dev/test debuginfo
must remain `0`; invalid overrides fail before any gate starts. Missing, unreadable,
empty or non-file overrides also fail. `OUTDIR/env.txt` records the override path
and SHA-256, selected effective settings and compiler paths, excluding private
archive configuration and arbitrary exports. Never place credentials in the file.

An Anthropic-hosted VM has about 4 vCPUs, 16 GB RAM, 30 GB of disk and no private
evidence. Steps 3–5 below (F10, F11, F2) were retired on 2026-11-06, so none of them
needs a larger host. Revision-5 (`avx512_bf16`) jobs stay parked until the owner
provides a Linux host.

[`CLAUDE.md`](../CLAUDE.md) gives agents the session rules for both places.

## Resume in this order

This is the order as of the 2026-10-11 checkpoint; it is superseded. Take next steps
from [Current status](#current-status). What became of each step:

- Step 1 now runs on the owner's Mac (M5 Max, 64 GiB), not the sandbox.
- Step 2 was measured as F9 on 2026-10-14; its capsule is lost with the archive.
- Steps 3 and 4 (F10, F11) were retired on 2026-11-06 ("Accept the Mac rust run").
- Step 5 (F2) was retired on 2026-11-06 ("Retire F2; F3 to T006").
- Step 6 is superseded by F4, which passed on 2026-10-22.
- Step 7's capsule patch was retired with the archive (F8).

1. Verify branch/HEAD/clean status and the latest local gates receipt (CI is unavailable). Restore
   prerequisites from [resume instructions](resume.md) and the environment setup;
   this machine uses Rust 1.90, four CPU quota, 32 GiB RAM, no swap. Run only one
   heavy local build/index/model experiment at a time. Do not include compilation
   or competing inference in model throughput measurements.
2. Complete/review the separate document/body RRF experiment from
   `resume-capsule/foundry-document-body-rrf/RESUME-WIP.md`. Its patch is explicitly
   **NOT READY TO APPLY**, uncompiled and incomplete. The helper fragment is also
   uncompiled. It needs plumbing, type fixes, focused tests and contract updates.
   Proposed fixed policy: RRF constant 60, one-based ranks, exact current lexical
   document overlap plus independently scored Body evidence, deterministic ties,
   ordinary/refined deduplication, before existing destructive quotas. Preserve
   ordinary Body candidates outside refinement scopes; do not manufacture ownership,
   inherit parent cosine as body cosine, or increase existing work/output bounds.
   Current traces identify Q0 excerpt/selection loss, Q3 packing loss, Q4 a called
   helper outside the selected owner, Q5 missing constructor and Q6 unobserved target.
   Read the preserved actual trace analyses; do not tune thresholds on expected labels.
3. Review `resume-capsule/linux-batch-resume-handoff.md`. Compile its small read-only
   cache exporter against the current semantic rlib, then run the prospective
   batch-one/eight calibration on the same 128 source files. **Neither exporter
   compilation nor calibration ran.** The fixed selection requires identical keys,
   tokens, locations and zero-call replay; cosine >=0.9999, normalized finite vectors,
   at least 1.10x provider throughput, no more than 1.05x preparation wall, four threads,
   8 GiB worker ceiling, 600 seconds per arm / 1,500 seconds total. Eight pure control
   mocks pass, not real-model acceptance. The batch-aware full driver is a separate
   reviewed-but-unrun file; original `V11/run-full-overview.py` remains unchanged.
4. Declare and actually run the full Linux overview job after calibration. Use a
   fresh store, 512-token overviews, explicit 512 MiB cache, same SIMD revision-5
   function and the empirically selected scheduling batch. The original batch-one
   estimate was roughly three provider-hours plus overhead; declare a realistic wall
   budget, preserve partial phases and stop below the disk reserve. It needs at least
   2.75 GiB free before starting. Full overview completion does not imply body coverage.
5. Run the prepared stronger host pair from `V11/stronger-model-research/next-run.md`.
   The Qwen3-Coder-30B-A3B Q4_K_M runner streams the pinned 18,556,689,568-byte model
   into a sealed memfd, then uses one CPU server/32K context. **No acquisition or pair
   ran.** Its complete outer budget is 4,200 seconds, each task 900 seconds; memory
   admission, OOM/swap/pressure, exact model/template and genuine native tool calls
   must pass. Preserve all older negative/unknown costs. Both unchanged oracles,
   real edits and complete accounting must pass before comparing completion costs.
6. Freeze final candidates explicitly before releasing the sealed independent
   48-question set. Root has not read its questions/labels; **no evaluation ran**.
   Preserve the fixed 2,048-token budget, at most three comparisons, paired test and
   simultaneous interval, token/resource/latency guards. Its conservative interval
   needs at least 13 gains and zero losses out of 48. Do not alter the protocol to
   manufacture acceptance. These questions do not replace unavailable private G2/G1.
7. Review the unrun native CPU diagnostic patch under
   `resume-capsule/foundry-native-cpu-diagnostics/`. It logs actual admission counters,
   self CPU and bounded process-name snapshots in explicit tests only. Investigate
   the failed prerequisite without weakening policy. Separately, the committed driver now
   records bounded `top` snapshots, process names only, just before and after the
   CPU-pressure test. They identify Spotlight indexing as the busy host activity, and
   the workflow now stops Spotlight on the runner. The capsule patch is still unapplied.

Sealed identities (hash verification does not authorize inspecting labels):
manifest `01a9ad47473c0b99f82bee5f2fabf67cf96c86134e9627c63bd50cb67d80d429`;
seal `5d599fb9d13a9950233491dd8c4881ef44cbcdbb06287ba64cd0bcc0c836da22`;
protocol `7bb60b43908269410cfdb29bc35086f9da684d9c0d480086907ee3c97c9d02a0`.
No local live model, indexing or experiment process was left running. Pre-existing
PID-1-owned zombie entries are not live workers and were not claimed or signaled.
