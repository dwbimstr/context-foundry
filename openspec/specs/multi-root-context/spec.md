# multi-root-context Specification

## Purpose
Multi-root context lets an operator admit outside repositories when starting the Foundry server, so that one `search` or `context` call returns a single cited answer drawn from several repositories under one token budget. Each repository keeps its own store, revision and citations, and a repository that cannot serve is named in the answer instead of being silently left out. Roots are admitted only at launch; nothing a client sends can add one. The header named below is the first line of a `search`, `context`, `retrieve` or `references` response: segments separated by ` · `, starting with `foundry <tool>`; a root's revision (`r<n>`) counts changes to its indexed source. History and rationale: [007](../../../specs/007-multi-workspace-context/spec.md), [context v2 contract, multi-root identity](../../../specs/001-source-state-recovery/contracts/context-v2.md#multi-root-identity), [architecture, workspace scope and outside references](../../../docs/architecture.md#workspace-scope-and-outside-references).

## Requirements

### Requirement: Outside repositories are admitted only at launch
The owner (the running `foundry mcp` server) SHALL admit outside repositories only through the launch flag `--reference ROOT=STORE`, one per repository: ROOT is the repository directory, STORE its own Foundry store. The `--root` directory is the primary root; each outside repository is a reference root. No query text or tool argument SHALL admit a root.

Evidence: `src/mcp/startup.rs::open_owner` · `tests/multiroot.rs::unknown_aliases_refuse_and_query_text_admits_nothing`

#### Scenario: A query that names an unadmitted repository admits nothing
- **WHEN** a client calls `search` with a query that contains an identifier defined only in a repository that was not admitted at launch, together with that repository's path
- **THEN** the response contains no item from that repository
- **AND** `status` still lists only the roots admitted at launch

### Requirement: A reference value has the form ROOT=STORE
The owner MUST refuse a `--reference` value that has no `=`, or that has nothing before or nothing after the first `=`. The first `=` separates the two sides, so a store path may contain `=` and a root path may not.

Evidence: `src/roots.rs::parse_reference` · `src/roots.rs::tests::references_parse_on_the_first_equals`

#### Scenario: A reference without both sides is refused
- **WHEN** an operator launches `foundry mcp` with `--reference root`, `--reference =store` or `--reference root=`
- **THEN** the launch is refused with `invalid_argument`

#### Scenario: The first equals sign separates root from store
- **WHEN** an operator launches `foundry mcp` with `--reference /a=/b=c`
- **THEN** the value is read as root `/a` and store `/b=c`

### Requirement: At most eight references are admitted
The owner MUST refuse to launch with more than eight `--reference` flags. The refusal SHALL carry the code `too_many_roots` and exit status 2, before any store is opened or any client is served.

Evidence: `src/roots.rs::validate_admission` · `tests/multiroot.rs::admission_refuses_before_serving_with_named_codes`

#### Scenario: Nine references are refused
- **WHEN** an operator launches `foundry mcp` with nine `--reference` flags
- **THEN** the process exits with status 2 and an error whose code is `too_many_roots`

### Requirement: The same root cannot be admitted twice
The owner MUST resolve every root to its canonical path (absolute, with symbolic links resolved) and refuse to launch when two are equal. The refusal SHALL carry the code `duplicate_root`, be marked not retryable, and exit with status 2 before any store is opened.

Evidence: `src/roots.rs::validate_admission` · `tests/multiroot.rs::admission_refuses_before_serving_with_named_codes`

#### Scenario: A repeated reference is refused
- **WHEN** an operator launches `foundry mcp` with the same repository in two `--reference` flags
- **THEN** the process exits with status 2 and an error whose code is `duplicate_root` and whose `retryable` field is false

### Requirement: One root cannot lie inside another
The owner MUST refuse to launch, with the code `nested_root` and exit status 2, when one admitted root contains another. Containment SHALL be judged on whole path components, so sibling directories whose names share a prefix are both admitted.

Evidence: `src/roots.rs::validate_admission` · `tests/multiroot.rs::admission_refuses_before_serving_with_named_codes`

#### Scenario: A reference inside the primary root is refused
- **WHEN** an operator launches `foundry mcp` with a `--reference` whose root is a subdirectory of the `--root` directory
- **THEN** the process exits with status 2 and an error whose code is `nested_root`

#### Scenario: Sibling directories with a shared name prefix are admitted
- **WHEN** an operator launches `foundry mcp` with references to sibling directories named `a` and `ab`
- **THEN** the launch is not refused as `nested_root`

### Requirement: Roots that would share a citation tag are refused
A handle (a citation) ends with a root tag: the first 16 hexadecimal characters of its root's workspace identifier, which is derived from the root's canonical path. Before any store is opened, the owner MUST refuse to launch, with `root_id_collision` and exit status 2, when two admitted roots' identifiers give the same root tag.

Evidence: `src/roots.rs::validate_admission` · `tests/multiroot.rs::a_ws16_collision_is_refused_through_the_test_seam`

#### Scenario: Two roots with the same root tag are refused
- **WHEN** an operator launches the owner with two different roots whose workspace identifiers begin with the same 16 hexadecimal characters
- **THEN** the launch fails with the code `root_id_collision` and exit status 2

### Requirement: A collision found after the stores are opened also stops the launch
A store keeps the workspace identifier it was first bound to, even after its checkout moved. The owner SHALL tag each root with its opened store's identifier, and MUST refuse to launch when two such tags are equal, with `invalid_argument`, exit status 2 and a message beginning `root_id_collision:`.

Evidence: `src/mcp/startup.rs::open_owner`, `src/store.rs::Engine::verified_workspace_for_root` · no test found

#### Scenario: Two stores bound to identifiers with the same tag are refused
- **WHEN** an operator launches `foundry mcp` with a reference whose store is bound to a workspace identifier that begins with the same 16 hexadecimal characters as the primary store's
- **THEN** the launch fails with `invalid_argument` and a message that begins `root_id_collision:`

### Requirement: A root path that cannot be resolved is refused
The owner MUST refuse to launch when the primary root or a reference root cannot be resolved to a canonical path, for example because the directory does not exist. The refusal SHALL carry the code `invalid_argument` and name the root.

