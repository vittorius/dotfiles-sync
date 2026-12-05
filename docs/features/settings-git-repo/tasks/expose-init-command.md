---
id: "T7"
title: "Expose the init subcommand"
layer: "ports"
deps: ["T6"]
blocks: ["T8"]
acs: ["AC-01", "AC-03", "AC-03b", "AC-04"]
files_hint: ["src/main.rs", "tests/cli.rs"]
owner: "Tech Lead"
estimate: "3h"
context_budget: "M"
status: "done"
step: "COMMIT"
---

# T7 — Expose the init subcommand

## Place in the sequence

- **Blocked by** T6 — Compose the initialization workflow.
- **Blocks** T8 — Verify macOS CLI acceptance scenarios.
- **Wave 4** Starts when the listed dependencies pass their gates.
- **Lane** Shared files serialize work with T8 through `tests/cli.rs`.

## Why (user story)

> **As an** Owner\
> **I want** to create a Home repository from the CLI\
> **So that** I can prepare my machine for backup setup.
>
> — `spec.md §4, US-01, verbatim` · [Full text](../spec.md)

> **As an** Owner\
> **I want** to see why Initialization failed\
> **So that** I can address the cause before retrying.
>
> — `spec.md §4, US-03, verbatim` · [Full text](../spec.md)

This task contributes by delivering the following change. Add the zero-argument init subcommand using the existing Clap entry point.

## Inlined context

> 1. **CLI surface.** Expose `dotfiles-sync init` through Clap. The binary maps the library result to a location on stdout or a diagnostic on stderr and a nonzero exit.
>
> — `sad.md §4, terminal boundary, verbatim` · [Full text](../sad.md)

> Home resolution, missing Git, probe, and permission errors terminate the attempt with a diagnostic. If the destination appeared during preparation, reclassify it as an existing Home repository or a metadata conflict. After publication an empty staging directory cleanup failure produces a warning with its path while Initialization still reports success.
>
> — `sad.md §6, post-publication warning, verbatim` · [Full text](../sad.md)

> Use system Git for repository inspection and metadata creation. Run it directly and isolate inherited Git environment, configuration and templates. If Git is missing, report the launch failure and suggest installing Git.
>
> — `adr/0001-use-system-git.md §Decision outcome, ADR 0001, verbatim` · [Full text](../adr/0001-use-system-git.md)

If an excerpt is insufficient or contradicts the code, check the linked source in full before proceeding.

## Data delta

No DB changes.

## API contract

> dotfiles-sync init
> | Exclusive publication succeeds | `0` | Confirm the Home repository location on stdout. If empty staging cleanup fails after publication, also warn on stderr and include the remaining path. |
> | A valid Home repository already exists, including an empty repository, a linked worktree rooted at home, or a bare repository rooted at home | Nonzero | Report the existing repository on stderr and preserve its configuration and contents. |
> | An unrecognized entry occupies the home-local `.git` destination | Nonzero | Report the metadata conflict on stderr and preserve the entry and its contents. |
> | Home resolution or validation fails | Nonzero | Report the failed operation, path when known, and available cause on stderr. |
> | System Git is missing | Nonzero | Report the prerequisite on stderr and suggest installing Git. |
> | Git launch or inspection fails for another reason, or staging, preparation, validation, or publication fails | Nonzero | Report the failed operation, path when known, and available cause on stderr. Identify a permission failure when applicable. If `.git` appeared during preparation, classify it as an existing repository or metadata conflict when possible. |
> On failure, clean up only staging owned by the failed attempt. If cleanup also fails, report the original failure, the cleanup cause, and the remaining path on stderr. If overlapping attempts create a valid Home repository, exactly one reports success and the others report failure with diagnostics. If creation fails, every attempt reports failure with a diagnostic.
>
> — `contracts/cli.md §Invocation and Exit status and output, init, abridged` · [Full text](../contracts/cli.md)

## Acceptance criteria

### AC-01 (US-01) — happy path

> **Given** the Owner has a writable home directory with neither a Home repository nor conflicting repository metadata, with or without backup configuration\
> **When** the Owner makes one Initialization attempt\
> **Then** the CLI creates a Home repository, confirms its location, and exits successfully.
>
> — `spec.md §5, AC-01, verbatim` · [Full text](../spec.md)

### AC-03 (US-03) — error

> **Given** the home directory cannot be determined, or Initialization fails while preparing it\
> **When** the Owner requests Initialization\
> **Then** the CLI identifies the failed operation, includes the affected location when known and the available cause, and exits with failure.
>
> — `spec.md §5, AC-03, verbatim` · [Full text](../spec.md)

### AC-03b (US-03) — error

> **Given** an Initialization attempt created repository metadata before failing\
> **When** the CLI handles that failure\
> **Then** it removes only the metadata created by the failed attempt and preserves existing files and any repository created by another attempt. If cleanup fails, the CLI reports the location of the remaining metadata along with the original failure.
>
> — `spec.md §5, AC-03b, verbatim` · [Full text](../spec.md)

### AC-04 (US-03) — authorization

> **Given** the Owner’s current account cannot create repository metadata in the home directory\
> **When** the Owner requests Initialization\
> **Then** the CLI reports the permission failure and exits with failure while running under the current account.
>
> — `spec.md §5, AC-04, verbatim` · [Full text](../spec.md)

## Checklist

- [x] Add the zero-argument init subcommand using the existing Clap entry point.
- [x] Map the library result to stdout, stderr, and exit status, including secondary cleanup diagnostics and post-publication warnings.

Files · `src/main.rs`, `tests/cli.rs`.

## Edge cases

| Case | Behaviour |
|---|---|
| Git missing | Suggest installing Git on stderr and exit nonzero. |
| Cleanup warning after publication | Confirm the location on stdout, warn on stderr, and exit 0. |

Derived from the marked acceptance criteria and runtime excerpts above.

## Definition of Done

- [x] CLI smoke tests verify init argument parsing, success location on stdout, and operation diagnostics on stderr with a failing exit status.
- [x] The inlined hard rules hold.
- [x] `cargo fmt --check`, `cargo build`, `cargo test`, and `cargo clippy --all-targets -- -D warnings` pass.
