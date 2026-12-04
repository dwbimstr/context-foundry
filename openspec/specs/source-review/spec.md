# source-review Specification

## Purpose
Source review lets a team save a shared source once, such as meeting minutes or a specification passage, and record which feature claims rest on which exact passages of it. After the source is edited, Foundry reports which claims need another look, shows the old words beside the current ones, and keeps support that still holds separate from support that changed. A link is created only by an explicit, attributed citation; similar wording alone never creates one. History and rationale: [shared source review contract](../../../specs/003-agent-retrieval-context/contracts/shared-source-review.md), [003](../../../specs/003-agent-retrieval-context/spec.md), [008](../../../specs/008-scoped-durable-memory/spec.md).

Terms used below. A *notebook* is a named record in the project store, addressed by a workspace ID and a task ID and read or written with a `task_context` request. An *original* is text saved verbatim in a notebook with the `capture` operation; its receipt gives an entry ID and a `capture_revision`. A *feature* is a notebook that holds the claims of one piece of work. A *claim* is a selected requirement, constraint or decision entry that has not been superseded. A *citation* is a recorded link from one claim to an exact byte range of one original. A *support* is one citation as reported on a read, together with its current status. A *code link* is a source handle saved on an entry that points at indexed file bytes; it is *fresh* while those bytes are unchanged in the index.

## Requirements

### Requirement: Source review is reached through the experimental notebook tool
The MCP server SHALL offer the `task_context` tool, which carries every operation in this specification, only when it is launched with `--experimental-task-context`.

Evidence: src/mcp/tools.rs `FoundryMcp::for_session` · tests/task_context.rs::experimental_mcp_tool_is_opt_in_and_matches_cli_state

#### Scenario: The tool is absent without the flag
- **WHEN** a client lists the tools of an MCP server started without `--experimental-task-context`
- **THEN** the list does not contain `task_context`

#### Scenario: The tool is present with the flag
- **WHEN** a client lists the tools of an MCP server started with `--experimental-task-context`
- **THEN** the list contains `task_context`

### Requirement: The tool advertises a complete reader request
The `task_context` tool description SHALL contain a complete `change_brief` request with `reader_view` that the request parser accepts, and the tool schema SHALL list `reader_view` among the fields allowed on `change_brief`.

Evidence: src/mcp/tools.rs `task_context` tool description, src/mcp/task_context.schema.json · tests/task_context.rs::experimental_mcp_tool_is_opt_in_and_matches_cli_state

#### Scenario: The advertised reader request parses
- **WHEN** a client copies the "Notebook reader handoff" request from the tool description and fills in its workspace ID
- **THEN** the request is accepted as a `change_brief` with `reader_view` set to true

### Requirement: The shared-owner command line accepts only listed read operations
The shared-owner command line (`foundry --shared-owner task-context`, one JSON request on standard input) SHALL forward `change_brief` and SHALL refuse `cite_source`, `withdraw_citation` and `source_review`.

Evidence: src/cli.rs `shared_read` · tests/task_context.rs::a_reconfirmed_link_is_fresh_everywhere_and_leaves_the_entry_untouched (shows the refusal for another write; none of the three is tested here)

#### Scenario: A citation through the shared-owner command line
- **WHEN** a caller pipes a `cite_source` request to `foundry --shared-owner task-context`
- **THEN** the command exits unsuccessfully and its error output contains "read operations only"

### Requirement: A claim cites an exact passage of a captured original
The `cite_source` operation SHALL record a citation from one claim of a feature to one exact passage of an original held in a named notebook, and SHALL return the feature's new revision and a `citation_revision` that identifies the citation.

Evidence: src/task_context/connections/source_review.rs `Task::record_source_citation` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: A decision cites a specification passage
- **WHEN** a caller sends `cite_source` on a feature with `expected_revision`, the `entry_id` of a current decision, the `origin_task_id` and `origin_entry_id` of a captured original, the `capture_revision` from its capture receipt, a `quote` that occurs once in the original, and an `author`
- **THEN** the reply carries a `citation_revision`

### Requirement: A feature shows its citation history
`inspect` on a feature SHALL list every citation and withdrawal recorded on it under `source_citations`, each with its claim, original, capture revision, byte range, author and revision.

Evidence: src/task_context.rs `Engine::task_context` (inspect) · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: Two citation events
- **WHEN** a claim has been cited once and then cited again from a corrected original, and a caller sends `inspect` on the feature
- **THEN** `source_citations` has two entries

### Requirement: An incomplete citation request names what is missing
A `cite_source` request that omits a required field or adds an unknown one SHALL be refused before any write, with a message that lists the required fields and says where `capture_revision` is found.

Evidence: src/task_context.rs `parse` · tests/task_context.rs::citing_a_filed_reply_explains_the_required_source_coordinates

#### Scenario: The capture revision is left out
- **WHEN** a caller sends `cite_source` without `capture_revision`
- **THEN** the request is refused with a message that names `origin_task_id`, `origin_entry_id`, `capture_revision` and `inspect`

### Requirement: Only a current claim can cite
`cite_source` SHALL be refused as an invalid argument unless `entry_id` names an entry of the feature that is a requirement, constraint or decision, is selected, and has not been superseded.

Evidence: src/task_context/connections/source_review.rs `Task::record_source_citation` · no test found

#### Scenario: A question tries to cite
- **WHEN** a caller sends `cite_source` with the entry ID of a question entry
- **THEN** the request is refused with "select a current requirement, constraint or decision"

