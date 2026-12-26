//! Maintain the offline reference and validate explicit expedition snapshots.
use clap::{Parser, Subcommand};
use seventh_rules::{ValidationError, expedition::ExpeditionError, history::HistoryError};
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
    /// Create a new private history from a validated snapshot.
    HistoryCreate {
        /// New history JSON file.
        #[arg(long)]
        history: PathBuf,
        /// Explicit snapshot JSON file.
        #[arg(long)]
        snapshot: PathBuf,
    },
    /// Append a validated snapshot to an existing private history.
    HistoryAppend {
        /// Existing history JSON file.
        #[arg(long)]
        history: PathBuf,
        /// Explicit snapshot JSON file.
        #[arg(long)]
        snapshot: PathBuf,
    },
    /// Export a private Markdown resume to a new file.
    HistoryReport {
        /// Existing history JSON file.
        #[arg(long)]
        history: PathBuf,
        /// New Markdown file.
        #[arg(long)]
        output: PathBuf,
        /// Exact snapshot ID, defaulting to the latest entry.
        #[arg(long)]
        snapshot: Option<String>,
    },
}

#[derive(Debug, thiserror::Error)]
enum ToolError {
    #[error(transparent)]
    Rules(#[from] ValidationError),
    #[error(transparent)]
    Expedition(#[from] ExpeditionError),
    #[error(transparent)]
    History(#[from] HistoryError),
    #[error("output: {0}")]
    Output(#[from] io::Error),
}

// A failed receipt cannot undo the already published file.
fn receipt(out: &mut impl Write, message: &str) {
    if writeln!(out, "{message}").is_err() {
        let _ = writeln!(
            io::stderr().lock(),
            "rules-tool: write committed, but receipt output failed"
        );
    }
}

fn run(cli: Cli, out: &mut impl Write) -> Result<(), ToolError> {
    let append = matches!(&cli.command, Command::HistoryAppend { .. });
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
        Command::HistoryCreate { history, snapshot }
        | Command::HistoryAppend { history, snapshot } => {
            let snapshot = seventh_rules::expedition::load_snapshot(&snapshot, &cli.root)?;
            let result = if append {
                seventh_rules::history::append_snapshot(&history, &snapshot, &cli.root)?
            } else {
                seventh_rules::history::create_history(&history, &snapshot, &cli.root)?
            };
            receipt(
                out,
                &format!("History written: {} snapshots", result.snapshots().len()),
            );
        }
        Command::HistoryReport {
            history,
            output,
            snapshot,
        } => {
            let history = seventh_rules::history::load_history(&history, &cli.root)?;
            seventh_rules::history::export_report(&history, snapshot.as_deref(), &output)?;
            receipt(out, &format!("Report written: {}", output.display()));
        }
    }
    Ok(())
}
fn main() -> ExitCode {
    match run(Cli::parse(), &mut io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(ToolError::Output(e)) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            let message: String = e.to_string().chars().flat_map(|c| {
                if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') {
                    c.escape_default().collect::<Vec<_>>()
                } else {
                    vec![c]
                }
            }).collect();
            let _ = writeln!(io::stderr().lock(), "rules-tool: {message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FailedReceipt;

    impl Write for FailedReceipt {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::new(io::ErrorKind::BrokenPipe, "closed"))
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn committed_writes_succeed_when_receipt_fails() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let dir = tempfile::tempdir().unwrap();
        let history = dir.path().join("history.json");
        let output = dir.path().join("resume.md");
        for command in [
            Command::HistoryCreate {
                history: history.clone(),
                snapshot: root.join("examples/expedition/complete.json"),
            },
            Command::HistoryAppend {
                history: history.clone(),
                snapshot: root.join("examples/expedition/partial.json"),
            },
            Command::HistoryReport {
                history: history.clone(),
                output: output.clone(),
                snapshot: None,
            },
        ] {
            assert!(
                run(
                    Cli {
                        root: root.clone(),
                        command
                    },
                    &mut FailedReceipt
                )
                .is_ok()
            );
        }
        assert_eq!(
            seventh_rules::history::load_history(&history, &root)
                .unwrap()
                .snapshots()
                .len(),
            2
        );
        assert!(output.is_file());
    }
}
