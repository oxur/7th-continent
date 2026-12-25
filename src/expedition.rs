//! Read-only, provenance-aware expedition snapshots. The DTO is unvalidated until
//! passed through the public validation boundary. No provenance path is opened.

use crate::ValidationError;
use serde::{Deserialize, Deserializer, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fmt, io,
    path::{Path, PathBuf},
};

/// A stable local identity, independent of a printed card number.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EntityId(pub String);

/// A printed three-digit reference, including leading zeroes.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PrintedNumber(pub String);

/// A value and its epistemic state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum Knowledge<T> {
    /// An asserted value.
    Known {
        /// The value.
        value: T,
    },
    /// No value has been established.
    Unknown {
        /// Why it is unknown.
        reason: String,
    },
    /// Incompatible alternatives remain unresolved.
    Conflicted {
        /// Why the alternatives conflict.
        reason: String,
        /// Individually supported alternatives.
        alternatives: Vec<Alternative<T>>,
    },
    /// This field is genuinely inapplicable.
    NotApplicable {
        /// Why it does not apply.
        reason: String,
    },
}

/// One candidate value with its own provenance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Alternative<T> {
    /// Candidate value.
    pub value: T,
    /// Evidence for this candidate.
    pub evidence: Evidence,
}

/// How much of a collection was observed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Completeness {
    /// All items were observed.
    Complete,
    /// Only a subset was observed.
    Partial,
    /// No items were observed.
    Unknown,
}

/// An observed collection and its coverage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObservedSet<T> {
    /// Coverage of this collection.
    pub completeness: Completeness,
    /// Recorded items in observed order.
    pub items: Vec<T>,
}

macro_rules! choices {
    ($name:ident, $doc:literal, $($variant:ident => $meaning:literal),+ $(,)?) => {
        #[doc = $doc]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum $name { $(#[doc = $meaning] $variant),+ }
    };
}
choices!(Basis, "Basis of a claim.",
    Observed => "Direct observation.", Reported => "Reported by a source.",
    Inferred => "An explicitly marked inference.", HouseConvention => "A house convention.");
choices!(SourceKind, "Kind of evidence source.",
    Journal => "A journal.", Photo => "A photograph.", Statement => "A statement.", Synthetic => "A fictional source.");
choices!(Checkpoint, "Kind of checkpoint.",
    Photo => "A photograph of the table.", FormalSave => "An explicitly recorded formal save.", Other => "Another checkpoint.");
choices!(CardKind, "Recorded card category.",
    Terrain => "Terrain.", Exploration => "Exploration.", PermanentEvent => "Permanent event.",
    TemporaryEvent => "Temporary event.", Item => "Item.", Skill => "Skill.", State => "State.",
    Bonus => "Bonus.", Character => "Character.", Quest => "Quest.", Clue => "Clue.",
    Curse => "Curse.", Save => "Save.");
choices!(PlacementKind, "Role of a board placement.",
    Terrain => "Terrain.", Fog => "Fog.", Event => "An attached event.");
choices!(ConnectionKind, "An explicitly observed connection.",
    Open => "Open.", Blocked => "Blocked.");
choices!(Face, "Observed pile orientation.", Up => "Face up.", Down => "Face down.");
choices!(DecisionKind, "A recorded decision or observation.",
    Option => "An option.", Unresolved => "An unresolved question.", Observation => "An observation.");
choices!(NumberRole, "Context for a printed reference.",
    Terrain => "A terrain number.", Summoned => "A summoned card.", Hidden => "A hidden destination.", Unspecified => "Role unrecorded.");

/// A reference to a source, whose locator is descriptive metadata only.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceRef {
    /// Recorded source identity.
    pub source_id: EntityId,
    /// Human-readable location in the source.
    pub locator: String,
}

