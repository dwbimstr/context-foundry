#!/usr/bin/env python3
"""The certified-answers test's pass lines (tasks.md § C; novelty study,
2026-12-11). They were fixed before the build and are not to be edited to
make a run pass.

usage: certified_check.py probe FOUNDRY_BIN STORE PLANTED_JSON [CARDS_OUT]
       certified_check.py searches BASE_OUT NEW_OUT
Exit 0 only when every check of the chosen part passes.

probe: one `find` call per planted function, with the default budget.
  A  no false certified absence: a planted caller whose target's card says
     `complete:true` is cited on that card (`<path>:<line>` on a caller,
     test, use or mention line).
  B  certification is not empty: each target whose callers all write its
     name, and the target with no caller, has a card that says
     `complete:true` and cites every one of its planted callers.
searches: the Foundry chats of two runs of the same tasks.
  C  repeat searches after a certified reply fall by half: summed over the
     tasks whose NEW chat got a reply with `complete:true`, the Grep, Glob,
     Bash and `find` calls made after the chat's first `find` reply are at
     most half of the same tasks' count in BASE."""
import glob, json, os, re, subprocess, sys

SITE_LINE = re.compile(r"^(caller|test|use|mention) (\S+?):(\d+)\b")

def complete(card):
    scope = [line for line in card.splitlines() if line.startswith("scope:")]
    return bool(scope) and "complete:true" in scope[0]

def cards(binary, store, repo, names):
    p = subprocess.Popen([binary, "mcp", "--store", store, "--root", repo, "--tools", "find"],
                         stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    def rpc(n, method, params):
        p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": n, "method": method, "params": params}) + "\n"); p.stdin.flush()
        while True:
            line = p.stdout.readline()
            if not line: raise SystemExit("the server closed its output")
            reply = json.loads(line)
            if reply.get("id") == n: return reply
    rpc(0, "initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "certified-check", "version": "0"}})
    p.stdin.write(json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n"); p.stdin.flush()
    out = {}
    for n, name in enumerate(names, 1):
        reply = rpc(n, "tools/call", {"name": "find", "arguments": {"query": name}})
        out[name] = "\n".join(b.get("text", "") for b in reply.get("result", {}).get("content", []) if b.get("type") == "text") or json.dumps(reply)
    p.stdin.close(); p.wait(timeout=30)
    return out

def probe(binary, store, planted_path, cards_out=None):
    planted = json.load(open(planted_path))
    got = cards(binary, store, planted["repo"], planted["targets"])
    if cards_out:
        json.dump(got, open(cards_out, "w"), indent=1)
    cited = {t: {(m.group(2), int(m.group(3))) for m in map(SITE_LINE.match, c.splitlines()) if m} for t, c in got.items()}
    false_absent = 0
    print("site target           how        cited card_complete verdict")
    for s in planted["sites"]:
        is_cited = (s["path"], s["line"]) in cited[s["target"]]
        done = complete(got[s["target"]])
        bad = done and not is_cited
        false_absent += bad
        verdict = "FALSE CERTIFIED ABSENCE" if bad else ("cited" if is_cited else "not cited, not certified")
        print(f"{s['site']:4s} {s['target']:16s} {s['how']:10s} {'Y' if is_cited else 'n':>5s} {'Y' if done else 'n':>13s} {verdict}")
    empty = []
    for target, count in sorted(planted["must_certify"].items()):
        sites = [s for s in planted["sites"] if s["target"] == target]
        assert len(sites) == count
        ok = complete(got[target]) and all((s["path"], s["line"]) in cited[target] for s in sites)
        # A certified card for a function nothing calls cites no caller at all.
        if count == 0: ok = ok and not any(m and m.group(1) in ("caller", "test") for m in map(SITE_LINE.match, got[target].splitlines()))
        print(f"must certify {target}: {'certified' if ok else 'NOT certified'}")
        if not ok: empty.append(target)
    checks = [
        (f"A no false certified absence on the planted callers (found {false_absent} of {len(planted['sites'])})", false_absent == 0),
        (f"B certification is not empty: {len(planted['must_certify']) - len(empty)} of {len(planted['must_certify'])} plain targets certified", not empty),
    ]
    return report(checks)

def chat(path):
    """(search calls after the first `find` reply, whether a reply was certified, `find` calls)."""
    calls, replies = [], {}
    for line in open(path):
        try: e = json.loads(line)
        except ValueError: continue
        content = (e.get("message") or {}).get("content")
        if not isinstance(content, list): continue
        for b in content:
            if e.get("type") == "assistant" and b.get("type") == "tool_use":
                calls.append((b["name"], b["id"]))
            if e.get("type") == "user" and b.get("type") == "tool_result":
                c = b.get("content")
                replies[b.get("tool_use_id")] = (len(calls), c if isinstance(c, str) else "\n".join(x.get("text", "") for x in c if isinstance(x, dict)))
    finds = [(at, replies[i]) for at, (name, i) in enumerate(calls) if name.startswith("mcp__foundry") and i in replies]
    if not finds: return None, False, 0
    first_reply_at = min(reply[0] for _, reply in finds)
    after = sum(1 for name, _ in calls[first_reply_at:] if name in ("Grep", "Glob", "Bash") or name.startswith("mcp__foundry"))
    return after, any(complete(text) for _, (_, text) in finds), len(finds)

def searches(base, new):
    rows = {}
    for label, out in (("base", base), ("new", new)):
        for path in sorted(glob.glob(os.path.join(out, "transcripts", "*.foundry.jsonl"))):
            rows.setdefault(os.path.basename(path).split(".")[0], {})[label] = chat(path)
    print("task base_after new_after new_certified")
    base_sum = new_sum = certified = 0
    for task in sorted(rows):
        b, n = rows[task].get("base"), rows[task].get("new")
        show = lambda r: "-" if r is None or r[0] is None else str(r[0])
        print(f"{task:4s} {show(b):>10s} {show(n):>9s} {'Y' if n and n[1] else 'n':>13s}")
        if b and n and n[1] and b[0] is not None:
            certified += 1; base_sum += b[0]; new_sum += n[0]
    print(f"\ntasks with a certified reply {certified}; their searches after the first find reply: base {base_sum}, new {new_sum}")
    checks = [(f"C repeat searches after a certified reply fall by half (base {base_sum}, new {new_sum}, certified tasks {certified})",
               certified > 0 and base_sum > 0 and new_sum * 2 <= base_sum)]
    return report(checks)

def report(checks):
    failed = 0
    for name, ok in checks:
        print(("PASS " if ok else "FAIL ") + name); failed += not ok
    return 1 if failed else 0

if __name__ == "__main__":
    part = sys.argv[1] if len(sys.argv) > 1 else ""
    if part == "probe": sys.exit(probe(*sys.argv[2:6]))
    if part == "searches": sys.exit(searches(*sys.argv[2:4]))
    sys.exit(__doc__)
