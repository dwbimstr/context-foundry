## ADDED Requirements

### Requirement: Wording a decision replaced leads to the decision that stands now
A selected superseded decision whose passage meets the candidate bar SHALL lead a workspace lookup to the selected decision heading its chain, offered once and ranked by the better passage. Unless its own wording meets the bar and matches as much, `replaces` marks the passage historical and quotes it only while its links are fresh.

Evidence: src/task_context/connections.rs `replaced_matches` · tests/task_context.rs::a_question_in_replaced_wording_reaches_the_decision_that_stands_now

#### Scenario: A question restates the replaced plan
- **WHEN** a decision was superseded by a correction that shares too little of the question, and the question matches the superseded decision
- **THEN** the candidate is the correction, `replaces` quotes the superseded decision with its author and `historical: true`, and the superseded decision is not a candidate

#### Scenario: The decision standing now also matches
- **WHEN** the question matches the correction's own wording at least as well as the superseded decision's
- **THEN** the correction is offered once on its own wording, without `replaces`

#### Scenario: A chain of corrections
- **WHEN** the correction was itself superseded
- **THEN** the replaced wording leads to the latest decision in the chain

#### Scenario: Nothing stands in its place
- **WHEN** the decision heading the chain is not selected
- **THEN** the replaced wording offers no candidate

#### Scenario: Another notebook's requirement also leads there
- **WHEN** a requirement in another notebook declares it relies on the correction and also leads the same question to it
- **THEN** the correction is one candidate, `matching` counts it once, and it keeps `replaces`

#### Scenario: The replaced rule's link changed
- **WHEN** the superseded decision cites code that has since changed
- **THEN** the correction is still offered, `replaces` names the superseded entry and its link states without quoting it, and `stale_omitted` counts it (tests/task_context.rs::replaced_wording_with_a_changed_link_is_named_without_its_quote)

#### Scenario: The correction's own link changed
- **WHEN** the decision heading the chain cites code that has since changed
- **THEN** it is named in `withheld`, never quoted, and is not a candidate

#### Scenario: Both quotes can be read back
- **WHEN** a caller sends `peek` with the notebook, entry, offset and length of the candidate or of its `replaces`
- **THEN** the returned text equals the quote

## MODIFIED Requirements

### Requirement: A candidate must share enough of the question
A passage SHALL become a workspace-lookup candidate, or lead to its replacement, only when it shares at least two distinct word stems with the question and also shares three or more, or at least half of the question's informative words, or two adjacent question words in the same order.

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
