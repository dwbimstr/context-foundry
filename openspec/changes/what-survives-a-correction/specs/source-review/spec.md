## ADDED Requirements

### Requirement: A change brief continues on a page scoped to its notebook
A `change_brief` page that is not the last SHALL carry `next_after_id`. Sending the same request with `after_id` set to it SHALL return the next page of the same brief.

Evidence: change_brief.rs `Task::change_brief`, `Brief::pack` · tests/task_context.rs::change_brief_pages_whole_features_with_a_notebook_scoped_cursor

#### Scenario: Two pages
- **WHEN** three features cite a notebook, the first two fit one page and all three do not, and a caller sends `change_brief` with `reader_view`
- **THEN** the first page lists the first two features and `next_after_id`, and the same request with `after_id` returns the third feature with `complete` equal to true

### Requirement: A change brief continuation is refused when its notebook's evidence changes
A `change_brief` cursor SHALL be refused with a conflict when the notebook, a linked feature, the source revision or, with `memory_id`, the copy or its approval changed since it was issued, or when the request's options differ. A write to an unlinked notebook SHALL NOT refuse it. A malformed cursor SHALL be an invalid argument.

Evidence: change_brief.rs `cursor_offset` · tests/task_context.rs::change_brief_pages_whole_features_with_a_notebook_scoped_cursor

#### Scenario: A linked feature is edited between pages
- **WHEN** a caller reads the first page, a linked feature is then edited, and the caller sends the second-page request
- **THEN** the request is refused with a conflict that says to restart `change_brief`

#### Scenario: An unrelated notebook is edited between pages
- **WHEN** a caller reads the first page, a notebook with no claim linked to the brief is then edited, and the caller sends the second-page request
- **THEN** the second page is returned

#### Scenario: Another view
- **WHEN** a caller sends a cursor read with `reader_view` in a request without `reader_view`
- **THEN** the request is refused with a conflict

### Requirement: A change brief lists features that need a decision first
`change_brief` SHALL order features by action (`needs_decision`, then `needs_person`, then `stands`) and then by task ID, across all pages of one brief.

Evidence: change_brief.rs `Task::change_brief` · tests/task_context.rs::change_brief_reports_each_feature_action_and_reason

#### Scenario: The feature that needs a decision comes first
- **WHEN** one linked feature needs a decision and another, earlier by task ID, stands
- **THEN** the first page lists the feature that needs a decision first

### Requirement: Each feature in a change brief carries an action
Each `change_brief` feature SHALL carry `action`: `needs_decision` if any claim is `needs_review`, else `needs_person` if it lists a selected open question, else `stands`. The action is a derived label: it SHALL NOT change any status, and SHALL NOT state that anything may be archived.

Evidence: change_brief.rs `feature_action` · tests/task_context.rs::change_brief_reports_each_feature_action_and_reason

#### Scenario: A spec correction that was not re-cited
- **WHEN** a decision cites a specification capture that is corrected by a new capture without re-citing, and a requirement in another feature relies on that decision
- **THEN** both features have `action` equal to `needs_decision`

#### Scenario: A requirement that relies on another decision
- **WHEN** a third feature's requirement cites an unchanged meeting capture of the notebook and relies on a decision that cites no changed passage
- **THEN** that feature has `action` equal to `stands`

#### Scenario: An open question
- **WHEN** a feature's claims are all current and it lists a selected open question
- **THEN** its `action` is `needs_person`

### Requirement: Every feature action names its reasons
Each `change_brief` feature SHALL carry one to four `reasons`, each an entry ID and a `why`: `support_changed`, `link_not_fresh`, `decision_changed` or `decision_source_changed` for `needs_decision`; `open_question` for `needs_person`; for `stands`, `support_revised_and_recited` (with `original` and `previous_original` indices) per support carrying `previous_original`, then `supports_current`.

Evidence: `feature_action` · task_context.rs::stands_lists_re_cited_support_first

#### Scenario: A correction that was not re-cited
- **WHEN** a decision's specification capture is corrected without re-citing
- **THEN** the decision's feature names `support_changed` for the decision

#### Scenario: A correction that was re-cited
- **WHEN** a decision's specification capture is corrected and the decision is re-cited from the correction, and a requirement in another feature relies on the decision
- **THEN** the decision's feature has `action` equal to `stands` with reason `support_revised_and_recited` whose `original` and `previous_original` resolve to the corrected and the earlier passage on that page
- **AND** the requirement's feature has `action` equal to `stands` with reason `supports_current`

#### Scenario: A re-cited claim after four current ones
- **WHEN** a feature that stands has five claims and only the last has a re-cited support
- **THEN** its first reason is `support_revised_and_recited` for that claim, followed by `supports_current` for the first three

#### Scenario: A retired decision
- **WHEN** the relied-on decision is superseded
- **THEN** the dependent feature has `action` equal to `needs_decision` with reason `decision_changed`

