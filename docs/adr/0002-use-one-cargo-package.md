# ADR 0002 — Use one Cargo package

- Status: Accepted
- Date: 2026-12-04

## Context and decision drivers

File selection and conflict behavior need tests that can run independently of interactive terminal I/O and GitHub.

## Considered options

- One Cargo package with a binary and library keeps command wiring separate from operations.
- A multi-crate Cargo workspace gives separate dependency boundaries and independent build targets.

## Decision

Use one Cargo package with a thin binary and an internal library. The owner confirmed this layout during the foundation session.

## Consequences

Unit tests can exercise operations through the library. CLI tests can run against the binary. The package shares one dependency manifest.
