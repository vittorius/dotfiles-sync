# API sync report

The [spec](../spec.md) and [SAD](../sad.md) are present. The SAD declares `cli`. Its runtime view describes synchronous invocation of a local executable. The interface contract is [cli.md](cli.md).

`data-model.md` is absent under the quick-route no-schema-change skip. The existing schema was checked against [migration 0001](../../../../migrations/0001_initial.sql), the [SQLite runner](../../../../src/database.rs), and the [architecture map](../../../architecture-map.md#conventions). Initialization publishes filesystem metadata and uses no SQLite columns. Interface fields derive from the spec, SAD, and accepted ADRs.

## Field origins

| Field | Origin | Confidence |
|---|---|---|
| `init.command` | SAD §4 declares `dotfiles-sync init`. | High |
| `init.arguments`, `init.flags` | SAD §4 declares a bare subcommand, with home selection prescribed by spec §1. | High |
| `init.environment.HOME` | Spec §1 and SAD §§4 and 6 define explicit home selection and the unset fallback. | High |
| `init.environment.executable_search_path` | ADR 0001 and SAD §4 require system Git on the executable search path and an isolated Git child environment. | High |
| `init.exit_status` | Spec §5 and SAD §4 require success or a nonzero failure. `0` is the process success convention. | High |
| `init.stdout.repository_location` | AC-01 and SAD §§4 and 6 require confirmation with the location. | High |
| `init.stderr.operation`, `init.stderr.path`, `init.stderr.cause` | AC-02, AC-02c, AC-03, AC-04 and SAD §§4, 6 and 8 define diagnostics, including missing Git and permission failures. | High |
| `init.stderr.installation_guidance` | ADR 0001 requires installation guidance when system Git is missing. | High |
| `init.stderr.cleanup_cause`, `init.stderr.remaining_path` | AC-03b and SAD §§6 and 8 require preserving the original failure and reporting any cleanup failure and remaining path. SAD §6 defines the warning after successful publication. | High |

## Drift check

| Check | Result |
|---|---|
| Operation and data model | Pass. The command writes owned staging and the Home repository’s `.git`. The existing SQLite schema supplies no contract fields. |
| Errors and repository definitions | Pass. The [current Clap entry point](../../../../src/main.rs) exposes no Initialization error codes or message templates. SAD §§5 and 8 assign typed errors to the future library operation and human-readable diagnostics to the CLI. |
| Validation and constraints | Pass. The command follows the upstream `HOME` validation, exact home targeting, Git isolation, and current-account permission constraints. |
| Contract and sequences | Pass. Each user-visible outcome has a contract result. Branches for home targeting, configuration, and staging describe conditions within those outcomes. |

| Spec coverage | Sequence outcome | Contract coverage |
|---|---|---|
| US-01 · AC-01 | Publish successfully and optionally warn if empty staging cleanup fails. | Success status, stdout location, stderr warning. ADR 0001 establishes the Git prerequisite. |
| US-02 · AC-02, AC-02b, AC-02c | Existing repository, occupied metadata, and overlapping attempts with one publisher or none. | Existing-repository and metadata-conflict failures, preservation, and per-attempt outcomes. |
| US-03 · AC-03, AC-03b, AC-04 | Invalid home, missing Git, launch or probe error, staging or publication error, permission failure, or cleanup failure. | Nonzero exit and stderr diagnostic, installation guidance for missing Git, and original failure plus cleanup details when applicable. |
| US-04 · AC-05, AC-05b | Resolve home from `HOME` or the account, isolate Git settings, and exclude an ancestor repository. | Target and prerequisites, invalid-home failure, and success at the resolved root. |
| US-05 · AC-06 | Preserve files when publication succeeds or Initialization fails. | Filesystem preservation and zero commits, files recorded for a commit, or uploads. |

The four checks passed. The contract carries the accepted ADR 0001 override for AC-01 and AC-03. Example diagnostic wording is illustrative, and failures guarantee a nonzero exit without reserving individual numeric codes.
