//! Bounded board views and routes over explicitly recorded terrain connections.
use super::{
    Answer, AnswerDetails, Candidate, CandidateKind, Command, ExpeditionContext, QueryError, Reply,
    Selection, Status,
    expedition::{
        card_sources, evidence, evidence_sources, knowledge, knowledge_sources, literal,
        redacted_debug, selection_label,
    },
};
use crate::{expedition::*, resume};
use serde::Serialize;
use std::collections::{HashMap, HashSet, VecDeque};

/// A placement and its recorded physical card.
#[derive(Clone, PartialEq, Serialize)]
pub struct MapNode {
    /// Recorded placement.
    pub placement: Placement,
    /// Physical card metadata.
    pub card: Card,
}

/// A player referenced by a board figure.
#[derive(Clone, PartialEq, Serialize)]
pub struct MapPlayer {
    /// Player identity.
    pub id: EntityId,
    /// Recorded display label.
    pub label: String,
    /// Player provenance.
    pub evidence: Evidence,
}

/// All recorded figures and their referenced players, with original coverage.
#[derive(Clone, PartialEq, Serialize)]
pub struct FigureContext {
    /// Recorded figures and their location knowledge.
    pub figures: ObservedSet<Figure>,
    /// Players referenced by the figures, in source order.
    pub players: Vec<MapPlayer>,
}

/// Board geometry with only the related card and player records.
#[derive(Clone, PartialEq, Serialize)]
pub struct MapView {
    /// Original board coverage and geometry.
    pub board: Board,
    /// Cards of recorded placements.
    pub cards: Vec<Card>,
    /// Players referenced by figures.
    pub players: Vec<MapPlayer>,
    /// Sources used by this projection.
    pub sources: Vec<Source>,
}

/// A selected map.
#[derive(Clone, PartialEq, Serialize)]
pub struct MapAnswer {
    /// Book context.
    #[serde(flatten)]
    pub details: AnswerDetails,
    /// Selected checkpoint.
    pub selection: Option<Selection>,
    /// Observed board, if available.
    pub map: Option<MapView>,
    #[serde(skip)]
    figure_text: Vec<String>,
}

/// A placement candidate in the selected checkpoint.
#[derive(Clone, PartialEq, Serialize)]
pub struct PlacementObservation {
    /// Selected checkpoint.
    pub selection: Selection,
    /// Recorded placement.
    pub placement: Placement,
    /// Physical card.
    pub card: Card,
    /// Sources used by this observation.
    pub sources: Vec<Source>,
}

/// Coverage required to establish a negative route.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct GraphCoverage {
    /// Placement coverage.
    pub placements: Completeness,
    /// Connection coverage.
    pub connections: Completeness,
}

/// Whether the origin was supplied or inferred from all recorded figures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OriginMode {
    /// Shared figure terrain.
    Shared,
    /// Explicitly selected terrain.
    Explicit,
}

/// Result of a recorded terrain route query.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RouteResult {
    /// No expedition was selected.
    NoExpedition,
    /// A shared origin could not be established.
    OriginRequired,
    /// A selector has no recorded placement.
    Unobserved,
    /// A selected placement is not terrain.
    NonTerrain,
    /// Origin and destination are identical.
    AlreadyHere,
    /// An open recorded route exists.
    Reachable,
    /// Every recorded route requires a blocked edge on a complete graph.
    Blocked,
    /// No route exists on the complete recorded graph.
    Unreachable,
    /// Incomplete coverage prevents a negative conclusion.
    InsufficientInformation,
}

/// A route through explicitly recorded connections.
#[derive(Clone, PartialEq, Serialize)]
pub struct RouteAnswer {
    /// Book context.
    #[serde(flatten)]
    pub details: AnswerDetails,
    /// Selected checkpoint.
    pub selection: Option<Selection>,
    /// Route outcome.
    pub result: RouteResult,
    /// How the origin was selected.
    pub origin_mode: OriginMode,
    /// Origin placement, when resolved.
    pub origin: Option<EntityId>,
    /// Target placement, when resolved.
    pub target: Option<EntityId>,
    /// Open path including endpoints, or the single current terrain.
    pub path: Vec<EntityId>,
    /// Relevant placements in recorded order.
    pub nodes: Vec<MapNode>,
    /// Open path or all-edge witness connections.
    pub connections: Vec<Connection>,
    /// Blocked subset of the witness.
    pub blocking_connections: Vec<Connection>,
    /// Coverage of the selected board.
    pub coverage: Option<GraphCoverage>,
    /// Figure or explicit-origin evidence.
    pub origin_evidence: Vec<Evidence>,
    /// Board evidence.
    pub graph_evidence: Option<Evidence>,
    /// Sources scoped to this answer.
    pub sources: Vec<Source>,
    /// Actual figure observations, independent of a hypothetical origin.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub figure_context: Option<FigureContext>,
    #[serde(skip)]
    figure_text: Vec<String>,
}

