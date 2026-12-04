# decision-recall Specification

## Purpose
Decision recall lets an operator or an agent find a decision the team already saved, starting from a plain question or a proposed change, and see which other work depends on it. Decisions are attributed entries in task notebooks (saved task records, which replies call features); a source link on an entry is fresh while the indexed file still has the content the link was made against. Every answer quotes saved words with their author and position, holds back a rule whose link is not fresh, and asks a question instead of guessing. A proposal or a connection review records what a person chose and never changes a decision. History and rationale: [003 agent retrieval context](../../../specs/003-agent-retrieval-context/spec.md), [shared source review contract](../../../specs/003-agent-retrieval-context/contracts/shared-source-review.md), [indirect change impact contract](../../../specs/003-agent-retrieval-context/contracts/indirect-change-impact.md), [008 scoped durable memory](../../../specs/008-scoped-durable-memory/spec.md).

## Requirements

### Requirement: Decision recall is reached through task_context
The system SHALL serve every decision-recall operation as a JSON command of `task_context`: the `foundry task-context` CLI command, which reads one request on standard input, and the `task_context` MCP tool, which is listed only when the server runs with `--experimental-task-context`.

Evidence: src/cli.rs `Command::TaskContext`, src/mcp/tools.rs `task_context` · tests/task_context.rs::experimental_mcp_tool_is_opt_in_and_matches_cli_state

#### Scenario: The MCP tool is absent without the flag
- **WHEN** an MCP client lists tools on a server launched without `--experimental-task-context`
- **THEN** the catalog contains no `task_context` tool

#### Scenario: The operations are commands of one tool
- **WHEN** a client calls `task_context` with `{"op":"find_decisions","text":"..."}` on a server launched with the flag
- **THEN** the call returns a JSON reply with a `candidates` list

### Requirement: A request for another workspace is refused
Every decision-recall request MUST name the workspace the store is bound to; a request with any other workspace id SHALL be refused with a wrong-workspace error.

Evidence: src/task_context.rs `Engine::task_context` · tests/task_context.rs::later_note_finds_two_promises_and_reviews_only_the_connection

#### Scenario: A lookup with a foreign workspace id
- **WHEN** a caller sends `find_decisions` with a workspace id that is not the store's
- **THEN** the call fails with a wrong-workspace error and returns no candidates

### Requirement: Workspace lookup of a saved decision by its wording
`find_decisions` with a `text` question SHALL search the workspace's notebooks and return at most two `candidates`, each quoting saved words with their notebook, entry, author, source label and byte offsets, plus a `matching` count of the passages that qualified.

Evidence: src/task_context/connections.rs `Engine::find_decisions`, `Suggestions::result` · tests/task_context.rs::later_note_finds_two_promises_and_reviews_only_the_connection and ::experimental_mcp_tool_is_opt_in_and_matches_cli_state

#### Scenario: A question finds the saved decision
- **WHEN** a notebook holds the decision "Keep the retry limit at three." and a caller sends `find_decisions` with "Should the retry limit change when a request expires?"
- **THEN** the first candidate names that decision's entry id

#### Scenario: The quote is the saved bytes
- **WHEN** a candidate is returned for a passage of a policy text that was saved with `capture` from an indexed file
- **THEN** its `quote` equals the original text between its `offset` and `end`, and its source links are reported as `fresh`

#### Scenario: An unrelated question finds nothing
- **WHEN** a caller asks with words that no saved entry shares
- **THEN** `candidates` is empty and `matching` is 0

### Requirement: Lookup input is workspace-scoped and bounded
`find_decisions` SHALL refuse a request that carries a `task_id`, a `text` that is blank or over 4,096 bytes, a `feature_title` that is null, blank or over 1,024 bytes, and any command field other than `op`, `text`, `feature_title` and `core_only`.

Evidence: src/task_context.rs `parse`, `text` · tests/task_context.rs::experimental_mcp_tool_is_opt_in_and_matches_cli_state (field list in the published schema only); the engine refusals: no test found

#### Scenario: A lookup that names a notebook
- **WHEN** a caller sends `find_decisions` together with a `task_id`
- **THEN** the call fails with an invalid-argument error saying workspace discovery omits task_id

#### Scenario: The published schema allows four fields
- **WHEN** an MCP client reads the `task_context` input schema
- **THEN** the `find_decisions` rule permits only `op`, `text`, `feature_title` and `core_only`

### Requirement: Only current, selected entries can be candidates
A workspace lookup SHALL offer only entries that are selected in their notebook's view and not superseded, and SHALL label each candidate's `kind` as `decision`, `explicit_promise`, `indexed_passage` or `attributed_account`.

Evidence: src/task_context/connections.rs `prior_kind`, `Suggestions::collect` · tests/task_context.rs::later_note_finds_two_promises_and_reviews_only_the_connection; src/task_context/connections/semantic_decisions.rs::tests::repeated_words_offer_one_different_decision

#### Scenario: A superseded decision is not offered
- **WHEN** a decision was replaced by a later decision that supersedes it and a caller asks a question both would match
- **THEN** only the replacing decision can appear among the candidates

#### Scenario: Kinds tell a decision from an account
- **WHEN** a question matches a saved decision and a meeting note saved with `capture` that has no source link
- **THEN** the decision's candidate has kind `decision` and the note's has kind `attributed_account`

#### Scenario: Requirements and indexed captures have their own kinds
- **WHEN** a requirement or constraint matches, or a captured original that links to indexed source matches
- **THEN** the candidate's kind is `explicit_promise` or `indexed_passage` respectively

### Requirement: Proposals are never a source of decisions
A saved proposal (a change request recorded with `propose_change`) SHALL NOT be offered as a lookup candidate, ranked as a semantic lead or listed as a dependent of a decision.

Evidence: src/task_context/connections.rs `Suggestions::workspace`, src/task_context/connections/dependents.rs `Task::decision_uses`, src/task_context/connections/semantic_decisions.rs `Engine::semantic_decision_leads` · no test found

#### Scenario: A proposal repeats a decision's words
- **WHEN** a proposal's text shares its wording with a saved decision and a caller sends `find_decisions` with that wording
- **THEN** the decision can be a candidate and the proposal is not

### Requirement: A candidate must share enough of the question
A passage SHALL become a workspace-lookup candidate only when it shares at least two distinct word stems with the question and also shares three or more, or at least half of the question's informative words, or two adjacent question words in the same order.

Evidence: src/task_context/connections/discovery.rs `DecisionDiscovery::admits` · tests/task_context.rs::first_encounter_follows_only_current_declared_reasons_and_separates_loose_wording

#### Scenario: Loose wording does not produce a decision
- **WHEN** a long question shares only two scattered words with a saved decision
- **THEN** `candidates` is empty

#### Scenario: A short exact phrase is enough
- **WHEN** a caller asks with two words that also appear in a saved decision and make up the whole question
- **THEN** that decision is returned as a candidate

