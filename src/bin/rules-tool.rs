//! Maintain the offline reference and validate explicit expedition snapshots.
use clap::{Parser, Subcommand};
use seventh_rules::{ValidationError, expedition::ExpeditionError};
use std::{
    io::{self, Write},
    path::PathBuf,
    process::ExitCode,
};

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
    /// Validate an explicit snapshot and print counts only.
    ValidateSnapshot {
        /// Path to the snapshot JSON file.
        #[arg(long)]
        snapshot: PathBuf,
    },
}

#[derive(Debug, thiserror::Error)]
enum ToolError {
    #[error(transparent)]
    Rules(#[from] ValidationError),
    #[error(transparent)]
    Expedition(#[from] ExpeditionError),
    #[error("output: {0}")]
    Output(#[from] io::Error),
}

fn run(cli: Cli, out: &mut impl Write) -> Result<(), ToolError> {
    match cli.command {
        Command::Build { pdf, output } => {
            let path = seventh_rules::build_edition(&cli.root, &pdf, &output)?;
            writeln!(out, "Built {}", path.display())?;
        }
        Command::Validate => {
            let summary = seventh_rules::validate_checkout(&cli.root)?;
            writeln!(out, "{summary:?}")?;
        }
        Command::Compare { left, right } => {
            let count = seventh_rules::compare_editions(&cli.root, &left, &right)?;
            writeln!(out, "Identical: {count}/{count} files")?;
        }
        Command::ValidateSnapshot { snapshot } => {
            let snapshot = seventh_rules::expedition::load_snapshot(&snapshot, &cli.root)?;
            writeln!(out, "{:?}", snapshot.summary())?;
        }
    }
    Ok(())
}
fn main() -> ExitCode {
    match run(Cli::parse(), &mut io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(ToolError::Output(e)) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            let _ = writeln!(io::stderr().lock(), "rules-tool: {e}");
            ExitCode::FAILURE
        }
    }
}