Evidence: `src/roots.rs::validate_admission` (`AdmissionError::Invalid`) · no test found

#### Scenario: A reference to a missing directory is refused
- **WHEN** an operator launches `foundry mcp` with a `--reference` whose ROOT directory does not exist
- **THEN** the launch is refused with `invalid_argument` and the message names that root

### Requirement: The primary store must open for the owner to start
The owner SHALL stop at launch when the primary root's store cannot be opened; a missing primary store is reported as `store_not_found`.

Evidence: `src/mcp/startup.rs::open_owner` · `tests/multiroot.rs::admission_refuses_before_serving_with_named_codes`

#### Scenario: A missing primary store stops the launch
- **WHEN** an operator launches `foundry mcp` with valid roots and a `--store` directory that holds no store
- **THEN** the process exits with an error whose code is `store_not_found`

### Requirement: A primary whose search index needs repair still starts
The owner SHALL start when the primary store's source records open but its search index needs repair, and SHALL report that root's coverage (the word for whether a root can serve) as `repair_required`.

Evidence: `src/mcp/startup.rs::open_owner` · `tests/multiroot.rs::omitted_roots_name_every_admitted_root_when_none_serves`

#### Scenario: A damaged primary search index does not stop the launch
- **WHEN** an operator launches `foundry mcp` on a primary store whose search index is damaged, with no reference that can serve, and a client calls `search`
- **THEN** the owner is running and refuses the call with `roots_unavailable`, naming the primary root with coverage `repair_required`

### Requirement: Admitted roots have fixed aliases
The owner SHALL name the primary root `primary` and the reference roots `ref1` to `ref8` in the order their `--reference` flags were given. These aliases SHALL be the only names that select a root and SHALL NOT change while the owner runs. Admission order means primary first, then references in command-line order.

Evidence: `src/roots.rs::validate_admission`, `src/response.rs::RootHeader` · `tests/multiroot.rs::aliases_and_labels_render_for_foo_foo_foo2_and_a_control_name`

#### Scenario: Aliases follow command-line order
- **WHEN** an operator launches the owner with four `--reference` flags and a client calls `search`
- **THEN** the response header names the roots `primary`, `ref1`, `ref2`, `ref3` and `ref4` in that order

### Requirement: A session on a restored desktop copy has only the primary root
On an owner launched with `--desktop-restore` (new desktop chats may switch to a verified restored copy of the primary store), a session bound to the restored copy SHALL be served from the primary root only: a reference alias such as `ref1` is refused there with `invalid_argument`, and its responses use the single-root header.

Evidence: `src/mcp/desktop.rs::Stores::open`, `src/mcp/tools.rs::FoundryMcp::for_session` · no test found

#### Scenario: A restored session refuses a reference alias
- **WHEN** an owner launched with references and `--desktop-restore` has a session bound to the restored copy, and that session calls `search` with `roots: ["ref1"]`
- **THEN** the call fails with `invalid_argument`

### Requirement: Each root has a display label
The owner SHALL give every root a display label: the last component of its path, with each ASCII control character (U+0000 to U+001F and U+007F) other than TAB replaced by `?`, cut to at most 32 bytes without splitting a character. Two roots MAY have the same label.

Evidence: `src/roots.rs::label_for` · `src/roots.rs::tests::labels_sanitize_control_characters_and_cut_at_a_boundary`, `tests/multiroot.rs::aliases_and_labels_render_for_foo_foo_foo2_and_a_control_name`

#### Scenario: Two roots named foo keep the same label under different aliases
- **WHEN** an operator admits two references whose directories are both named `foo` and a client calls `search`
- **THEN** the header shows `ref1(foo)` and `ref2(foo)`

#### Scenario: A control character in a directory name is shown as a question mark
- **WHEN** an operator admits a reference whose directory name has a BEL character between `ba` and `d`
- **THEN** the header shows that root's label as `ba?d`

### Requirement: A label never selects a root
A label SHALL only be displayed beside its alias. The owner MUST refuse a label used where an alias is expected, as it refuses any name that is not an admitted alias.

Evidence: `src/mcp.rs::Shared::validate_aliases` · no test passes a label as a selector; `tests/multiroot.rs::unknown_aliases_refuse_and_query_text_admits_nothing` covers unknown names

#### Scenario: A label in the roots selector is refused
- **WHEN** a client calls `search` with `roots: ["foo"]`, where `foo` is the label of `ref1`
- **THEN** the call fails with `invalid_argument`

### Requirement: A reference's coverage is decided once at launch
The owner SHALL open each reference store exactly once, at launch; the result SHALL be that root's coverage for as long as the owner runs. A reference that cannot be opened SHALL NOT stop the owner from starting and SHALL NOT be retried; restarting the owner is the only retry.

Evidence: `src/mcp/startup.rs::open_reference` · `tests/multiroot.rs::a_busy_reference_shows_coverage_while_others_serve`; no test frees the store mid-session

#### Scenario: An owner starts although a reference cannot be opened
- **WHEN** an operator launches the owner with a reference whose store cannot be opened
- **THEN** the owner starts and serves the other roots, and every later response reports the same coverage for that reference

### Requirement: Missing and busy reference stores are named
The owner SHALL report a reference as `ok` when its store opened and can be searched, `missing_store` when no store exists at STORE, and `busy` when another process holds the store. The owner SHALL NOT stop the process that holds a busy store.

Evidence: `src/roots.rs::Coverage` · `tests/multiroot.rs::a_busy_reference_shows_coverage_while_others_serve`, `tests/multiroot.rs::all_selected_roots_unavailable_fails_roots_unavailable`

#### Scenario: A reference store held by another process is reported busy
- **WHEN** another process holds a reference's store open, the owner is launched, and a client calls `search`
- **THEN** the header shows that reference as `<alias>(<label>) busy`
- **AND** every returned item comes from a root whose store is open

#### Scenario: A reference with no store is reported missing
- **WHEN** an operator admits a reference whose STORE directory does not exist and a client calls `search`
- **THEN** the header shows that reference as `<alias>(<label>) missing_store`