#### Scenario: What counts as a word and a passage
- **WHEN** the question is compared with a saved entry
- **THEN** words are compared by their English stem, words under three letters and common filler words are ignored, and the matched passage is one sentence or two neighbouring sentences of at most 512 bytes in one paragraph

### Requirement: A short decision is delivered whole and a long one is marked partial
A lookup candidate SHALL quote a decision of at most 512 bytes in full; for a longer decision it SHALL quote only the matched passage at exact byte offsets and add `original_bytes` and `quote_complete: false`.

Evidence: src/task_context/connections.rs `decision_citation` · tests/task_context.rs::ordinary_discovery_delivers_short_conditions_and_marks_long_excerpts

#### Scenario: The approval condition travels with the matched sentence
- **WHEN** a two-sentence decision under 512 bytes matches the question in its first sentence only
- **THEN** the candidate's `quote` is the whole decision, with or without a `feature_title`

#### Scenario: A long decision is quoted in part
- **WHEN** a decision longer than 512 bytes matches the question
- **THEN** the candidate quotes at most 512 bytes at the reported offsets, reports `quote_complete` as false and gives the full size in `original_bytes`

### Requirement: The lookup asks instead of choosing
In a workspace lookup, `clarification` SHALL be a question when two candidates are returned, and when none is returned but some passage shared at least two word stems with the question.

Evidence: src/task_context/connections.rs `Suggestions::result` · tests/task_context.rs::later_note_finds_two_promises_and_reviews_only_the_connection and ::first_encounter_follows_only_current_declared_reasons_and_separates_loose_wording

#### Scenario: Two matching passages
- **WHEN** a question matches a captured policy passage and a separate saved decision
- **THEN** both are returned, `matching` is 2 and `clarification` asks which passage is meant

#### Scenario: Too little shared wording
- **WHEN** a question shares two scattered words with a decision but does not qualify it
- **THEN** `candidates` is empty and `clarification` asks which feature or rule the caller means

### Requirement: A miss asks where the decision was saved
When a workspace lookup finds no qualifying passage, the workspace holds a current decision and no clarification applies, the reply SHALL add a `recovery_question` asking for the name of the feature where the decision was saved.

Evidence: src/task_context/connections.rs `Suggestions::result` · tests/task_context.rs::named_feature_recovers_decisions_when_the_operator_remembers_only_the_title and ::a_rule_withheld_for_its_link_is_named_without_its_text

#### Scenario: Nothing matches in a workspace that has decisions
- **WHEN** a caller asks a question no saved entry shares words with, in a workspace that holds a current decision
- **THEN** `candidates` is empty and `recovery_question` is present

### Requirement: An entry whose source link is not fresh is never quoted
A lookup SHALL NOT quote an entry that has a source link that is not fresh, and SHALL count each such entry it reached in `stale_omitted`.

Evidence: src/task_context/connections.rs `Suggestions::collect`, src/task_context.rs `source_links` · tests/task_context.rs::a_rule_withheld_for_its_link_is_named_without_its_text

#### Scenario: An edit to the linked file removes the rule from the candidates
- **WHEN** a decision links to a source file, that file is indexed again with different content, and a caller asks the question that used to find the decision
- **THEN** `candidates` does not contain the decision and `stale_omitted` is 1

#### Scenario: Fresh links omit nothing
- **WHEN** the same question is asked while the linked file is unchanged
- **THEN** the decision is a candidate and `stale_omitted` is 0

### Requirement: A matching rule held back for its link is named without its text
When a decision, requirement or constraint would have qualified but has a link that is not fresh, the lookup SHALL name it in `withheld` by notebook id, title, entry id, kind and link states, without its text; the list holds at most four rules, strongest match first.

Evidence: src/task_context/connections.rs `withhold`, `withheld_list` · tests/task_context.rs::a_rule_withheld_for_its_link_is_named_without_its_text

#### Scenario: A moved rule is named, not quoted
- **WHEN** the file a decision links to gains a line above the linked bytes and a caller asks the question that matches the decision
- **THEN** `withheld` names the decision's notebook and entry with its link's state (defined in rule-code-links), and the decision's words appear nowhere in the reply

#### Scenario: A weak match is not named
- **WHEN** a question shares too little with a stale-linked rule to have made it a candidate
- **THEN** `stale_omitted` counts it and the reply has no `withheld` key

#### Scenario: Nothing withheld leaves no key
- **WHEN** every matching entry has fresh links
- **THEN** the reply has no `withheld` key

#### Scenario: More than four withheld rules
- **WHEN** five stale-linked decisions qualify for one question
- **THEN** `withheld` names the four strongest matches in rank order

#### Scenario: A rule reached two ways is named once
- **WHEN** a stale-linked decision matches the question by its own wording and through another notebook's declared reason
- **THEN** `withheld` lists it once

### Requirement: A withheld match explains itself instead of asking where to look
When no candidate qualifies and a rule is withheld, `clarification` SHALL say a matching rule was withheld and name `reconfirm_link`, and the reply SHALL NOT add a `recovery_question`.

Evidence: src/task_context/connections.rs `Suggestions::result` · tests/task_context.rs::a_rule_withheld_for_its_link_is_named_without_its_text

#### Scenario: The only match is withheld
- **WHEN** the one decision matching a question has a link that is not fresh
- **THEN** `clarification` mentions that a rule was withheld and names `reconfirm_link`, and `recovery_question` is absent

#### Scenario: A candidate beside a withheld rule
- **WHEN** one entry qualifies as a candidate and another matching rule is withheld
- **THEN** the candidate is returned, `withheld` names the other rule and `clarification` is null

### Requirement: Wording a person confirmed finds its decision
When a decision has an active source citation that records the operator's own wording, a lookup whose question equals that wording, ignoring case and surrounding spaces, SHALL return the decision with `confirmed_wording` naming who confirmed it and against which original.

Evidence: src/task_context/connections/source_review.rs `Task::decision_wording` · tests/task_context.rs::follow_up_pages_only_matching_features_and_preserves_wording_provenance

#### Scenario: The team's phrase recovers the rule
- **WHEN** a citation on the decision "Use the brass lever." records the wording "Which moonbeam needs a ribbon?" and a caller sends `find_decisions` with exactly that question and `core_only: true`
- **THEN** the candidate quotes "Use the brass lever." and `confirmed_wording.confirmed_by` names the person who recorded the citation

#### Scenario: The phrase also works inside a named feature
- **WHEN** the same question is sent with that notebook's `feature_title`
- **THEN** the candidate carries the same `confirmed_wording`

### Requirement: Another notebook's declared reason can lead to the decision
When a requirement or constraint that declares `relies_on` a decision in another notebook matches the question, a workspace lookup SHALL offer that decision with `via_requirement` quoting the declaring passage, its attribution and its reference.

