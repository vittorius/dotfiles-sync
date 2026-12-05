use std::{
    env,
    ffi::OsString,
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
    let args = env::args_os();
    let default_help = (args.len() == 1).then(|| OsString::from("--help"));
    match Cli::parse_from(args.chain(default_help)).command {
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
