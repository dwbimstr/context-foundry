## ADDED Requirements

### Requirement: Doctor reports registration, owner and live connection as separate layers
`foundry --store DIR doctor` SHALL add a `layers` object with `registration`, `owner` and `live`. Each layer has a `code` from a fixed list, a `blocking` flag and a one-line `fix`. The existing `connection` field, its four values and the exit status MUST stay unchanged.

Evidence: src/shared_owner.rs `doctor` (proposed) · tests/mcp.rs::doctor_reports_each_layer_with_a_stable_code (proposed)

#### Scenario: Nothing holds the store and no host file is named
- **WHEN** an operator runs `foundry --store DIR doctor` on a store with no published record and no running server
- **THEN** `connection` is `offline`, `layers.registration.code` is `not_checked`, `layers.owner.code` is `offline`, `layers.live.code` is `not_attempted`, and no layer is blocking

#### Scenario: A shared server answers for this store
- **WHEN** an operator runs `doctor` with the token variable set while the advertised server for this store runs
- **THEN** `connection` is `authenticated_http`, `layers.owner.code` is `advertised` and `layers.live.code` is `connected`

#### Scenario: The advertised server cannot be reached
- **WHEN** an operator runs `doctor` on a store whose published record names a server that is no longer listening
- **THEN** `connection` is `advertised_unavailable`, `layers.owner.code` is `advertised`, `layers.live.code` is `unreachable` and `layers.live.blocking` is true

#### Scenario: A server without a published record holds the store
- **WHEN** an operator runs `doctor` while a standard-input server holds the store
- **THEN** `connection` is `busy_unadvertised` and `layers.owner.code` is `busy_unadvertised`

### Requirement: The owner and live layers use a fixed set of codes
The `owner` code SHALL be one of `advertised`, `busy_unadvertised` or `offline`. The `live` code SHALL be one of `connected`, `not_attempted`, `credential_unavailable`, `unreachable`, `other_store` or `refused`. A live code other than `connected` or `not_attempted` MUST be blocking.

Evidence: src/shared_owner.rs `doctor`, `read` (proposed) · tests/mcp.rs::doctor_reports_each_layer_with_a_stable_code (proposed)

#### Scenario: The token variable is not set
- **WHEN** an operator runs `doctor` without the token variable while the advertised server runs
- **THEN** `layers.live.code` is `credential_unavailable`, it is blocking, and the output contains no token value

### Requirement: Doctor checks a named host file without changing it
With `--host HOST --host-config FILE`, doctor SHALL read FILE and report one `registration` code: `registered`, `missing`, `edited`, `other_store` or `unreadable`. It MUST NOT write FILE and MUST NOT print any value from another entry. Every code except `registered` and `not_checked` is blocking.

Evidence: src/shared_owner.rs `doctor`; src/bootstrap.rs owned-entry lookup (proposed) · tests/mcp.rs::doctor_checks_a_named_host_file_read_only (proposed)

#### Scenario: The host file names this store
- **WHEN** an operator applies `connect --host omp --apply-config FILE` for this store and then runs `doctor --host omp --host-config FILE`
- **THEN** `layers.registration.code` is `registered` and FILE is byte-identical before and after

#### Scenario: The host file names another store
- **WHEN** FILE holds Foundry's owned entry written for a different store and the operator runs `doctor --host omp --host-config FILE`
- **THEN** `layers.registration.code` is `other_store` and it is blocking

#### Scenario: Foundry's entry was edited by hand
- **WHEN** the owned entry in FILE no longer matches what Foundry recorded when it wrote the entry
- **THEN** `layers.registration.code` is `edited`, and FILE is unchanged

#### Scenario: No Foundry entry
- **WHEN** FILE holds other servers but no Foundry entry
- **THEN** `layers.registration.code` is `missing`, and the output contains none of the other servers' values

### Requirement: Host-file options are checked before anything is read
`--host` and `--host-config` MUST be given together. A host outside the hosts `connect` accepts MUST fail with `host_unsupported` and exit code 2. Both options MUST be refused as an invalid argument with `--shared-owner` or `--worktree-of`.

Evidence: src/cli.rs `Doctor`, `shared_read` (proposed) · tests/mcp.rs::doctor_checks_a_named_host_file_read_only (proposed)

#### Scenario: A host file through the shared route
- **WHEN** an operator runs `foundry --store DIR --shared-owner doctor --host omp --host-config FILE`
- **THEN** the command fails with an invalid-argument error and FILE is not opened

#### Scenario: An unknown host
- **WHEN** an operator runs `doctor --host unknown-host --host-config FILE`
- **THEN** the command fails with code `host_unsupported` and exit code 2
