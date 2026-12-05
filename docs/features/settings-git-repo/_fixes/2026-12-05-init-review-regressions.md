---
slug: settings-git-repo
date: 2026-12-05
triage: regression
acs: [AC-01, AC-02b, AC-02c, AC-03, AC-03b]
commits: [ea33bf5, 3d406bb]
recurrence_of: none
---

# Fix initialization review regressions

## Symptoms and root causes

- The [repository probe](../../../../src/initialization/probe.rs) treated several Git diagnostics for unrecognizable metadata as generic inspection failures. The destination was preserved, but the CLI omitted the conflict diagnostic.
- The [initialization workflow](../../../../src/initialization.rs) replaced the original failure with the late destination classification. Cleanup could then only append its failure to that replacement.
- The [Git lookup](../../../../src/initialization/git.rs) found a dangling symlink and stopped after its launch failed, even when another PATH entry contained working Git.
- The [CLI](../../../../src/main.rs) used infallible printing macros after publication. A broken stdout pipe panicked after the repository was already in place.

## Pinning tests

Five macOS CLI integration tests failed before the fixes and passed afterward.

| Test | Evidence from the failing run |
|---|---|
| `reports_unusable_gitfiles_and_repository_config_as_conflicts` | `fatal: no path in gitfile: .git` and, in the extended fixture, `fatal: Expected git repo version <= 1, found 999` without a metadata-conflict diagnostic |
| `late_repository_keeps_original_preparation_and_cleanup_errors` | `Home repository already exists` and `Permission denied (os error 13)` without the fixture's preparation failure |
| `skips_a_dangling_git_symlink_in_path` | `No such file or directory (os error 2)` instead of a successful exit |
| `closed_stdout_keeps_success_after_publication` | `failed printing to stdout: Broken pipe (os error 32)` and exit status 101 after publication |
| `git_warning_does_not_mask_the_absent_repository_diagnostic` | `git: warning: fixture warning` preceded the expected repository absence, and initialization exited with failure |

Formatting, build, all 31 tests, and Clippy passed on macOS. The 15 CLI tests also passed with networking denied.

## Spec patch

The existing acceptance criteria, CLI contract, and ADRs already specify the expected behavior.

## Follow-ups

None.
