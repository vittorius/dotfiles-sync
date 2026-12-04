use clap::Parser;

#[derive(Parser)]
#[command(version, about = "Back up and restore selected dotfiles")]
struct Cli {}

fn main() {
    Cli::parse();
}
