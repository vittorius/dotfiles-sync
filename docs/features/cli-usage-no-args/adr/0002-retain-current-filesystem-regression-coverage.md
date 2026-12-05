---
status: Accepted
owner: "Tech Lead"
reviewers: []
updated_at: "2026-12-05"
feature_size: "XS"
---

# 0002 — Retain current filesystem regression coverage

- **Status** — Accepted
- **Date** — 2026-12-05
- **Deciders** — Owner

## Context

AC-04 requires the help path to avoid application state and make no filesystem changes. The automated fixture checks file paths and contents and verifies that the invocation directory stays empty. The independent reviewer noted that this snapshot does not detect empty directories created or removed inside an existing repository, and independently verified unchanged local state using a directory-aware snapshot.

## Decision drivers

- Preserve the AC-04 no-access and no-write requirement.
- Verify the help path exits before application dispatch, as specified in SAD §10.
- Keep the integration checks focused on behavior at the existing CLI boundary.

## Considered options

1. **Retain the current automated snapshot and dispatch inspection.** Use the independent directory-aware run as additional evidence for this review.
2. **Expand the automated snapshot to include directories.** Catch empty-directory changes in future regression runs through the same fixture.

## Decision outcome

The Owner chose to retain the current coverage and dismiss the review finding as not an issue. The parser exits before application dispatch, and the independent directory-aware run found no filesystem changes.

## Consequences

- **Positive** — The existing integration tests and dispatch inspection provide coverage for the implemented help path.
- **Negative** — The current automated fixture can miss a future change limited to empty directories inside the existing repository.
- **Neutral** — AC-04 still requires no filesystem access to home, repository, or backup configuration and no filesystem changes.

## Links

- [Specification and AC-04](../spec.md#5-acceptance-criteria)
- [Quality requirements](../sad.md#10-quality-requirements)
- [Review finding](../_review/review-2026-12-05.md#findings)