### Requirement: Other reference open failures are named and never served
The owner SHALL report a reference store whose format version this build cannot read, or that must first be upgraded with `foundry upgrade-store`, as `unsupported_schema`; one bound to a different root as `wrong_workspace`; and one whose status cannot be read after it opens, or that fails to open for any other reason, as `corrupt`. Such a reference SHALL NOT be searched or read, and the owner SHALL NOT upgrade it.

Evidence: `src/mcp/startup.rs::open_reference` · no test found

#### Scenario: A store that belongs to another repository is not served
- **WHEN** an operator admits a reference whose STORE was created for a different repository and a client calls `search`
- **THEN** the header shows that reference with coverage `wrong_workspace` and no item comes from it

### Requirement: The owner holds every opened reference store while it runs
The owner SHALL keep each reference store it opened locked until it exits. Another Foundry process that opens that store meanwhile is refused with `store_busy`.

Evidence: `src/mcp/startup.rs::open_owner` (keeps each opened reference store) · no test found; `tests/multiroot.rs::a_busy_reference_shows_coverage_while_others_serve` shows the same lock held by another process

#### Scenario: A CLI index of an admitted reference store is refused
- **WHEN** an owner is running with `ref1` serving and an operator runs `foundry --store <ref1 store> index <ref1 root>`
- **THEN** the command fails with `store_busy`

### Requirement: A root whose search index needs repair is skipped by search and context
A root with coverage `repair_required` SHALL be skipped by `search` and `context`. Its store stays open, so `status` SHALL still report its facts and its handles SHALL stay readable.

Evidence: `src/roots.rs::Coverage::serves_search`, `serves_reads` · `tests/multiroot.rs::omitted_roots_name_every_admitted_root_when_none_serves` (the skip); no test reads from such a root

#### Scenario: A repair-required primary does not answer a search
- **WHEN** the primary root has coverage `repair_required`, no reference can serve, and a client calls `search`
- **THEN** the call fails with `roots_unavailable` and the message includes `primary(<label>) repair_required`

### Requirement: Search and context accept a roots selector of admitted aliases
`search` and `context` SHALL accept an optional `roots` list of one to nine distinct alias strings. The owner MUST refuse with `invalid_argument`, before retrieval, an empty or over-long list, a repeated alias, a non-string entry, a non-list value (including `null`) and an alias not admitted at launch.

Evidence: `src/mcp.rs::roots_argument`, `Shared::resolve_roots` · `tests/multiroot.rs::unknown_aliases_refuse_and_query_text_admits_nothing`; `null`, non-list and over-nine cases: no test found

#### Scenario: An unknown alias is refused
- **WHEN** a client calls `search` with `roots: ["ref9"]` on an owner that admitted two references
- **THEN** the call fails with `invalid_argument`

#### Scenario: Malformed selectors are refused
- **WHEN** a client calls `search` with `roots` set to `[]`, to `["primary", "primary"]` or to `["primary", 7]`
- **THEN** each call fails with `invalid_argument`

#### Scenario: A null or non-list selector is refused
- **WHEN** a client calls `search` with `roots: null` or `roots: "primary"`
- **THEN** each call fails with `invalid_argument`

### Requirement: The roots selector is checked on an owner without references
On an owner launched without references, where `primary` is the only alias, the owner MUST still refuse an unknown alias with `invalid_argument` instead of falling back to the primary root, and SHALL accept `roots: ["primary"]`.

Evidence: `src/mcp.rs::Shared::validate_aliases` · `tests/multiroot.rs::unknown_alias_is_invalid_argument_even_without_references`

#### Scenario: An unknown alias is refused on an owner without references
- **WHEN** a client calls `search` or `context` with `roots: ["ref1"]` on an owner launched with no `--reference`
- **THEN** the call fails with `invalid_argument`

#### Scenario: Selecting primary on an owner without references works
- **WHEN** a client calls `search` with `roots: ["primary"]` on an owner launched with no `--reference`
- **THEN** the call succeeds

### Requirement: Without a selector every serving root is searched
When `roots` is omitted, `search` and `context` SHALL search every admitted root whose coverage is `ok` and SHALL skip the others without failing the call, as long as at least one root can serve.

Evidence: `src/mcp.rs::Shared::resolve_roots` · `tests/multiroot.rs::a_busy_reference_shows_coverage_while_others_serve`

#### Scenario: A busy reference does not block the other roots
- **WHEN** one of three admitted roots is `busy` and a client calls `search` without `roots`
- **THEN** the call succeeds with items from the two serving roots only

### Requirement: One call returns one answer under one budget
A `search` or `context` call across several roots SHALL return one response whose items carry handles from their own roots, packed under one token budget (the cap on the response's size, set by the `tokens` argument and the owner's limits).

Evidence: `src/roots.rs::merge_context`, `merge_search` · `tests/multiroot.rs::one_context_cites_two_roots_under_one_budget_and_one_charge`

#### Scenario: One context cites two roots under one budget
- **WHEN** a client calls `context` with `tokens: 1024` for an identifier defined in two admitted roots
- **THEN** the response has one header with one `budget:1024` segment
- **AND** its items carry handles that end with at least two different root tags

### Requirement: A multi-root call is charged once
When the owner enforces a per-session token allowance (configured with `--budget`), a multi-root call SHALL be charged once, for the tokens of the one delivered response, and never once per root.

Evidence: `src/mcp/tools.rs::FoundryMcp::context_roots` · `tests/multiroot.rs::one_context_cites_two_roots_under_one_budget_and_one_charge`

#### Scenario: The session allowance is charged once
- **WHEN** an owner with a session allowance delivers one multi-root `context` response and the client then makes a second call
- **THEN** the second response shows the allowance reduced by exactly the token count of the first response

### Requirement: Definition-name matches come before text matches
The owner SHALL place exact definition-name matches ahead of text matches in the merged result. Matches defining an anchor SHALL come first, by anchor, in the order given below. Other definition-name matches follow root by root in admission order, each in its root's own order.

