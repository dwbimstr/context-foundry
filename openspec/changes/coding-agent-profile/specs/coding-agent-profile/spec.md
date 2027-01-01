## ADDED Requirements

### Requirement: The coding-agent profile is small and fixed
`--profile coding-agent` SHALL serve `find_decisions`, `context` and, unless memory is read-only, `record_decision`, with instructions that name no other tool. Tools and instructions together SHALL take at most 300 o200k tokens and keep the same bytes for the whole session. The default catalog SHALL not change.

Evidence: src/mcp/coding_agent.rs · tests/coding_agent.rs

#### Scenario: A profile session starts
- **WHEN** a client connects with the profile and lists the tools before and after calling them
- **THEN** both lists are byte-identical and, with the instructions, at most 300 tokens

#### Scenario: One shared owner
- **WHEN** a shared owner serves `/mcp/coding-agent`
- **THEN** a client at `/mcp` still gets the default tools and instructions

### Requirement: A rule arrives with the code it governs
`agent-hook` SHALL name, in at most 300 bytes, a current rule linked to code the agent was just shown by Read or Grep, or is about to change, including a change inside a function that calls it. Code without a rule SHALL produce no output. The hook SHALL never refuse a tool call.

Evidence: src/agent_hook.rs · src/mcp/hook.rs · tests/coding_agent.rs

#### Scenario: Code without a rule
- **WHEN** the agent reads or edits a file no rule reaches
- **THEN** the hook prints nothing and exits 0

#### Scenario: The code moved or changed
- **WHEN** the linked code moved in its file, or its bytes changed
- **THEN** the rule is still named, labelled `moved` or `code changed, recheck`

#### Scenario: Foundry cannot answer
- **WHEN** the owner is stopped, the event is malformed or the installed binary does not know the command
- **THEN** the tool call proceeds

### Requirement: A rule is not repeated
Within one chat or subagent, `agent-hook` SHALL name a rule once on a read and once more at the first edit. It SHALL name it again after the rule's text or its set of callers changes, and after the session is compacted, cleared or resumed.

Evidence: src/mcp/hook.rs · tests/coding_agent.rs

#### Scenario: The rule is replaced
- **WHEN** a newer decision supersedes one already shown
- **THEN** the next read or edit of that code names the newer decision

### Requirement: Decisions are found by the code they govern
The profile's `find_decisions` SHALL list rules linked to `symbol`, then to `path`, then text matches, and SHALL name every linked rule's ID even when text is cut. Weaker matches SHALL be listed apart as `possible`, at most three.

Evidence: src/task_context/coding.rs · tests/coding_agent.rs

#### Scenario: More rules than fit
- **WHEN** linked rules alone exceed the reply limit
- **THEN** the reply lists the ID of each one it leaves out and no text match takes their place

### Requirement: A source link can be written as path and symbol
Wherever a notebook write accepts a source link, `path::symbol` SHALL resolve to that definition and be stored as an ordinary handle. A name with no match or several SHALL save nothing and list the candidates.

Evidence: src/task_context/coding.rs · tests/coding_agent.rs

#### Scenario: An overloaded name
- **WHEN** a link names a symbol the file defines twice
- **THEN** the write is refused with each candidate's qualified name and line

### Requirement: Context is handles first
The profile's `context` SHALL return signatures, callers and handles in under 24,000 bytes. A handle as the query SHALL return that source. Default retrieval ranking SHALL not change.

Evidence: src/mcp/coding_agent.rs · tests/coding_agent.rs

#### Scenario: A handle as the query
- **WHEN** the query is a handle an earlier reply returned
- **THEN** the reply is that definition's exact source
