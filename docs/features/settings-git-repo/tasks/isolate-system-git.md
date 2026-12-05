---
id: "T2"
title: "Isolate system Git invocation"
layer: "app"
deps: []
blocks: ["T4", "T5"]
acs: ["AC-03", "AC-05"]
files_hint: ["src/lib.rs", "src/initialization/git.rs"]
owner: "Tech Lead"
estimate: "3h"
context_budget: "S"
status: "done"
step: "COMMIT"
---

# T2 — Isolate system Git invocation

## Place in the sequence

- **Blocked by** None.
- **Blocks** T4 — Classify repositories at the home root, T5 — Prepare and clean up owned staging.
- **Wave 1** Can start from the current scaffold.
- **Lane** Shared files serialize work with T1 through `src/lib.rs`, T4 through `src/lib.rs`, T5 through `src/lib.rs`, T6 through `src/lib.rs`.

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

This task contributes by delivering the following change. Build the child invocation and classify launch failures separately from Git exit failures.

## Inlined context

> 3. **Use system Git.** Resolve Git through the process executable search path and use an explicit working directory and arguments. Build a controlled child environment that excludes inherited Git state and configuration, disable user and system configuration, and use an empty initialization template. If Git cannot be found, report that Git is required and suggest installing it. Preserve other launch failures as their own diagnostics.
>
> — `sad.md §4, system Git isolation, abridged` · [Full text](../sad.md)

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

- [x] Build the child invocation and classify launch failures separately from Git exit failures.
- [x] Test hostile Git variables and configuration with temporary fixtures and a controlled executable search path.
- [x] Keep the adapter tests module-local. T2 also registers the test-only module in `src/lib.rs`; T6 switches it to production wiring.

Files · `src/lib.rs`, `src/initialization/git.rs`.

## Edge cases

| Case | Behaviour |
|---|---|
| Git missing | Report the prerequisite and suggest installing Git. |
| Git found but launch fails | Retain the available launch cause. |
| Inherited config or target overrides | Exclude them from the child process. |

Derived from the marked acceptance criteria and runtime excerpts above.

## Definition of Done

- [x] Git adapter tests verify the explicit working directory, isolated Git state, missing-Git guidance, and distinct launch or command failures.
- [x] The inlined hard rules hold.
- [x] `cargo fmt --check`, `cargo build`, `cargo test`, and `cargo clippy --all-targets -- -D warnings` pass.
