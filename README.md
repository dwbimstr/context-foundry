# Context Foundry

[![Checks: local merge gates](https://img.shields.io/badge/checks-local%20merge%20gates-lightgrey.svg)](CONTRIBUTING.md#full-checks)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![MSRV 1.90](https://img.shields.io/badge/MSRV-1.90-orange.svg)](Cargo.toml)

Context Foundry gives coding agents cited source and gives a project a memory
that survives the chat. Save a meeting and specification once, record a feature
decision with its original words, then ask which other feature needs review
after an edit. Foundry returns the dependency and its supporting quote. When
only the wording matches, the chat asks you to clarify.

Foundry runs locally in Rust. Source search, graph traversal, explicit memory
and source review work without a model. ChatGPT desktop is the primary client
for project memory. Codex, OMP and the CLI can also use the engine.

**Source preview.** [v0.2.0-alpha.1](https://github.com/dwbimstr/context-foundry/releases/tag/v0.2.0-alpha.1)
contains unsigned source and a checksum. Build the core locally with
`cargo build --locked --no-default-features --bin foundry`. A source build includes the ChatGPT desktop adapter. Enable task
context to save decisions and review features affected by a source edit. [Architecture and capability map](docs/architecture.md#current-architecture) · [Current status](docs/resume-context-ecosystem.md).

## The problem

A coding agent spends calls and tokens finding code before it can change it. Grep
returns a list of locations, and the agent then reads files to find the one definition
it wanted. In a large repository a name is often defined many times, and a question
like "who calls `parse_record`" takes several more rounds of searching and reading.
Each round adds tokens to the agent's context.

A second problem arises across chats. A meeting changes a decision, the spec moves,
and another feature still depends on the original wording. Saving the sources and
their explicit links lets the next reader quote why that feature needs review.

For source questions, Foundry can resolve a name in three ways.

- **Definition.** A name that resolves to one definition returns its source in the
  first form that fits the budget: verbatim, signature, or a one-line address.
- **Namesakes.** An ambiguous name returns a short directory of the definitions that
  share it, with their addresses, so the next call can be exact.
- **Doors.** "Who calls/uses/references X" returns one line per file that uses it,
  exact when compiler references were imported, otherwise marked `[approx]`.

Every item carries a handle (`path#start-end@sha32.ws16`) that `retrieve` resolves to
the exact bytes, and every span is checked against the indexed source before it is
sent.

## Who it is for

- Developers using ChatGPT desktop, Codex or OMP on
  local repositories, from small projects up to rust-lang/rust.
- Teams that want context they can audit: cited spans, deterministic results, a token
  count of exactly what was delivered.
- Anyone who needs retrieval to stay on the machine: no telemetry, no hosted service.

It is **not**:

- a hosted or multi-user service (one store has one owner; there is no user
  authentication or tenant isolation);
- a background file watcher unless you ask for one (watching is opt-in with
  `mcp --watch` and off by default; otherwise index again after edits);
- a compiler or code-intelligence server (it imports compiler references, it never
  runs a compiler);
- an automatic transcript collector or secret scrubber;
- available as a signed binary or on Windows today.

## How it works

1. **Index.** `foundry index ROOT` reads the workspace, respecting ignore files and
   never executing repository code, into a local store (redb for durable state,
   Tantivy for search). tree-sitter splits source into syntax units (definitions with
   their leading doc comments) in 23 languages: Rust, Python, TypeScript/TSX,
   JavaScript, Go, C, C++, Java, C#, F#, VB.NET, PHP, Perl, shell, PowerShell, Ruby,
   Kotlin, Swift, Scala, Lua, Dart, Elixir and Haskell. Markdown is split into heading
   sections; other UTF-8 text is indexed as plain blocks. Parsing runs on up to 8
   threads, and every parse has a deterministic work budget.
2. **Addresses and anchors.** Every definition gets an address from its path and the
   names that enclose it: a `find` method in `impl UnionFind<Key>` in `src/dsu.rs` is
   addressed `src dsu unionfind`, so `` `UnionFind::find` `` or `` `dsu::find` `` can
   pick it out among other `find`s. Identifiers in a query, such as `` `sleep_ms` ``,
   `toolSession` or `a::b`, become up to four anchors; the resolver picks a definition
   or lists up to 16 namesakes. This is the "city map" of
   [context-v2 § City map](specs/001-source-state-recovery/contracts/context-v2.md#city-map).
3. **Doors.** A usage question gets door lines for its first anchor: exact ones from an
   imported [SCIP](https://github.com/scip-code/scip) artifact (rust-analyzer today),
   otherwise approximate ones from identifiers and per-file import keys.
4. **Budgeted packing.** Each retrieval candidate takes the first form that fits
   the remaining budget. The CLI counts its complete stdout text, including the
   final newline. MCP counts the returned text block and caps the serialized
   result at 256 KiB. Task decisions use byte-capped JSON.
   [Token accounting](docs/architecture.md#token-economics-flow).
5. **Memory and multiple roots.** Explicit project memory records can be added to
   context. One MCP owner can admit up to 8 other repositories and answer across all
   of them in one budgeted response.
6. **Feature memory.** In the opt-in task workspace, capture original text or indexed
   passages, cite them from a feature, and record why another feature relies on its
   decision. After an edit, reopen the original quote, its current support and any
   outstanding clarification. [Step-by-step workflow](specs/003-agent-retrieval-context/contracts/shared-source-review.md).

## Status

“Stable core” identifies the core interfaces. Experimental rows describe each
optional capability and how to enable it. Dated checks and outstanding
release conditions have separate records. [Validation](docs/validation.md) ·
[Release checklist](docs/release.md).

| Area | Maturity | Notes |
| --- | --- | --- |
| Indexing, recovery, repair | Stable core | Explicit store creation, bounded refresh, interrupted-index recovery, `repair-index`, `upgrade-store --to 12` (the current store schema, and the only target the command accepts) |
| `search`, `context`, `retrieve` | Stable core | City map, doors, exact budgets; CLI and MCP |
| MCP server | Stable core | Seven tools by default over stdio or shared loopback HTTP; task context adds an eighth |
| `bootstrap`, `connect` | Core, with experimental desktop adapter | Project configuration for ChatGPT desktop, Codex and OMP |
| Project memory | Stable core | `foundry memory …` and the MCP `memory` tool |
| Compiler references (SCIP) | Stable core | `import-scip` of rust-analyzer artifacts, `references`, exact doors |
| Multi-root context | Stable core | `mcp --reference ROOT=STORE`, up to 8 |
| Semantic retrieval | Optional, off by default | Implemented. EmbeddingGemma 2 passed G2 and G1. Stable v0.2.0 requires a signed package built with `--with-semantic` and a passing installed-artifact check (row 4 of the [measurement handoff](docs/measurement-handoff.md#measurements); [owner decision, 2026-11-06](docs/validation.md#owner-decisions--2026-11-06)) |
| Owned learning | Frozen off | Implemented commands remain as research tooling; not packaged or advertised |
| Model gateway | Meter only | One pinned host profile (OMP 18.6.0 with Z.ai `glm-5.3-flash`); no spend cap. Not part of the CLI and MCP release: it gets its own release after a new live proof ([owner decision, 2026-11-06](docs/validation.md#owner-decisions--2026-11-06)) |
| Task context | Experimental, opt-in | `foundry task-context`: captures, decisions, reversible views, cross-feature dependencies, change proposals and shared-source review ([experimental context](docs/experimental-context.md#recoverable-task-context)) |
| Decision lookup in your own words | Experimental, opt-in | Local Gemma can return up to two saved quotations after an eligible miss. ChatGPT reads them and asks when support is insufficient. [Decision recovery](docs/experimental-context.md#recoverable-task-context) |
| Local decision judges | Research only | Laya, Mapika and Inkling were tried as readers. The desktop workflow uses ChatGPT. [Trial results](docs/validation.md#inkling-2-mini-decision-judging-gemma-leads--2026-11-27) |
| Source-bound briefs | Experimental, opt-in | `foundry brief`: derived knowledge bound to cited sources ([experimental context](docs/experimental-context.md#source-bound-derived-briefs)). Real-model acceptance deferred; not advertised for release ([owner decision, 2026-11-06](docs/validation.md#owner-decisions--2026-11-06)) |
| Owned generation | Experimental, opt-in | `foundry knowledge` with a supervised local worker ([experimental context](docs/experimental-context.md#owned-local-generation)). Real-model acceptance deferred; not advertised for release ([owner decision, 2026-11-06](docs/validation.md#owner-decisions--2026-11-06)) |
| HTTP boundary analysis | Experimental, opt-in | `foundry boundary`: indexed Python Flask/FastAPI routes; executes no repository code ([experimental context](docs/experimental-context.md#boundary-relationships-and-task-evidence)) |

**Stable distribution status**

- the preview contains source only. The prebuilt binary and crates.io distribution remain unpublished (`publish = false`);
- macOS development bundles have ad-hoc checks. Developer ID signing and notarization remain pending;
- the installed-artifact checks of the signed package with semantic retrieval have not
  run, and stable v0.2.0 waits for them.

The withdrawn local `v0.1.0` tag of 2026-10-04 is not a release.

## Measured results

G1 asks whether an agent that names an identifier gets the evidence in fewer calls
and tokens. A scripted agent (at most 4 MCP calls, no model) answers frozen tasks on
rust-lang/rust 1.99.0 (`checker`; `qualified`, the same names written `module::name`)
and on a Bun monorepo (`bun`); a scripted grep agent is the comparison. Pass@1 means
the first call delivered the evidence: the definition's name line inside a delivered
body, or usage lines in at least min(3, files) files. Result on 2026-10-08, against the
Foundry build before the city map:

| Set | Pass@1 (baseline → city map) | Tokens |
| --- | --- | --- |
| checker | D1 89.1 → 97.8%, D2 82.1 → 98.0%, D3 77.1 → 92.8%, U1 8.2 → 86.6% | median to pass 806 → 234 (grep 682); mean 2,056 → 1,440 |
| qualified | D4 45.7 → 94.0%, U2 8.0 → 81.2% | median 2,017 → 234 (grep 674); mean 2,313 → 1,153 |
| bun | B1 93.1 → 99.1%, B2 16.2 → 96.8% | median 1,994 → 184 (grep 647); mean 1,718 → 455 |

D1–D3 ask for a definition named in backticks whose name has 1, 2–4 or 5–16
definitions, and U1 for the uses of a unique name; D4 and U2 are the qualified
definitions and uses; B1 and B2 are unique-name definitions and uses. "Median to
pass" is the median tokens to pass of unique-name definition tasks (the grep agent's
in parentheses); "mean" is the mean tokens per task. Every regression guard also
passed. Source:
[validation § G1 city-map verdict](docs/validation.md#g1-city-map-verdict--2026-10-08-pass);
targets and baselines: [001 § G1](specs/001-source-state-recovery/spec.md#g1--city-map-measurement).

What this does not show: the tasks, apparatus and results are private and outside
Git; the agent is scripted, so this measures delivered evidence and tokens, not task
success or cost with a real model.

## Requirements and platform support

- **Rust 1.90 or newer** (edition 2024) and a C/C++ compiler: the grammars and the
  USearch index are compiled from C and C++ sources (Xcode command-line tools on macOS).
- **Network on the first build:** Cargo fetches crates and three grammar forks pinned
  by git revision in `Cargo.toml` (`[patch.crates-io]`, Ruby, Perl and Rust, under
  `github.com/dwbimstr`). See [dependencies](docs/dependencies.md).
- **Platforms.** The core merge gates run on macOS arm64. The last hosted core
  checks passed on Linux and macOS before GitHub Actions became unavailable.
  The installable package targets macOS arm64. Source builds of the embedding
  worker use Metal on macOS or CPU on Linux. The optional generation worker
  has separate Linux and macOS isolation profiles. Windows is untested.
  [Worker controls](docs/deployment.md#experimental-owned-generation-controls).

## Install from source

```sh
git clone https://github.com/dwbimstr/context-foundry
cd context-foundry
cargo install --locked --path .        # installs `foundry` into ~/.cargo/bin
# or build without installing:
cargo build --release --locked         # target/release/foundry
```

To build the core without semantic retrieval, add `--no-default-features`.

### Install a package (macOS arm64, unsigned)

`scripts/package.sh` builds a versioned package and `scripts/install.sh` installs it
under a prefix, with upgrade, rollback and uninstall. Developer ID signing and notarization remain pending.
`package.sh` builds offline, so fetch dependencies first.

```sh
cargo fetch --locked
scripts/package.sh --out dist
scripts/install.sh install --package dist/context-foundry-0.1.0-macos-arm64.tar.gz --prefix ~/.local
scripts/install.sh upgrade --package NEWER.tar.gz --prefix ~/.local --store ~/src/repo/.context-foundry
scripts/install.sh rollback --prefix ~/.local
scripts/install.sh uninstall --prefix ~/.local
```

Every file is checked against the package manifest; versions sit side by side and
`PREFIX/bin/foundry` follows the current one. Uninstall never removes stores, memory
or caches. Details: [deployment § Lifecycle and installation](docs/deployment.md#lifecycle-and-installation).

## Quickstart

From the checkout, with the small example workspace:

```sh
cargo build --release --locked
export PATH="$PWD/target/release:$PATH"

foundry --store /tmp/foundry-demo index examples/workspace   # creates the store
foundry --store /tmp/foundry-demo search parse_record
foundry --store /tmp/foundry-demo context parse_record --tokens 1024
foundry --store /tmp/foundry-demo context 'who calls parse_record' --tokens 1024
foundry --store /tmp/foundry-demo retrieve --handle 'HANDLE'   # a handle from the output
foundry --store /tmp/foundry-demo status
```

A store is created only by an explicit `index` or `bootstrap --apply`; reads on a
missing store fail with `store_not_found`. A store is bound to one workspace path. Run `index` again after
editing files. The usage question above gets approximate doors because no compiler
references were imported. Graph bundles add producer-supplied file relationships:

```sh
foundry --store /tmp/foundry-demo import-graph examples/graph.json
foundry --store /tmp/foundry-demo graph src/main.rs --depth 1
```

## Use it from an agent

### ChatGPT desktop on your Mac

For a single connection, the desktop host launches `foundry mcp` over stdio
and the child holds the project store. For two open chats, point both at one
authenticated loopback owner so each can read the other's saved changes.
[Two-chat setup](docs/deployment.md#use-the-same-store-from-two-desktop-chats) · [Desktop process layout](docs/architecture.md#what-runs-on-the-desktop).

Open the indexed repository as a trusted local project in the ChatGPT desktop
app. From that repository, use a Foundry executable installed outside Cargo's
build cache. The following commands configure this project only.

```sh
foundry --store "$PWD/.context-foundry" index "$PWD"
mkdir -p .codex
touch .codex/config.toml
foundry --store "$PWD/.context-foundry" connect --host chatgpt-desktop \
  --root "$PWD" --experimental-task-context --apply-config .codex/config.toml
```

In **Settings → MCP servers**, restart the server, then check `/mcp` in the
composer. In the project chat ask “Use Context Foundry to search for a symbol
I name, retrieve its handle, and show the cited lines.” Choose a symbol from
your checkout. The tool call and returned lines verify discovery and readback
in the app. `--experimental-task-context` also enables explicit task revisions,
recovery and review. Omit it for the ordinary catalog. To disconnect, use
`foundry connect --remove-config .codex/config.toml`.
To visit a verified backup from the same project and return, see the [desktop store switch](docs/deployment.md#switch-the-desktop-to-a-verified-restore-and-back).
To find decisions without naming a feature, see the [decision-profile setup and limits](docs/deployment.md#desktop-decision-lookup).
See the [ChatGPT desktop MCP guide](https://learn.chatgpt.com/docs/extend/mcp).

If Settings lists the project server but the chat does not, compare the
project and user-level catalogs. A user-level fallback can point to the demo
in a separate store. Keep the real repository binding in the trusted project.
Check `status` before relying on a citation. For project discovery follow
the [Foundry-first session instructions](AGENTS.md).

The [two-client handoff exercises](examples/task-handoff/README.md) create a
separate synthetic workspace for testing stale evidence and conflicting claims.

### Other local clients

```sh
foundry bootstrap --root ~/src/repo             # inspect: prints a report, writes nothing
foundry bootstrap --root ~/src/repo --apply     # create ~/src/repo/.context-foundry and index
foundry connect --host omp --root ~/src/repo --print-config     # or --host codex
```

`connect` prints the host configuration, the launch command and the tool-use
instructions; it edits a host file only with `--apply-config FILE`, and
`--remove-config FILE` restores that file's previous bytes. The printed configuration
launches the stdio server:

```sh
foundry --store ~/src/repo/.context-foundry mcp --root ~/src/repo
```

Five default tools read source or status (`search`, `context`, `retrieve`,
`references` and `status`). The other two are `index`, which can update a
primary or admitted reference store, and `memory`, which reads and writes
primary-workspace records. The opt-in `task_context` tool reads and writes revisioned task records in the primary workspace. Keep
`.context-foundry/` out of version control.

When the store is free, a coding agent with shell access can open it directly
with the CLI. While the desktop owner holds it, use the MCP tools for that store.

```sh
foundry --store ~/src/repo/.context-foundry context 'parse_record callers' --tokens 2048
```

This path needs no second coding-agent process or local generation model. Prefer
Foundry for admitted-source discovery, then follow its cited handles with `retrieve`;
use current-file reads or search when coverage or required semantics are unavailable.
CLI output budgets measure delivered context, not the host's total token usage or
billing. For composed implementation/caller/test evidence, create a `task-context`
first and supply its `--task ID --task-revision N` with `--compose-evidence`; add
`--compact-evidence` to omit repeated metadata.

Optional local embeddings can be prepared during bootstrap with an explicit budget:

```sh
foundry bootstrap --root ~/src/repo --apply --components lexical,semantic \
  --profile /abs/semantic-profile.json --semantic-budget-seconds 300 \
  --development-isolation
```

The profile must identify already installed, pinned artifacts. Current worker
acceptance uses explicit development isolation; production signing/isolation remains
unaccepted. The semantic budget starts after indexing. Incomplete preparation exits
1 with its reason and retained progress; rerunning reuses completed cache entries.
An unchanged prepared repository requires zero embedding calls. Lexical context
remains usable after optional preparation fails. See [deployment](docs/deployment.md).

**Several sessions on one repository.** The default stdio process holds the store
until its connection closes. A second process opening that store gets `store_busy`.
For concurrent hosts, run one shared owner on IPv4 loopback
with a bearer token read from an environment variable, and print matching host
configuration. The variable (here `FOUNDRY_TOKEN`) must hold the same secret in the
owner's and the host's environment; configuration carries only its name.

```sh
foundry --store ~/src/repo/.context-foundry mcp --root ~/src/repo \
  --transport streamable-http --bind 127.0.0.1:9633 --auth-token-env FOUNDRY_TOKEN
foundry connect --host codex --root ~/src/repo --print-config --http-port 9633 --token-env FOUNDRY_TOKEN
```

`mcp --reference ROOT=STORE` (repeatable, up to 8) admits other indexed repositories;
`mcp --budget FILE` sets delivery budgets
([adapter economics](specs/003-agent-retrieval-context/contracts/adapter-economics.md)).

## What works

Short pointers; each links to its contract.

- **Search and context.** `search` prints one locator line per hit (`--path` restricts
  it to a subtree); `context` packs cited items under `--tokens`, with
  `--strategy auto|search|graph`. Wire format: [context-v2](specs/001-source-state-recovery/contracts/context-v2.md).
  Add `--retrieval-trace-dir NEW_PRIVATE_DIR` to record selection and packing decisions,
  including stale/capped candidates, shortened forms, unsupported citations, and budget
  omissions. Traces are bounded diagnostics, not evidence of host consumption.
  Lexical behavioral selection has been on by default on the
  experimental line since 2026-11-11 and reached `main` in the November 20 merge. A behavior question such as "how does …" about
  one resolved type gets the type's address and up to four of its methods that match
  the question, instead of the type body, when the candidates include such a method;
  otherwise the ordinary anchored result is kept. An eligible plain-language question
  that names no identifier uses prose selection. Pass
  `--experimental-behavior-context=false` to `context`, `search` or `mcp` for the ordinary
  lexical path. Since 2026-12-11 `search` uses the same prose selection for a plain
  sentence. The flag changes lexical delivery only, and no real-agent benefit is
  claimed
  ([contract](specs/001-source-state-recovery/contracts/context-v2.md#experimental-behavioral-support--001-t010-2026-10-09),
  [evidence](docs/validation.md#t010-singleton-qualification--2026-11-11)).
- **Retrieve.** `retrieve --handle H` returns exact bytes, optionally narrowed with
  `--lines`, or `--view outline`; long spans continue with `next:`.
- **Compiler references** ([005](specs/005-graph-evidence-lifecycle/spec.md)).
  `import-scip --index FILE --snapshot MANIFEST` imports a rust-analyzer SCIP artifact
  bound to the indexed source; `references --handle H` or `--symbol-id S` pages through
  them. Facts go stale when indexed source changes, until a fresh import.
- **Project memory** ([008](specs/008-scoped-durable-memory/spec.md)).
  `foundry memory put|update|get|forget|search|export`; `context --include-memory` adds
  validated `mem:` lines with `[links:fresh]`, `[links:stale]`, `[links:missing]`, or
  `[links:none]`; mixed states join with `+`. These describe linked sources, not the
  truth of a decision. Stale or missing links never delete the record. Nothing is
  harvested from transcripts.
- **Multi-root** ([007](specs/007-multi-workspace-context/spec.md)). Admitted roots are
  merged with per-root coverage; an unavailable root is named, not skipped.
- **Recovery** ([001](specs/001-source-state-recovery/spec.md)). Interrupted indexing
  resumes with `refresh`; a broken search index is rebuilt by `repair-index`; reads
  never create, upgrade or repair a store.
- **Usage import.** `foundry usage import --host omp|codex --session FILE` summarizes
  a host session's provider usage and Foundry payloads offline.
- **Semantic retrieval** ([009](specs/009-optional-semantic-retrieval/spec.md),
  optional). `semantic prepare|status|purge` embed each definition's body with its
  enclosing unit and file overviews (complete `hierarchy-v1`, the default since F4;
  address cards stay selectable) using a pinned GGUF model on a statically linked
  llama.cpp worker; dense results serve only queries without an anchor. Model
  execution currently requires `--development-isolation`.
- **Owned learning** ([013](specs/013-owned-learning/spec.md), frozen off) and the
  **model gateway** (`foundry gateway`, `gateway-omp`;
  [003 T004](specs/003-agent-retrieval-context/spec.md#t004--forward-and-meter-an-actual-supported-model-workflow)):
  see [learning](docs/learning.md) and [deployment](docs/deployment.md).

## Limits

- One store has one owner: a CLI command, a stdio MCP session or the shared HTTP
  owner. Others get `store_busy`.
- Results describe the **indexed snapshot**, not the current bytes on disk. Nothing
  watches the workspace unless you start `mcp --watch`, which is opt-in and off by
  default
  ([001 T011](specs/001-source-state-recovery/spec.md#t011--maintain-the-admitted-workspace-from-filesystem-change-hints)).
- Excluded from indexing: hidden files, ignored paths, `target`, `node_modules`,
  symlinks, non-UTF-8 files and files over 2 MiB. The sensitive-file deny rules are
  narrow; they are not a secret or PII scrubber.
- Lexical search retains at most 256 candidates per root, and exact definitions at most
  64 per anchor (up to four anchors); ranking may examine every matching index
  document. `references` examines at most 256 records in 64 files per call; graph
  traversal at most 256 edges and 64 files. A SCIP import accepts artifacts up to
  1 GiB. These are fixed bounds, not evidence of million-file scale.
- Doors answer "who uses X", not "what does X use". Definitions generated by macros
  have no unit. Other named limitations are listed per language in
  [context-v2 § Languages](specs/001-source-state-recovery/contracts/context-v2.md#languages).
- Compiler references come only from an imported artifact; Foundry never runs the
  producer.

## Documentation

| Read | For |
| --- | --- |
| [Spec portfolio](specs/README.md) | What each spec delivers and its status |
| [Validation](docs/validation.md) | Acceptance evidence, measurements and their limits |
| [Architecture](docs/architecture.md#current-architecture) | Current data flow, capability map, runtime owners and optional models |
| [Task workflow](docs/experimental-context.md#recoverable-task-context) | Capture originals, save decisions, follow dependencies and review changed sources |
| [Resumable handoff](docs/resume-context-ecosystem.md) | Current branch disposition, accepted evidence and open gates |
| [Deployment](docs/deployment.md) | Bootstrap, worker isolation, package lifecycle |
| [Context-v2 contract](specs/001-source-state-recovery/contracts/context-v2.md) | Wire format, city map, languages, packing |
| [Graph bundle format](docs/graph.md) | `import-graph` input |
| [Owned learning](docs/learning.md) | The frozen learning subsystem |
| [Measurement handoff](docs/measurement-handoff.md) | Measurements still owed: the installed-artifact checks on the signed package (row 4, which blocks release) and the newer numerical, scale and hardware checks |
| [Release checklist](docs/release.md) | What a release requires |
| [Dependencies and licenses](docs/dependencies.md) | Third-party crates, forks and licenses |
| [Context packet](docs/context-packet.md) | Orientation for a new maintainer or agent |
| [Changelog](CHANGELOG.md) | Unreleased changes |

## Contributing, security and license

Contributions are welcome; read [CONTRIBUTING](CONTRIBUTING.md) first and follow the
[Code of Conduct](CODE_OF_CONDUCT.md). Report vulnerabilities privately as described
in [SECURITY](SECURITY.md).

Context Foundry is [MIT licensed](LICENSE). Dependencies keep their own licenses, and
model and dataset terms are independent of this license. The repository contains no
private datasets, transcripts or model weights.
