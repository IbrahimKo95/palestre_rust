#![forbid(unsafe_code)]

use std::process::ExitCode;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "palestre")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Exec {
        #[arg(long)]
        listen: String,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Command::Exec { listen } => match palestre::exec::serve(&listen) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("erreur : {error}");
                ExitCode::FAILURE
            }
        },
    }
}