/// One recorded terrain and its complete individual route reply.
#[derive(Clone, PartialEq, Serialize)]
pub struct DestinationEntry {
    /// Intended physical destination.
    pub destination: MapNode,
    /// The individual route reply for this placement.
    pub check: Reply,
}

/// A list of recorded terrain destinations.
#[derive(Clone, PartialEq, Serialize)]
pub struct DestinationsAnswer {
    /// Book context.
    #[serde(flatten)]
    pub details: AnswerDetails,
    /// Selected checkpoint.
    pub selection: Option<Selection>,
    /// Shared or hypothetical explicit origin.
    pub origin_mode: OriginMode,
    /// Original explicit selector, if supplied.
    pub requested_from: Option<String>,
    /// Recorded graph coverage.
    pub coverage: Option<GraphCoverage>,
    /// Terrain entries in source order.
    pub destinations: Vec<DestinationEntry>,
    /// Recorded events and fog, in source order.
    pub non_terrain: Vec<MapNode>,
    /// Sources used by the list and its checks.
    pub sources: Vec<Source>,
    #[serde(skip)]
    figure_text: Vec<String>,
}
redacted_debug!(
    MapNode,
    MapPlayer,
    MapView,
    MapAnswer,
    PlacementObservation,
    RouteAnswer,
    FigureContext,
    DestinationEntry,
    DestinationsAnswer
);

pub(super) fn figure_context(s: &SnapshotData) -> FigureContext {
    FigureContext {
        figures: s.board.figures.clone(),
        players: s
            .players
            .iter()
            .filter(|p| s.board.figures.items.iter().any(|f| f.player_id == p.id))
            .map(|p| MapPlayer {
                id: p.id.clone(),
                label: p.label.clone(),
                evidence: p.evidence.clone(),
            })
            .collect(),
    }
}

pub(super) fn figure_sources(s: &SnapshotData, used: &mut HashSet<EntityId>) {
    for f in &s.board.figures.items {
        evidence_sources(&f.evidence, used);
        knowledge_sources(&f.terrain_id, used);
        if let Some(p) = s.players.iter().find(|p| p.id == f.player_id) {
            evidence_sources(&p.evidence, used);
        }
        let ids: Vec<_> = match &f.terrain_id {
            Knowledge::Known { value } => vec![value],
            Knowledge::Conflicted { alternatives, .. } => {
                alternatives.iter().map(|a| &a.value).collect()
            }
            _ => vec![],
        };
        for id in ids {
            if let Some(p) = s
                .board
                .placements
                .items
                .iter()
                .find(|p| p.id == *id && p.kind == PlacementKind::Terrain)
            {
                placement_sources(p, used);
                card_sources(card(s, p), used);
            }
        }
    }
}

