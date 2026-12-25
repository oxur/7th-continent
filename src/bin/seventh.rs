//! Read-only table queries over the checked reference.
use clap::{Parser, Subcommand};
use seventh_rules::query::{self, QueryError, RuleBook};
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
    /// Print one versioned JSON reply.
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Find a rule topic.
    Rules {
        /// Topic ID, title, alias or words.
        #[arg(required = true, num_args = 1..)]
        query: Vec<String>,
    },
    /// Identify an icon or action picture.
    Icon {
        /// Symbol ID, name, alias or appearance.
        #[arg(required = true, num_args = 1..)]
        query: Vec<String>,
    },
    /// Look up a printed chance.
    Odds {
        /// Number of cards drawn.
        #[arg(long)]
        cards: u32,
        /// Required successes.
        #[arg(long)]
        stars: u32,
    },
}

fn run(cli: Cli) -> Result<String, QueryError> {
    let book = RuleBook::load(&cli.root)?;
    let reply = match cli.command {
        Command::Rules { query } => book.rules(&query.join(" "))?,
        Command::Icon { query } => book.icon(&query.join(" "))?,
        Command::Odds { cards, stars } => book.odds(cards, stars),
    };
    if cli.json {
        query::render_json(&reply)
    } else {
        Ok(query::render_text(&reply))
    }
}

fn write_reply(out: &mut impl Write, reply: &str) -> io::Result<()> {
    writeln!(out, "{reply}")
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(reply) => match write_reply(&mut io::stdout().lock(), &reply) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
            Err(e) => {
                let _ = writeln!(io::stderr().lock(), "seventh: {e}");
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            let usage = matches!(e, QueryError::InvalidInput { .. });
            let _ = writeln!(io::stderr().lock(), "seventh: {e}");
            if usage {
                ExitCode::from(2)
            } else {
                ExitCode::FAILURE
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Closed;
    impl Write for Closed {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::new(io::ErrorKind::BrokenPipe, "closed"))
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    #[test]
    fn output_preserves_broken_pipe() {
        assert_eq!(
            write_reply(&mut Closed, "reply").unwrap_err().kind(),
            io::ErrorKind::BrokenPipe
        );
    }
}
