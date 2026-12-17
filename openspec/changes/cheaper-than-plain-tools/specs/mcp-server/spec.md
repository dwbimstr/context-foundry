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

### Requirement: One find call returns a definition's card
When `--tools` names it, `find` SHALL answer a query with one card: the exact definition of a name in the query with its code, then `caller`, `test`, `rule` and `also` lines, each with `path:line`. A comment, a same-line string or an import line SHALL NOT make a unit a caller.

Evidence: src/store/find.rs `Engine::find` · src/response.rs `pack_find` · tests/mcp.rs::one_find_call_returns_the_definition_its_callers_tests_and_rules

#### Scenario: A named function
- **WHEN** a client calls `find` with the name of a function that two functions and one test call and one comment mentions
- **THEN** the card has the `def` line with its path and lines, its body, two `caller` lines and one `test` line, and the comment is an `also` line, not a `caller`

#### Scenario: A definition larger than the budget
- **WHEN** the body does not fit the request's token budget
- **THEN** the card shows the body's first lines with the count of the rest and keeps the caller lines

#### Scenario: An identifier no definition carries as written
- **WHEN** the query is one identifier that only a macro declares
- **THEN** the card lists the units that mention it as `use` lines and has no `def` line

#### Scenario: Nothing defines the words
- **WHEN** no definition matches the query
- **THEN** the card has no `def` line and lists the hits as `also` lines

### Requirement: The card lists ownership lines that name the path
`rule` lines SHALL be the lines of `CODEOWNERS` and `triagebot.toml` that name the definition's path or an ancestor directory literally, most specific first, then the nearest ancestor `OWNERS` file's lines. A query that is an indexed path SHALL return that path's `rule` lines.

Evidence: src/store/find.rs `path_rules` · tests/mcp.rs::one_find_call_returns_the_definition_its_callers_tests_and_rules

#### Scenario: A code owners line
- **WHEN** `CODEOWNERS` has a line for the definition's directory
- **THEN** the card has a `rule` line with that file, its line number and its text

#### Scenario: A glob pattern
- **WHEN** an ownership line reaches the path only through a glob such as `*.rs`
- **THEN** the card has no `rule` line for it

#### Scenario: A directory query
- **WHEN** a client calls `find` with an indexed directory path
- **THEN** the card holds the `rule` lines that name that directory or an ancestor and no `def` line

### Requirement: A linked notebook rule follows the card
With `--experimental-task-context`, a notebook rule linked to the code a card delivers SHALL follow the card as a `gov:` line, as on a source read.

Evidence: src/mcp/tools.rs `find` · tests/task_context.rs::a_find_card_carries_the_rule_linked_to_its_definition

#### Scenario: A rule linked to the definition
- **WHEN** a notebook rule is linked to the definition's bytes and the server runs with `--experimental-task-context`
- **THEN** a `gov:` line with that rule follows the card, and none does without the flag

### Requirement: find is offered only when named
The default catalog SHALL NOT list `find`. A server launched with `--tools find` SHALL list it alone, marked to load up front, with instructions that name `find` and no other tool.

Evidence: src/mcp/tools.rs `FoundryMcp::for_session` · tests/mcp.rs::one_find_call_returns_the_definition_its_callers_tests_and_rules

#### Scenario: The default catalog
- **WHEN** a client calls `tools/list` on a server launched without `--tools`
- **THEN** no tool is named `find`


### Requirement: A card states its scope and whether its caller list is complete
Every `find` card SHALL carry a `scope:` line naming the relation and the files searched, ending in `complete:true` or `complete:false` with the reason. It SHALL say `complete:true` only where the competence table says Foundry would have seen a caller.

Evidence: src/store/find.rs `Scope` · tests/mcp.rs::a_find_card_certifies_only_what_it_would_have_seen · scripts/cheaper/certified_check.py

#### Scenario: Every caller writes the name
- **WHEN** a Rust function's callers all write its name in walked files and each is listed
- **THEN** the scope line ends in `complete:true`

#### Scenario: No caller
- **WHEN** no walked file writes a Rust function's name outside its definition
- **THEN** the card says so and its scope line ends in `complete:true`

#### Scenario: A macro can build the name
- **WHEN** a joining group in a Rust source writes every piece of the name, or a user of its macro writes the missing ones, or macro arguments side by side spell it
- **THEN** the scope line ends in `complete:false` and names that place

#### Scenario: A joining macro nobody uses for the name
- **WHEN** a joining group could spell the name and no user of its macro writes the missing pieces
- **THEN** the group does not make the scope line `complete:false`

#### Scenario: A language without a row
- **WHEN** the definition's language has no row in the competence table
- **THEN** the scope line ends in `complete:false`