enum Resolution<'a> {
    Found(&'a Placement),
    Ambiguous(Vec<(&'a Placement, MatchCertainty)>),
    Missing,
}
#[derive(Clone, Copy)]
enum MatchCertainty {
    Known,
    Conflicted,
}

pub(super) fn valid_selector(q: &str) -> bool {
    let q = q.trim();
    !q.is_empty()
        && (!q.chars().all(char::is_numeric)
            || (q.len() == 3 && q.bytes().all(|b| b.is_ascii_digit())))
}

fn card<'a>(s: &'a SnapshotData, p: &Placement) -> &'a Card {
    s.cards
        .iter()
        .find(|c| c.id == p.card_id)
        .expect("validated placement card")
}
fn resolve<'a>(s: &'a SnapshotData, q: &str) -> Resolution<'a> {
    let q = q.trim();
    let ps = &s.board.placements.items;
    if let Some(p) = ps.iter().find(|p| p.id.0.eq_ignore_ascii_case(q)) {
        return Resolution::Found(p);
    }
    if let Some(p) = ps.iter().find(|p| p.card_id.0.eq_ignore_ascii_case(q)) {
        return Resolution::Found(p);
    }
    if q.len() != 3 || !q.bytes().all(|b| b.is_ascii_digit()) {
        return Resolution::Missing;
    }
    let mut matches = Vec::new();
    for p in ps {
        let certainty = match &card(s, p).printed_number {
            Knowledge::Known { value } if value.0 == q => Some(MatchCertainty::Known),
            Knowledge::Conflicted { alternatives, .. }
                if alternatives.iter().any(|a| a.value.0 == q) =>
            {
                Some(MatchCertainty::Conflicted)
            }
            _ => None,
        };
        if let Some(c) = certainty {
            matches.push((p, c));
        }
    }
    matches.sort_by(|a, b| a.0.id.0.cmp(&b.0.id.0));
    match matches.as_slice() {
        [] => Resolution::Missing,
        [(p, MatchCertainty::Known)] => Resolution::Found(p),
        _ => Resolution::Ambiguous(matches),
    }
}
fn placement_sources(p: &Placement, used: &mut HashSet<EntityId>) {
    evidence_sources(&p.evidence, used);
    knowledge_sources(&p.position, used);
    knowledge_sources(&p.attached_to, used);
}
fn registry(s: &SnapshotData, used: &HashSet<EntityId>) -> Vec<Source> {
    s.sources
        .iter()
        .filter(|r| used.contains(&r.id))
        .cloned()
        .collect()
}
fn node_sources(n: &MapNode, used: &mut HashSet<EntityId>) {
    placement_sources(&n.placement, used);
    card_sources(&n.card, used);
}
fn node(s: &SnapshotData, p: &Placement) -> MapNode {
    MapNode {
        placement: p.clone(),
        card: card(s, p).clone(),
    }
}
fn bfs(
    s: &SnapshotData,
    from: &EntityId,
    to: &EntityId,
    allow_blocked: bool,
) -> Option<(Vec<EntityId>, Vec<Connection>)> {
    let mut adj: HashMap<EntityId, Vec<(EntityId, usize)>> = HashMap::new();
    for (i, e) in s.board.connections.items.iter().enumerate() {
        if !allow_blocked && e.kind == ConnectionKind::Blocked {
            continue;
        }
        adj.entry(e.from.clone())
            .or_default()
            .push((e.to.clone(), i));
        adj.entry(e.to.clone())
            .or_default()
            .push((e.from.clone(), i));
    }
    for neighbors in adj.values_mut() {
        neighbors.sort_by(|a, b| a.0.0.cmp(&b.0.0));
    }
    let mut queue = VecDeque::from([from.clone()]);
    let mut seen = HashSet::from([from.clone()]);
    let mut prev: HashMap<EntityId, (EntityId, usize)> = HashMap::new();
    while let Some(at) = queue.pop_front() {
        if &at == to {
            let mut path = vec![at.clone()];
            let mut edges = Vec::new();
            let mut cursor = at;
            while &cursor != from {
                let (p, i) = prev.get(&cursor).expect("visited node has predecessor");
                edges.push(s.board.connections.items[*i].clone());
                path.push(p.clone());
                cursor = p.clone();
            }
            path.reverse();
            edges.reverse();
            return Some((path, edges));
        }
        if let Some(neighbors) = adj.get(&at) {
            for (next, i) in neighbors {
                if seen.insert(next.clone()) {
                    prev.insert(next.clone(), (at.clone(), *i));
                    queue.push_back(next.clone());
                }
            }
        }
    }
    None
}

impl ExpeditionContext {
    /// Project the selected board without deriving connections from coordinates.
    pub fn map(&self) -> Reply {
        let s = self.selected();
        let map = s.map(|s| {
            let board = &s.board;
            let ids: HashSet<_> = board.placements.items.iter().map(|p| &p.card_id).collect();
            let cards: Vec<_> = s
                .cards
                .iter()
                .filter(|c| ids.contains(&c.id))
                .cloned()
                .collect();
            let players: Vec<_> = s
                .players
                .iter()
                .filter(|p| board.figures.items.iter().any(|f| f.player_id == p.id))
                .map(|p| MapPlayer {
                    id: p.id.clone(),
                    label: p.label.clone(),
                    evidence: p.evidence.clone(),
                })
                .collect();
            let mut used = HashSet::new();
            knowledge_sources(&s.checkpoint, &mut used);
            evidence_sources(&board.evidence, &mut used);
            for p in &board.placements.items {
                placement_sources(p, &mut used);
            }
            for c in &cards {
                card_sources(c, &mut used);
            }
            for p in &players {
                evidence_sources(&p.evidence, &mut used);
            }
            for f in &board.figures.items {
                evidence_sources(&f.evidence, &mut used);
                knowledge_sources(&f.terrain_id, &mut used);
            }
            for e in &board.connections.items {
                evidence_sources(&e.evidence, &mut used);
            }
            MapView {
                board: board.clone(),
                cards,
                players,
                sources: registry(s, &used),
            }
        });
        Reply {
            schema_version: 1,
            command: Command::Map,
            status: if map.is_some() {
                Status::Answered
            } else {
                Status::Unknown
            },
            answer: Some(Answer::Map(Box::new(MapAnswer {
                details: self.map_details("query.map", "Board map", "Recorded board geometry."),
                selection: s.map(|s| self.selection(s)),
                map,
                figure_text: s
                    .map(|s| resume::figure_lines(s, None, literal))
                    .unwrap_or_default(),
            }))),
            candidates: Vec::new(),
            uncertainties: Vec::new(),
        }
    }

    fn map_details(&self, id: &str, label: &str, summary: &str) -> AnswerDetails {
        let mut refs = self.movement_refs().to_vec();
        refs.sort_by_key(|r| r.printed_page != Some(19));
        self.details(
            id,
            label,
            summary,
            &refs,
            "rules/topics/exploration-and-movement.md",
        )
    }