/// Provenance for a record or alternative.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    /// Nature of the claim.
    pub basis: Basis,
    /// Supporting source references.
    pub source_refs: Vec<SourceRef>,
    /// Accepted rule topic identities.
    pub rule_ids: Vec<EntityId>,
    /// Additional context, possibly empty.
    pub note: String,
}

fn required_nullable<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Option::<String>::deserialize(d)
}

/// Source metadata. Labels are never opened as paths.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// Local identity.
    pub id: EntityId,
    /// Source category.
    pub kind: SourceKind,
    /// Descriptive label.
    pub label: String,
    /// Optional recorded digest, required as a key.
    #[serde(deserialize_with = "required_nullable")]
    pub sha256: Option<String>,
}

/// A recorded physical card identity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Card {
    /// Physical identity.
    pub id: EntityId,
    /// Known or uncertain category.
    pub kind: Knowledge<CardKind>,
    /// Printed reference, if recorded.
    pub printed_number: Knowledge<PrintedNumber>,
    /// Variant metadata.
    pub variant: Knowledge<String>,
    /// Area metadata.
    pub area: Knowledge<String>,
    /// Title metadata.
    pub title: Knowledge<String>,
    /// Record provenance.
    pub evidence: Evidence,
}

/// A recorded coordinate on the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Position {
    /// Horizontal coordinate.
    pub x: i32,
    /// Vertical coordinate.
    pub y: i32,
}

/// A physical card placed on the board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Placement {
    /// Placement identity.
    pub id: EntityId,
    /// Physical card identity.
    pub card_id: EntityId,
    /// Placement role.
    pub kind: PlacementKind,
    /// Recorded coordinate.
    pub position: Knowledge<Position>,
    /// Terrain attachment, inapplicable for terrain itself.
    pub attached_to: Knowledge<EntityId>,
    /// Record provenance.
    pub evidence: Evidence,
}

/// An explicitly recorded undirected terrain connection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Connection {
    /// Connection identity.
    pub id: EntityId,
    /// One terrain placement.
    pub from: EntityId,
    /// The other terrain placement.
    pub to: EntityId,
    /// Observed connection state.
    pub kind: ConnectionKind,
    /// Record provenance.
    pub evidence: Evidence,
}

/// An explorer figure.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Figure {
    /// Figure identity.
    pub id: EntityId,
    /// Associated player.
    pub player_id: EntityId,
    /// Recorded terrain location.
    pub terrain_id: Knowledge<EntityId>,
    /// Record provenance.
    pub evidence: Evidence,
}

/// Board collections and their provenance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Board {
    /// Recorded placements.
    pub placements: ObservedSet<Placement>,
    /// Explicit connections.
    pub connections: ObservedSet<Connection>,
    /// Recorded figures.
    pub figures: ObservedSet<Figure>,
    /// Board provenance.
    pub evidence: Evidence,
}

/// An ordered group of item cards.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemGroup {
    /// Group identity.
    pub id: EntityId,
    /// Cards in observed stack order.
    pub cards: ObservedSet<EntityId>,
    /// Recorded top card.
    pub top_card: Knowledge<EntityId>,
    /// Recorded durability, from zero through six.
    pub durability: Knowledge<u8>,
    /// Record provenance.
    pub evidence: Evidence,
}

/// A player and their recorded holdings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Player {
    /// Player identity.
    pub id: EntityId,
    /// Display label.
    pub label: String,
    /// Separate character slot.
    pub character_card: Knowledge<EntityId>,
    /// Recorded hand.
    pub hand: ObservedSet<EntityId>,
    /// Recorded item groups.
    pub inventory: ObservedSet<ItemGroup>,
    /// Record provenance.
    pub evidence: Evidence,
}

/// Shared recorded cards.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shared {
    /// Recorded shared cards.
    pub cards: ObservedSet<EntityId>,
    /// Record provenance.
    pub evidence: Evidence,
}