### Requirement: A changed original cannot be cited
`cite_source` SHALL be refused with a conflict error when the named original has been superseded or deselected, or when the indexed file it was captured from has changed or left the index.

Evidence: src/task_context/connections/source_review.rs `Task::record_source_citation` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: The original was superseded by a correction
- **WHEN** a caller sends `cite_source` naming a captured entry that a later capture has superseded
- **THEN** the request is refused and no citation is recorded

### Requirement: A recreated original cannot be cited with the old capture revision
`cite_source` SHALL be refused with a conflict error when the supplied `capture_revision` differs from that of the named original, so that text captured again under the same entry ID is not mistaken for the capture the caller read.

Evidence: src/task_context/connections/source_review.rs `Task::record_source_citation` · tests/task_context.rs::shared_original_identity_survives_a_pasted_revision_but_never_resurrects_after_forget

#### Scenario: The notebook was forgotten and recreated
- **WHEN** a notebook is forgotten, recreated with the same text under the same entry ID, and a caller sends `cite_source` with the old `capture_revision`
- **THEN** the request is refused

### Requirement: An unknown origin is not found
`cite_source` SHALL return a not-found error when `origin_task_id` names no notebook in the workspace or `origin_entry_id` names no captured original in that notebook. Either value that is not 1 to 128 letters, digits, `_` or `-` SHALL be refused as an invalid argument.

Evidence: src/task_context/connections/source_review.rs `Task::record_source_citation` · no test found

#### Scenario: The origin notebook does not exist
- **WHEN** a caller sends `cite_source` with an `origin_task_id` that was never created
- **THEN** the request fails with a not-found error

### Requirement: A repeated quote needs its byte offset
`cite_source` SHALL locate `quote` in the original by exact bytes. A quote that occurs more than once, overlaps included, SHALL be refused unless `offset` gives the UTF-8 byte position of the intended occurrence, and an `offset` at which the original does not start with the quote SHALL be refused.

Evidence: src/task_context/connections/source_review.rs `locate_quote` · tests/task_context.rs::shared_original_identity_survives_a_pasted_revision_but_never_resurrects_after_forget

#### Scenario: A repeated quote without an offset
- **WHEN** a caller cites "ha ha" from an original whose text contains "ha ha ha!" and gives no `offset`
- **THEN** the request is refused

#### Scenario: A wrong offset
- **WHEN** the same citation is sent with an `offset` at which the original does not start with the quote
- **THEN** the request is refused

#### Scenario: The right offset
- **WHEN** the same citation is sent with the byte offset of the first occurrence, counted in UTF-8 bytes
- **THEN** the citation is recorded

### Requirement: A quote that is not in the original is refused
`cite_source` without an `offset` SHALL be refused as an invalid argument when `quote` does not occur in the original.

Evidence: src/task_context/connections/source_review.rs `locate_quote`, `Task::record_source_citation` · no test found

#### Scenario: A paraphrase is offered as a quote
- **WHEN** a caller sends `cite_source` with a `quote` that paraphrases the original instead of copying it
- **THEN** the request is refused with "quote is absent from the original"

### Requirement: Citation text fields are bounded
`cite_source` SHALL refuse a `quote` or `wording` that is blank or longer than 512 UTF-8 bytes, and `cite_source` and `withdraw_citation` SHALL refuse an `author` that is blank or longer than 256 bytes.

Evidence: src/task_context/connections/source_review.rs `Task::record_source_citation`; src/task_context.rs `text` · no test found

#### Scenario: An oversized quote
- **WHEN** a caller sends `cite_source` with a quote of 513 bytes
- **THEN** the request is refused as a blank or oversized text field

### Requirement: Repeating a citation changes nothing
A `cite_source` request identical to the latest recorded citation of the same original by the same claim SHALL return `outcome: existing` with the earlier `citation_revision` and SHALL NOT consume a revision.

Evidence: src/task_context/connections/source_review.rs `Task::record_source_citation` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: A retried citation
- **WHEN** a caller sends an identical `cite_source` request twice
- **THEN** the second reply has `outcome` equal to `existing`

### Requirement: A citation write needs the feature's current revision
A `cite_source` or `withdraw_citation` request that is not an exact repeat SHALL be refused with a conflict error when `expected_revision` differs from the feature's current revision.

Evidence: src/task_context/connections/source_review.rs `Task::record_source_citation` · no test found

#### Scenario: The feature changed since the caller read it
- **WHEN** a caller sends a new `cite_source` with an `expected_revision` older than the feature's current revision
- **THEN** the request is refused with "feature revision changed; inspect and retry"

### Requirement: A new citation of the same original replaces the active one
For one claim, a new `cite_source` naming the same origin notebook and the same original, or a recorded correction of that original, SHALL replace the claim's active citation of it. Reads SHALL use only the active citation.

Evidence: src/task_context/connections/source_review.rs `Task::active_citations` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: Citing the corrected passage clears the review flag
- **WHEN** an original is superseded by a corrected capture, and a caller cites a passage of the corrected capture on the same claim
- **THEN** `source_review` no longer reports that claim as `needs_review`

### Requirement: A claim cites at most four originals
`cite_source` SHALL refuse a citation that would give one claim a fifth active citation of a distinct original.

Evidence: src/task_context/connections/source_review.rs `SUPPORTS_PER_CLAIM`, `Task::record_source_citation` · no test found