    fn placement_candidates(
        &self,
        s: &SnapshotData,
        matches: Vec<(&Placement, MatchCertainty)>,
    ) -> Reply {
        let candidates = matches
            .into_iter()
            .map(|(p, _)| {
                let c = card(s, p);
                let mut used = HashSet::new();
                knowledge_sources(&s.checkpoint, &mut used);
                placement_sources(p, &mut used);
                card_sources(c, &mut used);
                Candidate {
                    id: p.id.0.clone(),
                    kind: CandidateKind::Placement,
                    label: match &c.title {
                        Knowledge::Known { value } => value.clone(),
                        _ => c.id.0.clone(),
                    },
                    reference_path: "rules/topics/exploration-and-movement.md".into(),
                    observation: None,
                    placement_observation: Some(PlacementObservation {
                        selection: self.selection(s),
                        placement: p.clone(),
                        card: c.clone(),
                        sources: registry(s, &used),
                    }),
                }
            })
            .collect();
        Reply {
            schema_version: 1,
            command: Command::Reachable,
            status: Status::Ambiguous,
            answer: None,
            candidates,
            uncertainties: vec!["Choose an explicit placement or card ID.".into()],
        }
    }

    /// List every recorded terrain using the same check as an individual query.
    ///
    /// # Errors
    /// Returns InvalidInput for a malformed origin selector.
    pub fn reachable_all(&self, from: Option<&str>) -> Result<Reply, QueryError> {
        if from.is_some_and(|v| !valid_selector(v)) {
            return Err(QueryError::InvalidInput {
                detail: "enter a placement ID, card ID or three ASCII digits".into(),
            });
        }
        let s = self.selected();
        let mode = if from.is_some() {
            OriginMode::Explicit
        } else {
            OriginMode::Shared
        };
        let mut answer = DestinationsAnswer {
            details: self.map_details(
                "query.destinations",
                "Recorded destinations",
                "Recorded terrain destination checks.",
            ),
            selection: s.map(|s| self.selection(s)),
            origin_mode: mode,
            requested_from: from.map(str::to_owned),
            coverage: s.map(|s| GraphCoverage {
                placements: s.board.placements.completeness,
                connections: s.board.connections.completeness,
            }),
            destinations: Vec::new(),
            non_terrain: Vec::new(),
            sources: Vec::new(),
            figure_text: s
                .map(|s| resume::figure_lines(s, None, literal))
                .unwrap_or_default(),
        };
        let mut status = Status::Unknown;
        if let Some(s) = s {
            let mut used = HashSet::new();
            knowledge_sources(&s.checkpoint, &mut used);
            evidence_sources(&s.board.evidence, &mut used);
            figure_sources(s, &mut used);
            for p in &s.board.placements.items {
                let n = node(s, p);
                node_sources(&n, &mut used);
                if p.kind == PlacementKind::Terrain {
                    let check = self.reachable(&p.id.0, from)?;
                    if check.status == Status::Ambiguous {
                        return Ok(check);
                    }
                    if let Some(Answer::Reachable(a)) = &check.answer {
                        for source in &a.sources {
                            used.insert(source.id.clone());
                        }
                    }
                    answer.destinations.push(DestinationEntry {
                        destination: n,
                        check,
                    });
                } else {
                    answer.non_terrain.push(n);
                }
            }
            if answer.destinations.is_empty()
                || answer
                    .destinations
                    .iter()
                    .any(|d| d.check.status == Status::Answered)
            {
                status = Status::Answered;
            }
            answer.sources = registry(s, &used);
        }
        Ok(Reply {
            schema_version: 1,
            command: Command::Reachable,
            status,
            answer: Some(Answer::Destinations(Box::new(answer))),
            candidates: Vec::new(),
            uncertainties: Vec::new(),
        })
    }

