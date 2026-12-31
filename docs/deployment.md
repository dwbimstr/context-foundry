# Bootstrap, isolated workers and deployment

The standard installation runs a Rust CLI or a local MCP owner for explicitly
admitted roots. ChatGPT desktop is the primary project-memory client. Codex and OMP
also have connection profiles. Model workers are optional. Development bundles
have install, upgrade, rollback and uninstall receipts. The first public release
still requires the signed semantic package and its installed-artifact checks. [Architecture](architecture.md#current-architecture) ·
[Acceptance and remaining work](resume-context-ecosystem.md) · [Release checklist](release.md).

## User flow and ownership

1. Install the Rust core for the declared target; ordinary source retrieval works
   without ML packages, weights, virtualization or a provider credential.
2. Explicitly ask to bootstrap a named local repository. `bootstrap` inspection shows
   the canonical root, private store, admitted/excluded scope, requested components,
   existing resources and next action. Applying it creates/updates that store and
   indexes baseline source. It does not discover/enroll roots from session text.
3. Connect the chosen host using printed per-project MCP configuration and the
   [native-discovery guidance](../specs/003-agent-retrieval-context/spec.md#native-source-discovery-and-fallback).
   The configured agent uses Foundry before grep/ripgrep for eligible discovery;
   exact-pattern/current-file and unavailable-retrieval fallbacks remain explicit.
   With default stdio, the Foundry child owns the store for the life of its
   transport connection. Shared loopback HTTP lets independent clients connect
   to one owner. Send refreshes to the active owner through `index`. Each repository gets a
   separate store/configuration; shared mode is not a federation service. One owner
   may also admit outside repositories as references at launch for one budgeted
   multi-root response ([007](../specs/007-multi-workspace-context/spec.md),
   implemented 2026-10-04); each reference keeps its own store.
4. Request semantic preparation under an explicit profile/budget when useful. Baseline
   context stays available while coverage arrives; missing runtime/weights/jail are
   named setup requirements. Compiler artifacts follow the explicit 005 import route.
5. Use budgeted context. A host adapter may additionally reserve complete-request
   capacity and report actual usage. For forwarding/metering, explicitly launch the
   optional Rust gateway and point a supported host's provider configuration at it.
   Display exactly which boundary is controlled; MCP alone does not redirect traffic.
6. Opt approved examples into learning, finish the store-owning session, prepare/train
   a bounded batch, inspect results, select a checkpoint and restart. Repeat with new
   examples; retained artifacts support rollback. No automatic fitting or promotion.

Core/store owns source truth, identity, consent records and context admission.
Adapter owns host integration and context allocation. The optional gateway owns only
forwarded-request admission, upstream credentials and observed provider receipts; it
has no source-store access. Worker supervisor owns lifecycle/access/resource bounds. Workers own only
computation over explicit inputs. A worker cannot open the live store or call back
to broaden its own permissions. External platform/library dependencies retain their
licenses; all first-party glue/trainer/worker implementation stays Rust, except the
narrow opt-in host-extension exception in
[architecture](architecture.md#owned-learning-and-isolation) (the `pilot-capture` OMP
bridge; owner decision, 2026-11-06).

### Indexing a working set in a large checkout

Keep the checkout available to the agent's normal Git and file tools. To narrow
Foundry's index for a task, give its initial `index` process and its subsequent
MCP owner the same Git ignore configuration. In the formatter exercise the
operator used a separate Git config with `core.excludesFile` pointing to the
chosen patterns, and set `GIT_CONFIG_GLOBAL` only on those Foundry processes.
Use a dedicated store for the scoped index. Carry forward any local exclusions
you rely on when preparing the config. Include the language, consumers, tests
and maintenance decisions the task may require.

Read the indexing report and call `status` on the connected owner. Its
`source_count` measures admitted sources. Use the repository's tracked
inventory for the checkout size and compiler or repository-wide discovery
when an answer needs exhaustive caller coverage. The [million-file formatter
exercise](validation.md#a-formatter-edit-in-a-million-file-checkout--2026-12-09)
records both counts and the observed limit of an unfiltered index.

## Bootstrap contract (003 owner)

Implemented CLI: `foundry bootstrap --root ROOT [--store DIR] [--apply]
[--components lexical,semantic,graph] [--profile FILE]
[--semantic-budget-seconds N] [--semantic-cache-cap BYTES] [--development-isolation]
[--graph-index FILE --graph-snapshot FILE]`. Default is inspection only,
components lexical, store `<canonical-root>/.context-foundry`. Validate root/arguments
before writes. Inspection never initializes a store, opens its writer, loads a model,
executes repository code or claims full corpus counts; unknown estimates remain unknown.

`--apply` authorizes the requested indexing/preparation within that explicit root.
It is a thin caller of existing 001/005/009 operations with one owner, not a durable
bootstrap workflow engine. No re-request for permission already granted by the user.
It does not authorize downloads, compiler execution, training, global host edits or
publication. Those remain separately selected operations with concrete resources.

Graph bootstrap requires `--graph-index FILE --graph-snapshot FILE`; omitting both
is a setup requirement, supplying only one is invalid input. The wrapper consumes a
completed artifact; it never runs package/build/proc-macro scripts. Semantic bootstrap
requires a pinned local profile with explicit time/work limits. No implicit Hub access
or dependency installer. Source commits survive optional setup failure. Return component
states `ready`, `partial`, `needs_setup` or `failed`, reasons, pending work and exact
next commands; overall `complete` only when all requested components meet their declared
scope. Exit 1 on incomplete application; inspection can exit 0 with setup requirements.
Never call partial semantic preparation a fully prepared repository.

Semantic preparation requires `--apply`, the `semantic` component, `--profile FILE`
and `--semantic-budget-seconds N`. Include `lexical` to index source first.
The semantic time allowance begins
after source/graph indexing; the profile bounds worker resources and
`--semantic-cache-cap` bounds the vector cache (default 2 GiB). Development isolation
requires explicit `--development-isolation`. Without a preparation budget, an existing
profile is `unverified`: file existence proves no runtime or coverage readiness.
Semantic-only application requires a completed source scan in the existing store
and prepares that indexed snapshot. The wrapper keeps one
store owner through indexing and preparation and returns the ordinary preparation
receipt as `semantic_preparation`, including coverage, model calls and partial-stop
reason. Retry guidance retains the selected limits and isolation mode. No implicit
download, generation model or host login is needed.

Interrupted application reuses the existing store and completed cache via each owner's
normal retry; it does not reinitialize or repeat committed inference. Busy is reported,
not resolved by killing another owner. Source/graph/semantic scopes stay explicit.

`foundry connect --host HOST --root ROOT --store DIR --print-config` prints configuration
for an implemented host/version, with absolute binary/root/store paths and bounded
context policy. Unknown host/version is `host_unsupported`. It does not edit global
files, expose arbitrary shell commands or start a daemon. User/agent installation uses
only session-authorized config changes and preserves unrelated prior bytes. 003 T003
must test one actual host; generic MCP is not proof of provider interception.
The supported values are `chatgpt-desktop`, `codex`, `omp`, `claude-desktop`,
`claude-code`, `opencode`, `cursor` and `antigravity`. The ChatGPT desktop
project and Codex use TOML. The earlier OMP and Codex CLI checks used OMP 18.4.9
and Codex CLI 0.159.2. Output includes host config text, the instruction block,
exact launch arguments and a capability note. Printed tool timeouts exceed the maximum
1,200,000 ms index timeout (OMP `timeout`, Codex `tool_timeout_sec`). Codex requires
per-call approval for MCP tools by default, which blocks non-interactive runs; tools
therefore declare MCP `readOnlyHint` annotations, and the printed Codex config sets
`default_tools_approval_mode = "writes"` with `approve` for `index` (it writes only
Foundry's own store for the bound root); an operator may tighten this. TOML uses an owned block. For a JSON host, `--apply-config FILE` inserts
the generated server member into the selected file. An adjacent ownership receipt
holds its digest. `connect --remove-config FILE` uses that receipt and preserves
other members and their formatting. An existing unowned server, edited registration,
ambiguous duplicate member or JSONC input requires manual reconciliation.
OpenCode uses `mcp`. The other JSON hosts use `mcpServers`. [OpenCode configuration](https://opencode.ai/docs/mcp-servers/) · [Claude Code project configuration](https://code.claude.com/docs/en/mcp) · [Antigravity configuration](https://antigravity.google/docs/migration/codex/).
Implemented: 007 adds `--reference ROOT=STORE` (at most 8) to
`connect` and `mcp`, so the printed launch argv admits those references; 003 T005
replaces the instruction block with its token-economics text and appends the optional
OMP routing-hook note to the OMP capability note.
The separate `gateway-omp` command configures OMP for an owned
gateway run; `connect` configures MCP retrieval. Never print a
bearer/API key, transplant subscription credentials or silently change existing
provider/model settings. Refer to the gateway's exact
[protocol and accounting contract](../specs/003-agent-retrieval-context/contracts/adapter-economics.md).

### Tool discovery in Claude Code

When restricting built-in tools with `claude --tools`, include `ToolSearch`
to keep on-demand MCP discovery available. Omitting it causes Claude Code to
load MCP definitions up front. For example, a coding session restricted to
local file tools can use `--tools Read,Edit,Write,Glob,Grep,ToolSearch`.
The ordinary interactive client already manages discovery. This setting is
relevant to scripts that supply their own tool list. On the measured Editorial
task Claude still consulted Foundry for the decision and signed receipts.
[Claude Code MCP tool search](https://code.claude.com/docs/en/mcp#configure-tool-search)

### Session-start hook for Claude Code

Claude Code can run a command when a session starts after a compaction or a resume.
With a pinned task, `connect` prints a hook block that puts that notebook's saved
view back before the next turn:

```sh
foundry connect --host claude-code --root ROOT --print-config \
  --experimental-task-context --http-port PORT --token-env NAME --resume-task TASK
```

The output gains a `session_hook` field: a `hooks.SessionStart` entry with matcher
`compact|resume` whose command is
`foundry --store DIR --shared-owner session-hook --task-id TASK`. Merge it into
Claude Code's settings by hand; Foundry prints it and never writes host settings.
The hook reads through the shared server, so `--resume-task` is refused without
`--experimental-task-context`, `--http-port` and `--token-env`, and for every other
host, which keeps the instruction-based reopen. The shared server must run with `--advertise-owner`.
The bare hook command expects the configured token variable. For a normal launch
on a machine with a project headers file, put the hook in
`.claude/settings.local.json`, preserving existing hooks and permissions. Its
command can call an owner-local helper that reads the existing project bearer,
sets the configured variable for the hook child and execs the printed Foundry
command with its original stdin and stdout. Keep the bearer in its protected
file. The chat process does not need to inherit the variable. Pin one task
explicitly. To change the pin, substitute the new task ID in the command. To
disable it, remove that one SessionStart entry.

Claude Code 2.1.340 also runs the primary checkout's `.claude/settings.local.json`
hooks in its linked Git worktrees, next to a worktree's own. The session-start hook
therefore needs no copy in a worktree: a copy delivers the same view twice. A
worktree needs its own entry only for the `--worktree-of` edit hook below, because
the primary checkout's edit hook stays silent there
([receipt](validation.md#the-session-start-hook-already-reaches-linked-worktrees--2026-12-17)).

A terminal session received its pinned task after a manual `/compact` on Claude
Code 2.1.339 and after a normal `--resume` on 2.1.340. The latter retrieved a
decision changed while the session was closed. An interactive Claude Code 2.1.340
chat also received its corrected task after automatic compaction and applied it on
the next operator turn. See the [automatic compaction receipt](validation.md#a-claude-code-edit-follows-a-correction-after-automatic-compaction--2026-12-08).
Desktop-app launches remain unverified. A missing credential leaves a one-line failure and
unverified decisions. See the [manual compaction receipt](validation.md#a-pinned-task-comes-back-after-a-real-claude-code-compaction--2026-12-08),
[resumed edit receipt](validation.md#a-resumed-claude-code-edit-preserves-historical-receipts--2026-12-08)
and [hook contract](experimental-context.md#re-deliver-the-view-after-compaction).

### Edit hook for Claude Code

With `--experimental-task-context`, `--http-port` and `--token-env`, `connect --host
claude-code` also prints an `edit_hook` field: a `hooks.PreToolUse` entry with matcher
`Edit|Write|MultiEdit`. Before such an edit it names the saved rule linked to the code
being replaced, and that code's callers
([what it prints](experimental-context.md#name-the-rule-and-its-callers-beside-an-edit)).

Merge it into Claude Code's settings by hand; Foundry never writes host settings. It
needs the same token variable and `--advertise-owner` server as the session-start hook,
and prints nothing without them. The command ends in `|| true` on purpose: Claude Code
reads exit code 2 as a refusal, and an older `foundry` that does not know `edit-hook`
exits 2. Keep it. To remove the hook, delete the block.

In a linked Git worktree, the same block with `--shared-owner` stays silent: the
owner's index does not cover that tree's files. To get advice there, use `--worktree-of
MAIN_STORE edit-hook` instead, where `MAIN_STORE` is the primary checkout's store; the
token variable is the same. The edited file must be in a worktree that shares the owner
root's Git common directory. The hook then checks the linked code and each caller against
that worktree's own files and prints a `here` state for each: `same`, `moved` (with its
line there), or `changed`, `ambiguous` or `missing`, which need review. A rule whose
linked code changed in the worktree is not printed, and no primary handle is
([receipt](validation.md#edit-advice-in-a-linked-worktree--2026-12-17)).

### Coding-agent profile for Claude Code

`--profile coding-agent` serves three short tools instead of the default catalog:
`find_decisions`, `context` and `record_decision` (left out with `--memory-read-only`).
It turns notebooks on and is for Claude Code only. A server started with
`--experimental-task-context` offers it at `/mcp/coding-agent`, beside the unchanged
default catalog at `/mcp`:

```sh
foundry connect --host claude-code --root ROOT --print-config \
  --profile coding-agent --http-port PORT --token-env NAME
```

The output prints no project instructions, because the server sends its own. Its
`agent_hook` field takes the place of `edit_hook`; don't install both. It runs
`foundry --store DIR --shared-owner agent-hook || true` after `Read` and `Grep`, before
`Edit`, `Write` and `MultiEdit`, and at every session start:

- **Code without a saved rule:** it prints nothing.
- **Code with one:** at most 300 bytes with the rule's ID, its text and its nearest
  callers. Each chat sees a rule once on a read and once more at its first edit. It sees
  it again after the rule or its callers change, and after a compaction, clear or resume.
- **Moved or changed code:** the rule is still named, marked `moved` or `code changed,
  recheck`.

It never refuses an edit; keep the `|| true`, as for the edit hook. Three limits: files
read through a shell command get no message until the edit, calls to names shorter than
four letters aren't matched, and linked worktrees need `edit-hook` with
`--worktree-of`.

A link can be written as `path::symbol`, as in `src/store.rs::Engine::open`, here and
in `task_context`. If the file defines the name more than once, nothing is saved and
the reply lists the candidates.

### Identify the running desktop owner

In the project chat, ask the Foundry `status` tool for its `workspace_id` and
compare it with the project's bootstrap report. On macOS, the store file also
identifies the owner when the chat's tool catalog is unavailable. Set `STORE`
to the project's configured store directory, then run:

```sh
lsof -nP "$STORE/knowledge.redb"
```

Use the reported PID in `ps -p PID -o pid=,ppid=,comm=` to identify the process
and its parent. `lsof -nP -a -p PID -d 0,1` shows the desktop owner's stdin and
stdout pipes. For an explicitly shared HTTP owner, `lsof -nP -a -p PID -iTCP -sTCP:LISTEN`
shows the loopback listener. A synthetic demo opens a different database file.
[Observed desktop layout and lifecycle](architecture.md#what-runs-on-the-desktop).

### Switch the desktop to a verified restore and back

The shared project connection can offer one restored copy of the same
workspace. Say “Switch new chats to my verified restore,” then open a fresh
project chat. Ask it to identify the store with `status` and reopen the saved
decision. Say “Switch new chats back to the original” to return. A chat
already open, including the one that requested a switch, keeps its own store.
If a host reconnects an existing chat, its new MCP session takes the current
selection. The project owner starts on the original after a restart.

To admit a recovery copy, first follow the [closed-store restore procedure](release.md#recovery-and-rollback).
Keep the restored directory separate and verify its files before opening it.
Save the original Foundry notebook's `task_context render` JSON with the
chosen decision expanded. While the restored directory is closed, run:

```sh
umask 077
foundry --store "$RESTORED" verify-restore --entry-id "$DECISION_ID" \
  < "$ORIGINAL_VIEW" > "$PRIVATE_DIR/restore.json"
```

On success, add `--desktop-restore /absolute/private/path/restore.json` to
the existing shared HTTP owner's launch arguments alongside
`--experimental-task-context`. If the project restricts enabled tools, add
`desktop_store` to its allowlist. Restart that project owner once for
admission. Routine switches use the existing connection and require no restart.

`desktop_store` with `{"op":"describe"}` identifies this session, the selection
for new chats, the two location IDs and the decision admitted as proof
(`admitted_decision`). That entry is fixed when the copy is admitted; it is not the
copy's current notebook. `restored_unchanged_since_admission` turns false after any
edit to that notebook in the copy, even when the decision itself stands, and selecting
recovery then needs a new manifest. It is null when the copy was not read, with
`restored_check_error` saying why (`busy` can be retried). On an
explicit request, send `select` with `expected_location_id` set to the returned `selected_location_id`
and `target_location_id` set to the requested destination.
A concurrent change to the selection requires a new description. Selecting
recovery rechecks the workspace, directory, task revision, current decision,
author, provenance and text digest against the original evidence. A change to
that notebook can require a new manifest. A failure leaves the selection in
place. Returning home works even after an edit in the restored copy.

The recovery connection serves the core tools for its primary root, including
ordinary project-memory writes, under the existing delivery budget. The
original keeps its configured references, workers and profiles. Edits made
in the restored store stay there. Switching selects a store for new sessions
and does not merge their histories.

### Use the same store from two desktop chats

Run one project owner with `--transport streamable-http --bind 127.0.0.1:PORT
--auth-token-env NAME`, retaining the project's store, root and task/decision
profile arguments. Select a fixed local port for this installation. Each chat
opens its own native MCP session at that owner's `/mcp` URL. Closing a chat
leaves the other session and the owner available.

When user scope already supplies a stdio demo named `context-foundry`, disable
that inherited registration in the trusted project's configuration and register
the HTTP URL under `context-foundry-project`. This keeps the demo available
elsewhere and avoids combining inherited stdio arguments with the project URL.
Keep the project's existing tool approval settings on the HTTP registration.
If the project lists `enabled_tools`, include `diff_impact` there for
pre-commit review. Open a fresh project chat after a catalog change. Check
that `status.store_location_id` matches the original location reported by
`desktop_store describe` when verifying a rollout on the original store.

For a desktop app already running without the bearer in its environment, set
`http_headers_helper` to an absolute path to a private local executable that
returns the Authorization header as JSON. Store the credential outside the
repository with owner-only access. The server receives the same bearer through
its named environment variable. On the project Mac the explicit launcher is
in the workspace-ID directory under `~/.local/share/context-foundry-desktop/projects/`
as `start-project-mcp`. Run it once if the owner has stopped, including after
a reboot. Starting a chat requires no launcher or restart. A chat opened before
the initial transport change can retain its old catalog; open the two chats
after setup. [Desktop MCP configuration](https://learn.chatgpt.com/docs/extend/mcp?surface=desktop).

### Terminal and worktree access to the desktop owner

Launch a shared HTTP owner with `--advertise-owner` to publish private
endpoint metadata inside the selected store. Set the same named bearer-token
environment variable in the terminal. `foundry --store DIR --shared-owner
context "question"` resolves the local endpoint, verifies its store-location
ID and uses the running owner's capabilities. Status, search, retrieve,
diff-impact and bounded notebook reads also support this route. The notebook
reads are `list`, `render`, `find_decisions`, `peek`, `inspect`,
`change_brief`, `review_brief`, `decision_card` and `recheck_card`; anything
else is refused with `read operations only`. A
[decision card](experimental-context.md#hand-one-rule-to-a-worker-as-a-card)
is cut only here and on the direct command line, never by the MCP tool.
Local-only model and trace options belong on the owner.

A shared read needs the record the owner published. When the store holds none,
because no server is running or the server was started without
`--advertise-owner`, every shared read and the `owner-stdio` bridge fail with
code `owner_unadvertised` and name that option; the store is not opened. The fix
is in whatever starts the server: its launch command must pass
`--advertise-owner`, which `connect --print-config` has printed in every shared
launch command since 2026-12-03. A record that exists but is not a private
regular file of at most 8,192 bytes for this store keeps its own refusal, and a
store directory that does not exist reads `store_not_found`.

`foundry --store DIR doctor` reports the index and store identity. For an
advertised owner it also reads live runtime status and the listening address.
For a busy unadvertised store it reports the file-holding PIDs when available.
`connection` and the exit status are unchanged. Beside them, `layers` answers
three separate questions:
- `registration`: is the host registered for this store?
- `owner`: is a process holding the store?
- `live`: does that owner answer?

Each layer has a stable `code`, a `blocking` flag and a one-line `fix`.

| Layer | Code | Blocking | Meaning |
| --- | --- | --- | --- |
| `registration` | `not_checked` | no | No host file was named. |
| `registration` | `registered` | no | Foundry's entry names this store; an HTTP entry or stdio bridge also names the published owner's port and token variable. |
| `registration` | `missing` | yes | The file has no Foundry entry. |
| `registration` | `edited` | yes | Foundry's entry no longer matches what Foundry wrote, or Foundry never recorded it. For `codex` and `chatgpt-desktop`, which keep no receipt, this covers damaged markers and an entry whose URL, token variable or `--store` is no longer in the form Foundry writes; other edits inside the markers are not detected. |
| `registration` | `other_store` | yes | The entry names another `--store`. |
| `registration` | `endpoint_mismatch` | yes | An HTTP entry or stdio bridge names a port or token variable the published owner does not advertise. |
| `registration` | `unverified` | yes | An HTTP entry names no store, and this store publishes no owner to compare it with. |
| `registration` | `unreadable` | yes | The file is missing, a link, over 1 MiB or not a JSON object. |
| `owner` | `advertised` | no | A published record names this store's owner. |
| `owner` | `busy_unadvertised` | yes | A server without a published record holds the store. |
| `owner` | `offline` | no | Nothing holds the store; commands open it directly. |
| `owner` | `record_invalid` | yes | A published record exists but is not private, belongs to another store location or does not parse; no connection is tried. |
| `live` | `connected` | no | The advertised owner answered for this store. |
| `live` | `not_attempted` | no | There is no valid published record to connect to. |
| `live` | `credential_unavailable` | yes | The owner's token variable is not set in this shell, or the owner rejected its value. |
| `live` | `unreachable` | yes | The connection failed or timed out. |
| `live` | `other_store` | yes | The published port answers for another store. |
| `live` | `refused` | yes | The owner returned an error or missed the read deadline. |

`doctor --host HOST --host-config FILE` fills the registration layer.
- It reads FILE without writing it, and prints nothing from any other entry.
- It accepts the same hosts as `connect`; an unknown host fails with
  `host_unsupported`.
- The two options must be given together. They are refused with
  `--shared-owner` or `--worktree-of`.
`connect --shared-http PORT --token-env NAME` prints shared configuration.
Claude, Cursor, Antigravity and OpenCode use a stdio bridge to the advertised
owner. The client must supply the named environment variable to the bridge.

From a linked Git worktree, pipe a notebook read to `foundry --worktree-of
MAIN_STORE task-context`, or use `edit-hook` there as described under the edit hook
above. Foundry checks the common Git directory. Working-tree
source queries use their own admitted index. After a checkout moves, close its
owner and run `foundry --store DIR rebind --root NEW_ROOT`. The original path
must be absent and every indexed file must match at the destination. Verified
moves preserve the workspace ID and historical handles. Reindex explicitly
to admit additional files.

### Desktop decision lookup

Core Foundry retrieves the saved evidence without embedding weights. In a
client connected to a Gemma-enabled owner, request ordinary lookup with
`{"op":"find_decisions","text":"...","core_only":true}`. This skips local
embedding inference for that request. Omit `core_only` to permit the owner's
configured fallback. To run the whole installation without weights, start
the core owner with `--experimental-task-context` and omit the semantic
profile. The tested EmbeddingGemma 2 text weights and tokenizer together
occupy 562.8 MiB. A per-request opt-out on an existing Gemma installation
skips inference and keeps those files on disk.
[Measured model files](validation.md#mapika-4b-q4-judging-gemma-decision-leads--2026-11-27).

For code and decision semantics together, pass both `--semantic-profile FILE`
and `--decision-semantic-profile FILE` for the same profile to the experimental
MCP owner or to `connect` when generating its launch command. Prepare the
code index as usual. Both lanes use one resident worker. Generated shared
HTTP launch commands include `--advertise-owner` for all eight hosts.

Choose the answering model in the client. In ChatGPT Work, select GPT-6
Luna in the chat's model picker if available. In OMP, select the active
reader with `--model <provider/model>`. In OpenCode, use `/models` or
`opencode run --model <provider/model>`. For example, choose Claude
Haiku if your configured provider lists it. An OMP lightweight role or
OpenCode's `small_model` setting alone does not select the current reader.
Foundry makes no provider call to answer a lookup. The client sends the
returned evidence to its selected reader under that client's plan.
[Client settings and provider references](context-ecosystem-plan.md#from-a-saved-decision-to-the-next-correct-action) ·
[Tested combinations](validation.md#governing-clauses-and-client-selected-readers--2026-11-30).

In projects that use saved work items, copy the `instructions` from
`connect --experimental-task-context --print-config` into the project's
`AGENTS.md`. The same resume guidance is also sent when the task-enabled MCP
server initializes. Claude Code shows that text up to 4,096 characters, so for
`--host claude-code` the printed `instructions` hold only the search preference
and the one bullet it cuts. For an already-open chat with the old project instructions,
reload the project guidance before resuming work. The reminder contains no task
contents. The chat reads the selected work item from its configured store.

To capture originals and review feature decisions, generate the project configuration with
`connect --host chatgpt-desktop --experimental-task-context` as in the
[desktop quickstart](../README.md#chatgpt-desktop-on-your-mac). For local Gemma
decision suggestions, the MCP owner's launch command must include the decision
profile. With an indexed root, a semantic-capable binary, the pinned local worker and
a valid profile, the server can be launched directly.

```sh
foundry --store "$STORE" mcp --root "$ROOT" --experimental-task-context \
  --decision-semantic-profile "$PROFILE" --development-isolation
```

Use absolute paths for the executable, store, root and profile in the desktop
project's launch configuration. Both `connect` and `mcp` accept
`--decision-semantic-profile` for decision lookup and `--semantic-profile`
for code lookup. To enable both, pass the same profile to both flags so the
owner shares one worker. Code-linked `gov:` citations and `diff_impact`
work with the project's existing decision-only profile. Restart the project
owner after changing its launch arguments.
In the project chat, call `status` and confirm the expected `workspace_id` and
`decision_semantic: ready`. A synthetic fallback has its own workspace ID.

`task_context` with `find_decisions` can now return original decision passages
on an eligible title-blind miss. The client checks their meaning and current
support. A busy or unavailable worker leaves the ordinary clarification path
available. [Contract](../specs/003-agent-retrieval-context/contracts/shared-source-review.md#optional-semantic-recovery-of-a-saved-decision) · [Desktop receipt](validation.md#native-title-blind-decision-recovery-in-chatgpt--2026-11-26).

### Memory options at launch

`foundry mcp` takes one of two options that limit what its clients can do with
project memory and notebooks. Neither touches stored records, and they cannot be
combined (the launch exits with status 2).

| Option | Reads | Writes | Tool list |
|---|---|---|---|
| `--no-memory` | `memory` and `include_memory` are unavailable | `promote` and `archive_copy` are refused | `memory` is removed |
| `--memory-read-only` | `memory` `get`, `search` and `archive_status`, `context` with `include_memory`, and every reading `task_context` command answer as usual | every memory write and every writing `task_context` command is refused with `unsupported_mode` | unchanged; the `memory` and `task_context` descriptions name no write |

Use `--memory-read-only` for a worker or a second client that should consult saved
decisions without recording any. `status` then reports `memory_access: "read_only"`.
The option applies to every client of that owner, including terminal commands routed
through it with `--shared-owner`. One store has one owner, so one launch cannot give
some clients write access and others read-only access; give a worker its own read-only
owner on a copy of the store. The direct CLI is the operator's own surface and is not
limited by the option, but it needs the store, so it runs while the owner is stopped.
Source indexing, `diff_impact` and source reads are unaffected.
[Receipt](validation.md#memory-and-notebook-writes-refuse-credentials--2026-12-06).

## Ecosystem readiness disposition — 2026-10-01

The reported predecessor availability and call failures were accepted observations,
not remeasured. The decisions below were planned on 2026-10-01; the 001/003 owners
were then implemented and verified locally the same day ([validation](validation.md)).
No predecessor store, service or host-global configuration was migrated or changed.

| Reported concern | Existing owner and decision | Required proof |
| --- | --- | --- |
| Prakarana serves one store; Warp has a store without a live daemon; team-kit and Proxima are unindexed | 001/003: explicitly bootstrap each named repository into its own Foundry store. Existing predecessor stores are not Foundry stores and are neither adopted nor replaced implicitly. Direct stdio needs no always-on daemon | Inspect/apply/connect on admitted fixtures; baseline context survives missing optional resources |
| Collection-root teams cannot reach repository stores | 003: the worker brief supplies its actual canonical repository, absolute store configuration and available transport. A collection cwd or outside-path mention is not admission. Explicit separate-root queries are allowed; 007's joins/registry remain deferred (2026-10-03: 007 reactivated for launch-time references with one budgeted multi-root response; still no registry or cross-root joins) | Start a client from another cwd; immutable binding and foreign-handle refusal; separate-root reconciliation cannot delete another root |
| Wrong arguments and failing history queries | 001 validates types, unknown fields, bounds and error precedence; 003 exposes the same schemas. The October 1 baseline had five tools. The current default catalog has seven. Do not require that predecessor tool or add it to fix adoption statistics | Invalid-argument cases before mutation; real SDK catalog/calls; actual host reports unavailable capability rather than retrying another store |
| A busy status returns an old healthy snapshot | 003 returns `busy` when its engine slot is occupied. Completed status identifies the observed store/snapshot, not current-disk or model health. Read deadlines return `deadline_exceeded`, not a partial successful read or cached health certificate | Concurrent status/index, cancellation and delayed-library cases; no successful read after expiry |
| Oversized lexical terms, rewrite/reclaim failures and neural transport churn | 001 owns bounded byte-preserving source/recovery; redb/Tantivy own physical persistence. 009 owns exact-input cache identity, visible partial coverage, disk-cap refusal and explicit offline purge. Do not port custom WAL/slot/checkpoint machinery or predecessor cache bytes | Long unbroken source text under the admitted file bound still retrieves byte-exactly; 001 restart/repair; 009 recipe/cache/index/worker acceptance before advertising semantics |
| Workers use the wrong store or an unavailable route | 003 per-project configuration and transcript-visible fallback; only the task's independently authorized roots. No user-global entry pinning one repository across every session; borrowed subagents use their parent's configured connection | Real host/version tool ordering and fallback; root/hash/range rejection cannot widen permissions |
| Release or optional-resource blockers | Release only when every active spec is complete ([release](release.md); owner policy 2026-10-04 replaced this row's 2026-10-01 rule of releasing the accepted scope). 009's signed-package checks block the release ([owner, 2026-11-06](validation.md#owner-decisions--2026-11-06), "Row 4 blocks release"). 010's real-model acceptance is deferred, so the release does not wait on it and 010's code stays experimental and unadvertised ([owner, 2026-11-06](validation.md#owner-decisions--2026-11-06), "Defer 010 real-model acceptance"). 010 T001 and T002 are accepted at their written, experimental and unadvertised scope, so 010 no longer blocks the release ([owner, 2026-11-19](validation.md#owner-decisions--2026-11-19), "Accept at written scope"). 013 is frozen off (2026-10-07), so its unfinished learning checks are not release conditions. Gateway account/model/spend inputs block forwarding and the gateway's separate release, not MCP | Matching real consumer, installed package or provider evidence for each advertised feature; no scratch-probe promotion |

The owner selected optional shared-owner MCP and the complete 001/003 T001–T003
implementation tranche on 2026-10-01. Default stdio remains; explicit per-root
Streamable HTTP MCP serves independent OMP/Codex clients through one authority.
The [owning 003 amendment](../specs/003-agent-retrieval-context/spec.md#optional-shared-owner--approved-amendment-2026-10-01)
defines loopback authentication, bounds and lifecycle. OMP 18.4.9 and Codex 0.159.2
were verified attached to one shared owner at once, with interleaved Foundry calls
([real-host record](review/real-host-t003-2026-10-01.json)). Adopting it for real
repositories (bootstrap, a started owner, project-scoped host config) is an operator
step per repository; nothing was cut over automatically.

Operation-scoped rotating owners are not the recommended alternative: repeated
library opens include locking/recovery work and conflict with 009's persistent
owner/worker lifecycle. Duplicating authoritative stores per host is also rejected.
The selected scope adds no graph/semantic/learning/gateway implementation in this
tranche; those goals remain active with their owning execution and package gates.


## Isolation is an enforced profile

A subprocess, clean environment, chroot, timeout or Rust implementation alone is not
a jail. An accepted profile lists actual filesystem/network/process/credential rights,
resource controls, IPC and platform/version, then demonstrates them with negative tests.
No supported profile means `isolation_unavailable` for that optional worker; never
silently substitute unrestricted execution. A development process launched manually
cannot be advertised as an isolated production worker.

| Worker | Granted inputs | Writes / denied access |
| --- | --- | --- |
| Policy inference | Pinned ModernBERT/tokenizer/head assets read-only, bounded admitted state/question/options via private IPC | Bounded reply; no repository traversal, home, live store, credentials, network or child execution |
| Policy training | Frozen permitted input/label/group files and exact base assets read-only | New private output/scratch; no ambient source access, live store, home or network |
| Embedding | Pinned model/tokenizer/loader assets and explicit input batch | Private scratch and bounded vectors; no ambient root discovery, store writes or downloads |
| Experimental local generation | Hash-pinned worker/GGUF, read-only model descriptor and bounded selected source text through private pipes | Returns a structured brief. Linux seccomp denies path opens, network access, process creation and exec. The macOS development App Sandbox ran the native generation smoke check. [Controls and evidence](#experimental-owned-generation-controls) |
| Explicit compiler production | Immutable admitted source/config snapshot and pinned toolchain/dependencies | Private build/artifact scratch; no live workspace mutation or network; build scripts/proc macros execute only within this separately authorized profile |

The policy rows describe the clarified ModernBERT plus decision-head target, not a
verified packaged profile. Exact tokenized joint inputs, checkpoint sizes, native ML
dependencies and numerical resource limits remain 013 D001 work. The superseded
vector-only protocol and CPU limits cannot be reused as acceptance for this model.
013 D001 must specify and verify those grants/bounds before advertising the capability.
GPU access requires its own actual profile; libkrun does not establish GPU training
compatibility. The source and gateway owners still grant no credentials or live-store
access to model workers.

The optional gateway has a different, narrow trusted boundary: explicitly granted
provider credentials and HTTPS to its single configured origin, private run files,
and no repository/store or model-worker access. Its request bodies are transient
private data, not new sources or training examples. Do not mount a home directory to
find credentials. A deployed gateway cannot be advertised as a no-network model jail.

Pass only approved environment values; remove inherited credentials/proxies/agent
sockets; close unrelated descriptors. Input grants refer to verified objects, not
mutable symlink paths. Mounts/copies are read-only where specified. Supervisor validates
all returned sizes, identities and paths; malformed worker output cannot publish facts,
weights or arbitrary files. Do not mount the entire home, host root or live store.
Output/scratch directories are excluded from ingestion and public artifacts.

First native profile to verify on Linux: unprivileged filesystem restrictions using
Landlock, no-new-privileges, reviewed syscall/process restrictions and actual network
denial, with delegated cgroup v2 controls when hard per-job limits are required.
Use maintained interfaces; do not invent a security policy language. TCP-only rules
cannot prove all network access denied. See [Landlock](https://www.kernel.org/doc/html/v6.12/userspace-api/landlock.html)
and [seccomp's scope](https://docs.kernel.org/userspace-api/seccomp_filter.html).
Features missing on the executing kernel refuse the affected profile; best-effort
omission is not an equivalent sandbox. [cgroup v2](https://docs.kernel.org/admin-guide/cgroup-v2.html)
documents subtree resource controls and process-tree termination.

macOS arm64 is a primary deployment target, not presumed Linux-compatible. Verify a
signed App Sandbox worker with its own restrictive grant set and packaged Rust binary;
an unsandboxed CLI parent does not supply a sandbox by inheritance. Input/outputs use
explicit descriptors/private container files. Signing/launch/access must be tested on
the actual distributed package. [Apple's sandbox guidance](https://developer.apple.com/documentation/security/protecting-user-data-with-app-sandbox)
and [helper entitlements](https://developer.apple.com/library/archive/documentation/Miscellaneous/Reference/EntitlementKeyReference/Chapters/EnablingAppSandbox.html)
describe the relevant boundaries; they do not validate this proposed launcher.
Do not ship deprecated ad-hoc profiles or assume a raw CLI child has these protections.

The [2026-09-29 native probe](review/feasibility.md) found App Sandbox alone allowed
child creation. A macOS launcher setting soft/hard `RLIMIT_NPROC=0` before exec denied
tested spawn/fork and limit restoration while permitting threads. The selected MLX
and Rust ModernBERT/head probes still ran under that limit. This is the native profile
candidate to finish before introducing libkrun, not proof of the complete package.
Ad-hoc signatures, development Homebrew read grants and a loopback-listener denial
do not satisfy distribution, all network variants, descriptor hygiene or owner-death
cleanup. Missing required enforcement still disables the affected feature.

**009 embedding worker, implemented 2026-10-05 (009 T001; development profile only).**
Normal semantic admission returns `isolation_unavailable` until signing/notarization
and package acceptance close. `foundry semantic prepare --development-isolation` runs
the development profile, which works as follows:
- **Profile and bundle.** The semantic profile (≤64 KiB, versioned; v2 since 009 T004)
  names the model directory, worker bundle and executable hash, the expected
  document-function descriptor (the GGUF and tokenizer SHA-256s, the llama.cpp commit,
  pooling, dimension and document template), the query template, the card limit and
  `worker.scratch_root`. `scripts/embed-worker-bundle.sh --profile FILE` builds an
  ad-hoc-signed App Sandbox bundle. Every grant comes from that profile: one read-only
  grant for the model directory (plus any `--extra-read` directory its files resolve
  into), and one read-write grant for exactly the scratch root. A descriptor v1 (MLX)
  profile is refused at load with `profile_unsupported`.
- **Refusals before launch.** Validation, the script and the launcher all refuse a
  scratch root that equals, contains or lies inside any read-only grant, aliases
  included. Scratch and per-run directories are created 0700. The load timeout is
  capped at 3600 s.
- **Launch.** Before exec the supervisor sets soft and hard `RLIMIT_NPROC=0`, an
  `env -i`-style offline environment, and closes descriptors beyond stdio and the
  liveness pipe.
- **Worker.** `foundry-embed` statically links llama.cpp (Metal, embedded shader
  library) built from the pinned commit; it links only system libraries and
  frameworks and runs no Python. It verifies the artifact inventory and adapter claims
  before loading the GGUF, then embeds each call's cards (or one query) as sequences
  of one llama.cpp evaluation, cut to the descriptor's dimension and renormalized.
- **Explicit geometry (experimental T009).** Descriptor v2 optionally carries
  `geometry: {v:1,input_tokens,batch_tokens,sequences}` with adapter revision 2.
  Omission preserves adapter revision 1 and the old 2,048-token limits/digest.
  The worker checks explicit per-input capacity against GGUF training context and
  verifies actual context, per-sequence, batch, microbatch and sequence capacities
  before Ready. IPC byte caps remain unchanged. Existing model profiles are not
  enlarged automatically; see [body/parent profile settings](experimental-context.md#model-aware-bodyparent-chunking).
  The physical Mac produced a vector for an 8,192-token input. Numerical parity
  against Linux CPU on physical Metal remains open. [Native receipt](validation.md#native-macos-acceptance--2026-11-10).
- **Resources.** Process count is `hard`. Memory is `supervised`: the supervisor
  polls the physical footprint every 250 ms against the profile's ceiling (3 GiB by
  default), and a breach stops the worker with `resource_limit`.
- **Owner death.** A native watcher on the liveness pipe and a kqueue `NOTE_EXIT`
  calls `_exit`.

  Measured on the development bundle under cold and warm load and under CPU and GPU
  pressure: `_exit` within about 1 ms of an owner SIGKILL, and the process gone within
  103 ms. One earlier unacknowledged run exceeded 2 s, cause unknown (see validation).

  A SIGSTOPped worker cannot exit itself, because the watcher is one of its own
  threads; it cannot end a worker that stays stopped after its owner dies. Owner
  decision, 2026-11-19, "Named limitation": no OS-level guardian is built, and package
  acceptance does not need one; the earlier wording here, under which it did, is
  superseded. It re-enters when a stranded stopped worker is observed
  ([record](validation.md#owner-decisions--2026-11-19)).

  A killed owner cannot remove its scratch run directory. The next 009 or 013
  launch under the same scratch root removes each run directory whose owner pid is
  no process: only a real directory owned by this user and named exactly
  `w-<pid>-<nanos>`, through the root's descriptor and without following links.
  Each one is first claimed into a quarantine name, `.reclaim-<pid>-<nanos>`, and
  removed only if it is the directory that was validated; anything else that took
  its name gets the name back. Reclamation runs under the launch's control (its
  deadline and cancellation), checked before every filesystem step, and the worker
  starts only if the control still allows it. A claimed tree whose removal stopped,
  or a directory whose name could not be given back, stays under its `.reclaim-`
  name and is reported on stderr. No launch removes it; remove it by hand.
  Everything else under the root stays.

**Progressive preparation in the MCP owner (009 T003).** An owner started with
`mcp --semantic-profile FILE --development-isolation` runs ONE resident worker for
query embeddings and document batches alike, behind one model slot:
- **Control.** `index {semantic: "prepare"}` starts, or resumes, preparation of the
  primary root and returns at once; `index {semantic: "pause"}` admits no new batch.
  With `semantic`, `index` does nothing else; combined with `root` or `scip` it is
  `invalid_argument`. Without a profile, or after a refused start, the answer is
  `semantic_unavailable` with the fallback reason. Starting an owner with explicit continuous maintenance enables its change-driven preparation. Ordinary serving leaves preparation explicit.
- **Cache cap.** Preparation holds at most 2 GiB of vectors per workspace unless the
  operator says otherwise: `semantic prepare --cache-cap BYTES` for a CLI run,
  `mcp --semantic-cache-cap BYTES` for the owner's runs. At the cap a run stops
  `cache_full` and keeps its rows; a run under a larger cap resumes from them.
  `semantic status` reports the cap of the last run.
- **Foreground first.** Each store step (partition up to 8 sources and at most about
  100 ms, select one batch of at most 8 missing inputs, commit, one short publication
  step) takes the engine slot only while no foreground operation is in flight. A
  request arriving during such a step waits for it, bounded by its own deadline; a
  request finding the slot held by another request still gets the usual retryable
  `busy`. The request tells them apart by one mark the holder sets while it holds
  the slot; a slot being taken or released has no mark and is looked at again, so a
  slot a step just released is taken, never refused. No new step starts while a
  request waits, and a request whose deadline or cancellation landed meanwhile
  stops right after it took the slot, before its operation starts. A publication
  builds and stages the generation with the slot free and takes it again only to
  rename the staged files into place. The model call holds no engine slot and no
  transaction.
- **One model call.** The worker runs one call at a time and keeps no queue. A query
  that finds a document batch running may wait for that batch to end, up to its own
  ceiling (min(1500 ms, half the remaining read deadline)), and then gets the model.
  Only one query waits, and no new batch is admitted while it does. Any other query
  meanwhile, a query while another query runs, a query whose ceiling ends first, and
  a query beside a call the worker abandoned at its deadline get baseline results
  with `fallback:provider_busy`. The wait counts against the request, which keeps
  its engine slot meanwhile, so another request gets the usual retryable `busy`.
  While the owner served any request in the last 60 s, each document call carries at
  most 2 inputs; otherwise up to 8. A batch is admitted only while the slot is free
  and no query is being dispatched; a refused admission pauses preparation with
  `provider_busy`, keeping committed work. A query the worker abandoned at its
  deadline holds the slot until its late reply arrives. A `prepare` while an earlier
  call still holds the slot (for example after a client timeout) is refused
  `provider_busy` before anything starts.
- **Stops.** `pause` admits no new batch and lets the in-flight batch finish and
  commit. Owner exit or EOF discards the uncommitted batch, also one waiting for the
  engine slot; the owner releases its store only after the worker is stopped and
  reaped. Each document call has 60 s
  plus the supervisor's 30 s in-flight grace; expiry pauses with `provider_timeout`. A
  failed, malformed or wrong-function reply pauses with its provider code and
  publishes nothing from that batch. Completion is `stopped` with no reason. An explicit `prepare` resumes retained work, and `--semantic-maintain` enables continuous maintenance.
- **Publication.** Committed coverage is republished from the cache after the first
  batch, then whenever the vectors not yet published reach the size of the last
  published generation, and at every stop except exit. Context and search use the
  coverage that has arrived and say `partial` or `ready`.
- **Status.** Ordinary status reports recorded publication and cache counters,
  worker readiness and progress. Use `status` with `semantic_audit:true` for
  an explicit audit. Coverage, source freshness and worker readiness describe
  different facts.
- **Publication and scale.** The current derived generation can reuse an
  immutable base plus a bounded delta. A matching restart can reuse the publication.
  The owner revalidates changed inputs before serving. The native Rust corpus has a
  completed replay and changed-input check. [Lifecycle](experimental-context.md#continuous-semantic-maintenance) · [Measured scope](validation.md#semantic-scale-replay-and-changed-input-acceptance--2026-11-10).

**013 learning worker, implemented 2026-10-05 (013 T002; development profile only).**
Normal training admission returns `isolation_unavailable`. `foundry learning train
--development-isolation` runs the owner-authorized development profile (spec 013,
"Development isolation, 2026-10-05"). It is never advertised as production isolation.
- **Build.** LibTorch stays out of default-feature builds and tests. The separate
  optional-worker CI workflow enables it explicitly. The
  experimental worker needs the `learning-worker` feature and the LibTorch 2.13.0
  CPU tree, paired with `tch`/`torch-sys` 0.26.0. The previous 0.24.0/2.11.0 acceptance
  does not validate this migration; see the [compatibility review](review/tch-026.md).

  ```sh
  export LIBTORCH=$HOME/VSC_DEV/vendor/libtorch-2.13.0/libtorch
  cargo build --release --locked --features learning-worker --bin foundry-learn
  # Rust 1.90 floor; 1.90 passes the linker no SDK, so use the one newer rustc uses:
  SDKROOT=$(xcrun --sdk macosx --show-sdk-path) \
  PATH=$HOME/.rustup/toolchains/1.90.0-aarch64-apple-darwin/bin:$PATH \
    cargo check --locked --features learning-worker --all-targets
  ```

  `build.rs` records `$LIBTORCH/lib` as the rpath of every target it links (the
  worker, the tests and the parity suite). Nothing depends on `DYLD_LIBRARY_PATH`,
  which SIP strips.
  The inspected official LibTorch 2.13.0 macOS arm64 archive loads OpenMP through
  `@rpath/libomp.dylib` and carries an `@loader_path` rpath. The former 2.11.0
  workaround (a symbol-free stub preloading OpenMP for an absolute dependency)
  is removed. Archive inspection is not a native dyld/bundle test. Its torch dylibs
  declare macOS 14.0 as their minimum; use a compatible arm64 host. The vendor tree
  is never modified. Do not bypass LibTorch's version check to use the old runtime.
- **Profile and bundle.** The learning profile (≤64 KiB, versioned, strict) reuses
  009's worker section: bundle, executable SHA-256 and `worker.scratch_root`. It adds
  `checkpoint_dir`, `libtorch_dir` (LibTorch's `lib`), `load_timeout_seconds` and the
  `ceilings` it admits. `scripts/learn-worker-bundle.sh --binary target/release/foundry-learn
  --out FoundryLearn.app --profile FILE` builds an ad-hoc-signed App Sandbox bundle:
  - read-only grants for exactly `checkpoint_dir` and `libtorch_dir`;
  - one read-write grant for `worker.scratch_root`;
  - no network.

  The script checks the binary's rpath names `libtorch_dir` and adds it if needed
  before signing. It refuses a scratch root that overlaps either read-only grant. The
  policy's `isolation_profile` names the profile file.
- **Launch.** The 009 child setup runs before exec:
  - its own process group;
  - soft = hard `RLIMIT_CPU` = `wall_seconds × cpu_threads` and `RLIMIT_FSIZE` =
    `output_bytes`;
  - `RLIMIT_NPROC=0`;
  - inherited descriptors closed except the liveness pipe;
  - an `env -i`-style environment (`PATH`, `HOME` and `TMPDIR` in the scratch run
    directory, `OMP_NUM_THREADS`).

  The worker reads only its grants and writes only its run directory. The core reads
  `head.safetensors` from there by descriptor, validates it and publishes.
- **Enforcement matrix**, checked before launch. A policy that requests a stronger level
  than this is refused with `enforcement_unavailable`, never run at a weaker one.
  Requested ceilings above the profile's `ceilings` are refused the same way.

  | Resource | Provided | Mechanism and named stop |
  | --- | --- | --- |
  | process count | hard | `RLIMIT_NPROC=0` before exec: spawn and fork fail with `EAGAIN` |
  | output | hard | `RLIMIT_FSIZE` = `output_bytes` per file (`SIGXFSZ`/`EFBIG` → `output_limit`), plus the supervised total of the scratch run directory (`output_limit`) and the candidate's total before writing |
  | CPU | hard | `RLIMIT_CPU` = `wall_seconds × cpu_threads` (`SIGXCPU` → `cpu_limit`); LibTorch intra-op threads = `cpu_threads`, inter-op 1; the wall clock (`worker_timeout`) |
  | memory | supervised | physical footprint polled every 250 ms against `memory_bytes` (`memory_limit`). It fails closed: a live worker whose footprint cannot be read is stopped (`memory_unmeasurable`) |

- **Shutdown and correlation.** Every stop is owner EOF, then TERM, 5 s, KILL. The
  child is reaped before anything is reported. Every request carries a monotonic ID
  and the loaded identity. A reply with another ID or identity, a duplicate or an
  unsolicited frame stops the worker; its output is never used. Every receive is bounded
  by the wall clock, the load timeout and cancellation, and a reply that crosses one of
  them is refused, not consumed. A successful run ends with a checked completion before
  anything is published: one last fail-closed measurement, owner EOF, the worker's own
  clean exit, reaping, and a final check that nothing followed the last reply and that
  no breach or resource limit was recorded. The candidate total, manifest included, is
  held to `output_bytes` before any member is written. Owner death ends the worker
  through 009's watcher.

For every platform declare `resource_enforcement` as `hard` or `supervised`, by resource.
OS-enforced memory/process bounds differ from supervisor RSS polling, which can overshoot.
A job requiring hard limits refuses a merely supervised profile. 013's
[contract v4](../specs/013-owned-learning/contracts/learning-loop.md) selects CPU float32
for ModernBERT/head adaptation; the earlier vector-only head is superseded. No GPU
memory quota is claimed from a host process-memory limit. 009/013 must declare their
combined resident memory and supported overlap, not only per-request allocation limits.
The first combined-inference acceptance ceiling is 8 GiB aggregate supervised resident
memory for the two model workers, separately reporting core and GPU/backend allocations;
it is a proposed ceiling, not a passing result or an OS/GPU quota. Training is offline
with online model workers stopped. Refuse jobs requiring a hard bound until the actual
package demonstrates it. No eviction/reload scheduler is implied by these limits.

## When libkrun belongs

Use a pinned stable libkrun-based CPU microVM only when a native profile cannot meet
the selected job's required isolation/resource boundary, or an actual producer needs
a Linux execution environment. This is a conditional deployment choice, not a default
dependency for retrieval or a second worker scheduler. Choose and support one accepted
profile per advertised target first; do not implement a matrix for its own sake.

The [libkrun security model](https://github.com/libkrun/libkrun#security-model) treats
guest and VMM access together. Its shared-filesystem and socket proxy mechanisms need
host-side restrictions. Absence of a guest network interface can enable TSI rather
than disable networking; prove no egress instead of inferring it from the VM config.
Pin a stable release and guest/kernel/launcher hashes; do not track an unstable API.

A Foundry VM profile uses a read-only versioned image plus bounded job input/output
disks, no broad host directory shares or host socket proxy, and an isolated VMM with
explicit CPU/RAM/disk bounds. A changed image/kernel/VMM updates that profile's identity
and reruns its affected checks, not source-index/learning quality experiments.
The release owns guest patching, license inventory, image verification and cleanup.

Virtualized GPU support does not establish Metal compatibility. The selected embedding
runtime (a GGUF on a pinned, statically linked llama.cpp with Metal, 009 T004) is
native; never assume it runs in a Linux guest.
009 D001 must demonstrate its chosen native/VM access and execution profile separately.
An unavailable embedding profile leaves lexical retrieval working; availability of
the separate ModernBERT policy follows its own inputs/configuration/profile. Neither
failure causes a silent switch to another model or unrestricted helper.

## Lifecycle and installation

Default package: core `foundry`, locked Rust dependencies and notices. Optional learning
package adds the version-matched owned worker and accepted platform isolation assets;
ML dependencies are feature-gated. Model weights, private datasets and credentials
are separately acquired explicit inputs, never bundled by accident. Conditional VM
images have their own immutable digest/notice inventory. No auto-install at first query.
The optional gateway is another feature-gated command in the Rust crate, not a default
background service. It binds loopback under a private per-run token, keeps an upstream
key only in its process and uses narrowly allowed HTTPS egress. It does not share the
no-network/no-credential model-worker grant set. No jail helper ever receives its key.
Limit gateway inputs and egress even when optional ML workers are disabled.

Implemented 2026-10-06, unsigned; signing is the last release step and the worker
bundles are ad-hoc-signed development bundles. `tests/install.rs` runs the lifecycle
below with the debug binaries and the fake workers; the release-build install with the
real bundles is measured separately.

- **Package.** `scripts/package.sh --out DIR [--with-semantic --semantic-profile FILE]
  [--with-learning]` builds `context-foundry-<version>-macos-arm64.tar.gz` from a release
  build (or `--bin-dir DIR`). It holds `bin/foundry`, `README.md`, `LICENSE`,
  `scripts/install.sh` and `THIRD-PARTY/`: each normal dependency's license and notice
  files, an `INDEX.json`, and a supplied notice with canonical text for a crate that
  ships none. `--with-semantic` adds `libexec/foundry-embed`,
  `scripts/embed-worker-bundle.sh` and `THIRD-PARTY/llama.cpp-<commit>/LICENSE` (MIT;
  at the pinned commit it also covers the vendored ggml). The worker writes that text
  and prints its commit (`foundry-embed --notices DIR`; build.rs embeds both from the
  tree it builds), and packaging refuses a profile that pins another commit; so only
  building the worker needs `LLAMA_CPP_DIR`, a llama.cpp git repository holding the
  pinned commit. build.rs reads that commit's library tree from the object store (no
  working tree, index or earlier build is used) and builds it with CMake into its
  `OUT_DIR` with fixed flags: static archives, Metal with the embedded shader library,
  Accelerate BLAS, no OpenMP, CPU kernels for the architecture's baseline, not the
  build host. `--with-learning` adds
  `libexec/foundry-learn` and `scripts/learn-worker-bundle.sh`. `PACKAGE.json` records
  the version, git commit, target, every file's SHA-256, the versions the core reports
  and the dependency identities: the `Cargo.lock` digest, the number of THIRD-PARTY
  packages, the llama.cpp commit and the semantic profile's name, tch, torch-sys and
  LibTorch 2.13.0 with the build's LibTorch directory and verified `build-version`.
  A missing or mismatched build version refuses learning packaging. Weights, datasets, profiles and
  credentials are never packaged.
  If the selected Xcode linker rejects the inherited SDK with
  `unknown architecture` for `arm64e.x1`, select Xcode’s own SDK and
  set the output directory for this build.

  ```sh
  out_dir=runs/core-package-local
  SDKROOT="$(env -u SDKROOT xcrun --sdk macosx --show-sdk-path)" \
    sh scripts/package.sh --out "$out_dir"
  ```

  The [core clean-install check](validation.md#core-package-clean-install-and-desktop-mcp-readback--2026-11-28)
  used the packaged installer, a new prefix and a separate store to verify
  the installed binary from a fresh desktop project chat.
- **Layout.** Under a prefix P: `P/bin/foundry` → `../lib/context-foundry/current/bin/foundry`,
  `current` → `<version>`, one `P/lib/context-foundry/<version>/` per installed version,
  and `installed.json` recording every owned file with its SHA-256, the directories the
  installer created, the current and previous version and the disabled components;
  `pending.json` exists only while a command runs or after it was interrupted.
- **Install.** `scripts/install.sh install --package TGZ --prefix P` unpacks the
  package into a private temporary directory and verifies every file against
  `PACKAGE.json`: nothing missing, nothing unlisted, regular files only. This checks
  integrity; authenticity comes with signing. `--semantic-profile FILE
  [--semantic-extra-read DIR]...` and `--learning-profile FILE` build the ad-hoc-signed
  bundles there too, from the packaged workers with the packaged bundle scripts. They
  write installed profile copies with `worker.bundle` and `worker.executable_sha256`
  filled in; these are reached at `P/lib/context-foundry/current/profiles/`. The
  supplied profile is only read. Only then is the version placed and linked.
- **Upgrade.** `upgrade --package TGZ --prefix P [--store DIR]...` installs the new
  version beside the old one and rebuilds the bundles the old version had. It then
  switches `current` atomically. It reports whether the store schema changed and
  whether each named store needs `foundry upgrade-store`; it never runs it. An
  installed descriptor v1 (MLX) semantic profile is not carried forward: the core
  upgrade goes ahead, semantic is disabled by name and a v2 (llama.cpp) profile is
  asked for (`--semantic-profile FILE` on an upgrade enables it again). The old
  version keeps its bundle and v1 profile, so rollback is that binary with its own
  profile.
- **Rollback.** `rollback --prefix P` switches to the previous version after checking
  its files; repeating it switches back. A store already upgraded to a newer schema is
  refused by the older binary itself (`unsupported_schema`).
  To check a saved decision across a switch, record its revision and exact
  original first. Stop the owner for that prefix, switch versions and start
  the owner through the prefix’s active link with the same store and endpoint.
  Reopen the decision from the chat. Compare its attribution and original
  digest at both versions. [Desktop upgrade and rollback receipt](validation.md#core-package-upgrade-and-rollback-preserve-a-decision--2026-11-28).
- **Disable.** `disable-semantic` and `disable-learning` remove only that component's
  owned files, from every installed version. Later upgrades keep it disabled until a
  profile option enables it again.
- **Uninstall.** `uninstall --prefix P [--host-config FILE]...` first runs `foundry
  connect --remove-config FILE` for each named host file. That removes exactly the
  block `--apply-config` wrote and restores the file's prior bytes: a line break apply
  had to insert is recorded in the begin marker (`separator=added`) and removed too.
  A block written before that field existed keeps the line break before it. Only
  whole marker lines count: one begin line, exactly the marker or the marker with
  that field, and one end line, exactly the end marker. Marker text anywhere else
  (inside a value, with other text on its line, duplicated) is refused without
  writing, by apply too. Uninstall then removes the owned files whose hashes still
  match; a modified one is kept and reported. It prunes only the directories the
  installer created, deepest first, with `rmdir`, so a non-empty one stays. Stores,
  caches, memories, datasets, checkpoints, scratch roots and supplied profiles are
  never touched, even inside P.
  To resume after reinstalling the archive, launch the installed executable
  with the original `--store` and project root. A fresh chat can check the
  workspace ID with `status`, then recover a saved decision with `render`
  and `peek`. [Verified with a separate store](validation.md#a-saved-decision-survives-core-uninstall-and-reinstall--2026-11-28).
- **Refusals before any change.**
  - A path argument that is empty, ends in `/` or holds any byte outside printable
    ASCII (0x20–0x7E), a newline or a UTF-8 letter included, is exit 64. Such a path
    is never reinterpreted, and `lsof` (which escapes other bytes) prints the prefix
    verbatim for the running-owner check. A repeatable option's values stay separate
    arguments.
  - A symbolic link where the layout has a directory (P/bin, P/lib, the lock, the
    versions' directories, every directory on an owned file's path), or an owned link
    that is not exactly the installer's (`current`, `bin/foundry`), is exit 65. A
    launcher the installer did not make is never replaced. A `current` link to a
    version that neither `installed.json` nor `pending.json` records is refused,
    never adopted. The directory checks run again right before each file is hashed
    and deleted. A link swapped in after the last check (TOCTOU) is not caught.
  - One lifecycle command runs at a time under `P/lib/context-foundry/.lock` (holder
    pid and start time). A live holder is exit 75; a dead holder's lock is reclaimed.
    A lock that is not a real directory is refused before it is read or removed.
- **Running owners.** Upgrade, rollback, disable and uninstall refuse (exit 75) while
  any process of the user runs an executable under P. Processes are found by
  executable path (`lsof` text mappings), never by name. Upgrade checks again right
  before its cutover. An installed owner does not take the lifecycle lock, so one that
  starts after that last check is not seen.
- **Interruption.** Before its first change, every mutating command writes
  `P/lib/context-foundry/pending.json` atomically, under the lock. It holds the
  operation, the versions switched from and to, and the target's inventory: path →
  SHA-256 from `PACKAGE.json` and from the bundle and profile outputs. It also lists
  every directory and temporary the command creates, the intended disabled set and
  the SHA-256 of the `installed.json` it will commit. A switch then places the
  target, switches `current`, makes the launcher, commits `installed.json` and
  deletes `pending.json` last. The next command recovers from that record, under the
  lock. It refuses (exit 75, the record kept) while an installed executable runs. It
  also refuses (exit 65, nothing touched) unless `current` is absent where the
  operation allows it or names exactly a recorded endpoint.
  - If `installed.json` already has the recorded final hash, the record is
    finalized: the links must agree, a missing launcher is made, and a target file
    edited since is reported as kept, never undone.
  - Otherwise, if `current` already selects the target and every inventory file has
    its recorded hash, the switch is completed, including a missing launcher.
  - Otherwise the switch is rolled back: the links return to the old version, and
    only listed files whose content still matches, listed temporaries, and listed
    directories now empty are removed. An edited file is kept and reported.
  - An interrupted disable or uninstall is completed. Uninstall records in
    `pending.json` when its host blocks are all removed, before it deletes binaries.
    Host cleanup is skipped only when that record says so. Without an executable
    installed foundry it is refused (exit 66, naming the host file) and nothing
    changes.
  Ownership is never inferred by hashing a live directory or matching a name.

`capabilities`/bootstrap reports installed core/worker/protocol/schema versions, accepted
isolation profiles and unknown/unavailable prerequisites without loading models. A
profile is usable only after startup checks confirm its enforcement on this host.
Version mismatch disables the optional worker; it cannot corrupt or upgrade the store.
Implemented: every `foundry bootstrap` report carries `versions`: the core version,
store schema, embed, learn and predict protocol versions, and the `foundry-embed` and
`foundry-learn` executables found beside the running binary (its directory or
`../libexec/`), or null.

The foreground CLI/MCP owner supervises inference. Each worker accepts one active call,
no waiting queue; one retrieval request does not overlap its embedding and policy calls.
Loading happens at startup, never behind an unbounded first query. Offline training is
one supervised job. EOF/shutdown stops admission, cancels/finishes the current store
transaction, then terminates/reaps owned workers: TERM, 5-second grace, KILL of the
verified owned process tree/VM. Wait for disappearance before reporting stopped or
releasing a job lock. PID names alone are not ownership; no broad process-name kills.
Orphan containment must survive supervisor death via the accepted OS/service profile.
One case is excepted: an embedding worker stopped by SIGSTOP when its owner dies is a
named limitation (owner, 2026-11-19, "Named limitation"; see the 009 worker above).
Gateway shutdown stops admission, allows an active request up to 5 seconds to finish,
then closes upstream/downstream and marks incomplete usage unknown. It has no child
model process to reap. Only after listener closure remove this run's verified token
file; preserve usage records. Never restore direct upstream routing automatically.

Installer registers no always-on daemon by default. An explicitly selected system
service/timer is later deployment configuration using the same commands, not a new
in-engine scheduler. Under the first single-owner topology, training preparation
requires the agent owner to exit; this limitation is visible in the suggested action.

Upgrade order: stop the selected owner/workers; preserve binary/config/checkpoint and
user data; verify new package; run only explicit supported store upgrade; restart and
read back version/feature identity. A changed binary is not permission to rebuild all
vectors or retrain. Rollback restores compatible prior artifacts; after an irreversible
schema upgrade it requires the pre-upgrade backup or compatible binary, never an old
writer against a new schema. Uninstall removes only owned executables/service/config
entries, preserving stores, caches, memories, datasets and checkpoints by default.
Data purge is a distinct explicit action with the existing ownership checks.

The first release's compatibility and data-preservation statement applies these rules
to the current formats and names where no upgrade support exists. It is a
[draft in the release checklist](release.md#compatibility-and-data-preservation-for-the-first-release)
until it is checked on the signed release candidate.

## Acceptance and release ownership

- 003: inspect→apply baseline→connect→budgeted task→edit/reindex, plus interrupted
  bootstrap, wrong root, busy owner, missing optional resources and config preservation.
  T003 verifies an ordinary task selects Foundry before eligible grep/ripgrep and
  exercises named fallbacks; record instruction-based versus hook-enforced routing.
  T004 separately verifies real forwarded streaming/tool calls, provider counts/usage,
  private gateway credentials, admission refusal, unknown outcomes and clean opt-out.
  T005 adds the OMP hook probe and the bundled-adoption host runs.
- 009: actual selected model under its advertised isolation/resource profile; cold,
  partial, warm, edited and restarted preparation without repeated completed calls.
- 013: real jailed train/save/load/predict, second round, selection/refusal/rollback;
  outside-file read/write, symlink escape, network, inherited credential/FD, child
  survival, oversize IPC, resource exhaustion and owner-death denial cases.
- Selected release: install the actual artifact in a clean supported environment,
  inspect effective grants, exercise the workflow, upgrade/rollback and uninstall.
  Unsupported platforms/features are labeled unavailable. Failed optional isolation
  blocks that feature and therefore the release ([checklist](release.md)). For semantic
  retrieval, the signed package's isolation check is part of row 4 of the
  [measurement handoff](measurement-handoff.md), which must pass before any release
  ([owner, 2026-11-06](validation.md#owner-decisions--2026-11-06), "Row 4 blocks
  release"). No claim of hostile-kernel protection.

These are focused integration checks owned by existing tasks and the
[release checklist](release.md); no new all-roadmap measurement gate. Package/signing/
VM compatibility and the library choices remain unexecuted proof obligations. Explicit
publication authorization and destination are still required to upload any artifact.


## Experimental schema 12

The store uses schema 12 for a disposable publication lookup
and bounded changed-input frontier. It preserves schema 11 source/config-bound
relationship scopes and key postings, schema 10 generated-knowledge completion caching
and lineage, schema 9 independent semantic/knowledge obligations, schema 8 briefs
and schema 7 task state. Existing schemas 1–11 require explicit
`foundry --store STORE upgrade-store --to 12`; initialization and ordinary open do not
upgrade. Preserve a closed-store backup before upgrading an existing store. Older
binaries refuse schema 12; rollback requires the backup or a compatible binary.
Upgrade preserves source, graph, memory, task, semantic and learning tables. No
source scanning, provider call or automatic generation is part of the upgrade.
See the [experimental workflow](experimental-context.md#source-bound-derived-briefs)
for import and retrieval; `repair-index` rebuilds brief search documents from the
same authoritative store.

CLI and MCP status expose `store_id`, a UUID assigned when a store is created
and preserved by backup and restore. Independent stores have different IDs,
even when bound to the same workspace at the same directory. The separate
`store_location_id` identifies that directory. An existing schema-12 store
without a lineage reports null. An explicit offline `upgrade-store --to 12`
assigns it once. For older backups that predate the ID, establish lineage on
the original before making a new backup.

Continuous semantic maintenance is separately explicit: start MCP with
`--semantic-profile FILE --semantic-maintain` and existing isolation/cache settings,
or call `index {"semantic":"maintain"}` on an owner already serving a profile.
Add `--watch` to accept filesystem edits automatically. The mode is not inferred
from prior state on restart; watching alone loads no model. Pause through
`index {"semantic":"pause"}`. Provider/resource failures retain pending work and
require explicit resume. Ordinary status reads a publication observation; use
`semantic status --audit` or MCP `status {"semantic_audit":true}` for integrity/census.

Semantic generation format v6 remains derived data under schema 12: existing vector-cache
rows and partitions remain reusable. The format was v5 until
[2026-10-22](validation.md#interned-label-map-generation-v6--2026-10-22), when v6 began
storing each distinct source path and hash once in the label map; the current number
is `GENERATION_VERSION` in [`src/neural/index.rs`](../src/neural/index.rs).
Older generation formats are refused by name;
explicit preparation or `repair-index` republishes them from cache. Small edits publish
one bounded ANN delta and a separate bounded location overlay. Location compaction
retains unchanged ANN files. Immutable membership is stored outside the small manifest.
The manifest switches after referenced files are durable. MCP retries transient publication
failures three times with visible bounded backoff, then pauses with pending work; provider
failures retain the explicit-resume behavior above. No automatic download is added.

An open owner retains a bounded affected-location view and at most two verified,
resident ANN segments. Source/partition/cache commits refresh affected mappings;
unchanged segments skip hashing and restoration during publication/serving refresh.
Metadata receipts also reuse decoded membership and location bases. An additive META
revision advances transactionally with source/partition/cache changes, including in
lexical-only builds. A clean restart verifies the generation and reuses matching
publication coverage without a mapping scan. Changed-input restart resumes a matching
transactional lookup and reads affected partitions/cache keys, including cache-only changes and partial coverage. Overflow,
identity changes, unmatched/interrupted checkpoints and explicit repair rebuild the
lookup. File-verification receipts never survive restart.
Warm queries check owner/profile/manifest identity; refresh rechecks file versions.
Explicit audits always validate independently. Cold verification and compaction remain
corpus-sized. The knowledge feature does not change the generation format; the feature
was introduced by schema 10 and is preserved by the schema-12 upgrade.

Selective knowledge preparation uses an explicitly configured HTTP or owned local provider and source
scope under exclusive CLI ownership or the existing MCP owner. Current inputs skip
body reads and provider calls; exact historical completions can be reused after a revert. Its bounded transactional
cache is separate from the embedding cache and explicit project memory. See
[configuration, accounting and limits](experimental-context.md#selective-knowledge-generation).
No model is downloaded. HTTP starts no local model and owns its own runtime resources;
MCP continuous scheduling and shared client admission are explicit:
`mcp --knowledge-profile FILE --knowledge-maintain [--watch]`. Profiles alone do not
generate. See [maintenance controls and limits](experimental-context.md#continuous-knowledge-maintenance).
No further schema migration is needed. The local option and its boundaries follow.

## Experimental owned generation controls

`generate-worker` builds the separately linked Rust/llama.cpp decoder. It is an explicit
development capability, not part of the installed production package. The core checks
worker/GGUF SHA-256 pins, passes only the model snapshot and private IPC/liveness descriptors,
clears ambient environment, and loads no model for current/cached nodes. The worker has
no live store or repository descriptor. Linux executes an unlinked executable snapshot;
macOS rechecks the signed bundle executable path immediately before launch. The latter
does not provide descriptor-execution atomicity against a same-user concurrent replacement.

| Control | Linux CPU | macOS CPU / Metal development |
| --- | --- | --- |
| Isolation | `linux-seccomp-fd-v1`, x86_64/aarch64 allowlist, `no_new_privs`; no path opens, sockets, external process access, exec or fork after initialization | The development bundle requires the App Sandbox entitlement and checks network denial at startup. Adversarial isolation of the generator remains unverified. |
| CPU | Backend thread counts plus hard inherited CPU affinity, nice 10; hard all-thread worker-lifetime `RLIMIT_CPU` | Backend thread counts and hard lifetime `RLIMIT_CPU`; no hard affinity claim |
| RAM | Hard `RLIMIT_AS`, plus parent RSS observation; includes mapped model and virtual allocations | Parent physical-footprint monitoring with 20 ms checks while active; supervised termination, not a hard allocation quota |
| GPU | Refuses Metal/CUDA; CPU model/context offload disabled | Explicit Metal device/layers; 20 ms process-allocation monitor during load/inference, allocation ceiling and reserve under recommended working-set size; no global VRAM or hard GPU quota |
| Descendants / artifacts | Seccomp denies process creation/exec, grants only in-process threads; zero core/file-size limits | Non-root only, hard zero `RLIMIT_NPROC`/core limits; App Sandbox bundle required |
| Wall time / cancellation | Parent bounds load and call wall time; kill/reap before release | Same parent supervision |
| Owner death | Parent-death signal, parent identity check and private liveness pipe | Existing kqueue/liveness watcher |
| Idle residency | Unload after configured idle interval and at budget wait; reuse verified file-backed snapshots | Same model policy; signed executable path is reverified on launch |

The CPU allowlist is installed before loading the GGUF and applies to later threads.
The pinned loader uses `FILE*`; Linux needs no filesystem exception for model paths and
does not require delegated cgroups or Landlock. Missing native enforcement refuses with
`knowledge_isolation_unavailable`; there is no unrestricted fallback. Snapshots consume
temporary storage/page cache in addition to worker memory. Caps are per worker, not an
aggregate limit including the owner, resident embedding model, other users or host GPU load.
Sampling can observe a breach after allocation and is explicitly weaker than a hard quota.
The optional [shared memory admission policy](experimental-context.md#shared-model-memory-admission)
reserves the combined embedding/generation ceilings and checks observed headroom before
background work. It unloads idle generation under pressure. This is an owner-local admission
bound, not a replacement for native enforcement or a quota on total machine consumption.

`scripts/generate-worker-bundle.sh` creates only the macOS development App Sandbox bundle
and prints its signed executable hash. It does not notarize, install or establish GPU,
filesystem, process or owner-death acceptance. Use the [profile/build instructions](experimental-context.md#owned-local-generation)
and [executed Linux evidence](validation.md#owned-local-generation-and-resource-controls).
On the physical Mac, the ad-hoc generation worker produced cited briefs for initial
and changed source. Restart and revert reused prior results with zero model calls.
Adversarial isolation, real-model owner death under pressure and signed-package
acceptance remain open. [Native receipt](validation.md#native-macos-acceptance--2026-11-10).
