# Spec Delta: client-setup

## ADDED Requirements

### Requirement: Connect prints the edit hook for Claude Code
`foundry connect --host claude-code` with a shared connection SHALL print a settings block that runs `foundry edit-hook` before the host's file-edit tools and no others, in a command that exits 0 even when the binary does not know `edit-hook`. It SHALL NOT write the block into any settings file.

Evidence: `tests/mcp.rs`, `connect_prints_the_edit_hook_for_claude_code_with_a_shared_connection`.

#### Scenario: A project connects Claude Code
- **WHEN** `foundry connect --host claude-code` runs for a store with `--http-port` and `--token-env`
- **THEN** its output holds a hook block whose matcher names the edit tools only, and no settings file on disk has changed
