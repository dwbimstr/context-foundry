#!/usr/bin/env python3
"""Grade results.json against tasks.json and apply the program's checks.

usage: check.py OUT. Exit 0 only when every check passes.
The checks are the owner's pass conditions (2026-12-11); they are not to be
edited to make a run pass."""
import json, os, re, sys, statistics
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = sys.argv[1]
tasks = {t["id"]: t for t in json.load(open(os.path.join(HERE, "tasks.json")))["tasks"]}
rows = json.load(open(os.path.join(OUT, "results.json")))
def correct(task, answer):
    if not all(re.search(p, answer) for p in task["all"]): return False
    return all(sum(1 for p in g["of"] if re.search(p, answer)) >= g["n"] for g in task.get("some", []))
by = {}
for r in rows:
    r["correct"] = bool(r["answer"]) and not r.get("is_error") and correct(tasks[r["task"]], r["answer"])
    by.setdefault(r["task"], {})[r["arm"]] = r
SEARCH = {"Grep", "Glob", "Bash"}
print("task arm      ok requests   input cache_w  cache_r output   cost$  foundry_calls search_calls reads")
for tid in sorted(by):
    for arm in ("plain", "foundry"):
        r = by[tid].get(arm)
        if not r: continue
        f = sum(1 for t in r["tools"] if t.startswith("mcp__foundry")); s = sum(1 for t in r["tools"] if t in SEARCH); rd = r["tools"].count("Read")
        print(f"{tid:4s} {arm:8s} {'Y' if r['correct'] else 'n':>2s} {r['requests']:8d} {r['input'] or 0:7d} {r['cache_write'] or 0:7d} {r['cache_read'] or 0:8d} {r['output'] or 0:6d} {r['cost_usd'] or 0:7.4f} {f:13d} {s:12d} {rd:5d}")
paired = [t for t in by if "plain" in by[t] and "foundry" in by[t]]
P = [by[t]["plain"] for t in paired]; F = [by[t]["foundry"] for t in paired]
tot = lambda rs, k: sum(r[k] or 0 for r in rs)
acc_p, acc_f = sum(r["correct"] for r in P), sum(r["correct"] for r in F)
ratio = tot(F, "cost_usd") / tot(P, "cost_usd") if P and tot(P, "cost_usd") else float("inf")
print(f"\npaired tasks {len(paired)} of {len(tasks)}")
for name, rs in (("plain", P), ("foundry", F)):
    print(f"{name:8s} correct {sum(r['correct'] for r in rs)}/{len(rs)} requests {tot(rs,'requests')} input {tot(rs,'input')} cache_write {tot(rs,'cache_write')} cache_read {tot(rs,'cache_read')} output {tot(rs,'output')} cost ${tot(rs,'cost_usd'):.4f}")
print(f"cost ratio foundry/plain {ratio:.2f}")
offered = max((len(r.get("foundry_tools_offered") or []) for r in F), default=0)
med_req = statistics.median(r["requests"] for r in F) if F else float("inf")
side = sum(1 for r in F for t in r["tools"] if t in SEARCH)
fatigue = os.path.join(OUT, "fatigue.json")
checks = [
 ("complete: every task ran in both arms", len(paired) == len(tasks)),
 ("accuracy: Foundry correct >= plain tools correct", bool(paired) and acc_f >= acc_p),
 ("M5 cost: Foundry total cost <= 0.7x plain tools", ratio <= 0.7),
 ("M2 stop check: Foundry total cost < 1.0x plain tools", ratio < 1.0),
 (f"M1 fewer tools: the Foundry server offers at most 2 tools (offers {offered})", 0 < offered <= 2),
 (f"M2 one call answers: median model requests per Foundry task <= 3 (is {med_req})", med_req <= 3),
 (f"M3 replaces grep: no Grep, Glob or Bash call in the Foundry arm (made {side})", bool(F) and side == 0),
 ("M4 no context fatigue: late-session and post-compaction accuracy >= fresh-session accuracy (fatigue.json)",
  os.path.exists(fatigue) and (lambda d: d["late_correct"] >= d["fresh_correct"] and d["after_compaction_correct"] >= d["fresh_correct"])(json.load(open(fatigue)))),
]
failed = 0
for name, ok in checks:
    print(("PASS " if ok else "FAIL ") + name); failed += not ok
if not os.path.exists(fatigue): print("     (M4 was not measured: no fatigue.json)")
sys.exit(1 if failed else 0)
