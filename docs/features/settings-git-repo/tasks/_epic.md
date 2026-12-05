# Epic — settings-git-repo

[Spec](../spec.md) · [Design](../sad.md) · [CLI contract](../contracts/cli.md) · [Accepted ADRs](../adr/)

## Goal

Give the Owner one local command to create a Home repository, confirm where it was created, and diagnose failed attempts. Preserve existing home files and repositories, including when attempts overlap.

## Scope

- **In scope** Home resolution, Git inspection and isolated preparation, exclusive publication, CLI output, and macOS verification.
- **Out of scope** Remote setup, repository settings, path selections, backup, restoration, and adoption of an existing repository.

## Task map

```mermaid
flowchart LR
    T1["T1 Resolve and validate the account home"]
    T2["T2 Isolate system Git invocation"]
    T3["T3 Implement exclusive metadata publication"]
    T4["T4 Classify repositories at the home root"]
    T5["T5 Prepare and clean up owned staging"]
    T6["T6 Compose the initialization workflow"]
    T7["T7 Expose the init subcommand"]
    T8["T8 Verify macOS CLI acceptance scenarios"]
    T2 --> T4
    T2 --> T5
    T1 --> T6
    T3 --> T6
    T4 --> T6
    T5 --> T6
    T6 --> T7
    T7 --> T8
```

The dependency graph permits T1, T2, and T3 to start independently on logic, and T4 and T5 after the Git adapter lands. Shared Rust module declarations and dependency manifests serialize edits to those files. The task pages record those overlaps.

## Tasks

[Tracker](tracker.md) · [Implementation manifest](../tasks.json)

| # | Task | Layer | Blocked by | DoD (short) |
|---|---|---|---|---|
| T1 | [Resolve and validate the account home](resolve-home.md) | app | — | Home resolver unit tests pass for an explicit absolute path, invalid explicit values, and unset HOME with an injected account lookup. |
| T2 | [Isolate system Git invocation](isolate-system-git.md) | app | — | Git adapter tests verify the explicit working directory, isolated Git state, missing-Git guidance, and distinct launch or command failures. |
| T3 | [Implement exclusive metadata publication](publish-metadata.md) | app | — | Filesystem tests verify one winner for overlapping exclusive renames and preservation of occupied directories and dangling symlinks. |
| T4 | [Classify repositories at the home root](classify-home-repository.md) | app | T2 | Probe tests distinguish regular, empty, linked, and bare home repositories from ancestors, occupied invalid entries, and operational errors. |
| T5 | [Prepare and clean up owned staging](prepare-owned-staging.md) | app | T2 | Staging tests verify empty non-bare metadata, owned cleanup, permission failures, and a cleanup failure that retains the original cause and remaining path. |
| T6 | [Compose the initialization workflow](wire-initialization.md) | app | T1, T3, T4, T5 | Workflow tests verify success at publication, late-destination reclassification, owned cleanup on failure, and success with a warning after publication. |
| T7 | [Expose the init subcommand](expose-init-command.md) | ports | T6 | CLI smoke tests verify init argument parsing, success location on stdout, and operation diagnostics on stderr with a failing exit status. |
| T8 | [Verify macOS CLI acceptance scenarios](verify-cli-scenarios.md) | tests | T7 | macOS CLI integration tests pass with isolated homes and verify diagnostics, repository and file preservation, overlapping attempts, and equivalent outcomes without network access. |


## Risks / Hard rules

- Run the release fixtures on macOS and repeat them with networking disabled. Preserve pre-existing files and repositories. [Spec §6](../spec.md#6-non-functional-requirements)
- Confirm an exact home-root hit, retain operational probe errors, and preserve any occupied destination. [SAD §11](../sad.md#11-risks-and-technical-debt)
- Treat exclusive publication as success. Clean only owned staging and report any remaining path. [ADR 0002](../adr/0002-publish-git-metadata-atomically.md)
