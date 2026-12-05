# Proposal

## Why

A host or a factory adapter cannot ask a Foundry owner what it offers. It has to infer that from which tools are missing or from an error after a call: the Drive adapter hard-codes `--no-memory` and a four-tool list for that reason. When a connection fails, `foundry doctor` gives one `connection` word that mixes three questions: is the host registered for this store, is an owner holding the store, and does that owner answer. The host-interface gap audit (2026-12-04) found both clauses of its row unanswered ("expose what it can capture, and detect an unavailable grant"), and found a second, smaller drift: the `task_context` description, the only routing text desktop clients reliably show, never names seven of its 28 operations, and no test notices.

## What Changes

- The MCP `status` result gains one static `capabilities` object: code context on; notebooks on or off; memory on or off, with the reason when off; desktop store switch on or off; the transport (`stdio` or `streamable_http`); and `capture: "explicit_submission_only"` (Foundry saves only what a client submits and collects no transcript). It is computed from the launch options the owner already holds, does no store or model work, and always agrees with `tools/list`. Every existing `status` field is unchanged.
- `foundry --store DIR doctor` gains a `layers` object with three separately reported layers, `registration`, `owner` and `live`. Each has a stable `code`, a `blocking` flag and a one-line `fix`. The existing `connection` field and its four values stay exactly as they are, and so does the exit status.
- `doctor --host HOST --host-config FILE` fills the registration layer by reading the named host file without writing it. It checks only Foundry's own entry: does it exist, is it unchanged since Foundry wrote it, and does it point at this store. Without these options the layer reports `not_checked`. Neither option is accepted through `--shared-owner` or `--worktree-of`.
- A focused test compares the `op` enum of every listed tool that has one (`task_context`, `desktop_store`) with that tool's description. An operation the description does not name fails the test unless it is on a written list of unrouted operations, each with its reason. Today the list holds `advise`, `clarify_proposal`, `forget`, `promote`, `review`, `search` and `withdraw_citation`. The description is not lengthened in this change; routing an operation is the operator's choice in task 2.3, now with 5,005 bytes of room under the raised 20,000-byte cap.
- No removal and no **BREAKING** change: the default tool list, every tool description, the `initialize` instructions and every existing `status` and `doctor` field stay byte-for-byte the same.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `mcp-server`: adds a requirement that `status` states the owner's capabilities in agreement with the tool list, and a requirement that each operation a listed tool offers is named in its description or on the unrouted list.
- `client-setup`: adds requirements that `doctor` reports registration, owner and live connection as separate layers with stable codes, and that it checks a named host file read-only.

## Saved decisions and guards

- `find_decisions` was asked four questions: whether `status` may report a capabilities object and `doctor` may read a host configuration file, whether to change the `status` output or the `doctor` report, whether to read a host configuration file such as Claude Code or Codex settings, and whether to change the `task_context` description or the tool catalog text. No decision matched as a candidate. Two word-stem candidates about the meter-only gateway release ("Release it separately", Foundry project review) do not govern this change.
- One semantic lead concerns a reported field. The project owner said "Let me switch to a verified restored copy and back." (Project owner, project chat, November 30, 2026; feature "Returning to a project after restoring a backup"). This change reports whether the switch is offered and does not change how it works.
- Guards this change keeps: spec 003 says the listener introduces "no source writes, model loads or maintenance from initialize/list/status" ([003](../../../specs/003-agent-retrieval-context/spec.md)). `capabilities` is computed from launch options alone. Spec 003 pins the default tool descriptions and initialization text exactly, and the `task_context` entry must stay under 15,000 bytes (`tests/task_context.rs::experimental_mcp_tool_is_opt_in_and_matches_cli_state`). No description or instruction text changes. The shared route accepts only the options it lists today (client-setup "The shared route refuses options that belong to the server"), so `--host-config` is refused there.

## Baseline