#### Scenario: A fifth original
- **WHEN** a claim already has active citations of four different originals and a caller cites a fifth
- **THEN** the request is refused with "a claim supports up to four independent originals"

### Requirement: A feature keeps at most 128 citation events
`cite_source` and `withdraw_citation` SHALL refuse a new event once the feature's citation history holds 128 citations and withdrawals.

Evidence: src/task_context/connections/source_review.rs `Task::record_source_citation`; src/task_context/connections.rs `MAX_REVIEWS` · no test found

#### Scenario: The history is full
- **WHEN** a feature has 128 recorded citation events and a caller sends a new `cite_source`
- **THEN** the request is refused with "feature citation history is full"

### Requirement: A citation can be withdrawn with attribution
The `withdraw_citation` operation SHALL retire the active citation named by `citation_revision` and record who withdrew it. A withdrawn citation SHALL no longer appear as a support on any read. Repeating the same withdrawal by the same author SHALL return `outcome: existing`.

Evidence: src/task_context/connections/source_review.rs `Task::record_source_citation` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: A withdrawn citation leaves the review
- **WHEN** a caller sends `withdraw_citation` with the feature's current revision, the `citation_revision` of an active citation and an `author`
- **THEN** a following `source_review` lists one support fewer for the claims that used it

#### Scenario: A retried withdrawal
- **WHEN** the same `withdraw_citation` request is sent again
- **THEN** the reply has `outcome` equal to `existing`

### Requirement: A withdrawal must name the citation that is still active
`withdraw_citation` SHALL return not-found when `citation_revision` names no recorded citation, and SHALL be refused with a conflict error when a later citation or another author's withdrawal has taken that citation's place.

Evidence: src/task_context/connections/source_review.rs `Task::record_source_citation` · no test found

#### Scenario: The citation was replaced first
- **WHEN** a claim's citation of an original is replaced by a newer citation of the same original, and a caller then withdraws the older `citation_revision`
- **THEN** the request is refused with "citation has been replaced"

### Requirement: Source review is asked at workspace scope
The `source_review` operation SHALL take a workspace ID and a question in `text`, and SHALL refuse a request that carries a `task_id`.

Evidence: src/task_context.rs `parse` · docs/validation.md "Release scope from a real owner note and spec edit — 2026-11-28"

#### Scenario: A feature-scoped review is rejected
- **WHEN** a caller sends `source_review` with a `task_id`
- **THEN** the request is refused as an invalid argument

### Requirement: The review question is bounded
`source_review` SHALL refuse a `text` that is blank or longer than 4,096 UTF-8 bytes.

Evidence: src/task_context/connections/source_review.rs `Engine::source_review` · no test found

#### Scenario: A blank question
- **WHEN** a caller sends `source_review` with `text` made only of spaces
- **THEN** the request is refused as a blank or oversized text field

### Requirement: Claims that need review are returned whatever the question says
`source_review` SHALL return every claim whose support, code links or declared dependency have changed, whether or not the question matches it, so the workspace review queue stays reachable with new vocabulary.

Evidence: src/task_context/connections/source_review.rs `Engine::source_review` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: A question in new words
- **WHEN** a cited source has been edited and a caller asks `source_review` "What requires review?"
- **THEN** the affected claims are returned with `review_status` equal to `needs_review`

### Requirement: Claims that match the question are returned and nothing else
`source_review` SHALL also return a claim when the question shares at least two significant words, ignoring common words and word endings, with one passage of its feature title, its text, a quote it cites or a wording saved with a citation. When no claim matches and none needs review, `claims` SHALL be empty.

Evidence: src/task_context/connections/source_review.rs `Engine::source_review` · tests/task_context.rs::follow_up_pages_only_matching_features_and_preserves_wording_provenance

#### Scenario: Nothing matches and nothing changed
- **WHEN** every support is current and a caller asks a question that shares no two significant words with any claim
- **THEN** `claims` is empty and `next_after_id` is null

### Requirement: Each returned claim is quoted with its evidence
Each claim returned by `source_review` SHALL name its feature, quote the claim's first 512 bytes with its author and source label, and give `review_status`, `question_match`, `supports` and `declared_dependency`.

Evidence: src/task_context/connections/source_review.rs `Engine::source_review` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: A dependent requirement is returned
- **WHEN** a requirement with a citation of its own and a declared dependency is returned by `source_review`
- **THEN** the row names the feature, quotes the requirement's text, and lists each support with the author of the passage it cites

### Requirement: Review status separates changed support, no support and current support
A returned claim's `review_status` SHALL be `needs_review` when any support or its declared dependency is not current, `no_confirmed_source` when nothing changed and the claim has no citation, declared dependency or code link, and `current` otherwise.

Evidence: src/task_context/connections/source_review.rs `Engine::source_review` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: A look-alike claim with nothing behind it
- **WHEN** a billing requirement shares words with the question but has no citation, dependency or code link
- **THEN** it is returned with `review_status` equal to `no_confirmed_source`

#### Scenario: Support was confirmed again
- **WHEN** every changed citation of a matching claim has been replaced by a citation of the corrected original
- **THEN** the claim is returned without `needs_review`

### Requirement: A claim whose own code link is not fresh needs review
`source_review` SHALL return a claim with `review_status` equal to `needs_review` when any code link saved on the claim is not fresh.

Evidence: src/task_context/connections/source_review.rs `Engine::source_review` · tests/task_context.rs::a_moved_rule_follows_its_bytes_and_other_stale_links_are_never_guessed

