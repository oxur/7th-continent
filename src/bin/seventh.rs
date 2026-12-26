//! Read-only table queries over the checked reference.
use clap::{Parser, Subcommand};
use seventh_rules::query::{
    self, DeckCompositionRequest, DeckRequest, DrawProfile, ExpeditionContext, ExpeditionInput,
    InclusiveRange, ModelOddsRequest, PrintedOddsRequest, QueryError, RuleBook, SuccessModifiers,
    SuccessSymbols, TallyRequest,
};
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
    /// Read an explicit expedition history.
    #[arg(long, global = true, conflicts_with = "snapshot")]
    history: Option<PathBuf>,
    /// Read a standalone expedition snapshot.
    #[arg(long, global = true, conflicts_with_all = ["history", "checkpoint"])]
    snapshot: Option<PathBuf>,
    /// Select an exact history checkpoint ID.
    #[arg(long, global = true)]
    checkpoint: Option<String>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Find a focused ruling or broad rule topic.
    #[command(
        after_help = "Try: rules draw, rules 'hand limit', rules 'permanent event'. Use a topic ID for the broader reference."
    )]
    Rules {
        /// Focused phrase, topic ID, title, alias or words.
        #[arg(required = true, num_args = 1..)]
        query: Vec<String>,
    },
    /// Identify an icon or action picture in its printed frame.
    #[command(
        after_help = "Try: icon cuneiform, icon eat, icon 'gold arrow', icon banner. Informal names are search hints. An uncertain shape may need its frame or a stable ID."
    )]
    Icon {
        /// Symbol ID, name, alias or appearance.
        #[arg(required = true, num_args = 1..)]
        query: Vec<String>,
    },
    /// Show the selected checkpoint's recorded state.
    State {
        /// Show a compact, evidence-aware resume.
        #[arg(long)]
        short: bool,
    },
    /// Find a recorded physical card or numbered reference.
    Card {
        /// Physical ID, three-digit number or recorded title.
        #[arg(required = true, num_args = 1..)]
        query: Vec<String>,
    },
    /// Show recorded board geometry.
    Map,
    /// List recorded destinations or check one terrain route.
    Reachable {
        /// Placement ID, card ID or three-digit number.
        target: Option<String>,
        /// Explicit origin placement, card or number.
        #[arg(long)]
        from: Option<String>,
    },
    /// Count the standard Action pool across table locations.
    #[command(
        after_help = "Count mutually exclusive categories across the whole Action pool. Put Skills with a printed experience cost in exceptional first, then sort common and portrait Skills. Separate matching Clue Curses from general death Curses. Exclude Clues and Adventure items. Use --portrait SLOT=COUNT once per participating character. Omitted categories remain unknown."
    )]
    Deck {
        /// Participating players (1–4).
        #[arg(long)]
        players: u32,
        /// Selected Clues.
        #[arg(long)]
        curses: u32,
        /// Setup mode.
        #[arg(long, default_value = "standard")]
        mode: String,
        /// Action cards in the draw pile.
        #[arg(long)]
        draw: Option<u32>,
        /// Action cards in the discard pile.
        #[arg(long)]
        discard: Option<u32>,
        /// Action cards in all hands.
        #[arg(long)]
        held: Option<u32>,
        /// Individual Action cards in built items.
        #[arg(long)]
        built: Option<u32>,
        /// Temporarily revealed or set-aside Action cards.
        #[arg(long)]
        pending: Option<u32>,
        /// Action cards added to the pool.
        #[arg(long)]
        added: Option<u32>,
        /// Action cards removed from the pool.
        #[arg(long)]
        removed: Option<u32>,
        /// Common initial Skills.
        #[arg(long)]
        common: Option<u32>,
        /// Initial Skills for one participating portrait, using a 1-based slot.
        #[arg(long, value_name = "SLOT=COUNT")]
        portrait: Vec<String>,
        /// Initial Skills for other portraits.
        #[arg(long)]
        other_portraits: Option<u32>,
        /// Curses matching selected Clues.
        #[arg(long)]
        matching_curses: Option<u32>,
        /// General death Curses.
        #[arg(long)]
        general_curses: Option<u32>,
        /// Advanced and other unclassified Action cards.
        #[arg(long)]
        exceptional: Option<u32>,
    },
    /// Look up printed chances or compare an explicit draw profile.
    #[command(
        after_help = "Without --profile, read the printed chart. With --profile, compare single values or inclusive A..B ranges on both axes. Only supplied effects and final cost constraints are applied. Draws assume a shuffled Action Deck without replacement."
    )]
    Odds {
        /// Number of cards drawn, or an inclusive A..B range.
        #[arg(long)]
        cards: String,
        /// Required successes, or an inclusive A..B range with a profile.
        #[arg(long)]
        stars: String,
        /// Explicit joint Action Deck profile JSON.
        #[arg(long)]
        profile: Option<PathBuf>,
        /// Confirmed fixed successes for the model.
        #[arg(long)]
        bonus: Option<u32>,
        /// Confirmed successes per lucky 7 for the model.
        #[arg(long)]
        seven_bonus: Option<u32>,
        /// An effect remains unresolved.
        #[arg(long)]
        unresolved_effect: bool,
        /// Final minimum draw cost.
        #[arg(long)]
        minimum: Option<u32>,
        /// The final cost is locked.
        #[arg(long)]
        locked: bool,
    },
    /// Count revealed successes and spare halves.
    #[command(
        after_help = "Only supplied bonuses count. A lucky 7 is inactive unless a matching effect gives a confirmed benefit. Resolve unknown effects before treating the subtotal as final."
    )]
    Tally {
        /// Full stars.
        #[arg(long, default_value_t = 0)]
        whole: u32,
        /// Left half-stars.
        #[arg(long, default_value_t = 0)]
        left: u32,
        /// Right half-stars.
        #[arg(long, default_value_t = 0)]
        right: u32,
        /// Lucky 7 symbols.
        #[arg(long, default_value_t = 0)]
        sevens: u32,
        /// Confirmed fixed successes.
        #[arg(long, default_value_t = 0)]
        bonus: u32,
        /// Confirmed successes per lucky 7.
        #[arg(long, default_value_t = 0)]
        seven_bonus: u32,
        /// An effect still needs to be resolved.
        #[arg(long)]
        unresolved_effect: bool,
    },
}