/// One pile and the extent of its recorded contents.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pile {
    /// Recorded cards.
    pub cards: ObservedSet<EntityId>,
    /// Recorded size.
    pub count: Knowledge<u32>,
    /// Recorded orientation.
    pub face: Knowledge<Face>,
    /// Record provenance.
    pub evidence: Evidence,
}

/// The six distinct physical card destinations.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Piles {
    /// Action deck.
    pub action_deck: Pile,
    /// Action discard.
    pub discard: Pile,
    /// Past.
    pub past: Pile,
    /// Banished cards.
    pub banished: Pile,
    /// Adventure deck.
    pub adventure_deck: Pile,
    /// Exploration deck.
    pub exploration_deck: Pile,
}

impl Piles {
    fn entries(&self) -> [(&'static str, &Pile); 6] {
        [
            ("action_deck", &self.action_deck),
            ("discard", &self.discard),
            ("past", &self.past),
            ("banished", &self.banished),
            ("adventure_deck", &self.adventure_deck),
            ("exploration_deck", &self.exploration_deck),
        ]
    }
}

/// A printed number mentioned without asserting unseen card contents.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NumberRef {
    /// Three-digit reference.
    pub number: PrintedNumber,
    /// Context of the reference.
    pub role: NumberRole,
}

/// An option, unresolved question or observation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    /// Decision identity.
    pub id: EntityId,
    /// Kind of record.
    pub kind: DecisionKind,
    /// Recorded description.
    pub text: String,
    /// Related physical identities.
    pub card_ids: Vec<EntityId>,
    /// Related rule topics.
    pub rule_ids: Vec<EntityId>,
    /// Printed references with their roles.
    pub number_refs: Vec<NumberRef>,
    /// Record provenance.
    pub evidence: Evidence,
}

/// Passive, unvalidated wire data. Use [`validate_snapshot`] before relying on it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotData {
    /// Wire schema version.
    pub schema_version: u32,
    /// Snapshot identity.
    pub snapshot_id: EntityId,
    /// Gregorian session date.
    pub session_date: String,
    /// Explicit checkpoint claim.
    pub checkpoint: Knowledge<Checkpoint>,
    /// Snapshot provenance.
    pub evidence: Evidence,
    /// Recorded source registry.
    pub sources: Vec<Source>,
    /// Recorded physical card registry.
    pub cards: Vec<Card>,
    /// Board state.
    pub board: Board,
    /// Recorded players.
    pub players: Vec<Player>,
    /// Shared cards.
    pub shared: Shared,
    /// Distinct card piles.
    pub piles: Piles,
    /// Recorded decisions.
    pub decisions: Vec<Decision>,
}

/// Counts of recorded entities and uncertain scopes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SnapshotSummary {
    /// Recorded sources.
    pub sources: usize,
    /// Recorded cards.
    pub cards: usize,
    /// Recorded placements.
    pub placements: usize,
    /// Recorded connections.
    pub connections: usize,
    /// Recorded figures.
    pub figures: usize,
    /// Recorded players.
    pub players: usize,
    /// Recorded item groups.
    pub item_groups: usize,
    /// Recorded decisions.
    pub decisions: usize,
    /// Unknown knowledge nodes.
    pub unknown_values: usize,
    /// Conflicted knowledge nodes.
    pub conflicted_values: usize,
    /// Partially observed collections.
    pub partial_sets: usize,
    /// Unknown collections.
    pub unknown_sets: usize,
}

/// Validated snapshot with read-only access to its wire data.
#[derive(Serialize)]
#[serde(transparent)]
pub struct Snapshot {
    data: SnapshotData,
    #[serde(skip)]
    summary: SnapshotSummary,
}

impl Snapshot {
    /// Borrow the validated data.
    pub fn data(&self) -> &SnapshotData {
        &self.data
    }
    /// Borrow the counts-only summary.
    pub fn summary(&self) -> &SnapshotSummary {
        &self.summary
    }
}
impl fmt::Debug for Snapshot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.summary.fmt(f)
    }
}

