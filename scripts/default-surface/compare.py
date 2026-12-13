#!/usr/bin/env python3
"""Compare what two Foundry builds say to a caller who asks for nothing new.

Each build is started as the same MCP server on the same store, one after the
other, and sent the same requests: `initialize`, `tools/list` and every call in
CALLS. A reply counts as the same only when its JSON is equal. Exit 0 when all
are the same, 1 when any differs.

    python3 -B scripts/default-surface/compare.py BASE NEW STORE ROOT CALLS OUT

BASE and NEW are `foundry` binaries. STORE is a throwaway store bound to ROOT;
the server is started with `--memory-read-only`, and CALLS should hold reads
only. CALLS is a JSON list of [label, tool, arguments]; it may quote private
task text, so keep it outside Git. OUT is a directory for `base.json`,
`new.json` and `report.json`.
"""
import hashlib
import json
import pathlib
import subprocess
import sys

FLAGS = ["--experimental-task-context", "--memory-read-only"]


def replies(binary, store, root, calls):
    server = subprocess.Popen(
        [binary, "--store", store, "mcp", "--root", root, *FLAGS],
        stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)

    def send(message):
        server.stdin.write(json.dumps(message) + "\n")
        server.stdin.flush()

    def receive(request_id):
        while True:
            line = server.stdout.readline()
            if not line:
                raise SystemExit(f"{binary}: the server closed before reply {request_id}")
            reply = json.loads(line)
            if reply.get("id") == request_id:
                return reply.get("result", reply.get("error"))

    out = {}
    try:
        send({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-03-26", "capabilities": {},
            "clientInfo": {"name": "default-surface", "version": "0"}}})
        out["initialize"] = receive(1)
        send({"jsonrpc": "2.0", "method": "notifications/initialized"})
        send({"jsonrpc": "2.0", "id": 2, "method": "tools/list"})
        out["tools/list"] = receive(2)
        for request_id, (label, tool, arguments) in enumerate(calls, 3):
            send({"jsonrpc": "2.0", "id": request_id, "method": "tools/call",
                  "params": {"name": tool, "arguments": arguments}})
            out[label] = receive(request_id)
    finally:
        server.stdin.close()
        server.terminate()
        server.wait(timeout=30)
    return out


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode()


def main():
    if len(sys.argv) != 7:
        raise SystemExit(__doc__)
    base, new, store, root, calls_path, out = sys.argv[1:]
    calls = json.loads(pathlib.Path(calls_path).read_text())
    labels = [label for label, _, _ in calls]
    if len(set(labels)) != len(labels) or {"initialize", "tools/list"} & set(labels):
        raise SystemExit("CALLS labels must be distinct and may not reuse initialize or tools/list")
    out = pathlib.Path(out)
    out.mkdir(parents=True, exist_ok=True)
    sides = {}
    for name, binary in (("base", base), ("new", new)):
        sides[name] = replies(binary, store, root, calls)
        (out / f"{name}.json").write_text(json.dumps(sides[name], indent=1, sort_keys=True))
    rows = []
    for label in sides["base"]:
        a, b = canonical(sides["base"][label]), canonical(sides["new"][label])
        rows.append({"reply": label, "same": a == b, "base_bytes": len(a), "new_bytes": len(b),
                     "base_sha256": hashlib.sha256(a).hexdigest(),
                     "new_sha256": hashlib.sha256(b).hexdigest()})
    different = [row["reply"] for row in rows if not row["same"]]
    report = {
        "base_binary_sha256": hashlib.sha256(pathlib.Path(base).read_bytes()).hexdigest(),
        "new_binary_sha256": hashlib.sha256(pathlib.Path(new).read_bytes()).hexdigest(),
        "calls_sha256": hashlib.sha256(pathlib.Path(calls_path).read_bytes()).hexdigest(),
        "server_flags": FLAGS, "replies": rows, "different": different,
    }
    (out / "report.json").write_text(json.dumps(report, indent=1))
    for row in rows:
        print(f"{'same' if row['same'] else 'DIFFERENT':9} {row['reply']:28} "
              f"base {row['base_bytes']:6}  new {row['new_bytes']:6}")
    print(f"{len(rows) - len(different)} of {len(rows)} replies are the same")
    return 1 if different else 0


if __name__ == "__main__":
    sys.exit(main())