### Requirement: A claim that needs review counts its current supports
A `needs_review` claim in `change_brief` or `source_review` SHALL carry `surviving_support.current`, the number of its direct and inherited supports whose status is `current`. Other claims SHALL NOT carry `surviving_support`.

Evidence: source_review.rs `surviving_support`, `Engine::source_review` · change_brief.rs `Task::change_brief` · tests/task_context.rs::change_brief_counts_surviving_support · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: A meeting passage survives a specification edit
- **WHEN** a requirement cites a meeting passage and relies on a decision whose only citation is a specification passage, the specification is edited and reindexed, and a caller sends `change_brief` on the meeting's notebook
- **THEN** the requirement has `status` equal to `needs_review` and `surviving_support.current` equal to 1

#### Scenario: Inherited supports are counted
- **WHEN** a requirement cites a meeting passage and relies on a decision that cites a specification passage and a closure note, and the specification capture is corrected without re-citing
- **THEN** the requirement has `surviving_support.current` equal to 2 and the decision's claim has `surviving_support.current` equal to 1

#### Scenario: Nothing survives
- **WHEN** a decision's only citation is of the edited specification and a caller sends `change_brief`
- **THEN** the decision's claim has `status` equal to `needs_review` and `surviving_support.current` equal to 0

#### Scenario: A current claim carries no count
- **WHEN** no support, code link or dependency of a claim changed and a caller runs `source_review` with a question that matches it
- **THEN** the claim has `review_status` equal to `current` and no `surviving_support` field

### Requirement: A claim that needs review says whether a current support is on a separate capture lineage
`surviving_support.separate_capture_lineage` SHALL be true when a current support cites an original whose capture lineage no changed support of the claim shares, else false. A missing or recreated original has no lineage. It SHALL NOT change the claim's status.

Evidence: source_review.rs `surviving_support` · tests/task_context.rs::change_brief_counts_surviving_support · tests/task_context.rs::surviving_support_marks_a_correction_of_the_changed_original_as_the_same_lineage

#### Scenario: The surviving passage is from another original
- **WHEN** a requirement's meeting support is current and its inherited specification support changed
- **THEN** `surviving_support.separate_capture_lineage` is true and the claim is still `needs_review`

#### Scenario: A contradicting correction stays open
- **WHEN** a decision cites a specification passage and a closure note, and the specification is corrected by a capture that contradicts the decision
- **THEN** the decision is not superseded, and its claim is `needs_review` with the closure counted on a separate capture lineage

#### Scenario: The surviving passage is a correction of the changed original
- **WHEN** a requirement and the decision it relies on both cite one captured meeting, the meeting is corrected by a new capture, and only the requirement is re-cited from the correction
- **THEN** the requirement is `needs_review` with `surviving_support.current` equal to 1 and `surviving_support.separate_capture_lineage` false

#### Scenario: A recapture under reused IDs is a separate lineage
- **WHEN** the notebook is recreated, its meeting recaptured under the same entry ID, and a requirement re-cited from it while its decision's support is `recreated_original`
- **THEN** `surviving_support` is `{current:1, separate_capture_lineage:true}`, matching `same_capture_lineage_as_decision:false`

### Requirement: A change brief does not quote a decision twice on one page
When a claim relies on a decision that is an earlier claim on the same page, its dependency SHALL carry `claim` with that claim's feature and claim positions instead of an `original` passage. A decision on another page or in a later feature SHALL still be quoted.

Evidence: change_brief.rs `earlier_claim` · tests/task_context.rs::change_brief_refers_to_an_earlier_claim_instead_of_requoting_it · tests/task_context.rs::change_brief_quotes_a_decision_of_a_later_feature

#### Scenario: A requirement relies on a decision shown above it
- **WHEN** a notebook's brief lists a decision and, later on the same page, a requirement with different wording that relies on it
- **THEN** the requirement's dependency has `claim` and no `original`, and the decision's words occur once in the reply

#### Scenario: A requirement in an earlier feature relies on a later feature's decision
- **WHEN** the feature holding the requirement is listed before the feature holding the decision
- **THEN** the requirement's dependency quotes the decision as an `original` passage

### Requirement: A cut dependency quote stays marked in a change brief
A passage that a change brief quotes from a cut record SHALL keep `quote_complete` equal to false and `original_bytes`.

Evidence: change_brief.rs `passage_id` · tests/task_context.rs::source_review_marks_a_cut_claim_and_dependency

#### Scenario: A long relied-on decision
- **WHEN** a requirement relies on a decision longer than 512 bytes and a caller sends `change_brief`
- **THEN** the dependency's passage has `quote_complete` equal to false and `original_bytes` equal to the decision's length

