# ADR 0001 — Use Rust

- Status: Accepted
- Date: 2026-12-04

## Context and decision drivers

The project needs a terminal tool for backing up selected home-directory entries and restoring them. Backup must distinguish confirmed missing entries from filesystem failures.

## Considered options

- Rust supports typed errors and fits the owner's project context.
- Go offers a simpler language and a shorter learning curve for contributors unfamiliar with Rust.

## Decision

Use Rust. The owner confirmed this choice during the foundation session.

## Consequences

Use Rust's typed error handling to preserve distinctions that affect backup behavior. Contributors need familiarity with Rust and its build tooling.
