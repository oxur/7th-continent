//! Checkpoint-scoped views of validated expedition observations.
use super::{
    Answer, AnswerDetails, Candidate, CandidateKind, Command, QueryError, Reply, SourceRef, Status,
    normalize,
};
use crate::{data, expedition::*, history, resume};
use serde::Serialize;
use std::{collections::HashSet, fmt, fs, io, path::Path};

/// Select a history or standalone snapshot without opening any provenance paths.
#[derive(Clone, Copy)]
pub enum ExpeditionInput<'a> {
    /// Use the root's expedition/history.json if present.
    Default {
        /// Exact checkpoint ID, or the latest entry.
        checkpoint: Option<&'a str>,
    },
    /// Read an explicit history, selecting an exact ID or the latest entry.
    History {
        /// Explicit history path, relative to the working directory.
        path: &'a Path,
        /// Exact checkpoint ID, or the latest entry.
        checkpoint: Option<&'a str>,
    },
    /// Read a standalone snapshot with no historical context.
    Snapshot {
        /// Explicit snapshot path, relative to the working directory.
        path: &'a Path,
    },
}

impl fmt::Debug for ExpeditionInput<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExpeditionInput")
    }
}

/// How a checkpoint was selected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InputKind {
    /// A history entry.
    History,
    /// A standalone snapshot.
    Snapshot,
}

/// Identity and reported type of the selected checkpoint.
#[derive(Clone, PartialEq, Serialize)]
pub struct Selection {
    /// Input kind.
    pub input_kind: InputKind,
    /// Snapshot identity.
    pub snapshot_id: EntityId,
    /// Recorded session date.
    pub session_date: String,
    /// Reported checkpoint type.
    pub checkpoint: Knowledge<Checkpoint>,
}

/// Terrain placement identity without a map projection.
#[derive(Clone, PartialEq, Serialize)]
pub struct TerrainLocation {
    /// Placement identity.
    pub placement_id: EntityId,
    /// Physical card identity.
    pub card_id: EntityId,
    /// Placement provenance.
    pub evidence: Evidence,
}

/// An unresolved question in an earlier checkpoint's own namespace.
#[derive(Clone, PartialEq, Serialize)]
pub struct HistoricalObservation {
    /// Earlier checkpoint.
    pub selection: Selection,
    /// Earlier unresolved decision.
    pub decision: Decision,
    /// Cards referenced by that decision at that checkpoint.
    pub cards: Vec<Card>,
    /// Sources from that checkpoint only.
    pub sources: Vec<Source>,
}

/// Read-only projection of the selected checkpoint.
#[derive(Clone, PartialEq, Serialize)]
pub struct StateView {
    /// Snapshot provenance.
    pub evidence: Evidence,
    /// Recorded figures and their coverage.
    pub figures: ObservedSet<Figure>,
    /// Recorded terrain placements.
    pub locations: Vec<TerrainLocation>,
    /// Players and their recorded holdings.
    pub players: Vec<Player>,
    /// Shared cards.
    pub shared: Shared,
    /// Six distinct piles.
    pub piles: Piles,
    /// Current decisions.
    pub decisions: Vec<Decision>,
    /// Only referenced card definitions.
    pub cards: Vec<Card>,
    /// Sources for the current projection.
    pub sources: Vec<Source>,
    /// Earlier unresolved observations, kept separate from current decisions.
    pub historical_unresolved: Vec<HistoricalObservation>,
}

/// A checkpoint state answer.
#[derive(Clone, PartialEq, Serialize)]
pub struct StateAnswer {
    /// Shared answer metadata and book context.
    #[serde(flatten)]
    pub details: AnswerDetails,
    /// Selected checkpoint, if any.
    pub selection: Option<Selection>,
    /// Current projection, if any.
    pub state: Option<StateView>,
    #[serde(skip)]
    short_lines: Option<Vec<String>>,
    #[serde(skip)]
    decision_contexts: Vec<String>,
}

/// How the card query was interpreted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CardQueryKind {
    /// Physical identity.
    Id,
    /// Exact printed three-digit number.
    Number,
    /// Normalized recorded title.
    Title,
}

/// A trimmed query with its interpretation.
#[derive(Clone, PartialEq, Serialize)]
pub struct CardQuery {
    /// Query interpretation.
    pub kind: CardQueryKind,
    /// Original trimmed value, including leading zeros.
    pub value: String,
}

/// Result of searching the selected checkpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CardMatchKind {
    /// At least one physical record matched.
    Observed,
    /// Only a typed number reference matched.
    ReferenceOnly,
    /// No matching recorded identity or typed reference.
    Unobserved,
    /// No expedition was selected.
    NoExpedition,
}

/// Certainty of the matched field, independent of other card metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchCertainty {
    /// The identity or matching field is asserted.
    Known,
    /// The match is an unresolved alternative.
    Conflicted,
}

/// Distinct pile names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PileName {
    /// Action Deck.
    ActionDeck,
    /// Action discard.
    Discard,
    /// Past.
    Past,
    /// Banished cards.
    Banished,
    /// Adventure Deck.
    AdventureDeck,
    /// Exploration Deck.
    ExplorationDeck,
}

/// A recorded location, preserving its coverage and provenance.
#[derive(Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CardLocation {
    /// A board placement.
    Board {
        /// Placement record.
        placement: Placement,
    },
    /// A character slot or its conflicted alternative.
    Character {
        /// Player identity.
        player_id: EntityId,
        /// Whether this slot is asserted.
        certainty: MatchCertainty,
        /// Player or alternative provenance.
        evidence: Evidence,
    },
    /// A recorded hand.
    Hand {
        /// Player identity.
        player_id: EntityId,
        /// Hand coverage.
        completeness: Completeness,
        /// Player provenance.
        evidence: Evidence,
    },
    /// A built item group.
    Inventory {
        /// Player identity.
        player_id: EntityId,
        /// Complete recorded group, including top and durability.
        group: ItemGroup,
    },
    /// Shared material.
    Shared {
        /// Shared collection coverage.
        completeness: Completeness,
        /// Shared provenance.
        evidence: Evidence,
    },
    /// A recorded pile.
    Pile {
        /// Physical destination.
        name: PileName,
        /// Recorded coverage.
        completeness: Completeness,
        /// Recorded count.
        count: Knowledge<u32>,
        /// Recorded orientation.
        face: Knowledge<Face>,
        /// Pile provenance.
        evidence: Evidence,
    },
}

