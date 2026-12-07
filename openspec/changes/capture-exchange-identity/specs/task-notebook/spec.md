## MODIFIED Requirements

### Requirement: Handoff creates a notebook at revision zero and otherwise names the current revision
A `handoff` with `expected_revision` 0 SHALL create the notebook under its `title`. On an existing notebook it MUST name the current revision and the same title or fail with `conflict`, except for an identical retry. Its `supersedes` SHALL apply to the decision entry.

Evidence: src/task_context.rs `Engine::task_mutate` (`Command::Handoff`) and `Handoff::entry` · tests/task_context.rs::handoff_commits_original_decision_and_question_as_one_revision

#### Scenario: Replaying a first handoff is refused
- **WHEN** a caller sends a `handoff` with `expected_revision` 0 after the notebook exists, with the same title and a different decision
- **THEN** the request fails with `conflict` and no entries are added

#### Scenario: A later handoff corrects the decision
- **WHEN** a caller sends `handoff` with the current revision, a new decision and `supersedes` set to the earlier `decision_entry_id`
- **THEN** a higher revision is returned and `inspect` still lists the earlier decision

## ADDED Requirements

### Requirement: New capture fields change its identity only when supplied
`capture` MAY carry `turn_id`, `role`, `answers` and `closes`. Each SHALL be part of the capture's identity only when supplied, so a capture without them keeps the ID it had before they existed and an exact retry still returns `outcome: existing`.

Evidence: src/task_context/capture.rs `Entry::capture_id` · tests/task_context.rs::exchange_turns_keep_identical_replies_apart_and_retries_single

#### Scenario: The same reply to two different offers is kept twice
- **WHEN** a caller captures two assistant turns A and B, then captures "Keep that one." twice with the same `source` and `author`, once with `answers` set to A and once to B
- **THEN** two different `entry_id` values are returned and `render` shows each reply with the entry it answers

#### Scenario: A capture without the new fields keeps its old ID
- **WHEN** a caller captures text with only `source`, `text` and `author`
- **THEN** the returned `entry_id` equals the ID the same request produced before turn identity existed

### Requirement: One turn ID holds one text
`turn_id` is the client's own identity for a turn, 1 to 256 bytes without control characters, accepted only on a captured original. A `turn_id` already held by a current captured original with other text SHALL be refused with `conflict`, unless the new capture names that original in `supersedes`.

Evidence: src/task_context.rs `Engine::task_mutate` and `entry_valid` · tests/task_context.rs::exchange_turns_keep_identical_replies_apart_and_retries_single

#### Scenario: A retried turn stays one capture
- **WHEN** a caller captures a turn with `turn_id` "m-7" and sends the identical request again with the revision it held before
- **THEN** the second reply has `outcome: existing` with the first `entry_id` and `capture_revision`, and `inspect` lists one entry for the turn

#### Scenario: One turn ID with other words is refused
- **WHEN** a caller captures `turn_id` "m-7" again at the current revision with different text and no `supersedes`
- **THEN** the request fails with `conflict` and the revision is unchanged

#### Scenario: Two turns with the same words stay apart
- **WHEN** a caller captures "Yes." with `turn_id` "m-8" and again with `turn_id` "m-9", same `source` and `author`
- **THEN** two different `entry_id` values are returned

#### Scenario: One turn under two sources
- **WHEN** a turn is held under source "chat" and a caller captures the same `turn_id` under source "export", once with the same text and once with other text
- **THEN** the same text is saved as a second entry and the other text fails with `conflict`

#### Scenario: A turn ID on an entry that is not a capture
- **WHEN** a caller adds an ordinary entry with `turn_id` through `apply`
- **THEN** the request fails with `invalid_argument`

### Requirement: An entry may state the role of its speaker
An entry added by `apply`, `capture` or `handoff` MAY carry `role`: `operator`, `assistant` or `tool`, kept apart from the free-text `author`. Any other value SHALL be refused with `invalid_argument`. An omitted role SHALL stay absent: Foundry MUST NOT fill one in or report the entry as the operator's words.

Evidence: src/task_context.rs `Role` and `Entry` (any other value fails at `parse`) · tests/task_context.rs::speaker_role_is_typed_and_never_defaulted

#### Scenario: An unknown role is refused
- **WHEN** a caller adds an observation with `role: "system"`
- **THEN** the request fails with `invalid_argument` and the revision is unchanged

