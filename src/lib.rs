//! Backup and restore operations for dotfiles-sync.

pub mod database;

#[cfg(test)]
#[path = "initialization/home.rs"]
mod home;