Evidence: `src/roots.rs::merged_units` · `tests/multiroot.rs::roots_selection_order_never_reorders_the_merged_result`, `src/roots.rs::tests::merged_windows_order_by_tuple_then_root_then_each_roots_order`

#### Scenario: The primary's definition is ahead of an equally good reference definition
- **WHEN** a client calls `search` with `limit: 1` for an identifier defined in both the primary root and `ref1`, equally well matched
- **THEN** the single hit comes from the primary root

#### Scenario: A better-matching reference definition comes first
- **WHEN** a client calls `search` for a name defined in both roots, and the reference root's definition matches more of the query's path or module words
- **THEN** the reference root's hit is listed before the primary root's

### Requirement: Primary-root semantic units come first
On an owner launched with `--semantic-profile`, units that semantic (embedding-based) retrieval placed for the primary root SHALL come before all definition-name matches in the merged result.

Evidence: `src/roots.rs::merged_units` · no test found

#### Scenario: A semantic unit leads the merged context
- **WHEN** a client calls `context` on an owner launched with `--semantic-profile` and references, and semantic retrieval placed a primary-root unit
- **THEN** that unit is listed before every definition-name match

### Requirement: Remaining matches are fused by rank across roots
After the definition-name matches, the owner SHALL order the remaining text matches by reciprocal-rank fusion: an item scores 1/(60 + n), where n is its position, counted from 1, among its own root's text matches only. Equal scores SHALL be broken by admission order, then path, then position in the file.

Evidence: `src/roots.rs::merged_units` · `src/roots.rs::tests::merged_units_order_tier_one_by_root_then_tier_two_by_rrf`

#### Scenario: Equal text matches are broken by admission order
- **WHEN** two roots hold identical files and a client calls `search` with `limit: 1` for a word that appears only in a comment
- **THEN** the single hit comes from the primary root

### Requirement: The order of the selector never changes the answer
The order in which a client lists aliases in `roots` SHALL NOT change the items, their order or the header: roots are always queried, merged and listed in admission order.

Evidence: `src/mcp.rs::Shared::resolve_roots` · `tests/multiroot.rs::roots_selection_order_never_reorders_the_merged_result`

#### Scenario: A reversed selector gives the identical response
- **WHEN** a client calls `search` once with `roots: ["ref1", "primary"]` and once with `roots: ["primary", "ref1"]`
- **THEN** both responses are identical and their headers list `primary` before `ref1`

### Requirement: The search limit applies to the merged list
The `limit` argument of `search` SHALL cap the merged list across all selected roots, not each root's list, and results dropped by that cap SHALL count as truncation.

Evidence: `src/roots.rs::merge_search` · `src/roots.rs::tests::merged_units_order_tier_one_by_root_then_tier_two_by_rrf`

#### Scenario: A limit of one returns one hit across two roots
- **WHEN** a client calls `search` with `limit: 1` for an identifier defined in two selected roots
- **THEN** the response contains exactly one hit

### Requirement: A multi-root context keeps a fixed total of source units
A `context` response across several roots SHALL draw at most 32 units (cited pieces of source) from the merged ranking in total across all selected roots, not 32 per root. File outlines, an anchor's definition list and door lines are bounded separately.

Evidence: `src/roots.rs::merge_context` (`CONTEXT_UNITS`) · no test found

#### Scenario: Many matches in several roots stay within the total
- **WHEN** a client calls `context` with a query that names no identifier and matches more than 32 units across the selected roots
- **THEN** the response has at most 32 source items that are not file outlines