#### Scenario: The linked file is edited
- **WHEN** the indexed file behind a claim's code link is edited and reindexed, and a caller runs `source_review`
- **THEN** the claim is returned with `review_status` equal to `needs_review`

### Requirement: Each support keeps the cited words and its own status
Every support SHALL carry the originally cited quote with its author, source label and byte range, and a `status` of its own. A source edit SHALL NOT rewrite the cited quote, and one support changing SHALL NOT change the status of another.

Evidence: src/task_context/connections/source_review.rs `SourceCitation::evidence` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: One source changes and an independent one survives
- **WHEN** a requirement is supported by a meeting passage and by a specification passage, and the specification file is edited and reindexed
- **THEN** `source_review` lists the meeting support with `status` equal to `current`
- **AND** lists the specification support with a changed status, still quoting the words that were cited

### Requirement: An edited indexed original is reported as changed
A support whose original was captured from an indexed file SHALL have `status` `indexed_source_changed` once that file's indexed bytes differ from the captured version, and `current` while they do not.

Evidence: src/task_context/connections/source_review.rs `SourceCitation::evidence` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: The specification file is edited
- **WHEN** a file captured as an original is edited and reindexed, and a caller runs `source_review`
- **THEN** the support citing it has `status` equal to `indexed_source_changed`

### Requirement: A corrected original is reported as revised
A support SHALL have `status` `source_revised` when a later capture explicitly supersedes the cited one, including a correction saved under a different source label.

Evidence: src/task_context/connections/source_review.rs `SourceCitation::evidence` · tests/task_context.rs::shared_original_identity_survives_a_pasted_revision_but_never_resurrects_after_forget

#### Scenario: Pasted minutes are corrected and renamed
- **WHEN** a pasted original is superseded by a new capture with a different source label
- **THEN** the support's `status` is `source_revised`

### Requirement: A missing or recreated original is reported and never inherited
A support SHALL have `status` `missing_original` when its origin notebook or captured entry no longer exists, and `recreated_original` when the entry ID exists with a different `capture_revision`. Neither SHALL carry an original quote, a current excerpt or a quote comparison.

Evidence: src/task_context/connections/source_review.rs `SourceCitation::evidence` · tests/task_context.rs::shared_original_identity_survives_a_pasted_revision_but_never_resurrects_after_forget

#### Scenario: The notebook is forgotten
- **WHEN** the origin notebook is forgotten and a caller runs `source_review`
- **THEN** the support has `status` equal to `missing_original` and `quote_match` is null

#### Scenario: The same text is captured again
- **WHEN** the notebook is recreated and the same text captured again under the same entry ID
- **THEN** the support has `status` equal to `recreated_original` and its `original` is null

### Requirement: An original whose file left the index is reported as missing
A support SHALL have `status` `indexed_source_missing` when the file behind its indexed original has left the index, and SHALL then carry neither a current excerpt nor a quote comparison.

Evidence: src/task_context/connections/source_review.rs `SourceCitation::evidence` · docs/validation.md "Following a reviewed quote after an edit — 2026-11-25"

#### Scenario: The cited file is removed and reindexed
- **WHEN** the file an original was captured from is removed and the project is reindexed
- **THEN** the support reports the source as missing, with no comparison and no current excerpt

### Requirement: A capture replaced by a note or deselected is reported
A support SHALL have `status` `superseded` when the cited capture was superseded by an entry that is not itself a captured original, and `source_deselected` when the latest capture in its line of corrections is deselected.

Evidence: src/task_context/connections/source_review.rs `SourceCitation::evidence` · no test found

#### Scenario: The latest capture is deselected
- **WHEN** the cited original is deselected in its notebook and a caller runs `source_review`
- **THEN** the support has `status` equal to `source_deselected`

### Requirement: After an edit the cited words are compared with the current source by exact bytes
For a support with status `indexed_source_changed` or `source_revised`, `quote_match.status` SHALL be `unique` when the cited bytes occur exactly once in the current file or latest capture, `repeated` when they occur more than once, overlaps included, and `absent` when they do not occur.

Evidence: src/task_context/connections/source_review.rs `revised_excerpt` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: The sentence now appears twice
- **WHEN** the edited file contains the cited sentence twice
- **THEN** `quote_match` is `{"status":"repeated"}`

#### Scenario: The sentence was replaced
- **WHEN** the cited sentence is replaced by different words
- **THEN** `quote_match` is `{"status":"absent"}`

### Requirement: A unique match says whether the passage moved
For a unique match in the same indexed file or between two pasted captures, `quote_match.moved` SHALL be true when the passage's byte position changed and false when it did not. The claim SHALL stay `needs_review` either way.

Evidence: src/task_context/connections/source_review.rs `revised_excerpt` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: Text is added before the cited sentence
- **WHEN** a prefix is added to the indexed file ahead of the cited sentence and the file is reindexed
- **THEN** `quote_match` is `{"status":"unique","moved":true}` and the claim's `review_status` is `needs_review`

#### Scenario: Text is added after the cited sentence
- **WHEN** an appendix is added after the cited sentence
- **THEN** `quote_match` is `{"status":"unique","moved":false}` and the claim's `review_status` is `needs_review`

### Requirement: The current excerpt is labelled as the exact quote or a preview
`current_excerpt.role` SHALL be `exact_quote`, with only the cited bytes, for a unique match. Otherwise it SHALL be `position_preview`, showing up to 512 bytes of the current source from the passage's former position, or from the start when that position is gone.

