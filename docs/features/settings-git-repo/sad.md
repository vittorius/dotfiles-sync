---
status: Draft
owner: "Tech Lead"
reviewers: ["Tech Lead", "Security Lead"]
updated_at: "2026-12-05"
feature_size: "S"
target_surfaces: [cli]
---

# Software Architecture Document for settings-git-repo

[Feature spec](spec.md) · [Glossary](CONTEXT.md) · [Architecture map](../../architecture-map.md)

## 1. Introduction and goals

The Owner invokes Initialization from the terminal to create a Home repository before backup setup. The CLI confirms the repository location on success and reports the operation, known location, and available cause on failure.

1. Run the Initialization scenarios on macOS.
2. Complete Initialization without network access.
3. Preserve pre-existing home files and repositories through success, failure, and overlapping attempts.

| Role | Interest |
|---|---|
| Owner | Create a Home repository and get a diagnostic when Initialization fails. |

- **Decision override (spec AC-01 and AC-03).** Success requires an available system Git executable. The Owner approved this prerequisite and the missing-Git diagnostic with installation guidance. [ADR 0001](adr/0001-use-system-git.md)

## 2. Constraints

- The existing scaffold uses one Rust 2024 Cargo package and Clap 4.5.55 as the declared compatibility floor. macOS is the primary platform. [Cargo manifest](../../../Cargo.toml) · [Project instructions](../../../AGENTS.md)
- CLI parsing and terminal output live in `src/main.rs`. Application logic lives in the library. Integration tests use temporary directories and launch the real executable. [CLI](../../../src/main.rs) · [CLI tests](../../../tests/cli.rs)
- The repository lives at the resolved home directory. Initialization is local to the current account and covers repository creation. Remote setup and repository settings are scoped to subsequent backup setup. [Spec §§1–3 and §6.1](spec.md)
- The feature is size S on the quick route. The existing SQLite selection store and its migration runner are outside the Initialization workflow. [Spec §1](spec.md) · [Database module](../../../src/database.rs)

## 3. Context and scope

The Owner runs dotfiles-sync under the current OS account. The CLI uses system Git to inspect and prepare metadata and the local filesystem to publish it. All interactions are local.

<!-- brownfield: The current CLI is a Clap shell with an independent SQLite migration runner and a binary smoke test. -->

| Actor or system | Interaction |
|---|---|
| Owner | Requests Initialization and reads its result. |
| System Git | Inspects Git metadata and prepares an empty repository. |
| Local filesystem | Provides the home directory and enforces permissions and exclusive publication. |

```mermaid
C4Context
    title Home repository Initialization
    Person(owner, "Owner", "Runs Initialization")
    System(app, "dotfiles-sync", "Creates a Home repository")
    System_Ext(git, "System Git", "Inspects and prepares repository metadata")
    System_Ext(fs, "Local filesystem", "Stores home files and Git metadata")
    Rel(owner, app, "Runs Initialization")
    Rel(app, git, "Invokes local Git commands")
    Rel(app, fs, "Inspects home and publishes metadata")
```

## 4. Solution strategy

1. **CLI surface.** Expose `dotfiles-sync init` through Clap. The binary maps the library result to a location on stdout or a diagnostic on stderr and a nonzero exit.
2. **Explicit local targeting.** Resolve the absolute, existing home directory from `HOME` or, only when unset, the current OS account. Use OS-native paths and bind probes to the exact root. Inspect a home-local `.git` entry without following symlinks for occupancy. Probe an existing entry for a valid home-rooted worktree, including linked worktrees. Also probe for a bare repository rooted directly at home. Compare resolved filesystem identities where path aliases differ. A discovered ancestor never satisfies the root check. An occupied `.git` entry that cannot be recognized as a Home repository is a conflict.
3. **Use system Git.** Resolve Git through the process executable search path and use an explicit working directory and arguments. Build a controlled child environment that excludes inherited Git state and configuration, disable user and system configuration, and use an empty initialization template. If Git cannot be found, report that Git is required and suggest installing it. Preserve other launch failures as their own diagnostics. [ADR 0001](adr/0001-use-system-git.md)
4. **Publish complete metadata atomically.** Prepare and validate an empty non-bare repository in a private staging directory in home. Publish only its `.git` using a same-filesystem exclusive rename. Treat publication as the success point. Before publication, clean up only owned staging paths and retain the original error if cleanup also fails. [ADR 0002](adr/0002-publish-git-metadata-atomically.md)