/// A physical card matched in one checkpoint.
#[derive(Clone, PartialEq, Serialize)]
pub struct CardObservation {
    /// Checkpoint namespace.
    pub selection: Selection,
    /// Recorded physical identity and metadata.
    pub card: Card,
    /// Certainty of the matched field.
    pub match_certainty: MatchCertainty,
    /// Partial location projection, or unknown when none was recorded.
    pub locations: ObservedSet<CardLocation>,
    /// Sources referenced by this observation.
    pub sources: Vec<Source>,
    /// Typed references to the queried number, including for ambiguous candidates.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub references: Vec<ReferenceObservation>,
    /// Decisions linked to this physical card or an event attached to this terrain.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub related_decisions: Vec<Decision>,
    /// Actual figure observations for a recorded terrain placement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub figure_context: Option<super::map::FigureContext>,
    #[serde(skip)]
    figure_text: Vec<String>,
    #[serde(skip)]
    related_text: Vec<String>,
}

/// A typed number reference in a current decision.
#[derive(Clone, PartialEq, Serialize)]
pub struct ReferenceObservation {
    /// Decision identity.
    pub decision_id: EntityId,
    /// Decision category.
    pub decision_kind: DecisionKind,
    /// Recorded decision text.
    pub decision_text: String,
    /// Exact printed number.
    pub number: PrintedNumber,
    /// Role of the number.
    pub role: NumberRole,
    /// Decision provenance.
    pub evidence: Evidence,
}

/// A card lookup result, including references that do not identify a card.
#[derive(Clone, PartialEq, Serialize)]
pub struct CardAnswer {
    /// Shared answer metadata and book context.
    #[serde(flatten)]
    pub details: AnswerDetails,
    /// Selected checkpoint, if any.
    pub selection: Option<Selection>,
    /// Interpreted query.
    pub lookup: CardQuery,
    /// Nature of the match.
    pub match_kind: CardMatchKind,
    /// Unique observed match, when available.
    pub observation: Option<CardObservation>,
    /// Matching typed current number references.
    pub references: Vec<ReferenceObservation>,
    /// Sources for the references and selected checkpoint.
    pub sources: Vec<Source>,
}

macro_rules! redacted_debug {
    ($($t:ty),+ $(,)?) => {$(
        impl std::fmt::Debug for $t {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(stringify!($t))
            }
        }
    )+};
}
pub(super) use redacted_debug;
redacted_debug!(
    Selection,
    TerrainLocation,
    HistoricalObservation,
    StateView,
    StateAnswer,
    CardQuery,
    CardLocation,
    CardObservation,
    ReferenceObservation,
    CardAnswer
);

type HistorySelection = (Option<SnapshotData>, Vec<SnapshotData>, Option<InputKind>);

/// Validated selected data and only its earlier history.
pub struct ExpeditionContext {
    selected: Option<SnapshotData>,
    prior: Vec<SnapshotData>,
    kind: Option<InputKind>,
    state_refs: Vec<SourceRef>,
    card_refs: Vec<SourceRef>,
    movement_refs: Vec<SourceRef>,
}

impl fmt::Debug for ExpeditionContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ExpeditionContext")
            .field("selected", &self.selected.is_some())
            .field("prior_count", &self.prior.len())
            .finish_non_exhaustive()
    }
}

fn selection(s: &SnapshotData, kind: InputKind) -> Selection {
    Selection {
        input_kind: kind,
        snapshot_id: s.snapshot_id.clone(),
        session_date: s.session_date.clone(),
        checkpoint: s.checkpoint.clone(),
    }
}

fn check_file(path: &Path, kind: InputKind) -> Result<(), QueryError> {
    let m = fs::symlink_metadata(path).map_err(|source| match kind {
        InputKind::History => QueryError::History {
            source: history::HistoryError::Io {
                path: path.to_owned(),
                source,
            },
        },
        InputKind::Snapshot => QueryError::Expedition {
            source: ExpeditionError::Io {
                path: path.to_owned(),
                source,
            },
        },
    })?;
    if !m.file_type().is_file() {
        return Err(QueryError::Selection {
            detail: "input must be a regular file".into(),
        });
    }
    Ok(())
}

