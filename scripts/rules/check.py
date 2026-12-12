#!/usr/bin/env python3
"""The test of openspec/changes/rules-check-themselves, group 1.

It reads what the installed build says today (diff_impact, link status, the
gov: row, find_decisions) around 20 fixed changes, and works out which rule
checks to run. It never runs cargo: run.sh does, from the shell.

  check.py validate RUN
  check.py setup    RUN STORE links|nolinks
  check.py lookups  RUN STORE OUT
  check.py begin    RUN STORE OUT ID
  check.py end      RUN STORE OUT ID links|nolinks
  check.py checkinfo RULE_ID
  check.py pattern  RUN RULE_ID
  check.py verdict  OUT

RUN holds `foundry` (the installed build), `checkout/` (a scratch copy of the
checkout), and `rules-survey.json` and `tasks-list.json` (rule text and
notebook titles read from a copy of the everyday store; they stay outside
Git). rules.json and changes.json are fixed before the run.
"""
import hashlib
import json
import os
import re
import select
import shutil
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
RULES = json.load(open(os.path.join(HERE, "rules.json")))["rules"]
DOC = json.load(open(os.path.join(HERE, "changes.json")))
CHANGES = {c["id"]: c for c in DOC["changes"]}
CHECKED = [r for r in RULES if r["check"]]


def sha(data):
    return hashlib.sha256(data).hexdigest()


def foundry(run, *args, stdin=None):
    p = subprocess.run([os.path.join(run, "foundry"), *args], input=stdin,
                       capture_output=True, text=True)
    return p.stdout, p.stderr


def workspace(run, store):
    return json.loads(foundry(run, "status", "--store", store)[0])["workspace_id"]


def tc(run, store, command, task=None):
    request = {"workspace_id": workspace(run, store), "command": command}
    if task:
        request["task_id"] = task
    out, err = foundry(run, "task-context", "--store", store, stdin=json.dumps(request))
    try:
        return json.loads(out)
    except ValueError:
        return {"error": (err or out)[:400]}


def index(run, store):
    out, err = foundry(run, "index", os.path.join(run, "checkout"), "--store", store)
    report = json.loads(out)
    assert report["scan_complete"] and not report["failures"], report
    return report


def pristine(run, path):
    """The untouched bytes of a file: saved once, before any change."""
    keep = os.path.join(run, "pristine", path)
    if not os.path.exists(keep):
        os.makedirs(os.path.dirname(keep), exist_ok=True)
        shutil.copyfile(os.path.join(run, "checkout", path), keep)
    return open(keep, "rb").read()


def span(run, link):
    data = pristine(run, link["path"])
    start = link["start"].encode()
    assert data.count(start) == 1, ("link start is not unique", link["path"], link["start"][:40])
    a = data.index(start)
    if link["end"] is None:
        return data, a, len(data)
    end = link["end"].encode()
    b = data.index(end, a) + len(end)
    return data, a, b


def handle(run, store_ws, link):
    data, a, b = span(run, link)
    return "%s#%d-%d@%s.%s" % (link["path"], a, b, sha(data)[:32], store_ws[:16])


def applied(run, change):
    """path -> new bytes, with every edit applied to the pristine file."""
    out = {}
    for edit in change["edits"]:
        data = out.get(edit["path"], pristine(run, edit["path"])).decode()
        assert data.count(edit["old"]) == 1, (change["id"], "old text is not unique", edit["old"][:50])
        out[edit["path"]] = data.replace(edit["old"], edit["new"]).encode()
    return out


def validate(run):
    for rule in CHECKED:
        for link in rule["links"]:
            _, a, b = span(run, link)
            print("link", rule["id"], link["path"], a, b)
    for change in DOC["changes"]:
        for path, data in applied(run, change).items():
            assert data != pristine(run, path)
            live = open(os.path.join(run, "checkout", path), "rb").read()
            assert live == pristine(run, path), ("checkout is not pristine", path)
        print("change", change["id"], change["kind"], sorted(applied(run, change)))
    kinds = [c["kind"] for c in DOC["changes"]]
    assert kinds.count("break") == 10 and kinds.count("neutral") == 10
    without = len(RULES) - len(CHECKED)
    print("rules %d, with a check %d, without %d" % (len(RULES), len(CHECKED), without))


