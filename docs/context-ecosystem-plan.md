# Context Foundry ecosystem plan

Planning direction, 2026-10-09. Start with retrieval, then extend the same evidence
and measurement discipline through task state, working context and durable memory.
The owner authorized execution on 2026-10-09 (“go for 1 then 2 and onwards”).
This sequence is not implementation or acceptance evidence.
The numbered specs own behavior and tasks; this document owns their cross-spec order.
At the time this plan was written, its first three tasks were active.
Use the [current capability map](architecture.md#capability-map) and
[handoff](resume-context-ecosystem.md) for what has since landed. The owner's subsequent instruction
authorizes experimental sandbox implementation of later milestones without waiting
for measurements or gates. Their concrete contracts are refined in the owning specs.
Existing acceptance, signing and
release requirements remain in force; 013 remains frozen off. (Owner decision,
2026-11-19, "Close, no promotion": the first of the three, 009 T005, is closed without
promotion; the [revised build order](#revised-build-order) records the outcome.)

The product objective is **verified task completion with faithful evidence and user
constraints, at an acceptable total cost and latency**. Foundry should find the
necessary evidence, keep the current task coherent, recover details when needed,
and make useful knowledge available in later work. Smaller prompts alone do not
establish success.

## From a saved decision to the next correct action

**November 30 goal.** An operator supplies a meeting note and a revised spec
once. In a fresh project chat they ask what they can do now. The answer gives
the condition that governs the action, names the two affected features, shows
which can proceed and asks for the one choice still open. After an explicit
owner answer, another chat can pick up the agreed work, explain why it is
authorized and leave the other feature alone. The user chooses their reader
in their own client. A core Foundry install needs zero local model weights.

This workflow passed on the installed project and an isolated replay of
the release meeting. The receipt separates the two desktop answers from
the OMP and OpenCode connection checks. [Results](validation.md#governing-clauses-and-client-selected-readers--2026-11-30).

**Starting evidence.** On the original project store the reviewer question
found the correct decision, `archive-approval-per-revision`, first. The
ordinary quote stopped at byte 69 of 186, after the instruction to keep the
copy. A single `peek` at notebook revision 83 recovered the two sentences
requiring approval for the exact revision and fresh approval after an edit.
Billing and payroll each returned zero ordinary candidates and a clarification.
Their semantic leads included unrelated decisions. These were read-only tool
observations. The [previous desktop outcome](validation.md#reviewer-approval-follows-the-copy-revision--2026-11-29)
establishes the disposition of an edited and an unchanged copy.

| Work in order | Observable finish |
| --- | --- |
| 1. Deliver the governing words. Keep the existing candidate identity, ranking, scope and freshness checks. In ordinary discovery, return the whole selected decision when it fits the existing passage budget. For a longer decision identify the excerpt and expose how to reopen the rest. | One title-blind question about yesterday's approval gets the exact revision condition in the first answer. Check a long decision, a stale source and two unrelated controls. Compare UTF-8 byte ranges with the saved original. |
| 2. Follow a real change to its outcome. Reuse capture, citations, declared dependencies, `change_brief` and the existing mutation guard. | Chat A distinguishes a supported action from an unresolved choice across two features. It quotes both sides of a disagreement when present. Use a real recorded owner answer or wait for an explicit new one. Chat B recovers that answer without hints, applies only the authorized change to a disposable copy and reads it back. Verify the other feature's revision and the old decision's history. |
| 3. Make the workload selectable at the client. Qualify the same evidence with core retrieval and the client's current reader first. Offer local Gemma when the installed owner allows it. Surface the host's economical reader option for the operator who requests one. | Verify a core-only installation with no model artifacts. Demonstrate how two clients sharing one endpoint can request core retrieval or permit the configured fallback without changing the other session. Starting or selecting a reader must neither install weights nor require a second Foundry owner. |
| 4. Check portability at the claimed boundary. ChatGPT desktop is the primary reader. OMP and OpenCode consume the same evidence contract. | Hold the store revision and question fixed. Check each available client's actual MCP connection and compare the returned decision ID, quote, revision and source status. Record model selection and model execution separately. An unexercised hosted tier stays explicitly unqualified. |

**Reader configuration.** Retrieval and answer generation are independent.
Core retrieval uses the existing lexical and declared-relationship paths. The
operator can enable Gemma for local semantic recovery of missing candidates.
A request may narrow an owner's capabilities. It cannot activate an uninstalled
model. The reader gets only the evidence the client requests. Switching readers
does not move the notebook, convert its index or change who can approve work.

| Client | How the operator selects the reader |
| --- | --- |
| ChatGPT desktop project | Use the current chat by default. If the operator asks for a light reader, select GPT-6 Luna for the chat where their account offers it. Foundry reports only evidence about its own store. The desktop owns the active model. [OpenAI model guide](https://learn.chatgpt.com/docs/models) |
| OMP | Select the active reader with `--model <provider/model>`. Its `--smol` flag configures a lightweight role. Setting that role alone does not select it for the current answer. Offer Luna or Claude Haiku from the operator's configured provider catalog. [OMP model roles](https://github.com/can1357/oh-my-pi/blob/5b8d5b8a15ab1711597584aadbdc112c55befed1/docs/models.md) |
| OpenCode | Select the receiving chat or agent's `model`, or launch with `-m <provider/model>`. Its `small_model` can handle auxiliary work such as titles. Record the active reader for the decision question. [OpenCode models](https://opencode.ai/docs/models/) · [OpenCode configuration](https://opencode.ai/docs/config/) · [Claude model IDs](https://platform.claude.com/docs/en/models/overview) |

If a requested tier is unavailable, tell the operator and offer the current
reader. Proceed with a different model only if they choose it. Model IDs
belong to client configuration. The core needs no provider client, API key,
local generation model or background judge. Hosted choices can consume
provider credits. Qualification here uses no separately billed inference.

**What carries over from the roundups.** Jetriever motivates checking whether
a passage actually answers the question. WikiTrace and dependency-tethered
memory motivate reopening the original and rechecking its support after an
edit. The split-evidence study motivates showing conflicting accounts together.
FrontierMemory and SWE-CoWork motivate checking what the *next person can
correctly do*. Keep delivery, answer and executed outcome separate in the
receipt. Reuse the existing note, controls and focused tests. One real handoff
is the finish line for this goal. Broader code-retrieval claims retain their
existing G2 gate. [Jetriever](https://arxiv.org/abs/2611.21478) ·
[WikiTrace](https://arxiv.org/abs/2611.14320) ·
[Dependency-tethered memory](https://arxiv.org/abs/2610.25123) ·
[Split evidence](https://arxiv.org/abs/2611.22245) ·
[FrontierMemory](https://frontiermemory.com/) · [SWE-CoWork](https://arxiv.org/abs/2611.20218).

## Project memory after a handoff

The November 29 continuation took one actual change across task deletion,
project memory and Editorial handoff. A fresh project chat found the work
and the remaining operator choice without names or tool hints.
[Implementation, first miss and verified retry](validation.md#from-deleting-an-original-to-reviewing-the-surviving-copy--2026-11-29).
The owner subsequently chose fresh reviewer consent for each edited revision.
[Policy implementation and desktop check](validation.md#reviewer-approval-follows-the-copy-revision--2026-11-29).

The explicit workspace review mark now distinguishes additions since an
acknowledgment from questions that stayed open. The restore example spans the
core package, the desktop connection and the recovery procedure.
[Implementation and restore evidence](validation.md#what-changed-since-the-last-project-review--2026-11-29).
The owner chose the explicit desktop switch on November 30. [Installed
round trip](validation.md#explicit-desktop-switch-to-a-verified-restore--2026-11-30).

**Product milestone, November 28, 2026.** A returning operator asks,
“What changed while I was away, what does that affect, and what do you need
from me?” Their new chat should give a short, checkable answer even if a
colleague used a different client. Encrypted recovery is one way a user
comes back to a project. The outcome is being able to act on the right
decision with its source and see where an older decision still governs work.

The October DeepSeek editions raised three practical questions. Can the user
take memory to another client? Does a conclusion lose authority when its
support changes? Can the agent show enough evidence without replaying the
whole conversation? The November reports added vocabulary mismatch and
conflicting accounts arriving through different sources. The prior study
pinned 47 repositories and ran two upstream functions locally. The
comparisons below use individual mechanisms from those reviews. Scores
reported for other products do not measure Foundry. [Shared roundup](https://chat.deepseek.com/share/slfambvxsmdvzub4b7) · [Foundry source and dependency contract](../specs/003-agent-retrieval-context/contracts/shared-source-review.md#design-references-and-compatibility).

**Build the change brief first.** On the recovered two-feature fixture the
desktop gave the right answer in 13 tool calls, with 10,993 UTF-8 bytes of
tool-result text and one refused historical lookup. A current decision
can have zero current dependents while a feature still relies on the old
one. The operator needs both facts together. The improved historical
lookup supplies the recovery path today. The meeting and spec slice returns
the single brief in row 1. Row 2 has a verified example linking the packaged
grammar requirement to the Tree-sitter guard and Foundry's production caller.
Row 3 recovered one folder question using the operator's saved wording.
For the remaining question, two passages from the task-deletion feature
repeated the same words. Foundry now offers one different decision in that
case. All seven applicable questions in the historical set returned the
intended decision on the larger snapshot.
[Wording trial](validation.md#finding-the-folder-and-freight-decisions-in-unfamiliar-wording--2026-11-28) · [Remaining folder lookup](validation.md#recovering-the-folder-decision-when-two-passages-repeat-the-same-words--2026-11-28).
[Encrypted handoff receipt](validation.md#encrypted-recovery-and-a-changed-decision-across-clients--2026-11-28) · [One-brief acceptance](validation.md#one-change-brief-from-the-release-meeting-and-spec-edit--2026-11-28) · [Two-repository trace](validation.md#a-change-brief-traces-its-guard-and-caller-across-repositories--2026-11-28).

| Order | What the operator should be able to do | Smallest trial and decision to continue |
| --- | --- | --- |
| 1. Resume and act (qualified on the release handoff) | Give Foundry one real meeting and an edited spec. A colleague confirms a change. Ask what can proceed, which of two features needs review and exactly which choice is open. | Extend the existing workspace review read to return the old and current rules, quoted requirement, surviving support and original handles together. Try it in ChatGPT with unseen wording, two affected features and a similarly worded bystander. For this case target one response within 4,096 UTF-8 bytes plus optional original reads. Preserve both accounts of a disagreement and ask one actionable question. Drop the shorter view if it loses either account or invents a dependency. |
| 2. Follow impact to code (qualified for one guard and caller) | Open the saved guard for a linked feature and find its caller in a second explicitly admitted repository. | A fresh chat followed the grammar-load requirement into both repositories. After a one-character edit it found the stale guard, retrieved its replacement and rechecked the surviving caller and separate release requirement. The caller was established by reading the production call site. Wider impact still needs its own evidence. [Graph](../specs/005-graph-evidence-lifecycle/spec.md) · [Multi-workspace contract](../specs/007-multi-workspace-context/spec.md). |
| 3. Learn the team's wording (qualified for the folder and freight questions) | Find the right rule from a previously unseen paraphrase. Ask when similar billing or payroll language names a different action or object. | On the first observed miss, inspect the candidate list before changing a model. Try a bounded alternate source of candidates only for absent evidence. Compare local judging only where the correct evidence was offered. Count correct decisions, incorrect confident answers and unnecessary questions separately. An extra correct decision with a new wrong recommendation fails the trial. [Local reader comparison](validation.md#inkling-2-mini-decision-judging-gemma-leads--2026-11-27). |
| 4. Carry only what belongs (qualified on the scoped folder handoff) | Reopen an operator-selected body of work in another MCP host and see the same authority, original wording and open question. Keep a private neighboring project out of the result. | Use one admitted scope, one excluded scope and one withdrawn source. Read both clients after the withdrawal. Distinguish a closed backup's date from live state and show what it can restore. The desktop app-server and MCP Inspector now return the same scoped brief across withdrawal and a compact confirmation on an unchanged read. The independently restored backup returns the earlier support. [Two-client receipt](validation.md#refreshing-a-scoped-folder-handoff-across-two-mcp-clients--2026-11-28). Provider tokens and cache charges require their own usage evidence. [Scoped memory](../specs/008-scoped-durable-memory/spec.md) · [Delivery accounting](../specs/003-agent-retrieval-context/contracts/adapter-economics.md). |

For the first slice, reuse the current [review reader](../src/task_context/connections/source_review.rs)
and [decision dependency reader](../src/task_context/connections/dependents.rs).
WikiTrace's original-turn read and Graphiti's historical edges inform the
first row. Foundry uses explicit attribution and operator-confirmed links.
Graphify's merge retains several evidence locations for one edge, useful
for the second row. For the third, Hindsight caps candidate sources and
Jetriever tests whether a passage can answer the actual question. Foundry
can evaluate that question on a bounded local shortlist. The local Inkling
trial with linked evidence found five of seven applicable decisions through
the native lookup and abstained on eight of eight unrelated questions. That
leaves a reason to diagnose the two misses before selecting another judge.
[WikiTrace, Graphiti and Hindsight code and tests](../specs/003-agent-retrieval-context/contracts/shared-source-review.md#design-references-and-compatibility) · [Graphify merge](https://github.com/Graphify-Labs/graphify/blob/14f35e381cab8d0ae10824a336114a907c288146/graphify/build.py#L297) and [evidence test](https://github.com/Graphify-Labs/graphify/blob/14f35e381cab8d0ae10824a336114a907c288146/tests/test_evidence_binding.py) · [Jetriever selection](https://github.com/imlrz/Jetriever/blob/13efd943d48b52f26b25531cb9378a029dd4acf5/app/retriever.py#L22) and [API test](https://github.com/imlrz/Jetriever/blob/13efd943d48b52f26b25531cb9378a029dd4acf5/tests/test_api.py).

Start each slice with the operator's question on the existing project. Make
one change for the first reproducible miss and repeat the question with new
wording. Keep the raw originals available on demand. Stop when the scoped
outcome works or the evidence identifies a missing operator decision. A
general retrieval-quality claim still needs the frozen G2. Paid model
comparisons, the gateway proof, training, signing and release retain their
separate authorizations.

Execution update: [2026-10-09 validation](validation.md#retrieval-execution--2026-10-09-partial-milestone)
records implemented bounded traces and an opt-in mixed-intent packing candidate,
with unchanged defaults. The preserved G1/G2/Gemma apparatus and live host runs are
still needed before quality acceptance, but do not block experimental implementation. Host inspection
and the matched-run procedure are prepared in 003 T006. The sandbox implementation
now also exposes [task state, reversible views, reminders and explicit promotion](experimental-context.md).
The implemented continuation (008 T005 / 003 T008) connects the task view to source
retrieval under one allowance and adds content search over retained observations.
These are local capabilities, not measured host outcomes. The subsequent efficiency
review below supersedes the earlier immediate jump from progressive bootstrap to
broad enrichment: cold throughput, changed-work maintenance and model-aware inputs
are the next implementation priorities. The first E1 increment now reuses semantic
CPU workers and bounded verified cards, defers CLI model acquisition until missing
inputs exist, and avoids chunk allocation for unchanged sources. The next increment
adds bounded read/hash overlap, ordered freshness-checked source acceptance, early
lexical publication and reusable ingestion/lexical workers. Verified-artifact handoff,
transactional cache accounting and exact per-card segment reuse now complete the selected
E1 implementation. E2 adds durable changed-source queues, opt-in continuous maintenance
and cheap progress observations. E3 now publishes bounded ANN deltas and independent
location maps through an atomic manifest, refreshes affected locations, and reuses
verified/resident segments. Generation v5 adds bounded location overlays, shared mapping
and metadata snapshots, and clean-restart publication reuse. Schema 12 also makes
matching changed-input restarts incremental; cold verification, unmatched/overflow
reconciliation and compaction remain corpus-sized. E4 now adds explicit model geometry, exact
body windows with bounded parent context, and actual-token batching. Existing address
profiles/caches remain usable. Real-model long-context parity, quality and throughput
remain unaccepted across devices. The normal Linux CPU worker now passes 8,192-token
inference under 8 GiB, and opt-in `hierarchy-v1` adds independent parent/file/area
vectors. See [current validation](validation.md#retrieval-scale-and-host-economics--2026-10-11).
F now adds explicit selective HTTP generation, exact completion reuse, source-bound
area summaries and independent knowledge acknowledgment in schema 10. Unchanged nodes
skip source-body reads and model calls; changed children invalidate their ancestors.
Opt-in continuous MCP maintenance, shared client admission and bounded derived context
are now implemented. Owned local generation adds pinned artifact reuse, idle unload and
per-worker CPU/RAM/Metal controls. Shared memory and Linux affinity/cgroup CPU
admission are implemented. The native script's macOS CPU pressure and Metal checks
passed in the ad-hoc-signed run on the owner's Mac on 2026-11-10
([receipt](validation.md#native-macos-acceptance--2026-11-10)) and must be repeated on
the signed release candidate; global GPU pressure is a named limitation and real-model
task utility is deferred (owner decisions, 2026-11-06). See
[usage](experimental-context.md#owned-local-generation).

## Architecture correction: useful context across 60,000–80,000 files

Owner direction, 2026-10-09: task quality and practical bootstrap/maintenance are
primary. Bounded tool output and recoverable task memory are necessary but do not
solve repository understanding or total token economics. The next work returns to
these foundations. This direction explicitly reactivates the narrowed source-derived
knowledge work in [010](../specs/010-source-bound-derived-knowledge/spec.md).
Owner decision, 2026-11-06 ("Defer 010 real-model acceptance"): 010's real-model
acceptance (an accountable generation provider, a pinned recipe and task utility) is
deferred, partly reversing this reactivation. The release no longer waits on it; the
implemented code stays experimental and unadvertised, and nothing is downloaded or spent.

`rg` remains an efficient exact-match primitive. The expensive failure is asking an
agent to discover an unfamiliar system through repeated broad searches and reads,
with no retained architecture or behavioral model. Foundry must reduce that discovery
work while supplying the evidence needed for a correct change. A smaller answer that
omits a caller, configuration dependency or test can make the complete task cost more.

### What exists and what is missing

Updated on `experimental/context-ecosystem`, 2026-10-11. The experimental pipeline
exists end to end, but general retrieval quality, representative task completion and
total token economics are **not solved**. Implemented does not mean enabled by
default, accepted on every platform or ready for release. The
[latest Linux checks](validation.md#initial-file-coverage-and-task-evidence--2026-10-11)
record real model/runtime evidence and preserve negative host outcomes.

The code continuation adds explicit-language/Unicode prose repair (Go **5/8**, versus
the preceding 1/8, with Foundry/Rust delivery retained), opt-in `overview-v1` file
preparation without exhaustive body fitting, bounded file-overview token fitting,
requirement-to-observed-source traceability, reusable `usage economics` reporting and
a native macOS CPU sampler. Broader inflection expansion was removed after Rust
regressions. The sampler's portable logic is tested; native acceptance was still owed
on 2026-10-11 and passed on the owner's Mac on 2026-11-10
([receipt](validation.md#native-macos-acceptance--2026-11-10)).
These implemented increments do not close general retrieval, full real-model corpus
coverage, free-form task benefit or complete economics.

The [delivery/startup continuation](validation.md#evidence-delivery-and-unused-startup--2026-10-11)
adds coarse-vector passage delivery, lexical-first interleaving even when file coverage
is complete, plural acronym normalization and unused CLI startup avoidance. Both
file-capable recipes use `+overview3`, with short-input parsing avoided and distributed
nonblank text fallback. Real Gemma completes the 274-source pinned Foundry overview
index and unchanged preparation spends zero calls; final semantic delivery stays 2/8.
The current checkout's detector source now indexes without changing marker rejection.
All prior lexical deliveries survive. These are implemented repairs, not completion
of the broader acceptance work below.

| Capability | Implemented and checked | Still missing or unaccepted |
| --- | --- | --- |
| Exact source and compiler graph | Versioned source, lexical search, 23-language extraction, exact citations, admitted roots and compiler references/doors: [store](../src/store.rs), [SCIP](../src/scip.rs), [graph tests](../tests/semantic.rs). | Compiler reference identity does not establish runtime call behavior or test execution. Cross-root queries do not create cross-root edges. |
| Boundary relationships | `python-http-v7`: static FastAPI routes/imports/named package re-exports plus literal Flask routes and same-file Blueprints, dependency freshness and whole-proof delivery; real Flask/FastAPI checks: [producer](../src/boundary.rs), [tests](../tests/boundary.rs). | Further import/mount forms, more frameworks and brokers; since 2026-11-06 these are named limitations of 005 T005, not acceptance conditions. Dynamic/ambiguous/incomplete cases remain explicit. |
| Task evidence | Requirements, source links, briefs, boundary/compiler neighbors and explicit source-hashed execution imports; caller/target/test proof fits atomically; bounded unresolved Rust/Python/Go/JavaScript/TypeScript callers and attributed/local Rust tests; actual Flask requests cover a dynamic callback and suppress stale observing tests: [composition](../src/task_evidence.rs), [runtime check](../tests/execution.rs). | More execution collectors/frameworks, cross-language callers and semantic requirement satisfaction. Explicit fresh requirement links now join observed target lines; overlap does not prove correctness. Producer reports do not establish complete coverage or execution attestation. |
| Bootstrap and reuse | Bounded pools, progressive publication, changed-input queues, ANN deltas and reuse. Real Gemma passes the repeated-family 80k lifecycle; representative Rust phases establish partial preparation/reuse. The new pinned Rust/Go corpus contains 69,565 regular files and indexes 67,663 admitted sources in 219.8 s. All admitted sources fit across a retained partial phase and verified suffix continuation, producing 944,387 card locations and a 2.24–2.38 GiB raw-vector obligation. Real preparation/resume publishes 2,820 vectors, reusing all 2,678 cached inputs on resume; 67,631 sources remain unpartitioned: [results](validation.md#broader-evidence-and-representative-workload--2026-10-11).  The preceding overview inventory fits all 67,663 sources with 63,621 distinct inputs (186.39 MiB raw vectors); bounded real prepare/resume publishes 592 vectors, with 67,021 sources still unpartitioned. Current +overview3 fitting completes across verified phases: 60,735–65,959 distinct inputs, 177.93–193.24 MiB raw vectors; representative inference for this recipe remains open. | Complete model coverage and serving on unique-content 60–80k repositories, useful coverage, inference cost, sustained churn, reconciliation and compaction remain. The owner-selected Mac Rust scale boundary is accepted with the [completed replay and changed-input check](validation.md#semantic-scale-replay-and-changed-input-acceptance--2026-11-10); the [resumable handoff](resume-context-ecosystem.md#current-status) owns current status. Linux x86 scale and the 67,663-source corpus remain named limitations. |
| Continuous maintenance | Native primary-root watching, independent durable semantic/knowledge queues, explicit continuous scheduling and boundary refresh: [watcher](../src/watch.rs), [semantic driver](../src/neural/driver.rs), [knowledge maintenance](../src/knowledge/maintenance.rs), [watch tests](../tests/watch.rs). | Target-scale semantic/knowledge churn and platform robustness. Source watching alone starts no model; model lanes require explicit admission. |
| Model-aware chunking | Opt-in overview-v1 prepares at most one file input without fitting body cards; bounded file fitting shares keys with the updated hierarchy recipe. Actual-token batching, exact body windows, opt-in independent parent/file vectors and source-bound area vectors. Normal Linux worker passes 8,192 tokens under 8 GiB; tokenizer parity and a portable CPU receipt pass: [hierarchy](../src/neural/partition/hierarchy.rs), [areas](../src/neural/area.rs), [worker](../src/bin/foundry_embed.rs). | Comparative representation/long-context quality, full-window cross-runtime parity and Mac/GPU acceptance. Areas currently have a 256-record bound; true late chunking remains unimplemented. |
| LLM repository knowledge | Source-cited briefs and area summaries, HTTP/owned local generation, transactional completion reuse, changed-input/revert reuse and lineage invalidation: [knowledge](../src/knowledge.rs), [tests](../tests/knowledge.rs). | A useful model/recipe and demonstrated task benefit, generation throughput and amortized maintenance economics; the owner deferred this real-model acceptance on 2026-11-06. Existing Qwen runs establish lifecycle behavior, not useful repository understanding. |
| Task/project memory | Explicit task state, reversible folds, original recovery, grounded review, promotion/correction/forgetting: [task context](../src/task_context.rs), [tests](../tests/task_context.rs). | Measured reduction in repeated failures/missed constraints and unnecessary interventions. By owner decision, 2026-11-06, semantic conflict detection (008 T004's semantic triggers: contradiction and constraint-violation detection) was to be built. On 2026-11-13 the owner selected explicit structured assertions under the no-model rule, and they were implemented locally ([record](validation.md#structured-task-assertions-008-t004--2026-11-13)): review compares caller-declared assertions and interprets no prose. Semantic loop reasoning remains a conditional extension. |
| Host integration and accounting | Declared receipt-based task economics now counts failed attempts and separates amortization assumptions. Frozen and live task-view application through the existing MCP owner and Rust gateway, revision checks, final-request receipts, restart/revocation refusal; cached/uncached accounting and per-arm cache reset; installed OMP checks: [live resolution](../src/task_host/live.rs), [gateway tests](../tests/gateway.rs). | Broader matched free-form tasks with a capable tool-using model and complete usage. Ordinary MCP delivery does not prove host application. Broader view regions remain a conditional extension. |
| Local resource controls | Per-worker CPU/RAM, shared memory admission, Linux affinity/cgroup hysteresis and idle generation eviction. Linux embedding now enforces seccomp, CPU/AS ceilings and owner death: [resources](../src/knowledge/local/resources.rs), [worker checks](../tests/embed_linux.rs). | Native macOS CPU observation/pressure acceptance on the signed release candidate; the native script's checks passed with ad-hoc signing on 2026-11-10 ([receipt](validation.md#native-macos-acceptance--2026-11-10)). Global GPU headroom, thermal/battery adaptation, optional embedding eviction and combined embedding-plus-generation residency are unbuilt and, by owner decision, 2026-11-06, named limitations rather than acceptance conditions. |
| Retrieval quality and economics | Experimental prose coverage/proximity scoring, exact body/declaration excerpts and partial-coverage interleaving. Development delivery is 2/8 versus previous 1/8 on Foundry and 3/6 versus 0/6 on inspected Rust probes; eight additional public Rust questions deliver 5/8 versus legacy 0/8. A regressing passage reranker was removed. Two-passage selection, language-qualifier disambiguation and matching semantic admission preserve prior delivery; mixed-corpus Go now improves from prior 1/8 to 5/8, retaining all preceding Foundry/Rust deliveries. Broader inflection expansion was removed after Rust regressions. Frozen-source attribution and pinned real-host repair diagnostics: [attribution](../tests/retrieval_attribution.rs), [host tasks](../tests/gateway/host_task.rs). | Effective general anchorless repair and held-out acceptance; since 2026-11-19, when 009 T005 closed without promotion ("Close, no promotion"), anchorless quality beyond the current baseline is a named limitation, not an acceptance condition. The parser patches pass but composed execution reaches its deadline with greater known usage. Both new upstream percent-decoder pairs fail, with public checks and with/without prompt caching. Broader representative quality and amortized total-cost improvement remain. |

The next implementation priority is a repair tied to observed retrieval losses, with
model/runtime efficiency and broader evidence coverage following under their existing
owners. (That repair was 009 T005, which the owner closed without promotion on
2026-11-19, "Close, no promotion".) The
[pending inventory](#pending-work-inventory--2026-10-10) retains all open
work, including hardware acceptance and conditional extensions. Existing historical
Gemma preparation times (112,549 cards in 1,256 s; 332,732 in 4,437 s) do not profile
today's pipeline or establish its speedup. Process memory measurements are not whole-host RAM.

### Repository knowledge and task evidence

Keep three complementary representations under existing owners:

1. **Exact evidence:** immutable source versions, definitions, references, manifests,
   tests and configuration. AST/tree-sitter/SCIP establish declared structural facts
   within their coverage; they cannot alone explain intent, business constraints or
   runtime wiring.
2. **Derived repository knowledge:** short behavioral glosses, structured source
   briefs and area summaries. Record purpose, entry points, inputs/outputs,
   dependencies, failure behavior, constraints, relevant tests and explicit unknowns.
   Each assertion cites source spans and carries model/prompt/input identity. Matching
   an identifier to bytes validates the reference, not the truth of the model's prose.
   An area summary inherits the dependency hashes and derived classification of its
   children. Start with source briefs; materialize higher levels only when useful.
3. **Task state and evidence selection:** use the retained task requirements and open
   questions to request implementation, callers, invariants and verification evidence.
   Return compact summaries for orientation and exact source where an edit depends
   on it. Recover details on demand; expose missing/conflicting evidence instead of
   implying that top-k relevance means the task is answerable.

Conceptual search should retrieve a source *through* its generated vocabulary without
allowing several summaries of that source to consume the whole candidate budget.
Group candidates by source/evidence identity; preserve exact-name behavior; budget
orientation, source bodies and tests according to the question. Embedding a longer
summary by itself does not solve candidate selection or complete-evidence packing.
Generation is off the query path and optional at startup. Lexical retrieval over
briefs can help before any new vectors are ready. No generation model or paid endpoint
is implicitly selected by this plan.

The graph needs both observed structure and explicitly derived relationships.
Routes, OpenAPI/protobuf contracts, configuration, queue topics and command tables
can establish joins that a compiler index does not contain. Runtime-assembled links
remain hypotheses unless supported. Never convert an LLM's suggested `consumes`
entry into a compiler-confirmed call edge. 005 owns this distinction and the joins;
010 owns the generated claims. Cross-repository joins still need explicit admission
and a separate scope amendment.

### Execution and memory design

Use a bounded pipeline: source change hints → verified snapshots → parallel CPU
parsing/card preparation → controlled device batches → conditional durable commits
→ searchable publication. Each stage hands off owned, bounded data; no write
transaction or serving slot spans tokenization or inference. The writer remains one
owner, and freshness is rechecked at acceptance. More CPU threads are useful only
for independent CPU work. Replicating a model process on one saturated GPU can make
throughput and memory worse; first fill appropriate batches and overlap CPU work.

Bootstrap becomes progressive: fast lexical/structural readiness; partial semantic
coverage as bounded waves finish; useful briefs for requested areas and entry points;
broader background coverage while idle. File count is not a workload model: also
track bytes, definitions/cards, input tokens and changed dependency fanout. T006 removes
the partition computation lock/serialization. T007 now interleaves bounded waves
and publishes early coverage from prepared rows; geometric full-generation builds
amortize cold publication without a new segment format. Accepted cache work survives
restart and source locations still revalidate before delivery.

Bound retained source bytes, queued token IDs, completed-but-uncommitted outputs,
model/device residency and publication scratch separately. Avoid repeated body
copies, parse/tokenize passes and full-store materialization. Use owned buffers and
existing redb/USearch facilities before introducing a new allocator or custom memory
mapping. A byte bound on source inputs is not a claim about total process memory.
Reusable CPU workers, token-shaped device batching and changed-vector publication
are now selected follow-ups below; do not add a generic scheduler or a new store.

Watching supplies hints to the existing ingestion owner. Coalesce repeated events;
reconcile admitted paths with the same no-follow, ignore and deletion rules; handle
renames, event overflow and restart through bounded reconciliation. Missed events
must not become certified freshness. Quiet operation must avoid repeated full-body
reads. Changed sources invalidate affected vectors, briefs and area dependencies
before their replacements are ready. An idle policy should consider foreground work,
CPU pressure, memory/device headroom and battery where available, with explicit
operator limits and hysteresis. Unknown host signals remain unknown.

### Efficiency audit after progressive bootstrap — 2026-10-09

Inspected baseline: `62c6c97` on `experimental/context-ecosystem`. This is a code and
publisher-contract audit, not a new runtime profile. The prior increment improves
first-searchable latency. It does not establish minimum cold-build cost, automatic
semantic maintenance or efficient publication of a small edit.
The table records the audit baseline. E1 now addresses CPU, startup and source-allocation
reuse; E2 implements changed-source selection and cheap status. Publication below remains
the E3 opportunity; the baseline rows are not a description of the updated implementation.

| Stage | What the code actually does | Remaining opportunity / owner |
| --- | --- | --- |
| Initial source ingestion | [ingest.rs](../src/ingest.rs) `index` walks, reads and calls `replace_source` serially, then drains lexical work. `ChangeScan` handles one entry per owner step. | Bounded parallel read/hash/prepare, batched conditional source commits and overlapping lexical drain. Preserve held-root/no-follow checks, partial progress and deletion rules. 001 T009/T011 follow-up. |
| Source storage | [store.rs](../src/store.rs) `replace_source` constructs copied 2,048-byte storage blocks before checking whether the stored hash matches; a changed source rewrites all its blocks. | Avoid chunk allocation for unchanged sources; reuse bounded buffers. Storage blocks, syntax units, embedding inputs and delivered evidence need separate policies. 001 T009 follow-up. |
| CPU preparation | Lexical `index_page` spawns threads per page; [prepare.rs](../src/neural/prepare.rs) `prepare_partitions_with_workers` spawns per wave. Partitioning parses/tokenizes; it retains range/key tuples, then selection reconstructs the source and renders/tokenizes wanted cards again. | Owner-lifetime bounded workers and a bounded, source/recipe-bound handoff of parsed units/token IDs. Keep current-source checks; avoid storing every AST or all token IDs for the repo. 009 T006/T007 follow-up. |
| Startup and warm replay | CLI `inner` verifies artifacts before acquisition; [supervisor.rs](../src/neural/supervisor.rs) verifies again. Acquisition precedes discovering that all vectors are cached. `semantic_begin_run` scans cache bytes; finalization counts again. | One verified-artifact handoff within a launch, lazy model acquisition where no inference is needed, trusted transactional counters with explicit reconciliation. Retain hash verification at trust boundaries. 009 T006/T007. |
| Embedding updates | [cache.rs](../src/neural/cache.rs) already commits only supplied keys. Matching inputs reuse vectors, including after restart/revert. Renames alter address text and thus keys. | Preserve exact-input reuse. A body-only edit can reuse a card because the body was never encoded; low call counts alone do not establish behavioral coverage. 009 T008/T009. |
| Work discovery | [driver.rs](../src/neural/driver.rs) starts a fresh source walk on each preparation and repeats it if the source revision changes. A stopped driver is not restarted by watcher edits. | Durable coalesced changed-source work, compare-and-clear acknowledgment and explicitly enabled continuous maintenance. Ordinary edits should cost affected work, not a corpus walk. 009 T008. |
| Vector publication | [index.rs](../src/neural/index.rs) rebuilds a complete USearch generation from current cached vectors/locations; geometric thresholds amortize cold publication. A mapping-only change can also rebuild ANN data. | Separate mapping changes from vector changes; bounded delta publication and compaction, with restart-safe generations. 009 T008. |
| Foreground/resource policy | Every MCP tool call, including status, extends the two-input batch window for 60 seconds. Any pending watcher work denies semantic store steps. Worker context is fixed at 2,048 tokens, flash attention disabled, f32 KV, Metal offload. | Protect real foreground demand while preventing observation-induced throttling and starvation during sustained source work. Admit by CPU/bytes/tokens/device headroom; validate backend-specific kernel/precision changes. 001 T011 / 009 T007/T009. |
| Status | [status.rs](../src/neural/status.rs) validates/hashes a generation, walks source partitions and performs a cache census; live bootstrap counters overlay that result. | Cheap versioned progress/coverage snapshots, with explicit audit/reconciliation and unknown/stale markers. Frequent progress polling must not scan all source/cache/index data. 009 T008. |
| Enrichment | [knowledge.rs](../src/knowledge.rs) now generates a bounded selected plan through an explicit HTTP provider, reuses exact completions and publishes through [brief.rs](../src/brief.rs). Source/child changes suppress stale area ancestors immediately. | A bounded selected-set scan avoids a new reverse-dependency index. MCP continuous maintenance, shared client admission and owned local workers with per-worker limits are implemented. The native script's macOS CPU pressure and Metal checks passed with ad-hoc signing on 2026-11-10 ([receipt](validation.md#native-macos-acceptance--2026-11-10)); their repeat on the signed release candidate and optional dense brief vectors remain 010 T002 work. Global GPU pressure is a named limitation and real-model task utility is deferred (owner decisions, 2026-11-06). |

The watcher updates source and lexical state incrementally; immediate invalidation
keeps stale semantic/brief evidence out. Invalidation alone does not schedule or
produce a replacement. The lexical `PENDING` table is cleared by its own consumer,
so a new semantic/generation consumer cannot simply treat that same acknowledgment
as its completed work. Source commits must durably record derivation obligations
with independent completion. Normal updates target the changed set; profile changes,
repair and unreported offline filesystem changes may require a bounded full
reconciliation. An unchanged restart means zero repeated inference, not necessarily
zero filesystem or metadata work.

### Model windows and chunk representations

Publisher sources checked 2026-10-09; no model was downloaded or executed. Keep exact
model/version distinctions rather than treating all “Gemini” or “1B” models alike.

| Model / contract | Documented input window | Relevance to Foundry |
| --- | --- | --- |
| [EmbeddingGemma 2, revision 914f7f89](https://huggingface.co/google/embeddinggemma-2/blob/914f7f89142e33e77833254d9c9b90c3cef7303b/README.md) | 8,192 tokens | Already the selected local model. Its model card supports 768d and 512/256/128d truncations. Foundry currently limits a whole worker call to 2,048 tokens. Model capacity is not yet proof that the pinned GGUF/backend is correct or efficient at 8K. |
| [Nemotron-3-Embed-1B-BF16, revision c0c9fea9](https://huggingface.co/nvidia/Nemotron-3-Embed-1B-BF16/blob/c0c9fea93ea424587517f2c59e20db9f1d6bf615/README.md) | 32,768 tokens | Card specifies average pooling and 2,048d with normalized prefix slicing. The larger `max_position_embeddings` configuration value is not a serving promise. Earlier invalid Foundry G2 runs do not establish long-context quality. A 2026-10-09 owner request reopened a comparison with EmbeddingGemma 2, not a model replacement; it was never run. Owner decision, 2026-11-06 ("Close it; Gemma only"): that comparison is closed and EmbeddingGemma 2 is the only model. The Nemotron artifacts are kept as historical evidence. |
| [Mistral Embed 23.12](https://docs.mistral.ai/models/mistral-embed-23-12), [Codestral Embed 25.05](https://docs.mistral.ai/models/codestral-embed-25-05) | 8K on each model card | Official text/code embedding APIs are distinct products. “Mistral 1B” does not identify one of these artifacts. Their hosted API contracts do not demonstrate a compatible local 1B worker. |
| [Gemini Embedding 001 / Embedding 2](https://ai.google.dev/gemini-api/docs/embeddings#model-versions) | 2,048 / 8,192 tokens respectively | Different embedding spaces; migration requires re-embedding. Both offer dimensions through 3,072, above Foundry's current 2,048 cap. Embedding 2 multipart aggregation is distinct from independent batch inputs. A hosted adapter needs explicit endpoint/data scope. |

The current `cards-v1` recipe encodes an address, signature/head and leading docs,
128 tokens by default. It omits multiline implementation bodies regardless of how
far its token limit is raised; unsupported/unparsed sources may have no cards.
[partition.rs](../src/neural/partition.rs) repeatedly tokenizes growing line prefixes
while fitting a card. [profile.rs](../src/neural/profile.rs) also enforces
`batch × card_tokens <= 2048`. The nominal 32-sequence protocol cap, default batch
of eight and foreground cap of two are separate limits. Bigger chunks can therefore
shrink batches in the current implementation rather than fill the device better.

Revisit four independent sizes: storage blocks; parsed/retrieval units; model input
windows; and evidence delivered under the caller's budget. A long input can inform
many small cited results; a large model window need not become a large agent reply.
Select representations by role and workload:

- Keep compact addresses for identity and navigation. Compare semantic body units
  containing a full short function/section, with bounded windows only for oversized
  units. Include necessary local context and exact span maps. Test implementation-
  only edits, opaque names, config/tests and sources without syntax coverage.
- Add parent/file/area representations selectively for orientation; retain smaller
  child evidence for localization. Avoid embedding every possible representation
  of every source. Deduplicate their results by evidence identity and bound each
  representation's candidate share. A whole-file vector can dilute a small but
  essential behavior and makes any included edit invalidate that large input.
- Make per-input tokens, batch-total tokens, sequences, dimensions and device memory
  separate verified provider capabilities. Pack actual token lengths, bucket similar
  lengths where useful, and overlap bounded CPU preparation with one resident model.
  More CPU cores do not imply more copies of a GPU model. Preserve query priority.
- Consider late chunking as a separate candidate: encode longer surrounding text,
  then pool token spans into smaller contextual vectors. It needs token-level
  states, the model's projection/pooling recipe and a larger invalidation domain;
  the current pooled-vector-only interface cannot implement it by averaging outputs.
- Keep vector identity bound to actual model/tokenizer/templates/pooling/normalization
  and any context that changes meaning. Separating path/line locators from vector
  content may reduce rename churn, but changes the recipe and must retain enough
  context to disambiguate equal code. Never reuse an old vector for changed input
  merely to lower a recomputation counter.

The first runtime baseline remains the existing Metal worker; portable CPU/store
changes come first. The next hardware target remains unselected.
CUDA/CPU/remote execution each needs its real adapter and
capability checks. Larger contexts, flash attention, KV precision and thread policies
are candidates to validate, not claimed speedups. Preserve no-truncation behavior,
single-versus-batched parity and foreground responsiveness. Existing G1/G2 results
remain evidence about their historical recipe only.

### Revised build order

A–D remain completed experimental capabilities; the owner's efficiency correction
puts E1–E4 ahead of broad generated knowledge. E1 and E2 are implemented experimentally as recorded
below; E3 ANN deltas are implemented, with remaining publication costs named below.
E4 body/parent inputs and model geometry are implemented experimentally; real-device
acceptance remains. F implements CLI/MCP generation, continuous scheduling and shared
client admission plus owned local generation with per-worker resource controls. Aggregate
memory admission now shares embedding/generation ceilings and defers background work under
host/container memory pressure, with opt-in Linux host CPU admission. The native
script's CPU pressure and Metal checks passed with ad-hoc signing on 2026-11-10
([receipt](validation.md#native-macos-acceptance--2026-11-10)) and must be repeated on
the signed release candidate; global GPU pressure became a named limitation and
real-model task utility was deferred (owner decisions, 2026-11-06). G has an
implemented experimental slice. By owner decision, 2026-11-06, 005 T005 is accepted
at its written scope
([receipt](validation.md#boundary-scope-acceptance-005-t005--2026-11-10)); broader
frameworks, brokers and collectors are named limitations, and
003 T009's host outcomes join pilot v2. Sandbox build/test authorization continues.

| Order | Concrete increment | Owner/status |
| --- | --- | --- |
| A | Bounded parallel semantic partition computation outside serving/writer locks | 009 T006: implemented |
| B | Source-bound structured brief import, lexical discovery and lifecycle | 010 T001: implemented; selective generation follows in F |
| C | Opt-in native source watching and bounded reconciliation | 001 T011: accepted at the owner-selected native scope; see [current status](resume-context-ecosystem.md#current-status) for remaining limits |
| D | First semantic result before full partitioning, priorities and geometric publication | 009 T007: implemented; total throughput/maintenance unresolved |
| E1 | Remove repeated cold/warm CPU and startup work | Semantic worker reuse, bounded tokenized-card handoff, lazy CLI acquisition, no-op chunk allocation avoidance, bounded initial ingestion and lexical worker reuse implemented. Verified artifact handoff, transactional counters/reconciliation and exact per-card fitting reuse implemented under 009 T006/T007; macOS model handoff and real-device throughput remain unexecuted here. |
| E2 | Durable changed-work frontier, explicit continuous semantic maintenance, independent acknowledgments and cheap status | 009 T008 with 001 T011; implemented experimentally in schema 9; ordinary changed-input selection is bounded; ANN deltas follow in E3 |
| E3 | Publish vector/location deltas and compact by bounded policy; a single edit must not rebuild the full ANN | 009 T008; ANN deltas, mapping-only publication, bounded compaction and crash recovery implemented. Warm affected-location, bounded location overlays, shared metadata and clean-restart publication reuse are implemented. Schema-12 changed-input restart now resumes a durable lookup and touches affected paths/keys. Required cold byte verification, full reconciliation and compaction remain corpus-sized; total affected-path cost is not claimed. |
| E4 | Model-owned input/batch geometry, body-aware and selective parent representations, token-shaped device batches | 009 T009; opt-in body windows, bounded parent prefixes, versioned limits and actual-token batches implemented. Address profiles/caches preserved; hierarchy-v1 independent parent/file/area vectors implemented; real-model quality comparison remains |
| F | Selective memoized LLM generation, dependency tracking, affected area rollups and indexed derived knowledge | 010 T002: explicit HTTP/CLI generation, transactional completion reuse, bounded transitive lineage and area freshness implemented in schema 10. Continuous MCP scheduling, shared client admission, owned local generation and opt-in shared memory admission are implemented. Linux host CPU admission is also implemented; native macOS CPU pressure and Metal acceptance use the native script's checks, which passed with ad-hoc signing on 2026-11-10 ([receipt](validation.md#native-macos-acceptance--2026-11-10)) and must be repeated on the signed release candidate. Global GPU pressure is a named limitation and real-model task utility is deferred (owner decisions, 2026-11-06). A bounded selected-set scan replaces a persistent reverse index for now. |
| G | Evidence-bearing boundary joins and task-oriented implementation/caller/test composition | 005 T005 / 003 T009: implemented experimentally. Static FastAPI/literal HTTP joins, changed-file publication, source/config freshness, ambiguity and primary-task composition under one allowance. Sandbox contract repair verified; 003 T009 host acceptance remains, and broader 005 producers are named limitations since 2026-11-06 (below). |

Use work-count assertions in sandbox tests: unchanged replay sends zero embeddings;
one edit visits only its derivation work and affected dependencies; unchanged inputs
are parsed/tokenized once per intended stage; no full ANN build occurs for a small
delta below compaction thresholds; pause/quiet operation admits no background model
work. Include changes during compute, burst coalescing, delete/rename/revert, cache
corruption, profile migration, restart at every commit boundary, overflow fallback
and foreground demand. These checks reveal repeated work without pretending to
measure device throughput. Observe actual CPU/device utilization, RAM, total tokens,
first-result and full-build time when the target machine is available; historical
wall times cannot identify which stage caused them.

Remaining acceptance and owner-dependent inputs are recorded in the
[current handoff](resume-context-ecosystem.md#current-status).
They include 003 T006/T007–T009 real-host outcomes, and included 009 T005 anchorless
quality until it closed on 2026-11-19 (below);
001 T010's lexical retrieval scope is accepted, 010 real-model utility is deferred,
and signed-package acceptance remains gated. Owner decisions of 2026-11-06
([validation](validation.md#owner-decisions--2026-11-06)) and one of 2026-11-19
([validation](validation.md#owner-decisions--2026-11-19)) set how these close:

- **003 T006** ("Draft pilot v2, unfunded"). The pilot v2 contract is drafted but not
  frozen ([draft](../specs/003-agent-retrieval-context/contracts/bounded-pilot-v2.md)).
  The draft records the design: several harder held-out tasks, a powered sample size
  and fixes for the v1 apparatus gaps. No task set or sample count is selected yet;
  the task, sample and launch inputs and the apparatus repairs remain before freeze.
  Nothing is spent until the owner separately authorizes a credential, rights and a
  costed budget.
- **003 T007–T009 and 008 T003–T005** ("Measure them in pilot v2"). Their outcome
  tasks join the T006 suite and pilot v2. T004's owner-selected structured assertion
  triggers are implemented under the no-model rule; their current disposition is in
  the [handoff](resume-context-ecosystem.md#current-status).
  All six outcome tasks stay open until an authorized run passes.
- **001 T010** ("Lexical-only, drop T006 gate"). Its local gates and the
  2026-10-19 G2 rule qualify the fixed singleton candidate. Lexical behavioral
  selection is accepted and defaults on with explicit opt-out; supplied dense
  windows and semantic model admission remain unaffected. The
  [handoff](resume-context-ecosystem.md#current-status) owns current
  status and [validation](validation.md#t010-singleton-qualification--2026-11-11)
  records the evidence. This does not accept 003 T006 or claim real-agent benefit.
- **010 T002** ("Defer 010 real-model acceptance"; "Script checks only"). Real-model
  acceptance is deferred. Its device acceptance, like 009 T008/T009's, uses what
  `scripts/native-macos-acceptance.py` checks; unbuilt GPU-pressure, residency,
  thermal/battery and eviction policies are named limitations.
- **005 T005** ("Accept at written scope"). The owner accepts it at its written scope;
  acceptance is recorded ([receipt](validation.md#boundary-scope-acceptance-005-t005--2026-11-10)). Other frameworks,
  brokers, cross-language identity and dynamic collectors become named limitations.
- **009 T005** ("Close, no promotion", 2026-11-19). The
  [loss analysis](validation.md#t005-loss-analysis--2026-11-19) found no bounded
  candidate with a plausible large gain, so T005 closes without promotion. Its four
  measured candidates and the unbuilt role-ordered placement estimate are its outcome,
  the current retrieval baseline stays, and anchorless quality beyond it becomes a
  named limitation. T005 is no longer a release condition, and the sealed 2026-11-18
  holdout stays unopened for future work; the
  [spec](../specs/009-optional-semantic-retrieval/spec.md#t005--diagnose-and-improve-anchorless-evidence-retrieval)
  gives the re-entry trigger.

Experimental task state, recovery and reminders are implemented. Explicitly configured OMP gateway application
is verified; ordinary MCP application and measured quality/economics remain unknown.
Package signing/installed-artifact acceptance remain
release follow-up, not a sandbox prerequisite. 013 stays frozen off.

Experimental follow-ups need not wait for full throughput or held-out quality measurements.
Contract tests and a small sandbox task fixture accompany each implementation.
Larger evaluations assess usefulness rather than blocking the owner's experimental
build authorization. Continue on `experimental/context-ecosystem` with local commits;
no default promotion, release, training unfreeze or predecessor deployment is implied.

### Pending work inventory — 2026-10-10

Updated **2026-10-17 after G2 was restored as the retrieval instrument**. The heading
preserves incoming links. Current scores live only in the
[resumable checkpoint](resume-context-ecosystem.md); [validation](validation.md#g2-restored-as-the-retrieval-instrument--2026-10-17)
keeps the evidence. This inventory lists capabilities and remaining work. Rows that a
2026-11-06 owner decision changes say so.

| Area | Implemented and verified | Remaining work |
| --- | --- | --- |
| Retrieval | File-first hierarchy, owner-prioritized competition with other current file bodies, coarse excerpts/acronyms, structural-fragment roles, bounded independent body scoring and coverage-independent interleaving, exact document/excerpt forms, owner-passage grouping, coverage-aware packing and candidate backfill. Semantic publication counts the exact JSON it writes and no longer refuses large repositories. The frozen G2 set runs through [`scripts/g2.sh`](../scripts/g2.sh), which also scores verbatim definition bodies. Complete hierarchy beats address cards on G2 (169 against 136 of 388). | Superseded 2026-10-22: the owner decision on promoting complete hierarchy (about twice the units and serving memory), the G1 gates for default promotion and the held-out acceptance ([FOLLOWUP](../FOLLOWUP.md) F4). Complete hierarchy became the default and F4 passed on 2026-10-22 ([validation](validation.md#f4-and-the-hierarchy-default--2026-10-22)). G2 losses by stage: target file never retrieved, file retrieved but not the target unit, unit cut by placement limits, and unit packed but omitted by the token packer. Breadth-first packing is rejected (it trades 95 verbatim bodies for 14 located names); 001 T010's lexical singleton candidate is accepted at its written retrieval scope and defaults on with explicit opt-out ([current status](resume-context-ecosystem.md#current-status), [evidence](validation.md#t010-singleton-qualification--2026-11-11)). Semantic quality and 003 T006 agent-task outcomes retain their own acceptance requirements. Owner decision, 2026-11-19, "Close, no promotion": 009 T005 closed without promotion, the current baseline stays, and anchorless quality beyond it is a named limitation. |
| Indexing and scale | Incremental watcher, cache/ANN publication, bounded resume plans, initial file views before refinement; current overview fitting across 67,663 distinct admitted sources. A separate 274-source Gemma 2 overview run completes in 298.563 s with zero-call unchanged replay. | Current 009 T006–T009 scale acceptance is recorded in the [resumable handoff](resume-context-ecosystem.md#current-status), with the [completed Mac Rust replay and changed-input receipt](validation.md#semantic-scale-replay-and-changed-input-acceptance--2026-11-10). The batch-one/eight calibration and full Linux driver ([FOLLOWUP](../FOLLOWUP.md) F10, F11), which needed `avx512_bf16` and the pinned public archives, are retired unrun; Linux x86 scale and complete real-model inference over the 67,663-source corpus become a named limitation. Overview completion must remain separate from exhaustive bodies and sustained churn. |
| Representations and runtime | Independent body/parent/file/area vectors, exact-key reuse, production 8,192-token allocation correction, real CPU/Metal numerical parity. Body contexts keep the region's own declaration over budget (`+context2`); long overviews keep declaration documentation summaries and the file opening (`+overview4`), with no measured delivery change. | Representation/long-context quality, selective refinement outcomes and larger-area requirements. Late chunking remains a conditional backend extension, not an implemented feature. |
| Evidence | Current call-name postings, conservative Python aliases, whole router dependency proofs and revision-bound execution snapshots; eight real framework/execution checks. Atomic proof/source allocation now retains both relevant fixture relationships where the old allocator delivered one; this is not observed task execution. | Broader collectors/frameworks and resolved cross-language callers, named limitations of 005 T005 since 2026-11-06; observed representative host outcomes, which 003 T009 awaits from pilot v2. Unsupported or dynamic cases remain incomplete; syntax is not observed execution. |
| Host integration and economics | OMP body reads, native tool transport, frozen/live task views, protected-history application and request/cost receipts. Managed-runtime public repair passes both arms. Identical-source CLI delivery uses 25% fewer calls and 6.48% fewer tokens at a 512-token allowance. | Managed runtime lacks provider usage; tool-delivery savings do not establish task-cost benefit. Historical Qwen3-4B failures remain recorded. The private stronger-model protocol (F2) was retired on 2026-11-06 ("Retire F2; F3 to T006"): it needed the lost archive and a Linux host. Its economics gate (F3) now points to 003 T006 and pilot v2, and the local 30B cost comparison is dropped. Demonstrate representative completion and total-cost benefit, including failed/unknown attempts and bootstrap/maintenance. |
| Watching | Foreground-release wakeup, release-before-wait protection and incomplete-scan restart handling. | F18's M5 Max deadline failure is repaired without loosening the test, and the native run on pinned rust-lang/rust passed ([receipt](validation.md#native-mac-watcher-acceptance-001-t011--2026-11-10)). T011 is accepted at that scope. The earlier M3 Pro duplicate-read observation remains unresolved; no broader platform, 80,000-file or semantic-preparation claim follows. See [current status](resume-context-ecosystem.md#current-status). |
| Native resources | Actual Apple Paravirtual Metal embedding, full 8,192-token input, owned generation, cleanup, 128-file publication/replay and CPU/Metal minimum cosine0.9999949405 pass. | Native CPU-pressure prerequisite failed at `bc10986`/`f75f14c` (idle 84–100%) but passed at `4dd9da9`/`4dab8e4` (idle 9%) on the same image. Run 38205301244's process snapshots show Spotlight indexing the job's own build output (`mds_stores`, `mds`, `mdworker_shared`; host idle 0–2%). With Spotlight stopped on the ephemeral runner, native run 38207948408 passes CPU policy (idle 2%, recovered 27%), Metal embedding and generation at unchanged thresholds. The capsule diagnostic patch (F8), already superseded, was retired with the lost archive on 2026-11-06. Owner decisions, 2026-11-06: device acceptance uses what `scripts/native-macos-acceptance.py` checks ("Script checks only"), so global GPU pressure, combined embedding-plus-generation residency, thermal/battery adaptation and embedding eviction become named limitations with re-entry conditions. One ad-hoc-signed run on the owner's Mac comes first and is repeated on the signed release candidate ("Once now, unsigned"). The ad-hoc-signed run passed on 2026-11-10 ([receipt](validation.md#native-macos-acceptance--2026-11-10)); the run on the signed release candidate has not happened. Measured 41.254 tokens/s, and 41.584 with Spotlight stopped, rejects the proposed full Mac batch-one budget. |
| Generated knowledge and memory | Source-bound generation, changed/restart/revert reuse, explicit task state, selective review and promotion/forgetting. | Useful model/recipe selection, deferred with 010's real-model acceptance on 2026-11-06; representative task/memory outcomes, which join pilot v2; unnecessary-intervention evaluation and amortized economics. Lifecycle correctness is not task benefit. |
| Release and environment | Experimental branch commits preserve code, scripts and unfinished work. The private portable checkpoint that also held traces and caches was on the 2026-10-11 sandbox; the owner declared both lost on 2026-11-06 ("Declare both lost"). | Formal promotion/release gates and clean-host setup reproduction remain separate. No release or general completion claim is authorized by this checkpoint. The owner merged the experimental line into `main` on 2026-10-12 without accepting the open gates; that merge is not a release. Owner decisions, 2026-11-06, both now carried out. "Bump rustls, then merge": rustls moved to 0.23.46 on the experimental line and pull request #52 carried the line to `main` as merge commit `d94b013` on 2026-11-07; the gate results for that merge are in the [decision record](validation.md#owner-decisions--2026-11-06). "Encrypted, on disk for now": five encrypted, checksummed archives of the frozen G2 and F4 question sets, the G1/G2 apparatus and the pilot evidence were built and checksum-verified on the Mac on 2026-11-11 ([receipt](validation.md#encrypted-evidence-backups--2026-11-11)); copying them off the Mac and authenticated restoration remain with the owner. |

The budget/retrieval repair above is owner-authorized. The historical execution
sequence below was **parked**, with blockers and resume commands in
[FOLLOWUP.md](../FOLLOWUP.md); it is not an instruction to launch these jobs. Its
steps as decided on 2026-11-06, with what has run since:

1. Calibrate scheduling batches (F10): retired by owner decision, 2026-11-06; 009 scale
   acceptance cites the Mac rust run plus a replay and changed-input check, which
   passed on 2026-11-10
   ([receipt](validation.md#semantic-scale-replay-and-changed-input-acceptance--2026-11-10)).
2. Complete full Linux overview inference (F11): retired the same way.
3. Run the stronger host pair (F2): retired by owner decision, 2026-11-06; its
   economics gate (F3) moved to 003 T006.
4. Evaluate explicitly frozen candidates on the sealed questions (F4): passed
   2026-10-22.
5. Finish the remaining physical-device and package acceptance (F7): unparked by owner
   decision, 2026-11-06, for one ad-hoc-signed run on the owner's Mac, which passed on
   2026-11-10 ([receipt](validation.md#native-macos-acceptance--2026-11-10)). The run
   on the signed release candidate remains.

The 2026-10-12 cloud session closed the CI check and the native CPU observation. A
2026-10-14 cloud session measured the RRF candidate (F9); it stays reverted.
Serialize heavy local jobs. Every run must retain failed/partial costs and exact
identities. GitHub Actions is unavailable; local gates receipts replace CI.

Frozen/deferred scope is not an active implementation queue: 013 learning remains
off; 014 migration awaits a concrete task; 002/004/006/011/012/015 are superseded.
Cross-repository admission, learned selection, KV/latent-memory work and new hardware
backends need their own concrete scope. Existing watching, cache reuse, ANN deltas,
chunk representations, owned generation, boundary proofs and task composition must
not be reopened as wholly unimplemented systems.

### Prakarana reference and intentional differences

Read-only inspection pinned to
[`3143213d63c22a097c77fb229bfc910e08c6e01e`](https://github.com/dwbimstr/prakarana/tree/3143213d63c22a097c77fb229bfc910e08c6e01e).
No predecessor binaries, services or tests were executed. Its source and tests inform
contracts; historical results are not Foundry results.

- **010 vocabulary/briefs:** `src/internal/enrich_worker.cpp::process_one` and
  `src/internal/enrich_structured.cpp::process_structured`; contract tests
  `test_structured_docfact_{parse,lane,retire,delivery,feeder}.cpp` and
  `test_enrich_queue.cpp`. Keep source revalidation, derived provenance, strict
  bounded output, resumability and salience. Foundry uses existing transactional
  storage and maintained Rust integrations, not the predecessor's custom sidecar,
  C ABI, HTTP client or full queue framework. Its M9 recall@3 result of 25%→50% was
  only two added hits on a small opaque-function fixture; another tiny corpus lost
  recall through competition. Neither establishes coding-task improvement.
- **010 area knowledge:** `src/internal/spine_tree.cpp::{render_card,write_spine_tree}`,
  spec 061 and `tests/contract/test_door_wiring.cpp`. Retain dependency identity and
  the rule that composing derived text does not turn it into observed fact. The
  module's `provides/consumes` rollups explicitly say deterministic 063 joins are
  future work; spec 063 is a draft, not proof of an implemented cross-service loader.
- **001 continuous maintenance:** `src/internal/workspace.cpp`,
  `docs/design/watcher-efficiency.md`, `test_watch_scan_efficiency.cpp` and
  `test_watcher_delete_floor.cpp`. Preserve liveness and safe reconciliation. Avoid
  the documented failure where each scan retained too much transient work, refused
  the tail, and repeated expensive scans without useful publication.
- **009 resource control:** `src/internal/policy_gate.cpp::{gate_decide,embed_gate_step}`,
  `test_embed_governor.cpp` and `test_embed_governor_live.cpp`. Retain bounded idle
  work and hysteresis; map them to the actual CPU/device bottlenecks instead of
  copying constants or creating one resident model per CPU thread.
- **005 publication cost:** spec 058 and `src/internal/setu_engine.cpp` describe
  batching and work proportional to touched graph regions. Use that cost question
  for Foundry publication; retain redb/USearch rather than inheriting custom graph
  storage. The benefit in Foundry remains to be demonstrated.

## Starting evidence

The [2026-10-08 measurements](validation.md#measurements-on-the-development-host--2026-10-08)
are the starting point. They establish a useful retrieval core and substantial gaps.

| Observation | Planning consequence |
| --- | --- |
| Gemma G2 delivers the required definition on 139/388 questions (35.8%): Rust 45/197, the harness's `bun` set 94/191. That second corpus is oh-my-pi. There are 249 misses. | Account for losses through the retrieval stages before choosing a repair. Compare new work with current Gemma, not just the old 0/388 no-profile baseline. |
| G1 passes its historical guards, while paired checker first-call passes change 3,741 → 3,716 and `bun` 971 → 969. | Preserve the original acceptance record and also expose current-baseline wins and losses, including wording and ambiguity strata. |
| Address cards contain signatures/heads and leading documentation, normally within 128 model tokens; dense queries retrieve 64 candidates. | Test whether the representation expresses the behavior and whether the answer enters the candidate set. Neither limitation alone proves the cause of a miss. |
| An anchor disables dense retrieval, and anchored packing restricts delivery to the resolved definitions/directories and selected doors. | Separate identifying a symbol from finding evidence about its behavior. A question naming a type may need a method body or a caller. |
| Older host trials sometimes used more tokens/turns with Foundry. They predate the latest retrieval work and include small samples and prompt asymmetry. | Re-measure actual tasks with matched prompts and current binaries; do not present those trials as the current regression rate. |
| Gemma's development checks passed; installed semantic checks still need the signed macOS package. Nemotron was closed after invalid runs. | Keep enablement and packaging restrictions. Neither a new profile sweep nor Linux-only tests resolve the installed-artifact requirement. |

The mixed-query code path is a concrete limitation. How much it matters in real tasks,
and what causes the 249 anchorless misses, remain measurement questions.

## Milestones and dependencies

| Order | User-visible outcome | Existing owner and work | Exit evidence |
| --- | --- | --- | --- |
| 1. Retrieve the required evidence | Behavioral and mixed symbol/behavior questions return useful implementation evidence within the requested budget. | [009 T005](../specs/009-optional-semantic-retrieval/spec.md#t005--diagnose-and-improve-anchorless-evidence-retrieval) diagnoses and repairs anchorless retrieval; [001 T010](../specs/001-source-state-recovery/spec.md#t010--retrieve-behavioral-evidence-for-a-named-symbol) repairs mixed intent. 009 T005 closed without promotion on 2026-11-19 ("Close, no promotion"); anchorless quality beyond the current baseline is a named limitation. | Stage-attributed losses, paired improvement over current Gemma on fresh held-out cases, preserved source/budget invariants and G1 guards. |
| 2. Improve actual coding tasks | Agents reach the right evidence and a verified patch with fewer unnecessary discovery steps. | [003 T006](../specs/003-agent-retrieval-context/spec.md#t006--validate-retrieval-repairs-in-real-coding-tasks) tests current versus repaired retrieval at the real host boundary. | Verified task outcomes, full-task usage and latency, visible failures, and an inspected host capability boundary for the next milestone. |
| 3. Preserve task state and observations | A restart retains the user constraint, rejected approach, unresolved question and supporting observation. | Experimental 003 T007 delivery and 008 T003 explicitly scoped retained records; 001 continues to own source identity. | Atomic updates, conflict handling, bounded opt-in capture, exact retained-observation recovery, and no inferred root admission or training permission. |
| 4. Edit and recover working context | The agent can fold a large observation, keep the task coherent, and recover exact details before acting. | Experimental 003 T007 / 008 T003 reversible views using source identities and milestone 3 records. | A real host applies an identified view revision; round-trip recovery, valid tool linkage, interrupted-commit/restart behavior and measured task economics pass. |
| 5. Reactivate memory when it helps | Relevant constraints and failed attempts influence the next action without constant reminders. | Experimental 008 T004 exact-failure reminders and the owner-selected explicit structured assertion comparisons under the no-model rule; see [current status](resume-context-ecosystem.md#current-status). | Fewer repeated failures and missed obligations than passive memory on held-out tasks, with acceptable total cost and a measured unnecessary-intervention rate. |
| 6. Grow reliable durable knowledge | Useful decisions survive across tasks, corrections supersede stale beliefs, and forgetting reaches retained derivatives. | Experimental 008 T004 explicit decision promotion and tracked-copy forgetting. Reactivated 010 owns source-derived repository knowledge under the revised build order above. | Capture/update/retrieve/use evaluated separately; scope, contradiction, export and forget behavior verified through the same lifecycle suite. |

Milestone 1's diagnostic checkpoint unlocks its two repairs; they need not wait for
each other. Milestone 2 evaluates their combined benefit. Host capability inspection
and lifecycle fixture design can proceed during retrieval work, but implementing
task-state/context mutation waits for their concrete contracts. Moving on requires a
useful retrieval increment for the experimental branch; external measurement gates
do not block building and testing the later stages in the sandbox. Unexecuted quality
checks remain pending and never imply default promotion or release acceptance.

## First execution tranche

The three linked task sections are the authoritative backlog and acceptance detail.
Execute them in this order:

1. **Freeze and explain the baseline — 009 T005 diagnostic checkpoint.** Closed with
   T005 on 2026-11-19 (note below). Pin the
   current binary, Gemma profile, corpora, prepared generations, harness and budgets.
   Inspect all 388 results, including the 139 successes. For each miss record the
   first observed loss: absent/ineligible unit, candidate retrieval, ordering/caps,
   packing, or transport. Keep representation explanations as hypotheses until an
   ablation supports them. Join expected answers to diagnostic traces offline; labels
   never influence retrieval. Unknowns retain a named missing input. Do not infer
   host consumption from an MCP response.
2. **Repair mixed intent — 001 T010.** Keep symbol resolution and pure locator behavior
   deterministic. For a behavior question such as “How does `QueryRuntime` load the
   dense index on the first query?”, use the symbol as an identity constraint and
   seek the supporting implementation. Begin with bounded lexical/structural and
   current graph evidence. Amend the existing packing contract explicitly; do not
   merely turn dense retrieval on for every anchored query.
3. **Repair the largest demonstrated anchorless loss — 009 T005 candidate checkpoint.**
   Closed without promotion on 2026-11-19 (note below). Choose one mechanism from the
   attribution: richer source-derived cards, candidate
   coverage, deterministic ordering, or packing. Hold the selected embedding model
   fixed. Evaluate at most three predeclared variants in the first tranche; use the
   simplest variant that clears the gate. Change a representation recipe only with
   its version/cache invalidation and preparation costs accounted for.
4. **Verify the integrated result — 003 T006.** Compare current Foundry, each repair
   alone and both together on matched real tasks. Report first useful evidence,
   complete supporting evidence, exploratory calls, verified completion, total
   provider usage, latency and invalid runs. A retrieval score improvement that
   worsens task success does not promote the default. Since 2026-11-06 this step no
   longer decides 001 T010's `--experimental-behavior-context`: its own local gates
   and the 2026-10-19 G2 rule do ("Lexical-only, drop T006 gate";
   [record](validation.md#owner-decisions--2026-11-06)).

Owner decision, 2026-11-19, "Close, no promotion": steps 1 and 3, the two 009 T005
checkpoints, close with T005, which closes without promotion. After the
[loss analysis](validation.md#t005-loss-analysis--2026-11-19) found no bounded
candidate with a plausible large gain, the four measured candidates (compact
preference, fragment order, kept-body declaration prefixes and lexical placement) and
the unbuilt role-ordered placement estimate are T005's outcome. The current retrieval
baseline stays, anchorless quality beyond it is a named limitation, T005 is no longer
a release condition, and the sealed 2026-11-18 holdout stays unopened for future work
([record](validation.md#owner-decisions--2026-11-19)). The steps above stay as written.

The exit artifact is a concise decision record: loss counts, chosen repair and
rejected alternatives, changed contracts, paired results and regressions, runtime
limits, and the next unresolved bottleneck. Raw corpora, labels and transcripts stay
outside Git; public aggregate counts and reproducible apparatus identities belong
in [validation](validation.md).

Full G2 attribution needs the preserved private responses/questions and the prepared
Gemma apparatus described in the [measurement handoff](measurement-handoff.md).
The cloud workspace can implement trace plumbing, public mixed-intent fixtures and
contract tests. Real-model acceptance uses the existing Metal-capable measurement
host, with one job at a time and adequate memory; do not copy large private stores or
download another model as an implicit prerequisite. Missing inputs block the relevant
measurement, not unrelated fixture work. The original planning pass ran no benchmark;
later executed diagnostics and their limits are recorded in [validation](validation.md).

## Task state before context compression

Milestone 3 introduces only the records needed by the first lifecycle workflow:

- Requirements and constraints with attribution and scope.
- Observations with recoverable payload identity and source/tool revision.
- Hypotheses, decisions and rejected attempts, distinguished from observed facts.
- Open knowledge questions, remaining work and produced artifacts.

Use versioned atomic deltas and compare-and-swap updates. Record explicit supersession
or unresolved conflict; a later model assertion does not silently replace evidence.
Separate session work from durable project knowledge. A model's “done” is a claim;
task completion still needs the task's external oracle.

008 T003/T004 now authorize explicit caller-written task state and selected decision
promotion; automatic transcript harvesting remains excluded. Capture is scoped, opt-in
and bounded by retention and size; retrieval consent never implies training consent. Persist an observation before
removing its only working copy. Exact recovery is promised only while the payload is
retained; deletion and expiry must invalidate references honestly. Reuse the existing
transactional owner and storage unless the selected workflow demonstrates a concrete
failure that requires another mechanism.

## Working-view and host contract

Milestone 4 starts with selection, pinning, a reversible fold and bounded peek/expand.
Represent a proposed edit against a specific view revision; validate it, then commit
atomically. The runtime owns IDs, admission, budgets, protected instructions and tool
call/result linkage. The model can propose what to retain, not rewrite source truth
or grant itself authority. Restore rechecks source freshness and never implies that
external tool side effects were undone.

Test fixed folding against more flexible staged edits on the same tasks. Cheap peeks
should append evidence without rewriting an unrelated warm prefix; batch mutations
when useful, and measure the cache consequences. Add a derivation/fold parent link
when recovery needs it, without making all knowledge a new graph subsystem.

The host capability check determines what Foundry can honestly enforce:

| Boundary | What can be claimed |
| --- | --- |
| CLI/MCP tool response | Foundry delivered bounded cited evidence. It cannot claim to have edited the host's conversation or measured hidden provider additions. |
| Verified pre-send host hook | The hook can acknowledge the actual serialized view revision/digest and included evidence IDs it applied. Supported mutations and protected regions must be tested on the pinned host. |
| Explicit owned request path | Foundry can control only the configured protocol and traffic. Today's gateway is meter-only; context rewriting requires an amendment and separate compatibility proof. |

Planning assumption, pending host preference: inspect **Oh My Pi first**, because
Foundry already has a measured integration. This is a capability-check candidate, not
a claim that its current hook can replace context. Keep retrieval available through
the existing CLI and MCP surfaces. If the host lacks the necessary boundary, report
that limit and choose a supported integration before promising context control.

The first complete lifecycle demonstration combines milestones 3 and 4: an agent
investigates a bug, records a user constraint and a rejected approach, folds an
oversized tool observation, restarts, recovers the exact observation, and produces a
verified patch without repeating the failed attempt or violating the constraint.
At least one needed fact must come from the interaction and be unavailable by simply
re-reading the repository. Add a changed constraint and stale-source case to expose
incorrect retention, not just successful static replay.

## Selective intervention and durable knowledge

Milestone 5 begins with observable events: repeating an unchanged failed action,
violating a retained constraint, encountering a contradictory observation, or dropping
an unresolved obligation. Each intervention cites its evidence and records why it
fired. Deduplication, cooldown, an explicit budget and silence are normal outcomes.
Compare no intervention, passive retrieved memory and selective intervention before
adding an always-running model. Evaluate behavior change through the external task
oracle; a persuasive reminder or a self-reported improvement is insufficient.

Milestone 6 promotes only policy-eligible, attributed knowledge into an explicit
scope. Test stable facts separately from changing facts and distinguish historical
truth from current applicability. Conflicting claims remain visible until resolved;
an unsupported consolidation cannot certify itself. Forget/export must follow
applicable copies, summaries, embeddings and retained versions, with limits named.
Removing stored text alone does not prove erasure of a live provider's cached state.
Derived records need source/version links and invalidation behavior before broader use.

## One shared measurement spine

Keep G1/G2 unchanged as historical regression instruments. Once their misses are used
to design a repair, they are development evidence for that repair. Create fresh
held-out questions before tuning candidates, with leakage checks for copied wording,
paths and identifiers, and freeze mixed-intent cases separately from pure locators.
Score both single required definitions and complete evidence sets; one relevant hit
does not establish that a question is answerable.

For retrieval, predeclare candidate count, paired comparison, multiplicity correction,
per-corpus/intent guards and token/latency limits before opening the holdout. The
proposed promotion rule is a positive lower bound on paired delivered-evidence gain
at 95% confidence over current Gemma, with no net loss of verbatim definition bodies,
every response within the same request cap and the existing G1 gates preserved. The
owner dropped the earlier "no greater mean delivered tokens" clause on 2026-10-19;
mean tokens are reported, not gated. Report absolute coverage and
every loss stratum as well. Diagnose the attainable coverage ceiling before selecting
an additional absolute coverage target; 35.8% is the baseline, not a product goal.

Extend one small lifecycle suite through milestones 2–6, keeping development and
evaluation tasks separate. Pin host/model/settings, prompts, repository revisions,
tool schemas, task constraints and success oracles. Use repeated paired runs for
stochastic behavior and choose sample size/budget from a separate pilot before final
evaluation. By owner decision, 2026-11-06, the outcome tasks of 003 T007–T009 and
008 T003–T005 join this suite in the unfunded pilot v2 of 003 T006. Inconclusive
results do not count as wins. Compare retrieval alone, then
task state, then working-view changes, then intervention, so attribution stays clear.

Measure capture, correct update, complete retrieval, applied view, and successful use
independently. Include interruption, restart, stale evidence, contradiction and forget
in the shared scenarios. Report invalid/refused/retried/missing runs explicitly; keep
the frozen harness's invalid-run rules. Include all paid attempts in cost accounting,
even if a run is invalid for quality acceptance.

Full-task economics includes uncached input, reported cache reads/writes, output and
reasoning categories where available, auxiliary calls, preparation/maintenance costs,
turns and wall time. Report one-time and amortized costs separately with the reuse
assumption. Unknown usage remains unknown; token estimates are not verified dollars.
Before any experiment exceeding ten minutes, record its decision, inputs, resource
and time budget, and stop rule. Use the existing [economics contract](../specs/003-agent-retrieval-context/contracts/adapter-economics.md).

## Readiness, adoption and later research

Fix cold preparation, cancellation, stale graph publication and multi-root budget
allocation when the selected tasks expose them, under 009/005/007 respectively.
Keep source-hash provenance intact; a comment-only edit is not permission to guess
that compiler evidence remains valid. Multi-root improvements retain explicit
admission, per-root identity and visible partial results. Cross-root graph resolution
would need a separately justified amendment. Avoid extra workers as a default response
to memory pressure.

Each accepted milestone includes CLI/MCP compatibility, status/diagnostics, scoped
bootstrap guidance and recovery instructions for its actual user workflow. Complete
the signed installed-artifact checks before any release: by owner decision, 2026-11-06
("Row 4 blocks release"), the first release ships signed semantic retrieval, and a
failing signed-package check (row 4 of the [measurement handoff](measurement-handoff.md))
is fixed first. Future roadmap phases do not silently reopen accepted tasks or activate
deferred specs; select their concrete scope in the owning spec when entering them.

After these milestones, consider learned selection, memory-program evolution or a
serving-backend experiment only when a measured residual failure warrants it. Record
the simpler alternative, maintenance cost and held-out task benefit first. Reopening
013 requires an explicit owner decision; a better classifier label score is still
not a task outcome. KV-state/latent-memory research belongs to a backend that actually
controls inference, not a capability claim for an MCP server.

## Research decisions behind the sequence

These sources motivate experiments, not Foundry performance claims. No outside
benchmark result is substituted for local acceptance.

| Source | Adopt or test | Limit carried into the plan |
| --- | --- | --- |
| [CLM](https://arxiv.org/html/2609.37725v1) and [AutoCompact](https://arxiv.org/html/2610.02163v1) | Editable working context, protected regions, task-aware compaction boundaries (milestone 4). | Training, harness and backend changes are distinct contributors; neither paper proves an untrained Foundry adapter will obtain the same gain. |
| [FlowState](https://arxiv.org/html/2609.34565v1) and [PoS](https://arxiv.org/html/2610.01415v1) | Typed task state and explicit knowledge/work gaps (milestone 3). | Index growth and sidecar costs matter; PoS reports a setting with 5.06× total tokens despite lower action-model usage. |
| [Proactive Memory Agent](https://arxiv.org/html/2607.08716v1) | Separate bank updates from intervention; silence is a valid action (milestone 5). | An extra model on every step is not a default cost assumption; gains vary by domain/model. |
| [Dyad](https://arxiv.org/html/2610.03020v1) and [DynamicMem](https://arxiv.org/html/2606.22877v1) | Separate capture/update/retrieve/use and test evolving facts (milestones 3–6). | Gold-memory performance is not end-to-end memory performance; retrieval hits need not supply all required support. |
| [MemCodex](https://arxiv.org/html/2609.39765v1) | Consider evidence-channel choice and evaluated offline policy search later. | Account for evolution/maintenance and distinguish API-only results from latent access. No automatic self-promotion. |

Two implementation references inform proposed contracts. They are pinned references,
not vendored dependencies or claims of Foundry acceptance:

- **001 T010 evidence coverage:** [Trove at c4e4003](https://github.com/misterdas/hermes-trove/tree/c4e4003f94422908ec5f2086114df3ca70c22e4d),
  `evidence_compiler.py::compile_evidence`; `tests/test_evidence_compiler.py` tests
  `test_semantic_facets_cannot_erase_deterministic_facets_or_claim_coverage`,
  `test_duplicate_grounded_ref_cannot_certify_finite_coverage` and
  `test_conflict_and_unknown_are_explicit_states`. Retain explicit unknown/conflict and
  grounded support. Foundry's first amendment uses source spans and bounded intent;
  it does not claim arbitrary exhaustive coverage or adopt the Python subsystem.
- **Proposed 003 milestone 4 recovery:** [Pi-fold at 0fbb4b8](https://github.com/shaneconner/fold/tree/0fbb4b848ddebcea40cc11dba73bcd6cea028df4),
  `extensions/lib/folding.ts::{preparedFoldError,assertProjectionPreservesToolLinkage,recoverFoldMessages,peekFoldSource}`;
  `tests/verify.mjs::{gatePeekAndFoldIndex,gateSchedulingWireRoundTrip,gatePeekIsAppendOnly}`.
  Retain recoverability, tool linkage and append-only peeks. Foundry needs its own
  Rust ownership, deletion policy and real-host application proof. The published
  fixed-workload cost result does not establish agent-selected folds or recovery.