Evidence: src/task_context/connections/source_review.rs `SourceCitation::evidence`, `excerpt_at` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: The sentence was replaced
- **WHEN** the cited sentence is replaced by different words in the indexed file
- **THEN** `current_excerpt.role` is `position_preview` and `current_excerpt.text` shows the replacement

#### Scenario: The sentence survives elsewhere
- **WHEN** the cited sentence occurs exactly once in the current file at a new position
- **THEN** `current_excerpt.role` is `exact_quote`

### Requirement: An excerpt from an indexed file can be retrieved
A `current_excerpt` taken from an indexed file SHALL carry a source `handle` for exactly the bytes shown, usable with `retrieve`.

Evidence: src/task_context/connections/source_review.rs `SourceCitation::evidence` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: Retrieving a moved sentence
- **WHEN** a caller passes the `handle` of a unique-match `current_excerpt` to `retrieve`
- **THEN** the bytes returned are exactly the originally cited sentence

### Requirement: An excerpt from a pasted capture can be reopened in its notebook
A `current_excerpt` taken from a pasted capture SHALL carry that capture's `entry_id` with the byte `offset` and `end` of the passage shown.

Evidence: src/task_context/connections/source_review.rs `SourceCitation::evidence` · tests/task_context.rs::shared_original_identity_survives_a_pasted_revision_but_never_resurrects_after_forget

#### Scenario: A moved passage in corrected minutes
- **WHEN** a pasted original is corrected so that the cited words sit after a new introduction
- **THEN** `current_excerpt` names the correcting capture's entry ID and gives the new byte `offset` and `end` of the words

### Requirement: A declared dependency reports the state of its decision
When a returned claim declares that it relies on a decision of another feature, `declared_dependency.status` SHALL be `current` while that decision is unchanged with fresh code links, `decision_source_changed` when one of its code links is not fresh, and `decision_changed` when it was superseded, removed or recreated.

Evidence: src/task_context/connections/source_review.rs `decision_supports` · docs/validation.md "Closing a shared decision review in two chats — 2026-11-28"

#### Scenario: The decision it relied on was replaced
- **WHEN** the referenced decision is superseded by a new decision and a caller runs `source_review`
- **THEN** the dependent requirement is returned as `needs_review` with `declared_dependency.status` equal to `decision_changed`

#### Scenario: The requirement is pointed at the new decision
- **WHEN** the requirement is superseded by one that relies on the current decision, and the caller asks again
- **THEN** the new requirement is returned with review status and dependency both `current`

### Requirement: A claim inherits the sources of the decision it relies on
While the decision a claim relies on still resolves, that decision's active citations SHALL be listed among the claim's supports, each marked with `via_decision`, and a change in one of them SHALL put the claim in `needs_review`.

Evidence: src/task_context/connections/source_review.rs `decision_supports` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: An inherited source changes
- **WHEN** a requirement relies on a decision, the decision cites a specification passage, and the specification is edited
- **THEN** the requirement is returned as `needs_review` with a support whose `via_decision` equals the decision reference

### Requirement: A saved team phrase finds its claim
`question_match` SHALL be `previously_confirmed_wording` when the question equals, ignoring surrounding spaces and letter case, the `wording` saved with one of the claim's supports whose original is still identifiable.

Evidence: src/task_context/connections/source_review.rs `Engine::source_review` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: The team's own phrase
- **WHEN** a citation was saved with the wording "Can we retire the parent?" and a caller asks `source_review` exactly that
- **THEN** the claim is returned with `question_match` equal to `previously_confirmed_wording`

### Requirement: A wording-only match asks for clarification and writes nothing
When a returned claim only shares words with the question, `clarification` SHALL ask which quoted claim is meant or whether the wording is unrelated. `source_review` SHALL NOT create, replace or withdraw a citation.

Evidence: src/task_context/connections/source_review.rs `Engine::source_review` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: A billing question borrows the same words
- **WHEN** a caller asks about retiring a parent account after billing closes
- **THEN** the reply carries a `clarification` question and lists the billing requirement with `no_confirmed_source`

### Requirement: A confirmed phrase on revised support asks whether it still holds
When a claim matched by `previously_confirmed_wording` needs review and no returned claim is a wording-only match, `clarification` SHALL ask whether the feature still relies on the revised source.

Evidence: src/task_context/connections/source_review.rs `Engine::source_review` · docs/validation.md "Shared-source review in a fresh desktop project chat — 2026-11-24"

#### Scenario: The cited specification was revised
- **WHEN** two claims match the team's saved phrase and their cited specification has been superseded by an edited capture
- **THEN** the reply asks whether the feature still relies on the revised source

### Requirement: Source review pages four claims at a time
`source_review` SHALL return at most four claims per reply, ordered by task ID and then entry ID, with a `next_after_id` when another qualifying claim remains. Passing it as `after_id` with the same question SHALL continue without repeating or skipping a claim.

Evidence: src/task_context/connections/source_review.rs `CLAIMS_PER_PAGE` · tests/task_context.rs::source_review_pages_all_claims_and_rejects_changed_snapshot_or_question

#### Scenario: Seven matching claims
- **WHEN** seven requirements match the question and a caller reads the first page and then the page after its `next_after_id`
- **THEN** the first page has four claims, the second has the remaining three starting with the fifth, and the second page's `next_after_id` is null