Evidence: src/task_context/connections/discovery.rs `DecisionDiscovery::follow` · tests/task_context.rs::first_encounter_follows_only_current_declared_reasons_and_separates_loose_wording

#### Scenario: A question in the dependent feature's words reaches the rule
- **WHEN** a requirement in notebook B declares it relies on a decision in notebook A, and a caller asks a question that matches the requirement's wording but not the decision's
- **THEN** the candidate is the decision from notebook A, and `via_requirement` quotes the requirement from notebook B

#### Scenario: Both quotes can be read back
- **WHEN** a caller sends `peek` with the notebook, entry, offset and length of the decision or of its `via_requirement`
- **THEN** the returned text equals the quote

### Requirement: A declared route needs a current decision and is bounded
A declared route SHALL be followed only while the decision is current and still has the identity the declaration recorded; at most eight declarations are followed per lookup and the rest are counted in `unchecked_declarations`.

Evidence: src/task_context/connections/discovery.rs `DecisionDiscovery::consider`, `DecisionDiscovery::follow` · tests/task_context.rs::first_encounter_follows_only_current_declared_reasons_and_separates_loose_wording

#### Scenario: Nine declarations of one decision
- **WHEN** nine requirements declare they rely on the same decision and all match the question
- **THEN** one candidate is returned for that decision, `matching` is 1 and `unchecked_declarations` is 1

#### Scenario: A recreated decision is not reached through an old declaration
- **WHEN** the notebook holding the decision is forgotten and a decision with the same id and words is saved again
- **THEN** the earlier declaration no longer leads a lookup to it

### Requirement: Candidates say whether their cited originals changed
Each `find_decisions` candidate SHALL carry `directly_cited_originals`, set to `needs_review` when an original text it cites was revised, replaced or removed and to `current` otherwise; a lookup with `feature_title` also adds `changed_support`. Source-review defines these fields.

Evidence: src/task_context/connections/source_review.rs `mark_cited_originals` · tests/task_context.rs::first_encounter_follows_only_current_declared_reasons_and_separates_loose_wording

#### Scenario: A corrected original flags the decision
- **WHEN** a decision cites a passage of captured minutes and those minutes are later corrected by a superseding capture
- **THEN** the decision's candidate reports `directly_cited_originals: "needs_review"`

#### Scenario: The titled lookup shows what changed
- **WHEN** the same question is sent with the decision's `feature_title`
- **THEN** `changed_support` quotes the originally cited words and the text now at that position

### Requirement: Naming the feature lists its current decisions
`find_decisions` with a `feature_title` equal to exactly one notebook's title, ignoring case and surrounding spaces, SHALL return `basis: "operator_named_feature"` and up to two of that notebook's current, selected decisions, with no minimum shared wording.

Evidence: src/task_context/connections/discovery.rs `in_named_feature` · tests/task_context.rs::named_feature_recovers_decisions_when_the_operator_remembers_only_the_title

#### Scenario: The operator remembers only the title
- **WHEN** a caller sends a question that shares no words with any decision, plus the exact title of a notebook holding one current decision, one superseded decision, one deselected decision and one requirement
- **THEN** the single candidate is the current decision and `clarification` asks the caller to confirm it

#### Scenario: A named feature with more than two decisions
- **WHEN** the named notebook holds three current decisions
- **THEN** two candidates are returned

### Requirement: A named feature's stale-linked decisions are named, not quoted
In a lookup with `feature_title`, a decision that has a link that is not fresh SHALL be counted in `stale_omitted` and named in `withheld` without its text, whatever its wording.

Evidence: src/task_context/connections/discovery.rs `in_named_feature` · tests/task_context.rs::a_rule_withheld_for_its_link_is_named_without_its_text

#### Scenario: Every decision of the named feature is stale
- **WHEN** all six decisions of the named notebook link to a file that changed
- **THEN** `candidates` is empty, `stale_omitted` is 6, `withheld` names four of them and `clarification` says a decision was withheld

### Requirement: A title fragment offers titles, never decision text
When `feature_title` equals no title but its words appear as whole consecutive words in notebook titles, the reply SHALL return no candidates, the number of such notebooks in `matching_feature_titles` and up to three distinct titles in `feature_title_options`.

Evidence: src/task_context/connections/discovery.rs `in_named_feature`, `title_words` · tests/task_context.rs::named_feature_recovers_decisions_when_the_operator_remembers_only_the_title

#### Scenario: Part of a title returns the full title to choose
- **WHEN** a caller sends `feature_title: "RETRY policy"` and one notebook is titled "Repair a retry policy"
- **THEN** `candidates` is empty, `feature_title_options` is `["Repair a retry policy"]` and the reply contains none of that notebook's decision text

#### Scenario: Several features share the fragment
- **WHEN** four notebook titles contain the fragment
- **THEN** `matching_feature_titles` is 4, three titles are offered and no unrelated title is shown

#### Scenario: A fragment that is not whole title words
- **WHEN** the fragment is part of a word, has the title's words out of order, or has no word of three or more letters that is not a filler word
- **THEN** no titles are offered and `candidates` is empty

### Requirement: A title shared by several notebooks is not resolved by guessing
When two or more notebooks have exactly the given `feature_title`, the reply SHALL return no candidates and a `clarification` asking for words from the decision itself.

Evidence: src/task_context/connections/discovery.rs `in_named_feature` · tests/task_context.rs::named_feature_recovers_decisions_when_the_operator_remembers_only_the_title

#### Scenario: Duplicate titles
- **WHEN** a second notebook is created with the same title and the caller repeats the titled lookup
- **THEN** `candidates` is empty

### Requirement: Semantic decision lookup is an explicit launch option
Semantic decision lookup, which ranks saved decisions by embedding similarity to the question, SHALL run only on an MCP server launched with `--experimental-task-context` and `--decision-semantic-profile FILE`; the profile flag is refused without the task-context flag.

Evidence: src/adapter_cli.rs `AdapterCommand::Mcp`, src/mcp/tools.rs `task_context` · tests/task_context.rs::experimental_mcp_tool_is_opt_in_and_matches_cli_state; the flag dependency and the CLI path: no test found

#### Scenario: A server with the profile flag attempts ranking
- **WHEN** a server is launched with both flags, the workspace holds a current decision, and a caller sends a `find_decisions` that ordinary lookup misses
- **THEN** the reply carries a `semantic_fallback` field

#### Scenario: The CLI does not rank
- **WHEN** the same lookup is sent through `foundry task-context`
- **THEN** the reply is the ordinary lookup with no `semantic_fallback` and no `semantic_leads`

### Requirement: Code and decision lookup must select the same profile
When a semantic source-retrieval profile (`--semantic-profile`) and a decision profile (`--decision-semantic-profile`) are both given, they MUST name the same profile file; otherwise the `mcp` launch or `connect` SHALL be refused as an invalid argument.

Evidence: src/bootstrap.rs `validate_embedding_profiles` · tests/mcp.rs::connect_shared_launches_expose_both_embedding_lanes_and_cli_access (through `connect`)

