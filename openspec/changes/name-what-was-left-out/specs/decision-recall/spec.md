## MODIFIED Requirements

### Requirement: A short decision is delivered whole and a long one is marked partial
A lookup candidate that is a decision, requirement or constraint, or a requirement under `via_requirement`, SHALL quote the entry in full when it is at most 512 bytes. A longer entry SHALL be quoted only as the matched passage at exact byte offsets, with `original_bytes` and `quote_complete: false` added.

Evidence (proposed): src/task_context/connections.rs `decision_citation` · tests/task_context.rs::ordinary_discovery_delivers_short_conditions_and_marks_long_excerpts, extended

#### Scenario: The approval condition travels with the matched sentence
- **WHEN** a two-sentence decision under 512 bytes matches the question in its first sentence only
- **THEN** the candidate's `quote` is the whole decision, with or without a `feature_title`

#### Scenario: A long decision is quoted in part
- **WHEN** a decision longer than 512 bytes matches the question
- **THEN** the candidate quotes at most 512 bytes at the reported offsets, reports `quote_complete` as false and gives the full size in `original_bytes`

#### Scenario: A short constraint keeps its condition
- **WHEN** a notebook holds the constraint "Keep the reviewer's copy. Obtain fresh approval after an edit." and a caller sends `find_decisions` with "reviewer copy"
- **THEN** the candidate's `quote` is the whole constraint, its `offset` is 0, and it carries no `quote_complete` key

#### Scenario: A long requirement is marked partial
- **WHEN** a requirement longer than 512 bytes matches the question
- **THEN** the candidate quotes the matched passage at its offsets, with `quote_complete: false` and `original_bytes` equal to the requirement's length

## ADDED Requirements

### Requirement: Whole delivery leaves candidate selection unchanged
The matched passage, not the delivered quote, SHALL decide admission, rank and `shared_words`, including for a declared reason. Whole delivery SHALL NOT change which entries are candidates, their order, `matching` or `stale_omitted`.

Evidence (proposed): src/task_context/connections.rs, discovery.rs · tests/task_context.rs::first_encounter_follows_only_current_declared_reasons_and_separates_loose_wording

#### Scenario: The same store and question before and after
- **WHEN** a store holding a short constraint, a long requirement and a declared reason is asked the same question before and after this change
- **THEN** the candidates name the same entries in the same order, and `matching`, `stale_omitted` and each candidate's `shared_words` are equal

### Requirement: Matches beyond the two candidates are named without their text
A workspace `find_decisions` SHALL name in `more_matches` up to four entries that met the candidate bar but were not returned, strongest first, each by `task_id`, `title`, `entry_id` and `kind`, with no text. The key SHALL be absent when nothing was displaced. `candidates` and `matching` SHALL not change.

Evidence (proposed): src/task_context/connections.rs `Suggestions` · tests/task_context.rs::a_third_matching_rule_is_named_without_its_text (new)

#### Scenario: A third matching rule
- **WHEN** three saved rules each meet the candidate bar for one question
- **THEN** `candidates` holds two, `matching` is 3, and `more_matches` names the third rule's notebook, title, entry and kind without its words

#### Scenario: Two or fewer matches
- **WHEN** at most two entries meet the bar
- **THEN** the reply has no `more_matches` key

#### Scenario: More displaced matches than the list holds
- **WHEN** seven entries meet the bar for one question
- **THEN** `more_matches` names four entries, strongest first, and `matching` is 7

#### Scenario: A withheld rule is not listed again
- **WHEN** a matching rule has a link that is not fresh
- **THEN** it appears in `withheld` and not in `more_matches`

### Requirement: Semantic lookup counts decisions skipped for a link that is not fresh
When semantic ranking runs and finishes its scan, the reply SHALL add `semantic_stale_omitted`: the number of current, selected decisions skipped because a source link was not fresh, before or after scoring. The key SHALL be absent when the count is zero, when ranking did not run and on `passage_budget`. Skipped decisions SHALL NOT be named.

Evidence (proposed): src/task_context/connections/semantic_decisions.rs · same file ::tests::counts_decisions_skipped_for_a_stale_link (new)

#### Scenario: The only matching decision has a moved link
- **WHEN** ordinary lookup returns no candidate and no `withheld` key, semantic ranking runs, and the workspace's one decision links to a file that gained a line above the linked bytes
- **THEN** `semantic_stale_omitted` is 1, there is no lead for that decision, and its words appear nowhere in the reply

#### Scenario: Every link is fresh
- **WHEN** semantic ranking runs and every current decision's links are fresh
- **THEN** the reply has no `semantic_stale_omitted` key and is otherwise identical to the reply before this change

#### Scenario: Semantic ranking is not needed
- **WHEN** ordinary lookup already returns a decision candidate
- **THEN** the reply has no `semantic_stale_omitted` key

#### Scenario: The decision pool is over budget
- **WHEN** the scan stops with `semantic_fallback: "passage_budget"`
- **THEN** the reply has no `semantic_stale_omitted` key
