# ADR 0004 — Embed SQLite migrations

- Status: Accepted
- Date: 2026-12-04

## Context and decision drivers

Local SQLite selections and exclusions need to survive upgrades. Users run a CLI distributed as a binary.

## Considered options

- Embed ordered SQL migrations in the binary and apply pending migrations when opening the database.
- Use a separate migration command or tool to manage schema changes explicitly.

## Decision

Embed numbered SQL migrations and apply pending migrations transactionally when the CLI opens its database. The owner confirmed this choice during the foundation session.

## Consequences

The binary carries the migration scripts needed for supported upgrades. Tests must exercise database initialization and verify that failure leaves the database consistent.