#### Scenario: Two different profiles
- **WHEN** an operator runs `foundry connect` for a shared owner with a semantic profile and a different decision profile
- **THEN** the command fails and prints no launch configuration

#### Scenario: One profile for both
- **WHEN** both options name the same file
- **THEN** the printed launch arguments contain `--semantic-profile` and `--decision-semantic-profile` once each

### Requirement: Semantic leads are added only when ordinary lookup did not reach a decision
With the decision profile, a `find_decisions` without `feature_title` or `core_only` SHALL add semantic leads only when ordinary lookup returns no candidates, withholds nothing and asks a question, or when every candidate is an `attributed_account`; otherwise the reply is unchanged.

Evidence: src/task_context/connections/semantic_decisions.rs `Engine::semantic_decision_leads` · src/task_context/connections/semantic_decisions.rs::tests::ranks_only_current_decisions_and_rechecks_after_scoring

#### Scenario: A grounded candidate keeps the ordinary reply
- **WHEN** ordinary lookup returns a decision, an explicit promise or an indexed passage alongside an account
- **THEN** the reply has no `semantic_leads` and no `semantic_fallback`

#### Scenario: Accounts alone gain a lead
- **WHEN** the only ordinary candidate is an attributed account
- **THEN** `semantic_leads` offers a saved decision and the account stays in `candidates`

#### Scenario: A withheld rule blocks ranking
- **WHEN** ordinary lookup returns no candidates and a `withheld` rule
- **THEN** the reply is returned unchanged, so no other decision is offered in the withheld rule's place

### Requirement: Repeated words earn one different decision
When the two ordinary candidates are a directly matched decision and an attributed account from the same notebook sharing exactly the same matched words, semantic lookup SHALL add exactly one lead for a different decision and leave the candidates and clarification unchanged.

Evidence: src/task_context/connections/semantic_decisions.rs `repeated_match_decision` · src/task_context/connections/semantic_decisions.rs::tests::repeated_words_offer_one_different_decision

#### Scenario: The top score repeats the offered decision
- **WHEN** the worker scores the already offered decision highest
- **THEN** `semantic_leads` holds one decision from a different entry

#### Scenario: Independent evidence keeps the ordinary route
- **WHEN** the two candidates share different words, come from different notebooks, or the decision was reached through a declared reason
- **THEN** the reply is returned unchanged

### Requirement: Semantic leads quote only current, saved decisions
Semantic ranking SHALL consider only current, selected decisions whose source links are all fresh, and SHALL return at most two `semantic_leads` that quote the saved decision, leaving `candidates`, `clarification` and `recovery_question` as ordinary lookup produced them.

Evidence: src/task_context/connections/semantic_decisions.rs `Engine::semantic_decision_leads` · src/task_context/connections/semantic_decisions.rs::tests::ranks_only_current_decisions_and_rechecks_after_scoring

#### Scenario: A title-blind miss gains a lead
- **WHEN** ordinary lookup returns no candidates with a recovery question and the worker scores one saved decision highest
- **THEN** `semantic_leads[0]` quotes that decision with its entry id and notebook revision, `semantic_fallback` is `local_decision_passages`, and `candidates` and `recovery_question` are unchanged

#### Scenario: Other entry kinds are not ranked
- **WHEN** a notebook holds two decisions and an observation
- **THEN** only the first 512 bytes of each of the two decisions are scored

### Requirement: Leads are checked again after scoring
Before returning, each semantic lead SHALL be checked again and dropped if its notebook's revision changed, its decision was superseded or deselected, a link stopped being fresh, or the wording that ranked it is no longer active.

Evidence: src/task_context/connections/semantic_decisions.rs `Engine::semantic_decision_leads` · same file ::tests::ranks_only_current_decisions_and_rechecks_after_scoring and ::tests::confirmed_wording_can_recover_the_saved_quote_until_withdrawn

#### Scenario: A decision replaced during scoring
- **WHEN** the highest-scoring decision is superseded while the scores are being computed
- **THEN** `semantic_leads` is empty for that lookup, and the next lookup can return the replacing decision

#### Scenario: The cited original is deselected during scoring
- **WHEN** a decision ranked by its confirmed wording loses the cited original while scores are computed
- **THEN** that decision is not returned as a lead

### Requirement: Confirmed wording is ranked for its decision
When a decision has confirmed wording, semantic ranking SHALL score that wording as well as the decision's text and SHALL still quote the saved decision in the lead; after the citation is withdrawn only the decision's own text is ranked.

Evidence: src/task_context/connections/semantic_decisions.rs `Engine::semantic_decision_leads` · src/task_context/connections/semantic_decisions.rs::tests::confirmed_wording_can_recover_the_saved_quote_until_withdrawn

#### Scenario: The wording scores higher than the text
- **WHEN** the confirmed wording scores above the decision's own words
- **THEN** the lead's `quote` is the saved decision, not the wording

#### Scenario: Withdrawn wording
- **WHEN** the citation that carried the wording is withdrawn and the lookup is repeated
- **THEN** only the decision's text is sent for scoring

### Requirement: Semantic lookup failure leaves the ordinary answer intact
When the embedding worker is unavailable, busy or fails, `find_decisions` SHALL still succeed with the ordinary reply, add `semantic_fallback` naming the reason and add no `semantic_leads`.

Evidence: src/task_context/connections/semantic_decisions.rs `Engine::semantic_decision_leads` · same file ::tests::ranks_only_current_decisions_and_rechecks_after_scoring; tests/task_context.rs::experimental_mcp_tool_is_opt_in_and_matches_cli_state

#### Scenario: An unusable profile does not fail the lookup
- **WHEN** the server was launched with a `--decision-semantic-profile` file that cannot be loaded, the workspace holds a current decision, and a caller sends a `find_decisions` that ordinary lookup misses
- **THEN** the tool call is not an error, `candidates` is empty and `semantic_fallback` is present

#### Scenario: A busy worker
- **WHEN** the worker reports it is busy
- **THEN** `semantic_fallback` is the worker's reason word and the reply has no `semantic_leads`

### Requirement: Semantic lookup is bounded in size and time
Semantic lookup SHALL fall back with `semantic_fallback: "passage_budget"` when the current decisions and their wording exceed 1 MiB, and with `"invalid_scores"` when the worker returns unusable scores; model work for one lookup is capped at 1.5 seconds.

Evidence: src/task_context/connections/semantic_decisions.rs `Engine::semantic_decision_leads`, src/neural/query/runtime.rs `QueryRuntime::score_decisions` · no test found

#### Scenario: Too many decisions to rank in one request
- **WHEN** the decisions to rank total more than 1 MiB
- **THEN** the ordinary reply is returned with `semantic_fallback: "passage_budget"` and no leads