### Requirement: A change brief can report the archive guard's facts for one named copy
With `memory_id`, the first `change_brief` page, or a scan-budget reply, SHALL carry `copy`: ID, revision, guard `status`, approval revision and reviewer, or `status` `not_live` if none is live. `copy` SHALL carry no action, permission or feature link; the brief SHALL NOT write, approve or archive.

Evidence: tests/memory.rs::same_request_reports_the_guard_facts_and_archives_only_the_approved_revision · tests/task_context.rs::change_brief_scans_past_unrelated_claims_and_refuses_oversized_input

#### Scenario: The reviewer approved the current revision
- **WHEN** the copy's reviewer approved its current revision r and a caller sends `change_brief` with `memory_id`
- **THEN** `copy.status` is `approved` with `copy.approval.revision` r, and a separate `archive_copy` at r returns `archived`

#### Scenario: The copy was edited after approval
- **WHEN** the reviewer approved revision r, the copy was then updated to r+1, and the caller sends the same request
- **THEN** `copy.status` is `approval_required` with `copy.approval.revision` r, a separate `archive_copy` at r+1 is refused, and the copy stays live at r+1

#### Scenario: A governing decision lost its support while the copy is approved
- **WHEN** the copy is approved at its current revision and a linked decision's cited specification was corrected without re-citing
- **THEN** `copy.status` is `approved`, the decision's feature is reported on its own, and no field joins the two

#### Scenario: The full approval stays with archive_status
- **WHEN** the stored approval records its provenance and a caller sends `change_brief` with `memory_id`
- **THEN** `copy.approval` carries only the revision and the reviewer, cut to 64 bytes with `reviewer_complete` false when longer, and the read-only `memory archive_status` returns the whole receipt

#### Scenario: Earlier receipts stay readable
- **WHEN** an earlier `archived-copy` receipt exists in either state
- **THEN** `peek` returns it unchanged

#### Scenario: The scan budget stops the brief
- **WHEN** the notebook records exceed the 1 MiB scan budget and the caller sends `change_brief` with `memory_id`
- **THEN** the incomplete reply carries `copy` with the same facts

### Requirement: Page boundaries do not depend on the copy's state
With `memory_id`, the page that carries `copy` SHALL keep a fixed size for it, the largest `copy`. For one snapshot and one `memory_id`, page boundaries SHALL be the same whether the copy is not live, approved or edited after approval.

Evidence: tests/memory.rs::same_request_reports_the_guard_facts_and_archives_only_the_approved_revision, copy_states_share_page_boundaries_inside_the_reservation_band, naming_a_copy_keeps_the_plain_first_page_whose_features_leave_room_for_a_compact_copy

#### Scenario: Three copy states
- **WHEN** the same paged `change_brief` request names a copy that is not live, approved, or edited after approval
- **THEN** each page lists the same features in the same order in all three states

#### Scenario: Two features with room for the reservation
- **WHEN** two features fill page 1 to about 3.5 KB without `memory_id`, leaving room for the reservation, and a third follows on page 2
- **THEN** in every copy state page 1 delivers the same two features and the brief keeps its two pages, as without `memory_id`

#### Scenario: A page boundary inside the reservation
- **WHEN** two features fit one page beside the smallest copy but not beside the reservation
- **THEN** in every copy state page 1 delivers the first and page 2 the second

### Requirement: A named copy rides on the first page with room
With `memory_id`, `copy` SHALL be on the first page that has the fixed reservation to spare beside the features that page delivers anyway, and each earlier page SHALL carry `copy_follows` true. Naming a copy SHALL then add no page and move no feature. Only when no page has that room SHALL page 1 reserve it.

Evidence: change_brief.rs `Brief::pages`, `Task::change_brief` · tests/memory.rs::a_named_copy_rides_on_the_first_page_with_room_and_adds_no_page

#### Scenario: A full first page and a second page with room
- **WHEN** two features fill page 1 to within the reservation, a third follows on page 2, and the caller names a copy
- **THEN** page 1 delivers the same two features with `copy_follows` true and no `copy`, page 2 delivers the third with `copy`, and the brief keeps its two pages in every copy state

### Requirement: The copy reservation never shortens or omits a feature
With `memory_id`, when no page has room for the reservation, a first feature that fits an empty later page but not page 1 beside the `copy` reservation SHALL start page 2 whole. Page 1 then carries only the header, `copy`, `omitted` and the notebook's own rows, and is the one non-final page that delivers no feature.

Evidence: change_brief.rs `Brief::fill` · tests/memory.rs::naming_a_copy_moves_a_first_feature_too_large_for_its_reservation_to_page_two_whole

#### Scenario: A first feature too large beside the reservation
- **WHEN** the only linked feature fits an empty page but not page 1 beside the copy reservation
- **THEN** page 2 delivers it whole, byte-identical to the brief without `memory_id`, and no page marks it `claims_only` or `oversized`

