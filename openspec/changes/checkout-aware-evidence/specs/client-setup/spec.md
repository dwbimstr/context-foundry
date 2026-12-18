## MODIFIED Requirements

### Requirement: A linked Git worktree can read the main checkout's notebook
With `--worktree-of MAIN_STORE`, `doctor`, `status`, `task-context` and `edit-hook` SHALL be answered by the named store's advertised server, only when the current directory and that server's project root share one Git common directory. Any other command, or `--store` given as well, MUST be refused.

Evidence: src/cli.rs `shared_read`, src/shared_owner.rs `git_common` · tests/mcp.rs::a_linked_worktree_gets_advice_checked_against_its_own_files

#### Scenario: A worktree of the same repository
- **WHEN** an operator in a linked worktree pipes a `render` request to `foundry --worktree-of MAIN_STORE task-context`
- **THEN** the main checkout's notebook is printed

#### Scenario: An unrelated checkout
- **WHEN** the same command is run from a checkout of a different repository
- **THEN** the command fails and says the Git common directories differ

#### Scenario: A source read through the worktree route
- **WHEN** an operator runs `foundry --worktree-of MAIN_STORE search QUERY`
- **THEN** the command fails and tells the operator to use the checkout's own store for source reads

#### Scenario: The edit hook in a linked worktree
- **WHEN** a linked worktree's hook pipes an edit event to `foundry --worktree-of MAIN_STORE edit-hook`
- **THEN** the advice is checked against that worktree's files, and an edit in a checkout of another repository prints nothing