impl ExpeditionContext {
    /// Load a validated checkpoint from the specified input and public rules root.
    ///
    /// # Errors
    /// Returns an error for invalid public data, unsafe or invalid input, or a missing selection.
    pub fn load(root: &Path, input: ExpeditionInput<'_>) -> Result<Self, QueryError> {
        let invalid_selector = match input {
            ExpeditionInput::Default { checkpoint } => {
                checkpoint.is_some_and(|c| c.trim().is_empty())
            }
            ExpeditionInput::History { path, checkpoint } => {
                path.as_os_str().is_empty() || checkpoint.is_some_and(|c| c.trim().is_empty())
            }
            ExpeditionInput::Snapshot { path } => path.as_os_str().is_empty(),
        };
        if invalid_selector {
            return Err(QueryError::InvalidInput {
                detail: "empty expedition selector".into(),
            });
        }
        let root = root.canonicalize().map_err(|source| QueryError::Io {
            path: root.to_owned(),
            source,
        })?;
        let public = data::load(&root).map_err(|source| QueryError::Rules { source })?;
        let refs = |id: &str| {
            public
                .topics
                .iter()
                .find(|t| t.id == id)
                .map(|t| {
                    t.source_refs
                        .iter()
                        .map(SourceRef::from)
                        .collect::<Vec<_>>()
                })
                .ok_or_else(|| QueryError::Selection {
                    detail: "missing public rule context".into(),
                })
        };
        let state_refs = refs("rule.saving-and-endings")?;
        let movement_refs = refs("rule.exploration-and-movement")?;
        let mut card_refs = refs("rule.consequences")?;
        card_refs.extend(movement_refs.clone());
        let (selected, prior, kind) = match input {
            ExpeditionInput::Snapshot { path } => {
                check_file(path, InputKind::Snapshot)?;
                let s = load_snapshot(path, &root)
                    .map_err(|source| QueryError::Expedition { source })?;
                (
                    Some(s.data().clone()),
                    Vec::new(),
                    Some(InputKind::Snapshot),
                )
            }
            ExpeditionInput::Default { checkpoint } => {
                let dir = root.join("expedition");
                match fs::symlink_metadata(&dir) {
                    Ok(m) if m.file_type().is_dir() => {}
                    Ok(_) => {
                        return Err(QueryError::Selection {
                            detail: "unsafe default directory".into(),
                        });
                    }
                    Err(e) if e.kind() == io::ErrorKind::NotFound && checkpoint.is_none() => {
                        return Ok(Self {
                            selected: None,
                            prior: Vec::new(),
                            kind: None,
                            state_refs,
                            card_refs,
                            movement_refs,
                        });
                    }
                    Err(e) => {
                        return Err(QueryError::History {
                            source: history::HistoryError::Io {
                                path: dir,
                                source: e,
                            },
                        });
                    }
                }
                let path = dir.join("history.json");
                match fs::symlink_metadata(&path) {
                    Err(e) if e.kind() == io::ErrorKind::NotFound && checkpoint.is_none() => {
                        return Ok(Self {
                            selected: None,
                            prior: Vec::new(),
                            kind: None,
                            state_refs,
                            card_refs,
                            movement_refs,
                        });
                    }
                    _ => {}
                }
                Self::history(&path, checkpoint, &root)?
            }
            ExpeditionInput::History { path, checkpoint } => {
                Self::history(path, checkpoint, &root)?
            }
        };
        Ok(Self {
            selected,
            prior,
            kind,
            state_refs,
            card_refs,
            movement_refs,
        })
    }

    fn history(
        path: &Path,
        checkpoint: Option<&str>,
        root: &Path,
    ) -> Result<HistorySelection, QueryError> {
        check_file(path, InputKind::History)?;
        let h =
            history::load_history(path, root).map_err(|source| QueryError::History { source })?;
        let selected = h
            .select(checkpoint)
            .map_err(|source| QueryError::History { source })?;
        let index = h
            .snapshots()
            .iter()
            .position(|s| s.snapshot_id == selected.snapshot_id)
            .ok_or_else(|| QueryError::Selection {
                detail: "checkpoint unavailable".into(),
            })?;
        Ok((
            Some(selected.clone()),
            h.snapshots()[..index].to_vec(),
            Some(InputKind::History),
        ))
    }

    /// Borrow the selected validated snapshot, if one exists.
    pub fn selected(&self) -> Option<&SnapshotData> {
        self.selected.as_ref()
    }

    pub(super) fn movement_refs(&self) -> &[SourceRef] {
        &self.movement_refs
    }

    pub(super) fn selection(&self, s: &SnapshotData) -> Selection {
        selection(s, self.kind.unwrap_or(InputKind::Snapshot))
    }

    /// Project the current checkpoint and prior unresolved observations.
    pub fn state(&self) -> Reply {
        let state = self.selected.as_ref().map(|s| {
            let locations = s
                .board
                .placements
                .items
                .iter()
                .filter(|p| p.kind == PlacementKind::Terrain)
                .map(|p| TerrainLocation {
                    placement_id: p.id.clone(),
                    card_id: p.card_id.clone(),
                    evidence: p.evidence.clone(),
                })
                .collect::<Vec<_>>();
            let mut ids = HashSet::new();
            for p in &locations {
                ids.insert(p.card_id.clone());
            }
            for p in &s.players {
                knowledge_ids(&p.character_card, &mut ids);
                ids.extend(p.hand.items.iter().cloned());
                for g in &p.inventory.items {
                    ids.extend(g.cards.items.iter().cloned());
                    knowledge_ids(&g.top_card, &mut ids);
                }
            }
            ids.extend(s.shared.cards.items.iter().cloned());
            for (_, p) in piles(&s.piles) {
                ids.extend(p.cards.items.iter().cloned());
            }
            for d in &s.decisions {
                ids.extend(d.card_ids.iter().cloned());
            }
            let cards = cards_for(s, &ids);
            let mut used = HashSet::new();
            evidence_sources(&s.evidence, &mut used);
            knowledge_sources(&s.checkpoint, &mut used);
            for f in &s.board.figures.items {
                evidence_sources(&f.evidence, &mut used);
                knowledge_sources(&f.terrain_id, &mut used);
            }
            for l in &locations {
                evidence_sources(&l.evidence, &mut used);
            }
            for p in &s.players {
                player_sources(p, &mut used);
            }
            evidence_sources(&s.shared.evidence, &mut used);
            for (_, p) in piles(&s.piles) {
                pile_sources(p, &mut used);
            }
            for d in &s.decisions {
                evidence_sources(&d.evidence, &mut used);
            }
            for c in &cards {
                card_sources(c, &mut used);
            }
            let mut historical_unresolved = Vec::new();
            for (prior, d) in resume::prior_unresolved(&self.prior) {
                let ids = d.card_ids.iter().cloned().collect();
                let cards = cards_for(prior, &ids);
                let mut used = HashSet::new();
                knowledge_sources(&prior.checkpoint, &mut used);
                evidence_sources(&d.evidence, &mut used);
                for c in &cards {
                    card_sources(c, &mut used);
                }
                historical_unresolved.push(HistoricalObservation {
                    selection: selection(prior, InputKind::History),
                    decision: d.clone(),
                    cards,
                    sources: sources_for(prior, &used),
                });
            }
            StateView {
                evidence: s.evidence.clone(),
                figures: s.board.figures.clone(),
                locations,
                players: s.players.clone(),
                shared: s.shared.clone(),
                piles: s.piles.clone(),
                decisions: s.decisions.clone(),
                cards,
                sources: sources_for(s, &used),
                historical_unresolved,
            }
        });
        let selection = self.selected.as_ref().map(|s| self.selection(s));
        let status = if state.is_some() {
            Status::Answered
        } else {
            Status::Unknown
        };
        Reply {
            schema_version: 1,
            command: Command::State,
            status,
            answer: Some(Answer::State(Box::new(StateAnswer {
                details: self.details(
                    "query.state",
                    "Checkpoint state",
                    if state.is_some() {
                        "Recorded checkpoint state."
                    } else {
                        "No expedition history is available."
                    },
                    &self.state_refs,
                    "docs/expedition-format.md",
                ),
                selection,
                state,
                short_lines: None,
                decision_contexts: self
                    .selected
                    .as_ref()
                    .map(|s| {
                        s.decisions
                            .iter()
                            .map(|d| resume::decision_context(s, d, literal))
                            .collect()
                    })
                    .unwrap_or_default(),
            }))),
            candidates: Vec::new(),
            uncertainties: if status == Status::Unknown {
                vec!["No default history is available.".into()]
            } else {
                Vec::new()
            },
        }
    }