    /// Check a terrain route using explicit connections only.
    ///
    /// # Errors
    /// Returns InvalidInput for empty or malformed numeric selectors.
    pub fn reachable(&self, target: &str, from: Option<&str>) -> Result<Reply, QueryError> {
        if !valid_selector(target) || from.is_some_and(|v| !valid_selector(v)) {
            return Err(QueryError::InvalidInput {
                detail: "enter a placement ID, card ID or three ASCII digits".into(),
            });
        }
        let mode = if from.is_some() {
            OriginMode::Explicit
        } else {
            OriginMode::Shared
        };
        let s = self.selected();
        let mut a = RouteAnswer {
            details: self.map_details(
                "query.reachable",
                "Recorded terrain route",
                "Recorded terrain route check.",
            ),
            selection: s.map(|s| self.selection(s)),
            result: RouteResult::NoExpedition,
            origin_mode: mode,
            origin: None,
            target: None,
            path: vec![],
            nodes: vec![],
            connections: vec![],
            blocking_connections: vec![],
            coverage: None,
            origin_evidence: vec![],
            graph_evidence: None,
            sources: vec![],
            figure_context: s.map(figure_context),
            figure_text: Vec::new(),
        };
        if let Some(s) = s {
            a.coverage = Some(GraphCoverage {
                placements: s.board.placements.completeness,
                connections: s.board.connections.completeness,
            });
            a.graph_evidence = Some(s.board.evidence.clone());
            let origin = if let Some(from) = from {
                match resolve(s, from) {
                    Resolution::Ambiguous(ms) => return Ok(self.placement_candidates(s, ms)),
                    Resolution::Missing => {
                        a.result = RouteResult::Unobserved;
                        None
                    }
                    Resolution::Found(p) => {
                        a.origin = Some(p.id.clone());
                        a.origin_evidence.push(p.evidence.clone());
                        if p.kind != PlacementKind::Terrain {
                            a.result = RouteResult::NonTerrain;
                            None
                        } else {
                            Some(p.id.clone())
                        }
                    }
                }
            } else {
                let figures = &s.board.figures;
                let common = figures.items.first().and_then(|f| match &f.terrain_id {
                    Knowledge::Known { value } => Some(value.clone()),
                    _ => None,
                });
                let valid = figures.completeness == Completeness::Complete && !s.players.is_empty()
                    && figures.items.len() == s.players.len() && common.is_some()
                    && figures.items.iter().all(|f| matches!(&f.terrain_id, Knowledge::Known {value} if Some(value)==common.as_ref()));
                if valid {
                    a.origin = common.clone();
                    a.origin_evidence = figures.items.iter().map(|f| f.evidence.clone()).collect();
                    common
                } else {
                    a.result = RouteResult::OriginRequired;
                    a.origin_evidence = figures
                        .items
                        .iter()
                        .flat_map(|f| {
                            let mut evidence = vec![f.evidence.clone()];
                            if let Knowledge::Conflicted { alternatives, .. } = &f.terrain_id {
                                evidence.extend(alternatives.iter().map(|a| a.evidence.clone()));
                            }
                            evidence
                        })
                        .collect();
                    None
                }
            };
            if let Some(origin) = origin {
                match resolve(s, target) {
                    Resolution::Ambiguous(ms) => return Ok(self.placement_candidates(s, ms)),
                    Resolution::Missing => a.result = RouteResult::Unobserved,
                    Resolution::Found(p) => {
                        a.target = Some(p.id.clone());
                        if p.kind != PlacementKind::Terrain {
                            a.result = RouteResult::NonTerrain;
                        } else if origin == p.id {
                            a.result = RouteResult::AlreadyHere;
                            a.path = vec![origin];
                        } else if let Some((path, edges)) = bfs(s, &origin, &p.id, false) {
                            a.result = RouteResult::Reachable;
                            a.path = path;
                            a.connections = edges;
                        } else {
                            if let Some((_, edges)) = bfs(s, &origin, &p.id, true) {
                                a.blocking_connections = edges
                                    .iter()
                                    .filter(|e| e.kind == ConnectionKind::Blocked)
                                    .cloned()
                                    .collect();
                                a.connections = edges;
                            }
                            a.result = if s.board.placements.completeness != Completeness::Complete
                                || s.board.connections.completeness != Completeness::Complete
                            {
                                RouteResult::InsufficientInformation
                            } else if !a.blocking_connections.is_empty() {
                                RouteResult::Blocked
                            } else {
                                RouteResult::Unreachable
                            };
                        }
                    }
                }
            }
            let mut ids: HashSet<_> = a.path.iter().cloned().collect();
            ids.extend(a.origin.iter().cloned());
            ids.extend(a.target.iter().cloned());
            for e in &a.connections {
                ids.insert(e.from.clone());
                ids.insert(e.to.clone());
            }
            a.nodes = s
                .board
                .placements
                .items
                .iter()
                .filter(|p| ids.contains(&p.id))
                .map(|p| node(s, p))
                .collect();
            let mut used = HashSet::new();
            knowledge_sources(&s.checkpoint, &mut used);
            evidence_sources(&s.board.evidence, &mut used);
            figure_sources(s, &mut used);
            let terrain_target = a.target.as_ref().filter(|id| {
                s.board
                    .placements
                    .items
                    .iter()
                    .any(|p| p.id == **id && p.kind == PlacementKind::Terrain)
            });
            a.figure_text = resume::figure_lines(s, terrain_target, literal);
            for e in &a.origin_evidence {
                evidence_sources(e, &mut used);
            }
            if mode == OriginMode::Shared {
                for f in &s.board.figures.items {
                    knowledge_sources(&f.terrain_id, &mut used);
                }
            }
            for n in &a.nodes {
                node_sources(n, &mut used);
            }
            for e in &a.connections {
                evidence_sources(&e.evidence, &mut used);
            }
            a.sources = registry(s, &used);
        }
        let status = match a.result {
            RouteResult::NoExpedition
            | RouteResult::OriginRequired
            | RouteResult::Unobserved
            | RouteResult::InsufficientInformation => Status::Unknown,
            _ => Status::Answered,
        };
        Ok(Reply {
            schema_version: 1,
            command: Command::Reachable,
            status,
            answer: Some(Answer::Reachable(Box::new(a))),
            candidates: vec![],
            uncertainties: vec![],
        })
    }
}

