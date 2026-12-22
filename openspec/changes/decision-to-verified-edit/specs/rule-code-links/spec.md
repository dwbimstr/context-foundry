## ADDED Requirements

### Requirement: A worktree edit note names callers that differ here first
Through `--worktree-of`, when a printed caller is `changed`, `ambiguous` or `missing` in the edited checkout, `edit-hook` SHALL put one line of at most 400 bytes after its label, before the JSON, naming each such caller's path, name and state once; callers left out are counted. With every caller `same` or `moved` there is no such line.

Evidence: src/cli.rs `differing_callers` · tests/mcp.rs::a_linked_worktree_gets_advice_checked_against_its_own_files

#### Scenario: A caller changed in the worktree
- **WHEN** an edit inside the linked function is piped to the worktree hook and one caller's bytes differ there
- **THEN** the second line names that caller's path and name as `changed`, and the JSON still follows

### Requirement: One run's result covers every file it read
Consecutive records with the same check, result, output digest and author SHALL be read as one run: `check_outcome` lists their `handles` and reads `needs_review` once any is not fresh, naming it in `changed_handle`. A record without a digest stands alone. A retry for any file of the latest run SHALL reply `existing`.

Evidence: src/task_context.rs `latest_run`, `check_outcome` · tests/task_context.rs::one_run_recorded_against_each_file_it_read_needs_review_when_any_changes

#### Scenario: A file no link names changes
- **WHEN** one `passed` run was recorded against the reader and the rule's guard, and the reader is edited and reindexed
- **THEN** `find_decisions` and the `gov:` row show `state: "needs_review"`, `bytes: "changed"` and `changed_handle` naming the reader

#### Scenario: A new run with another output
- **WHEN** a caller then records `passed` against the guard with a different digest
- **THEN** `check_outcome` reads `passed` at that handle with no `handles`

### Requirement: diff_impact judges an outcome by the working bytes
For a rule `diff_impact` lists, `check_outcome` SHALL judge each compared file that changed by its working bytes: `bytes` is `changed_in_working_tree` or `deleted_in_working_tree`. A rule whose latest run read such a file SHALL be listed with `status: "checked_code_changed"` and `checked_handle` even when no link covers the change.

Evidence: src/task_context/governance.rs `Engine::governing_entries` · tests/task_context.rs::diff_impact_judges_a_recorded_outcome_by_the_working_bytes

#### Scenario: The checked reader changes before a reindex
- **WHEN** a run read the reader and the guard, and only the working reader changes
- **THEN** `diff_impact` lists the rule with `status: "checked_code_changed"` and `check_outcome.state: "needs_review"`, while `find_decisions` still reads `passed`

#### Scenario: The rule's own code changes before a reindex
- **WHEN** the working guard changes inside the linked function
- **THEN** the rule's row is `current` and its `check_outcome` reads `needs_review` with `bytes: "changed_in_working_tree"`