/// Failure reading or validating a snapshot.
#[derive(thiserror::Error)]
#[non_exhaustive]
pub enum ExpeditionError {
    /// A file could not be read.
    #[error("I/O at {path}: {source}")]
    Io {
        /// Input path.
        path: PathBuf,
        /// Underlying I/O failure.
        #[source]
        source: io::Error,
    },
    /// The JSON did not match the wire schema.
    #[error("snapshot JSON at line {} column {}", .source.line(), .source.column())]
    Json {
        /// Underlying parser failure.
        #[source]
        source: serde_json::Error,
    },
    /// A structural invariant failed.
    #[error("invalid snapshot at {field}: {detail}")]
    Invalid {
        /// Structural locator.
        field: String,
        /// Description without private values.
        detail: String,
    },
    /// The accepted rules could not be loaded.
    #[error("rules: {source}")]
    Rules {
        /// Underlying rules validation failure.
        #[source]
        source: ValidationError,
    },
}

impl fmt::Debug for ExpeditionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ExpeditionError")
            .field(&self.to_string())
            .finish()
    }
}

fn invalid(field: &str, detail: &str) -> ExpeditionError {
    ExpeditionError::Invalid {
        field: field.to_owned(),
        detail: detail.to_owned(),
    }
}
fn nonblank(s: &str, p: &str) -> Result<(), ExpeditionError> {
    if s.trim().is_empty() {
        Err(invalid(p, "must be nonblank"))
    } else {
        Ok(())
    }
}
fn valid_id(id: &EntityId, p: &str) -> Result<(), ExpeditionError> {
    let b = id.0.as_bytes();
    if !(1..=64).contains(&b.len())
        || !b[0].is_ascii_lowercase()
        || !b
            .iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"._-".contains(c))
    {
        return Err(invalid(p, "invalid local identity"));
    }
    Ok(())
}
fn number(n: &PrintedNumber, p: &str) -> Result<(), ExpeditionError> {
    if n.0.len() == 3 && n.0.bytes().all(|b| b.is_ascii_digit()) {
        Ok(())
    } else {
        Err(invalid(p, "expected three ASCII digits"))
    }
}
fn date(s: &str, p: &str) -> Result<(), ExpeditionError> {
    let b = s.as_bytes();
    if b.len() != 10
        || b[4] != b'-'
        || b[7] != b'-'
        || !b
            .iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
    {
        return Err(invalid(p, "expected Gregorian YYYY-MM-DD"));
    }
    let digit = |i: usize| u32::from(b[i] - b'0');
    let y = digit(0) * 1000 + digit(1) * 100 + digit(2) * 10 + digit(3);
    let m = digit(5) * 10 + digit(6);
    let d = digit(8) * 10 + digit(9);
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let days = match m {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => 0,
    };
    if y == 0 || d == 0 || d > days {
        Err(invalid(p, "invalid Gregorian date"))
    } else {
        Ok(())
    }
}