def setup(run, store, mode):
    assert mode in ("links", "nolinks") and not os.path.exists(store)
    survey = {(r["task"], r["id"]): r for r in json.load(open(os.path.join(run, "rules-survey.json")))}
    titles = {t["task_id"]: t["title"] for t in json.load(open(os.path.join(run, "tasks-list.json")))}
    index(run, store)
    ws = workspace(run, store)
    revisions = {}
    for rule in RULES:
        saved = survey[(rule["task"], rule["id"])]
        assert sha(saved["text"].encode()) == rule["text_sha256"], rule["id"]
        if rule["task"] not in revisions:
            made = tc(run, store, {"op": "create", "title": titles[rule["task"]]}, rule["task"])
            revisions[rule["task"]] = made["revision"]
        links = []
        if mode == "links" and rule["check"]:
            links = [handle(run, ws, link) for link in rule["links"]]
        entry = {"id": rule["id"], "kind": saved["kind"], "text": saved["text"],
                 "author": saved["author"], "provenance": saved["provenance"], "source_links": links}
        done = tc(run, store, {"op": "apply", "expected_revision": revisions[rule["task"]],
                               "edits": [{"op": "add", "entry": entry}]}, rule["task"])
        assert done.get("outcome") == "committed", (rule["id"], done)
        revisions[rule["task"]] = done["revision"]
    print("saved %d rules in %d notebooks, %s" % (len(RULES), len(revisions), mode))


def link_states(run, store):
    """rule id -> the status of each of its links, as inspect reports them."""
    states = {}
    for task in sorted({r["task"] for r in CHECKED}):
        view = tc(run, store, {"op": "inspect"}, task)
        for entry in view.get("entries", []):
            states[entry["id"]] = [l.get("status") or sorted(l) for l in entry["source_links"]]
    return {r["id"]: states.get(r["id"], []) for r in CHECKED}


def lookups(run, store, out):
    ws = workspace(run, store)
    rows = []
    for rule in CHECKED:
        reply = tc(run, store, {"op": "find_decisions", "text": rule["question"]})
        wanted = {handle(run, ws, link) for link in rule["links"]}
        lands = False
        for cand in reply.get("candidates", []):
            if cand.get("task_id") == rule["task"] and cand.get("entry_id") == rule["id"]:
                lands = any(l.get("status") == "fresh" and l.get("handle") in wanted
                            for l in cand.get("source_links", []))
        rows.append({"rule": rule["id"], "lands": lands,
                     "candidates": [c.get("entry_id") for c in reply.get("candidates", [])],
                     "matching": reply.get("matching"),
                     "clarification": reply.get("clarification"),
                     "reply_sha256": sha(json.dumps(reply, sort_keys=True).encode())})
        print(rule["id"], "lands" if lands else "does not land", rows[-1]["candidates"])
    os.makedirs(out, exist_ok=True)
    json.dump(rows, open(os.path.join(out, "lookups.json"), "w"), indent=1)