The last gated baseline is docs/validation.md "A saved rule stays attached to moved code — 2026-12-04": `scripts/gates.sh` passed all eight `GATE` lines at `6c4d2d5`, with 1,367 tests passed. The baseline for host registration and the shared owner is "Code and notebook review on one owner — 2026-12-03". All eight host configuration shapes survived a byte-exact install and remove. Native OpenCode connected through the stdio bridge, and native Claude Code stopped at its approval prompt. The `doctor` states are evidenced by that receipt only; no test names them (openspec/specs/client-setup "Doctor names the state of a store with no reachable server": "no test found"). Retrieval, ranking, indexing, the stores and the notebooks do not change, so the G2 gate does not apply.

## Upstream patterns

Each upstream file below was reopened for this proposal. The research records were per-source studies with no second reader.

- **Layered doctor (m0189).** Gitlawb/openclaude at `7f971ac024fc22a2b640df7710d7bd548f16d03e`, `src/services/mcp/doctor.ts`. Findings carry `code`, `blocking`, `severity`, `remediation` and `sourcePath`. `buildStateFindings` emits `state.pending_project_approval` and `state.disabled`. `getLiveCheck` returns `connected`, `needs-auth`, `failed`, `pending`, `disabled` or `skipped` and closes its diagnostic connection. Tests in `src/services/mcp/doctor.test.ts`: "doctorServer reports project servers pending approval", "doctorAllServers skips live checks in config-only mode" and "doctorServer converts failed live checks into blocking findings". Intended differences:
  - Foundry checks one host file the operator names, not every scope's configuration.
  - It reports approval state only when the file itself shows it. It cannot see Claude Code's pending approval, which lives in the host.
  - It keeps the existing exit status instead of exiting 1 on a blocking finding.
  - It opens no extra connection, because the live layer is the authenticated `status` read `doctor` already makes.
- **Routing text names every operation (m0283).** mattpocock/skills at `fe3b143d813e0d9f0b22531e4e4c5f239745d643`. In `CLAUDE.md`, the paragraph on the `ask-matt` router calls a router that misses a skill or routes to a stale one "a router that lies". That rule is prose. `scripts/check-frontmatter.mjs`, run by `.github/workflows/check.yml`, checks only that frontmatter parses, and the script has no test. Intended difference: Foundry enforces the rule in a Rust test against the schema the server serves, with a written unrouted list instead of a prose reminder.
- Considered and not taken here:
  - Cedar's outcome exit statuses (m0113). Changing `doctor`'s exit status needs its own owner decision.
  - A catalog first-line rule (m0124). It would change pinned default descriptions.
  - An instruction-version token (m0197).
  - k-of-n host routing counts (m0048). These need fresh host chats.
  - A tested optional-backend refusal (m0180). It belongs to semantic-retrieval.
- The pattern catalogue at `agent-architecture-patterns/patterns` has no pages yet, so no page is cited.

## Cost

The change is built and checked with no paid model run and no live host model. It needs a focused `cargo test`, `scripts/gates.sh`, and one replay against a disposable shared owner on the Mac, which loads no model.

## Impact

- Code: `src/mcp/tools.rs` (`status`), `src/mcp.rs` and `src/mcp/startup.rs` (the owner records its transport), `src/shared_owner.rs` (`doctor`), `src/cli.rs` (`Doctor` options and the shared-route refusal), and `src/bootstrap.rs` with `src/bootstrap/json_config.rs` (a read-only lookup of the owned entry, reusing the existing ownership checks).
- Tests: `tests/mcp.rs` (capabilities agree with `tools/list` across launch options, and the doctor layers) and `tests/task_context.rs` (routing text against the `op` enum).
- Documents: `docs/deployment.md` (doctor layers and codes), spec 003's host section (the `capabilities` field), and a dated receipt in `docs/validation.md`.
- Consumers: a client that reads `status` as a JSON object gains one key. The Drive adapter reads named keys from `status`, so the extra key is expected to be harmless. That comes from reading its code, not from running it.