struct Checks {
    sources: HashSet<EntityId>,
    cards: HashMap<EntityId, Knowledge<CardKind>>,
    placements: HashMap<EntityId, PlacementKind>,
    players: HashSet<EntityId>,
    rules: HashSet<EntityId>,
    summary: SnapshotSummary,
}
impl Checks {
    fn card(&self, id: &EntityId, p: &str) -> Result<(), ExpeditionError> {
        valid_id(id, p)?;
        if self.cards.contains_key(id) {
            Ok(())
        } else {
            Err(invalid(p, "unknown card"))
        }
    }
    fn terrain(&self, id: &EntityId, p: &str) -> Result<(), ExpeditionError> {
        valid_id(id, p)?;
        if self.placements.get(id) == Some(&PlacementKind::Terrain) {
            Ok(())
        } else {
            Err(invalid(p, "expected terrain placement"))
        }
    }
    fn rule(&self, id: &EntityId, p: &str) -> Result<(), ExpeditionError> {
        valid_id(id, p)?;
        if self.rules.contains(id) {
            Ok(())
        } else {
            Err(invalid(p, "unknown rule topic"))
        }
    }
    fn evidence(&self, e: &Evidence, p: &str) -> Result<(), ExpeditionError> {
        if e.source_refs.is_empty() {
            return Err(invalid(p, "requires a source reference"));
        }
        for (i, r) in e.source_refs.iter().enumerate() {
            let q = format!("{p}.source_refs[{i}]");
            valid_id(&r.source_id, &q)?;
            if !self.sources.contains(&r.source_id) {
                return Err(invalid(&q, "unknown source"));
            }
            nonblank(&r.locator, &q)?;
        }
        for (i, id) in e.rule_ids.iter().enumerate() {
            self.rule(id, &format!("{p}.rule_ids[{i}]"))?;
        }
        Ok(())
    }
    fn knowledge<T: PartialEq>(
        &mut self,
        k: &Knowledge<T>,
        p: &str,
        allow_na: bool,
        check: impl Fn(&Self, &T, &str) -> Result<(), ExpeditionError>,
    ) -> Result<(), ExpeditionError> {
        match k {
            Knowledge::Known { value } => check(self, value, p),
            Knowledge::Unknown { reason } => {
                nonblank(reason, p)?;
                self.summary.unknown_values += 1;
                Ok(())
            }
            Knowledge::NotApplicable { reason } => {
                nonblank(reason, p)?;
                if allow_na {
                    Ok(())
                } else {
                    Err(invalid(p, "not_applicable is not allowed"))
                }
            }
            Knowledge::Conflicted {
                reason,
                alternatives,
            } => {
                nonblank(reason, p)?;
                if alternatives.len() < 2 {
                    return Err(invalid(p, "conflict requires at least two alternatives"));
                }
                for (i, a) in alternatives.iter().enumerate() {
                    let q = format!("{p}.alternatives[{i}]");
                    if alternatives[..i].iter().any(|b| b.value == a.value) {
                        return Err(invalid(&q, "duplicate alternative"));
                    }
                    check(self, &a.value, &q)?;
                    self.evidence(&a.evidence, &q)?;
                }
                self.summary.conflicted_values += 1;
                Ok(())
            }
        }
    }
    fn coverage<T>(&mut self, set: &ObservedSet<T>, p: &str) -> Result<(), ExpeditionError> {
        match set.completeness {
            Completeness::Complete => {}
            Completeness::Partial => self.summary.partial_sets += 1,
            Completeness::Unknown => {
                if !set.items.is_empty() {
                    return Err(invalid(p, "unknown set must have no items"));
                }
                self.summary.unknown_sets += 1;
            }
        }
        Ok(())
    }
}

fn register(ids: &mut HashSet<EntityId>, id: &EntityId, p: &str) -> Result<(), ExpeditionError> {
    valid_id(id, p)?;
    if ids.insert(id.clone()) {
        Ok(())
    } else {
        Err(invalid(p, "duplicate identity"))
    }
}
fn location(owned: &mut HashSet<EntityId>, id: &EntityId, p: &str) -> Result<(), ExpeditionError> {
    if owned.insert(id.clone()) {
        Ok(())
    } else {
        Err(invalid(p, "card has multiple asserted locations"))
    }
}
fn known<T>(k: &Knowledge<T>) -> Option<&T> {
    if let Knowledge::Known { value } = k {
        Some(value)
    } else {
        None
    }
}
fn card_value(c: &Checks, id: &EntityId, p: &str) -> Result<(), ExpeditionError> {
    c.card(id, p)
}
fn terrain_value(c: &Checks, id: &EntityId, p: &str) -> Result<(), ExpeditionError> {
    c.terrain(id, p)
}

