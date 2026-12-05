# Tracker — settings-git-repo

Status follows the implementation manifest. The Step column tracks SELECT, RED, GREEN, REFACTOR, GATE, REVIEW, or COMMIT once work starts.

| # | Task | Layer | Owner | Estimate | Blocked by | Status | Step |
|---|---|---|---|---|---|---|---|
| T1 | [Resolve and validate the account home](resolve-home.md) | app | Tech Lead | 3h | — | done | COMMIT |
| T2 | [Isolate system Git invocation](isolate-system-git.md) | app | Tech Lead | 3h | — | done | COMMIT |
| T3 | [Implement exclusive metadata publication](publish-metadata.md) | app | Tech Lead | 3h | — | done | COMMIT |
| T4 | [Classify repositories at the home root](classify-home-repository.md) | app | Tech Lead | 5h | T2 | done | COMMIT |
| T5 | [Prepare and clean up owned staging](prepare-owned-staging.md) | app | Tech Lead | 5h | T2 | done | COMMIT |
| T6 | [Compose the initialization workflow](wire-initialization.md) | app | Tech Lead | 6h | T1, T3, T4, T5 | done | COMMIT |
| T7 | [Expose the init subcommand](expose-init-command.md) | ports | Tech Lead | 3h | T6 | done | COMMIT |
| T8 | [Verify macOS CLI acceptance scenarios](verify-cli-scenarios.md) | tests | Tech Lead | 6h | T7 | done | COMMIT |

**Total** 8 tasks, 34 hours.
