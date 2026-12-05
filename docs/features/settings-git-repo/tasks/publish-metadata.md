---
id: "T3"
title: "Implement exclusive metadata publication"
layer: "app"
deps: []
blocks: ["T6"]
acs: ["AC-02b", "AC-02c", "AC-03"]
files_hint: ["src/initialization/publish.rs", "Cargo.toml", "Cargo.lock", "tests/initialization_publish.rs"]
owner: "Tech Lead"
estimate: "3h"
context_budget: "M"
status: "done"
step: "COMMIT"
---

# T3 — Implement exclusive metadata publication

## Place in the sequence

- **Blocked by** None.
- **Blocks** T6 — Compose the initialization workflow.
- **Wave 1** Can start from the current scaffold.
- **Lane** Shared files serialize work with T5 through `Cargo.toml`, `Cargo.lock`.

## Why (user story)

> **As an** Owner\
> **I want** the CLI to report an existing Home repository as a failure\
> **So that** my existing repository retains its configuration and contents.
>
> — `spec.md §4, US-02, verbatim` · [Full text](../spec.md)

This task contributes by delivering the following change. Implement the macOS exclusive rename and preserve OS error details.

## Inlined context

> Initialize and validate a plain repository in a private directory inside the resolved home. Publish its `.git` with macOS `renamex_np` and `RENAME_EXCL` or an equivalent exclusive operation on other supported platforms. Publication determines success. A failed attempt cleans only staging it owns and reports any cleanup failure.
>
> — `adr/0002-publish-git-metadata-atomically.md §Decision outcome, ADR 0002, verbatim` · [Full text](../adr/0002-publish-git-metadata-atomically.md)

> | Unsupported filesystem or OS cannot guarantee exclusive publication. | Medium | Fail with an operation and path diagnostic. Verify the exclusive rename behavior on the macOS release target. | Tech Lead |
>
> — `sad.md §11, exclusive publication, verbatim` · [Full text](../sad.md)

> | Data integrity | Zero modifications to pre-existing home files or repository contents in covered scenarios | Compare fixtures before and after each invocation |
>
> — `spec.md §6, preservation requirement, verbatim` · [Full text](../spec.md)

If an excerpt is insufficient or contradicts the code, check the linked source in full before proceeding.

## Data delta

No DB changes.

## API contract

Internal — no API surface.

## Acceptance criteria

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

## Checklist

- [x] Implement the macOS exclusive rename and preserve OS error details.
- [x] Exercise simultaneous publication and occupied destinations with temporary paths.
- [x] Exercise the private publication helper through a path module in `tests/initialization_publish.rs` until T6 wires it into the library.

Files · `src/initialization/publish.rs`, `Cargo.toml`, `Cargo.lock`, `tests/initialization_publish.rs`.

## Edge cases

| Case | Behaviour |
|---|---|
| Empty directory or dangling symlink at destination | Preserve the existing entry. |
| Exclusive rename unsupported | Return the operation, path, and available cause. |

Derived from the marked acceptance criteria and runtime excerpts above.

## Definition of Done

- [x] Filesystem tests verify one winner for overlapping exclusive renames and preservation of occupied directories and dangling symlinks.
- [x] The inlined hard rules hold.
- [x] `cargo fmt --check`, `cargo build`, `cargo test`, and `cargo clippy --all-targets -- -D warnings` pass.