### Requirement: A change brief names every feature it did not deliver
A `change_brief` page that does not finish the brief SHALL list under `omitted` each linked feature not delivered so far, with task ID, title, revision, action and reasons, at most eight rows within 1,024 bytes plus `omitted_count`. Each page that is not the last SHALL deliver at least one feature or one `oversized` row.

Evidence: change_brief.rs `Brief::render` · tests/task_context.rs::change_brief_pages_whole_features_with_a_notebook_scoped_cursor, omitted_row_fits_with_longest_ids

#### Scenario: The third feature is on the next page
- **WHEN** a first page delivers two of three linked features
- **THEN** `omitted` names the third feature with its revision, action and reasons

#### Scenario: A row with the longest IDs
- **WHEN** the first omitted row with all its reasons would exceed 1,024 bytes
- **THEN** the row is listed with a prefix of its reasons and the count of the rest in `reasons_cut`

### Requirement: An oversized feature is shortened to its claims before it is omitted
A feature too large for an empty page SHALL be delivered with its claims only, marked `claims_only` with the count left out. If its claims alone do not fit, it SHALL be in `omitted` with `oversized` true and the brief SHALL NOT be complete. An empty page holds only the header, `omitted` and, on page 1, the notebook's own decisions and questions.

Evidence: change_brief.rs `Brief::fill` · tests/task_context.rs::change_brief_pages_whole_features_with_a_notebook_scoped_cursor

#### Scenario: A large question on one feature
- **WHEN** one linked feature lists a question that makes it larger than an empty page, and its claims alone fit
- **THEN** the feature is delivered with its claims, `claims_only` and the count of what was left out

#### Scenario: One feature is too large even as claims
- **WHEN** one linked feature's claims alone serialize to more than an empty page holds
- **THEN** no page carries it, `omitted` lists it with `oversized` equal to true and its reasons, and no page has `complete` equal to true

### Requirement: Notebook questions that crowd out every feature are cut and marked
When the notebook's own decisions and questions leave room for no feature on the first page, the brief SHALL cut them, set `notebook_questions_complete` to false and give the count left out. A feature too large even without them SHALL be `oversized` and cause no cut.

Evidence: change_brief.rs `Brief::fill` · tests/task_context.rs::change_brief_keeps_notebook_questions_beside_an_oversized_first_feature

#### Scenario: An oversized first feature beside a short question
- **WHEN** the first linked feature is too large even as claims for a page without the notebook's questions, and the notebook has one short open question
- **THEN** the first page delivers the question without `notebook_questions_complete`, and `omitted` lists the feature with `oversized` equal to true

#### Scenario: A notebook with long open questions
- **WHEN** the notebook's own open questions alone serialize to more than 4,096 bytes
- **THEN** the first page carries a cut list with `notebook_questions_complete` equal to false and at least one feature or `oversized` row

## MODIFIED Requirements

### Requirement: A change brief fits in 4,096 bytes or says it is incomplete
Every `change_brief` page SHALL be at most 4,096 UTF-8 bytes and hold whole or claims-only features. When the linked features do not all fit, a page SHALL have `complete` false, a `reason` and `next_after_id`. Only the last page of a brief that delivered every feature in full SHALL be `complete`. Overflow SHALL NOT send the reader to `source_review`.

Evidence: tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: Linked evidence is too large
- **WHEN** the linked claims, passages and questions of a notebook serialize to more than 4,096 bytes
- **THEN** the first page has `complete` equal to false, whole features within 4,096 bytes and `next_after_id`, and its `next` text does not mention `source_review`

#### Scenario: Linked evidence just fits
- **WHEN** the linked evidence serializes to just under 4,096 bytes
- **THEN** the reply has `complete` equal to true and no `omitted`

### Requirement: A change brief shows the history of a retired decision
When a claim still relies on a superseded decision that belonged to the notebook or cited it, its dependency SHALL carry a `history` with the retired decision's words and, when one exists, the current successor. A decision recreated under a reused entry ID SHALL NOT be followed.

Evidence: change_brief.rs `retired_rule` · tests/task_context.rs::shared_originals_report_direct_and_inherited_impact_after_an_indexed_edit

#### Scenario: A requirement still points at a retired decision
- **WHEN** a notebook decision is superseded while another feature's requirement still relies on the old one, and a caller sends `change_brief` on the notebook
- **THEN** the requirement is `needs_review` and its dependency shows the old decision's words and the successor

#### Scenario: The requirement's own meeting support survives the retirement
- **WHEN** that requirement also cites a meeting passage of the notebook, and its decision is superseded
- **THEN** its dependency has `status` equal to `decision_changed` with `history.historical` quoting the retired words and `history.successor` quoting the new decision
- **AND** its meeting support is `current`, and `surviving_support` has `current` equal to 1 and `separate_capture_lineage` true, because a retired decision passes on no inherited support
