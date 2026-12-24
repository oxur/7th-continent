//! Build, validate, and compare the private illustrated rulebook.
use clap::{Parser, Subcommand};
use std::{path::PathBuf, process::ExitCode};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Checkout root, defaulting to the current directory.
    #[arg(long, global = true, default_value = ".")]
    root: PathBuf,
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// Build a new private edition from the verified owner PDF.
    Build {
        /// Path to the owner's English 2017 rulebook.
        #[arg(long)]
        pdf: PathBuf,
        /// New direct child of the checkout's .local directory.
        #[arg(long, default_value = ".local/rulebook")]
        output: PathBuf,
    },
    /// Validate public data and the default private edition if present.
    Validate,
    /// Verify and compare two complete editions.
    Compare {
        /// First edition directory.
        #[arg(long)]
        left: PathBuf,
        /// Second edition directory.
        #[arg(long)]
        right: PathBuf,
    },
}
fn run(cli: Cli) -> Result<(), seventh_rules::ValidationError> {
    match cli.command {
        Command::Build { pdf, output } => {
            let path = seventh_rules::build_edition(&cli.root, &pdf, &output)?;
            println!("Built {}", path.display());
        }
        Command::Validate => {
            let summary = seventh_rules::validate_checkout(&cli.root)?;
            println!("{summary:?}");
        }
        Command::Compare { left, right } => {
            let count = seventh_rules::compare_editions(&cli.root, &left, &right)?;
            println!("Identical: {count}/{count} files");
        }
    }
    Ok(())
}
fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rules-tool: {e}");
            ExitCode::FAILURE
        }
    }
}
