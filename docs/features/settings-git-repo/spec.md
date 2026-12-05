---
status: Draft
owner: "User"
reviewers: ["Tech Lead", "Security Lead"]
updated_at: "2026-12-05"
feature_size: "S"
---

# Spec — settings-git-repo

[Glossary](CONTEXT.md) · [Idea brief](../../idea-brief.md#roadmap-decisions) · [Roadmap](../../roadmap.md#steps) · [Architecture map](../../architecture-map.md) · [Settings ADR for subsequent backup setup](../../adr/0005-use-toml-config.md) · [Current CLI](../../../src/main.rs)

## 1. Context

The Owner needs a Home repository before managing paths for backup. The current CLI scaffold supplies the terminal entry point. Roadmap step 2 establishes the repository that later backup setup will use.

The Owner starts Initialization explicitly from the CLI. The command targets their home directory regardless of where they invoke it, reports success when the Home repository exists as a result of the operation, and reports why Initialization failed otherwise. The idea brief identifies an existing Home repository as a failure.

The command uses the home directory named by `HOME` when that variable is set and falls back to the current OS account’s home when it is unset. The selected path must be absolute and refer to an existing directory. An explicitly supplied empty, relative, or unusable value fails with a diagnostic.

This feature uses size S and the quick route. It introduces one CLI operation and its application logic, with no selection-state migration.

## 2. Goals

- Let the Owner create a Home repository with one CLI invocation.
- Give the Owner a clear result and a diagnostic for each failed attempt.
- Preserve existing files and repositories during setup.

## 3. Non-goals

- Remote setup and repository settings belong to the subsequent backup setup work.
- Path selections, backup, and restoration belong to their respective workflows.
- Adopting or reconfiguring an existing Home repository requires a separate decision.

## 4. User stories

### US-01 — Initialize my home repository

**As an** Owner  
**I want** to create a Home repository from the CLI  
**So that** I can prepare my machine for backup setup.

### US-02 — Protect my existing repository

**As an** Owner  
**I want** the CLI to report an existing Home repository as a failure  
**So that** my existing repository retains its configuration and contents.

### US-03 — Diagnose a failed initialization

**As an** Owner  
**I want** to see why Initialization failed  
**So that** I can address the cause before retrying.

### US-04 — Initialize from any directory

**As an** Owner  
**I want** the command to target my home directory when I invoke it elsewhere  
**So that** I can prepare for backup without changing directories.

### US-05 — Preserve my home files

**As an** Owner  
**I want** Initialization to leave my existing home files intact  
**So that** I control which files are eventually backed up.

## 5. Acceptance criteria

### AC-01 (US-01) — happy path

**Given** the Owner has a writable home directory with neither a Home repository nor conflicting repository metadata, with or without backup configuration  
**When** the Owner makes one Initialization attempt  
**Then** the CLI creates a Home repository, confirms its location, and exits successfully.

### AC-02 (US-02) — domain invariant

**Given** a Home repository already exists, including an empty repository, a linked worktree rooted at home, or a bare repository rooted at home  
**When** the Owner requests Initialization  
**Then** the CLI reports that the repository already exists, exits with failure, and preserves its configuration and contents.

### AC-02b (US-02) — domain invariant

**Given** two Initialization attempts overlap for the same home directory  
**When** they finish  
**Then** if a valid Home repository is created, exactly one attempt reports success and every other attempt exits with failure and a diagnostic. If creation fails, every attempt exits with failure and a diagnostic.

### AC-02c (US-02) — domain invariant

**Given** an existing entry occupies the location reserved for repository metadata in the home directory and cannot be recognized as a Home repository  
**When** the Owner requests Initialization  
**Then** the CLI reports the metadata conflict, exits with failure, and leaves the entry and its contents intact.

### AC-03 (US-03) — error

**Given** the home directory cannot be determined, or Initialization fails while preparing it  
**When** the Owner requests Initialization  
**Then** the CLI identifies the failed operation, includes the affected location when known and the available cause, and exits with failure.

### AC-03b (US-03) — error

**Given** an Initialization attempt created repository metadata before failing  
**When** the CLI handles that failure  
**Then** it removes only the metadata created by the failed attempt and preserves existing files and any repository created by another attempt. If cleanup fails, the CLI reports the location of the remaining metadata along with the original failure.

### AC-04 (US-03) — authorization

**Given** the Owner’s current account cannot create repository metadata in the home directory  
**When** the Owner requests Initialization  
**Then** the CLI reports the permission failure and exits with failure while running under the current account.

### AC-05 (US-04) — cross-context

**Given** the Owner invokes the CLI from a different directory, including from inside another repository  
**When** the Owner requests Initialization  
**Then** the CLI targets only the resolved home directory and leaves that other repository untouched. If Git environment settings name another worktree or metadata location, the CLI still targets only the resolved home directory.

### AC-05b (US-04) — cross-context

**Given** an ancestor of the home directory contains a Git repository and the home directory itself meets the conditions for Initialization  
**When** the Owner requests Initialization  
**Then** the CLI creates a Home repository and leaves the ancestor repository’s metadata untouched.

### AC-06 (US-05) — domain invariant

**Given** the home directory contains files  
**When** Initialization succeeds or fails  
**Then** the files retain their contents, and the operation creates no commits, records no files for a commit, and uploads no data.

## 6. Non-functional requirements

| Aspect | Target | Measurement |
|---|---|---|
| Platform | 100% of Initialization scenarios pass on macOS | Release-gate CLI integration tests using temporary home directories |
| Network independence | Zero differences in outcome with network access disabled | Run the same CLI scenarios with and without network access |
| Data integrity | Zero modifications to pre-existing home files or repository contents in covered scenarios | Compare fixtures before and after each invocation |

## 6.1 Security / privacy

- **Data classification** — Internal. Diagnostics may contain the local home directory path.
- **Personal data touched** — The local path may contain the Owner’s account name.
- **AuthZ/AuthN impact** — Initialization runs within the current account’s filesystem permissions and uses no remote credentials.
- **Abuse cases** — An unrelated working directory cannot redirect Initialization. Existing repository metadata is preserved. A filesystem permission failure ends the operation.
- **Security review** — No new authentication boundary or remote access is introduced. Validate filesystem targeting and preservation in design and tests.

## 7. Metrics / KPIs

| Metric | Baseline | Target |
|---|---|---|
| Successful Initialization in a writable temporary home | No Initialization command | All success fixtures pass by first release |
| Existing repository and failure diagnostics | No Initialization command | All failure fixtures return a failure result with a reason by first release |
| Preservation of existing home files and repositories | No Initialization command | Zero changes to protected fixtures in release-gate tests |

## 8. Open questions

<!-- N/A: Command naming and implementation choices belong to design. -->
