# CLI contract

## Invocation

`dotfiles-sync` with an empty argument list displays top-level help. The existing `dotfiles-sync --help` invocation is the reference for help text, including the command list and options. Compare both invocations of the same executable under equivalent output and environment conditions. [US-01 and AC-01](../spec.md#4-user-stories)

## Exit status and output

| Invocation | Exit status | Standard output | Standard error |
|---|---|---|---|
| `dotfiles-sync` | `0` | Byte-for-byte match with explicit top-level help | Empty |
| `dotfiles-sync --help` | `0` | Existing top-level help | Empty |
| Unrecognized argument | Existing failure status | Existing output | Existing invalid-argument diagnostic and output |

The invalid-argument row preserves current parser behavior. For example, `dotfiles-sync --unknown-option` currently exits `2`, leaves stdout empty, and reports the unexpected option on stderr with a usage hint. Valid commands retain their existing behavior. [AC-02 and non-goals](../spec.md#5-acceptance-criteria)

## Execution conditions

The empty invocation succeeds under the caller’s existing permissions, including when the home directory is unwritable or the configured home path is missing and the command runs elsewhere. It displays usage without accessing the home directory, its repository, or backup configuration, and performs no filesystem changes. Both help invocations succeed with networking denied. [AC-03 through AC-05 and non-functional requirements](../spec.md#5-acceptance-criteria)

## Examples

- `dotfiles-sync` prints the top-level help, including `Usage: dotfiles-sync [COMMAND]`, to stdout and exits successfully.
- `dotfiles-sync --help` produces the same result in the same environment.
- `dotfiles-sync --unknown-option` reports the unexpected argument on stderr and retains its current failure status.
