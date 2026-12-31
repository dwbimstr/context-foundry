# Tasks

Group 1 started 2026-12-31 on the owner's "Start step 1". Groups 2 and 3 each need their own yes. The test's files, transcripts and results stay outside this repository.

## 1. Does the agent search less? No product code

- [x] 1.1 Write four new governed jobs, their checks and the tidy decisions file. Show that each check passes a right edit and fails a wrong one. Done: 4 right answers pass; 11 wrong ones and the 4 untouched copies fail.
- [x] 1.2 Fix the counting script and try it on the joint test's old transcripts. Done: 37 requests count in the 16 plain runs, read through by eye.
- [x] 1.3 Write the stand-in hint and the changed-files notice. Confirm with a local stand-in for the model that both arrive. Done with Claude Code 2.1.358. The stand-in also speaks beside an edit when the chat has not had the current text, as the design's edit hook does.
- [x] 1.4 Show the owner the jobs, the script and the four stop lines, and lock them on their word. Done: "Lock and run it".
- [x] 1.5 Run the 16 runs once and record the result, a miss included. A miss closes this change. Done: [stop lines 1 and 4 met](../../../docs/validation.md#a-hint-at-the-first-read-saves-no-searching--2026-12-31). This change is closed.

## 2. Build, only if group 1 passes

Not started and not to be: group 1 met a stop line.

- [ ] 2.1 The hint after `Read` and `Grep`: failing tests first, then the hook and its once-per-chat list.
- [ ] 2.2 The edit hook stays silent about what the chat was already shown. Tests cover an older binary and a server still opening its store.
- [ ] 2.3 The coding profile, at most 500 tokens of standing text.
- [ ] 2.4 `find_decisions` as its own tool in that profile, and instructions that name a tool that exists.
- [ ] 2.5 Check the four lines of step 2, run the local gates once and record a receipt.

## 3. The locked test, only on the owner's word

Not started and not to be, for the same reason.

- [ ] 3.1 Agree the fresh jobs and pass lines, lock them, run once and record the result.
