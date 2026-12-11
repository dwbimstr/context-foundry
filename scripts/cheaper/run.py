#!/usr/bin/env python3
"""Paired runs: one real Claude Code chat per task and arm, same model, prompt
and settings. The plain arm has Read, Grep, Glob and Bash; the Foundry arm has
the same tools plus the Foundry MCP server a build exposes by default.

usage: run.py OUT REPO_COPY FOUNDRY_BIN STORE [task ids...]
Transcripts stay in OUT/transcripts (outside Git)."""
import json, os, subprocess, sys, uuid, time
HERE = os.path.dirname(os.path.abspath(__file__))
OUT, REPO, BIN, STORE = sys.argv[1:5]
only = set(sys.argv[5:])
MODEL = os.environ.get("BENCH_MODEL", "sonnet")
ARMS = os.environ.get("BENCH_ARMS", "plain,foundry").split(",")
FOUNDRY_ARGS = json.loads(os.environ.get("BENCH_FOUNDRY_ARGS", "[]"))
tasks = [t for t in json.load(open(os.path.join(HERE, "tasks.json")))["tasks"] if not only or t["id"] in only]
os.makedirs(os.path.join(OUT, "transcripts"), exist_ok=True)
env = {k: os.environ[k] for k in ("HOME", "USER", "LOGNAME", "PATH", "SHELL", "LANG", "TMPDIR") if k in os.environ}
cfg = {"plain": os.path.join(OUT, "mcp-plain.json"), "foundry": os.path.join(OUT, "mcp-foundry.json")}
json.dump({"mcpServers": {}}, open(cfg["plain"], "w"))
json.dump({"mcpServers": {"foundry": {"command": BIN, "args": ["mcp", "--store", STORE, "--root", REPO] + FOUNDRY_ARGS}}}, open(cfg["foundry"], "w"))
SUFFIX = " Answer from this repository's files. Do not edit anything. Finish with a short final answer that states each requested path and name in full."
BASE_TOOLS = "Read,Grep,Glob,Bash"
DENY = "Edit,Write,NotebookEdit,WebFetch,WebSearch,Agent,Task"
def one(task, arm):
    allowed = BASE_TOOLS + (",mcp__foundry" if arm == "foundry" else "")
    t0 = time.time()
    p = subprocess.run(["claude", "-p", task["prompt"] + SUFFIX, "--model", MODEL, "--output-format", "stream-json", "--verbose",
                        "--strict-mcp-config", "--mcp-config", cfg[arm], "--allowedTools", allowed, "--disallowedTools", DENY,
                        "--session-id", str(uuid.uuid4())], cwd=REPO, env=env, capture_output=True, text=True, timeout=1800)
    open(os.path.join(OUT, "transcripts", f"{task['id']}.{arm}.jsonl"), "w").write(p.stdout)
    requests, tools, result, offered = set(), [], {}, None
    for l in p.stdout.splitlines():
        try: e = json.loads(l)
        except ValueError: continue
        if e.get("type") == "system" and e.get("subtype") == "init": offered = [t for t in e.get("tools", []) if t.startswith("mcp__foundry")]
        if e.get("type") == "assistant":
            requests.add(e["message"].get("id"))
            tools += [b["name"] for b in e["message"].get("content", []) if b.get("type") == "tool_use"]
        if e.get("type") == "result": result = e
    u = result.get("usage") or {}
    return {"task": task["id"], "arm": arm, "model": MODEL, "answer": result.get("result") or "", "is_error": result.get("is_error"),
            "requests": len(requests), "turns": result.get("num_turns"), "tools": tools, "foundry_tools_offered": offered,
            "input": u.get("input_tokens"), "cache_write": u.get("cache_creation_input_tokens"), "cache_read": u.get("cache_read_input_tokens"),
            "output": u.get("output_tokens"), "cost_usd": result.get("total_cost_usd"), "seconds": round(time.time() - t0, 1),
            "exit": p.returncode, "stderr": p.stderr[-300:]}
path = os.path.join(OUT, "results.json")
rows = json.load(open(path)) if os.path.exists(path) else []
done = {(r["task"], r["arm"]) for r in rows}
for i, task in enumerate(tasks):
    for arm in (ARMS if i % 2 == 0 else ARMS[::-1]):
        if (task["id"], arm) in done: continue
        r = one(task, arm); rows.append(r)
        json.dump(rows, open(path, "w"), indent=1)
        print(json.dumps({k: r[k] for k in ("task", "arm", "requests", "input", "cache_write", "cache_read", "output", "cost_usd", "seconds")}), flush=True)
