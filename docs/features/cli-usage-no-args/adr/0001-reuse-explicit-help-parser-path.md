---
status: Accepted
owner: "Tech Lead"
reviewers: []
updated_at: "2026-12-05"
feature_size: "XS"
---

# 0001 — Reuse the explicit help parser path

- **Status** — Accepted
- **Date** — 2026-12-05
- **Deciders** — Owner and Tech Lead

## Context

A bare dotfiles-sync invocation currently succeeds silently. The Owner wants it to return the same usage output and successful result as explicit top-level help while preserving other invocations.

## Decision drivers

- Byte-for-byte parity with the existing explicit help output.
- Existing parser diagnostics and exit behavior for nonempty arguments.
- A help path that completes before any application operation or local state access.

## Considered options

1. **Reuse the explicit help parser path.** Supply the original executable name and the explicit help option to the parser only for a bare invocation.
2. **Render long help directly.** Use the same command metadata to render help for an empty invocation, with the entry point owning output and termination.

## Decision outcome

Reuse the explicit help parser path. The existing parser supplies output, formatting, and termination for both help invocations. Leave nonempty argument lists intact.

## Consequences

- **Positive** — Future changes to top-level help apply to both invocations.
- **Negative** — The entry point must explicitly distinguish a genuinely empty argument list from arguments that yield no parsed subcommand.
- **Neutral** — The existing binary and release process are reused.

## Links

- [Specification](../spec.md#5-acceptance-criteria)
- [Solution strategy](../sad.md#4-solution-strategy)
- [CLI contract](../contracts/cli.md)
