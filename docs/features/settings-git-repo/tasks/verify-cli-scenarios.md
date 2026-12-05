---
id: "T8"
title: "Verify macOS CLI acceptance scenarios"
layer: "tests"
deps: ["T7"]
blocks: []
acs: ["AC-01", "AC-02", "AC-02b", "AC-02c", "AC-03", "AC-03b", "AC-04", "AC-05", "AC-05b", "AC-06"]
files_hint: ["tests/cli.rs"]
owner: "Tech Lead"
estimate: "6h"
context_budget: "M"
status: "done"
step: "COMMIT"
---

# T8 — Verify macOS CLI acceptance scenarios

## Place in the sequence

- **Blocked by** T7 — Expose the init subcommand.
- **Blocks** None.
- **Wave 5** Starts when the listed dependencies pass their gates.
- **Lane** Shared files serialize work with T7 through `tests/cli.rs`.

## Why (user story)

> **As an** Owner\
> **I want** to create a Home repository from the CLI\
> **So that** I can prepare my machine for backup setup.
>
> — `spec.md §4, US-01, verbatim` · [Full text](../spec.md)

> **As an** Owner\
> **I want** the CLI to report an existing Home repository as a failure\
> **So that** my existing repository retains its configuration and contents.
>
> — `spec.md §4, US-02, verbatim` · [Full text](../spec.md)

> **As an** Owner\
> **I want** Initialization to leave my existing home files intact\
> **So that** I control which files are eventually backed up.
>
> — `spec.md §4, US-05, verbatim` · [Full text](../spec.md)

This task contributes by delivering the following change. Complete the real-binary fixture matrix with temporary homes, process-local environment, and snapshots of protected files and repositories.

## Inlined context

> | Run the CLI scenarios on macOS | 100% of Initialization scenarios pass on macOS | Release-gate CLI tests cover home resolution, malformed entries, permissions, missing Git, and valid regular, linked and bare repositories. |
>
> — `sad.md §10, macOS release gate, verbatim` · [Full text](../sad.md)

> | Run the scenarios with networking disabled | Zero differences in outcome with network access disabled | Repeat the same fixtures with and without network access. |
>
> — `sad.md §10, network independence, verbatim` · [Full text](../sad.md)

> | Initialize against protected fixtures and overlapping attempts | Zero modifications to pre-existing home files or repository contents in covered scenarios | Compare fixtures before and after each invocation. Verify exactly one success when publication succeeds and that a failing attempt cleans only its own staging metadata. |
>
> — `sad.md §10, preservation and concurrency, verbatim` · [Full text](../sad.md)

> Use system Git for repository inspection and metadata creation. Run it directly and isolate inherited Git environment, configuration and templates. If Git is missing, report the launch failure and suggest installing Git.
>
> — `adr/0001-use-system-git.md §Decision outcome, ADR 0001, verbatim` · [Full text](../adr/0001-use-system-git.md)

> Initialize and validate a plain repository in a private directory inside the resolved home. Publish its `.git` with macOS `renamex_np` and `RENAME_EXCL` or an equivalent exclusive operation on other supported platforms. Publication determines success. A failed attempt cleans only staging it owns and reports any cleanup failure.
>
> — `adr/0002-publish-git-metadata-atomically.md §Decision outcome, ADR 0002, verbatim` · [Full text](../adr/0002-publish-git-metadata-atomically.md)

> | Data integrity | Zero modifications to pre-existing home files or repository contents in covered scenarios | Compare fixtures before and after each invocation |
>
> — `spec.md §6, preservation requirement, verbatim` · [Full text](../spec.md)

> - **AuthZ/AuthN impact** — Initialization runs within the current account’s filesystem permissions and uses no remote credentials.
>
> — `spec.md §6.1, account permissions, verbatim` · [Full text](../spec.md)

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

### AC-02 (US-02) — domain invariant

> **Given** a Home repository already exists, including an empty repository, a linked worktree rooted at home, or a bare repository rooted at home\
> **When** the Owner requests Initialization\
> **Then** the CLI reports that the repository already exists, exits with failure, and preserves its configuration and contents.
>
> — `spec.md §5, AC-02, verbatim` · [Full text](../spec.md)

### AC-02b (US-02) — domain invariant

> **Given** two Initialization attempts overlap for the same home directory\
> **When** they finish\
> **Then** if a valid Home repository is created, exactly one attempt reports success and every other attempt exits with failure and a diagnostic. If creation fails, every attempt exits with failure and a diagnostic.
>
> — `spec.md §5, AC-02b, verbatim` · [Full text](../spec.md)

### AC-02c (US-02) — domain invariant

> **Given** an existing entry occupies the location reserved for repository metadata in the home directory and cannot be recognized as a Home repository\
> **When** the Owner requests Initialization\
> **Then** the CLI reports the metadata conflict, exits with failure, and leaves the entry and its contents intact.
>
> — `spec.md §5, AC-02c, verbatim` · [Full text](../spec.md)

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

### AC-05 (US-04) — cross-context

> **Given** the Owner invokes the CLI from a different directory, including from inside another repository\
> **When** the Owner requests Initialization\
> **Then** the CLI targets only the resolved home directory and leaves that other repository untouched. If Git environment settings name another worktree or metadata location, the CLI still targets only the resolved home directory.
>
> — `spec.md §5, AC-05, verbatim` · [Full text](../spec.md)

### AC-05b (US-04) — cross-context

> **Given** an ancestor of the home directory contains a Git repository and the home directory itself meets the conditions for Initialization\
> **When** the Owner requests Initialization\
> **Then** the CLI creates a Home repository and leaves the ancestor repository’s metadata untouched.
>
> — `spec.md §5, AC-05b, verbatim` · [Full text](../spec.md)

### AC-06 (US-05) — domain invariant

> **Given** the home directory contains files\
> **When** Initialization succeeds or fails\
> **Then** the files retain their contents, and the operation creates no commits, records no files for a commit, and uploads no data.
>
> — `spec.md §5, AC-06, verbatim` · [Full text](../spec.md)

## Checklist

- [x] Complete the real-binary fixture matrix with temporary homes, process-local environment, and snapshots of protected files and repositories.
- [x] Use controlled process synchronization to test overlapping attempts that publish once or all fail, without relying on sleeps.
- [x] Exercise degraded Git and filesystem conditions, and repeat release fixtures with network access disabled.

Files · `tests/cli.rs`.

## Edge cases

| Case | Behaviour |
|---|---|
| Command invoked inside an unrelated repository with Git overrides | Create metadata only at home and preserve the unrelated repository. |
| Both attempts fail before publication | Both exit nonzero, leave home files intact, and clean only their own staging. |
| Permission denial or cleanup failure | Check the operation, cause, path when known, and the remaining staging path when applicable. |

Derived from the marked acceptance criteria and runtime excerpts above.

## Definition of Done

- [x] macOS CLI integration tests pass with isolated homes and verify diagnostics, repository and file preservation, overlapping attempts, and equivalent outcomes without network access.
- [x] The inlined hard rules hold.
- [x] `cargo fmt --check`, `cargo build`, `cargo test`, and `cargo clippy --all-targets -- -D warnings` pass.