**Assumptions ledger.** The command name follows the usual Git verb. Path and exit-code formatting follow the existing CLI boundary. Other host platforms require an equivalent exclusive rename before this command can publish there.

## 5. Building block view

The Rust binary owns argument parsing and terminal I/O. A library module owns home resolution, root checks, system Git invocation, staging, publication, and typed errors. The Git adapter and filesystem operations remain internal to the library.

| Path | Responsibility |
|---|---|
| `src/main.rs` | Add the `init` subcommand and render its result. |
| `src/lib.rs` | Expose the Initialization operation to the binary. |
| `src/initialization.rs` | Implement the local workflow and preserve failure causes. |
| `tests/cli.rs` | Exercise the built executable with temporary homes and per-process environment. |

```mermaid
C4Container
    title Initialization containers
    Person(owner, "Owner")
    System_Boundary(app, "dotfiles-sync") {
        Container(cli, "dotfiles-sync CLI", "Rust and Clap", "Resolves home, runs Git, and publishes metadata")
    }
    System_Ext(git, "System Git", "Local executable")
    System_Ext(fs, "Local filesystem", "Home and metadata staging")
    Rel(owner, cli, "Runs init and reads the result")
    Rel(cli, git, "Probes and initializes repositories")
    Rel(cli, fs, "Checks occupancy and publishes metadata exclusively")
```

## 6. Runtime view

```mermaid
sequenceDiagram
    actor Owner
    participant CLI as dotfiles-sync CLI
    participant Git as System Git
    participant FS as Local filesystem
    Owner->>CLI: Run init
    CLI->>FS: Resolve and validate home
    CLI->>Git: Probe for a Home repository at the resolved root
    alt Valid Home repository or occupied metadata
        CLI-->>Owner: Report existing repository or metadata conflict
    else Home is eligible
        CLI->>FS: Create an owned private staging directory
        CLI->>Git: Initialize and validate an empty repository in staging
        alt Staging fails
            CLI->>FS: Clean up the owned staging directory
            CLI-->>Owner: Report the cause and any cleanup failure
        else Staging succeeds
            CLI->>FS: Publish .git by exclusive rename
            alt Publish succeeds
                CLI->>FS: Remove the empty staging directory
                CLI-->>Owner: Confirm the Home repository location
            else Publish fails
                CLI->>FS: Inspect the destination and clean up owned staging
                CLI-->>Owner: Report the cause and any cleanup failure
            end
        end
    end
```

Home resolution, missing Git, probe, and permission errors terminate the attempt with a diagnostic. If the destination appeared during preparation, reclassify it as an existing Home repository or a metadata conflict. After publication an empty staging directory cleanup failure produces a warning with its path while Initialization still reports success.

### Create and confirm the Home repository

```mermaid
sequenceDiagram
    participant C as Client
    participant S as Service
    participant D as Data store
    participant X as External system
    Note over C,S: Precondition — Writable home, system Git available, and destination clear
    C->>S: Request Initialization with or without backup configuration
    S->>D: Create private staging in home
    Note over S,D: Persists an owned staging directory
    S->>X: Prepare and validate an empty non-bare repository in staging
    Note over S,D: Persists staged repository metadata
    S->>D: Publish only .git by exclusive rename
    Note over S,D: Persists Home repository metadata on publication
    alt Publication succeeds
        S->>D: Remove the empty staging directory
        opt Empty staging cleanup fails
            S-->>C: Warn with the remaining path
        end
        S-->>C: Confirm the Home repository location and exit successfully
    else Publication fails
        S->>D: Inspect the destination and clean up owned staging
        S-->>C: Report the failure and any cleanup failure
    end
    Note over C,S: Postcondition — Successful publication establishes the Home repository
```

### Protect existing metadata and resolve overlapping attempts

