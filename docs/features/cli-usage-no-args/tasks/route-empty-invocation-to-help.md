---
id: "T1"
title: "Route an empty invocation through explicit help"
layer: "ports"
deps: []
acs: ["AC-01", "AC-02", "AC-03", "AC-04", "AC-05"]
files_hint: ["src/main.rs", "tests/cli.rs"]
status: "done"
blocks: []
owner: "Tech Lead"
estimate: "2h"
context_budget: "M"
step: "COMMIT"
---

# T1 — Route an empty invocation through explicit help

## Place in the sequence

- Wave 1. Blocked by none and blocks no other tasks.
- The entry-point change and the regression tests land together under one gate.

## Why (user story)

> **As the** Owner\
> **I want** usage when I run the CLI without arguments\
> **So that** I can choose a command from the same guidance available through explicit help.
>
> `spec.md §4, US-01, verbatim` · [Source](../spec.md#4-user-stories)

The task gives the Owner immediate command guidance on an empty invocation.

## Inlined context

> Running dotfiles-sync without arguments currently exits successfully with no output. The Owner observed this when running `cargo run`. Showing the existing usage message gives the Owner a way to discover the available commands from that first invocation.
>
> `spec.md §1, context, verbatim` · [Source](../spec.md#1-context)

> `src/main.rs` · Route an empty argument list to the parser’s explicit help path. Pass all other argument lists through unchanged.
> `tests/cli.rs` · Exercise the executable with controlled arguments, working directory, and home settings.
>
> `sad.md §5, entry point and integration tests, abridged` · [Source](../sad.md#5-building-block-view)

> The Owner interacts with one synchronous CLI process. Home permissions, repository state, presence of backup configuration, and network availability do not affect usage.
>
> `sad.md §6, invocation context, verbatim` · [Source](../sad.md#6-runtime-view)

> **Hard rule.** The help path must exit before any home, repository, or backup configuration access and must make no filesystem changes.
>
> `sad.md §11, hard rule, verbatim` · [Source](../sad.md#11-risks-and-technical-debt)

> Reuse the explicit help parser path. The existing parser supplies output, formatting, and termination for both help invocations. Leave nonempty argument lists intact.
>
> `ADR 0001 §Decision outcome, parser path, verbatim` · [Source](../adr/0001-reuse-explicit-help-parser-path.md)

> Help consistency · Zero differences in standard output for both help invocations in the same environment
> Local operation · Both help invocations succeed with zero network access available
>
> `spec.md §6, help parity and offline operation, abridged` · [Source](../spec.md#6-non-functional-requirements)

When a source slice is insufficient or differs from the code, read the linked source before proceeding.

## Data delta

No DB changes.

## API contract

> | Invocation | Exit status | Standard output | Standard error |
> |---|---|---|---|
> | `dotfiles-sync` | `0` | Byte-for-byte match with explicit top-level help | Empty |
> | `dotfiles-sync --help` | `0` | Existing top-level help | Empty |
> | Unrecognized argument | Existing failure status | Existing output | Existing invalid-argument diagnostic and output |
> | Other accepted arguments | Existing exit status | Existing output | Existing output |
>
> The invalid-argument row preserves current parser behavior. For example, `dotfiles-sync --unknown-option` currently exits `2`, leaves stdout empty, and reports the unexpected option on stderr with a usage hint. A literal `dotfiles-sync --` passes a delimiter and retains its successful exit with both streams empty.
>
> `contracts/cli.md §Exit status and output, invocation outcomes, abridged` · [Source](../contracts/cli.md#exit-status-and-output)

## Acceptance criteria

### AC-01 — Happy path

> **Given** the Owner can run the CLI\
> **When** the Owner invokes it without arguments\
> **Then** it prints the same usage message as `--help` to standard output, leaves standard error empty, and exits successfully.
>
> `spec.md §5, AC-01, verbatim` · [Source](../spec.md#5-acceptance-criteria)

### AC-02 — Error

> **Given** the Owner supplies an unrecognized argument\
> **When** the CLI handles the invocation\
> **Then** the invocation keeps its existing invalid-argument diagnostic, standard output, standard error, and failure exit status.
>
> `spec.md §5, AC-02, verbatim` · [Source](../spec.md#5-acceptance-criteria)

### AC-03 — Authorization

> **Given** the Owner can run the CLI but lacks write access to their home directory\
> **When** the Owner invokes it without arguments\
> **Then** the CLI displays usage and exits successfully under the Owner’s current permissions.
>
> `spec.md §5, AC-03, verbatim` · [Source](../spec.md#5-acceptance-criteria)

### AC-04 — Domain invariant

> **Given** the Owner can run the CLI, regardless of whether their home contains an existing repository or backup configuration\
> **When** the Owner invokes the CLI without arguments\
> **Then** it displays usage without accessing the home directory, its repository, or backup configuration, and makes no filesystem changes.
>
> `spec.md §5, AC-04, verbatim` · [Source](../spec.md#5-acceptance-criteria)

### AC-05 — Cross-context

> **Given** the Owner invokes the CLI from a working directory outside their home and the configured home path does not exist\
> **When** the invocation has no arguments\
> **Then** usage matches explicit help in the same environment and the CLI exits successfully.
>
> `spec.md §5, AC-05, verbatim` · [Source](../spec.md#5-acceptance-criteria)

## Checklist

- [x] In `tests/cli.rs`, write `no_arguments_match_explicit_help` to compare stdout byte for byte, assert success and empty stderr, and include a temporary working directory outside a nonexistent configured home. Confirm the parity assertion fails against the silent baseline.
- [x] In `tests/cli.rs`, add `no_arguments_preserve_local_state` using temporary home, repository, backup configuration, and working-directory fixtures. Compare filesystem snapshots and cover an unwritable home under ordinary account permissions.
- [x] In `tests/cli.rs`, add `nonempty_invocations_keep_parser_behavior` for an unknown option and literal `--`, comparing status, stdout, and stderr with the established baseline.
- [x] In `src/main.rs`, detect a genuinely empty OS-native argument list and route it to the parser’s existing explicit-help path. Preserve the executable name and pass nonempty arguments through unchanged.
- [x] Inspect `src/main.rs` to confirm help exits before application dispatch. Run both forms of help with networking denied and compare outputs and exit status.

## Edge cases

| Case | Behaviour |
|---|---|
| Missing or unwritable home | Usage succeeds with the explicit-help output under existing permissions. |
| Existing home repository or backup configuration | Usage completes before application dispatch. Temporary filesystem snapshots remain identical. |
| Unknown option | Existing diagnostic, output streams, and failure status. |
| Literal `--` | Existing successful exit with both streams empty. |

## Definition of Done

- [x] The CLI integration tests no_arguments_match_explicit_help, no_arguments_preserve_local_state, and nonempty_invocations_keep_parser_behavior pass, and the offline help comparison succeeds.
- [x] The hard rule holds by fixture comparison and dispatch inspection.
- [x] `cargo fmt --check`, `cargo build`, `cargo test`, and `cargo clippy --all-targets -- -D warnings` pass.