fn pos_text(p: &Knowledge<Position>) -> String {
    knowledge(p, |p| format!("({}, {})", p.x, p.y))
}
fn placement_label(p: &Placement, c: &Card) -> String {
    format!(
        "{} · {} · {}{}",
        literal(&p.id.0),
        resume::card_name(c, literal),
        placement_kind(p.kind),
        if p.evidence.basis == Basis::Inferred {
            " (placement inferred)"
        } else {
            ""
        }
    )
}
fn board_label(m: &MapView, id: &EntityId) -> String {
    m.board
        .placements
        .items
        .iter()
        .find(|p| p.id == *id)
        .and_then(|p| {
            m.cards
                .iter()
                .find(|c| c.id == p.card_id)
                .map(|c| placement_label(p, c))
        })
        .unwrap_or_else(|| literal(&id.0))
}
fn placement_kind(k: PlacementKind) -> &'static str {
    match k {
        PlacementKind::Terrain => "terrain",
        PlacementKind::Fog => "fog",
        PlacementKind::Event => "event",
    }
}
fn edge_kind(k: ConnectionKind) -> &'static str {
    match k {
        ConnectionKind::Open => "open",
        ConnectionKind::Blocked => "blocked",
    }
}
fn board_line(p: &Placement, cards: &[Card]) -> String {
    let card = cards
        .iter()
        .find(|c| c.id == p.card_id)
        .expect("validated placement card");
    let attachment = if p.kind == PlacementKind::Terrain {
        String::new()
    } else {
        format!(
            " · attached to {}",
            knowledge(&p.attached_to, |id| literal(&id.0))
        )
    };
    format!(
        "{} · {}{} [{}]",
        placement_label(p, card),
        pos_text(&p.position),
        attachment,
        evidence(&p.evidence)
    )
}

fn grid(ps: &[Placement]) -> Option<(String, Vec<(char, usize)>)> {
    const TOKENS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let known: Vec<_> = ps
        .iter()
        .enumerate()
        .filter_map(|(i, p)| match p.position {
            Knowledge::Known { value } => Some((i, value)),
            _ => None,
        })
        .collect();
    if known.is_empty() || known.len() > TOKENS.len() {
        return None;
    }
    let min_x = i64::from(known.iter().map(|(_, p)| p.x).min()?);
    let max_x = i64::from(known.iter().map(|(_, p)| p.x).max()?);
    let min_y = i64::from(known.iter().map(|(_, p)| p.y).min()?);
    let max_y = i64::from(known.iter().map(|(_, p)| p.y).max()?);
    let w = max_x - min_x + 1;
    let h = max_y - min_y + 1;
    let cell = max_x.to_string().len().max(min_x.to_string().len());
    let label = max_y.to_string().len().max(min_y.to_string().len()).max(3);
    if h + 1 > 24 || i64::try_from(label + 2).ok()? + w * i64::try_from(cell + 1).ok()? > 80 {
        return None;
    }
    let mut rows = vec![vec![" ".repeat(cell); w as usize]; h as usize];
    let mut legend = Vec::new();
    for (i, (idx, p)) in known.iter().enumerate() {
        let token = TOKENS[i] as char;
        rows[(i64::from(p.y) - min_y) as usize][(i64::from(p.x) - min_x) as usize] =
            format!("{token:>cell$}");
        legend.push((token, *idx));
    }
    let mut lines = vec![format!(
        "{:>label$}  {}",
        "y/x",
        (min_x..=max_x)
            .map(|x| format!("{x:>cell$}"))
            .collect::<Vec<_>>()
            .join(" ")
    )];
    for (y, row) in (min_y..=max_y).zip(rows) {
        lines.push(format!("{y:>label$}  {}", row.join(" ")));
    }
    Some((lines.join("\n"), legend))
}

pub(super) fn render_map(a: &MapAnswer) -> String {
    let (Some(sel), Some(m)) = (&a.selection, &a.map) else {
        return "No default expedition history is available.".into();
    };
    let ps = &m.board.placements.items;
    let mut lines = vec![
        format!("Board · {}", selection_label(sel)),
        format!(
            "Placements · {} coverage",
            completeness(m.board.placements.completeness)
        ),
    ];
    if let Some((g, legend)) = grid(ps) {
        lines.push(g);
        lines.push("Legend".into());
        for (token, i) in legend {
            lines.push(format!("{token} · {}", board_line(&ps[i], &m.cards)));
        }
        for p in ps
            .iter()
            .filter(|p| !matches!(p.position, Knowledge::Known { .. }))
        {
            lines.push(format!("Unplotted · {}", board_line(p, &m.cards)));
        }
    } else {
        lines.push("Coordinate list".into());
        for p in ps {
            lines.push(board_line(p, &m.cards));
        }
    }
    lines.extend(a.figure_text.iter().cloned());
    lines.push(format!(
        "Explicit connections · {} coverage",
        completeness(m.board.connections.completeness)
    ));
    for e in &m.board.connections.items {
        lines.push(format!(
            "- {} ↔ {} · {} [{}]",
            board_label(m, &e.from),
            board_label(m, &e.to),
            edge_kind(e.kind),
            evidence(&e.evidence)
        ));
    }
    lines.push("Grid proximity does not establish a connection.".into());
    lines.push(super::expedition::rule_context(&a.details));
    lines.join("\n")
}

