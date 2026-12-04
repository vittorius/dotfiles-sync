# Project instructions

Run Cargo without `--offline` so it can download missing dependencies.

## Rust conventions

- Use a single Cargo package. Keep CLI parsing and terminal output in `src/main.rs` and application logic in library modules.
- Keep integration tests under `tests/`. Use temporary paths and SQLite databases for tests so they can run independently of the user's home directory and GitHub credentials.
- Append numbered SQL migrations under `migrations/` and embed them in order. Keep migration statements compatible with the runner's transaction.
- macOS is the primary target. Before committing, run `cargo fmt --check`, `cargo build`, `cargo test`, and `cargo clippy --all-targets -- -D warnings`.
