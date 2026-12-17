#!/usr/bin/env python3
"""Several questions per chat: the tasks of tasks.json asked in order inside one
real Claude Code chat per arm, SIZE tasks to a chat. Same model, prompts, tools
and settings as run.py. The host's first request is then paid once per chat
instead of once per task.

usage: session_run.py OUT REPO_COPY FOUNDRY_BIN STORE
BENCH_SESSION_SIZE (default 5), BENCH_CHATS (chat numbers to run, default all),
BENCH_MODEL, BENCH_ARMS and BENCH_FOUNDRY_ARGS as in run.py. OUT/results.json has one row per task and arm in run.py's shape,
so check.py applies its checks to it unchanged. A row's cost and tokens are
those of its own turn; a chat is kept only when all its turns finished. Transcripts stay in OUT/transcripts (outside Git)."""
import json, os, signal, subprocess, sys, uuid, time
HERE = os.path.dirname(os.path.abspath(__file__))
OUT, REPO, BIN, STORE = sys.argv[1:5]
MODEL = os.environ.get("BENCH_MODEL", "sonnet")
ARMS = os.environ.get("BENCH_ARMS", "plain,foundry").split(",")
FOUNDRY_ARGS = json.loads(os.environ.get("BENCH_FOUNDRY_ARGS", "[]"))
SIZE = int(os.environ.get("BENCH_SESSION_SIZE", "5"))
ONLY = {int(n) for n in os.environ.get("BENCH_CHATS", "").split(",") if n}  # chat numbers, from 1; empty runs all
tasks = json.load(open(os.path.join(HERE, "tasks.json")))["tasks"]
chats = [tasks[i:i + SIZE] for i in range(0, len(tasks), SIZE)]
os.makedirs(os.path.join(OUT, "transcripts"), exist_ok=True)
env = {k: os.environ[k] for k in ("HOME", "USER", "LOGNAME", "PATH", "SHELL", "LANG", "TMPDIR") if k in os.environ}
cfg = {"plain": os.path.join(OUT, "mcp-plain.json"), "foundry": os.path.join(OUT, "mcp-foundry.json")}
json.dump({"mcpServers": {}}, open(cfg["plain"], "w"))
json.dump({"mcpServers": {"foundry": {"command": BIN, "args": ["mcp", "--store", STORE, "--root", REPO] + FOUNDRY_ARGS}}}, open(cfg["foundry"], "w"))
SUFFIX = " Answer from this repository's files. Do not edit anything. Finish with a short final answer that states each requested path and name in full."
BASE_TOOLS = "Read,Grep,Glob,Bash"
DENY = "Edit,Write,NotebookEdit,WebFetch,WebSearch,Agent,Task"
KEYS = ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens", "output_tokens")

def timeout(*_):
    raise TimeoutError("a turn took over 30 minutes")

def chat(index, arm):
    """One chat: every task of chats[index] as one turn each, in order."""
    allowed = BASE_TOOLS + (",mcp__foundry" if arm == "foundry" else "")
    p = subprocess.Popen(["claude", "-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose",
                          "--model", MODEL, "--strict-mcp-config", "--mcp-config", cfg[arm], "--allowedTools", allowed,
                          "--disallowedTools", DENY, "--session-id", str(uuid.uuid4())],
                         cwd=REPO, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    log = open(os.path.join(OUT, "transcripts", f"chat{index + 1}.{arm}.jsonl"), "w")
    rows, offered, cost_before = [], None, 0.0
    signal.signal(signal.SIGALRM, timeout)
    try:
        for position, task in enumerate(chats[index]):
            t0 = time.time()
            p.stdin.write(json.dumps({"type": "user", "message": {"role": "user", "content": task["prompt"] + SUFFIX}}) + "\n")
            p.stdin.flush()
            requests, tools, result = {}, [], None
            signal.alarm(1800)
            while result is None:
                line = p.stdout.readline()
                if not line: raise RuntimeError("the chat ended before its result: " + p.stderr.read()[-300:])
                log.write(line); log.flush()
                try: e = json.loads(line)
                except ValueError: continue
                if e.get("type") == "system" and e.get("subtype") == "init": offered = [t for t in e.get("tools", []) if t.startswith("mcp__foundry")]
                if e.get("type") == "assistant":
                    requests.setdefault(e["message"].get("id"), e["message"].get("usage") or {})
                    tools += [b["name"] for b in e["message"].get("content", []) if b.get("type") == "tool_use"]
                if e.get("type") == "result": result = e
            signal.alarm(0)
            # The host reports a turn's own tokens and the chat's cost so far
            # (Claude Code 2.1.340), so a turn's cost is the difference.
            turn = {k: (result.get("usage") or {}).get(k) or 0 for k in KEYS}
            so_far = result.get("total_cost_usd") or 0
            cost = so_far - cost_before if so_far >= cost_before else so_far
            rows.append({"task": task["id"], "arm": arm, "model": MODEL, "answer": result.get("result") or "", "is_error": result.get("is_error"),
                         "requests": len(requests), "turns": result.get("num_turns"), "tools": tools, "foundry_tools_offered": offered,
                         "input": turn["input_tokens"], "cache_write": turn["cache_creation_input_tokens"], "cache_read": turn["cache_read_input_tokens"],
                         "output": turn["output_tokens"], "cost_usd": cost, "seconds": round(time.time() - t0, 1),
                         "chat": index + 1, "position": position + 1, "chat_cost_so_far": so_far,
                         "first_request": next(iter(requests.values()), {}), "exit": 0, "stderr": ""})
            cost_before = so_far
            print(json.dumps({k: rows[-1][k] for k in ("task", "arm", "chat", "position", "requests", "input", "cache_write", "cache_read", "output", "cost_usd", "seconds")}), flush=True)
    finally:
        signal.alarm(0)
        try: p.stdin.close()
        except OSError: pass
        try: p.wait(timeout=60)
        except subprocess.TimeoutExpired: p.kill()
        log.close()
    return rows

path = os.path.join(OUT, "results.json")
saved = json.load(open(path)) if os.path.exists(path) else []
done = {(r["chat"], r["arm"]) for r in saved}
for index in range(len(chats)):
    for arm in (ARMS if index % 2 == 0 else ARMS[::-1]):
        if (index + 1, arm) in done or (ONLY and index + 1 not in ONLY): continue
        saved += chat(index, arm)  # a chat is kept only when all its turns finished
        json.dump(saved, open(path, "w"), indent=1)
