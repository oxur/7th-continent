//! Read-only, grounded table queries over the checked public reference.
use crate::{ValidationError, data};
mod deck;
pub use deck::*;
mod focused;
mod symbols;
pub(crate) fn validate_briefs(root: &Path, data: &data::Data) -> Result<(), ValidationError> {
    focused::load(root, data)?;
    symbols::load(root, data).map(|_| ())
}
mod draws;
pub use draws::*;
mod model;
pub use model::*;
mod scoring;
pub use scoring::*;
mod expedition;
pub use expedition::*;
mod map;
pub use map::*;
use serde::Serialize;
use std::{
    collections::BTreeSet,
    fmt, fs, io,
    path::{Path, PathBuf},
};

/// Errors loading or querying the public reference.
#[derive(thiserror::Error)]
#[non_exhaustive]
pub enum QueryError {
    /// Public reference validation failed.
    #[error("reference: {source}")]
    Rules {
        /// Underlying validation error.
        #[source]
        source: ValidationError,
    },
    /// A filesystem operation failed.
    #[error("I/O at {path}: {source}")]
    Io {
        /// Affected path.
        path: PathBuf,
        /// Underlying I/O error.
        #[source]
        source: io::Error,
    },
    /// The query contains no letters or numbers.
    #[error("invalid query: {detail}")]
    InvalidInput {
        /// Description without the original input.
        detail: String,
    },
    /// An explicit or default history could not be validated.
    #[error("invalid or inaccessible expedition history")]
    History {
        /// Underlying private history error.
        #[source]
        source: crate::history::HistoryError,
    },
    /// An explicit snapshot could not be validated.
    #[error("invalid or inaccessible expedition snapshot")]
    Expedition {
        /// Underlying private snapshot error.
        #[source]
        source: crate::expedition::ExpeditionError,
    },
    /// The requested selection cannot be used.
    #[error("invalid expedition selection")]
    Selection {
        /// Non-private description of the selection failure.
        detail: String,
    },
    /// JSON serialization failed.
    #[error("JSON: {source}")]
    Json {
        /// Underlying JSON error.
        #[source]
        source: serde_json::Error,
    },
}

impl fmt::Debug for QueryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "QueryError({self})")
    }
}

/// Operation represented by a reply.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Command {
    /// A topic lookup.
    Rules,
    /// An icon or action-picture lookup.
    Icon,
    /// A printed odds lookup.
    Odds,
    /// A revealed-hand tally.
    Tally,
    /// A standard Action pool count.
    Deck,
    /// A selected checkpoint projection.
    State,
    /// An observed card or reference lookup.
    Card,
    /// A board map.
    Map,
    /// A recorded terrain route.
    Reachable,
}

/// Resolution status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// One answer was found.
    Answered,
    /// No matching record or printed percentage exists.
    Unknown,
    /// Several records match at the same resolution tier.
    Ambiguous,
}

/// Record category of a candidate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CandidateKind {
    /// Rule topic.
    Rule,
    /// Reference icon.
    Icon,
    /// Action picture.
    Action,
    /// Recorded physical card.
    Card,
    /// Recorded board placement.
    Placement,
}

/// An exact citation from the checked source data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SourceRef {
    /// Source identifier.
    pub source_id: String,
    /// One-based PDF page.
    pub pdf_page: u32,
    /// Printed page, when numbered.
    pub printed_page: Option<u32>,
    /// Location on the page.
    pub locator: String,
}

impl From<&data::Reference> for SourceRef {
    fn from(r: &data::Reference) -> Self {
        Self {
            source_id: r.source_id.clone(),
            pdf_page: r.pdf_page,
            printed_page: r.printed_page,
            locator: r.locator.clone(),
        }
    }
}