### Requirement: A continuation is valid only for the same question and saved state
`source_review` SHALL refuse an `after_id` with a conflict error when the question differs from the one that produced it or when a notebook write or an indexed source change has happened since.

Evidence: src/task_context/connections/source_review.rs `Engine::source_review` · tests/task_context.rs::source_review_pages_all_claims_and_rejects_changed_snapshot_or_question

#### Scenario: The question changes between pages
- **WHEN** a caller passes the first page's `next_after_id` with a different question
- **THEN** the request is refused

#### Scenario: A source is indexed between pages
- **WHEN** an indexed source changes after the first page and the caller passes its `next_after_id` with the same question
- **THEN** the request is refused with a conflict error

### Requirement: A value that is not a review cursor is refused
`source_review` SHALL refuse as an invalid argument an `after_id` that does not have the form of a value it returned.

Evidence: src/task_context/connections/source_review.rs `Engine::source_review` · no test found

#### Scenario: A task ID is passed as the cursor
- **WHEN** a caller sends `source_review` with `after_id` set to a plain task ID
- **THEN** the request is refused with "use the source_review cursor"

### Requirement: Each source review page scans a bounded amount of saved records
Each `source_review` reply SHALL scan at most 1 MiB of serialized notebook records, checking the request's cancellation and deadline between records, and SHALL return a `next_after_id` that resumes at the first unscanned notebook when the budget is reached.

Evidence: src/task_context/connections.rs `charge_scan_record` · tests/task_context.rs::follow_up_scan_budget_resumes_and_names_an_individually_oversized_task

#### Scenario: More than 1 MiB of notebooks
- **WHEN** the workspace holds more than 1 MiB of notebook records and a caller runs `source_review`
- **THEN** the first reply has a `next_after_id` and following it reaches a reply whose `next_after_id` is null

### Requirement: An oversized notebook is named and never skipped
When a single notebook record is larger than the 1 MiB page budget, `source_review` SHALL fail with an error that names that notebook and tells the caller to inspect it directly. It SHALL NOT skip the notebook or return a cursor that repeats it.

Evidence: src/task_context/connections.rs `charge_scan_record` · tests/task_context.rs::follow_up_scan_budget_resumes_and_names_an_individually_oversized_task

#### Scenario: Paging reaches the oversized notebook
- **WHEN** a caller follows `next_after_id` until the next notebook's record alone exceeds 1 MiB
- **THEN** every cursor before that point is distinct, and the request then fails with a message naming the notebook and the 1 MiB budget

### Requirement: A change brief gathers the features that rest on one notebook
`change_brief`, sent with a notebook's task ID, SHALL list every feature with a claim tied to that notebook by a citation of one of its originals, a declared dependency on one of its decisions, or a support inherited from such a decision. Shared wording SHALL NOT include a feature.

Evidence: src/task_context/connections/source_review/change_brief.rs `Task::change_brief` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: Two linked features and a bystander
- **WHEN** two features cite or depend on a notebook's originals, a billing feature only uses similar words, and a caller sends `change_brief` on the notebook
- **THEN** the brief has `complete` equal to true and lists the two linked features
- **AND** the billing feature does not appear

### Requirement: A change brief quotes each claim with its changed and surviving support
For each included claim the brief SHALL quote the claim, list its supports with their statuses, and set `status` to `needs_review` when a support, a code link or the declared dependency changed, otherwise `current`. Each quoted passage SHALL appear once in `originals`, referred to by zero-based position.

Evidence: src/task_context/connections/source_review/change_brief.rs `Task::change_brief` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: The cited specification was edited
- **WHEN** the specification two features rest on is edited and reindexed, and a caller sends `change_brief` on the notebook
- **THEN** each feature's claim has `status` equal to `needs_review`
- **AND** the brief contains the originally cited words, the current words marked `position_preview`, and the unchanged meeting passage

### Requirement: A change brief scans past unrelated notebooks
`change_brief` SHALL examine every notebook in the workspace within its scan limit and include only the linked ones, so a workspace full of unrelated features still yields a complete brief.

Evidence: src/task_context/connections/source_review/change_brief.rs `Task::change_brief` · tests/task_context.rs::change_brief_scans_past_unrelated_claims_and_refuses_oversized_input

#### Scenario: Sixty-five unrelated features and one linked
- **WHEN** the workspace holds 65 features that do not cite the notebook and one whose decision does
- **THEN** the brief is complete, lists only that feature's claim and quotes its cited passage

### Requirement: A change brief carries the open questions and decisions around the claims
The brief SHALL list each included feature's other selected, current decisions and open questions, and the notebook's own. A question that has been deselected SHALL no longer be listed.

Evidence: src/task_context/connections/source_review/change_brief.rs `Task::brief_decisions_and_questions` · docs/validation.md "One change brief from the release meeting and spec edit — 2026-11-28"

#### Scenario: A question is answered and deselected
- **WHEN** a feature's open question is deselected after its answer is saved, and a caller reads the notebook's `change_brief` again
- **THEN** the question is no longer in the brief

### Requirement: A change brief fits in 4,096 bytes or says it is incomplete
A complete `change_brief` reply SHALL be at most 4,096 UTF-8 bytes. When the linked evidence does not fit, the reply SHALL have `complete` equal to false, a `reason`, and a `next` instruction pointing to `source_review`, and SHALL contain no features or partial claims.

Evidence: src/task_context/connections/source_review/change_brief.rs `Task::change_brief` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: Linked evidence is too large
- **WHEN** the linked claims, passages and questions of a notebook serialize to more than 4,096 bytes
- **THEN** the reply has `complete` equal to false, has no `features` field, and its `next` text mentions `source_review`

