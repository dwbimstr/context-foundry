# Spec Delta: cited-retrieval

## MODIFIED Requirements

### Requirement: Exact definitions rank before other matches
`search`, and `context` which uses the same ranking, SHALL list definitions whose name equals an identifier in the query before all other matches, and then text matches by score. Under prose selection only a name with exactly one definition is placed first.

Evidence: src/store/lexical.rs `Engine::collect_two_tier` · tests/core.rs (exact-definition and plain-sentence search tests), tests/economics.rs (search hit-1 test)

#### Scenario: A definition outranks its call sites
- **WHEN** a caller searches for a function name that is defined once and called in several other places
- **THEN** the first hit is the definition, labelled with its kind and name

#### Scenario: A plain sentence that shares a word with many definitions
- **WHEN** a caller searches for a plain sentence, many functions are named after one of its words and one function's comment holds the whole sentence
- **THEN** that function is listed before the functions named after the word

### Requirement: A plain-language question without an identifier uses prose selection
With `--experimental-behavior-context` on (the default), a `context` or `search` query SHALL use prose selection when it has no anchor, has at least three words of letters only (hyphens and a trailing `?.,:` allowed) and does not begin with `where`, `find`, `locate`, `show` or `who`. For `context`, the strategy and policy conditions still apply.

Evidence: src/store.rs `prose_query` · tests/core.rs (prose and plain-sentence search tests)

#### Scenario: A question that starts with find
- **WHEN** a caller asks `find read` with the flag on and then with the flag off
- **THEN** the two responses are identical

#### Scenario: The graph strategy
- **WHEN** a plain-language `context` query is run with `--strategy graph` with the flag on and then off
- **THEN** the two responses are identical

#### Scenario: A learned policy under auto
- **WHEN** a plain-language `context` query runs under `auto` with a learned retrieval policy configured
- **THEN** prose selection is off

#### Scenario: A search for a sentence
- **WHEN** a caller runs `search` with a five-word plain sentence with the flag on and then off
- **THEN** the first answer ranks units by how many of the sentence's words they hold and the second is today's answer

### Requirement: Behavioral support and prose selection can be turned off
`--experimental-behavior-context=false` on `foundry context`, `foundry search` or `foundry mcp` SHALL turn off behavioral support and prose selection, so the query gets the ordinary answer. Both are also off for a read that uses a semantic candidate window (see semantic-retrieval).

Evidence: src/cli.rs `Command::Context`, `Command::Search`; src/adapter_cli.rs `AdapterCommand::Mcp` · tests/mcp.rs (lexical behavior opt-out test, which covers `search` on the command line and over MCP)

#### Scenario: Opting out of behavioral support
- **WHEN** a caller runs `foundry context --experimental-behavior-context=false "How does Session retry requests?"` on a store where `Session` has a `retry` method
- **THEN** the response does not contain the `fn Session::retry` item that the default answer contains

## ADDED Requirements

### Requirement: A capitalized ordinary word does not turn prose selection off in search
In a `search` query that otherwise qualifies for prose selection, a capitalized word that is not marked with backticks and is not identifier-shaped SHALL be read as a word and not as an anchor. A behavior question and a word after `call`, `invoke`, `named`, `symbol`, `function` or `method` keep the anchor. `context` keeps the anchor.

Evidence: src/store.rs `ordinary_capitalized_word` · tests/core.rs (capitalized ordinary word test)

#### Scenario: A sentence that names a common type in passing
- **WHEN** a caller searches for `registers a Decoder for a format`, many types are named `Decoder` and one function's comment holds that sentence
- **THEN** the first hit is that function

#### Scenario: A marked name keeps its anchor
- **WHEN** a caller searches for ``registers a `Decoder` for a format``
- **THEN** the response is the anchored answer

#### Scenario: A behavior question keeps its anchor
- **WHEN** a caller searches for `How does Decoder step through input?` with the flag on and then off
- **THEN** the two responses are identical

#### Scenario: Context is not changed
- **WHEN** a caller asks `context` for `registers a Decoder for a format` with the flag on and then off
- **THEN** the two responses are identical, because the frozen G2 set holds no such question and cannot pass the rule

### Requirement: A Go method is qualified by its receiver type
A Go method's definition SHALL carry its receiver's type name as its qualifier, without the pointer mark or type parameters, and its label SHALL read `method Type.name`. A store indexed before search schema 10 SHALL need `repair-index` once.

Evidence: src/syntax.rs `go_receiver_type` · tests/syntax.rs::a_go_method_carries_its_receiver_type

#### Scenario: Two languages define the same method name
- **WHEN** a Go method `Before` on `Pos` and two Rust enum variants named `Before` are indexed and a caller searches for `` `Pos.Before` ``
- **THEN** the first hit is the Go method on `Pos`