/// A possible match when a query is ambiguous.
#[derive(Clone, PartialEq, Serialize)]
pub struct Candidate {
    /// Stable record ID.
    pub id: String,
    /// Record category.
    pub kind: CandidateKind,
    /// Human-readable record name.
    pub label: String,
    /// Checkout-relative reference path.
    pub reference_path: String,
    /// Scoped observation for a physical-card candidate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observation: Option<CardObservation>,
    /// Scoped observation for a placement candidate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placement_observation: Option<PlacementObservation>,
}

impl fmt::Debug for Candidate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if matches!(self.kind, CandidateKind::Card | CandidateKind::Placement) {
            f.write_str("Candidate(private)")
        } else {
            f.debug_struct("Candidate")
                .field("id", &self.id)
                .field("kind", &self.kind)
                .field("label", &self.label)
                .field("reference_path", &self.reference_path)
                .finish()
        }
    }
}

/// Shared fields of every answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AnswerDetails {
    /// Stable record ID.
    pub id: String,
    /// Human-readable record name.
    pub label: String,
    /// Concise grounded answer.
    pub summary: String,
    /// Citations supporting the record.
    pub source_refs: Vec<SourceRef>,
    /// Checkout-relative reference path.
    pub reference_path: String,
    /// Optional existing checkout-relative visual files.
    pub visual_routes: Vec<String>,
}

/// A topic brief.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RuleAnswer {
    /// Shared answer fields.
    #[serde(flatten)]
    pub details: AnswerDetails,
    /// Conditions that affect the answer.
    pub conditions: Vec<String>,
    /// Related record IDs.
    pub related_ids: Vec<String>,
}

/// A reference icon and its context.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IconAnswer {
    /// Shared answer fields.
    #[serde(flatten)]
    pub details: AnswerDetails,
    /// Checked visual description.
    pub appearance: String,
    /// Conditions of use.
    pub conditions: Vec<String>,
    /// Common points of confusion.
    pub confusions: Vec<String>,
    /// Related record IDs.
    pub related_ids: Vec<String>,
}

/// A picture identifying an action or a matching effect.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ActionAnswer {
    /// Shared answer fields.
    #[serde(flatten)]
    pub details: AnswerDetails,
    /// Checked visual description, including its frame.
    pub appearance: String,
    /// Context for interpreting the picture.
    pub conditions: Vec<String>,
    /// Related rule IDs.
    pub rule_ids: Vec<String>,
}

/// Availability of a printed odds cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OddsCell {
    /// Printed percentage.
    Printed,
    /// Empty printed cell.
    Blank,
    /// Outside the printed axes.
    OutOfRange,
}

/// A lookup in the printed initial-Skills table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OddsAnswer {
    /// Shared answer fields.
    #[serde(flatten)]
    pub details: AnswerDetails,
    /// Number of cards drawn.
    pub cards: u32,
    /// Required successes.
    pub stars: u32,
    /// Printed percentage, absent for unavailable cells.
    pub percentage: Option<u8>,
    /// Reason a value is available or absent.
    pub cell: OddsCell,
    /// Printed table assumptions.
    pub assumptions: Vec<String>,
    /// Limits of the printed table.
    pub limitations: Vec<String>,
}

/// A typed answer, serialized with a kind tag.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Answer {
    /// Rule topic.
    Rule(RuleAnswer),
    /// Reference icon.
    Icon(IconAnswer),
    /// Action picture.
    Action(ActionAnswer),
    /// Printed odds.
    Odds(OddsAnswer),
    /// Printed odds across a draw range.
    PrintedComparison(Box<PrintedComparison>),
    /// Exact odds conditional on an explicit joint profile.
    ModelledOdds(Box<ModelOddsAnswer>),
    /// A revealed-hand tally.
    Tally(Box<TallyAnswer>),
    /// Action pool count.
    Deck(Box<DeckAnswer>),
    /// Selected checkpoint state.
    State(Box<StateAnswer>),
    /// The same checkpoint payload, presented as a short resume.
    StateSummary(Box<StateAnswer>),
    /// Recorded card or number reference.
    Card(Box<CardAnswer>),
    /// Recorded board geometry.
    Map(Box<MapAnswer>),
    /// Recorded terrain route.
    Reachable(Box<RouteAnswer>),
    /// Recorded terrain destinations and their individual route checks.
    Destinations(Box<DestinationsAnswer>),
}

