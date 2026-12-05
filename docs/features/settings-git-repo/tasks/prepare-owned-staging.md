---
id: "T5"
title: "Prepare and clean up owned staging"
layer: "app"
deps: ["T2"]
blocks: ["T6"]
acs: ["AC-03", "AC-03b", "AC-04", "AC-06"]
files_hint: ["src/lib.rs", "src/initialization/staging.rs", "Cargo.toml", "Cargo.lock"]
owner: "Tech Lead"
estimate: "5h"
context_budget: "M"
status: "done"
step: "COMMIT"
---

# T5 — Prepare and clean up owned staging

## Place in the sequence

- **Blocked by** T2 — Isolate system Git invocation.
- **Blocks** T6 — Compose the initialization workflow.
- **Wave 2** Starts when the listed dependencies pass their gates.
- **Lane** Shared files serialize work with T1 through `src/lib.rs`, T2 through `src/lib.rs`, T3 through `Cargo.toml`, `Cargo.lock`, T4 through `src/lib.rs`, T6 through `src/lib.rs`.

## Why (user story)

> **As an** Owner\
> **I want** to see why Initialization failed\
> **So that** I can address the cause before retrying.
>
> — `spec.md §4, US-03, verbatim` · [Full text](../spec.md)

> **As an** Owner\
> **I want** Initialization to leave my existing home files intact\
> **So that** I control which files are eventually backed up.
>
> — `spec.md §4, US-05, verbatim` · [Full text](../spec.md)

This task contributes by delivering the following change. Create a uniquely named private staging directory inside home and initialize and validate Git metadata with an empty template.

## Inlined context

> Initialize and validate a plain repository in a private directory inside the resolved home. Publish its `.git` with macOS `renamex_np` and `RENAME_EXCL` or an equivalent exclusive operation on other supported platforms. Publication determines success. A failed attempt cleans only staging it owns and reports any cleanup failure.
>
> — `adr/0002-publish-git-metadata-atomically.md §Decision outcome, ADR 0002, verbatim` · [Full text](../adr/0002-publish-git-metadata-atomically.md)

> Use system Git for repository inspection and metadata creation. Run it directly and isolate inherited Git environment, configuration and templates. If Git is missing, report the launch failure and suggest installing Git.
>
> — `adr/0001-use-system-git.md §Decision outcome, ADR 0001, verbatim` · [Full text](../adr/0001-use-system-git.md)

> | Process termination can leave private staging files behind. | Medium | Keep staging private and uniquely named. Later attempts never delete a staging directory they did not create. | Tech Lead |
>
> — `sad.md §11, staging ownership, verbatim` · [Full text](../sad.md)

> CLI-->>Owner: Report the cause and any cleanup failure
>
> — `sad.md §6, staging failure, verbatim` · [Full text](../sad.md)

> | `src/initialization.rs` | Implement the local workflow and preserve failure causes. |
>
> — `sad.md §5, library boundary, verbatim` · [Full text](../sad.md)

> - **AuthZ/AuthN impact** — Initialization runs within the current account’s filesystem permissions and uses no remote credentials.
>
> — `spec.md §6.1, account permissions, verbatim` · [Full text](../spec.md)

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

### AC-06 (US-05) — domain invariant

> **Given** the home directory contains files\
> **When** Initialization succeeds or fails\
> **Then** the files retain their contents, and the operation creates no commits, records no files for a commit, and uploads no data.
>
> — `spec.md §5, AC-06, verbatim` · [Full text](../spec.md)

## Checklist

- [x] Create a uniquely named private staging directory inside home and initialize and validate Git metadata with an empty template.
- [x] Make cleanup explicit and scope it to the directory owned by the attempt.
- [x] Test staging and cleanup faults with controlled fixtures.
- [x] Use the adapter in module-local staging tests and register the staging module for tests in `src/lib.rs` until T6.

Files · `src/lib.rs`, `src/initialization/staging.rs`, `Cargo.toml`, `Cargo.lock`.

## Edge cases

| Case | Behaviour |
|---|---|
| Staging creation denied | Return the permission cause under the current account. |
| Preparation fails after writes | Remove only owned staging. |
| Cleanup also fails | Retain both failures and remaining path. |

Derived from the marked acceptance criteria and runtime excerpts above.

## Definition of Done

- [x] Staging tests verify empty non-bare metadata, owned cleanup, permission failures, and a cleanup failure that retains the original cause and remaining path.
- [x] The inlined hard rules hold.
- [x] `cargo fmt --check`, `cargo build`, `cargo test`, and `cargo clippy --all-targets -- -D warnings` pass.
