mod scaffold;

use std::{path::PathBuf, process::ExitCode};

use clap::{Parser, Subcommand};
use rust_tales_config::Config;
use rust_tales_core::Result;

#[derive(Parser)]
#[command(name = "rust-tales", version, about = "Rust Tales command line")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create a new application
    New { name: String },
    /// Validate an application's configuration
    Check {
        #[arg(long, default_value = "config")]
        config_dir: PathBuf,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Command::New { name } => {
            scaffold::create(&name)?;
            println!("Created {name}");
        }
        Command::Check { config_dir } => {
            let config = Config::load(config_dir)?;
            rust_tales_logging::init(&config.logging)?;
            tracing::info!(app = %config.app.name, "configuration is valid");
        }
    }
    Ok(())
}