    /// Present the selected checkpoint as a short resume with the full state in JSON.
    pub fn state_short(&self) -> Reply {
        let mut reply = self.state();
        if let Some(Answer::State(mut answer)) = reply.answer.take() {
            answer.short_lines = self
                .selected
                .as_ref()
                .map(|s| resume::overview(s, &self.prior, literal, true));
            reply.answer = Some(Answer::StateSummary(answer));
        }
        reply
    }

    pub(super) fn details(
        &self,
        id: &str,
        label: &str,
        summary: &str,
        refs: &[SourceRef],
        path: &str,
    ) -> AnswerDetails {
        AnswerDetails {
            id: id.into(),
            label: label.into(),
            summary: summary.into(),
            source_refs: refs.to_vec(),
            reference_path: path.into(),
            visual_routes: Vec::new(),
        }
    }

    /// Resolve a physical ID, exact three-digit reference or normalized title.
    ///
    /// # Errors
    /// Returns InvalidInput for an empty query or an invalid numeric form.
    pub fn card(&self, q: &str) -> Result<Reply, QueryError> {
        let q = q.trim();
        if normalize(q).is_empty()
            || (q.chars().all(char::is_numeric)
                && !(q.len() == 3 && q.bytes().all(|b| b.is_ascii_digit())))
        {
            return Err(QueryError::InvalidInput {
                detail: "enter a card ID, title or three ASCII digits".into(),
            });
        }
        let s = self.selected.as_ref();
        let id_match = s.and_then(|s| s.cards.iter().find(|c| c.id.0.eq_ignore_ascii_case(q)));
        let kind = if id_match.is_some() {
            CardQueryKind::Id
        } else if q.bytes().all(|b| b.is_ascii_digit()) && q.len() == 3 {
            CardQueryKind::Number
        } else {
            CardQueryKind::Title
        };
        let lookup = CardQuery {
            kind,
            value: q.into(),
        };
        let mut matches = Vec::new();
        let mut references = Vec::new();
        if let Some(s) = s {
            for c in &s.cards {
                let certainty = match kind {
                    CardQueryKind::Id => {
                        (c.id.0.eq_ignore_ascii_case(q)).then_some(MatchCertainty::Known)
                    }
                    CardQueryKind::Number => matches_knowledge(&c.printed_number, |n| n.0 == q),
                    CardQueryKind::Title => {
                        matches_knowledge(&c.title, |t| normalize(t) == normalize(q))
                    }
                };
                if let Some(certainty) = certainty {
                    matches.push(self.observe(s, c, certainty));
                }
            }
            if kind == CardQueryKind::Number {
                for d in &s.decisions {
                    for n in &d.number_refs {
                        if n.number.0 == q {
                            references.push(ReferenceObservation {
                                decision_id: d.id.clone(),
                                decision_kind: d.kind,
                                decision_text: d.text.clone(),
                                number: n.number.clone(),
                                role: n.role,
                                evidence: d.evidence.clone(),
                            });
                        }
                    }
                }
            }
        }
        if let Some(s) = s {
            for o in &mut matches {
                o.references = references.clone();
                let mut used: HashSet<_> = o.sources.iter().map(|r| r.id.clone()).collect();
                for r in &references {
                    evidence_sources(&r.evidence, &mut used);
                }
                o.sources = sources_for(s, &used);
            }
        }
        matches.sort_by(|a, b| a.card.id.0.cmp(&b.card.id.0));
        let selection = s.map(|s| self.selection(s));
        if matches.len() > 1 {
            return Ok(Reply {
                schema_version: 1,
                command: Command::Card,
                status: Status::Ambiguous,
                answer: None,
                candidates: matches
                    .into_iter()
                    .map(|o| Candidate {
                        id: o.card.id.0.clone(),
                        kind: CandidateKind::Card,
                        label: known_title(&o.card).unwrap_or_else(|| o.card.id.0.clone()),
                        reference_path: "docs/expedition-format.md".into(),
                        observation: Some(o),
                        placement_observation: None,
                    })
                    .collect(),
                uncertainties: vec!["Several physical records match. Choose a card ID.".into()],
            });
        }
        let observation = matches.pop();
        let match_kind = if observation.is_some() {
            CardMatchKind::Observed
        } else if !references.is_empty() {
            CardMatchKind::ReferenceOnly
        } else if s.is_some() {
            CardMatchKind::Unobserved
        } else {
            CardMatchKind::NoExpedition
        };
        let mut used = HashSet::new();
        if let Some(s) = s {
            knowledge_sources(&s.checkpoint, &mut used);
        }
        for r in &references {
            evidence_sources(&r.evidence, &mut used);
        }
        if let Some(o) = &observation {
            for source in &o.sources {
                used.insert(source.id.clone());
            }
        }
        let sources = s.map(|s| sources_for(s, &used)).unwrap_or_default();
        let summary = match match_kind {
            CardMatchKind::Observed => "A recorded physical card matches.",
            CardMatchKind::ReferenceOnly => {
                "Only a numbered reference is recorded. The physical card is unknown."
            }
            CardMatchKind::Unobserved => {
                "No matching physical card or typed reference is recorded."
            }
            CardMatchKind::NoExpedition => "No expedition history is available.",
        };
        let status = if observation.is_some() {
            Status::Answered
        } else {
            Status::Unknown
        };
        Ok(Reply {
            schema_version: 1,
            command: Command::Card,
            status,
            answer: Some(Answer::Card(Box::new(CardAnswer {
                details: self.details(
                    "query.card",
                    "Card lookup",
                    summary,
                    &self.card_refs,
                    "docs/expedition-format.md",
                ),
                selection,
                lookup,
                match_kind,
                observation,
                references,
                sources,
            }))),
            candidates: Vec::new(),
            uncertainties: if status == Status::Unknown {
                vec![summary.into()]
            } else {
                Vec::new()
            },
        })
    }