fn completeness(c: Completeness) -> &'static str {
    match c {
        Completeness::Complete => "complete",
        Completeness::Partial => "partial",
        Completeness::Unknown => "unknown",
    }
}
pub(super) fn render_route(a: &RouteAnswer) -> String {
    let explicit = a.origin_mode == OriginMode::Explicit;
    let label = match a.result {
        RouteResult::NoExpedition => "No default expedition history is available.",
        RouteResult::OriginRequired => {
            "A shared origin is unconfirmed. Choose an explicit terrain with --from."
        }
        RouteResult::Unobserved if a.origin.is_none() => {
            "The chosen starting point has no recorded placement. Target was not checked."
        }
        RouteResult::Unobserved => "The target has no recorded placement.",
        RouteResult::NonTerrain if a.target.is_none() => {
            "The chosen starting point is not terrain. Target was not checked."
        }
        RouteResult::NonTerrain => "The target is not terrain.",
        RouteResult::AlreadyHere if explicit => {
            "The chosen starting point and target are the same terrain."
        }
        RouteResult::AlreadyHere => "The recorded figures are already on this terrain.",
        RouteResult::Reachable if explicit => {
            "A recorded open terrain chain connects the chosen starting point and target."
        }
        RouteResult::Reachable => "A recorded open terrain chain connects the endpoints.",
        RouteResult::Blocked => "The complete recorded graph requires a blocked connection.",
        RouteResult::Unreachable => "No terrain chain exists in the complete recorded graph.",
        RouteResult::InsufficientInformation => {
            "Coverage is incomplete. An unrecorded route may exist."
        }
    };
    let mut lines = vec![label.into()];
    if let Some(s) = &a.selection {
        lines.push(format!("Checkpoint {}", selection_label(s)));
    }
    let node_label = |id: &EntityId| {
        a.nodes
            .iter()
            .find(|n| n.placement.id == *id)
            .map(|n| placement_label(&n.placement, &n.card))
            .unwrap_or_else(|| literal(&id.0))
    };
    let id = |v: &Option<EntityId>| {
        v.as_ref()
            .map(node_label)
            .unwrap_or_else(|| "unknown".into())
    };
    let origin_label = if explicit {
        "Chosen starting point"
    } else {
        "Origin"
    };
    lines.push(format!(
        "{origin_label} {}{} · target {}",
        id(&a.origin),
        if explicit { " (hypothetical)" } else { "" },
        id(&a.target)
    ));
    if !a.path.is_empty() {
        lines.push(format!(
            "Path · {}",
            a.path
                .iter()
                .map(node_label)
                .collect::<Vec<_>>()
                .join(" → ")
        ));
    }
    lines.extend(a.figure_text.iter().cloned());
    if let Some(e) = &a.graph_evidence {
        lines.push(format!("Board evidence · {}", evidence(e)));
    }
    if a.connections
        .iter()
        .any(|e| e.evidence.basis == Basis::Inferred)
    {
        lines.push("The recorded chain includes inferred connections.".into());
    }
    for e in &a.origin_evidence {
        let label = if explicit {
            "Chosen starting point evidence"
        } else {
            "Figure evidence"
        };
        lines.push(format!("{label} · {}", evidence(e)));
    }
    if let Some(c) = a.coverage {
        lines.push(format!(
            "Coverage · placements {}, connections {}",
            completeness(c.placements),
            completeness(c.connections)
        ));
    }
    if !a.connections.is_empty() {
        lines.push(if a.result == RouteResult::Reachable {
            "Open connections".into()
        } else {
            "Recorded witness, including blocked connections".into()
        });
    }
    for e in &a.connections {
        lines.push(format!(
            "- {} ↔ {} · {} [{}]",
            node_label(&e.from),
            node_label(&e.to),
            edge_kind(e.kind),
            evidence(&e.evidence)
        ));
    }
    lines.push("Check the printed movement action on the departure terrain and mandatory arrival effects. Players decide what happens.".into());
    lines.push(super::expedition::rule_context(&a.details));
    lines.join("\n")
}

