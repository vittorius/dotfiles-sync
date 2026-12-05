# API sync report

The [spec](../spec.md) is present. A feature SAD and runtime sequences are pending. The [architecture map](../../../architecture-map.md#conventions), the spec, and the [CLI entry point](../../../../src/main.rs) establish the executable interface. The resulting [CLI contract](cli.md) covers synchronous process output and exit behavior.

`data-model.md` is absent under the quick-route no-schema-change skip. [Migration 0001](../../../../migrations/0001_initial.sql) establishes the existing schema version. The feature introduces no entities, staged migrations, or schema-backed interface fields.

## Field origins

| Contract element | Origin | Confidence |
|---|---|---|
| Executable name and empty argument list | Spec §1, US-01, and AC-01 | High |
| Help stdout, empty stderr, and exit `0` | AC-01 and §6. The existing executable’s `--help` output and successful exit provide the reference. | High |
| Invalid-argument diagnostic, streams, and exit status | AC-02 preserves the current parser behavior. A direct run with `--unknown-option` returned exit `2`, empty stdout, and a diagnostic with a usage hint on stderr. | High |
| Permission and filesystem constraints | AC-03 and AC-04 | High |
| Working directory, missing home, and offline behavior | AC-05 and §6 | High |

## Drift check

| Check | Result |
|---|---|
| Operation and data model | Pass. No contract element relies on persisted data or a schema constraint. |
| Errors and existing behavior | Pass. Direct runs confirmed the reference behavior for `--help`, an unknown top-level option, and an unexpected argument to `init`. The no-argument run still exits quietly, which is the implementation gap described in the spec. |
| Validation and constraints | Pass. The contract preserves invalid-argument behavior and maps permissions, local state, and networking conditions to the spec. |
| Contract and sequences | Pending upstream. No feature SAD or runtime sequences exist to cross-check. The outcomes below trace directly to the spec. |

| Spec coverage | Contract coverage |
|---|---|
| US-01 · AC-01 | Empty invocation succeeds with identical help stdout and empty stderr. |
| US-01 · AC-02 | Invalid arguments retain their diagnostics, streams, and failure status. |
| US-01 · AC-03 | Usage succeeds with the caller’s current permissions and an unwritable home. |
| US-01 · AC-04 | Usage accesses no home, repository, or backup configuration and makes no filesystem changes. |
| US-01 · AC-05 | Usage succeeds outside home when the configured home path is missing. |
| §6 | Output parity is measured in equivalent environments, including with networking denied. |

Every contract outcome maps back to US-01 and its criteria. If design adds runtime sequences, reconcile their success and error branches against this contract.
