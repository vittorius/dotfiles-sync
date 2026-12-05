---
status: living
updated_at: "2026-12-05"
---

# Roadmap — dotfiles-sync

Sizes are provisional estimates. The order shows dependencies and delivery sequence.

## Destination

A macOS CLI backs up selected dotfiles to a private GitHub repository and restores the latest snapshot plus selected entries from Git history when the owner migrates machines.

## Steps

| # | Step | Source | Size | Status |
|---|---|---|:---:|---|
| 1 | Project scaffold with a runnable CLI, embedded SQLite migration tooling, smoke test, and macOS CI | [Architecture map · Conventions](architecture-map.md#conventions) | S | idea |
| 2 | Test home-directory Git initialization before managing sync selections and report failure, including when a repository already exists | [Idea brief · Roadmap decisions](idea-brief.md#roadmap-decisions) · [Feature specification](features/settings-git-repo/spec.md) | S | shipped |
| 7 | Show the existing usage message when the CLI runs without arguments. | [Architecture map · Conventions](architecture-map.md#conventions) · [CLI entry point](../src/main.rs) · [Feature specification](features/cli-usage-no-args/spec.md) | XS | shipped |
| 3 | Safe routine backup. Ask for a `{github_user}/{github_repo}` slug and probe `ssh://github.com/{github_user}/{github_repo}`. On success, add the remote to the home-directory Git repository and the program config file. Back up saved selections with scan-failure stops, likely-secret prompts, removal warnings, and an option to switch repositories after an unexpected remote update. | [Idea brief · Recommendation](idea-brief.md#7-recommendation) and [Roadmap decisions](idea-brief.md#roadmap-decisions) | M | idea |
| 4 | Interactive exclusions. Browse selected directories recursively in an arrow-key file tree and save exclusions. | [Idea brief · Recommendation](idea-brief.md#7-recommendation) | M | idea |
| 5 | Restore the latest backup and prompt before replacing differing local files. | [Idea brief · Recommendation](idea-brief.md#7-recommendation) | S | idea |
| 6 | Recover deleted or excluded entries. List their last-present commit dates and restore selected entries alongside the latest snapshot. | [Idea brief · Recommendation](idea-brief.md#7-recommendation) | M | idea |

## Not yet specified

No unformulated areas identified. The open decisions below have concrete questions.

## Out of scope

- Reconciliation of concurrent writes to the same backup repository. Backup stops on an unexpected remote update. [Idea brief](idea-brief.md#5-out-of-scope)

## Open decisions

| # | Question | Type | Owner | Blocks |
|---|---|:---:|:---:|:---:|
| D1 | Does a routine push need confirmation after displaying new files and warnings and resolving any secret prompts? | grilling | human | 3 |
| D2 | How should a selected directory handle symlinks, especially when their targets are outside the selection? | grilling | human | 3 |
| D3 | Which SSH identity and configuration should the remote probe use on the target macOS setup? | prototype | agent | 3 |

## Decisions so far

- Rust and one Cargo package. [Language ADR](adr/0001-use-rust.md) · [Package ADR](adr/0002-use-one-cargo-package.md)
- Git history and local SQLite selections with embedded migrations. [Storage ADR](adr/0003-use-git-and-sqlite.md) · [Migrations ADR](adr/0004-embed-sqlite-migrations.md)
- Initialize the home repository before managing selections and persist the remote only after a successful probe. [Idea brief](idea-brief.md#roadmap-decisions)

## Dependency graph

```mermaid
flowchart LR
  s1["1 · Project scaffold"]
  s2["2 · Home-directory Git initialization"]
  s3["3 · Safe routine backup"]
  s4["4 · Interactive exclusions"]
  s5["5 · Restore the latest backup"]
  s6["6 · Recover deleted entries"]
  s7["7 · Usage with no arguments"]
  s1 -->|Provides the runnable CLI and test harness| s2
  s1 -->|Provides the CLI entry point and existing help output| s7
  s2 -->|Provides the home repository for remote setup and backup| s3
  s3 -->|Provides saved selections and exclusion behavior| s4
  s3 -->|Defines the backup snapshot that restore reads| s5
  s5 -->|Provides the restore flow and conflict prompts| s6
```

## Execution path

| Wave | Steps | Zone per step (why parallel-safe) | Unlocks |
|:---:|---|---|---|
| 1 | 1 | `src/` (new), `tests/` (new), and `.github/workflows/` (new) | 2, 7 |
| 2 | 2 | `src/home_git/` (new) | 3 |
| 3 | 7 | `src/main.rs` and `tests/cli.rs` | |
| 4 | 3 | `src/backup/` (new), `src/selection/` (new), and `src/home_git/` (new) | 4, 5 |
| 5 | 4 ∥ 5 | 4 uses `src/selection_ui/` (new) and 5 uses `src/restore/` (new). Assign shared CLI wiring to one lane during integration. | 6 |
| 6 | 6 | `src/restore/` (new) | Full workflow |

## Shipped

| Step | Shipped | Link |
|---|---|---|
| 2 · Home-directory Git initialization | 2026-12-05 | [Changelog](features/settings-git-repo/CHANGELOG.md) · [PR #1](https://github.com/vittorius/dotfiles-sync/pull/1) |
| 7 · Usage with no arguments | 2026-12-05 | [Changelog](features/cli-usage-no-args/CHANGELOG.md) · [PR #2](https://github.com/vittorius/dotfiles-sync/pull/2) |