### Requirement: core_only skips semantic ranking for one request
`find_decisions` with `core_only: true` SHALL return the ordinary reply without calling the embedding worker and without a `semantic_fallback` field, and SHALL NOT change how later requests on the same server behave.

Evidence: src/mcp/tools.rs `task_context` · tests/task_context.rs::experimental_mcp_tool_is_opt_in_and_matches_cli_state

#### Scenario: Alternating requests on one server
- **WHEN** a caller sends the same missing question without `core_only`, then with `core_only: true`, then without it again
- **THEN** `semantic_fallback` is present on the first and third replies and absent on the second

### Requirement: decision_uses reads a current decision and returns its reference
`decision_uses`, sent to a decision's notebook with that notebook's current `expected_revision` and the decision's `entry_id`, SHALL return the quoted decision, a `decision_ref` (notebook id, entry id and identity token), `dependents` and `wording_matches`.

Evidence: src/task_context/connections/dependents.rs `Task::decision_uses` · tests/task_context.rs::another_feature_requires_a_decision_only_with_current_evidence

#### Scenario: A decision nobody else uses
- **WHEN** `decision_uses` is read for a decision no other notebook mentions
- **THEN** the reply carries the `decision_ref` and empty `dependents` and `wording_matches`

### Requirement: A recreated decision gets a new identity
The `decision_ref` token SHALL change when the decision's notebook is forgotten and the decision is saved again, even with identical ids and words, so declarations made against the earlier decision no longer count.

Evidence: src/task_context/connections/dependents.rs `Task::decision_ref` · tests/task_context.rs::another_feature_requires_a_decision_only_with_current_evidence

#### Scenario: Forget and recreate
- **WHEN** a notebook is forgotten, recreated with the same id and the same decision, and `decision_uses` is read again
- **THEN** `decision_ref` differs from the earlier one and `dependents` is empty although another notebook still declares the old reference

### Requirement: decision_uses refuses a stale revision, a superseded decision and a stale link
`decision_uses` SHALL fail with a conflict when `expected_revision` is not current, with an invalid-argument error naming `peek` and `source_review` when the decision is superseded, and with a stale-handle error when a source link of the decision is not fresh.

Evidence: src/task_context/connections/dependents.rs `Task::current_decision`, `Task::decision_uses` · tests/task_context.rs::another_feature_requires_a_decision_only_with_current_evidence

#### Scenario: The notebook moved on
- **WHEN** an unrelated entry is added to the decision's notebook and `decision_uses` is sent with the earlier revision
- **THEN** the call fails with a conflict

#### Scenario: The decision was superseded
- **WHEN** `decision_uses` names a decision that a later decision supersedes
- **THEN** the call fails with an invalid-argument error whose message mentions `peek` and `source_review`

#### Scenario: The decision's linked source changed
- **WHEN** the file the decision links to is indexed again with different content
- **THEN** `decision_uses` fails with a stale-handle error

### Requirement: decision_uses accepts only a selected decision
`decision_uses` SHALL refuse an entry that is not a selected decision as an invalid argument, and an unknown entry id as not found.

Evidence: src/task_context/connections/dependents.rs `Task::current_decision` · no test found

#### Scenario: A requirement is not a decision
- **WHEN** `decision_uses` names a requirement entry
- **THEN** the call fails with an invalid-argument error asking for a current decision

### Requirement: A declared dependency is reported with its own reason
`decision_uses` SHALL list another notebook under `dependents` with `basis: "declared_dependency"` when a current, selected requirement or constraint there declares `relies_on` with this decision's exact `decision_ref`, quoting that entry with its author and source.

Evidence: src/task_context/connections/dependents.rs `Task::reason_for_decision` · tests/task_context.rs::another_feature_requires_a_decision_only_with_current_evidence

#### Scenario: A declared reason is reported
- **WHEN** a requirement in notebook B is saved with `relies_on` set to the `decision_ref` of a decision in notebook A, and `decision_uses` is read on A
- **THEN** `dependents` has one row for B with `basis: "declared_dependency"` quoting B's requirement, and `wording_matches` is empty

### Requirement: Adopting the same indexed rule is a dependency
`decision_uses` SHALL list a notebook with `basis: "same_required_source_passage"` and the `shared_source` link when a current requirement or constraint there has the decision's exact text and links to the same indexed span that holds exactly those words.

Evidence: src/task_context/connections/dependents.rs `exact_rule_sources`, `Task::reason_for_decision` · tests/task_context.rs::another_feature_requires_a_decision_only_with_current_evidence

#### Scenario: Two notebooks adopted the same indexed rule
- **WHEN** a constraint in notebook B has the decision's exact words and links to the same indexed passage as the decision
- **THEN** `dependents` lists B with `basis: "same_required_source_passage"` and that link

#### Scenario: A withdrawn constraint stops counting
- **WHEN** the adopting constraint is superseded by a later entry
- **THEN** `dependents` no longer lists that notebook

### Requirement: Similar wording is reported separately and as a question
When another notebook has no declaration and no shared required source but holds a current entry sharing at least two word stems with the decision, `decision_uses` SHALL list it under `wording_matches`, never under `dependents`, with a `clarification` question.

Evidence: src/task_context/connections/dependents.rs `Task::reason_for_decision`, `Task::decision_uses` · tests/task_context.rs::another_feature_requires_a_decision_only_with_current_evidence

#### Scenario: The same sentence from another file
- **WHEN** a requirement in notebook B repeats the decision's sentence but links to a different source file
- **THEN** `dependents` is empty and `wording_matches[0]` quotes B's requirement and asks whether B relies on the decision or only uses similar wording

### Requirement: Dependent evidence with a stale link is omitted and counted
`decision_uses` SHALL leave out a dependent or wording match whose entry has a source link that is not fresh and SHALL count it in `stale_evidence_omitted`.

Evidence: src/task_context/connections/dependents.rs `Task::reason_for_decision` · tests/task_context.rs::another_feature_requires_a_decision_only_with_current_evidence

#### Scenario: The dependent's guide was replaced
- **WHEN** the file a declared requirement links to is indexed again with different content
- **THEN** `dependents` is empty and `stale_evidence_omitted` is 1

### Requirement: decision_uses pages its rows
One `decision_uses` reply SHALL hold at most eight rows across `dependents` and `wording_matches`; when more remain, `next_after_id` is the cursor to send as `after_id`, and it is null on the last page.

Evidence: src/task_context/connections/dependents.rs `Task::decision_uses` · tests/task_context.rs::follow_up_pages_only_matching_features_and_preserves_wording_provenance

#### Scenario: Nine dependents and one wording match
- **WHEN** nine notebooks declare they rely on a decision, one more matches by wording, and a caller reads `decision_uses` and then reads again with `after_id`
- **THEN** the first page holds eight rows, the two pages together name all nine declaring notebooks, and the second page's `next_after_id` is null