```mermaid
sequenceDiagram
    participant C as Client
    participant S as Service
    participant D as Data store
    participant X as External system
    Note over C,S: Precondition — Home is resolved and Git is available
    C->>S: Request Initialization
    S->>D: Inspect home-local .git occupancy without following symlinks
    S->>X: Probe for a home-rooted regular, linked, or bare repository
    alt Valid Home repository, including an empty one
        S-->>C: Report the existing repository and exit with failure
    else Occupied .git entry without a recognized Home repository
        S-->>C: Report the metadata conflict and exit with failure
    else Overlapping attempts both reach preparation
        S->>D: Prepare repository metadata in separate owned staging directories
        Note over S,D: Persists private staged metadata for each attempt
        S->>D: Attempt exclusive publication for each prepared repository
        alt One attempt publishes
            Note over S,D: Persists a single Home repository
            S-->>C: Confirm the repository for the publishing attempt
            S->>X: Probe a newly occupied destination for the other attempts
            S->>D: Clean up only each failing attempt's staging
            S-->>C: Fail the other attempts with existing-repository, conflict, or operation diagnostics
        else No attempt publishes
            S->>D: Clean up only each failing attempt's staging
            S-->>C: Fail every attempt with its diagnostic
        end
    end
    Note over C,S: Postcondition — Existing entries and published repository contents are preserved
```

### Diagnose failures and clean up owned staging

```mermaid
sequenceDiagram
    participant C as Client
    participant S as Service
    participant D as Data store
    participant X as External system
    Note over C,S: Precondition — Initialization runs with the current account's permissions
    C->>S: Request Initialization
    S->>D: Resolve and validate the account's home
    alt Home resolution or validation fails
        S-->>C: Report the failed operation, known location, and available cause
    else Home is usable
        S->>X: Locate and probe using system Git
        alt Git is missing
            S-->>C: Report the Git prerequisite and suggest installing Git
        else Git launch or inspection fails
            S-->>C: Report the failed operation, known location, and available cause
        else Home is eligible
            S->>D: Create private staging under current-account permissions
            alt Staging cannot be created
                S-->>C: Report the path and cause, including permission failure when applicable
            else Staging is created
                Note over S,D: Persists an owned staging directory and any prepared metadata
                S->>X: Prepare and validate repository metadata
                opt Preparation succeeds
                    S->>D: Publish exclusively under current-account permissions
                    Note over S,D: Persists Home repository metadata on publication
                end
                alt Preparation or publication fails
                    S->>D: Remove only the attempt's owned staging
                    alt Cleanup succeeds
                        S-->>C: Report the original operation, known location, and cause
                    else Cleanup fails
                        S-->>C: Report the original failure, cleanup cause, and remaining path
                    end
                end
            end
        end
    end
    Note over C,S: Postcondition — Each reported failure exits unsuccessfully and preserves pre-existing and concurrent metadata
```

### Target home independently of invocation context

```mermaid
sequenceDiagram
    participant C as Client
    participant S as Service
    participant D as Data store
    participant X as External system
    Note over C,S: Precondition — Invocation may start inside an unrelated repository
    C->>S: Request Initialization from any working directory
    alt HOME is set
        S->>D: Validate the supplied absolute existing directory
    else HOME is unset
        S->>D: Resolve and validate the current account's home directory
    end
    alt Home is invalid or unavailable
        S-->>C: Fail with a home diagnostic
    else Home is valid
        S->>X: Probe the exact home root with inherited Git settings excluded
        opt A repository is discovered above home
            S->>S: Exclude the ancestor repository from Home repository detection
        end
        opt Home is eligible and preparation succeeds
            S->>D: Publish the prepared metadata at the resolved home
            Note over S,D: Persists metadata only at the Home repository destination
            S-->>C: Confirm the home location on successful publication
        end
    end
    Note over C,S: Postcondition — The invocation and ancestor repositories retain their metadata
```

### Preserve existing home files

```mermaid
sequenceDiagram
    participant C as Client
    participant S as Service
    participant D as Data store
    Note over C,S: Precondition — Home already contains files
    C->>S: Request Initialization
    S->>D: Restrict writes to owned staging and exclusive publication of .git
    Note over S,D: Persists only staging artifacts and empty repository metadata
    alt Publication succeeds
        S->>D: Attempt to remove empty staging
        S-->>C: Confirm the Home repository location
    else Initialization fails
        S->>D: Attempt to remove any owned staging
        S-->>C: Report the original failure and any cleanup failure
    end
    Note over C,S: Postcondition — Existing files retain their contents, with zero commits, files recorded for a commit, or uploads
```

### Runtime coverage

