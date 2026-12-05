use std::process::ExitCode;

use clap::{Parser, Subcommand};
use dotfiles_sync::initialization;

#[derive(Parser)]
#[command(version, about = "Back up and restore selected dotfiles")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Create an empty Git repository at the home directory.
    Init,
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Some(Command::Init) => match initialization::initialize() {
            Ok(result) => {
                println!("Initialized Home repository at {}", result.home.display());
                if let Some(warning) = result.warning {
                    eprintln!("Warning: {warning}");
                }
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("Initialization failed: {error}");
                ExitCode::FAILURE
            }
        },
        None => ExitCode::SUCCESS,
    }
}