    fn observe(&self, s: &SnapshotData, c: &Card, certainty: MatchCertainty) -> CardObservation {
        let mut locations = Vec::new();
        for p in &s.board.placements.items {
            if p.card_id == c.id {
                locations.push(CardLocation::Board {
                    placement: p.clone(),
                });
            }
        }
        for p in &s.players {
            if let Some(certainty) = matches_knowledge(&p.character_card, |id| *id == c.id) {
                let evidence = match &p.character_card {
                    Knowledge::Conflicted { alternatives, .. } => alternatives
                        .iter()
                        .find(|a| a.value == c.id)
                        .map(|a| a.evidence.clone())
                        .unwrap_or_else(|| p.evidence.clone()),
                    _ => p.evidence.clone(),
                };
                locations.push(CardLocation::Character {
                    player_id: p.id.clone(),
                    certainty,
                    evidence,
                });
            }
            if p.hand.items.contains(&c.id) {
                locations.push(CardLocation::Hand {
                    player_id: p.id.clone(),
                    completeness: p.hand.completeness,
                    evidence: p.evidence.clone(),
                });
            }
            for g in &p.inventory.items {
                if g.cards.items.contains(&c.id)
                    || matches_knowledge(&g.top_card, |id| *id == c.id).is_some()
                {
                    locations.push(CardLocation::Inventory {
                        player_id: p.id.clone(),
                        group: g.clone(),
                    });
                }
            }
        }
        if s.shared.cards.items.contains(&c.id) {
            locations.push(CardLocation::Shared {
                completeness: s.shared.cards.completeness,
                evidence: s.shared.evidence.clone(),
            });
        }
        for (name, p) in piles(&s.piles) {
            if p.cards.items.contains(&c.id) {
                locations.push(CardLocation::Pile {
                    name,
                    completeness: p.cards.completeness,
                    count: p.count.clone(),
                    face: p.face.clone(),
                    evidence: p.evidence.clone(),
                });
            }
        }
        let completeness = if locations.is_empty() {
            Completeness::Unknown
        } else {
            Completeness::Partial
        };
        let mut used = HashSet::new();
        knowledge_sources(&s.checkpoint, &mut used);
        card_sources(c, &mut used);
        for l in &locations {
            location_sources(l, &mut used);
        }
        let related_decisions = resume::related(s, &c.id);
        let related_text = related_decisions
            .iter()
            .map(|d| {
                let context = resume::decision_context(s, d, literal);
                format!(
                    "{:?} · {} · {} · {} [{}]",
                    d.kind,
                    literal(&d.text),
                    context,
                    literal(&d.id.0),
                    evidence(&d.evidence)
                )
            })
            .collect();
        for d in &related_decisions {
            evidence_sources(&d.evidence, &mut used);
            let deps = resume::decision_dependencies(s, d);
            for e in deps.evidence {
                evidence_sources(e, &mut used);
            }
            for k in deps.attachments {
                knowledge_sources(k, &mut used);
            }
            for id in deps.cards {
                if let Some(c) = s.cards.iter().find(|c| c.id == *id) {
                    card_sources(c, &mut used);
                }
            }
        }
        let terrain = s
            .board
            .placements
            .items
            .iter()
            .find(|p| p.kind == PlacementKind::Terrain && p.card_id == c.id);
        let figure_context = terrain.map(|_| super::map::figure_context(s));
        let figure_text = terrain
            .map(|p| resume::figure_lines(s, Some(&p.id), literal))
            .unwrap_or_default();
        if terrain.is_some() {
            super::map::figure_sources(s, &mut used);
        }
        CardObservation {
            selection: self.selection(s),
            card: c.clone(),
            match_certainty: certainty,
            locations: ObservedSet {
                completeness,
                items: locations,
            },
            sources: sources_for(s, &used),
            references: Vec::new(),
            related_decisions,
            related_text,
            figure_context,
            figure_text,
        }
    }
}

fn knowledge_ids(k: &Knowledge<EntityId>, ids: &mut HashSet<EntityId>) {
    match k {
        Knowledge::Known { value } => {
            ids.insert(value.clone());
        }
        Knowledge::Conflicted { alternatives, .. } => {
            ids.extend(alternatives.iter().map(|a| a.value.clone()));
        }
        _ => {}
    }
}

