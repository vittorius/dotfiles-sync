# Changelog — settings-git-repo

## settings-git-repo — Initialize the home repository

`dotfiles-sync init` creates an empty local Git repository in your home directory so you can prepare for dotfile backup. Run it from any directory. It uses the absolute directory in `HOME`, or your account’s home directory if `HOME` is unset. [Feature spec](spec.md) · [CLI contract](contracts/cli.md)

The command uses system Git and publishes the repository metadata atomically. It preserves existing files, reports an existing repository or conflicting metadata as an error, and leaves the index and commit history empty after successful initialization. [System Git ADR](adr/0001-use-system-git.md) · [Atomic publication ADR](adr/0002-publish-git-metadata-atomically.md)

### Operational notes

Git must be available on `PATH`. Initialization runs locally without a network connection, feature flag, or database migration. Rolling back the CLI leaves any repository already created in place.

### Acceptance criteria delivered

AC-01, AC-02, AC-02b, AC-02c, AC-03, AC-03b, AC-04, AC-05, AC-05b, and AC-06. [Acceptance criteria](spec.md#5-acceptance-criteria) · [Review and verification](./_review/review-2026-12-05.md)