/// Versioned reply shared by the library and CLI.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Reply {
    /// Wire schema version.
    pub schema_version: u32,
    /// Requested operation.
    pub command: Command,
    /// Resolution status.
    pub status: Status,
    /// Grounded answer, if available.
    pub answer: Option<Answer>,
    /// Sorted alternatives for an ambiguous query.
    pub candidates: Vec<Candidate>,
    /// Explicit limits on resolution.
    pub uncertainties: Vec<String>,
}

/// Checked public reference and presentation records at a runtime root.
pub struct RuleBook {
    root: PathBuf,
    data: data::Data,
    briefs: focused::Briefs,
    symbols: symbols::Symbols,
}

impl fmt::Debug for RuleBook {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RuleBook")
            .field("topics", &self.data.topics.len())
            .field("icons", &self.data.icons.len())
            .field("actions", &self.data.actions.len())
            .finish_non_exhaustive()
    }
}

fn normalize(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

struct Entry<'a> {
    id: &'a str,
    label: &'a str,
    aliases: &'a [String],
    appearance: Option<&'a str>,
    kind: CandidateKind,
    path: String,
}

impl RuleBook {
    /// Load checked public data from an explicit checkout root.
    ///
    /// # Errors
    /// Returns an error for an inaccessible root or invalid public data or briefs.
    pub fn load(root: &Path) -> Result<Self, QueryError> {
        let root = root.canonicalize().map_err(|source| QueryError::Io {
            path: root.to_owned(),
            source,
        })?;
        let data = data::load(&root).map_err(|source| QueryError::Rules { source })?;
        let briefs = focused::load(&root, &data).map_err(|source| QueryError::Rules { source })?;
        let symbols = symbols::load(&root, &data).map_err(|source| QueryError::Rules { source })?;
        Ok(Self {
            root,
            data,
            briefs,
            symbols,
        })
    }