fn matches_knowledge<T>(k: &Knowledge<T>, matches: impl Fn(&T) -> bool) -> Option<MatchCertainty> {
    match k {
        Knowledge::Known { value } if matches(value) => Some(MatchCertainty::Known),
        Knowledge::Conflicted { alternatives, .. }
            if alternatives.iter().any(|a| matches(&a.value)) =>
        {
            Some(MatchCertainty::Conflicted)
        }
        _ => None,
    }
}

fn known_title(c: &Card) -> Option<String> {
    match &c.title {
        Knowledge::Known { value } => Some(value.clone()),
        _ => None,
    }
}

fn cards_for(s: &SnapshotData, ids: &HashSet<EntityId>) -> Vec<Card> {
    s.cards
        .iter()
        .filter(|c| ids.contains(&c.id))
        .cloned()
        .collect()
}

fn sources_for(s: &SnapshotData, ids: &HashSet<EntityId>) -> Vec<Source> {
    s.sources
        .iter()
        .filter(|r| ids.contains(&r.id))
        .cloned()
        .collect()
}

pub(super) fn evidence_sources(e: &Evidence, ids: &mut HashSet<EntityId>) {
    ids.extend(e.source_refs.iter().map(|r| r.source_id.clone()));
}

pub(super) fn knowledge_sources<T>(k: &Knowledge<T>, ids: &mut HashSet<EntityId>) {
    if let Knowledge::Conflicted { alternatives, .. } = k {
        for a in alternatives {
            evidence_sources(&a.evidence, ids);
        }
    }
}

pub(super) fn card_sources(c: &Card, ids: &mut HashSet<EntityId>) {
    evidence_sources(&c.evidence, ids);
    knowledge_sources(&c.kind, ids);
    knowledge_sources(&c.printed_number, ids);
    knowledge_sources(&c.variant, ids);
    knowledge_sources(&c.area, ids);
    knowledge_sources(&c.title, ids);
}

fn group_sources(g: &ItemGroup, ids: &mut HashSet<EntityId>) {
    evidence_sources(&g.evidence, ids);
    knowledge_sources(&g.top_card, ids);
    knowledge_sources(&g.durability, ids);
}

fn player_sources(p: &Player, ids: &mut HashSet<EntityId>) {
    evidence_sources(&p.evidence, ids);
    knowledge_sources(&p.character_card, ids);
    for g in &p.inventory.items {
        group_sources(g, ids);
    }
}

fn pile_sources(p: &Pile, ids: &mut HashSet<EntityId>) {
    evidence_sources(&p.evidence, ids);
    knowledge_sources(&p.count, ids);
    knowledge_sources(&p.face, ids);
}

fn location_sources(l: &CardLocation, ids: &mut HashSet<EntityId>) {
    match l {
        CardLocation::Board { placement } => {
            evidence_sources(&placement.evidence, ids);
            knowledge_sources(&placement.position, ids);
            knowledge_sources(&placement.attached_to, ids);
        }
        CardLocation::Character { evidence, .. }
        | CardLocation::Hand { evidence, .. }
        | CardLocation::Shared { evidence, .. } => evidence_sources(evidence, ids),
        CardLocation::Inventory { group, .. } => group_sources(group, ids),
        CardLocation::Pile {
            count,
            face,
            evidence,
            ..
        } => {
            evidence_sources(evidence, ids);
            knowledge_sources(count, ids);
            knowledge_sources(face, ids);
        }
    }
}

fn piles(p: &Piles) -> [(PileName, &Pile); 6] {
    [
        (PileName::ActionDeck, &p.action_deck),
        (PileName::Discard, &p.discard),
        (PileName::Past, &p.past),
        (PileName::Banished, &p.banished),
        (PileName::AdventureDeck, &p.adventure_deck),
        (PileName::ExplorationDeck, &p.exploration_deck),
    ]
}

// Keep user-supplied text inert in terminals and Markdown.
pub(super) fn legacy_literal(s: &str) -> String {
    let mut out = String::new();
    for (i, c) in s.char_indices() {
        match c {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            c if c.is_control() || c.is_whitespace() => out.push(' '),
            c => {
                if "\\`*_[]!~|@#".contains(c)
                    || (c == ':' && s[i..].starts_with("://"))
                    || (c == '.'
                        && s[..i]
                            .get(s[..i].len().saturating_sub(3)..)
                            .is_some_and(|p| p.eq_ignore_ascii_case("www")))
                {
                    out.push('\\');
                }
                out.push(c);
            }
        }
    }
    out
}

pub(super) fn literal(s: &str) -> String {
    let safe: String = s.chars().map(|c| {
        if matches!(c, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') {
            ' '
        } else {
            c
        }
    }).collect();
    legacy_literal(&safe)
        .replace("\\!", "!")
        .replace("\\#", "#")
}

pub(super) fn evidence(e: &Evidence) -> String {
    let refs = e
        .source_refs
        .iter()
        .map(|r| format!("{} / {}", literal(&r.source_id.0), literal(&r.locator)))
        .collect::<Vec<_>>()
        .join(", ");
    let basis = match e.basis {
        Basis::Observed => "observed",
        Basis::Reported => "reported",
        Basis::Inferred => "inferred",
        Basis::HouseConvention => "house convention",
    };
    format!("{basis} · {refs}")
}

pub(super) fn knowledge<T>(k: &Knowledge<T>, show: impl Fn(&T) -> String) -> String {
    match k {
        Knowledge::Known { value } => show(value),
        Knowledge::Unknown { reason } => format!("unknown ({})", literal(reason)),
        Knowledge::NotApplicable { reason } => format!("not applicable ({})", literal(reason)),
        Knowledge::Conflicted {
            reason,
            alternatives,
        } => format!(
            "conflicted ({}) {}",
            literal(reason),
            alternatives
                .iter()
                .map(|a| format!("{} [{}]", show(&a.value), evidence(&a.evidence)))
                .collect::<Vec<_>>()
                .join(" / ")
        ),
    }
}