#### Scenario: A missing role stays missing
- **WHEN** a caller captures a turn without `role` and sends `render` and `inspect`
- **THEN** the entry carries no `role` in either reply, while its `author` is `unknown`

### Requirement: Readbacks report a saved role
`render`, `inspect`, `peek`, `search` hits and review advice SHALL report an entry's `role` beside its `author` whenever one was saved.

Evidence: src/task_context.rs `StoredEntry::with_assertions` · tests/task_context.rs::speaker_role_is_typed_and_never_defaulted

#### Scenario: The same words from two speakers stay distinguishable
- **WHEN** a caller saves "Use the signed receipt." once with `role: "assistant"` and once with `role: "operator"` under different entry IDs and sends `render`
- **THEN** both entries are shown, one with `role: "assistant"` and one with `role: "operator"`

### Requirement: An entry may name the entry it answers
An entry added by `apply`, `capture` or `handoff` MAY carry `answers`, naming an entry already in the notebook or added earlier in the same batch. A missing entry, or the entry itself, SHALL be refused with `invalid_argument` and nothing in the batch is saved. Readbacks SHALL report `answers`.

Evidence: src/task_context.rs `entry_valid` and `Task::valid` · tests/task_context.rs::exchange_turns_keep_identical_replies_apart_and_retries_single

#### Scenario: A reply to an unknown entry is refused
- **WHEN** a caller captures a reply whose `answers` names an entry ID the notebook does not hold
- **THEN** the request fails with `invalid_argument` and `inspect` shows the same revision

### Requirement: A handoff may state its role and the question its decision answers
`handoff` MAY carry `role`, which SHALL apply to every entry it saves, and `answers`, which SHALL apply to its decision. Without them a handoff saves the same entries with the same IDs as before.

Evidence: src/task_context.rs `Handoff::entry` · tests/task_context.rs::handoff_commits_original_decision_and_question_as_one_revision

#### Scenario: A handoff decision answers an open question
- **WHEN** a caller sends `handoff` at the current revision with `role: "operator"`, a decision and `answers` naming an open question
- **THEN** `render` shows the question with `question_state: "answered"` and the decision with `role: "operator"`

### Requirement: A decision that names a question answers it
When a current decision names a question in `answers`, the question SHALL have `question_state: "answered"` with that decision as its closing entry. Another entry that names a question without `closes` is a reply and leaves it `open`. A question no current entry closes is `open`, selected or not.

Evidence: src/task_context.rs `Task::question_closer` and `Task::with_question_state` · tests/task_context.rs::questions_close_as_answered_declined_or_abandoned_and_keep_identity_when_reworded

#### Scenario: A decision closes the question it names
- **WHEN** a caller adds a question and then a decision whose `answers` names it, and sends `render`
- **THEN** the question shows `question_state: "answered"` and `closed_by` with the decision's `entry_id`, `author` and, when saved, `role`

#### Scenario: Hiding a question does not answer it
- **WHEN** a caller deselects a question that no entry answers and sends `inspect`
- **THEN** the question row shows `question_state: "open"`

#### Scenario: A reply without a decision leaves the question open
- **WHEN** a caller captures an operator turn whose `answers` names a question, without `closes`
- **THEN** the question still shows `question_state: "open"` and the reply shows `answers` naming it

### Requirement: A question can be declined or abandoned without a decision
A non-decision entry MAY carry `closes` with `answers` naming a question: `declined` when the person asked chose not to answer, `abandoned` when the question was dropped. The question SHALL take that state. `closes` on a decision, without `answers`, or for a non-question SHALL be refused with `invalid_argument`.

Evidence: src/task_context.rs `entry_valid` and `Task::valid` · tests/task_context.rs::questions_close_as_answered_declined_or_abandoned_and_keep_identity_when_reworded

#### Scenario: Declined and abandoned questions stay distinct
- **WHEN** a caller records one observation with `closes: "declined"` for question Q1 and one with `closes: "abandoned"` for question Q2, and sends `render`
- **THEN** Q1 shows `question_state: "declined"`, Q2 shows `question_state: "abandoned"`, and neither observation is a decision

#### Scenario: A decision cannot be a decline
- **WHEN** a caller adds a decision with `closes: "declined"`
- **THEN** the request fails with `invalid_argument`

### Requirement: A closed question is closed only once
An entry that closes a question already closed by a current entry SHALL be refused with `conflict` unless it supersedes that closing entry. When the closing entry is superseded by one that does not name the question, the question SHALL be `open` again.

