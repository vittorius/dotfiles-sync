# API sync report

The [spec](../spec.md) and [SAD](../sad.md) are present. The SAD declares `cli`, and its [runtime sequence](../sad.md#6-runtime-view) describes synchronous invocation of the executable. The [CLI contract](cli.md) also reflects the accepted [ADR 0001](../adr/0001-reuse-explicit-help-parser-path.md) and the baseline behavior of the [CLI entry point](../../../../src/main.rs).

`data-model.md` is absent under the quick-route no-schema-change skip. [Migration 0001](../../../../migrations/0001_initial.sql) establishes the existing schema version. The feature introduces no entities, staged migrations, or schema-backed interface fields.

## Field origins

| Contract element | Origin | Confidence |
|---|---|---|
| Executable name and empty argument list | Spec §1, US-01, AC-01, and SAD §4 | High |
| Help stdout, empty stderr, and exit `0` | AC-01, spec §6, and the first SAD §6 branch. The existing executable’s `--help` provides the reference. | High |
| Invalid-argument diagnostic, streams, and exit status | AC-02 and the second SAD §6 branch. A direct run with `--unknown-option` returned exit `2`, empty stdout, and a diagnostic with a usage hint on stderr. | High |
| Other accepted arguments | Spec §3, the final SAD §6 branch, and ADR 0001. A literal `--` exits `0` with both streams empty. | High |
| Permission and filesystem constraints | AC-03, AC-04, and SAD §§6 and 8 | High |
| Working directory, missing home, and offline behavior | AC-05, spec §6, and SAD §§6 and 10 | High |

## Drift check

| Check | Result |
|---|---|
| Operation and data model | Pass. No contract element relies on persisted data or a schema constraint. |
| Errors and existing behavior | Pass. Direct runs confirmed the reference behavior for `--help`, an unknown top-level option, an unexpected argument to `init`, and literal `--`. The no-argument run still exits quietly, which is the implementation gap described in the spec. |
| Validation and constraints | Pass. The contract preserves invalid-argument behavior and maps permissions, local state, and networking conditions to the spec. |
| Contract and sequences | Pass. Each SAD §6 branch maps to the exit status and output table. Permission and local-state constraints describe conditions where the help branch still succeeds. |

| SAD §6 branch | Contract coverage |
|---|---|
| Empty arguments or explicit top-level help | Successful exit, equivalent help on stdout, and empty stderr. |
| Unrecognized argument | Existing failure status and diagnostic output. |
| Other accepted arguments | Existing invocation behavior, including successful silent exit for literal `--`. |

| Spec coverage | Contract coverage |
|---|---|
| US-01 · AC-01 | Empty invocation succeeds with identical help stdout and empty stderr. |
| US-01 · AC-02 | Invalid arguments retain their diagnostics, streams, and failure status. |
| US-01 · AC-03 | Usage succeeds with the caller’s current permissions and an unwritable home. |
| US-01 · AC-04 | Usage accesses no home, repository, or backup configuration and makes no filesystem changes. |
| US-01 · AC-05 | Usage succeeds outside home when the configured home path is missing. |
| §6 | Output parity is measured in equivalent environments, including with networking denied. |

All four drift checks passed. Every contract outcome maps back to US-01 and its acceptance criteria or to the existing behavior preserved by spec §3. The reconciliation adds traceability and makes the preserved delimiter behavior explicit.
