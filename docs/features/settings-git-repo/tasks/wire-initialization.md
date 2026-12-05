---
id: "T6"
title: "Compose the initialization workflow"
layer: "app"
deps: ["T1", "T3", "T4", "T5"]
blocks: ["T7"]
acs: ["AC-01", "AC-02b", "AC-02c", "AC-03", "AC-03b", "AC-04", "AC-05", "AC-05b", "AC-06"]
files_hint: ["src/lib.rs", "src/initialization.rs"]
owner: "Tech Lead"
estimate: "6h"
context_budget: "M"
status: "done"
step: "COMMIT"
---

# T6 — Compose the initialization workflow

## Place in the sequence

- **Blocked by** T1 — Resolve and validate the account home, T3 — Implement exclusive metadata publication, T4 — Classify repositories at the home root, T5 — Prepare and clean up owned staging.
- **Blocks** T7 — Expose the init subcommand.
- **Wave 3** Starts when the listed dependencies pass their gates.
- **Lane** Shared files serialize work with T1 through `src/lib.rs`, T2 through `src/lib.rs`, T4 through `src/lib.rs`, T5 through `src/lib.rs`.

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
> **I want** to see why Initialization failed\
> **So that** I can address the cause before retrying.
>
> — `spec.md §4, US-03, verbatim` · [Full text](../spec.md)

> **As an** Owner\
> **I want** the command to target my home directory when I invoke it elsewhere\
> **So that** I can prepare for backup without changing directories.
>
> — `spec.md §4, US-04, verbatim` · [Full text](../spec.md)

> **As an** Owner\
> **I want** Initialization to leave my existing home files intact\
> **So that** I control which files are eventually backed up.
>
> — `spec.md §4, US-05, verbatim` · [Full text](../spec.md)

This task contributes by delivering the following change. Wire the private modules behind the library entry point and expose a typed outcome that can carry a post-publication warning.

## Inlined context

> Initialize and validate a plain repository in a private directory inside the resolved home. Publish its `.git` with macOS `renamex_np` and `RENAME_EXCL` or an equivalent exclusive operation on other supported platforms. Publication determines success. A failed attempt cleans only staging it owns and reports any cleanup failure.
>
> — `adr/0002-publish-git-metadata-atomically.md §Decision outcome, ADR 0002, verbatim` · [Full text](../adr/0002-publish-git-metadata-atomically.md)

> Home resolution, missing Git, probe, and permission errors terminate the attempt with a diagnostic. If the destination appeared during preparation, reclassify it as an existing Home repository or a metadata conflict. After publication an empty staging directory cleanup failure produces a warning with its path while Initialization still reports success.
>
> — `sad.md §6, late destination and cleanup warning, verbatim` · [Full text](../sad.md)

> 4. **Publish complete metadata atomically.** Prepare and validate an empty non-bare repository in a private staging directory in home. Publish only its `.git` using a same-filesystem exclusive rename. Treat publication as the success point. Before publication, clean up only owned staging paths and retain the original error if cleanup also fails.
>
> — `sad.md §4, staging and publication, abridged` · [Full text](../sad.md)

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

Internal — no API surface.

## Acceptance criteria

### AC-01 (US-01) — happy path

> **Given** the Owner has a writable home directory with neither a Home repository nor conflicting repository metadata, with or without backup configuration\
> **When** the Owner makes one Initialization attempt\
> **Then** the CLI creates a Home repository, confirms its location, and exits successfully.
>
> — `spec.md §5, AC-01, verbatim` · [Full text](../spec.md)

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

- [x] Wire the private modules behind the library entry point and expose a typed outcome that can carry a post-publication warning.
- [x] Probe before staging, publish only staged .git, and reclassify a destination that appeared before publication.
- [x] On pre-publication failure, clean only owned staging and preserve the original diagnostic.

Files · `src/lib.rs`, `src/initialization.rs`.

## Edge cases

| Case | Behaviour |
|---|---|
| Another attempt publishes first | Fail with a diagnostic and clean only the losing attempt’s staging. |
| Empty staging cleanup fails after publication | Return success and a warning with the remaining path. |

Derived from the marked acceptance criteria and runtime excerpts above.

## Definition of Done

- [x] Workflow tests verify success at publication, late-destination reclassification, owned cleanup on failure, and success with a warning after publication.
- [x] The inlined hard rules hold.
- [x] `cargo fmt --check`, `cargo build`, `cargo test`, and `cargo clippy --all-targets -- -D warnings` pass.