Evidence: src/task_context.rs `Task::edit` and `Task::valid` · tests/task_context.rs::questions_close_as_answered_declined_or_abandoned_and_keep_identity_when_reworded

#### Scenario: A second answer to an answered question is refused
- **WHEN** a question is answered by a decision and a caller adds another decision naming the same question without `supersedes`
- **THEN** the request fails with `conflict` and the revision is unchanged

#### Scenario: A corrected answer keeps the question answered
- **WHEN** a caller adds a decision that supersedes the answering decision and names the same question
- **THEN** the question shows `question_state: "answered"` with the new decision

### Requirement: Finishing review leaves out closed questions
A finishing `review` SHALL NOT return an `open_question` row for a question whose `question_state` is `answered`, `declined` or `abandoned`, even while it is selected.

Evidence: src/task_context.rs `Engine::task_context` (`Command::Review`) · tests/task_context.rs::questions_close_as_answered_declined_or_abandoned_and_keep_identity_when_reworded

#### Scenario: An answered question is not an open question
- **WHEN** a notebook holds two selected questions, one answered by a decision that names it, and a caller sends `review` with `finishing` true
- **THEN** exactly one `open_question` row is returned, for the unanswered question

### Requirement: A reworded open question keeps one identity
A question that supersedes an open question SHALL report the same `question_id`, the entry ID of its first wording, and `answers` naming any wording SHALL apply to the current one. A question that supersedes an answered, declined or abandoned question SHALL be refused with `invalid_argument`.

Evidence: src/task_context.rs `Task::question_root` and `Task::edit` · tests/task_context.rs::questions_close_as_answered_declined_or_abandoned_and_keep_identity_when_reworded

#### Scenario: Answering the old wording answers the reworded question
- **WHEN** a caller rewords question Q1 as Q2 with `supersedes` set to Q1, then adds a decision whose `answers` names Q1
- **THEN** `render` shows Q2 with `question_id` equal to Q1's entry ID and `question_state: "answered"`, and Q1 stays readable with `historical: true`

#### Scenario: A first wording reports no separate identity
- **WHEN** a caller renders a question that supersedes nothing
- **THEN** its row has no `question_id`: its own entry ID is the identity

#### Scenario: Answering the current wording answers the same question
- **WHEN** a caller rewords Q1 as Q2 and adds a decision whose `answers` names Q2
- **THEN** Q2 shows `question_state: "answered"`, and a second decision naming Q1 fails with `conflict`

#### Scenario: A closed question cannot be reworded
- **WHEN** a caller adds a question that supersedes an abandoned question
- **THEN** the request fails with `invalid_argument`

### Requirement: A retried write is content-checked before it is answered
The content check SHALL run before the notebook compares a request with what is saved. A retry holding a credential-shaped value SHALL fail with `sensitive_content`, never `outcome: existing`. An `existing` reply SHALL carry `content_flags` when its request holds hidden characters.

Evidence: src/task_context.rs `Engine::task_context` · tests/task_context.rs::a_retried_turn_is_checked_before_it_is_answered

#### Scenario: A retried turn with hidden characters is flagged again
- **WHEN** a caller captures a turn whose text holds invisible tag characters and sends the identical request again
- **THEN** the second reply has `outcome: existing`, the first `entry_id` and the same `content_flags` as the first reply

#### Scenario: A turn holding a credential is refused on every send
- **WHEN** a caller sends a `capture` with a `turn_id` whose text holds a credential-shaped value, twice
- **THEN** both requests fail with `sensitive_content` naming `command.text`, and the notebook revision is unchanged

### Requirement: An identical handoff retry returns the saved result
A `handoff` with the same title whose decision, question and original are all already saved, identical, SHALL write nothing and return `outcome: existing`, the same entry IDs, the current revision and the decision's `historical` flag, whatever its `expected_revision`. If only some are saved it SHALL fail with `conflict`.

Evidence: src/task_context.rs `Engine::task_mutate` · tests/task_context.rs::handoff_commits_original_decision_and_question_as_one_revision

#### Scenario: A lost acknowledgement is retried
- **WHEN** a caller sends a first `handoff` with `expected_revision` 0, it commits, and the caller sends the identical request again
- **THEN** the reply has `outcome: existing`, the same `decision_entry_id`, `question_entry_id` and original `entry_id`, and `inspect` lists the same number of entries at the same revision

#### Scenario: A retry after a correction reports history
- **WHEN** a handoff's decision has since been superseded and the caller retries the original handoff
- **THEN** the reply has `outcome: existing` and `historical: true`