    fn entries(&self, command: Command) -> Vec<Entry<'_>> {
        match command {
            Command::Rules => self
                .data
                .topics
                .iter()
                .map(|r| Entry {
                    id: &r.id,
                    label: &r.title,
                    aliases: &r.aliases,
                    appearance: None,
                    kind: CandidateKind::Rule,
                    path: format!("rules/{}", r.path),
                })
                .collect(),
            Command::Icon => self
                .data
                .icons
                .iter()
                .map(|r| Entry {
                    id: &r.id,
                    label: &r.name,
                    aliases: &r.aliases,
                    appearance: Some(&r.appearance),
                    kind: CandidateKind::Icon,
                    path: "rules/icons.md".into(),
                })
                .chain(self.data.actions.iter().map(|r| Entry {
                    id: &r.id,
                    label: &r.name,
                    aliases: &r.aliases,
                    appearance: Some(&r.appearance),
                    kind: CandidateKind::Action,
                    path: "rules/data/actions.json".into(),
                }))
                .collect(),
            Command::Odds
            | Command::Tally
            | Command::Deck
            | Command::State
            | Command::Card
            | Command::Map
            | Command::Reachable => Vec::new(),
        }
    }

    fn routes(&self, id: &str, refs: &[data::Reference]) -> Vec<String> {
        let safe_dir = |rel: &str| {
            fs::symlink_metadata(self.root.join(rel))
                .is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink())
        };
        if !safe_dir(".local") || !safe_dir(".local/rulebook") {
            return Vec::new();
        }
        let mut routes = Vec::new();
        let mut add = |dir: &str, file: String| {
            if !safe_dir(dir) {
                return;
            }
            let rel = format!("{dir}/{file}");
            if fs::symlink_metadata(self.root.join(&rel))
                .is_ok_and(|m| m.is_file() && !m.file_type().is_symlink())
                && !routes.contains(&rel)
            {
                routes.push(rel);
            }
        };
        if self.data.crops.iter().any(|c| c.id == id) {
            add(".local/rulebook/crops", format!("{id}.png"));
        }
        for r in refs {
            add(
                ".local/rulebook/pages",
                format!("page-{:02}.png", r.pdf_page),
            );
        }
        routes
    }

    fn details(
        &self,
        id: &str,
        label: &str,
        summary: &str,
        path: &str,
        refs: &[data::Reference],
    ) -> AnswerDetails {
        AnswerDetails {
            id: id.into(),
            label: label.into(),
            summary: summary.into(),
            source_refs: refs.iter().map(SourceRef::from).collect(),
            reference_path: path.into(),
            visual_routes: self.routes(
                if id.starts_with("odds.") {
                    "example.printed-odds"
                } else {
                    id
                },
                refs,
            ),
        }
    }

    fn answer(&self, entry: &Entry<'_>) -> Option<Answer> {
        match entry.kind {
            CandidateKind::Card | CandidateKind::Placement => None,
            CandidateKind::Rule => {
                let r = self.data.topics.iter().find(|r| r.id == entry.id)?;
                let b = self.briefs.records.iter().find(|b| b.id == entry.id)?;
                Some(Answer::Rule(RuleAnswer {
                    details: self.details(&r.id, &r.title, &b.summary, &entry.path, &b.source_refs),
                    conditions: b.conditions.clone(),
                    related_ids: r.related_ids.clone(),
                }))
            }
            CandidateKind::Icon => {
                let r = self.data.icons.iter().find(|r| r.id == entry.id)?;
                if let Some(b) = self.symbols.answer(entry.id) {
                    return Some(Answer::Icon(IconAnswer {
                        details: self.details(
                            &r.id,
                            &r.name,
                            &b.summary,
                            &entry.path,
                            &b.source_refs,
                        ),
                        appearance: r.appearance.clone(),
                        conditions: b.conditions.clone(),
                        confusions: Vec::new(),
                        related_ids: r.related_ids.clone(),
                    }));
                }
                Some(Answer::Icon(IconAnswer {
                    details: self.details(&r.id, &r.name, &r.meaning, &entry.path, &r.source_refs),
                    appearance: r.appearance.clone(),
                    conditions: r.conditions.clone(),
                    confusions: r.confusions.clone(),
                    related_ids: r.related_ids.clone(),
                }))
            }
            CandidateKind::Action => {
                let r = self.data.actions.iter().find(|r| r.id == entry.id)?;
                if let Some(b) = self.symbols.answer(entry.id) {
                    return Some(Answer::Action(ActionAnswer {
                        details: self.details(
                            &r.id,
                            &r.name,
                            &b.summary,
                            &entry.path,
                            &b.source_refs,
                        ),
                        appearance: r.appearance.clone(),
                        conditions: b.conditions.clone(),
                        rule_ids: r.rule_ids.clone(),
                    }));
                }
                let appearance = r.appearance.to_lowercase();
                let context = if appearance.contains("brown") {
                    "A matching brown item square supplies an effect. Check the physical item and action."
                } else if appearance.contains("white") {
                    "A white action square offers an action. Check its printed cost, difficulty and prerequisites."
                } else {
                    "Check the physical frame and card text to determine its role."
                };
                Some(Answer::Action(ActionAnswer {
                    details: self.details(
                        &r.id,
                        &r.name,
                        "This picture identifies a symbol in its printed context.",
                        &entry.path,
                        &r.source_refs,
                    ),
                    appearance: r.appearance.clone(),
                    conditions: vec![
                        context.into(),
                        "The picture alone grants no action or effect.".into(),
                    ],
                    rule_ids: r.rule_ids.clone(),
                }))
            }
        }
    }

    fn lookup(&self, command: Command, query: &str) -> Result<Reply, QueryError> {
        if query.chars().any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')) {
            return Err(QueryError::InvalidInput { detail: "control characters are not allowed".into() });
        }
        let q = normalize(query);
        if q.is_empty() {
            return Err(QueryError::InvalidInput {
                detail: "enter at least one letter or number".into(),
            });
        }
        let entries = self.entries(command);
        // A dotted icon/action namespace requests an exact stable ID. Never
        // reinterpret a missing ID as a title, hint, or token query.
        let id_request = command == Command::Icon
            && query.trim().split_once('.').is_some_and(|(prefix, _)| {
                prefix.eq_ignore_ascii_case("icon") || prefix.eq_ignore_ascii_case("action")
            });
        if id_request
            && !entries
                .iter()
                .any(|e| e.id.eq_ignore_ascii_case(query.trim()))
        {
            return Ok(Reply {
                schema_version: 1,
                command,
                status: Status::Unknown,
                answer: None,
                candidates: Vec::new(),
                uncertainties: vec![
                    "No matching reference ID. Use a name or an informal search hint.".into(),
                ],
            });
        }
        if command == Command::Rules
            && !entries
                .iter()
                .any(|e| e.id.eq_ignore_ascii_case(query.trim()) || normalize(e.label) == q)
            && let Some(b) = self.briefs.select(&q)
            && let Some(topic) = self.data.topics.iter().find(|t| t.id == b.topic_id)
        {
            let answer = RuleAnswer {
                details: self.details(
                    &topic.id,
                    &topic.title,
                    &b.summary,
                    &format!("rules/{}", topic.path),
                    &b.source_refs,
                ),
                conditions: b.conditions.clone(),
                related_ids: topic.related_ids.clone(),
            };
            return Ok(Reply {
                schema_version: 1,
                command,
                status: Status::Answered,
                answer: Some(Answer::Rule(answer)),
                candidates: Vec::new(),
                uncertainties: Vec::new(),
            });
        }
        let mut matches: Vec<_> = entries
            .iter()
            .filter(|e| e.id.eq_ignore_ascii_case(query.trim()))
            .collect();
        if matches.is_empty() {
            matches = entries.iter().filter(|e| normalize(e.label) == q).collect();
        }
        if matches.is_empty()
            && command == Command::Icon
            && let Some((b, status)) = self.symbols.select(&q)
        {
            let mut candidates = Vec::new();
            for id in &b.candidate_ids {
                if let Some(e) = entries.iter().find(|e| e.id == id) {
                    candidates.push(Candidate {
                        id: e.id.into(),
                        kind: e.kind,
                        label: e.label.into(),
                        reference_path: e.path.clone(),
                        observation: None,
                        placement_observation: None,
                    });
                }
            }
            let mut uncertainties = b.uncertainties.clone();
            let pages: BTreeSet<_> = b
                .source_refs
                .iter()
                .map(|r| r.printed_page.unwrap_or(r.pdf_page))
                .collect();
            uncertainties.push(format!(
                "Book pp. {} · rules/icons.md",
                pages
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
            if let Some(route) = self.routes("", &b.source_refs).first() {
                uncertainties.push(format!("Visual: {route}"));
            }
            return Ok(Reply {
                schema_version: 1,
                command,
                status,
                answer: None,
                candidates,
                uncertainties,
            });
        }
        if matches.is_empty() {
            matches = entries
                .iter()
                .filter(|e| {
                    normalize(e.label) == q
                        || e.aliases.iter().any(|a| normalize(a) == q)
                        || e.appearance.is_some_and(|a| normalize(a) == q)
                })
                .collect();
        }
        if matches.is_empty() {
            let tokens: Vec<_> = q.split_whitespace().collect();
            matches = entries
                .iter()
                .filter(|e| {
                    let words: BTreeSet<_> = std::iter::once(e.id)
                        .chain(std::iter::once(e.label))
                        .chain(e.aliases.iter().map(String::as_str))
                        .chain(e.appearance)
                        .map(normalize)
                        .collect::<Vec<_>>()
                        .iter()
                        .flat_map(|s| s.split_whitespace())
                        .map(str::to_owned)
                        .collect();
                    tokens.iter().all(|t| words.contains(*t))
                })
                .collect();
        }
        matches.sort_by_key(|e| e.id);
        matches.dedup_by_key(|e| e.id);
        let mut reply = Reply {
            schema_version: 1,
            command,
            status: Status::Unknown,
            answer: None,
            candidates: Vec::new(),
            uncertainties: Vec::new(),
        };
        match matches.as_slice() {
            [] => reply
                .uncertainties
                .push("No matching reference record.".into()),
            [e] => {
                reply.status = Status::Answered;
                reply.answer = self.answer(e);
            }
            _ => {
                reply.status = Status::Ambiguous;
                reply
                    .uncertainties
                    .push("Several records match. Choose a stable ID.".into());
                reply.candidates = matches
                    .into_iter()
                    .map(|e| Candidate {
                        id: e.id.into(),
                        kind: e.kind,
                        label: e.label.into(),
                        reference_path: e.path.clone(),
                        observation: None,
                        placement_observation: None,
                    })
                    .collect();
            }
        }
        Ok(reply)
    }

    /// Resolve a rule topic by ID, name, alias or tokens.
    ///
    /// # Errors
    /// Returns InvalidInput if the query has no alphanumeric characters.
    pub fn rules(&self, q: &str) -> Result<Reply, QueryError> {
        self.lookup(Command::Rules, q)
    }

    /// Resolve an icon or action picture by ID, name, alias, appearance or tokens.
    ///
    /// # Errors
    /// Returns InvalidInput if the query has no alphanumeric characters.
    pub fn icon(&self, q: &str) -> Result<Reply, QueryError> {
        self.lookup(Command::Icon, q)
    }

    /// Read the printed table without interpolation or current-deck calculation.
    pub fn odds(&self, cards: u32, stars: u32) -> Reply {
        let o = &self.data.odds;
        let col = o.drawn_cards.iter().position(|v| *v == cards);
        let row = o.required_successes.iter().position(|v| *v == stars);
        let percentage = row.zip(col).and_then(|(r, c)| o.percentages[r][c]);
        let cell = if row.is_none() || col.is_none() {
            OddsCell::OutOfRange
        } else if percentage.is_none() {
            OddsCell::Blank
        } else {
            OddsCell::Printed
        };
        let summary = match (percentage, cell) {
            (Some(p), _) => {
                format!("For {cards} cards and {stars} successes, the printed chance is {p}%.")
            }
            (_, OddsCell::Blank) => "The printed cell is blank. The chance is unknown.".into(),
            _ => "This combination is outside the printed table. The chance is unknown.".into(),
        };
        Reply {
            schema_version: 1,
            command: Command::Odds,
            status: if percentage.is_some() {
                Status::Answered
            } else {
                Status::Unknown
            },
            answer: Some(Answer::Odds(OddsAnswer {
                details: self.details(
                    &o.id,
                    "Printed odds",
                    &summary,
                    "rules/topics/action-resolution.md#printed-chances",
                    &o.source_refs,
                ),
                cards,
                stars,
                percentage,
                cell,
                assumptions: o.assumptions.clone(),
                limitations: o.limitations.clone(),
            })),
            candidates: Vec::new(),
            uncertainties: if percentage.is_none() {
                vec![summary]
            } else {
                Vec::new()
            },
        }
    }
}