#### Scenario: Linked evidence just fits
- **WHEN** the linked evidence serializes to just under 4,096 bytes
- **THEN** the reply has `complete` equal to true

### Requirement: A change brief scans at most 1 MiB of saved records
`change_brief` SHALL read at most 1 MiB of serialized notebook records in one read snapshot. Beyond that it SHALL return an incomplete reply whose `reason` names the scan budget, with no features.

Evidence: src/task_context/connections/source_review/change_brief.rs `Task::change_brief` · tests/task_context.rs::change_brief_scans_past_unrelated_claims_and_refuses_oversized_input

#### Scenario: Too many saved records to scan
- **WHEN** the workspace's notebook records exceed 1 MiB and a caller sends `change_brief`
- **THEN** the reply has `complete` equal to false, a `reason` that mentions the scan budget, and no `features` field

### Requirement: A change brief can include code links
With `include_code`, `change_brief` SHALL attach each included claim's code links as handle and status, and the governing decision's code links to the claim's dependency. A code link that is not fresh SHALL make the claim `needs_review`.

Evidence: src/task_context/connections/source_review/change_brief.rs `Task::change_brief` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: The guard file is unchanged
- **WHEN** a decision has a code link, another feature's requirement relies on that decision, and a caller sends `change_brief` with `include_code`
- **THEN** the decision's claim and the dependent claim's dependency both show the link with status `fresh`, and both claims are `current`

#### Scenario: The guard file is edited
- **WHEN** the linked file is edited and reindexed and the caller repeats the request
- **THEN** both show the link with status `stale` and both claims are `needs_review`

### Requirement: The reader view explains the evidence within the same limit
With `reader_view`, `change_brief` SHALL add an `evidence_key`, mark passages held in the notebook itself as `in_notebook`, and show each claim's author-supplied assertions under `asserted`. Quotes and statuses SHALL match the plain brief and the 4,096-byte limit SHALL still apply.

Evidence: src/task_context/connections/source_review/change_brief.rs `Task::reader_brief` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: A reader handoff
- **WHEN** a caller sends `change_brief` with `reader_view` on a notebook whose meeting passage supports a claim that carries the assertion `copy.retention` equals `keep`
- **THEN** the reply has an `evidence_key`, the claim shows `asserted.equals` with `copy.retention` set to `keep`, the meeting passage is marked `in_notebook`, and the reply is under 4,096 bytes

### Requirement: The reader view does not repeat a record's address
In the reader view, a later passage from the same notebook entry as an earlier one SHALL refer to the earlier passage with `same_source_as` and keep its own offset and quote.

Evidence: src/task_context/connections/source_review/change_brief.rs `Task::reader_brief` · no test found

#### Scenario: Two passages of one original
- **WHEN** two claims cite different passages of the same captured original and a caller reads the reader view
- **THEN** the second passage carries `same_source_as` with the position of the first and omits the repeated author and source label

### Requirement: A saved brief can be refreshed by digest
With `include_sha256`, a complete brief SHALL carry `sha256`, the SHA-256 of the brief serialized without that field. A later request passing it as `if_sha256` SHALL get only the workspace, the notebook, `unchanged: true` and the digest when the brief is identical.

Evidence: src/task_context/connections/source_review/change_brief.rs `Task::change_brief` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: Nothing changed
- **WHEN** a caller reads a brief with `include_sha256` and then sends the same options with `if_sha256` set to the returned digest
- **THEN** the reply has `unchanged` equal to true, the same `sha256`, and no `features`

#### Scenario: The digest is not asked for
- **WHEN** a caller sends `change_brief` without `include_sha256` or `if_sha256`
- **THEN** the reply has no `sha256` field

### Requirement: A digest mismatch returns the current brief
When `if_sha256` does not match, `change_brief` SHALL return the current brief with its own digest. A source status change at the same notebook revision, or a different choice of `reader_view` or `include_code`, SHALL count as different content.

Evidence: src/task_context/connections/source_review/change_brief.rs `Task::change_brief` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: A linked code file changed but the notebook did not
- **WHEN** an indexed file behind a linked claim is edited and the caller refreshes with the old digest
- **THEN** the reply is a complete brief at the same notebook revision with a different `sha256`

#### Scenario: The digest of another view
- **WHEN** a caller passes the digest of a brief read with `include_code` to a request without `include_code`
- **THEN** the reply is a complete brief with a different `sha256`

### Requirement: A malformed digest is refused
`change_brief` SHALL refuse an `if_sha256` that is not 64 lowercase hexadecimal characters.

Evidence: src/task_context/connections/source_review/change_brief.rs `Task::change_brief` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: A word instead of a digest
- **WHEN** a caller sends `change_brief` with `if_sha256` set to "invalid"
- **THEN** the request is refused

### Requirement: A digest never replaces evidence or vouches for an incomplete brief
An incomplete brief SHALL never be answered with `unchanged`. When adding `sha256` would push a complete brief past 4,096 bytes, the digest SHALL be left out and the evidence kept.

Evidence: src/task_context/connections/source_review/change_brief.rs `Task::change_brief` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: A brief at the byte limit
- **WHEN** a complete brief is within a few bytes of 4,096 and the caller asks for `include_sha256`
- **THEN** the reply equals the brief read without the option

