use std::{
    io::{self, Write},
    process::ExitCode,
};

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
                let _ = writeln!(
                    io::stdout().lock(),
                    "Initialized Home repository at {}",
                    result.home.display()
                );
                if let Some(warning) = result.warning {
                    let _ = writeln!(io::stderr().lock(), "Warning: {warning}");
                }
                ExitCode::SUCCESS
            }
            Err(error) => {
                let _ = writeln!(io::stderr().lock(), "Initialization failed: {error}");
                ExitCode::FAILURE
            }
        },
        None => ExitCode::SUCCESS,
    }
}