fn valid_route_selector(q: &str) -> bool {
    let q = q.trim();
    !q.is_empty()
        && (!q.chars().all(char::is_numeric)
            || (q.len() == 3 && q.bytes().all(|b| b.is_ascii_digit())))
}

fn usage(detail: &str) -> QueryError {
    QueryError::InvalidInput {
        detail: detail.into(),
    }
}

fn axis(s: &str) -> Result<InclusiveRange, QueryError> {
    if s.contains("..") {
        s.parse()
    } else {
        let n = s
            .parse()
            .map_err(|_| usage("use a u32 or inclusive A..B range"))?;
        Ok(InclusiveRange { start: n, end: n })
    }
}

enum OddsInput {
    Single(u32, u32),
    Printed(PrintedOddsRequest),
    Model(ModelOddsRequest),
}

impl std::fmt::Debug for OddsInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("OddsInput")
    }
}

fn run(cli: Cli) -> Result<String, QueryError> {
    let has_selector = cli.history.is_some() || cli.snapshot.is_some() || cli.checkpoint.is_some();
    let stateful = matches!(
        &cli.command,
        Command::State { .. } | Command::Card { .. } | Command::Map | Command::Reachable { .. }
    );
    if has_selector && !stateful {
        return Err(usage(
            "expedition selectors apply only to state, card, map and reachable",
        ));
    }
    if cli
        .history
        .as_ref()
        .is_some_and(|p| p.as_os_str().is_empty())
        || cli
            .snapshot
            .as_ref()
            .is_some_and(|p| p.as_os_str().is_empty())
        || cli.checkpoint.as_ref().is_some_and(|s| s.trim().is_empty())
        || (cli.snapshot.is_some() && (cli.history.is_some() || cli.checkpoint.is_some()))
    {
        return Err(usage("invalid expedition selectors"));
    }
    let odds_request = if let Command::Odds {
        cards,
        stars,
        profile,
        bonus,
        seven_bonus,
        unresolved_effect,
        minimum,
        locked,
    } = &cli.command
    {
        let card_range = axis(cards)?;
        let star_range = axis(stars)?;
        if let Some(path) = profile {
            let cells = (u64::from(card_range.end) - u64::from(card_range.start) + 1)
                * (u64::from(star_range.end) - u64::from(star_range.start) + 1);
            if cells > 4096 {
                return Err(usage("model grid exceeds 4096 cells"));
            }
            if path.as_os_str().is_empty() {
                return Err(usage("profile path must not be empty"));
            }
            let request = ModelOddsRequest {
                profile: DrawProfile::load(path)?,
                cards: card_range,
                stars: star_range,
                modifiers: SuccessModifiers {
                    bonus: bonus.unwrap_or(0),
                    seven_bonus: seven_bonus.unwrap_or(0),
                    unresolved_effect: *unresolved_effect,
                },
                minimum: *minimum,
                locked: *locked,
            };
            request.validate()?;
            Some(OddsInput::Model(request))
        } else {
            if bonus.is_some()
                || seven_bonus.is_some()
                || *unresolved_effect
                || minimum.is_some()
                || *locked
                || stars.contains("..")
            {
                return Err(usage("model options and success ranges require --profile"));
            }
            Some(if cards.contains("..") {
                OddsInput::Printed(PrintedOddsRequest {
                    cards: card_range,
                    stars: star_range.start,
                })
            } else {
                OddsInput::Single(card_range.start, star_range.start)
            })
        }
    } else {
        None
    };
    let tally_request = if let Command::Tally {
        whole,
        left,
        right,
        sevens,
        bonus,
        seven_bonus,
        unresolved_effect,
    } = &cli.command
    {
        let request = TallyRequest {
            symbols: SuccessSymbols {
                whole: *whole,
                left: *left,
                right: *right,
                sevens: *sevens,
            },
            modifiers: SuccessModifiers {
                bonus: *bonus,
                seven_bonus: *seven_bonus,
                unresolved_effect: *unresolved_effect,
            },
        };
        request.validate()?;
        Some(request)
    } else {
        None
    };
    let deck_request = if let Command::Deck {
        players,
        curses,
        mode,
        draw,
        discard,
        held,
        built,
        pending,
        added,
        removed,
        common,
        portrait,
        other_portraits,
        matching_curses,
        general_curses,
        exceptional,
    } = &cli.command
    {
        let composition = if common.is_some()
            || !portrait.is_empty()
            || other_portraits.is_some()
            || matching_curses.is_some()
            || general_curses.is_some()
            || exceptional.is_some()
        {
            let mut c = DeckCompositionRequest::unknown(*players)?;
            c.common = *common;
            c.other_portraits = *other_portraits;
            c.matching_curses = *matching_curses;
            c.general_curses = *general_curses;
            c.exceptional = *exceptional;
            for entry in portrait {
                let (slot, count) = entry
                    .split_once('=')
                    .ok_or_else(|| usage("portrait must be SLOT=COUNT"))?;
                let number = |s: &str| -> Result<u32, QueryError> {
                    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
                        return Err(usage("portrait must use ASCII numbers"));
                    }
                    s.parse().map_err(|_| usage("portrait number is too large"))
                };
                let slot = number(slot)?;
                let count = number(count)?;
                if slot == 0 || slot > *players {
                    return Err(usage("portrait slot must be between 1 and players"));
                }
                let place = &mut c.portraits[(slot - 1) as usize];
                if place.replace(count).is_some() {
                    return Err(usage("duplicate portrait slot"));
                }
            }
            Some(c)
        } else {
            None
        };
        let request = DeckRequest {
            players: *players,
            curses: *curses,
            mode: mode.clone(),
            draw: *draw,
            discard: *discard,
            held: *held,
            built: *built,
            pending: *pending,
            added: *added,
            removed: *removed,
            composition,
        };
        request.validate()?;
        Some(request)
    } else {
        None
    };
    if let Command::Card { query } = &cli.command {
        let q = query.join(" ");
        let q = q.trim();
        if !q.chars().any(char::is_alphanumeric)
            || (q.chars().all(char::is_numeric)
                && !(q.len() == 3 && q.bytes().all(|b| b.is_ascii_digit())))
        {
            return Err(usage("enter a card ID, title or three ASCII digits"));
        }
    }
    if let Command::Reachable { target, from } = &cli.command
        && (target.as_deref().is_some_and(|v| !valid_route_selector(v))
            || from.as_deref().is_some_and(|v| !valid_route_selector(v)))
    {
        return Err(usage("enter a placement ID, card ID or three ASCII digits"));
    }
    let reply = if stateful {
        let input = if let Some(path) = &cli.snapshot {
            ExpeditionInput::Snapshot { path }
        } else if let Some(path) = &cli.history {
            ExpeditionInput::History {
                path,
                checkpoint: cli.checkpoint.as_deref(),
            }
        } else {
            ExpeditionInput::Default {
                checkpoint: cli.checkpoint.as_deref(),
            }
        };
        let context = ExpeditionContext::load(&cli.root, input)?;
        match cli.command {
            Command::State { short: true } => context.state_short(),
            Command::State { short: false } => context.state(),
            Command::Map => context.map(),
            Command::Reachable {
                target: Some(target),
                from,
            } => context.reachable(&target, from.as_deref())?,
            Command::Reachable { target: None, from } => context.reachable_all(from.as_deref())?,
            Command::Card { query } => context.card(&query.join(" "))?,
            _ => unreachable!(),
        }
    } else {
        let book = RuleBook::load(&cli.root)?;
        match cli.command {
            Command::Rules { query } => book.rules(&query.join(" "))?,
            Command::Icon { query } => book.icon(&query.join(" "))?,
            Command::Odds { .. } => match odds_request.expect("validated odds request") {
                OddsInput::Printed(request) => book.printed_odds(&request)?,
                OddsInput::Single(cards, stars) => book.odds(cards, stars),
                OddsInput::Model(request) => book.modelled_odds(&request)?,
            },
            Command::Tally { .. } => {
                book.tally(tally_request.as_ref().expect("validated tally request"))?
            }
            Command::Deck { .. } => {
                book.deck(deck_request.as_ref().expect("validated deck request"))?
            }
            _ => unreachable!(),
        }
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
            let message: String = e.to_string().chars().flat_map(|c| {
                if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') {
                    c.escape_default().collect::<Vec<_>>()
                } else {
                    vec![c]
                }
            }).collect();
            let _ = writeln!(io::stderr().lock(), "seventh: {message}");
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
