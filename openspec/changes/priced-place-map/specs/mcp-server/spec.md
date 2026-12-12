# Spec Delta: mcp-server

## ADDED Requirements

### Requirement: A launch can serve a place map in its instructions
With a launch option, the server instructions SHALL include a place map whose bytes are identical on every launch of an unchanged store. Without the option the instructions SHALL be unchanged.

Evidence: proposed; not built.

#### Scenario: Two launches of one store
- **WHEN** the same store is launched twice with the option
- **THEN** the two sets of instructions are byte-identical

#### Scenario: The option is absent
- **WHEN** the server is launched without the option
- **THEN** the instructions hold no map