| Story | Acceptance criteria | Flow and branch |
|---|---|---|
| US-01 | AC-01 | Create and confirm the Home repository — successful publication, with the Git prerequisite from ADR 0001. |
| US-02 | AC-02 | Protect existing metadata and resolve overlapping attempts — valid regular, empty, linked, or bare repository. |
| US-02 | AC-02b | Protect existing metadata and resolve overlapping attempts — one publisher or no successful publication. |
| US-02 | AC-02c | Protect existing metadata and resolve overlapping attempts — occupied, unrecognized destination. |
| US-03 | AC-03 | Diagnose failures and clean up owned staging — resolution, Git, preparation, and publication diagnostics. |
| US-03 | AC-03b | Diagnose failures and clean up owned staging — owned cleanup succeeds or fails with the remaining path. |
| US-03 | AC-04 | Diagnose failures and clean up owned staging — current-account permission failure. |
| US-04 | AC-05 | Target home independently of invocation context — use resolved home and exclude inherited Git settings. |
| US-04 | AC-05b | Target home independently of invocation context — exclude the ancestor repository and publish at home. |
| US-05 | AC-06 | Preserve existing home files — success and failure preserve file contents and avoid commits, file recording, and uploads. |

**Assumptions ledger.** The flows are synchronous CLI requests. The service represents the Initialization library, the data store represents the local filesystem, and the external system represents the local Git executable. Each flow focuses on its story and uses the same publication and failure handling from the overview. Staged and published metadata are filesystem writes and require no application schema change.

## 7. Deployment view

The feature ships in the existing local executable. The Owner needs Git available on the executable search path and permission to create metadata in the home directory. macOS CI exercises the command against temporary home directories.

## 8. Crosscutting concepts

| Concept | Convention |
|---|---|
| Authorization | Use current-account filesystem permissions. |
| Diagnostics | Preserve the operation, path when known, and underlying cause. When failure cleanup also fails, include both causes and the remaining path. |
| Environment isolation | Read `HOME` in the application. Pass a minimal environment to Git, including a stable diagnostic locale and explicit configuration isolation. Invoke Git directly without a shell. |
| Data integrity | Only owned staging paths can be removed. Publication preserves any occupied destination, including a dangling symlink or empty directory. |
| Privacy | Local diagnostics can include the account name as part of a path. The workflow has no remote interaction, staging of home files for a commit, or telemetry. |

## 9. Architecture decisions

| # | Title | Status | Section |
|---|---|---|---|
| 0001 | [Use system Git](adr/0001-use-system-git.md) | Accepted | §4 |
| 0002 | [Publish Git metadata atomically](adr/0002-publish-git-metadata-atomically.md) | Accepted | §4 |

## 10. Quality requirements

| Scenario | Target from spec §6 | Verification |
|---|---|---|
| Run the CLI scenarios on macOS | 100% of Initialization scenarios pass on macOS | Release-gate CLI tests cover home resolution, malformed entries, permissions, missing Git, and valid regular, linked and bare repositories. |
| Run the scenarios with networking disabled | Zero differences in outcome with network access disabled | Repeat the same fixtures with and without network access. |
| Initialize against protected fixtures and overlapping attempts | Zero modifications to pre-existing home files or repository contents in covered scenarios | Compare fixtures before and after each invocation. Verify exactly one success when publication succeeds and that a failing attempt cleans only its own staging metadata. |

## 11. Risks and technical debt

| Risk | Severity | Mitigation | Owner |
|---|---|---|---|
| Git probe errors could be confused with absence. | High | Require a confirmed root hit for an existing repository and preserve operational errors. Treat any unrecognized occupied `.git` as a conflict. | Tech Lead |
| Unsupported filesystem or OS cannot guarantee exclusive publication. | Medium | Fail with an operation and path diagnostic. Verify the exclusive rename behavior on the macOS release target. | Tech Lead |
| Process termination can leave private staging files behind. | Medium | Keep staging private and uniquely named. Later attempts never delete a staging directory they did not create. | Tech Lead |

## 12. Glossary

| Term | Meaning |
|---|---|
| Owner | The person running dotfiles-sync to back up or restore their own dotfiles. |
| Home repository | A Git repository rooted directly in the Owner’s home directory. |
| Initialization | Creating a new Home repository. |
| Exclusive rename | A single filesystem operation that moves metadata into place only if the destination is absent. |

[Canonical feature glossary](CONTEXT.md)
