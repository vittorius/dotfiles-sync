---
id: "T1"
title: "Resolve and validate the account home"
layer: "app"
deps: []
blocks: ["T6"]
acs: ["AC-03", "AC-05"]
files_hint: ["src/lib.rs", "src/initialization/home.rs"]
owner: "Tech Lead"
estimate: "3h"
context_budget: "S"
status: "done"
step: "COMMIT"
---

# T1 — Resolve and validate the account home

## Place in the sequence

- **Blocked by** None.
- **Blocks** T6 — Compose the initialization workflow.
- **Wave 1** Can start from the current scaffold.
- **Lane** Shared files serialize work with T2 through `src/lib.rs`, T4 through `src/lib.rs`, T5 through `src/lib.rs`, T6 through `src/lib.rs`.

## Why (user story)

> **As an** Owner\
> **I want** to see why Initialization failed\
> **So that** I can address the cause before retrying.
>
> — `spec.md §4, US-03, verbatim` · [Full text](../spec.md)

> **As an** Owner\
> **I want** the command to target my home directory when I invoke it elsewhere\
> **So that** I can prepare for backup without changing directories.
>
> — `spec.md §4, US-04, verbatim` · [Full text](../spec.md)

This task contributes by delivering the following change. Implement home resolution with OS-native paths and preserve validation and account lookup causes in the module error.

## Inlined context

> The command uses the home directory named by `HOME` when that variable is set and falls back to the current OS account’s home when it is unset. The selected path must be absolute and refer to an existing directory. An explicitly supplied empty, relative, or unusable value fails with a diagnostic.
>
> — `spec.md §1, home selection, verbatim` · [Full text](../spec.md)

> Home resolution, missing Git, probe, and permission errors terminate the attempt with a diagnostic. If the destination appeared during preparation, reclassify it as an existing Home repository or a metadata conflict. After publication an empty staging directory cleanup failure produces a warning with its path while Initialization still reports success.
>
> — `sad.md §6, resolution failures, verbatim` · [Full text](../sad.md)

> | `src/initialization.rs` | Implement the local workflow and preserve failure causes. |
>
> — `sad.md §5, library boundary, verbatim` · [Full text](../sad.md)

If an excerpt is insufficient or contradicts the code, check the linked source in full before proceeding.

## Data delta

No DB changes.

## API contract

Internal — no API surface.

## Acceptance criteria

### AC-03 (US-03) — error

> **Given** the home directory cannot be determined, or Initialization fails while preparing it\
> **When** the Owner requests Initialization\
> **Then** the CLI identifies the failed operation, includes the affected location when known and the available cause, and exits with failure.
>
> — `spec.md §5, AC-03, verbatim` · [Full text](../spec.md)

### AC-05 (US-04) — cross-context

> **Given** the Owner invokes the CLI from a different directory, including from inside another repository\
> **When** the Owner requests Initialization\
> **Then** the CLI targets only the resolved home directory and leaves that other repository untouched. If Git environment settings name another worktree or metadata location, the CLI still targets only the resolved home directory.
>
> — `spec.md §5, AC-05, verbatim` · [Full text](../spec.md)

## Checklist

- [x] Implement home resolution with OS-native paths and preserve validation and account lookup causes in the module error.
- [x] Use an injected lookup in unit tests to avoid depending on the real account.
- [x] Register the home test module through a test-only declaration in `src/lib.rs` until T6 wires it into production.

Files · `src/lib.rs`, `src/initialization/home.rs`.

## Edge cases

| Case | Behaviour |
|---|---|
| Empty, relative, missing, or non-directory HOME | Return a validation error with the path when known. |
| Unset HOME and account lookup fails | Report the lookup failure. |

Derived from the marked acceptance criteria and runtime excerpts above.

## Definition of Done

- [x] Home resolver unit tests pass for an explicit absolute path, invalid explicit values, and unset HOME with an injected account lookup.
- [x] The inlined hard rules hold.
- [x] `cargo fmt --check`, `cargo build`, `cargo test`, and `cargo clippy --all-targets -- -D warnings` pass.