/// Validate passive data against the selected checkout's accepted rule topics.
///
/// # Errors
/// Returns a structural error or a failure loading the public rules. No files are written.
pub fn validate_snapshot(
    data: &SnapshotData,
    rules_root: &Path,
) -> Result<SnapshotSummary, ExpeditionError> {
    let root = rules_root
        .canonicalize()
        .map_err(|source| ExpeditionError::Rules {
            source: ValidationError::Io {
                path: rules_root.to_owned(),
                source,
            },
        })?;
    let rules = crate::data::load(&root).map_err(|source| ExpeditionError::Rules { source })?;
    if data.schema_version != 1 {
        return Err(invalid("schema_version", "unsupported version"));
    }
    valid_id(&data.snapshot_id, "snapshot_id")?;
    date(&data.session_date, "session_date")?;

    let mut ids = HashSet::new();
    for (i, s) in data.sources.iter().enumerate() {
        register(&mut ids, &s.id, &format!("sources[{i}].id"))?;
    }
    for (i, s) in data.cards.iter().enumerate() {
        register(&mut ids, &s.id, &format!("cards[{i}].id"))?;
    }
    for (i, s) in data.board.placements.items.iter().enumerate() {
        register(&mut ids, &s.id, &format!("board.placements[{i}].id"))?;
    }
    for (i, s) in data.board.connections.items.iter().enumerate() {
        register(&mut ids, &s.id, &format!("board.connections[{i}].id"))?;
    }
    for (i, s) in data.board.figures.items.iter().enumerate() {
        register(&mut ids, &s.id, &format!("board.figures[{i}].id"))?;
    }
    let mut groups = 0;
    for (i, player) in data.players.iter().enumerate() {
        register(&mut ids, &player.id, &format!("players[{i}].id"))?;
        for (j, g) in player.inventory.items.iter().enumerate() {
            register(&mut ids, &g.id, &format!("players[{i}].inventory[{j}].id"))?;
            groups += 1;
        }
    }
    for (i, s) in data.decisions.iter().enumerate() {
        register(&mut ids, &s.id, &format!("decisions[{i}].id"))?;
    }
    let mut c = Checks {
        sources: data.sources.iter().map(|s| s.id.clone()).collect(),
        cards: data
            .cards
            .iter()
            .map(|s| (s.id.clone(), s.kind.clone()))
            .collect(),
        placements: data
            .board
            .placements
            .items
            .iter()
            .map(|s| (s.id.clone(), s.kind))
            .collect(),
        players: data.players.iter().map(|s| s.id.clone()).collect(),
        rules: rules
            .topics
            .iter()
            .map(|t| EntityId(t.id.clone()))
            .collect(),
        summary: SnapshotSummary {
            sources: data.sources.len(),
            cards: data.cards.len(),
            placements: data.board.placements.items.len(),
            connections: data.board.connections.items.len(),
            figures: data.board.figures.items.len(),
            players: data.players.len(),
            item_groups: groups,
            decisions: data.decisions.len(),
            ..SnapshotSummary::default()
        },
    };
    c.evidence(&data.evidence, "evidence")?;
    c.knowledge(&data.checkpoint, "checkpoint", false, |_, _, _| Ok(()))?;
    for (i, s) in data.sources.iter().enumerate() {
        let p = format!("sources[{i}]");
        nonblank(&s.label, &p)?;
        if let Some(h) = &s.sha256
            && (h.len() != 64
                || !h
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
        {
            return Err(invalid(&p, "expected lowercase SHA-256"));
        }
    }
    for (i, card) in data.cards.iter().enumerate() {
        let p = format!("cards[{i}]");
        c.evidence(&card.evidence, &p)?;
        c.knowledge(&card.kind, &format!("{p}.kind"), false, |_, _, _| Ok(()))?;
        c.knowledge(
            &card.printed_number,
            &format!("{p}.printed_number"),
            true,
            |_, n, p| number(n, p),
        )?;
        c.knowledge(&card.variant, &format!("{p}.variant"), true, |_, s, p| {
            nonblank(s, p)
        })?;
        c.knowledge(&card.area, &format!("{p}.area"), true, |_, s, p| {
            nonblank(s, p)
        })?;
        c.knowledge(&card.title, &format!("{p}.title"), true, |_, s, p| {
            nonblank(s, p)
        })?;
    }

    let mut owned = HashSet::new();
    let mut positions = HashSet::new();
    c.evidence(&data.board.evidence, "board.evidence")?;
    c.coverage(&data.board.placements, "board.placements")?;
    c.coverage(&data.board.connections, "board.connections")?;
    c.coverage(&data.board.figures, "board.figures")?;
    for (i, placement) in data.board.placements.items.iter().enumerate() {
        let p = format!("board.placements[{i}]");
        c.evidence(&placement.evidence, &p)?;
        c.card(&placement.card_id, &p)?;
        location(&mut owned, &placement.card_id, &p)?;
        if let Some(Knowledge::Known { value: kind }) = c.cards.get(&placement.card_id) {
            let ok = match placement.kind {
                PlacementKind::Terrain => *kind == CardKind::Terrain,
                PlacementKind::Fog => *kind == CardKind::Exploration,
                PlacementKind::Event => {
                    matches!(kind, CardKind::PermanentEvent | CardKind::TemporaryEvent)
                }
            };
            if !ok {
                return Err(invalid(&p, "placement and known card kind disagree"));
            }
        }
        c.knowledge(
            &placement.position,
            &format!("{p}.position"),
            false,
            |_, _, _| Ok(()),
        )?;
        if let Some(pos) = known(&placement.position)
            && !positions.insert(*pos)
        {
            return Err(invalid(&p, "duplicate asserted position"));
        }
        let ap = format!("{p}.attached_to");
        if placement.kind == PlacementKind::Terrain {
            if !matches!(placement.attached_to, Knowledge::NotApplicable { .. }) {
                return Err(invalid(&ap, "terrain attachment must be not_applicable"));
            }
            c.knowledge(&placement.attached_to, &ap, true, terrain_value)?;
        } else {
            c.knowledge(&placement.attached_to, &ap, false, terrain_value)?;
        }
    }
    let mut edges = HashSet::new();
    for (i, edge) in data.board.connections.items.iter().enumerate() {
        let p = format!("board.connections[{i}]");
        c.evidence(&edge.evidence, &p)?;
        c.terrain(&edge.from, &p)?;
        c.terrain(&edge.to, &p)?;
        if edge.from == edge.to {
            return Err(invalid(&p, "self connection"));
        }
        let pair = if edge.from.0 < edge.to.0 {
            (edge.from.clone(), edge.to.clone())
        } else {
            (edge.to.clone(), edge.from.clone())
        };
        if !edges.insert(pair) {
            return Err(invalid(&p, "duplicate undirected connection"));
        }
    }
    let mut figures = HashSet::new();
    for (i, figure) in data.board.figures.items.iter().enumerate() {
        let p = format!("board.figures[{i}]");
        c.evidence(&figure.evidence, &p)?;
        valid_id(&figure.player_id, &p)?;
        if !c.players.contains(&figure.player_id) {
            return Err(invalid(&p, "unknown player"));
        }
        if !figures.insert(figure.player_id.clone()) {
            return Err(invalid(&p, "duplicate player figure"));
        }
        c.knowledge(
            &figure.terrain_id,
            &format!("{p}.terrain_id"),
            false,
            terrain_value,
        )?;
    }
    for (i, player) in data.players.iter().enumerate() {
        let p = format!("players[{i}]");
        nonblank(&player.label, &p)?;
        c.evidence(&player.evidence, &p)?;
        c.knowledge(
            &player.character_card,
            &format!("{p}.character_card"),
            false,
            card_value,
        )?;
        if let Some(id) = known(&player.character_card) {
            location(&mut owned, id, &p)?;
        }
        c.coverage(&player.hand, &format!("{p}.hand"))?;
        for id in &player.hand.items {
            c.card(id, &p)?;
            location(&mut owned, id, &p)?;
        }
        c.coverage(&player.inventory, &format!("{p}.inventory"))?;
        for (j, group) in player.inventory.items.iter().enumerate() {
            let q = format!("{p}.inventory[{j}]");
            c.evidence(&group.evidence, &q)?;
            c.coverage(&group.cards, &format!("{q}.cards"))?;
            if group.cards.completeness == Completeness::Complete && group.cards.items.is_empty() {
                return Err(invalid(&q, "complete stack must be nonempty"));
            }
            for id in &group.cards.items {
                c.card(id, &q)?;
                location(&mut owned, id, &q)?;
            }
            c.knowledge(&group.top_card, &format!("{q}.top_card"), false, card_value)?;
            if let Some(top) = known(&group.top_card)
                && (!group.cards.items.contains(top)
                    || (group.cards.completeness == Completeness::Complete
                        && group.cards.items.first() != Some(top)))
            {
                return Err(invalid(
                    &q,
                    "known top must be recorded and first in a complete stack",
                ));
            }
            c.knowledge(
                &group.durability,
                &format!("{q}.durability"),
                false,
                |_, n, p| {
                    if *n <= 6 {
                        Ok(())
                    } else {
                        Err(invalid(p, "durability outside 0–6"))
                    }
                },
            )?;
        }
    }
    c.evidence(&data.shared.evidence, "shared.evidence")?;
    c.coverage(&data.shared.cards, "shared.cards")?;
    for id in &data.shared.cards.items {
        c.card(id, "shared.cards")?;
        location(&mut owned, id, "shared.cards")?;
    }
    for (name, pile) in data.piles.entries() {
        let p = format!("piles.{name}");
        c.evidence(&pile.evidence, &p)?;
        c.coverage(&pile.cards, &format!("{p}.cards"))?;
        for id in &pile.cards.items {
            c.card(id, &p)?;
            location(&mut owned, id, &p)?;
        }
        c.knowledge(&pile.count, &format!("{p}.count"), false, |_, _, _| Ok(()))?;
        c.knowledge(&pile.face, &format!("{p}.face"), false, |_, _, _| Ok(()))?;
        if let Some(count) = known(&pile.count) {
            let count = u64::from(*count);
            let length = pile.cards.items.len() as u64;
            if (pile.cards.completeness == Completeness::Complete && count != length)
                || (pile.cards.completeness == Completeness::Partial && count < length)
            {
                return Err(invalid(&p, "count disagrees with observed cards"));
            }
        }
    }
    for (i, decision) in data.decisions.iter().enumerate() {
        let p = format!("decisions[{i}]");
        nonblank(&decision.text, &p)?;
        c.evidence(&decision.evidence, &p)?;
        for id in &decision.card_ids {
            c.card(id, &p)?;
        }
        for id in &decision.rule_ids {
            c.rule(id, &p)?;
        }
        for n in &decision.number_refs {
            number(&n.number, &p)?;
        }
    }
    Ok(c.summary)
}

/// Parse and validate a snapshot without writing any files.
///
/// # Errors
/// Returns a JSON, rules or structural error.
pub fn parse_snapshot(bytes: &[u8], rules_root: &Path) -> Result<Snapshot, ExpeditionError> {
    let data = serde_json::from_slice(bytes).map_err(|source| ExpeditionError::Json { source })?;
    let summary = validate_snapshot(&data, rules_root)?;
    Ok(Snapshot { data, summary })
}

/// Read and validate an explicit snapshot file. Source metadata is never opened.
///
/// # Errors
/// Returns a path-qualified I/O error or a parse, rules or structural error.
pub fn load_snapshot(path: &Path, rules_root: &Path) -> Result<Snapshot, ExpeditionError> {
    let bytes = std::fs::read(path).map_err(|source| ExpeditionError::Io {
        path: path.to_owned(),
        source,
    })?;
    parse_snapshot(&bytes, rules_root)
}
