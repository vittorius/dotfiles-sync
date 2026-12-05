# Changelog — cli-usage-no-args

## Show usage when no arguments are provided

Run `dotfiles-sync` or `cargo run` to see the available commands. The bare invocation prints the same usage as `dotfiles-sync --help` to stdout, leaves stderr empty, and exits successfully. Existing commands and invalid-argument diagnostics retain their behavior. [Specification](spec.md) · [CLI contract](contracts/cli.md) · [Help parser decision](adr/0001-reuse-explicit-help-parser-path.md)

### Operational notes

Help runs offline under the caller’s existing permissions. It completes before home, repository, or backup configuration access and makes no filesystem changes. The change requires no migration or feature flag. Reverting the CLI restores the previous silent exit for a bare invocation. [Filesystem verification decision](adr/0002-retain-current-filesystem-regression-coverage.md)

### Acceptance criteria delivered

AC-01 through AC-05. The release check exercised help parity, invalid arguments, an unwritable home, filesystem preservation, and a missing home path with networking denied. [Acceptance criteria](spec.md#5-acceptance-criteria) · [Review](./_review/review-2026-12-05.md)