### Requirement: The dependency scan has a byte budget
One `decision_uses` page SHALL read at most 1 MiB of saved notebook records and return a cursor when the budget stops it; a single notebook record over 1 MiB at the start of a page is refused with an error naming that notebook.

Evidence: src/task_context/connections.rs `charge_scan_record` · tests/task_context.rs::follow_up_scan_budget_resumes_and_names_an_individually_oversized_task

#### Scenario: Large notebooks split the scan
- **WHEN** the workspace holds more than 1 MiB of notebook records and a caller reads `decision_uses`
- **THEN** the first reply has a `next_after_id` and the page read with it finishes with a null cursor

#### Scenario: An oversized notebook is named
- **WHEN** paging reaches a notebook whose saved record alone exceeds 1 MiB
- **THEN** the call fails with an error naming that notebook and the 1 MiB budget, after each earlier page returned a new cursor

### Requirement: decision_uses reports when cited support needs review
`decision_uses` SHALL report `directly_cited_originals` on the decision and each dependent, and `needs_source_review: true` on a dependent when the decision's or the dependent's cited original needs review. Source-review defines these states.

Evidence: src/task_context/connections/dependents.rs `Task::decision_uses` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: The decision's cited passage was edited
- **WHEN** the original a decision cites is revised and a dependent's own citation is still current
- **THEN** the decision reports `directly_cited_originals: "needs_review"` and the dependent reports `needs_source_review: true`

### Requirement: A relies_on declaration must name a current decision in another notebook
An entry with `relies_on` SHALL be saved only when it is a requirement or constraint and the reference names a current decision in a different notebook whose present `decision_ref` equals it; otherwise the whole edit is refused and nothing is saved.

Evidence: src/task_context.rs `Engine::task_mutate`, src/task_context/connections/dependents.rs `DecisionRef::validate` · tests/task_context.rs::another_feature_requires_a_decision_only_with_current_evidence; the kind restriction: no test found

#### Scenario: A wrong token is refused
- **WHEN** a requirement is added with a `relies_on` whose token is not the decision's current token
- **THEN** the write fails and the notebook's revision does not change

#### Scenario: A notebook cannot depend on itself
- **WHEN** a requirement with `relies_on` is added to the notebook that holds the referenced decision
- **THEN** the write fails

### Requirement: connections offers earlier passages a captured note may bear on
`connections` with the `entry_id` of a captured original (text saved with `capture`) SHALL return the note's citation and at most two candidate passages from current entries saved earlier in the same notebook that share at least two word stems with the note.

Evidence: src/task_context/connections.rs `Task::connections` · tests/task_context.rs::later_note_finds_two_promises_and_reviews_only_the_connection and ::only_exact_rule_bytes_neighboring_the_review_can_suggest_impact

#### Scenario: A later meeting note finds the earlier promise
- **WHEN** a note is captured after a policy passage and a decision that share its wording, and a caller reads `connections` for the note
- **THEN** the candidates quote the policy passage and the decision at exact byte offsets, and `note.quote` and `note.sha256` are the note's own

#### Scenario: The best sentence of a longer original
- **WHEN** the earlier entry is a captured policy of several sentences
- **THEN** the candidate quotes only the sentence that matches the note

### Requirement: connections reports recorded reviews and does not re-offer them
`connections` SHALL list every recorded review of the note in `reviews`, quote the two most recently reviewed passages in `reviewed_passages`, and SHALL NOT offer a pair that already has a review as a candidate.

Evidence: src/task_context/connections.rs `Task::connections`, `Suggestions::collect` · tests/task_context.rs::later_note_finds_two_promises_and_reviews_only_the_connection

#### Scenario: Reviewed pairs are not offered again
- **WHEN** both offered passages have been reviewed and `connections` is read from a new process through the CLI
- **THEN** `candidates` is empty, `reviews` lists both reviews and `reviewed_passages` quotes the accepted passage with its digest

### Requirement: connections needs a current captured note
`connections` SHALL refuse an entry that is not a captured original as an invalid argument, and SHALL offer no candidates when the note is superseded, deselected or has a source link that is not fresh.

Evidence: src/task_context/connections.rs `Task::note`, `Task::connections` · no test found

#### Scenario: A decision is not a note
- **WHEN** a caller sends `connections` with the id of a decision entry
- **THEN** the call fails with an invalid-argument error saying connections requires a captured note

### Requirement: review_connection records one attributed accept or dismiss
`review_connection` SHALL record an `accept` or `dismiss` with its `author` for one note and one earlier entry as a new notebook revision, changing neither entry; the same choice sent again returns `outcome: "existing"`, and a different disposition is kept as a further review.

Evidence: src/task_context/connections.rs `Task::record_connection` · tests/task_context.rs::later_note_finds_two_promises_and_reviews_only_the_connection

#### Scenario: A repeated accept does not add a revision
- **WHEN** an accepted review is sent again with the notebook's new revision
- **THEN** the reply reports `outcome: "existing"` and the revision is unchanged

#### Scenario: A reversal is kept as history
- **WHEN** a dismissed pair is later accepted
- **THEN** the notebook gets a new revision and `connections` lists both reviews of that pair

#### Scenario: The reviewed original is untouched
- **WHEN** a caller reads the earlier entry with `peek` after its connection was reviewed
- **THEN** the returned text is the original text

### Requirement: review_connection accepts only the passage currently offered
`review_connection` SHALL fail with a conflict when `expected_revision` is not current, and when `prior_span` is neither the passage `connections` currently offers for that pair nor the span of that pair's latest review.

Evidence: src/task_context/connections.rs `Task::record_connection`, src/task_context.rs `Engine::task_mutate` · tests/task_context.rs::later_note_finds_two_promises_and_reviews_only_the_connection

#### Scenario: A span the system did not offer
- **WHEN** a caller accepts a pair with a `prior_span` other than the one `connections` returned
- **THEN** the call fails with a conflict and no review is recorded

#### Scenario: A stale revision
- **WHEN** a caller repeats a review with the revision the notebook had before the first review
- **THEN** the call fails with a conflict

### Requirement: review_connection needs two current, verifiable entries
`review_connection` SHALL be refused when the earlier entry is not saved before the note in the same notebook, when either entry is superseded or deselected, when the earlier entry shares no qualifying passage with the note, or when a source link of either no longer verifies.

Evidence: src/task_context/connections.rs `Task::record_connection` · tests/task_context.rs::later_note_finds_two_promises_and_reviews_only_the_connection

#### Scenario: A superseded earlier entry
- **WHEN** a caller accepts a connection to a decision that has been superseded
- **THEN** the call is refused

#### Scenario: An unrelated earlier entry
- **WHEN** a caller accepts a connection to an earlier decision that shares no wording with the note
- **THEN** the call is refused

#### Scenario: The cited source changed
- **WHEN** the earlier passage's linked file was indexed again with different content and a caller sends an accept for it
- **THEN** the call is refused