#### Scenario: Refreshing an incomplete brief
- **WHEN** a caller passes the digest of an incomplete reply as `if_sha256` while the brief is still too large
- **THEN** the same incomplete reply is returned, not `unchanged`

### Requirement: A change brief shows the earlier passage after a correction
When a claim's active citation replaced a citation of an earlier capture of the same original, with no withdrawal in between, its support SHALL also point at the earlier adopted passage as `previous_original`.

Evidence: src/task_context/connections/source_review/change_brief.rs `SourceCitation::brief_support` · no test found

#### Scenario: The claim was re-cited from the corrected original
- **WHEN** a claim first cited an original and then cited its correction, and a caller sends `change_brief` on the notebook
- **THEN** the support refers to the current passage and, as `previous_original`, to the passage cited before

### Requirement: A change brief shows the history of a retired decision
When a claim still relies on a superseded decision that belonged to the notebook or cited it, its dependency SHALL carry a `history` with the retired decision's words and, when one exists, the current successor. A decision recreated under a reused entry ID SHALL NOT be followed.

Evidence: src/task_context/connections/source_review/change_brief.rs `retired_rule` · no test found

#### Scenario: A requirement still points at a retired decision
- **WHEN** a notebook decision is superseded while another feature's requirement still relies on the old one, and a caller sends `change_brief` on the notebook
- **THEN** the requirement is `needs_review` and its dependency shows the old decision's words and the successor

### Requirement: Decision lookups carry the state of the decision's cited originals
A decision returned by `find_decisions` or described by `decision_uses` SHALL carry `directly_cited_originals`: `current` when every active citation of it is current and `needs_review` when any is not. The field SHALL be absent when the decision has no active citation.

Evidence: src/task_context/connections/source_review.rs `Task::describe_cited_originals` · tests/task_context.rs::first_encounter_follows_only_current_declared_reasons_and_separates_loose_wording

#### Scenario: The cited original is current
- **WHEN** a decision cites a current original and a caller runs `find_decisions` with a matching question
- **THEN** the decision candidate has `directly_cited_originals` equal to `current`

#### Scenario: The cited original is corrected
- **WHEN** that original is superseded by a corrected capture and the caller asks again
- **THEN** the candidate has `directly_cited_originals` equal to `needs_review`

### Requirement: A named-feature lookup shows one changed support
`find_decisions` called with `feature_title`, and `decision_uses`, SHALL show one changed citation of the decision as `changed_support`, with the original quote, the current excerpt and the quote comparison.

Evidence: src/task_context/connections/source_review.rs `mark_cited_originals` · tests/task_context.rs::first_encounter_follows_only_current_declared_reasons_and_separates_loose_wording

#### Scenario: The lookup names the feature
- **WHEN** a decision's cited original was superseded by a correction and a caller runs `find_decisions` with `feature_title`
- **THEN** the candidate's `changed_support` quotes the original passage, shows the correction as a `position_preview` and reports `quote_match.status` as `absent`

### Requirement: A dependent shows its own current support and whether it is a separate original
For a confirmed dependent in `decision_uses` that has a current citation of its own, the result SHALL show one as `current_support`, preferring an original the decision does not cite, with `same_capture_lineage_as_decision` saying whether the decision cites that same original or a correction of it.

Evidence: src/task_context/connections/source_review.rs `Task::describe_cited_originals` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: The dependent cites a separate meeting
- **WHEN** a decision cites a specification and its dependent requirement cites a meeting passage
- **THEN** the dependent's `current_support` quotes the meeting with `same_capture_lineage_as_decision` false

#### Scenario: Both cite the same meeting
- **WHEN** the decision and the dependent both cite the same captured meeting passage
- **THEN** `current_support.same_capture_lineage_as_decision` is true

#### Scenario: The meeting notebook is forgotten and recreated
- **WHEN** the dependent cites the recreated capture while the decision's citation still names the forgotten one
- **THEN** `current_support.same_capture_lineage_as_decision` is false

#### Scenario: The dependent's last current citation is withdrawn
- **WHEN** the dependent's only current citation is withdrawn
- **THEN** `current_support` is null

### Requirement: Surviving support does not clear a dependent's review flag
`needs_source_review` on a confirmed dependent in `decision_uses` SHALL be true when any direct citation of the decision or of the dependent's requirement is not current, even while another citation is.

Evidence: src/task_context/connections/dependents.rs `Task::decision_uses` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: The decision's source changed
- **WHEN** a decision's cited specification is edited while its dependent's own meeting citation is unchanged
- **THEN** the dependent has `needs_source_review` true and `directly_cited_originals` equal to `current`

#### Scenario: One of the dependent's two sources changed
- **WHEN** the dependent cites a meeting and a specification, and the specification is edited
- **THEN** the dependent has `needs_source_review` true and `directly_cited_originals` equal to `needs_review`

### Requirement: The project review reports source changes behind entries nobody edited
Each `review_brief` row SHALL include the state of the entry's code links, of its active citations and of the decision it relies on. A change in any of them since the last `mark_reviewed` SHALL return the entry to the brief although the entry itself was not edited.

Evidence: src/task_context/connections/source_review/project_review.rs `review_row` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: A guard file changes after the review was marked
- **WHEN** the project review has been marked as reviewed, the file behind a decision's code link is then edited and reindexed, and a caller sends `review_brief`
- **THEN** the brief lists the decision with `source_status` equal to `needs_review`
- **AND** lists the requirement that relies on it with `relies_on.status` equal to `decision_source_changed`