### Requirement: File outlines are limited to the first three files across roots
A multi-root `context` whose query has no anchor with a definition SHALL add, after the units, at most three file outlines (compact listings of a file's structure), one each for the first three distinct files, counted per root, among the merged units. An anchored context carries no outlines.

Evidence: `src/roots.rs::merge_context` · `src/roots.rs::tests::merged_context_keeps_the_units_then_one_outline_per_root_file`

#### Scenario: Units come first, then one outline per root's file
- **WHEN** two roots each hold a file at the same path that matches a query naming no identifier, and a client calls `context`
- **THEN** the response lists the matching units from both roots first, followed by one outline for each root's file

### Requirement: A fully covered file still uses up an outline place
A file among the first three SHALL use up an outline place even when its outline is left out because a returned unit already covers the whole file, so a later file never takes its place.

Evidence: `src/roots.rs::merge_context` · no test found (`tests/multiroot.rs::fully_spanned_files_consume_outline_slots` queries an identifier, so its context is anchored)

#### Scenario: A covered first file still counts
- **WHEN** a query naming no identifier matches four distinct files, the first of which a returned unit covers whole, and a client calls `context`
- **THEN** the response holds outlines for the second and third files only, and none for the fourth

### Requirement: Anchors are chosen once across all serving roots
Which query words can be anchors (names the query asks about) is specified in cited-retrieval. A multi-root call SHALL choose its anchors once for all serving roots, at most four, and every root SHALL resolve the same anchors.

Evidence: `src/roots.rs::select_anchors` · `tests/core.rs::four_capitalized_anchors_are_one_union_over_the_roots`

#### Scenario: A fifth capitalized name is not an anchor
- **WHEN** the roots together define `Alpha`, `Beta`, `Gamma`, `Delta` and `Epsilon` and a client calls `context` with the query `show Alpha Beta Gamma Delta Epsilon`
- **THEN** the merged answer has four anchors and `Epsilon` is not one of them

### Requirement: A capitalized name one root defines is an anchor for every root
A capitalized candidate word (never the query's first word) SHALL become an anchor when any serving root defines it exactly as written and fewer than four anchors precede it, even if the other roots do not define it with that capitalization.

Evidence: `src/roots.rs::select_anchors` · `tests/core.rs::a_capitalized_anchor_admitted_by_one_root_resolves_across_all_roots`

#### Scenario: A name one root defines is an anchor for every root
- **WHEN** only the primary root defines `Engine` with that capitalization, a reference root defines `engine` in a `motor` module, and a client calls `context` with the query `where is Engine in motor.rs`
- **THEN** the header contains `anchored` and the response includes the reference root's `engine` definition

### Requirement: An anchor's definitions are merged across roots
Each anchor's definitions SHALL be counted across serving roots and ordered by: query path or module words matched (more first), exact spelling, file role (source before test, generated, vendored, lock and snapshot files), admission order, then each root's own order. At most 16 are kept.

Evidence: `src/roots.rs::merged_anchors` · `tests/multiroot.rs::a_capitalized_anchor_resolves_across_roots_through_the_owner`, `tests/core.rs::multi_root_windows_sum_counts_and_order_by_tuple_then_root`

#### Scenario: A definition in a reference root wins when the query names its file
- **WHEN** the primary root defines `struct Engine`, a reference root defines `fn engine` inside a `motor` module, and a client calls `context` with the query `where is Engine in motor.rs`
- **THEN** the first item is the reference root's `motor::engine` definition, followed by a pointer to the primary root's `Engine`

#### Scenario: A reference's source definition beats the primary's test definition
- **WHEN** the primary root defines `ranked_one` only in a file under `tests/`, `ref1` defines it in a file under `src/`, and a client calls `context` with the query `` `ranked_one` ``
- **THEN** the first item is `ref1`'s definition

### Requirement: A name whose best definitions tie across roots is ambiguous
Best definitions that tie across roots under that order SHALL make the anchor ambiguous, even if each root alone has one: the header carries `defs:<n>`, the total across serving roots, and the owner MUST NOT add content that depends on choosing one definition, such as the code it calls.

Evidence: `src/roots.rs::merged_anchors` · `tests/core.rs::behavioral_context_keeps_global_ambiguity_and_never_crosses_root_identity`, `tests/core.rs::multi_root_windows_sum_counts_and_order_by_tuple_then_root`

#### Scenario: One definition per root is reported as two
- **WHEN** two roots each define `shared_name` once in an ordinary source file and a client calls `context` with the query `` `shared_name` ``
- **THEN** the header contains `defs:2` and `anchored`, and the response shows both definitions, the primary root's first

#### Scenario: Neither root's follow-on code is added
- **WHEN** two roots each define `Session` once with a `retry` method that calls a different function, and a client calls `context` asking how `Session` retries requests
- **THEN** the header contains `defs:2` and the response contains neither of the functions the two `retry` methods call

### Requirement: Doors never promote another root's same-named definition
Doors are the lines a `context` adds to show where a resolved definition is used. A multi-root call SHALL take them from the root holding the first anchor's resolved definition. If that definition was dropped as stale during the request, the owner MUST report no doors and MUST NOT use another root's same-named definition.

Evidence: `src/roots.rs::merged_doors` · `tests/multiroot.rs::a_stale_merged_winner_gives_no_doors_and_promotes_no_other_roots_namesake`

#### Scenario: A definition edited during the request yields no doors
- **WHEN** a multi-root `context` asks who calls a function, and the best-matching definition, held by the primary root, is edited after it was collected and before the response is finalised
- **THEN** the merged result has doors state `none` even though a reference root defines a function of the same name

### Requirement: Tied same-named definitions share their use sites
When two to four same-named definitions in different roots tie and none has compiler-recorded use sites, a multi-root `context` SHALL list each root's approximate use sites in one shared group with doors state `approx`, in admission order, one line per file, at most 16 lines, each under a handle of its own root; further files are counted, not listed.

Evidence: `src/roots.rs::shared_approx`, `merged_doors` · `tests/multiroot.rs::namesakes_tied_across_roots_share_every_roots_approximate_doors`

#### Scenario: Callers in both roots are listed under their own roots
- **WHEN** two roots each define a function of the same name with equally good matches, each root has a caller, and a `context` asks who calls it
- **THEN** the response lists both definitions and then one door line per caller, each with a handle that ends with its own root's tag

### Requirement: Tied definitions with compiler-recorded use sites keep their own root's doors
When two to four same-named definitions tie across roots and one has compiler-recorded use sites, a multi-root `context` SHALL report doors state `each`: one group per such definition, from its own root, cut to four lines. A tied definition without such use sites, or dropped as stale, gets no group, and no other root's namesake takes its place.

Evidence: `src/roots.rs::merged_doors` · `tests/semantic.rs::across_roots_a_stale_tie_group_entry_gets_no_group_and_promotes_no_namesake`

#### Scenario: A stale tied definition gets no group
- **WHEN** a definition in the primary root and one in a reference root tie, both roots hold imported compiler references, the primary's definition changes after it was collected, and a client calls `context` asking who calls it
- **THEN** the doors list one group, for the reference root's definition only

### Requirement: More than four tied definitions give ambiguous doors
When more than four same-named definitions tie across the serving roots, a multi-root `context` SHALL report doors state `ambiguous` and list no use sites, even when each root's own tie has four or fewer.

Evidence: `src/roots.rs::merged_doors` · `src/roots.rs::tests::merged_doors_follow_the_merged_first_anchor`

#### Scenario: Five definitions tied across two roots are ambiguous
- **WHEN** the primary root holds three equally matching definitions of a name, a reference root holds two more, and a client calls `context` asking who calls it
- **THEN** the doors state is `ambiguous` and no door line is listed

### Requirement: The graph strategy on a multi-root owner expands no imported graph
On an owner launched with references, `context` with `strategy: "graph"` SHALL request doors and SHALL NOT add lines from graph bundles imported into the roots' stores. A query with no anchor SHALL report `doors:none`.

Evidence: `src/mcp/tools.rs::FoundryMcp::context_roots` · `tests/multiroot.rs::a_multi_root_graph_context_requests_doors_and_reads_no_manual_graph`

#### Scenario: Identical imported graph rows in two roots add no lines
- **WHEN** two admitted roots each hold the same imported `calls` relationship and a client calls `context` with `strategy: "graph"` and a query that names no identifier
- **THEN** the header ends with `doors:none`, every item is a source item, and no relationship line appears

### Requirement: The response header names every admitted root
On an owner launched with references, the header of a `search` or `context` response SHALL carry one segment per root in admission order: `<alias>(<label>) r<revision>` for a root that served, or `<alias>(<label>) <coverage>` for one that could not. Without `roots`, every admitted root SHALL be listed.

Evidence: `src/response.rs::RootHeader` · `tests/multiroot.rs::aliases_and_labels_render_for_foo_foo_foo2_and_a_control_name`

#### Scenario: Serving and non-serving roots share one header
- **WHEN** an owner admitted a primary root and four references that have no store, and a client calls `search`
- **THEN** the header has five root segments: `primary(<label>) r<revision>` followed by `ref1(<label>) missing_store` to `ref4(<label>) missing_store`

### Requirement: An owner without references keeps the single-root header
An owner launched without references SHALL keep the single-root header segment `r<revision>`, with no alias or label, including when a call names `roots: ["primary"]`.

Evidence: `src/mcp/tools.rs` (`search` tool) · `tests/multiroot.rs::unknown_alias_is_invalid_argument_even_without_references`

#### Scenario: Selecting primary keeps the plain revision segment
- **WHEN** a client calls `search` with `roots: ["primary"]` on an owner launched with no `--reference`
- **THEN** the header's second segment is `r<revision>` with no alias

### Requirement: With a selector the header lists the selected roots
When a call names `roots`, the header SHALL list the selected roots in admission order and SHALL NOT list the others.

Evidence: `src/mcp/tools.rs::FoundryMcp::listed_roots` · `tests/multiroot.rs::roots_selection_order_never_reorders_the_merged_result` (order only); no test asserts that unselected roots are absent

#### Scenario: Only the selected roots appear
- **WHEN** an owner admitted two references and a client calls `search` with `roots: ["ref1", "primary"]`
- **THEN** the header lists `primary` then `ref1` and has no segment for `ref2`

### Requirement: A root's header segment shows an unfinished scan and pending work
A serving root's header segment SHALL add ` scan:<state>` when that root's last scan of its files is not complete and ` pending:<n>` when that root has source changes not yet indexed, and SHALL omit both otherwise.

Evidence: `src/response.rs::RootHeader` (`render`) · no test found

#### Scenario: A complete, up-to-date root shows only its revision
- **WHEN** a client calls `search` and a serving root's scan is complete with no pending changes
- **THEN** that root's segment is exactly `<alias>(<label>) r<revision>`

### Requirement: Header counts are totals across the roots that answered
In a multi-root `search` or `context` response, `stale:<n>` (matches dropped because their source changed) and `capped:<n>` (matches dropped by the limit of four per file) SHALL be the sums over the serving roots, and `candidates:full` SHALL appear when any serving root reached its candidate limit.

Evidence: `src/roots.rs::summed_counters` · no test found

#### Scenario: Two roots each cap one file
- **WHEN** each of two roots has a file with more matches than the per-file limit allows and a client calls `search`
- **THEN** the header's `capped:` value is the sum of the two roots' dropped matches

### Requirement: A call fails when no selected root can serve
`search` and `context` MUST fail with `roots_unavailable` when none of the roots they would search has coverage `ok`. The message SHALL name, with its coverage, every admitted root when `roots` was omitted, and only the selected roots otherwise.

Evidence: `src/mcp.rs::Shared::unavailable_error` · `tests/multiroot.rs::all_selected_roots_unavailable_fails_roots_unavailable`, `tests/multiroot.rs::omitted_roots_name_every_admitted_root_when_none_serves`

#### Scenario: Selecting only unavailable roots fails with their coverage
- **WHEN** a client calls `context` with `roots: ["ref1", "ref2"]` where `ref1` has no store and `ref2` is busy
- **THEN** the call fails with `roots_unavailable` and the message contains `ref1(<label>) missing_store` and `ref2(<label>) busy`

#### Scenario: Without a selector every admitted root is named
- **WHEN** no admitted root can serve and a client calls `search` or `context` without `roots`
- **THEN** the call fails with `roots_unavailable` and the message names the primary root and every reference with its coverage

#### Scenario: With a selector only the selected roots are named
- **WHEN** no admitted root can serve and a client calls `search` with `roots: ["ref1"]`
- **THEN** the `roots_unavailable` message names `ref1` and does not mention `primary`

### Requirement: A task or brief context without a serving primary is refused first
A `context` call that names a `task_id` or sets `include_briefs: true` while the primary root is not selected and serving SHALL be refused with `unsupported_mode`, before the `roots_unavailable` check.

Evidence: `src/mcp/tools.rs::FoundryMcp::context_roots` · no test found

#### Scenario: Briefs requested when no root serves
- **WHEN** no admitted root can serve and a client calls `context` with `include_briefs: true`
- **THEN** the call fails with `unsupported_mode`, not `roots_unavailable`

### Requirement: The roots_unavailable message always fits and never loses a root
The `roots_unavailable` error SHALL stay within the 1024-byte limit on a serialized error. When the form with labels would not fit, the owner SHALL list compact `<alias>:<coverage>` pairs without labels, so that no root's coverage is cut off.

Evidence: `src/mcp.rs::Shared::unavailable_error` · `tests/multiroot.rs::every_coverage_pair_survives_the_error_bound`

#### Scenario: Nine roots with long labels are all still named
- **WHEN** an owner admitted eight references with long directory names made of backslashes, no root can serve, and a client calls `search`
- **THEN** the error is shorter than 1024 bytes, contains `primary:repair_required` and `ref1:missing_store` to `ref8:missing_store`, and ends with `restart the owner to retry`

### Requirement: All selected roots share one read deadline
The owner SHALL query the selected roots one after another inside the single read deadline of 5000 ms; no root gets its own time allowance. When the deadline passes before every root has answered, the whole call MUST fail with `deadline_exceeded`, even if earlier roots produced results.

Evidence: `src/mcp/tools.rs::collect_root_batches` · `tests/multiroot.rs::a_stall_in_the_second_root_fails_the_request_and_holds_the_slot`

#### Scenario: A stalled second root fails the whole call
- **WHEN** a client calls `context` across two roots and the second root takes longer than the 5000 ms read deadline
- **THEN** the call fails with `deadline_exceeded`

### Requirement: A multi-root call holds the engine slot until it returns
The owner runs one engine operation at a time and queues none. A multi-root call SHALL hold that single slot until the root it is querying returns, including after its deadline has passed, and a call that arrives meanwhile SHALL be refused with `busy`.

Evidence: `src/mcp/tools.rs::collect_root_batches` · `tests/multiroot.rs::a_stall_in_the_second_root_fails_the_request_and_holds_the_slot`

#### Scenario: Calls are refused while a stalled root is still running
- **WHEN** a `status` call arrives while a multi-root call is stalled in one root, before or after the deadline has passed
- **THEN** the `status` call is refused with `busy`
- **AND** a `status` call made after the stalled call has returned succeeds

### Requirement: Status reports every admitted root
On an owner launched with references, `status` SHALL include a `roots` list with one entry per admitted root, in admission order, giving `alias`, `label`, `root`, `workspace_id`, `coverage`, `source_revision`, `pending_sources`, `scan_state` and `index_state`. Fields that need an open store SHALL be null for a root that has none.

Evidence: `src/mcp/tools.rs` (`status` tool) · `tests/multiroot.rs::a_busy_reference_shows_coverage_while_others_serve`

#### Scenario: A busy reference appears in status with null facts
- **WHEN** a client calls `status` on an owner with a serving primary, a serving `ref1` and a busy `ref2`
- **THEN** `roots` has three entries with aliases `primary`, `ref1` and `ref2`
- **AND** the `ref2` entry has `coverage` `busy` and null `workspace_id`, `source_revision` and `scan_state`

### Requirement: Indexing through the owner refreshes one root in its own store
The `index` tool SHALL accept an optional `root` alias, default `primary`, and SHALL refresh only that root, writing only to that root's own store. Handles issued for other roots SHALL remain valid; a handle for content that changed in the refreshed root becomes stale.

Evidence: `src/mcp/tools.rs` (`index` tool) · `tests/multiroot.rs::indexing_ref1_makes_only_its_pre_edit_handles_stale`

#### Scenario: Re-indexing ref1 invalidates only ref1's old handles
- **WHEN** a file in `ref1` is edited, a client calls `index` with `root: "ref1"`, and then calls `retrieve` with a handle obtained from `ref1` before the edit
- **THEN** the `retrieve` call fails with `stale_handle`

#### Scenario: Other roots' handles keep working
- **WHEN** the client then calls `retrieve` with handles obtained earlier from `primary` and from `ref2`
- **THEN** each call returns one item whose handle ends with its own root's tag

### Requirement: Indexing refuses unknown and unavailable roots
The `index` tool MUST refuse a `root` alias that was not admitted at launch with `invalid_argument`, and MUST refuse a root whose coverage is not `ok` with `root_unavailable`, naming that coverage.

Evidence: `src/mcp/tools.rs` (`index` tool) · `tests/multiroot.rs::unknown_aliases_refuse_and_query_text_admits_nothing`, `tests/multiroot.rs::a_busy_reference_shows_coverage_while_others_serve`

#### Scenario: An unknown root alias is refused
- **WHEN** a client calls `index` with `root: "ref9"` on an owner that admitted two references
- **THEN** the call fails with `invalid_argument`

#### Scenario: A busy root cannot be indexed
- **WHEN** a client calls `index` with the alias of a reference whose coverage is `busy`
- **THEN** the call fails with `root_unavailable` and the message contains `busy`

### Requirement: A compiler-reference import through the owner goes to the selected root
When `index` is called with `scip` (a staged compiler index and its snapshot manifest) and a `root` alias, the owner SHALL import into that root's store only, reading the two staged files from that store's own `imports` directory. Without `root` the import SHALL go to the primary root.

Evidence: `src/mcp/tools.rs::FoundryMcp::index_scip` · no test found for a reference root

#### Scenario: An import for ref1 is read from ref1's store
- **WHEN** a client calls `index` with `root: "ref1"` and `scip` naming files staged in ref1's store, then calls `references` with a handle from `ref1` and a byte offset on an imported symbol
- **THEN** the import report is returned and the `references` response lists that symbol's uses

### Requirement: A handle is read from the root it names
On an owner launched with references, `retrieve`, in text and outline views, SHALL read a handle from the root its root tag names, and from no other. A tag that matches no admitted root MUST be refused with `wrong_workspace`; a tag of an admitted root whose store is not open MUST be refused with `root_unavailable`.

Evidence: `src/mcp/tools.rs::FoundryMcp::root_of_handle` · `tests/multiroot.rs::indexing_ref1_makes_only_its_pre_edit_handles_stale`; refusals and outline view: no test found

#### Scenario: A handle from a reference root is read from that root
- **WHEN** a client calls `retrieve` with a handle returned for `ref2`
- **THEN** the response contains one item whose handle ends with the root tag of `ref2`

#### Scenario: A handle for an unadmitted root is refused
- **WHEN** a client calls `retrieve` with a handle whose root tag matches no admitted root
- **THEN** the call fails with `wrong_workspace`

### Requirement: A retrieve response lists every admitted root
On an owner launched with references, the header of a `retrieve` response, for both the text view and `view: "outline"`, SHALL list every admitted root in admission order with its current revision, or its coverage when its store is not open.

Evidence: `src/mcp/tools.rs::FoundryMcp::retrieve_roots`, `retrieve_outline_roots`, `src/response.rs::pack_retrieve_roots` · no test found

#### Scenario: A read from ref1 still shows a missing ref2
- **WHEN** an owner has a primary, a serving `ref1` and a `ref2` with no store, and a client calls `retrieve` with a handle from `ref1`
- **THEN** the header has three root segments, the last being `ref2(<label>) missing_store`

### Requirement: The references tool answers a handle from the handle's root
On an owner launched with references, the `references` tool (which lists compiler-recorded uses of a symbol) SHALL answer a request seeded by a handle from the root that handle names, with the same `wrong_workspace` and `root_unavailable` refusals as `retrieve`.

Evidence: `src/mcp/tools.rs::FoundryMcp::references_roots` · `tests/multiroot.rs::references_routes_by_handle_root_and_symbol_seeds_query_the_primary`

#### Scenario: A handle seed is answered by its own root
- **WHEN** a reference root holds imported compiler references and a client calls `references` with a handle from that root and a byte offset on a symbol
- **THEN** the response lists that symbol's references with `coverage:complete`

#### Scenario: Routing refusals name the cause
- **WHEN** a client calls `references` with a handle whose root tag matches no admitted root, or one that names a reference with no store
- **THEN** the first call fails with `wrong_workspace` and the second with `root_unavailable`

### Requirement: A references lookup by symbol identifier uses the primary root only
On an owner launched with references, a `references` request seeded by a symbol identifier SHALL be answered from the primary root only; the owner SHALL NOT search reference roots for that symbol.

Evidence: `src/mcp/tools.rs` (`references` tool) · `tests/multiroot.rs::references_routes_by_handle_root_and_symbol_seeds_query_the_primary`

#### Scenario: A symbol known only to a reference root is not found
- **WHEN** a client calls `references` with the identifier of a symbol that only a reference root's import knows
- **THEN** the response has no items and reports `coverage:unavailable`

### Requirement: A references response lists every admitted root
On an owner launched with references, the header of a `references` response SHALL list every admitted root with its own revision or coverage, whichever root answered.

Evidence: `src/mcp/tools.rs::FoundryMcp::references_roots` · `tests/multiroot.rs::references_headers_list_every_root_and_malformed_fields_win_over_routing`

#### Scenario: The header names the answering root and the others
- **WHEN** an owner has a primary, a serving `ref1` and a `ref2` with no store, and a client calls `references` with a handle from `ref1`
- **THEN** the header has three root segments: `primary(<label>) r<revision>`, `ref1(<label>) r<revision>` and `ref2(<label>) missing_store`

### Requirement: Malformed references arguments are refused before routing
The `references` tool MUST refuse a malformed argument with `invalid_argument` before it routes the handle, even when the handle names an unknown or unavailable root.

Evidence: `src/mcp/tools.rs` (`references` tool) · `tests/multiroot.rs::references_headers_list_every_root_and_malformed_fields_win_over_routing`

#### Scenario: A malformed field wins over a routing refusal
- **WHEN** a client calls `references` with a handle for an unknown or unavailable root and `tokens: null`, `limit: 0` or an invalid `after` cursor
- **THEN** the call fails with `invalid_argument`

### Requirement: Task context requires the primary root
On an owner launched with `--experimental-task-context` and references, a `context` call that names a `task_id` (a saved notebook task) MUST be refused with `unsupported_mode` unless the primary root is selected and serving. The task view (its `task-view:` line) SHALL come from the primary root's store and appear once.

Evidence: `src/mcp/tools.rs::FoundryMcp::context_roots` · `tests/task_retrieval.rs::multi_root_context_includes_primary_task_once_and_requires_primary_selection`

#### Scenario: A task view is delivered once beside reference sources
- **WHEN** a client calls `context` with the `task_id` and `task_revision` of a primary-root task and no `roots`
- **THEN** the response contains exactly one `task-view:` line for the primary root's task, cites the reference root, and stays within the requested tokens

#### Scenario: A task request that excludes the primary is refused
- **WHEN** the same call is made with `roots: ["ref1"]`
- **THEN** the call fails with `unsupported_mode`

### Requirement: Evidence composed across roots uses the primary root's task only
With `--experimental-task-context`, `context` with `compose_evidence: true` across several roots SHALL use one task, read from the primary root, report scope `admitted_roots_primary_task`, and cite sources under each root's own handles. It MUST be refused with `unsupported_mode` when the primary root is not selected and serving.

Evidence: `src/task_evidence.rs` (`Plan::merge`) · `tests/task_evidence.rs::admitted_root_composition_uses_one_primary_task_and_preserves_root_identity`

#### Scenario: Composition covers both roots under one primary task
- **WHEN** a client calls `context` with a primary-root `task_id`, `compose_evidence: true` and `roots: ["primary", "ref1"]`
- **THEN** the evidence report has scope `admitted_roots_primary_task`, lists both roots' workspace identifiers, and cites a source from each root
- **AND** the response contains one `task-view:` line and no task from the reference root's store

#### Scenario: Composition without the primary is refused
- **WHEN** the same call is made with `roots: ["ref1"]`
- **THEN** the call fails with `unsupported_mode`

### Requirement: Notebook and working-file review tools act on the primary root only
On an owner launched with `--experimental-task-context` and references, `task_context` (the task notebook) and `diff_impact` (review of named working files) SHALL read and write the primary root's store only. They accept no root selector; a reference root's store is changed only by `index` with that root's alias.

Evidence: `src/mcp/tools.rs` (`task_context` and `diff_impact` tools use the primary store) · no test found on an owner with references

#### Scenario: A notebook in a reference root's store is not listed
- **WHEN** a reference root's store holds a saved task and a client calls `task_context` with the primary root's `workspace_id` and `{"op":"list"}`
- **THEN** the list contains only the primary root's tasks

### Requirement: A reference-only call on a semantic owner is the plain baseline
On an owner launched with `--semantic-profile`, a call that selects only reference roots SHALL make no embedding request and SHALL return the same bytes as an owner without a semantic profile.

Evidence: `src/mcp/tools.rs::FoundryMcp::search_roots`, `context_roots` · `tests/neural_retrieval.rs::semantic_evidence_stays_primary_only_in_a_multi_root_owner`

#### Scenario: Selecting only the reference spends no embedding
- **WHEN** a client calls `search` or `context` selecting only the reference root on an owner with a ready semantic profile
- **THEN** no embedding request is made and the response equals the one an owner without a semantic profile returns

### Requirement: The file watcher follows the primary root only
On an owner launched with `--watch` and references, the watcher SHALL pick up file changes in the primary root only. A changed file in a reference root SHALL stay as last indexed until that root is indexed explicitly.

Evidence: `src/mcp/startup.rs::open_owner` · `tests/watch.rs::shared_http_watches_only_primary_and_failed_bind_releases_store`

#### Scenario: An edit in a reference root is not picked up by the watcher
- **WHEN** an owner runs with `--watch` and one reference, and a file is edited in both the primary root and the reference root
- **THEN** a `search` finds the primary root's new content
- **AND** the reference root's store still holds the file's earlier content