pub(super) fn render_destinations(a: &DestinationsAnswer) -> String {
    let Some(sel) = &a.selection else {
        return "No default expedition history is available.".into();
    };
    let mut lines = vec![format!("Destinations · {}", selection_label(sel))];
    if a.destinations.is_empty() {
        lines.push("No terrain placements recorded. No origin or target was checked.".into());
    } else {
        let first = a.destinations.first().and_then(|d| match &d.check.answer {
            Some(Answer::Reachable(r)) => Some(r.as_ref()),
            _ => None,
        });
        if a.origin_mode == OriginMode::Explicit {
            let origin = first
                .and_then(|r| r.origin.as_ref())
                .and_then(|id| {
                    a.destinations
                        .iter()
                        .find(|d| d.destination.placement.id == *id)
                })
                .map(|d| placement_label(&d.destination.placement, &d.destination.card))
                .unwrap_or_else(|| a.requested_from.as_deref().map(literal).unwrap_or_default());
            lines.push(format!(
                "Hypothetical origin · {} · figures remain as recorded.",
                origin
            ));
        } else if first.is_some_and(|r| r.result == RouteResult::OriginRequired) {
            lines.push("Shared origin unconfirmed · targets not checked. Use --from to choose a hypothetical origin.".into());
        } else if let Some(origin) = first.and_then(|r| r.origin.as_ref()) {
            lines.push(format!(
                "Shared origin · {}",
                a.destinations
                    .iter()
                    .find(|d| d.destination.placement.id == *origin)
                    .map(|d| placement_label(&d.destination.placement, &d.destination.card))
                    .unwrap_or_else(|| literal(&origin.0))
            ));
        }
        for d in &a.destinations {
            let label = placement_label(&d.destination.placement, &d.destination.card);
            let Some(Answer::Reachable(r)) = &d.check.answer else {
                continue;
            };
            let outcome = match r.result {
                RouteResult::NoExpedition => "no expedition",
                RouteResult::OriginRequired => "not checked · shared origin unconfirmed",
                RouteResult::Unobserved if r.target.is_none() => {
                    "not checked · chosen origin unobserved"
                }
                RouteResult::NonTerrain if r.target.is_none() => {
                    "not checked · chosen origin is not terrain"
                }
                RouteResult::Unobserved => "unobserved",
                RouteResult::NonTerrain => "not terrain",
                RouteResult::AlreadyHere => {
                    if a.origin_mode == OriginMode::Explicit {
                        "same hypothetical origin"
                    } else {
                        "already here"
                    }
                }
                RouteResult::Reachable => "open route",
                RouteResult::Blocked => "blocked",
                RouteResult::Unreachable => "no recorded chain",
                RouteResult::InsufficientInformation => "incomplete coverage · route unknown",
            };
            let path = if r.path.len() > 1 {
                format!(
                    " · {}",
                    r.path
                        .iter()
                        .map(|id| a
                            .destinations
                            .iter()
                            .find(|d| d.destination.placement.id == *id)
                            .map(|d| placement_label(&d.destination.placement, &d.destination.card))
                            .unwrap_or_else(|| literal(&id.0)))
                        .collect::<Vec<_>>()
                        .join(" → ")
                )
            } else {
                String::new()
            };
            let inferred = if r
                .connections
                .iter()
                .any(|e| e.evidence.basis == Basis::Inferred)
            {
                " · inferred connection"
            } else {
                ""
            };
            lines.push(format!("- {label} · {outcome}{path}{inferred}"));
        }
    }
    if let Some(c) = a.coverage {
        lines.push(format!(
            "Coverage · placements {}, connections {}",
            completeness(c.placements),
            completeness(c.connections)
        ));
    }
    lines.extend(a.figure_text.iter().cloned());
    if !a.non_terrain.is_empty() {
        lines.push("Events and fog · not walking destinations".into());
        for n in &a.non_terrain {
            let attachment = knowledge(&n.placement.attached_to, |id| {
                a.destinations
                    .iter()
                    .find(|d| d.destination.placement.id == *id)
                    .map(|d| placement_label(&d.destination.placement, &d.destination.card))
                    .unwrap_or_else(|| literal(&id.0))
            });
            lines.push(format!(
                "- {} · attachment {attachment} ({})",
                placement_label(&n.placement, &n.card),
                resume::basis(&n.placement.evidence)
            ));
        }
    }
    if !a.sources.is_empty() {
        lines.push(format!(
            "Sources · {}",
            a.sources
                .iter()
                .map(|s| format!("{} / {}", literal(&s.id.0), literal(&s.label)))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    lines.push("Check the printed movement action on the departure terrain and mandatory arrival effects. Players decide what happens.".into());
    lines.join("\n")
}

pub(super) fn render_placements(cs: &[Candidate]) -> String {
    let mut lines = vec![
        "Several or conflicted placements match. Choose an explicit placement or card ID.".into(),
    ];
    for c in cs {
        if let Some(o) = &c.placement_observation {
            lines.push(format!(
                "- {} [{}]",
                board_line(&o.placement, std::slice::from_ref(&o.card)),
                evidence(&o.card.evidence)
            ));
        }
    }
    lines.join("\n")
}
