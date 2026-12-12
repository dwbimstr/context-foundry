# Spec Delta: plain-tools-comparison

## ADDED Requirements

### Requirement: A cost claim against plain tools comes from paired chats
A claim that Foundry costs less than plain tools SHALL rest on paired Claude Code chats: each task runs once with Read, Grep, Glob and Bash only and once with the same tools plus the Foundry server, with the same model, prompt and settings.

Evidence: scripts/cheaper/run.py

#### Scenario: One task
- **WHEN** the runner runs task `r01`
- **THEN** the results hold one row for each arm with the answer, model requests, input, cache-write, cache-read and output tokens, and the cost the host reported

### Requirement: Accuracy is graded by patterns fixed before the run
Each task SHALL name the patterns its final answer must contain, and the grader SHALL apply only those patterns.

Evidence: scripts/cheaper/tasks.json · scripts/cheaper/check.py

#### Scenario: An answer that names the wrong file
- **WHEN** an answer for `r04` does not contain `compiler/rustc_lint/src/unused/must_use.rs`
- **THEN** the task is graded incorrect

### Requirement: The pass conditions are checks that can fail
The checker SHALL print per-task rows and exit non-zero unless every check passes: both arms complete, accuracy at least plain tools, cost at most 0.7 times, cost under 1.0 times, at most 2 tools, median requests at most 3, no Grep, Glob or Bash call in the Foundry arm, and no late-session or post-compaction loss.

Evidence: scripts/cheaper/check.py

#### Scenario: The baseline
- **WHEN** the checker reads the M0 results
- **THEN** it exits non-zero and names each failing check

#### Scenario: A check that was not measured
- **WHEN** no late-session measurement exists
- **THEN** that check fails and the output says it was not measured

### Requirement: Several questions per chat are measured beside single-question chats
The benchmark SHALL also ask the same tasks several to a chat, one turn each, in both arms, and apply the unchanged checker to those rows. Each row's cost and tokens SHALL be those of its own turn.

Evidence: scripts/cheaper/session_run.py · scripts/cheaper/check.py

#### Scenario: Five tasks to a chat
- **WHEN** the session runner runs with five tasks to a chat
- **THEN** each arm has two chats, the results hold one row per task and arm, and a chat's rows are kept only when all five turns finished