def gov_rows(run, store, ref):
    """The gov: rows of one MCP retrieve, read as a client would."""
    messages = [
        {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": {"name": "rules-check", "version": "0"}}},
        {"jsonrpc": "2.0", "method": "notifications/initialized"},
        {"jsonrpc": "2.0", "id": 2, "method": "tools/call",
         "params": {"name": "retrieve", "arguments": {"handle": ref}}},
    ]
    p = subprocess.Popen([os.path.join(run, "foundry"), "mcp", "--root", os.path.join(run, "checkout"),
                          "--store", store, "--experimental-task-context"],
                         stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    rows, error = [], None
    try:
        for message in messages:
            p.stdin.write((json.dumps(message) + "\n").encode())
            p.stdin.flush()
        buffer = b""
        while True:
            ready, _, _ = select.select([p.stdout], [], [], 20)
            if not ready:
                error = "no reply in 20 s"
                break
            chunk = os.read(p.stdout.fileno(), 65536)
            if not chunk:
                error = "server closed"
                break
            buffer += chunk
            done = False
            for line in buffer.split(b"\n")[:-1]:
                try:
                    reply = json.loads(line)
                except ValueError:
                    continue
                if reply.get("id") == 2:
                    result = reply.get("result", reply.get("error", {}))
                    text = "\n".join(c.get("text", "") for c in result.get("content", []))
                    rows = [l for l in text.split("\n") if l.startswith("gov:")]
                    if not result.get("content"):
                        error = json.dumps(result)[:200]
                    done = True
            if done:
                break
    except OSError as e:
        error = str(e)
    finally:
        p.kill()
        p.wait()
    return rows, error


def begin(run, store, out, cid):
    change = CHANGES[cid]
    new = applied(run, change)
    root = os.path.join(run, "checkout")
    for path in new:
        assert open(os.path.join(root, path), "rb").read() == pristine(run, path), ("not pristine", path)
    for path, data in new.items():
        open(os.path.join(root, path), "wb").write(data)
    args = ["diff-impact", "--store", store]
    for path in sorted(new):
        args += ["--path", path]
    cwd = os.getcwd()
    os.chdir(root)
    raw, err = foundry(run, *args)
    os.chdir(cwd)
    try:
        impact = json.loads(raw)
    except ValueError:
        impact = {"error": (err or raw)[:400]}
    named = [e["entry_id"] for e in impact.get("linked_entries_to_review", [])]
    units = [u for f in impact.get("files", []) for u in f.get("working_units", [])]
    index(run, store)
    states = link_states(run, store)
    ws = workspace(run, store)
    path = change["edits"][0]["path"]
    data = new[path]
    text = change["edits"][0]["new"].encode() or b"\n"
    at = data.index(text)
    ref = "%s#%d-%d@%s.%s" % (path, at, at + len(text), sha(data)[:32], ws[:16])
    gov, gov_error = gov_rows(run, store, ref)
    plan = []
    by_id = {r["id"]: r for r in CHECKED}
    for rule_id in named:
        if rule_id in by_id:
            plan.append((rule_id, "named"))
    if change["kind"] == "break" and change["rule"] not in named:
        plan.append((change["rule"], "target"))
    folder = os.path.join(out, cid)
    os.makedirs(folder, exist_ok=True)
    json.dump({"id": cid, "kind": change["kind"], "rule": change.get("rule"),
               "inside_link": change.get("inside_link"), "paths": sorted(new),
               "partial": impact.get("partial"), "impact_error": impact.get("error"),
               "changed_units": [u if isinstance(u, str) else u.get("name") for u in units],
               "named": named, "link_states": states, "gov": gov, "gov_error": gov_error,
               "impact_sha256": sha(raw.encode())},
              open(os.path.join(folder, "begin.json"), "w"), indent=1)
    with open(os.path.join(folder, "plan.tsv"), "w") as f:
        for rule_id, role in plan:
            f.write("%s\t%s\n" % (rule_id, role))
    print(cid, "named", named, "states", {k: v for k, v in states.items() if v and v != ["fresh"] * len(v)},
          "gov", len(gov), gov_error or "")


def end(run, store, out, cid, mode):
    root = os.path.join(run, "checkout")
    for path in applied(run, CHANGES[cid]):
        open(os.path.join(root, path), "wb").write(pristine(run, path))
    index(run, store)
    states = link_states(run, store)
    if mode == "links":
        assert all(v and set(v) == {"fresh"} for v in states.values()), ("links not fresh after restore", states)
    json.dump({"restored": True, "link_states": states}, open(os.path.join(out, cid, "end.json"), "w"), indent=1)


def checkinfo(rule_id):
    check = {r["id"]: r for r in CHECKED}[rule_id]["check"]
    if check["kind"] == "test":
        print("test\t%s\t%s" % (check["bin"], check["name"]))
    else:
        print(check["kind"])


def pattern(run, rule_id):
    """A pattern check over the working file. Exit 0 passed, 1 failed."""
    check = {r["id"]: r for r in CHECKED}[rule_id]["check"]
    text = open(os.path.join(run, "checkout", check["path"]), encoding="utf-8").read()
    found = re.search(check["pattern"], text) is not None
    passed = found if check["kind"] == "pattern" else not found
    print("%s %s in %s: %s" % (check["kind"], check["pattern"], check["path"], "passed" if passed else "failed"))
    sys.exit(0 if passed else 1)


def verdict(out):
    rows = []
    for cid in sorted(CHANGES):
        folder = os.path.join(out, cid)
        b = json.load(open(os.path.join(folder, "begin.json")))
        checks = {}
        path = os.path.join(folder, "checks.tsv")
        if os.path.exists(path):
            for line in open(path).read().splitlines():
                rule_id, role, result, digest = line.split("\t")
                checks[rule_id] = {"role": role, "result": result, "output_sha256": digest}
        named_results = [c["result"] for c in checks.values() if c["role"] == "named"]
        target = checks.get(b["rule"], {}).get("result") if b["rule"] else None
        states = sorted({s for r in b["named"] for s in b["link_states"].get(r, []) if s != "fresh"})
        rows.append({"id": cid, "kind": b["kind"], "rule": b["rule"], "inside_link": b["inside_link"],
                     "named": b["named"], "link_states": states, "gov_rows": len(b["gov"]),
                     "gov_error": b["gov_error"], "checks": checks, "target_check": target,
                     "flagged_by_link": bool(b["named"]),
                     "flagged_by_stale": "stale" in states,
                     "flagged_by_check": any(r != "passed" for r in named_results),
                     "check_error": any(r == "error" for r in named_results)})
    look = json.load(open(os.path.join(out, "lookups.json")))

    def count(kind, key):
        return sum(1 for r in rows if r["kind"] == kind and r[key])

    totals = {}
    for key in ("flagged_by_link", "flagged_by_stale", "flagged_by_check"):
        totals[key] = {"breaks": count("break", key), "neutral": count("neutral", key)}
    lands = sum(1 for r in look if r["lands"])
    without = len(RULES) - len(CHECKED)
    summary = {
        "rules": len(RULES), "rules_with_a_check": len(CHECKED), "rules_without": without,
        "stop_line_met": without * 2 > len(RULES),
        "totals": totals, "lookups_land": lands, "lookups": len(look),
        "pass_line_met": totals["flagged_by_check"]["breaks"] == 10
        and totals["flagged_by_check"]["neutral"] <= 2 and lands == len(look),
    }
    json.dump({"summary": summary, "changes": rows, "lookups": look},
              open(os.path.join(out, "results.json"), "w"), indent=1)
    print("| change | kind | rule broken | named by diff_impact | link after | gov rows | checks | by link | by check |")
    print("|---|---|---|---|---|---|---|---|---|")
    for r in rows:
        checks = ", ".join("%s %s" % (k, v["result"]) + ("" if v["role"] == "named" else " (not named)")
                           for k, v in r["checks"].items()) or "none run"
        print("| %s | %s | %s | %s | %s | %s | %s | %s | %s |" % (
            r["id"], r["kind"], r["rule"] or "", ", ".join(r["named"]) or "none",
            ", ".join(r["link_states"]) or "fresh", r["gov_rows"] if not r["gov_error"] else "error",
            checks, "yes" if r["flagged_by_link"] else "no", "yes" if r["flagged_by_check"] else "no"))
    print(json.dumps(summary, indent=1))


if __name__ == "__main__":
    command, args = sys.argv[1], sys.argv[2:]
    {"validate": validate, "setup": setup, "lookups": lookups, "begin": begin, "end": end,
     "checkinfo": checkinfo, "pattern": pattern, "verdict": verdict}[command](*args)
