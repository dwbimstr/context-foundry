# Spec Delta: mcp-server

## ADDED Requirements

### Requirement: A small catalog can be chosen at launch
With `--tools NAME[,NAME]`, `tools/list` SHALL return only the named tools. The owner MUST refuse to start when the flag names no tool, more than two, one twice, or one that the other launch flags do not offer.

Evidence: src/mcp/tools.rs `FoundryMcp::small_catalog` · tests/mcp.rs::a_small_catalog_offers_only_the_named_tools_loaded_up_front

#### Scenario: Two tools
- **WHEN** a client calls `tools/list` on a server launched with `--tools search,context`
- **THEN** the names are exactly `context` and `search`, with the schemas they have in the default catalog, and the `search` description does not point at `retrieve`

#### Scenario: A tool outside the small catalog
- **WHEN** a client of that server calls `retrieve`
- **THEN** the call is refused as an unknown tool

#### Scenario: Three tools
- **WHEN** the owner is launched with `--tools search,context,retrieve`
- **THEN** it exits with `invalid_argument` before opening the store

#### Scenario: A tool another flag removed
- **WHEN** the owner is launched with `--no-memory --tools memory`
- **THEN** it exits with `invalid_argument`

### Requirement: A small catalog asks the host to load it up front
Each tool of a `--tools` catalog SHALL carry `_meta` with `anthropic/alwaysLoad` set to `true`. No tool of a catalog launched without `--tools` SHALL carry `_meta`.

Evidence: src/mcp/tools.rs `FoundryMcp::for_session` · tests/mcp.rs::a_small_catalog_offers_only_the_named_tools_loaded_up_front · docs/validation.md `A small catalog loaded up front` (ten chats, no tool-loading call)

#### Scenario: A host that defers tool schemas
- **WHEN** Claude Code 2.1.340 starts a chat against a server launched with `--tools search,context`
- **THEN** its first Foundry call is not preceded by a tool-loading call

#### Scenario: The default catalog
- **WHEN** a client calls `tools/list` on a server launched without `--tools`
- **THEN** no tool has a `_meta` field

### Requirement: Small-catalog instructions name only offered tools
With `--tools`, the `initialize` instructions SHALL name no tool that the catalog does not offer.

Evidence: src/mcp.rs `small_catalog_instructions` · tests/mcp.rs::a_small_catalog_offers_only_the_named_tools_loaded_up_front

#### Scenario: Search and context
- **WHEN** a client initializes against a server launched with `--tools search,context`
- **THEN** the instructions name `search` and `context` and do not name `retrieve`

#### Scenario: Search alone
- **WHEN** a client initializes against a server launched with `--tools search`
- **THEN** the instructions name `search` and name neither `context` nor `retrieve`
