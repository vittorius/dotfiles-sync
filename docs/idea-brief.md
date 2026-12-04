---
status: Draft
owner: "User"
updated_at: "2026-12-04"
depth: "medium"
---

# Idea brief — dotfiles-sync

## 1. Raw idea

I want to create a CLI tool that will sync selected dotfiles (config files and dirs) in the home directory to a particular private Github repo.

## 2. Problem

The owner wants routine backups of selected home-directory configuration files and directories to a specific private GitHub repository, with occasional restores when migrating to a new machine. The current backup workflow is unknown.

## 3. Users

The idea owner is the confirmed user and operator, both on the current machine and during migration to a new one.

## 4. Why now

No trigger established.

## 5. Out of scope

The owner specified a CLI, selected home-directory paths, and a private GitHub backup repository. The CLI stops when it detects an unexpected repository update, so it does not reconcile concurrent backups in that situation.

## 6. Risks

- **Owner-reported** | Interview | The owner confirmed the backup and restore policies in §7.
- **Source-verified** | Repository inspection | There was no prior idea brief or architecture map in the working tree.
- **Assumption** | Independent interview critique | A missed secret could remain in Git history after removal from the current backup. Detection coverage is unknown. The owner chose prompts for flagged files.
- **Assumption** | Independent interview critique | An incomplete scan could be mistaken for deletion, and an unexpected remote update could be overwritten. The owner confirmed stop conditions for both.

## 7. Recommendation

The owner confirmed backup as the primary workflow and migration restore as a secondary workflow. During restore, the CLI must ask before replacing a differing local file.

Selecting a directory includes its contents recursively by default. The owner wants a terminal file tree with arrow-key navigation for browsing descendants and explicitly marking exclusions.

When a backed-up entry is missing locally, warn that it will be removed from the current backup and remain in Git history. Restore normally uses the latest commit. A command-line option should list deleted configuration entries with the commit dates when they were last present and allow selected entries to be restored alongside the latest state.

When a backed-up entry is newly excluded, remove it from the current backup with a warning that specifically identifies exclusion as the reason. Keep it available for historical restore.

Normal backup output lists newly added files and gives the applicable removal warnings. Likely secrets still prompt before upload.

If a selected path cannot be read or the scan fails, stop before pushing and report the failed path. Only confirmed missing entries follow the missing-entry removal behavior.

If someone else has updated the backup repository since this machine last checked, stop and offer to connect this machine to a different private repository for future backups. Switching requires the user's choice.

The proposed direction is a routine backup workflow with a separate migration restore workflow. Recursive selection reduces setup work, while explicit exclusions and prompts for flagged files give the owner control over what goes to GitHub. The owner confirmed these workflows. Whether a normal push requires general confirmation is still open.

Outcome: needs-evidence

Next, confirm when a normal backup may push after displaying the new-file list and removal warnings.

### Roadmap decisions

- Before managing sync selections, verify that the CLI can initialize a Git repository in the user's home directory. Report a failure if initialization cannot proceed, including when a home-directory Git repository already exists.
- For routine backup setup, ask for a `{github_user}/{github_repo}` slug and probe `ssh://github.com/{github_user}/{github_repo}`. After a successful probe, add the remote to the home-directory Git repository and save it in the program configuration file.

## 8. Open questions

- General confirmation before push | Blocking | An automatic push could publish an unintended addition or snapshot removal. Ask whether resolving secret prompts is sufficient or whether every push also requires confirmation. | Idea owner
- Symbolic links under selected directories | Nonblocking for the idea brief | Determine during specification whether links are captured as links or followed, with particular attention to targets outside selected paths. | Idea owner