### Requirement: Connection reviews are capped per notebook
A notebook SHALL hold at most 128 connection reviews; a further `review_connection` is refused as an invalid argument.

Evidence: src/task_context/connections.rs `Task::record_connection`, `Task::validate_connection_reviews` · no test found

#### Scenario: The 129th review
- **WHEN** a notebook already holds 128 connection reviews and a caller sends a new one
- **THEN** the call fails with a message that the task has 128 connection reviews

### Requirement: review_connection needs a bounded author
`review_connection` SHALL refuse a blank `author` or one over 256 bytes as an invalid argument, and a `prior_id` that names no entry saved before the note in the same notebook.

Evidence: src/task_context/connections.rs `Task::record_connection` · no test found

#### Scenario: A blank reviewer
- **WHEN** a caller sends `review_connection` with an `author` of only spaces
- **THEN** the call fails with an invalid-argument error and no review is recorded

### Requirement: The latest review decides whether a connection is current
A note's connection SHALL count as accepted only while the latest review of that pair is `accept` and both entries are current with fresh links; `render` then lists the earlier entry's id under the note's `accepted_connections`.

Evidence: src/task_context/connections.rs `Task::attach_current_connections` · tests/task_context.rs::later_note_finds_two_promises_and_reviews_only_the_connection

#### Scenario: One accepted connection
- **WHEN** a note has an accepted connection to a policy passage and a dismissed one to a decision
- **THEN** `render` lists only the policy passage's entry under the note's `accepted_connections`

#### Scenario: Accepted, then the source goes stale
- **WHEN** a note has accepted connections to a captured policy passage and to a decision, and the policy file is indexed again with different content
- **THEN** `render` lists only the decision under the note's `accepted_connections`

### Requirement: propose_change saves the operator's words as a proposal
`propose_change` with `text`, `source` and `author` SHALL save the text unchanged as a proposal and return its `task_id`, `revision`, the original with its attribution, candidate decisions and a scope question; the same three values sent again return the same record.

Evidence: src/task_context/connections/impact.rs `ProposalState::task_id`, `Task::save_proposal` · tests/task_context.rs::proposal_scope_survives_new_wording_but_not_a_replaced_decision

#### Scenario: A proposal with nothing to match yet
- **WHEN** a caller sends `propose_change` in a workspace with no saved decisions
- **THEN** the reply carries a `task_id` and an empty `candidates` list

#### Scenario: The same proposal is recovered, not duplicated
- **WHEN** a caller sends the same `propose_change` again after a decision was saved
- **THEN** the reply has the same `task_id` and `revision`, `proposal.quote` is the text exactly as sent including leading spaces, and the decision is now a candidate

### Requirement: propose_change is workspace-scoped and bounded
`propose_change` SHALL be refused when the request carries a `task_id`, when a field is blank, and when `text` exceeds 4,096 bytes, `source` 1,024 bytes or `author` 256 bytes.

Evidence: src/task_context.rs `parse`, src/task_context/connections/impact.rs `ProposalState::task_id` · tests/task_context.rs::proposal_scope_survives_new_wording_but_not_a_replaced_decision (task_id only); the size refusals: no test found

#### Scenario: A proposal with a task id
- **WHEN** a caller sends `propose_change` together with a `task_id`
- **THEN** the call fails with an invalid-argument error

### Requirement: A proposal offers current decisions its words match
Proposal impact SHALL offer at most two candidates, each a current, selected decision with only fresh links, with `basis: "wording_match"` when the decision's own words match the proposal; a matching decision is still offered when two meeting accounts match more closely.

Evidence: src/task_context/connections/impact.rs `Routes::discover` · tests/task_context.rs::proposal_recovers_a_decision_when_two_closer_accounts_have_no_decision

#### Scenario: Accounts do not crowd out the decision
- **WHEN** two captured accounts match a proposal more closely than the one decision that matches it
- **THEN** the decision is a candidate with `basis: "wording_match"` and `scope_status` is `needs_clarification`

#### Scenario: An unrelated proposal
- **WHEN** a proposal shares no wording with any saved entry
- **THEN** `candidates` is empty

### Requirement: A reviewed passage can lead a proposal to the rule beside it
A decision SHALL also be offered on basis `reviewed_decision`, `overlapping_reviewed_source` or `adjacent_in_reviewed_source` when a note matching the proposal has an accepted connection to it, or to a passage of an indexed original that the decision's exact linked words overlap or adjoin.

Evidence: src/task_context/connections/impact.rs `ReviewedPassage::relation` · tests/task_context.rs::only_exact_rule_bytes_neighboring_the_review_can_suggest_impact (adjacent basis; the others: no test found)

#### Scenario: The rule next to the reviewed sentence is suggested
- **WHEN** a note's accepted connection points at one sentence of an indexed policy, a decision links to the exact sentence just before it, and a proposal matches the note
- **THEN** the single candidate is that decision with `basis: "adjacent_in_reviewed_source"`

#### Scenario: Distant or paraphrased rules are not suggested
- **WHEN** another decision links to a distant sentence of the same policy and a third paraphrases the linked sentence
- **THEN** neither is offered

#### Scenario: The source is replaced
- **WHEN** the indexed policy is indexed again with different content and the proposal is read again
- **THEN** `candidates` is empty

### Requirement: Each proposal candidate carries the decision's dependents
Each proposal candidate SHALL include `impact`, the first page of `decision_uses` for that decision, an `implementation_context` request for the `context` tool and a `scope_token`; the reply's `discovery` block counts what was left out.

Evidence: src/task_context/connections/impact.rs `Task::proposal_impact` · tests/task_context.rs::proposal_scope_survives_new_wording_but_not_a_replaced_decision (`impact`, `scope_token`); `implementation_context` and `discovery`: no test found

#### Scenario: A candidate names its decision and dependents
- **WHEN** a proposal matches a decision that no other notebook relies on
- **THEN** the candidate has a `scope_token` and its `impact.dependents` is empty

### Requirement: An unanswered proposal asks one scope question
While a proposal has no answer, `scope_status` SHALL be `needs_clarification`, no candidate is `selected`, and `clarification` SHALL be one question about which saved decision governs the request.

Evidence: src/task_context/connections/impact.rs `Task::proposal_impact` · tests/task_context.rs::proposal_scope_survives_new_wording_but_not_a_replaced_decision

#### Scenario: One candidate
- **WHEN** a new proposal matches one decision
- **THEN** `scope_status` is `needs_clarification`, the candidate has `selected: false` and `clarification` ends with a question mark

### Requirement: proposal_impact reopens a saved proposal
`proposal_impact`, sent with a proposal's `task_id`, SHALL return the proposal's view computed from the store's current contents, including after a restart; sent to a notebook that is not a proposal it is refused as an invalid argument.

Evidence: src/task_context/connections/impact.rs `Task::proposal_impact` · tests/task_context.rs::proposal_scope_survives_new_wording_but_not_a_replaced_decision; the refusal: no test found

