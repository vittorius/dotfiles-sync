# ADR 0003 — Use Git history and SQLite selection state

- Status: Accepted
- Date: 2026-12-04

## Context and decision drivers

The tool needs backup history for recovering removed entries and a local selection list that may contain tens or hundreds of paths and exclusions.

## Considered options

- Git history with a local TOML list would keep path selections directly editable as text.
- Git history with a local SQLite database gives the CLI and TUI a structured store for managing path selections and exclusions.

## Decision

Use the private GitHub repository for Git backup history. Store selected entries and exclusions in local SQLite. The owner reserved any program configuration file for behavior preferences.

## Consequences

SQLite requires an explicit schema evolution strategy. Migration of local selection state to another machine needs a product decision. A settings file can be introduced when a behavior preference requires persistent configuration. CLI must use SSH implementation dependency for syncing local Git repo to the GitHub remote. The Git repo for dotfiles should be found or created in the user home directory.
