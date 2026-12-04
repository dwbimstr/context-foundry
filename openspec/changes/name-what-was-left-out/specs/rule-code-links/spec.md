## MODIFIED Requirements

### Requirement: Render drops link detail before it refuses the byte budget
When the view with link detail does not fit `render`'s `max_bytes`, `render` SHALL return the view with each link reduced to `handle` and `status` and add `link_detail: "omitted_for_max_bytes"`. It SHALL refuse the budget only when that plain view with its marker does not fit.

Evidence (proposed): src/task_context.rs `Command::Render` · tests/task_context.rs::a_moved_rule_follows_its_bytes_and_other_stale_links_are_never_guessed, extended

#### Scenario: A budget that fits only the plain view
- **WHEN** a caller renders a notebook with stale links and a `max_bytes` just below the size of the detailed view
- **THEN** the view is returned, every link reads only `handle` and `status`, and the reply carries `link_detail: "omitted_for_max_bytes"`

#### Scenario: A budget that fits the detailed view
- **WHEN** a caller renders the same notebook with a `max_bytes` at or above the detailed view's size
- **THEN** the links carry their detail and the reply has no `link_detail` key

#### Scenario: A budget too small for the plain view and its marker
- **WHEN** a caller renders with a `max_bytes` smaller than the plain view plus its marker
- **THEN** the request is refused with the message to fold or deselect unprotected entries

### Requirement: Rule lines are bounded and say when they are incomplete
The `gov: ` lines of one read SHALL take at most half the response's token budget and at most 1,024 tokens, and SHALL number at most 16 rows drawn from at most 8 MiB of scanned notebook records. When a bound cuts rows, the response SHALL end with a `gov: partial` line.

Evidence (proposed): src/mcp/tools.rs `governed_read` · tests/task_context.rs::source_reads_discover_only_current_linked_rules_and_flag_drift, extended

#### Scenario: More linked rules than one read may show
- **WHEN** a client retrieves code that more than 16 current rules link to
- **THEN** the response carries at most 16 `gov: ` rows followed by a `gov: partial` line

#### Scenario: Nothing cut
- **WHEN** every linked rule fits within the bounds
- **THEN** the response has no `gov: partial` line

### Requirement: diff_impact reports incomplete evidence as partial
`diff_impact` SHALL set `partial: true` whenever a bound cut its evidence: more than 16 touched units in a file, more than 32 changed names or 32 caller rows in a report, or more references or linked rules than one request reads.

Evidence: src/diff_impact.rs · docs/validation.md "Rust impl comparisons on the everyday project owner — 2026-12-03"

#### Scenario: A change with more callers than one report lists
- **WHEN** a client calls `diff_impact` on a file whose changed units have more callers than the report holds
- **THEN** the report has `partial: true` and `partial_reasons` counts `caller_limit`

## ADDED Requirements

### Requirement: The partial rule line names its reasons and counts
The closing line SHALL read `gov: partial` followed by a JSON object. Its `reasons` list one or more of `scan_limit`, `row_limit` and `token_limit`. `shown` counts the `gov: ` rows printed, and `found` counts the rows the scan returned before any token cut.

Evidence (proposed): src/mcp/tools.rs `governed_read`, src/task_context/governance.rs · tests/task_context.rs::source_reads_discover_only_current_linked_rules_and_flag_drift, extended

#### Scenario: The row limit stops the scan
- **WHEN** a client retrieves code that 17 current rules link to, with a large budget
- **THEN** the closing line's `reasons` is `["row_limit","token_limit"]`, `found` is 16 and `shown` equals the printed rows, fewer than 16, because sixteen rows with real handles exceed the 1,024-token cap

#### Scenario: Rows cut by the token cap
- **WHEN** a client retrieves code that three current rules link to, with a token budget whose half holds only two rule rows
- **THEN** the closing line's `reasons` is `["token_limit"]`, `shown` is 2 and `found` is 3

### Requirement: diff_impact names why it is partial
Whenever `partial` is true, the `diff_impact` report SHALL add `partial_reasons`, an object that maps each fixed reason code to how often that bound fired. The key SHALL be present exactly when `partial` is true. Every value SHALL be a positive count.

Evidence (proposed): src/diff_impact.rs `Engine::diff_impact` · tests/task_context.rs::diff_impact_names_why_it_is_partial (new)

#### Scenario: A path that is not indexed
- **WHEN** a client calls `diff_impact` on one indexed, modified file and one path that is not indexed
- **THEN** the second file reads `state: "not_indexed"`, `partial` is true and `partial_reasons.not_indexed` is 1

#### Scenario: A complete report
- **WHEN** no bound fires
- **THEN** `partial` is false and the report has no `partial_reasons` key

#### Scenario: The reason codes are fixed
- **WHEN** any `diff_impact` report carries `partial_reasons`
- **THEN** every key is one of `not_indexed`, `file_budget`, `unit_limit`, `references_more`, `caller_limit`, `candidate_limit`, `candidate_source_unavailable`, `candidate_hits_limit`, `governance_scan_limit` and `governance_row_limit`