#### Scenario: A confirmed scope is read in a new process
- **WHEN** a proposal's scope is accepted, the store is closed and reopened, and `proposal_impact` is read
- **THEN** `scope_status` is `confirmed_scope` and `last_answer` names the chosen decision

### Requirement: clarify_proposal records the operator's answer
`clarify_proposal` SHALL append the operator's attributed answer as a new revision: `accept` with an offered `scope_token` gives `scope_status: "confirmed_scope"`, and `dismiss` without a token gives `"dismissed"` with a null `clarification`.

Evidence: src/task_context/connections/impact.rs `Task::answer_proposal`, `Task::proposal_impact` · tests/task_context.rs::proposal_scope_survives_new_wording_but_not_a_replaced_decision

#### Scenario: Accepting the offered scope
- **WHEN** a caller sends `clarify_proposal` with `disposition: "accept"`, the candidate's `scope_token`, an author and the operator's words
- **THEN** reading `proposal_impact` returns `scope_status: "confirmed_scope"`

#### Scenario: Setting the proposal aside
- **WHEN** a caller sends `clarify_proposal` with `disposition: "dismiss"` and no token, then repeats the original `propose_change` in a new process
- **THEN** the reply has `scope_status: "dismissed"`, the dismissal text in `last_answer` and a null `clarification`

### Requirement: clarify_proposal refuses an answer to support that changed
`clarify_proposal` SHALL fail with a conflict when `expected_revision` is not the proposal's current revision, and with a conflict telling the caller to read `proposal_impact` again when the `scope_token` is not one currently offered.

Evidence: src/task_context/connections/impact.rs `Task::answer_proposal`, src/task_context.rs `Engine::task_mutate` · tests/task_context.rs::proposal_scope_survives_new_wording_but_not_a_replaced_decision

#### Scenario: Answering an old revision
- **WHEN** an accept is repeated with the revision the proposal had before the first accept
- **THEN** the call fails and no second answer is recorded

#### Scenario: Accepting support that has gone
- **WHEN** the decision behind a `scope_token` has been superseded and a caller sends an accept with that token at the current revision
- **THEN** the call fails

### Requirement: clarify_proposal refuses malformed answers
`clarify_proposal` SHALL refuse an accept without a 64-character hex `scope_token`, a dismiss that carries a token, a blank or oversized `author` (256 bytes) or `text` (4,096 bytes), and a target that is not a proposal; a proposal stores at most 128 answers.

Evidence: src/task_context/connections/impact.rs `ProposalAnswer::validate`, `Task::answer_proposal`, `ProposalState::validate` · no test found

#### Scenario: A dismissal with a token
- **WHEN** a caller sends `disposition: "dismiss"` together with a `scope_token`
- **THEN** the call fails with an invalid-argument error saying accept requires the offered token and dismiss omits it

### Requirement: A confirmed scope is withdrawn when its support changes, never moved
When the decision, lead or review behind an accepted `scope_token` is no longer current, proposal impact SHALL report `scope_status: "support_changed"`, mark no candidate `selected`, keep the recorded answer and ask the scope question again.

Evidence: src/task_context/connections/impact.rs `Routes::current`, `Task::proposal_impact` · tests/task_context.rs::proposal_scope_survives_new_wording_but_not_a_replaced_decision

#### Scenario: The chosen decision is superseded
- **WHEN** a proposal's scope was accepted for a decision and that decision is later superseded
- **THEN** `proposal_impact` returns `scope_status: "support_changed"`, every candidate has `selected: false` and `last_answer.text` is still the operator's answer

### Requirement: A confirmed scope survives closer wording elsewhere
While the accepted decision and its support are unchanged, proposal impact SHALL keep reporting `confirmed_scope` with the same `scope_token`, even when decisions saved later match the proposal's words more closely.

Evidence: src/task_context/connections/impact.rs `Routes::current`, `Routes::discover` · tests/task_context.rs::proposal_scope_survives_new_wording_but_not_a_replaced_decision

#### Scenario: New decisions repeat the proposal's words
- **WHEN** after an accept, another notebook saves two decisions that share more words with the proposal than the chosen one
- **THEN** `proposal_impact` still returns `confirmed_scope` and its first candidate has the originally accepted `scope_token`

### Requirement: An earlier confirmed answer can suggest a candidate but confirms nothing
When a new proposal has fewer than two candidates, the system SHALL also offer the decision of an earlier proposal whose confirmed scope still holds and whose question or answer matches the new words, with `previous_clarification` naming that proposal and who answered.

Evidence: src/task_context/connections/impact.rs `Routes::add_confirmed_examples` · tests/task_context.rs::proposal_scope_survives_new_wording_but_not_a_replaced_decision

#### Scenario: A colleague's phrase from an earlier answer
- **WHEN** a new proposal's text equals the answer recorded on an earlier confirmed proposal
- **THEN** the candidate carries `previous_clarification` with the earlier proposal's id and the earlier answerer's name, and `scope_status` is `needs_clarification` until the new proposal is answered with its own token

#### Scenario: The earlier proposal's support changed
- **WHEN** the decision behind the earlier confirmation is superseded
- **THEN** the later proposal that was confirmed through it also reports `support_changed`

### Requirement: A proposal never becomes policy
Every proposal view SHALL report `policy_status: "proposed"`; saving or answering a proposal SHALL NOT change any decision. Other writes to a proposal's `task_id` than `propose_change`, `clarify_proposal` and `forget` SHALL be refused.

Evidence: src/task_context/connections/impact.rs `Task::proposal_impact`, src/task_context.rs `Engine::task_mutate` · tests/task_context.rs::proposal_scope_survives_new_wording_but_not_a_replaced_decision; the refusal of other writes: no test found

#### Scenario: A confirmed scope is still only a proposal
- **WHEN** a proposal's scope has been accepted and `proposal_impact` is read
- **THEN** `policy_status` is `proposed`

#### Scenario: An ordinary edit to a proposal
- **WHEN** a caller sends `apply` to a proposal's `task_id`
- **THEN** the call fails with an invalid-argument error naming `clarify_proposal`

### Requirement: Proposals have their own capacity
A store SHALL hold at most 128 live proposals, counted separately from its 128 notebooks; a further new proposal is refused, repeating an existing one still returns it, and forgetting a proposal frees one proposal slot only.

Evidence: src/task_context.rs `Engine::task_mutate` (`LIVE_LIMIT_PER_KIND`) · tests/task_context.rs::notebooks_and_proposals_have_independent_capacity_across_restart

#### Scenario: The 129th proposal
- **WHEN** 128 proposals exist and a caller sends a new, different `propose_change`
- **THEN** the call fails with a message about 128 live proposals

#### Scenario: Forgetting frees a proposal slot only
- **WHEN** one proposal is forgotten while both proposals and notebooks are at capacity
- **THEN** a new proposal is accepted and a new notebook is still refused
