## ADDED Requirements

### Requirement: A folded row carries an excision receipt
Every `render` row whose `representation` is `caller_summary` SHALL also carry `original_bytes` (the byte length of the saved text it stands for), `summary_author` (the fold's author, or `unrecorded`) and `dropped_key_tokens`. Rows shown as `original` or `source_excerpt` MUST NOT carry these fields.

Evidence: src/task_context.rs `render_view` · tests/task_context.rs::folded_rows_name_dropped_key_tokens_against_the_saved_original

#### Scenario: A decision folded by another author
- **WHEN** a decision authored `Project owner` with 120 bytes of text is folded by a caller who sends `author: "agent"`, and the caller sends `render`
- **THEN** the decision's row has `representation: "caller_summary"`, `original_bytes: 120`, `summary_author: "agent"` and `author: "Project owner"`

#### Scenario: A fold without an author
- **WHEN** a caller folds an observation without `author` and sends `render`
- **THEN** the row's `summary_author` is `unrecorded`

#### Scenario: An unfolded row is unchanged
- **WHEN** a caller renders a constraint that was never folded
- **THEN** its row has `representation: "original"` and no `original_bytes`, `summary_author` or `dropped_key_tokens` field

### Requirement: A folded row names the key tokens its summary drops
`dropped_key_tokens` SHALL list, each once and in order of first appearance, the key tokens of the saved original that the summary lacks. A summary that keeps every key token gives an empty list.

Evidence: src/task_context.rs `dropped_key_tokens` and `render_view` · tests/task_context.rs::folded_rows_name_dropped_key_tokens_against_the_saved_original

#### Scenario: A summary drops the negation and the path
- **WHEN** a caller folds the decision "Never archive a reviewer copy under .archive/" with the summary "Archive reviewer copies" and sends `render`
- **THEN** the row's `dropped_key_tokens` is `["never", ".archive/"]`

#### Scenario: A summary keeps every key token
- **WHEN** the same decision is folded with the summary "Never archive reviewer copies under .archive/"
- **THEN** the row's `dropped_key_tokens` is `[]`

### Requirement: The dropped-token list is bounded and says when it was cut
`dropped_key_tokens` SHALL hold at most 16 tokens, each of at most 128 bytes. When more distinct key tokens were dropped, or one is longer, the row SHALL also carry `dropped_key_tokens_omitted` with their count; otherwise that field MUST be absent.

Evidence: src/task_context.rs `dropped_key_tokens` (`DROPPED_TOKENS`, `DROPPED_TOKEN_BYTES`) · tests/task_context.rs::folded_rows_bound_the_dropped_tokens_they_list

#### Scenario: A summary drops more than sixteen tokens
- **WHEN** an observation naming "must", "not", twenty file paths and one 205-byte path is folded to a summary holding none of them, and rendered
- **THEN** `dropped_key_tokens` lists `must`, `not` and the first fourteen paths, `dropped_key_tokens_omitted` is 7, and the long path appears nowhere in the row

### Requirement: Key tokens are fixed negation and obligation words and path-like tokens
Key tokens SHALL be the words never, not, no, none, must, shall, cannot, only, except, unless, without, required and forbidden, matched as whole words in any case, and path-like tokens, matched exactly: a backticked span, or a word containing `/`, or `.` or `_` between letters or digits. Nothing else decides what is key.

Evidence: src/task_context.rs `KEY_WORDS` · tests/task_context.rs::folded_rows_name_dropped_key_tokens_against_the_saved_original

#### Scenario: Case differs on a word but not on a path
- **WHEN** a decision "Only edit `src/cli.rs`" is folded to "ONLY edit src/CLI.rs" and rendered
- **THEN** `dropped_key_tokens` is `["src/cli.rs"]`, because `only` matches across case and the path does not

#### Scenario: Ordinary words are not key tokens
- **WHEN** a decision "Prefer the shared owner for reads" is folded to "Use the shared owner" and rendered
- **THEN** `dropped_key_tokens` is `[]`

### Requirement: Key tokens are checked against the saved original on every render
Each `render` SHALL compute `dropped_key_tokens` from the saved original and the current summary, never from an earlier rendered or delivered text, so a later fold, re-fold or expand is reflected on the next render and repeated deliveries cannot compound a loss.

Evidence: src/task_context.rs `render_view` · tests/task_context.rs::folded_rows_name_dropped_key_tokens_against_the_saved_original; tests/cli.rs::session_hook_rounds_keep_protected_text_and_name_dropped_tokens

#### Scenario: A re-fold restores a dropped token
- **WHEN** a decision is folded with a summary that drops "never", rendered, then folded again with a summary that keeps it, and rendered again
- **THEN** the first render lists `never` in `dropped_key_tokens` and the second lists nothing

### Requirement: Fold may name who wrote the summary
`fold` SHALL accept an optional, non-blank `author` of at most 256 bytes alongside `entry_id` and `summary`. The author is part of the view: a later fold without one clears it, `expand` clears it with the summary, and checkpoints save and restore it with the rest of the view.

Evidence: src/task_context.rs `Edit::Fold`, `View` and `validate_view`; src/mcp/task_context.schema.json · tests/task_context.rs::folded_rows_name_dropped_key_tokens_against_the_saved_original

#### Scenario: Expand clears the summary author
- **WHEN** a caller folds an entry with `author: "agent"`, expands it and sends `render`
- **THEN** the row is shown as `original` with no `summary_author`

#### Scenario: An over-long author is refused
- **WHEN** a caller sends `fold` with an `author` longer than 256 bytes, or a blank one
- **THEN** the request fails with `invalid_argument` and the revision does not change

#### Scenario: A checkpoint keeps the summary author
- **WHEN** a caller folds an entry with `author: "agent"`, saves a checkpoint, folds it again without an author and restores the checkpoint
- **THEN** `render` shows `summary_author` as `unrecorded` after the second fold and `agent` after the restore

## MODIFIED Requirements

### Requirement: The view is edited without touching saved text
Each entry has a view: selected or not, pinned or not, and an optional caller summary, with its optional author, shown in place of its text. The edits `select`, `pin`, `fold` (summary of at most 2048 bytes, optional `author`) and `expand` SHALL change only the view; the saved text and digest MUST stay unchanged.

Evidence: src/task_context.rs `View` and `Task::edit` · tests/task_context.rs::cli_lifecycle_recovers_non_repository_observation_after_fold_restart_and_restore

#### Scenario: A folded observation is still recoverable in full
- **WHEN** a caller folds a large observation with a short summary and, in a later process, pages through it with `peek`
- **THEN** `render` shows the summary marked `caller_summary` and the pages joined together equal the original text

#### Scenario: A deselected entry leaves the rendered view
- **WHEN** a caller sends `select` with `selected: false` for a question
- **THEN** `render` no longer lists the question and `inspect` still does

### Requirement: Handoff saves a decision, its original and an open question together
`handoff` SHALL take `title`, `expected_revision`, `decision`, `author` and `source`, with optional `original`, `question`, `hypothesis`, `supersedes` and `source_links`, and SHALL save the decision, the original, the question and the hypothesis as attributed entries in one revision, or save nothing. `role` and `answers` are unchanged.

Evidence: src/task_context.rs `Handoff` · tests/task_context.rs::handoff_keeps_an_unverified_lead_as_a_hypothesis

#### Scenario: A first handoff saves all three entries
- **WHEN** a caller sends `handoff` with a decision, an original and a question
- **THEN** the reply names `decision_entry_id` and `question_entry_id`, and `render` shows the decision, the question and the original

#### Scenario: A handoff with a blank question saves nothing
- **WHEN** a caller sends a first `handoff` whose `question` is an empty string
- **THEN** the request is refused and `inspect` on that `task_id` fails because no notebook was created

#### Scenario: A handoff keeps an unverified lead as a hypothesis
- **WHEN** a caller sends `handoff` with a decision and `hypothesis: "The stale link may come from the moved helper"`
- **THEN** the reply names `hypothesis_entry_id`, `render` shows that entry with `kind: "hypothesis"` and the handoff's author, and `find_decisions` with words from the hypothesis does not return it as a candidate

#### Scenario: A blank hypothesis saves nothing
- **WHEN** a caller sends a first `handoff` whose `hypothesis` is an empty string
- **THEN** the request is refused and no notebook is created

#### Scenario: A retried handoff names the same hypothesis
- **WHEN** a caller sends a handoff with a hypothesis, it commits, and the caller sends the identical request again
- **THEN** the reply has `outcome: existing` and the same `hypothesis_entry_id`, and nothing is written

#### Scenario: Another hypothesis on the same handoff is a conflict
- **WHEN** a caller repeats a saved handoff with different `hypothesis` words
- **THEN** the request fails with `conflict` and the revision is unchanged
