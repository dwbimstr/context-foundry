# Proposal: status-tells-when-the-model-stopped

## Why

On 2026-12-17 the everyday owner answered a decision lookup with `semantic_fallback: "profile_invalid"` and no leads, while `status` said `decision_semantic: ready`. Restarting the same build cured it. The cause is now reproduced.

1. **The file check reads a changed timestamp as a changed file.** The supervisor compares the model file's device, inode, length, `mtime` and `ctime` before and after every call (`src/neural/profile.rs` `check_version`). The everyday model file kept its `mtime` of October 8, but its `ctime` moved on 2026-12-12 at 11:17:50, about twelve hours after that owner started. `ctime` moves for a permission change, an attribute or a hard link, with the bytes untouched. The bytes were in fact the same: the next start verified the same SHA-256 and served.
2. **The check then stops the worker for good.** Nothing restarts a worker behind a query, which is a saved requirement, so every later lookup that needed the model failed until the owner was restarted on December 17.
3. **`status` was never told.** `QueryRuntime::status_word` remembers two failures only, `provider_exited` and `resource_limit` (`Slot::free_after`, `src/neural/query/runtime.rs`). A worker stopped by the file check is neither, so the word stays `ready`.
4. **No reason was kept.** The error text names the file, but only its code reaches the caller and nothing is logged.

Reproduced on copies of the store and the model, with the installed build of `4af98f6`:

| Step | Lookup | `status` | Worker processes |
|---|---|---|---:|
| Before | `local_decision_passages` | `ready` | 1 |
| After a mode change to the same mode (only `ctime` moved) | `profile_invalid` | `ready` | 0 |
| Five seconds later | `profile_invalid` | `ready` | 0 |

Not known: what moved the timestamp. No other file over 20 MB under the datasets folder changed in that minute and no Claude session of this project was active then. Also not known: how many lookups between December 12 and 17 lost their leads, because nothing recorded them. Lookups answered by shared words did not need the model and were not affected.

## What Changes

- When only `ctime` moved (same device, inode, length and `mtime`), the supervisor hashes the pinned file again. The verified SHA-256 means the bytes did not change: it keeps the new timestamps and serves. Any other hash, or any other moved field, stops the worker as today.
- When a call fails and its worker is stopped, `status` names that failure as `fallback:<code>`, whatever the code is.
- The owner writes one line to its log with the full reason when that happens.

Not in this change: restarting a stopped worker, or a health check that calls the model. A worker that dies while idle is still named only at the next call.

## Owner decision or guard

[Spec 009](../../../specs/009-optional-semantic-retrieval/spec.md) says the model file's "descriptor metadata are checked before use and after model load/inference", and that this "is not an immutable filesystem snapshot". It does not say that a `ctime`-only change must stop the worker. The same spec already settles the matching case for the vector index files the other way: "New/changed files are bounded and hashed". The first part of this change gives the model file that treatment when only `ctime` moved.

Saved rules that stay: "If a file changed since verification, the call MUST fail and the worker MUST be stopped" and "nothing restarts the worker behind a query". The first is kept for changed bytes and made precise about what counts as changed. The choices:

Owner decision, 2026-12-17: "Yes, build all three".

- **Build all three parts (recommended in session).** The lookup survives a harmless touch, and a real stop is visible.
- **Build the status word and the log line only.** The file check stays exactly as strict. A touched file still stops decision leads until a restart, but `status` says so.
- **Build nothing.** A restart cures it, and `status` keeps saying `ready`.

The cost of the first choice is one more hash after a touch. `openssl` hashes the 558 MB file in 0.22 s here. The installed debug build is slower: its whole start, with verification and model load, took 8.4 s. A lookup that triggers the hash there can pass its 1.5 s ceiling, fall back once with `provider_timeout`, and find later lookups `provider_busy` until the hash ends.

What the first choice gives up: bytes altered and restored during one call, with `mtime` reset, would pass where today they fail. Only a process that can already write the owner's model file could do that.

## Impact

- `src/neural/profile.rs` (`VerifiedArtifacts::check`), `src/neural/query/runtime.rs` (`Slot::free_after`, `status_word`), `src/neural/provider.rs` and `src/neural/supervisor.rs` (whether the worker is stopped).
- No store format, tool schema or reply field changes. `status` can show more `fallback:` codes. Code search with a semantic profile uses the same runtime and gets the same fix.
- Rollback: install the previous binary.
