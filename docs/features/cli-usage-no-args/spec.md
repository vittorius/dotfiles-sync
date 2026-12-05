---
status: Draft
owner: "User"
reviewers: ["Tech Lead", "Security Lead"]
updated_at: "2026-12-05"
feature_size: "XS"
---

# Spec — cli-usage-no-args

[Glossary](CONTEXT.md) · [Roadmap](../../roadmap.md#steps) · [CLI entry point](../../../src/main.rs) · [CLI tests](../../../tests/cli.rs)

## 1. Context

Running dotfiles-sync without arguments currently exits successfully with no output. The Owner observed this when running `cargo run`. Showing the existing usage message gives the Owner a way to discover the available commands from that first invocation.

## 2. Goals

- Show usage when the Owner invokes the CLI without arguments.
- Keep the command guidance consistent with explicit help.

## 3. Non-goals

- Revising help copy, adding commands, or changing how existing commands run.

## 4. User stories

### US-01 — Discover available commands

**As the** Owner\
**I want** usage when I run the CLI without arguments\
**So that** I can choose a command from the same guidance available through explicit help.

## 5. Acceptance criteria

### AC-01 (US-01) — Happy path

**Given** the Owner can run the CLI\
**When** the Owner invokes it without arguments\
**Then** it prints the same usage message as `--help` to standard output, leaves standard error empty, and exits successfully.

### AC-02 (US-01) — Error

**Given** the Owner supplies an unrecognized argument\
**When** the CLI handles the invocation\
**Then** the invocation keeps its existing invalid-argument diagnostic, standard output, standard error, and failure exit status.

### AC-03 (US-01) — Authorization

**Given** the Owner can run the CLI but lacks write access to their home directory\
**When** the Owner invokes it without arguments\
**Then** the CLI displays usage and exits successfully under the Owner’s current permissions.

### AC-04 (US-01) — Domain invariant

**Given** the Owner can run the CLI, regardless of whether their home contains an existing repository or backup configuration\
**When** the Owner invokes the CLI without arguments\
**Then** it displays usage without accessing the home directory, its repository, or backup configuration, and makes no filesystem changes.

### AC-05 (US-01) — Cross-context

**Given** the Owner invokes the CLI from a working directory outside their home and the configured home path does not exist\
**When** the invocation has no arguments\
**Then** usage matches explicit help in the same environment and the CLI exits successfully.

## 6. Non-functional requirements

| Aspect | Target | Measurement |
|---|---|---|
| Help consistency | Zero differences in standard output for both help invocations in the same environment | Compare output from the built CLI |
| Local operation | Both help invocations succeed with zero network access available | Deny networking and compare standard output and successful exit status for both invocations |

## 6.1 Security / privacy

- **Data classification** — Public. Usage describes the available commands.
- **Personal data touched** — None.
- **AuthZ/AuthN impact** — Usage is available under the caller’s existing execution permissions.
- **Security review** — N/A. This change adds no authorization boundary or personal data handling.

## 7. Metrics / KPIs

- **Usage availability** — Baseline: no output with no arguments. Target: both help invocations produce identical, nonempty standard output by release.
- **Invocation result** — Baseline: the no-argument invocation exits successfully. Target: it continues to exit successfully with empty standard error by release.
- **Invalid input handling** — Baseline: unrecognized arguments fail. Target: a representative unrecognized argument still produces a diagnostic and a failure result by release.

## 8. Open questions

<!-- N/A: the Owner confirmed that the empty invocation matches explicit help. -->
