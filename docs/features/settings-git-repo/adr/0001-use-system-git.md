---
status: Accepted
owner: "Tech Lead"
reviewers: []
updated_at: "2026-12-05"
feature_size: "S"
---

# ADR 0001 — Use system Git

- **Status:** Accepted
- **Date:** 2026-12-05
- **Deciders:** Owner and Tech Lead

## Context

Initialization has to recognize empty repositories, linked worktrees, and bare repositories while isolating inherited Git state. It must run locally under the current account.

## Decision drivers

- Recognize the repository layouts named in spec AC-02.
- Keep repository access local, scoped to home, and independent of network access.

## Considered options

- Invoke system Git with explicit paths and a controlled process environment. The installed Git understands the formats it creates, and must be available at runtime.
- Embed a Rust Git library. This makes the executable self-contained with respect to Git and requires validating the library's handling of existing repository formats and layout.

## Decision outcome

Use system Git for repository inspection and metadata creation. Run it directly and isolate inherited Git environment, configuration and templates. If Git is missing, report the launch failure and suggest installing Git.

## Consequences

The CLI requires system Git on the executable search path. Diagnostics and integration tests cover a missing executable, other launch failures, and the supported on-disk repository forms.

## Links

- [Feature spec](../spec.md)
- [SAD §4](../sad.md#4-solution-strategy)
- [Related ADR](0002-publish-git-metadata-atomically.md)
