# Epic — cli-usage-no-args

[Spec](../spec.md) · [Design](../sad.md) · [CLI contract](../contracts/cli.md) · [ADR 0001](../adr/0001-reuse-explicit-help-parser-path.md) · [ADR 0002](../adr/0002-retain-current-filesystem-regression-coverage.md)

## Goal

A bare dotfiles-sync invocation displays the same top-level usage as explicit help and exits successfully.

## Scope

- **In.** The existing CLI entry point and its integration tests.
- **Out.** Help copy changes, new commands, and behavior changes for existing argument lists.

## Task map

```mermaid
flowchart LR
    T1["Route an empty invocation through explicit help"]
```

## Tasks

[Tracker](tracker.md) · [Machine-readable task plan](../tasks.json)

| # | Task | Layer | Blocked by | DoD (short) |
|---|---|---|---|---|
| T1 | [Route an empty invocation through explicit help](route-empty-invocation-to-help.md) | ports | — | Byte-identical help, no filesystem effects, and preserved parser behavior. |

## Risks / Hard rules

Help must complete before application dispatch and without accessing home, its repository, or backup configuration. It makes no filesystem changes. Verify both help invocations with networking denied.
