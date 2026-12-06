# Spec Delta: client-setup

## MODIFIED Requirements

### Requirement: The shared route never writes the notebook
`task-context` through `--shared-owner` or `--worktree-of` MUST accept only the reading operations `list`, `render`, `find_decisions`, `peek`, `inspect`, `change_brief`, `review_brief`, `decision_card` and `recheck_card`, and refuse any other with a message containing `read operations only`.

Evidence: src/cli.rs `shared_read` · tests/task_context.rs::a_reconfirmed_link_is_fresh_everywhere_and_leaves_the_entry_untouched; tests/task_context.rs::a_decision_card_is_taken_only_on_the_command_line

#### Scenario: A write is attempted through the shared route
- **WHEN** an operator pipes a `reconfirm_link` request to `foundry --store DIR --shared-owner task-context`
- **THEN** the command fails and the error contains `read operations only`

#### Scenario: A card is requested through the shared route
- **WHEN** an operator pipes a `decision_card` request to `foundry --store DIR --shared-owner task-context` while the shared server holds the store
- **THEN** the card is printed from the running server and the command does not fail with `store_busy`

#### Scenario: An export is requested through the shared route
- **WHEN** an operator pipes an `export` request to `foundry --store DIR --shared-owner task-context`
- **THEN** the command fails and the error contains `read operations only`

#### Scenario: A held card is rechecked through the shared route
- **WHEN** an operator pipes a `recheck_card` request to `foundry --store DIR --shared-owner task-context` while the shared server holds the store
- **THEN** the per-member states are printed from the running server and the command does not fail with `store_busy`
