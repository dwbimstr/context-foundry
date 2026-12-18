## ADDED Requirements

### Requirement: The edit hook checks a linked worktree's own files
Through `--worktree-of`, `edit-hook` SHALL check the linked span and each caller against the edited checkout's bytes, as `same`, `moved`, `changed`, `ambiguous` or `missing`. It SHALL print a rule only when its span is `same` or `moved` with the edit inside it, show callers with local path and line, and never print the primary's handles.

Evidence: tests/mcp.rs::a_linked_worktree_gets_advice_checked_against_its_own_files

#### Scenario: A caller moved in the worktree
- **WHEN** a linked worktree's caller file has one line inserted above the call, and an edit inside the linked function is piped to the worktree hook
- **THEN** the rule is printed and that caller is `moved` with its line in the worktree

#### Scenario: A caller changed in the worktree
- **WHEN** the call site's bytes differ in the worktree
- **THEN** the caller is printed as `changed` with no line

#### Scenario: The linked span changed in the worktree
- **WHEN** the linked function's bytes differ in the worktree
- **THEN** the hook prints nothing and exits 0

#### Scenario: A checkout of another repository
- **WHEN** the edited file is in a clone with a different Git common directory
- **THEN** the hook prints nothing and exits 0
