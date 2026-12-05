//! Backup and restore operations for dotfiles-sync.

pub mod database;

#[cfg(test)]
#[path = "initialization/home.rs"]
mod home;

#[cfg(test)]
#[path = "initialization/git.rs"]
mod git;

#[cfg(test)]
#[path = "initialization/probe.rs"]
mod probe;

#[cfg(test)]
#[path = "initialization/staging.rs"]
mod staging;
