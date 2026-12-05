---
status: Accepted
owner: "Tech Lead"
reviewers: []
updated_at: "2026-12-05"
feature_size: "S"
---

# ADR 0002 — Publish Git metadata atomically

- **Status:** Accepted
- **Date:** 2026-12-05
- **Deciders:** Owner and Tech Lead

## Context

Overlapping attempts must produce a single success if a repository is created. Unrecognized metadata must survive intact. Each failed attempt may remove only its own metadata.

## Decision drivers

- Preserve occupied metadata and pre-existing files under AC-02c and AC-06.
- Report exactly one success on publication and maintain cleanup ownership under AC-02b and AC-03b.

## Considered options

- Prepare metadata in a private same-filesystem staging directory and publish it with an exclusive rename. This requires support for a destination-preserving atomic rename.
- Reserve the final `.git` directory exclusively and initialize in place. This gives each attempt a clear reservation, but partial metadata is visible during setup and in-place cleanup requires careful ownership checks.

## Decision outcome

Initialize and validate a plain repository in a private directory inside the resolved home. Publish its `.git` with macOS `renamex_np` and `RENAME_EXCL` or an equivalent exclusive operation on other supported platforms. Publication determines success. A failed attempt cleans only staging it owns and reports any cleanup failure.

## Consequences

An existing empty directory, symlink, or repository at the destination is preserved. Unsupported exclusive rename yields a diagnostic. A process interrupted before cleanup can leave a private staging directory, and subsequent attempts leave it intact.

## Links

- [Feature spec](../spec.md)
- [SAD §4](../sad.md#4-solution-strategy)
- [Related ADR](0001-use-system-git.md)