pub(super) fn card_label(c: &Card) -> String {
    let title = match &c.title {
        Knowledge::Known { value } => literal(value),
        Knowledge::Conflicted { .. } => knowledge(&c.title, |v| literal(v)),
        _ => literal(&c.id.0),
    };
    match &c.printed_number {
        Knowledge::Known { value } => format!("{title} ({})", literal(&value.0)),
        _ => title,
    }
}

fn label_id(cards: &[Card], id: &EntityId) -> String {
    cards
        .iter()
        .find(|c| c.id == *id)
        .map(card_label)
        .unwrap_or_else(|| literal(&id.0))
}

fn set<T>(s: &ObservedSet<T>, show: impl Fn(&T) -> String) -> String {
    let items = s.items.iter().map(show).collect::<Vec<_>>().join(", ");
    match (s.completeness, items.is_empty()) {
        (Completeness::Unknown, _) => "unknown".into(),
        (Completeness::Complete, true) => "empty".into(),
        (Completeness::Partial, true) => "partial, none recorded".into(),
        (Completeness::Partial, _) => format!("{items} (partial)"),
        (Completeness::Complete, _) => items,
    }
}

pub(super) fn selection_label(s: &Selection) -> String {
    format!(
        "{} · {} · reported type {}",
        literal(&s.snapshot_id.0),
        literal(&s.session_date),
        knowledge(&s.checkpoint, |c| match c {
            Checkpoint::Photo => "photo",
            Checkpoint::FormalSave => "formal save",
            Checkpoint::Other => "other",
        }
        .into())
    )
}

pub(super) fn rule_context(d: &AnswerDetails) -> String {
    let pages = d
        .source_refs
        .iter()
        .filter_map(|r| r.printed_page)
        .collect::<std::collections::BTreeSet<_>>()
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    format!("Book context pp. {pages} · {}", d.reference_path)
}

fn pile_label(n: PileName) -> &'static str {
    match n {
        PileName::ActionDeck => "action deck",
        PileName::Discard => "discard",
        PileName::Past => "past",
        PileName::Banished => "banished",
        PileName::AdventureDeck => "adventure deck",
        PileName::ExplorationDeck => "exploration deck",
    }
}
fn face_label(f: Face) -> &'static str {
    match f {
        Face::Up => "face up",
        Face::Down => "face down",
    }
}
fn pile_knowledge<T>(
    k: &Knowledge<T>,
    show: impl Fn(&T) -> String,
    reasons: &mut Vec<String>,
) -> String {
    if let Knowledge::Unknown { reason } = k {
        let i = if let Some(i) = reasons.iter().position(|r| r == reason) {
            i
        } else {
            reasons.push(reason.clone());
            reasons.len() - 1
        };
        format!("unknown [U{}]", i + 1)
    } else {
        knowledge(k, show)
    }
}

pub(super) fn render_state(a: &StateAnswer) -> String {
    let (Some(sel), Some(s)) = (&a.selection, &a.state) else {
        return "No default expedition history is available.".into();
    };
    let mut lines = vec![
        format!("Checkpoint {}", selection_label(sel)),
        "Reported state · players decide what happens.".into(),
        "Figures".into(),
    ];
    for f in &s.figures.items {
        let player = s
            .players
            .iter()
            .find(|p| p.id == f.player_id)
            .map(|p| literal(&p.label))
            .unwrap_or_else(|| literal(&f.player_id.0));
        let terrain = knowledge(&f.terrain_id, |id| {
            s.locations
                .iter()
                .find(|l| l.placement_id == *id)
                .map(|l| label_id(&s.cards, &l.card_id))
                .unwrap_or_else(|| literal(&id.0))
        });
        lines.push(format!(
            "- {player} · {terrain} [{}]",
            evidence(&f.evidence)
        ));
    }
    lines.push(format!("Figure coverage: {:?}", s.figures.completeness));
    lines.push("Current decisions and observations".into());
    if s.decisions.is_empty() {
        lines.push("- None recorded.".into());
    }
    for (i, d) in s.decisions.iter().enumerate() {
        let role = if d.evidence.basis == Basis::HouseConvention {
            format!("House convention · {:?}", d.kind)
        } else {
            format!("{:?}", d.kind)
        };
        let numbers = d
            .number_refs
            .iter()
            .map(|n| format!("{} ({:?})", literal(&n.number.0), n.role))
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!(
            "- {role} · {}{}{} [{}]",
            literal(&d.text),
            if numbers.is_empty() {
                String::new()
            } else {
                format!(" · {numbers}")
            },
            a.decision_contexts
                .get(i)
                .filter(|c| !c.is_empty())
                .map(|c| format!(" · {c}"))
                .unwrap_or_default(),
            evidence(&d.evidence)
        ));
    }
    lines.push("Holdings".into());
    for p in &s.players {
        let character = knowledge(&p.character_card, |id| label_id(&s.cards, id));
        let hand = set(&p.hand, |id| label_id(&s.cards, id));
        let groups = set(&p.inventory, |g| {
            format!(
                "{} · top {} · durability {}",
                set(&g.cards, |id| label_id(&s.cards, id)),
                knowledge(&g.top_card, |id| label_id(&s.cards, id)),
                resume::qualify_known(
                    &g.durability,
                    knowledge(&g.durability, u8::to_string),
                    &g.evidence
                )
            )
        });
        lines.push(format!(
            "- {} · {character} · hand {hand} · built {groups}",
            literal(&p.label)
        ));
    }
    lines.push(format!(
        "Shared · {}",
        set(&s.shared.cards, |id| label_id(&s.cards, id))
    ));
    lines.push("Piles".into());
    let mut reasons = Vec::new();
    for (name, p) in piles(&s.piles) {
        lines.push(format!(
            "- {} · count {} · {} · {}",
            pile_label(name),
            resume::qualify_known(
                &p.count,
                pile_knowledge(&p.count, u32::to_string, &mut reasons),
                &p.evidence
            ),
            pile_knowledge(&p.face, |v| face_label(*v).into(), &mut reasons),
            set(&p.cards, |id| label_id(&s.cards, id))
        ));
    }
    for (i, reason) in reasons.iter().enumerate() {
        lines.push(format!("[U{}] {}", i + 1, literal(reason)));
    }
    lines.push("Earlier unresolved observations".into());
    if sel.input_kind == InputKind::Snapshot {
        lines.push("- Earlier history was not supplied.".into());
    } else if s.historical_unresolved.is_empty() {
        lines.push("- None recorded in earlier checkpoints.".into());
    }
    for h in &s.historical_unresolved {
        lines.push(format!(
            "- At {} · {} [{}]",
            selection_label(&h.selection),
            literal(&h.decision.text),
            evidence(&h.decision.evidence)
        ));
    }
    lines.push(rule_context(&a.details));
    lines.join("\n")
}

