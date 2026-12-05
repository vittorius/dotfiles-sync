---
id: "T4"
title: "Classify repositories at the home root"
layer: "app"
deps: ["T2"]
blocks: ["T6"]
acs: ["AC-02", "AC-02c", "AC-03", "AC-05b"]
files_hint: ["src/lib.rs", "src/initialization/probe.rs"]
owner: "Tech Lead"
estimate: "5h"
context_budget: "M"
status: "done"
step: "COMMIT"
---

# T4 — Classify repositories at the home root

## Place in the sequence

- **Blocked by** T2 — Isolate system Git invocation.
- **Blocks** T6 — Compose the initialization workflow.
- **Wave 2** Starts when the listed dependencies pass their gates.
- **Lane** Shared files serialize work with T1 through `src/lib.rs`, T2 through `src/lib.rs`, T5 through `src/lib.rs`, T6 through `src/lib.rs`.

## Why (user story)

> **As an** Owner\
> **I want** the CLI to report an existing Home repository as a failure\
> **So that** my existing repository retains its configuration and contents.
>
> — `spec.md §4, US-02, verbatim` · [Full text](../spec.md)

> **As an** Owner\
> **I want** the command to target my home directory when I invoke it elsewhere\
> **So that** I can prepare for backup without changing directories.
>
> — `spec.md §4, US-04, verbatim` · [Full text](../spec.md)

This task contributes by delivering the following change. Inspect home-local .git occupancy without following symlinks.

## Inlined context

> 2. **Explicit local targeting.** Resolve the absolute, existing home directory from `HOME` or, only when unset, the current OS account. Use OS-native paths and bind probes to the exact root. Inspect a home-local `.git` entry without following symlinks for occupancy. Probe an existing entry for a valid home-rooted worktree, including linked worktrees. Also probe for a bare repository rooted directly at home. Compare resolved filesystem identities where path aliases differ. A discovered ancestor never satisfies the root check. An occupied `.git` entry that cannot be recognized as a Home repository is a conflict.
>
> — `sad.md §4, exact-root probes, verbatim` · [Full text](../sad.md)

> | Git probe errors could be confused with absence. | High | Require a confirmed root hit for an existing repository and preserve operational errors. Treat any unrecognized occupied `.git` as a conflict. | Tech Lead |
>
> — `sad.md §11, probe classification, verbatim` · [Full text](../sad.md)

> Use system Git for repository inspection and metadata creation. Run it directly and isolate inherited Git environment, configuration and templates. If Git is missing, report the launch failure and suggest installing Git.
>
> — `adr/0001-use-system-git.md §Decision outcome, ADR 0001, verbatim` · [Full text](../adr/0001-use-system-git.md)

> | `src/initialization.rs` | Implement the local workflow and preserve failure causes. |
>
> — `sad.md §5, library boundary, verbatim` · [Full text](../sad.md)

If an excerpt is insufficient or contradicts the code, check the linked source in full before proceeding.

## Data delta

No DB changes.

## API contract

Internal — no API surface.

## Acceptance criteria

### AC-02 (US-02) — domain invariant

> **Given** a Home repository already exists, including an empty repository, a linked worktree rooted at home, or a bare repository rooted at home\
> **When** the Owner requests Initialization\
> **Then** the CLI reports that the repository already exists, exits with failure, and preserves its configuration and contents.
>
> — `spec.md §5, AC-02, verbatim` · [Full text](../spec.md)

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

### AC-05b (US-04) — cross-context

> **Given** an ancestor of the home directory contains a Git repository and the home directory itself meets the conditions for Initialization\
> **When** the Owner requests Initialization\
> **Then** the CLI creates a Home repository and leaves the ancestor repository’s metadata untouched.
>
> — `spec.md §5, AC-05b, verbatim` · [Full text](../spec.md)

## Checklist

- [x] Inspect home-local .git occupancy without following symlinks.
- [x] Use the isolated adapter and compare resolved filesystem identities for regular, linked, and bare roots.
- [x] Keep occupancy separate from repository recognition and preserve operational probe errors.
- [x] Use the Git adapter in the probe tests. Register the probe through a test-only declaration in `src/lib.rs` until T6.

Files · `src/lib.rs`, `src/initialization/probe.rs`.

## Edge cases

| Case | Behaviour |
|---|---|
| Repository above home | Treat home as eligible if its own metadata is clear. |
| Unrecognized occupied .git | Report conflict and preserve the entry. |
| Operational Git or filesystem failure | Retain the cause instead of treating home as eligible. |

Derived from the marked acceptance criteria and runtime excerpts above.

## Definition of Done

- [x] Probe tests distinguish regular, empty, linked, and bare home repositories from ancestors, occupied invalid entries, and operational errors.
- [x] The inlined hard rules hold.
- [x] `cargo fmt --check`, `cargo build`, `cargo test`, and `cargo clippy --all-targets -- -D warnings` pass.
