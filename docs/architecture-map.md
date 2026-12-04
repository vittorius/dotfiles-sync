---
status: current
mode: greenfield-bootstrap
updated_at: "2026-12-04"
reflects_commit: "ac54507"
language: "Rust"
build_cmd: "cargo build"
test_cmd: "cargo test"
lint_cmd: "cargo clippy --all-targets -- -D warnings"
migration_tool: "embedded numbered SQLite SQL migrations"
frontend: "terminal UI"
---

# Architecture map — dotfiles-sync

This map describes the confirmed foundation for the scaffold. Product context is in [the idea brief](idea-brief.md).

## Stack

- Rust is the confirmed implementation language. See [ADR 0001](adr/0001-use-rust.md).

## Module inventory

| Module | Path | Responsibility |
|---|---|---|
| Binary | `src/main.rs` | Parse command arguments, wire dependencies, and report results. |
| Library | `src/lib.rs` | Expose backup and restore operations independently of the terminal entry point. |
| Integration tests | `tests/` | Exercise command behavior through the built binary. |

Use one Cargo package. See [ADR 0002](adr/0002-use-one-cargo-package.md).

## Datastores

| Store | Engine | Responsibility |
|---|---|---|
| Backup repository | Git on private GitHub | Current backup snapshot and history for restoring deleted entries. |
| Local selection state | SQLite | Selected backup entries and explicit exclusions. |

See [ADR 0003](adr/0003-use-git-and-sqlite.md). A program settings file would hold behavior preferences only. Its initial contents are open.

The CLI will embed numbered SQL migrations and apply pending migrations transactionally when it opens the database. See [ADR 0004](adr/0004-embed-sqlite-migrations.md).

## C4 — target foundation

```mermaid
C4Container
    title Target containers for dotfiles-sync
    Person(owner, "Owner", "Backs up dotfiles and restores them during migration")
    Container(cli, "dotfiles-sync", "Rust CLI and TUI", "Manages selection, backup, and restore")
    ContainerDb(selection, "Selection state", "SQLite", "Stores selected paths and exclusions")
    System_Ext(home, "Home directory", "Source and restore destination for selected paths")
    System_Ext(github, "Private GitHub repository", "Stores the current backup snapshot and Git history")
    Rel(owner, cli, "Runs commands and makes selections")
    Rel(cli, selection, "Reads and updates selection state")
    Rel(cli, home, "Reads backup files and writes restored files")
    Rel(cli, github, "Publishes backups and reads history")
```

## Conventions

- **Wiring and errors.** Keep orchestration in the library and terminal reporting in the binary. Preserve typed filesystem and database failure information through the library boundary. See [ADR 0001](adr/0001-use-rust.md) and [ADR 0002](adr/0002-use-one-cargo-package.md).
- **Persistence.** Use ordered embedded migrations and initialize SQLite in a transaction. Record migration progress with the corresponding schema changes. See [ADR 0003](adr/0003-use-git-and-sqlite.md) and [ADR 0004](adr/0004-embed-sqlite-migrations.md).
- **Tests and CI.** Use unit tests for backup and restore decisions and integration tests with temporary directories and SQLite databases. The CLI smoke test runs `--help`. GitHub Actions runs formatting, build, tests, and Clippy on macOS for pull requests. See [scaffold tasks S2–S4](features/_scaffold/tasks.json).

## Frontend / UI foundation

The terminal UI will provide arrow-key file tree navigation and exclusion marking, as described in the [idea brief](idea-brief.md). Library and styling choices are deferred to the feature that introduces the TUI.

## Where things live / closest precedents

Use the binary for terminal I/O and keep backup and restore behavior in library modules. The scaffold establishes the first executable and the test layout. See [scaffold tasks S1 and S2](features/_scaffold/tasks.json).

## Constraints & known tech-debt

macOS is the primary platform. The [idea brief](idea-brief.md) tracks the unresolved general push-confirmation policy. Migration of local selections between machines and the need for persistent program preferences remain open.

## Reconciliation with the authored architecture doc

There is no prior authored architecture document. This map and the accepted ADRs establish the baseline.
