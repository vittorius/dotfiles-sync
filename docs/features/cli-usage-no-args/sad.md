---
status: Draft
owner: "Tech Lead"
reviewers: ["Tech Lead", "Security Lead"]
updated_at: "2026-12-05"
feature_size: "XS"
target_surfaces: [cli]
---

# Software Architecture Document — cli-usage-no-args

[Specification](spec.md) · [CLI contract](contracts/cli.md) · [Architecture map](../../architecture-map.md)

## 1. Introduction and goals

An Owner who launches dotfiles-sync without arguments sees the same usage as explicit top-level help. The three quality goals are identical output, operation without network access, and isolation from home and backup state.

| Stakeholder | Interest |
|---|---|
| Owner | Discover the available commands from a bare invocation. |

## 2. Constraints

- **Technical.** The existing Rust 2024 binary uses Clap 4.6.1 from the lockfile. Reuse the existing dependency and entry point.
- **Organisational.** The work is XS on the quick route.
- **Conventions.** Keep argument parsing and terminal output in `src/main.rs`. Cover executable behavior with integration tests under `tests/` and temporary fixtures. [Architecture conventions](../../architecture-map.md#conventions)
- **External.** The invocation must run under the caller’s existing permissions and work offline. [Spec §§5–6](spec.md#5-acceptance-criteria)

## 3. Context and scope

The Owner invokes dotfiles-sync as a local process and reads the top-level help from stdout. The help path has no external systems or data stores. Existing command invocation remains the boundary for application operations.

```mermaid
C4Context
    title dotfiles-sync usage — System Context
    Person(owner, "Owner", "Discovers available commands")
    System(dotfiles, "dotfiles-sync", "Local dotfile backup and restore CLI")
    Rel(owner, dotfiles, "Invokes the CLI and reads usage", "Local process")
```

## 4. Solution strategy

- **Target surface.** The existing `cli` surface owns this change. The bare invocation takes no flags or operands, with behavior defined by the [CLI contract](contracts/cli.md).
- **Reuse the explicit help path.** At the process entry point, treat a genuinely empty argument list as top-level `--help`. Preserve the executable name and pass nonempty argument lists through unchanged using OS-native arguments. [ADR 0001](adr/0001-reuse-explicit-help-parser-path.md)
- **Return before application dispatch.** Let the parser handle help output and successful termination before the CLI can resolve home or run a subcommand.

## 5. Building block view

| Building block | Responsibility |
|---|---|
| `src/main.rs` | Route an empty argument list to the parser’s explicit help path. Pass all other argument lists through unchanged. |
| `tests/cli.rs` | Exercise the executable with controlled arguments, working directory, and home settings. |
| Library | Continue to handle application operations reached by explicit commands. The usage path ends at the CLI boundary. |

```mermaid
C4Container
    title dotfiles-sync usage — Containers
    Person(owner, "Owner", "Discovers available commands")
    Container_Boundary(dotfiles, "dotfiles-sync") {
        Container(cli, "dotfiles-sync CLI", "Rust and Clap", "Parses arguments and displays usage")
    }
    Rel(owner, cli, "Runs the executable and reads usage", "Local process")
```

## 6. Runtime view

The Owner interacts with one synchronous CLI process. Home permissions, repository state, presence of backup configuration, and network availability do not affect usage.

```mermaid
sequenceDiagram
    actor Owner
    participant CLI as dotfiles-sync CLI
    Owner->>CLI: Invoke the executable
    alt Empty arguments or explicit top-level help
        CLI-->>Owner: Top-level help on stdout and successful exit
    else Unrecognized argument
        CLI-->>Owner: Existing diagnostic and failure result
    else Other accepted arguments
        CLI-->>Owner: Existing invocation behavior
    end
```

## 7. Deployment view

The feature ships in the existing macOS CLI binary and uses the current Cargo and CI pipeline.

## 8. Crosscutting concepts

| Concept | Convention |
|---|---|
| Output and failure | Keep help formatting, streams, and exit behavior in the existing parser path. Preserve parser diagnostics for invalid arguments. |
| Local state | The help path returns before accessing home, repository, or backup configuration and makes no filesystem changes. |

## 9. Architecture decisions

| ADR | Status | Decision |
|---|---|---|
| [0001](adr/0001-reuse-explicit-help-parser-path.md) | Accepted | Reuse the explicit help parser path for empty arguments. |
| [0002](adr/0002-retain-current-filesystem-regression-coverage.md) | Accepted | Retain current filesystem regression coverage. |

## 10. Quality requirements

| When | Then | How to verify |
|---|---|---|
| The Owner runs the CLI with no arguments and with explicit top-level help in equivalent environments | Zero differences in standard output for both help invocations in the same environment | Compare stdout byte for byte and check empty stderr and successful exits. |
| Networking is denied | Both help invocations succeed with zero network access available | Run both with networking denied and compare stdout and exit behavior. |
| The Owner runs the CLI outside home with a nonexistent configured home path, or with a home they cannot write | Usage succeeds under the caller’s permissions | Run against temporary fixtures and compare the result with explicit help. |
| The Owner invokes the CLI without arguments with an existing home repository and backup configuration | Usage is displayed without accessing or modifying that state | Compare before-and-after filesystem snapshots of the temporary home, repository, configuration, and invocation directory. Inspect dispatch to confirm help exits before application operations. |
| The Owner passes an unknown argument or a literal `--` | The invocation retains its existing output and exit behavior | Run both cases and compare with the established baseline. |

[Spec §5](spec.md#5-acceptance-criteria) · [Spec §6](spec.md#6-non-functional-requirements)

## 11. Risks and technical debt

| Risk | Severity | Mitigation | Owner |
|---|---|---|---|
| Using the absence of a parsed subcommand as the trigger changes accepted nonempty input such as a literal `--`. | Low | Check the argument list at entry and pin the existing literal `--` behavior in a regression check. | Tech Lead |
| Rendering help separately can diverge from explicit help formatting or stream behavior. | Low | Reuse the explicit help path and compare both invocations in the same environment. | Tech Lead |

**Hard rule.** The help path must exit before any home, repository, or backup configuration access and must make no filesystem changes.

## 12. Glossary

[Owner](CONTEXT.md#glossary) is the canonical role. An empty invocation means an executable launch with zero arguments after the executable name.
