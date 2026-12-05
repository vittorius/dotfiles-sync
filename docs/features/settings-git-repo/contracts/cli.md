# CLI contract

## Invocation

```text
dotfiles-sync init
```

Initialization creates a Home repository for later backup setup. The command takes no positional arguments or feature-specific flags. Backup configuration is optional. [Spec §§1–5](../spec.md) · [SAD §4](../sad.md#4-solution-strategy)

## Target and prerequisites

- If `HOME` is set, use it as an OS-native path. It must be absolute and name an existing, usable directory. An empty, relative, or unusable value fails. If `HOME` is unset, resolve and validate the current OS account’s home.
- Use system Git from the executable search path with isolated Git environment, configuration, and templates. The invocation directory, inherited Git settings, and any repository above home cannot redirect the operation.
- Run under the current account’s filesystem permissions. Prepare an empty non-bare repository in owned staging within home, then publish only its `.git` by exclusive rename. [SAD §§4 and 6](../sad.md#4-solution-strategy) · [ADR 0001](../adr/0001-use-system-git.md) · [ADR 0002](../adr/0002-publish-git-metadata-atomically.md)

## Exit status and output

| Condition | Exit status | Output |
|---|---|---|
| Exclusive publication succeeds | `0` | Confirm the Home repository location on stdout. If empty staging cleanup fails after publication, also warn on stderr and include the remaining path. |
| A valid Home repository already exists, including an empty repository, a linked worktree rooted at home, or a bare repository rooted at home | Nonzero | Report the existing repository on stderr and preserve its configuration and contents. |
| An unrecognized entry occupies the home-local `.git` destination | Nonzero | Report the metadata conflict on stderr and preserve the entry and its contents. |
| Home resolution or validation fails | Nonzero | Report the failed operation, path when known, and available cause on stderr. |
| System Git is missing | Nonzero | Report the prerequisite on stderr and suggest installing Git. |
| Git launch or inspection fails for another reason, or staging, preparation, validation, or publication fails | Nonzero | Report the failed operation, path when known, and available cause on stderr. Identify a permission failure when applicable. If `.git` appeared during preparation, classify it as an existing repository or metadata conflict when possible. |

On failure, clean up only staging owned by the failed attempt. If cleanup also fails, report the original failure, the cleanup cause, and the remaining path on stderr. If overlapping attempts create a valid Home repository, exactly one reports success and the others report failure with diagnostics. If creation fails, every attempt reports failure with a diagnostic.

Existing home files retain their contents on success and failure. Initialization creates no commits, records no files for a commit, and uploads no data. [Spec §5](../spec.md#5-acceptance-criteria) · [SAD §6](../sad.md#6-runtime-view)

## Examples

Example output illustrates diagnostic content. Exact wording and the numeric value of a nonzero exit status are unspecified.

| Invocation | Scenario | Example result |
|---|---|---|
| `HOME=/tmp/example-home dotfiles-sync init` | Eligible home with system Git available | stdout: `Initialized Home repository at /tmp/example-home`. Exit `0`. |
| `HOME=/tmp/example-home dotfiles-sync init` | Home repository already exists | stderr: `Initialization failed: Home repository already exists at /tmp/example-home`. Nonzero exit. |