pub(super) fn render_summary(a: &StateAnswer) -> String {
    let Some(sel) = &a.selection else {
        return "No default expedition history is available.".into();
    };
    let mut lines = vec![format!(
        "Checkpoint {} · players decide what happens.",
        selection_label(sel)
    )];
    if let Some(short) = &a.short_lines {
        lines.extend(short.iter().cloned());
    }
    lines.join("\n")
}

fn location_text(l: &CardLocation) -> String {
    match l {
        CardLocation::Board { placement } => format!(
            "board {:?} {}{} [{}]",
            placement.kind,
            literal(&placement.id.0),
            if placement.kind == PlacementKind::Terrain {
                String::new()
            } else {
                format!(
                    " · attachment {}",
                    knowledge(&placement.attached_to, |id| literal(&id.0))
                )
            },
            evidence(&placement.evidence)
        ),
        CardLocation::Character {
            player_id,
            certainty,
            evidence: e,
        } => format!(
            "character slot for {} ({certainty:?}) [{}]",
            literal(&player_id.0),
            evidence(e)
        ),
        CardLocation::Hand {
            player_id,
            completeness,
            evidence: e,
        } => format!(
            "hand of {} ({completeness:?}) [{}]",
            literal(&player_id.0),
            evidence(e)
        ),
        CardLocation::Inventory { player_id, group } => format!(
            "inventory of {} · group {} · top {} · durability {} [{}]",
            literal(&player_id.0),
            literal(&group.id.0),
            knowledge(&group.top_card, |id| literal(&id.0)),
            resume::qualify_known(
                &group.durability,
                knowledge(&group.durability, u8::to_string),
                &group.evidence
            ),
            evidence(&group.evidence)
        ),
        CardLocation::Shared {
            completeness,
            evidence: e,
        } => format!("shared ({completeness:?}) [{}]", evidence(e)),
        CardLocation::Pile {
            name,
            completeness,
            count,
            face,
            evidence: e,
        } => format!(
            "{} ({completeness:?}, count {}, {}) [{}]",
            pile_label(*name),
            resume::qualify_known(count, knowledge(count, u32::to_string), e),
            knowledge(face, |v| face_label(*v).into()),
            evidence(e)
        ),
    }
}

fn observation_text(o: &CardObservation) -> Vec<String> {
    let c = &o.card;
    let mut lines = vec![
        format!(
            "{} · {} · match {:?}",
            literal(&c.id.0),
            card_label(c),
            o.match_certainty
        ),
        format!(
            "Kind {} · number {} · variant {} · area {}",
            knowledge(&c.kind, |v| format!("{v:?}")),
            knowledge(&c.printed_number, |v| literal(&v.0)),
            knowledge(&c.variant, |v| literal(v)),
            knowledge(&c.area, |v| literal(v))
        ),
        format!("Card evidence · {}", evidence(&c.evidence)),
    ];
    if o.locations.items.is_empty() {
        lines.push("Location unknown; no location recorded.".into());
    } else {
        lines.push("Recorded locations (partial)".into());
        lines.extend(
            o.locations
                .items
                .iter()
                .map(|l| format!("- {}", location_text(l))),
        );
    }
    if !o.related_text.is_empty() {
        lines.push("Related recorded decisions".into());
        lines.extend(o.related_text.iter().map(|s| format!("- {s}")));
    }
    lines.extend(o.figure_text.iter().cloned());
    lines
}

pub(super) fn render_card(a: &CardAnswer) -> String {
    let mut lines = vec![a.details.summary.clone()];
    if let Some(s) = &a.selection {
        lines.push(format!("Checkpoint {}", selection_label(s)));
    }
    if let Some(o) = &a.observation {
        lines.extend(observation_text(o));
    }
    for r in &a.references {
        lines.push(format!(
            "Reference {} · {:?} · {} [{}]",
            literal(&r.number.0),
            r.role,
            literal(&r.decision_text),
            evidence(&r.evidence)
        ));
    }
    lines.push(rule_context(&a.details));
    lines.join("\n")
}

pub(super) fn render_candidates(candidates: &[Candidate]) -> String {
    let mut lines = vec!["Several physical records match. Choose a card ID.".into()];
    for c in candidates {
        if let Some(o) = &c.observation {
            let v = knowledge(&o.card.variant, |v| literal(v));
            let loc = if o.locations.items.is_empty() {
                "location unknown".into()
            } else {
                o.locations
                    .items
                    .iter()
                    .map(location_text)
                    .collect::<Vec<_>>()
                    .join(" / ")
            };
            lines.push(format!(
                "- {} · {} · match {:?} · variant {v} · {loc}",
                literal(&o.card.id.0),
                card_label(&o.card),
                o.match_certainty
            ));
        }
    }
    if let Some(o) = candidates.first().and_then(|c| c.observation.as_ref()) {
        for r in &o.references {
            lines.push(format!(
                "Reference {} · {:?} · {} [{}]",
                literal(&r.number.0),
                r.role,
                literal(&r.decision_text),
                evidence(&r.evidence)
            ));
        }
    }
    lines.join("\n")
}