/// Render a concise answer suitable for the table.
pub fn render_text(reply: &Reply) -> String {
    match &reply.answer {
        Some(Answer::ModelledOdds(a)) => return model::render(a),
        Some(Answer::PrintedComparison(a)) => return draws::render(a),
        Some(Answer::Tally(a)) => return scoring::render(a),
        Some(Answer::Deck(a)) => return deck::render(a),
        Some(Answer::State(a)) => return expedition::render_state(a),
        Some(Answer::StateSummary(a)) => return expedition::render_summary(a),
        Some(Answer::Card(a)) => return expedition::render_card(a),
        Some(Answer::Map(a)) => return map::render_map(a),
        Some(Answer::Reachable(a)) => return map::render_route(a),
        Some(Answer::Destinations(a)) => return map::render_destinations(a),
        _ if reply
            .candidates
            .first()
            .is_some_and(|c| c.kind == CandidateKind::Placement) =>
        {
            return map::render_placements(&reply.candidates);
        }
        _ if reply
            .candidates
            .first()
            .is_some_and(|c| c.kind == CandidateKind::Card) =>
        {
            return expedition::render_candidates(&reply.candidates);
        }
        _ => {}
    }
    let mut lines = Vec::new();
    let mut extra: Vec<&str> = Vec::new();
    let details = match reply.answer.as_ref() {
        Some(
            Answer::ModelledOdds(_)
            | Answer::PrintedComparison(_)
            | Answer::Tally(_)
            | Answer::Deck(_)
            | Answer::State(_)
            | Answer::StateSummary(_)
            | Answer::Card(_)
            | Answer::Map(_)
            | Answer::Reachable(_)
            | Answer::Destinations(_),
        ) => {
            unreachable!()
        }
        Some(Answer::Rule(a)) => {
            extra.extend(a.conditions.iter().map(String::as_str));
            Some(&a.details)
        }
        Some(Answer::Icon(a)) => {
            extra.push(&a.appearance);
            extra.extend(a.conditions.iter().map(String::as_str));
            extra.extend(a.confusions.iter().map(String::as_str));
            Some(&a.details)
        }
        Some(Answer::Action(a)) => {
            extra.push(&a.appearance);
            extra.extend(a.conditions.iter().map(String::as_str));
            Some(&a.details)
        }
        Some(Answer::Odds(a)) => {
            extra.extend(
                a.assumptions
                    .iter()
                    .chain(&a.limitations)
                    .map(String::as_str),
            );
            Some(&a.details)
        }
        None => None,
    };
    if let Some(d) = details {
        lines.push(format!("{} — {}", d.label, d.summary));
        lines.extend(extra.into_iter().map(|s| format!("- {s}")));
        let pages: BTreeSet<_> = d
            .source_refs
            .iter()
            .filter_map(|r| r.printed_page)
            .collect();
        let pages = pages
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!("Book pp. {pages} · {}", d.reference_path));
        if let Some(route) = d.visual_routes.first() {
            lines.push(format!("Visual: {route}"));
        }
    }
    if reply.command == Command::Icon && reply.answer.is_none() {
        lines.extend(reply.uncertainties.iter().cloned());
    }
    for c in &reply.candidates {
        lines.push(format!("- {} · {} · {}", c.id, c.label, c.reference_path));
    }
    for u in &reply.uncertainties {
        if !lines.iter().any(|l| l.contains(u)) {
            lines.push(u.clone());
        }
    }
    lines.join("\n")
}

/// Serialize one versioned JSON object without a trailing newline.
///
/// # Errors
/// Returns a serialization error if the reply cannot be encoded.
pub fn render_json(reply: &Reply) -> Result<String, QueryError> {
    serde_json::to_string(reply).map_err(|source| QueryError::Json { source })
}

/// Load a checked public reference from an explicit checkout root.
///
/// # Errors
/// Returns an error for an inaccessible root or invalid public data or briefs.
pub fn load(root: &Path) -> Result<RuleBook, QueryError> {
    RuleBook::load(root)
}
