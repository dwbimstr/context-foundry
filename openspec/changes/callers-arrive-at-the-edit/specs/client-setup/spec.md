# Spec Delta: client-setup

## ADDED Requirements

### Requirement: Connect prints the edit hook for Claude Code
`foundry connect --host claude-code` SHALL print a settings block that runs `foundry edit-hook` before the host's file-edit tools and no others, beside the session hook's block. It SHALL NOT write the block into any settings file.

Evidence: planned, `tests/cli.rs` (task 2.3). Not built.

#### Scenario: A project connects Claude Code
- **WHEN** `foundry connect --host claude-code` runs for a store
- **THEN** its output holds a hook block whose matcher names the edit tools only, and no settings file on disk has changed
