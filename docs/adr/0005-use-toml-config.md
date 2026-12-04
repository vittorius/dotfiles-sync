# ADR 0005 — Use TOML config

- Status: Accepted
- Date: 2026-12-04

## Context and decision drivers

The CLI tool should have its vital settings stored in some sort of config. The most natural for a Rust CLI is to have a TOML config file.

## Considered options

- Have a TOML config file
- No config file at all

## Decision

The CLI tool will rely on a .dotfiles-sync config file for its settings. Currently, it will hold the following structure

```toml
[sync]
repo = {github_user_handle}/{github_repo}
```

`repo` is a mandatory and only one settings required (for now).

The CLI tool finds and reads the ~/.dotfiles-sync file first (in the user home dir), ./.dotfiles-sync file second (in the current dir; local config file can override settings with the same names set by the user config file), then, if no config file found but any of the required options have not been set, the program prints an error message for all required options not set and exists with an error.

## Consequences

The config file must be distributed a machine where settings must be loaded from GitHub for the first time to migrate the configuration. CLI must pick the repo name for syncing from the TOML config.
