# Tasks

Built only on the owner's go. Go given 2026-12-31 ("Build it").

## 1. Failing tests first

- [x] 1.1 For `claude-code` with the task flag, every bullet printed for `codex` is in the printed text or in the first 4,096 characters of the server's `initialize` text.
- [x] 1.2 The same printed text leaves out the bullets the server's shown part delivers.
- [x] 1.3 The printed text for the other seven hosts, and the server's text, keep today's bytes.

## 2. Build

- [x] 2.1 Split the last bullet from the others in `src/bootstrap.rs` and print only it, after the base block, for `claude-code`.
- [x] 2.2 Say in `docs/deployment.md` what to paste for Claude Code and that the server sends the rest.

## 3. Check

- [x] 3.1 Capture Claude Code's first request with today's text and with the new text, using a local stand-in for the model. No model run and no spend. Compare with pass line 2. Done: about 1,130 tokens shorter.
- [x] 3.2 Run the local gates once and record a dated receipt, a miss included. Done 2026-12-31 ([receipt](../../../docs/validation.md#claude-code-gets-the-guidance-once--2026-12-31)).

## 4. Land it

- [x] 4.1 Push, pull request, merge and install, each on the owner's go. Merged as `7debd7d`, installed with `e245d41` on 2027-01-01.
