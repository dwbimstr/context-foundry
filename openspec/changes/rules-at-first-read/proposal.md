# Proposal: rules-at-first-read

**Closed 2026-12-31 without product code.** Step 1 [met two of its four stop lines](../../../docs/validation.md#a-hint-at-the-first-read-saves-no-searching--2026-12-31): with one tidy decisions file, the ordinary agent made none of the searches the hint was meant to save. The rest of this page is kept as it was proposed; its requirements were never adopted.

Proposed 2026-12-31 on the owner's "Write it". Nothing is built. It replaces iterations 2 and 3 of the [earlier list](../README.md#iterations-from-2026-12-31) and takes in iteration 4.

**In one line:** show a saved rule and the callers of its code when the agent first reads that code, remove nearly everything else Foundry puts in a coding chat, and first test, without product code, whether the agent then searches less.

## Why

In the [joint test](../../../docs/validation.md#the-joint-test-on-odoo-misses-both-pass-lines--2026-12-26) Foundry was right in 16 of 16 runs against 12 of 16, but cost 1.241 times as much. Trimming can't fix that: with everything Foundry adds made free, the estimate was still 1.01. The agent has to do less work of its own.

The rule and the callers arrive too late for that. The edit hook's text comes with the result of the first edit, when the searching is over.

**What a hint could replace.** The 16 runs without Foundry made 158 model requests and cost $1.771. A script sorted the ones made after the agent first touched the governed code and before it edited or answered:

| What those requests looked for | Requests | Share of cost | Could a rule and its callers replace it? |
|---|---:|---:|---|
| Only decisions or callers, in jobs with a saved rule | 29 | 12.4% | Yes |
| Only decisions or callers, in ordinary jobs | 8 | 3.0% | No. There is no rule, so the hint is silent |
| Tests, other code or the function itself, often in the same request | 31 | 14.0% | No |

So the ceiling is **12.4%**. Two earlier figures given to the owner the same day were wrong. 24% counted all three rows. 7.8% came from a first script that missed some searches of the notes and those made after coming back to a chat; the counting script fixed for step 1 finds them. It sorts by pattern and was checked by eye on the old runs, so read it as approximate.

## What it could save

Shares of the plain agent's cost. Columns marked * are estimates.

| | Joint test | This design, half the searching gone* | This design, all of it gone* |
|---|---:|---:|---:|
| Searching removed | 0 | −6.2% | −12.4% |
| Hint text | 0 | +1.1% | +1.1% |
| Standing text | +5.9% | +1.0% | +1.0% |
| Edit hook text | +3.6% | +1.0% | +1.0% |
| Foundry tool calls and loading their schemas | +12.5% | 0 | 0 |
| The rest | +2.1% | 0 | 0 |
| **Total** | **1.241** | **0.97** | **0.91** |

- The best case is about 9% cheaper on jobs this size, and only where decisions are as hard to find as they were in that test. Expect about the same cost.
- The parts only work together. Today's standing text, after `send-instructions-once`, still costs about 3.7%*. That alone is more than half of what removing half the searching saves.
- The last two rows assume that the agent rarely needs a Foundry tool, because the hint already said it. The test in step 3 has to show that.

## What Changes

**1. A hint at the first read.** A new hook runs after `Read` and `Grep`. When the result shows a definition that a current rule links to, it adds one short note, for example (callers and lines made up):

```text
Saved rule for calculate_partner_distance (Tomas, 2026-10-13): A shop we can't place has no distance: None, never zero…
Called by: delivery_carrier.py:112 _in_store_get_close_locations; main.py:48 shop_nearest. Indexed callers; there may be others.
```

- At most 600 bytes, once per definition in a chat. It comes back after a compaction, or when the rule or its callers change. The running server keeps that list in memory, so there is no new table.
- Silent for every other file, a stale link, a server it can't reach, or input it can't read. It never blocks.
- It uses the rule and caller lookup the edit hook already has (`edit_advice` in `src/task_context/linked_code.rs`).
- `Bash` is left out at first. Three of 24 first touches used it, and its output doesn't reliably name a file.

**2. The edit hook stops repeating.** It stays silent about a rule and callers the chat has already been shown, and otherwise works as today. Tests cover an older binary and a server that is still opening its store, so it is never silently missing.

**3. A coding profile.** `connect --host claude-code --profile coding` prints the hooks and at most 500 tokens of standing text, server text included. Meetings, handoffs, store switching and review briefs stay in the normal profile, whose text doesn't change.

**4. A small decision lookup.** In that profile, `find_decisions(query, path?, symbol?)` is its own tool with a schema under 1 KB, for when nothing has been read yet. Today the lookup is one operation inside `task_context`, whose schema and description are about 21.5 KB, and the instructions name a tool that doesn't exist.

Not in this change: a store format change, blocking an edit, the desktop workbench, retrieval ranking, or a smaller `context` reply.

## What is known, and the main risk

**Delivery works.** On 2026-12-31, with Claude Code 2.1.358, a local stand-in for the model and no spend, text from a hook after `Grep`, `Read` and `Bash` was in the very next request each time.

**The main risk is that the agent searches anyway.** When a Foundry reply said its caller list was complete, the agent made 6 checks against 5 before. When a reply named the changed caller before the first write, the agent didn't open it until after ([receipt](../../../docs/validation.md#callers-on-a-found-rule--2026-12-12)). Both were replies to a Foundry call, not notes beside the code, so they don't settle this. Step 1 does.

**Ordinary files may do the same job.** In the joint test the decisions were spread over dated meeting notes. One tidy decisions file with the code path beside each decision would remove much of that searching without Foundry. A short [notice of changed files](../../../docs/validation.md#a-short-notice-meets-the-stop-line-without-foundry--2026-12-26) also got 3 of 4 right on the two jobs the plain agent had lost. Step 1 compares against both together.

The idea of adding context to search results comes from [`swelsp`](https://github.com/THU-WingTecher/swelsp) (MIT, `7248816a`, `src/swelsp_core/claude_hook.py`, `handle`, and `hooks/symbols.py`, `symbol_context`). It names the enclosing definition for every hit; this names a saved rule and its callers, and only for governed code. In its own selected examples searches fell by 35% to 57%, while cost ranged from 18% lower to 1.9% higher. Fewer searches don't guarantee a lower cost. None of its code is used.

## How it is proved

### Step 1: does the agent search less? No product code

A small script stands in for Foundry and prints the correct hint for each job, so this tests the best the idea can do.

- **Jobs:** four new governed jobs in the same Odoo copy. The eight used jobs are not reused, and the six set aside stay unopened.
- **Runs:** 4 jobs × 2 arms × 2 = 16, on the joint test's model and effort, with usage credits off. By that test's plain runs, this is about $2 of subscription usage and 10 to 15 minutes of agent time.
- **Same information in both arms:** one tidy decisions file, with the code path beside each decision, named in the project's instructions.

| Arm | What it gets besides that file |
|---|---|
| Ordinary | A notice listing files changed since the chat's last turn |
| Hint | The stand-in hint, and one sentence saying that saved rules appear beside the code they cover |

A counting script is fixed and tried on the old transcripts first. It counts requests that look only for decisions or callers, between the first touch of the governed code and the first edit or answer. Code seen earlier in the same chat counts as touched.

**Any one of these stops the whole direction**, and no product code is written:

1. The ordinary arm makes fewer than 8 such requests in its 8 runs. Ordinary files already do the job.
2. The hint arm makes more than half as many as the ordinary arm.
3. The hint arm is right less often.
4. The hint arm's total requests aren't lower. The searching only moved.

Sixteen runs can show only a large effect. Passing allows building; it proves no claim.

### Step 2: build, in this order

The hint and the quieter edit hook, then the coding profile, then the lookup. Each has focused tests, and the whole has these lines, checked without a model:

- A chat that touches no governed code gets zero bytes from the hooks.
- Everything Foundry puts in Claude Code's first request is at most 500 tokens in the coding profile.
- The hook adds at most 100 ms to a read at the 95th percentile, on the Odoo store.
- The normal profile, other hosts and the replies of existing tools keep today's bytes.

### Step 3: the locked test

Fresh jobs, Foundry as built against the same ordinary arm. The owner agrees the jobs and lines before it runs. The draft lines:

1. **Better edits:** Foundry is right more often, with wins in at least three different jobs and no job where it is right less often.
2. **No extra cost:** its total cost is at most 1.0 times the ordinary arm's.
3. **Less work:** it makes fewer model requests in total. No larger number is promised.

"Cheaper" needs more than line 2. The joint test's 1.01 estimate had a range of 0.90 to 1.16, wider than the 9% this could save at best. "Cheaper" may be said only if the whole range is below 1.0.

The jobs should include what a notice of changed files can't show: a caller that didn't change, a decision older than the chat, and a decision made in another chat. Both arms still get every decision. If decisions were only in Foundry, it would win by construction.

## Owner decisions

1. **Approve the direction, and step 1 only?** Recommended. Steps 2 and 3 each need their own yes.
2. **Callers before the first write.** On 2026-12-22 the owner kept [CP3 task 3.1](../decision-to-verified-edit/tasks.md#cp3-transfer) open and chose not to build that. This change would build it.
3. **A launch option for coding agents.** `--tools` was removed on 2026-12-16 at the owner's word: it cost 0.99 times plain tools and needed a launch option. The coding profile is an option again. It differs in cutting standing text and adding hooks, not in listing fewer tools.

Unchanged: the edit hook stays advisory (choice 14), and both dropped claims stay dropped until step 3 shows otherwise.

## Impact

- After step 1 passes: `src/cli.rs`, `src/bootstrap.rs`, `src/mcp/tools.rs`, `src/task_context/linked_code.rs`, `docs/deployment.md`, and tests in `tests/cli.rs` and `tests/mcp.rs`.
- The hint works only where a rule is linked to code, on hosts with a hook after reads. Only Claude Code has been checked.
- Rollback: remove the hook from the settings and install the previous binary.
