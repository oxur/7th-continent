//! Local, validated expedition histories and private Markdown recovery reports.
use crate::expedition::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    fmt, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

/// A history operation failed. Display and Debug omit private record values.
#[non_exhaustive]
pub enum HistoryError {
    /// A filesystem operation failed.
    Io {
        /// Explicit destination or input path.
        path: PathBuf,
        /// Underlying I/O error.
        source: io::Error,
    },
    /// The wire representation could not be decoded or encoded.
    Json {
        /// Underlying parser or serializer error.
        source: serde_json::Error,
    },
    /// One snapshot failed validation.
    Snapshot {
        /// Zero-based entry index.
        index: usize,
        /// Underlying validation error.
        source: ExpeditionError,
    },
    /// A history invariant failed.
    Invalid {
        /// Structural field name.
        field: String,
        /// Description without record values.
        detail: String,
    },
    /// A destination already exists.
    Exists {
        /// Explicit destination.
        path: PathBuf,
    },
    /// Another writer holds the sibling lock.
    Busy {
        /// Lock path.
        path: PathBuf,
    },
    /// The requested snapshot was not found.
    NotFound,
}

impl fmt::Display for HistoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(f, "I/O at {} ({:?})", path.display(), source.kind())
            }
            Self::Json { source } => write!(
                f,
                "history JSON at line {} column {}",
                source.line(),
                source.column()
            ),
            Self::Snapshot { index, .. } => write!(f, "invalid snapshot at index {index}"),
            Self::Invalid { field, detail } => write!(f, "invalid history at {field}: {detail}"),
            Self::Exists { path } => write!(f, "destination exists at {}", path.display()),
            Self::Busy { path } => write!(f, "history lock busy at {}", path.display()),
            Self::NotFound => f.write_str("snapshot not found"),
        }
    }
}

impl fmt::Debug for HistoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("HistoryError")
            .field(&self.to_string())
            .finish()
    }
}

impl std::error::Error for HistoryError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Json { source } => Some(source),
            Self::Snapshot { source, .. } => Some(source),
            _ => None,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Wire {
    schema_version: u32,
    snapshots: Vec<SnapshotData>,
}

/// An immutable history whose entries have been validated against a rules root.
/// Serializes to the versioned history wire format.
#[derive(Serialize)]
#[serde(transparent)]
pub struct History(Wire);

impl fmt::Debug for History {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("History")
            .field("snapshots", &self.0.snapshots.len())
            .finish()
    }
}

impl History {
    /// Borrow the validated records in append order.
    pub fn snapshots(&self) -> &[SnapshotData] {
        &self.0.snapshots
    }

    /// Select an exact ID, or the final appended record when no ID is supplied.
    ///
    /// # Errors
    /// Returns NotFound when the requested ID is absent.
    pub fn select(&self, id: Option<&str>) -> Result<&SnapshotData, HistoryError> {
        match id {
            Some(id) => self.snapshots().iter().find(|s| s.snapshot_id.0 == id),
            None => self.snapshots().last(),
        }
        .ok_or(HistoryError::NotFound)
    }
}

fn invalid(field: &str, detail: &str) -> HistoryError {
    HistoryError::Invalid {
        field: field.into(),
        detail: detail.into(),
    }
}

fn check(wire: Wire, root: &Path) -> Result<History, HistoryError> {
    if wire.schema_version != 1 {
        return Err(invalid("schema_version", "unsupported version"));
    }
    if wire.snapshots.is_empty() {
        return Err(invalid("snapshots", "must be nonempty"));
    }
    let mut ids = HashSet::new();
    let mut previous = None;
    for (index, snapshot) in wire.snapshots.iter().enumerate() {
        validate_snapshot(snapshot, root)
            .map_err(|source| HistoryError::Snapshot { index, source })?;
        if !ids.insert(&snapshot.snapshot_id) {
            return Err(invalid("snapshots", "duplicate identity"));
        }
        if previous.is_some_and(|date| date > snapshot.session_date.as_str()) {
            return Err(invalid("snapshots", "dates must be nondecreasing"));
        }
        previous = Some(snapshot.session_date.as_str());
    }
    Ok(History(wire))
}

/// Parse and validate a complete history against the explicit rules root.
///
/// # Errors
/// Returns a JSON, snapshot validation, or history invariant error.
pub fn parse_history(bytes: &[u8], rules_root: &Path) -> Result<History, HistoryError> {
    let wire = serde_json::from_slice(bytes).map_err(|source| HistoryError::Json { source })?;
    check(wire, rules_root)
}

fn io_at(path: &Path, source: io::Error) -> HistoryError {
    HistoryError::Io {
        path: path.to_owned(),
        source,
    }
}

fn regular(path: &Path) -> Result<(), HistoryError> {
    let metadata = fs::symlink_metadata(path).map_err(|e| io_at(path, e))?;
    if !metadata.file_type().is_file() {
        return Err(invalid(
            "destination",
            "must be a regular file without a symlink",
        ));
    }
    Ok(())
}

fn destination(path: &Path) -> Result<PathBuf, HistoryError> {
    // Check the raw final component as Path::file_name normalizes trailing dots.
    let raw = path.as_os_str().as_encoded_bytes();
    #[cfg(windows)]
    if raw.ends_with(b"\\") || raw.ends_with(b"\\.") || raw.ends_with(b"\\..") {
        return Err(invalid("destination", "requires a normal filename"));
    }
    if raw.is_empty()
        || raw.ends_with(b"/")
        || raw.ends_with(b"/.")
        || raw.ends_with(b"/..")
        || raw == b"."
        || raw == b".."
    {
        return Err(invalid("destination", "requires a normal filename"));
    }
    let name = path
        .file_name()
        .ok_or_else(|| invalid("destination", "requires a normal filename"))?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let parent = parent.canonicalize().map_err(|e| io_at(parent, e))?;
    if !parent.is_dir() {
        return Err(invalid("destination", "parent must be a directory"));
    }
    Ok(parent.join(name))
}

fn read_regular(path: &Path) -> Result<Vec<u8>, HistoryError> {
    regular(path)?;
    fs::read(path).map_err(|e| io_at(path, e))
}

/// Load an explicit regular history file and validate every entry.
///
/// # Errors
/// Returns an I/O, JSON, snapshot validation, or history invariant error.
pub fn load_history(path: &Path, rules_root: &Path) -> Result<History, HistoryError> {
    let path = destination(path)?;
    parse_history(&read_regular(&path)?, rules_root)
}

struct Lock(PathBuf);

impl Lock {
    fn acquire(path: &Path) -> Result<Self, HistoryError> {
        let mut name = path.as_os_str().to_owned();
        name.push(".lock");
        let lock = PathBuf::from(name);
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&lock)
        {
            Ok(_) => Ok(Self(lock)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                Err(HistoryError::Busy { path: lock })
            }
            Err(e) => Err(io_at(&lock, e)),
        }
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn temporary(path: &Path, bytes: &[u8]) -> Result<tempfile::NamedTempFile, HistoryError> {
    let parent = path
        .parent()
        .ok_or_else(|| invalid("destination", "missing parent"))?;
    let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(|e| io_at(parent, e))?;
    temp.write_all(bytes)
        .and_then(|()| temp.flush())
        .and_then(|()| temp.as_file().sync_all())
        .map_err(|e| io_at(path, e))?;
    Ok(temp)
}

fn publish_new(path: &Path, bytes: &[u8]) -> Result<(), HistoryError> {
    let temp = temporary(path, bytes)?;
    temp.persist_noclobber(path).map_err(|e| {
        if e.error.kind() == io::ErrorKind::AlreadyExists {
            HistoryError::Exists {
                path: path.to_owned(),
            }
        } else {
            io_at(path, e.error)
        }
    })?;
    Ok(())
}

fn absent(path: &Path) -> Result<(), HistoryError> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(io_at(path, e)),
        Ok(m) if m.file_type().is_file() => Err(HistoryError::Exists {
            path: path.to_owned(),
        }),
        Ok(_) => Err(invalid("destination", "must be absent or a regular file")),
    }
}

fn encode(history: &History) -> Result<Vec<u8>, HistoryError> {
    serde_json::to_vec_pretty(history).map_err(|source| HistoryError::Json { source })
}

/// Create a new history from a validated snapshot, rechecking it against this root.
///
/// # Errors
/// Returns an error for an existing destination, busy lock, invalid snapshot or I/O failure.
/// The destination is published only after the complete temporary file is synced.
pub fn create_history(
    path: &Path,
    snapshot: &Snapshot,
    rules_root: &Path,
) -> Result<History, HistoryError> {
    let path = destination(path)?;
    let _lock = Lock::acquire(&path)?;
    absent(&path)?;
    let history = check(
        Wire {
            schema_version: 1,
            snapshots: vec![snapshot.data().clone()],
        },
        rules_root,
    )?;
    publish_new(&path, &encode(&history)?)?;
    Ok(history)
}

/// Append a snapshot to an existing valid history without changing earlier entries.
///
/// # Errors
/// Returns an error for a busy lock, invalid or changed history, duplicate ID,
/// earlier date, invalid snapshot or I/O failure. Ordinary pre-commit failures
/// preserve the previous file. The lock coordinates cooperating writers only.
pub fn append_snapshot(
    path: &Path,
    snapshot: &Snapshot,
    rules_root: &Path,
) -> Result<History, HistoryError> {
    let path = destination(path)?;
    let _lock = Lock::acquire(&path)?;
    let old = read_regular(&path)?;
    let mut history = parse_history(&old, rules_root)?;
    history.0.snapshots.push(snapshot.data().clone());
    let history = check(history.0, rules_root)?;
    let temp = temporary(&path, &encode(&history)?)?;
    if read_regular(&path)? != old {
        return Err(invalid("destination", "history changed during append"));
    }
    temp.persist(&path).map_err(|e| io_at(&path, e.error))?;
    Ok(history)
}

// Escape Markdown syntax and neutralize HTML and bare autolinks. Keep supplied
// values on one line so they cannot introduce blocks.
fn literal(s: &str) -> String {
    let mut out = String::new();
    for (i, c) in s.char_indices() {
        if c == '<' {
            out.push_str("&lt;");
        } else if c == '>' {
            out.push_str("&gt;");
        } else if c == '&' {
            out.push_str("&amp;");
        } else if c.is_control() || c.is_whitespace() {
            out.push(' ');
        } else {
            if "\\`*_[]!~|@".contains(c)
                || (c == ':' && s[i..].starts_with("://"))
                || (c == '.'
                    && s[..i]
                        .get(s[..i].len().saturating_sub(3)..)
                        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("www")))
            {
                out.push('\\');
            }
            out.push(c);
        }
    }
    out
}

fn knowledge<T>(value: &Knowledge<T>, show: impl Fn(&T) -> String) -> String {
    match value {
        Knowledge::Known { value } => show(value),
        Knowledge::Unknown { reason } => format!("unknown ({})", literal(reason)),
        Knowledge::NotApplicable { reason } => format!("not applicable ({})", literal(reason)),
        Knowledge::Conflicted {
            reason,
            alternatives,
        } => {
            let choices = alternatives
                .iter()
                .map(|a| format!("{} [{}]", show(&a.value), evidence(&a.evidence)))
                .collect::<Vec<_>>()
                .join(" · ");
            format!("conflicted ({}) {choices}", literal(reason))
        }
    }
}

fn ids(values: &[EntityId]) -> String {
    values
        .iter()
        .map(|v| literal(&v.0))
        .collect::<Vec<_>>()
        .join(", ")
}

fn evidence(e: &Evidence) -> String {
    let refs = e
        .source_refs
        .iter()
        .map(|r| format!("{} / {}", literal(&r.source_id.0), literal(&r.locator)))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "{:?} · sources: {} · rules: {} · note: {}",
        e.basis,
        refs,
        ids(&e.rule_ids),
        literal(&e.note)
    )
}

fn set<T>(s: &ObservedSet<T>, show: impl Fn(&T) -> String) -> String {
    let items = s.items.iter().map(show).collect::<Vec<_>>().join(", ");
    match (s.completeness, items.is_empty()) {
        (Completeness::Complete, true) => "complete, empty".into(),
        (Completeness::Partial, true) => "partial, nothing recorded (absence unknown)".into(),
        (Completeness::Unknown, _) => "unknown".into(),
        (coverage, _) => format!("{coverage:?}: {items}"),
    }
}

fn card(s: &SnapshotData, id: &EntityId) -> String {
    let name = s
        .cards
        .iter()
        .find(|c| c.id == *id)
        .map(|c| {
            format!(
                "{} / {}",
                knowledge(&c.title, |t| literal(t)),
                knowledge(&c.printed_number, |n| literal(&n.0))
            )
        })
        .unwrap_or_else(|| "unknown card".into());
    format!("{name} [{}]", literal(&id.0))
}

fn decision(d: &Decision, s: &SnapshotData) -> String {
    let cards = d
        .card_ids
        .iter()
        .map(|id| card(s, id))
        .collect::<Vec<_>>()
        .join(", ");
    let refs = d
        .number_refs
        .iter()
        .map(|r| format!("{} ({:?})", literal(&r.number.0), r.role))
        .collect::<Vec<_>>()
        .join(", ");
    let mut parts = vec![format!(
        "{} · {:?} · {}",
        literal(&d.id.0),
        d.kind,
        literal(&d.text)
    )];
    if !cards.is_empty() {
        parts.push(format!("cards: {cards}"));
    }
    if !refs.is_empty() {
        parts.push(format!("references: {refs}"));
    }
    if !d.rule_ids.is_empty() {
        parts.push(format!("rules: {}", ids(&d.rule_ids)));
    }
    parts.push(evidence(&d.evidence));
    parts.join(" | ")
}

fn line(out: &mut String, text: impl AsRef<str>) {
    out.push_str("- ");
    out.push_str(text.as_ref());
    out.push('\n');
}

fn section(out: &mut String, name: &str) {
    out.push_str("\n## ");
    out.push_str(name);
    out.push_str("\n\n");
}

fn records(out: &mut String, s: &SnapshotData) {
    section(out, "Board");
    line(
        out,
        format!("Placements: {:?}", s.board.placements.completeness),
    );
    for p in &s.board.placements.items {
        line(
            out,
            format!(
                "{} · {:?} · {} · position {} · attached to {} | {}",
                literal(&p.id.0),
                p.kind,
                card(s, &p.card_id),
                knowledge(&p.position, |v| format!("({}, {})", v.x, v.y)),
                knowledge(&p.attached_to, |id| literal(&id.0)),
                evidence(&p.evidence)
            ),
        );
    }
    line(
        out,
        format!("Connections: {:?}", s.board.connections.completeness),
    );
    for c in &s.board.connections.items {
        line(
            out,
            format!(
                "{} · {} ↔ {} · {:?} | {}",
                literal(&c.id.0),
                literal(&c.from.0),
                literal(&c.to.0),
                c.kind,
                evidence(&c.evidence)
            ),
        );
    }
    line(out, format!("Figures: {:?}", s.board.figures.completeness));
    for f in &s.board.figures.items {
        line(
            out,
            format!(
                "{} · player {} · terrain {} | {}",
                literal(&f.id.0),
                literal(&f.player_id.0),
                knowledge(&f.terrain_id, |id| literal(&id.0)),
                evidence(&f.evidence)
            ),
        );
    }
    line(
        out,
        format!("Board evidence: {}", evidence(&s.board.evidence)),
    );
    section(out, "Players and holdings");
    if s.players.is_empty() {
        line(out, "No players recorded");
    }
    for p in &s.players {
        line(
            out,
            format!(
                "{} [{}] · character {} · hand {} · inventory {:?} | {}",
                literal(&p.label),
                literal(&p.id.0),
                knowledge(&p.character_card, |id| card(s, id)),
                set(&p.hand, |id| card(s, id)),
                p.inventory.completeness,
                evidence(&p.evidence)
            ),
        );
        for g in &p.inventory.items {
            line(
                out,
                format!(
                    "Group {} · cards in recorded order {} · top {} · durability {} | {}",
                    literal(&g.id.0),
                    set(&g.cards, |id| card(s, id)),
                    knowledge(&g.top_card, |id| card(s, id)),
                    knowledge(&g.durability, |v| v.to_string()),
                    evidence(&g.evidence)
                ),
            );
        }
    }
    section(out, "Shared and piles");
    line(
        out,
        format!(
            "Shared {} | {}",
            set(&s.shared.cards, |id| card(s, id)),
            evidence(&s.shared.evidence)
        ),
    );
    for (name, pile) in piles(s) {
        line(
            out,
            format!(
                "{name} · cards {} · count {} · face {} | {}",
                set(&pile.cards, |id| card(s, id)),
                knowledge(&pile.count, |v| v.to_string()),
                knowledge(&pile.face, |v| format!("{v:?}")),
                evidence(&pile.evidence)
            ),
        );
    }
    section(out, "Current observations and questions");
    for d in s
        .decisions
        .iter()
        .filter(|d| d.kind != DecisionKind::Option)
    {
        line(out, decision(d, s));
    }
    section(out, "Card registry");
    for c in &s.cards {
        line(
            out,
            format!(
                "{} · {} · kind {} · number {} · variant {} · area {} | {}",
                literal(&c.id.0),
                knowledge(&c.title, |v| literal(v)),
                knowledge(&c.kind, |v| format!("{v:?}")),
                knowledge(&c.printed_number, |v| literal(&v.0)),
                knowledge(&c.variant, |v| literal(v)),
                knowledge(&c.area, |v| literal(v)),
                evidence(&c.evidence)
            ),
        );
    }
    section(out, "Sources");
    for source in &s.sources {
        line(
            out,
            format!(
                "{} · {:?} · {} · SHA-256 {}",
                literal(&source.id.0),
                source.kind,
                literal(&source.label),
                source
                    .sha256
                    .as_deref()
                    .map(literal)
                    .unwrap_or_else(|| "unrecorded".into())
            ),
        );
    }
    line(
        out,
        format!("Checkpoint evidence: {}", evidence(&s.evidence)),
    );
}

fn piles(s: &SnapshotData) -> [(&'static str, &Pile); 6] {
    [
        ("Action deck", &s.piles.action_deck),
        ("Discard", &s.piles.discard),
        ("Past", &s.piles.past),
        ("Banished", &s.piles.banished),
        ("Adventure deck", &s.piles.adventure_deck),
        ("Exploration deck", &s.piles.exploration_deck),
    ]
}

// Evidence is traversed explicitly, including alternatives inside knowledge
// fields. Clones used for comparison never cross the validation boundary.
trait Tracked: Clone + PartialEq {
    fn visit(&mut self, f: &mut dyn FnMut(&mut Evidence));
}

fn visit_knowledge<T>(k: &mut Knowledge<T>, f: &mut dyn FnMut(&mut Evidence)) {
    if let Knowledge::Conflicted { alternatives, .. } = k {
        for alt in alternatives {
            f(&mut alt.evidence);
        }
    }
}

macro_rules! tracked {
    ($ty:ty, [$($knowledge:ident),*], $evidence:ident) => {
        impl Tracked for $ty {
            fn visit(&mut self, f: &mut dyn FnMut(&mut Evidence)) {
                $(visit_knowledge(&mut self.$knowledge, f);)*
                f(&mut self.$evidence);
            }
        }
    };
}
tracked!(Card, [kind, printed_number, variant, area, title], evidence);
tracked!(Placement, [position, attached_to], evidence);
tracked!(Connection, [], evidence);
tracked!(Figure, [terrain_id], evidence);
tracked!(ItemGroup, [top_card, durability], evidence);
tracked!(Decision, [], evidence);
tracked!(Pile, [count, face], evidence);

#[derive(Clone, PartialEq)]
struct PlayerView {
    id: EntityId,
    label: String,
    character_card: Knowledge<EntityId>,
    hand: ObservedSet<EntityId>,
    inventory: ObservedSet<EntityId>,
    evidence: Evidence,
}

impl Tracked for PlayerView {
    fn visit(&mut self, f: &mut dyn FnMut(&mut Evidence)) {
        visit_knowledge(&mut self.character_card, f);
        f(&mut self.evidence);
    }
}

#[derive(Clone, PartialEq)]
struct OwnedGroup {
    owner: EntityId,
    group: ItemGroup,
}

impl Tracked for OwnedGroup {
    fn visit(&mut self, f: &mut dyn FnMut(&mut Evidence)) {
        self.group.visit(f);
    }
}

fn player_views(s: &SnapshotData) -> Vec<PlayerView> {
    s.players
        .iter()
        .map(|p| PlayerView {
            id: p.id.clone(),
            label: p.label.clone(),
            character_card: p.character_card.clone(),
            hand: p.hand.clone(),
            inventory: ObservedSet {
                completeness: p.inventory.completeness,
                items: p.inventory.items.iter().map(|g| g.id.clone()).collect(),
            },
            evidence: p.evidence.clone(),
        })
        .collect()
}

fn owned_groups(s: &SnapshotData) -> Vec<OwnedGroup> {
    s.players
        .iter()
        .flat_map(|p| {
            p.inventory.items.iter().map(|g| OwnedGroup {
                owner: p.id.clone(),
                group: g.clone(),
            })
        })
        .collect()
}

fn projection<T: Tracked>(v: &T) -> (T, Vec<Evidence>) {
    let mut facts = v.clone();
    let mut evidence = Vec::new();
    facts.visit(&mut |e| {
        evidence.push(e.clone());
        *e = Evidence {
            basis: Basis::Observed,
            source_refs: vec![],
            rule_ids: vec![],
            note: String::new(),
        };
    });
    (facts, evidence)
}

// Describe knowledge without mixing provenance into the factual comparison.
fn plain<T>(k: &Knowledge<T>, show: impl Fn(&T) -> String) -> String {
    match k {
        Knowledge::Known { value } => show(value),
        Knowledge::Unknown { reason } => format!("unknown ({})", literal(reason)),
        Knowledge::NotApplicable { reason } => format!("not applicable ({})", literal(reason)),
        Knowledge::Conflicted {
            reason,
            alternatives,
        } => format!(
            "conflicted ({}) [{}]",
            literal(reason),
            alternatives
                .iter()
                .map(|a| show(&a.value))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

fn decision_facts(d: &Decision) -> String {
    let refs = d
        .number_refs
        .iter()
        .map(|r| format!("{} ({:?})", literal(&r.number.0), r.role))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "{:?} · {} · cards [{}] · rules [{}] · references [{}]",
        d.kind,
        literal(&d.text),
        ids(&d.card_ids),
        ids(&d.rule_ids),
        refs
    )
}

fn evidence_change(out: &mut String, name: &str, a: &[Evidence], b: &[Evidence]) {
    if a != b {
        let show =
            |values: &[Evidence]| values.iter().map(evidence).collect::<Vec<_>>().join(" || ");
        line(
            out,
            format!(
                "{name} · evidence updated · earlier [{}] · here [{}]",
                show(a),
                show(b)
            ),
        );
    }
}

fn diff<T: Tracked>(
    out: &mut String,
    provenance: &mut String,
    name: &str,
    a: &[T],
    b: &[T],
    id: impl Fn(&T) -> &EntityId,
    describe: impl Fn(&T) -> String,
) {
    let old: BTreeMap<_, _> = a.iter().map(|v| (id(v).0.as_str(), v)).collect();
    let new: BTreeMap<_, _> = b.iter().map(|v| (id(v).0.as_str(), v)).collect();
    for (key, value) in &new {
        let label = format!("{name} {}", literal(key));
        if let Some(prior) = old.get(key) {
            let (before, ea) = projection(*prior);
            let (after, eb) = projection(*value);
            if before != after {
                line(
                    out,
                    format!(
                        "{label} · knowledge changed · earlier {} · here {}",
                        describe(&before),
                        describe(&after)
                    ),
                );
            }
            evidence_change(provenance, &label, &ea, &eb);
        } else {
            line(
                out,
                format!("{label} · newly recorded · {}", describe(value)),
            );
        }
    }
    for (key, prior) in old.iter().filter(|(key, _)| !new.contains_key(*key)) {
        line(
            out,
            format!(
                "{name} {} · not recorded here · earlier {}",
                literal(key),
                describe(prior)
            ),
        );
    }
}

fn coverage<T>(out: &mut String, name: &str, a: &ObservedSet<T>, b: &ObservedSet<T>) {
    if a.completeness != b.completeness {
        line(
            out,
            format!(
                "{name} coverage · {:?} → {:?}",
                a.completeness, b.completeness
            ),
        );
    }
}

fn changes(out: &mut String, a: &SnapshotData, b: &SnapshotData) {
    section(out, "Changes in recorded knowledge");
    line(
        out,
        "Comparison with the preceding checkpoint. Differences describe records and do not establish actions or causes.",
    );
    let mut facts = String::new();
    let mut provenance = String::new();
    diff(
        &mut facts,
        &mut provenance,
        "Card",
        &a.cards,
        &b.cards,
        |v| &v.id,
        |v| {
            format!(
                "{} / {} · kind {} · variant {} · area {}",
                plain(&v.title, |x| literal(x)),
                plain(&v.printed_number, |x| literal(&x.0)),
                plain(&v.kind, |x| format!("{x:?}")),
                plain(&v.variant, |x| literal(x)),
                plain(&v.area, |x| literal(x))
            )
        },
    );
    diff(
        &mut facts,
        &mut provenance,
        "Placement",
        &a.board.placements.items,
        &b.board.placements.items,
        |v| &v.id,
        |v| {
            format!(
                "{} · {:?} · position {} · attachment {}",
                literal(&v.card_id.0),
                v.kind,
                plain(&v.position, |p| format!("({}, {})", p.x, p.y)),
                plain(&v.attached_to, |x| literal(&x.0))
            )
        },
    );
    diff(
        &mut facts,
        &mut provenance,
        "Connection",
        &a.board.connections.items,
        &b.board.connections.items,
        |v| &v.id,
        |v| {
            format!(
                "{} ↔ {} · {:?}",
                literal(&v.from.0),
                literal(&v.to.0),
                v.kind
            )
        },
    );
    diff(
        &mut facts,
        &mut provenance,
        "Figure",
        &a.board.figures.items,
        &b.board.figures.items,
        |v| &v.id,
        |v| {
            format!(
                "player {} · terrain {}",
                literal(&v.player_id.0),
                plain(&v.terrain_id, |x| literal(&x.0))
            )
        },
    );
    diff(
        &mut facts,
        &mut provenance,
        "Player",
        &player_views(a),
        &player_views(b),
        |v| &v.id,
        |v| {
            format!(
                "{} · character {} · hand {} · inventory {}",
                literal(&v.label),
                plain(&v.character_card, |x| literal(&x.0)),
                set(&v.hand, |x| literal(&x.0)),
                set(&v.inventory, |x| literal(&x.0))
            )
        },
    );
    diff(
        &mut facts,
        &mut provenance,
        "Item group",
        &owned_groups(a),
        &owned_groups(b),
        |v| &v.group.id,
        |v| {
            format!(
                "owner {} · cards {} · top {} · durability {}",
                literal(&v.owner.0),
                set(&v.group.cards, |x| literal(&x.0)),
                plain(&v.group.top_card, |x| literal(&x.0)),
                plain(&v.group.durability, |x| x.to_string())
            )
        },
    );
    diff(
        &mut facts,
        &mut provenance,
        "Decision",
        &a.decisions,
        &b.decisions,
        |v| &v.id,
        decision_facts,
    );
    coverage(
        &mut facts,
        "Placements",
        &a.board.placements,
        &b.board.placements,
    );
    coverage(
        &mut facts,
        "Connections",
        &a.board.connections,
        &b.board.connections,
    );
    coverage(&mut facts, "Figures", &a.board.figures, &b.board.figures);
    coverage(&mut facts, "Shared cards", &a.shared.cards, &b.shared.cards);
    if a.shared.cards.items != b.shared.cards.items {
        line(
            &mut facts,
            format!(
                "Shared cards · knowledge changed · earlier {} · here {}",
                set(&a.shared.cards, |x| literal(&x.0)),
                set(&b.shared.cards, |x| literal(&x.0))
            ),
        );
    }
    evidence_change(
        &mut provenance,
        "Checkpoint",
        std::slice::from_ref(&a.evidence),
        std::slice::from_ref(&b.evidence),
    );
    evidence_change(
        &mut provenance,
        "Board",
        std::slice::from_ref(&a.board.evidence),
        std::slice::from_ref(&b.board.evidence),
    );
    evidence_change(
        &mut provenance,
        "Shared",
        std::slice::from_ref(&a.shared.evidence),
        std::slice::from_ref(&b.shared.evidence),
    );
    for ((name, old), (_, new)) in piles(a).into_iter().zip(piles(b)) {
        let (before, ea) = projection(old);
        let (after, eb) = projection(new);
        let describe = |p: &Pile| {
            format!(
                "cards {} · count {} · face {}",
                set(&p.cards, |x| literal(&x.0)),
                plain(&p.count, |x| x.to_string()),
                plain(&p.face, |x| format!("{x:?}"))
            )
        };
        if before != after {
            line(
                &mut facts,
                format!(
                    "{name} · knowledge changed · earlier {} · here {}",
                    describe(&before),
                    describe(&after)
                ),
            );
        }
        evidence_change(&mut provenance, name, &ea, &eb);
    }
    if a.checkpoint != b.checkpoint {
        let mut old = a.checkpoint.clone();
        let mut new = b.checkpoint.clone();
        let mut ea = vec![];
        let mut eb = vec![];
        visit_knowledge(&mut old, &mut |e| {
            ea.push(e.clone());
            *e = Evidence {
                basis: Basis::Observed,
                source_refs: vec![],
                rule_ids: vec![],
                note: String::new(),
            };
        });
        visit_knowledge(&mut new, &mut |e| {
            eb.push(e.clone());
            *e = Evidence {
                basis: Basis::Observed,
                source_refs: vec![],
                rule_ids: vec![],
                note: String::new(),
            };
        });
        if old != new {
            line(
                &mut facts,
                format!(
                    "Checkpoint type · knowledge changed · earlier {} · here {}",
                    plain(&old, |x| format!("{x:?}")),
                    plain(&new, |x| format!("{x:?}"))
                ),
            );
        }
        evidence_change(&mut provenance, "Checkpoint alternatives", &ea, &eb);
    }
    if facts.is_empty() {
        line(out, "No factual or coverage differences recorded.");
    } else {
        out.push_str(&facts);
    }
    section(out, "Source catalogue changes");
    let mut catalogue = String::new();
    let source = |v: &Source| {
        format!(
            "{:?} · {} · SHA-256 {}",
            v.kind,
            literal(&v.label),
            v.sha256
                .as_deref()
                .map(literal)
                .unwrap_or_else(|| "unrecorded".into())
        )
    };
    for v in &b.sources {
        match a.sources.iter().find(|old| old.id == v.id) {
            None => line(
                &mut catalogue,
                format!("{} · newly recorded · {}", literal(&v.id.0), source(v)),
            ),
            Some(old) if old != v => line(
                &mut catalogue,
                format!(
                    "{} · earlier {} · here {}",
                    literal(&v.id.0),
                    source(old),
                    source(v)
                ),
            ),
            _ => (),
        }
    }
    for old in a
        .sources
        .iter()
        .filter(|v| !b.sources.iter().any(|n| n.id == v.id))
    {
        line(
            &mut catalogue,
            format!(
                "{} · not recorded here · earlier {}",
                literal(&old.id.0),
                source(old)
            ),
        );
    }
    if catalogue.is_empty() {
        line(out, "No source catalogue changes recorded.");
    } else {
        out.push_str(&catalogue);
    }
    section(out, "Evidence updates");
    if provenance.is_empty() {
        line(out, "No evidence updates recorded for matched records.");
    } else {
        out.push_str(&provenance);
    }
}

fn brief_knowledge<T>(k: &Knowledge<T>, show: impl Fn(&T) -> String) -> String {
    match k {
        Knowledge::Known { value } => show(value),
        Knowledge::Unknown { .. } => "unknown".into(),
        Knowledge::NotApplicable { .. } => "not applicable".into(),
        Knowledge::Conflicted { alternatives, .. } => format!(
            "conflicted ({})",
            alternatives
                .iter()
                .map(|a| show(&a.value))
                .collect::<Vec<_>>()
                .join(" / ")
        ),
    }
}

fn brief_card(s: &SnapshotData, id: &EntityId) -> String {
    let Some(c) = s.cards.iter().find(|c| c.id == *id) else {
        return literal(&id.0);
    };
    let title = match &c.title {
        Knowledge::NotApplicable { .. } | Knowledge::Unknown { .. } => literal(&c.id.0),
        _ => brief_knowledge(&c.title, |v| literal(v)),
    };
    match &c.printed_number {
        Knowledge::Known { value } => format!("{title} ({})", literal(&value.0)),
        _ => title,
    }
}

fn brief_set<T>(s: &ObservedSet<T>, show: impl Fn(&T) -> String) -> String {
    let items = s.items.iter().map(show).collect::<Vec<_>>().join(", ");
    match (s.completeness, items.is_empty()) {
        (Completeness::Unknown, _) => "unknown".into(),
        (Completeness::Complete, true) => "empty".into(),
        (Completeness::Partial, true) => "partial, none recorded".into(),
        (Completeness::Partial, _) => format!("{items} (partial)"),
        (Completeness::Complete, _) => items,
    }
}

fn overview(out: &mut String, s: &SnapshotData, earlier_unresolved: usize) {
    section(out, "At the table");
    for f in &s.board.figures.items {
        let player = s
            .players
            .iter()
            .find(|p| p.id == f.player_id)
            .map(|p| literal(&p.label))
            .unwrap_or_else(|| literal(&f.player_id.0));
        let terrain = brief_knowledge(&f.terrain_id, |id| {
            s.board
                .placements
                .items
                .iter()
                .find(|p| p.id == *id)
                .map(|p| brief_card(s, &p.card_id))
                .unwrap_or_else(|| literal(&id.0))
        });
        line(out, format!("{player} · on {terrain}"));
    }
    if s.board.figures.items.is_empty() || s.board.figures.completeness != Completeness::Complete {
        line(
            out,
            format!("Figure coverage: {:?}", s.board.figures.completeness),
        );
    }
    for p in &s.players {
        let character = brief_knowledge(&p.character_card, |id| brief_card(s, id));
        let hand = brief_set(&p.hand, |id| brief_card(s, id));
        let inventory = brief_set(&p.inventory, |g| {
            let cards = brief_set(&g.cards, |id| brief_card(s, id));
            format!(
                "{cards}, top {}, durability {}",
                brief_knowledge(&g.top_card, |id| brief_card(s, id)),
                brief_knowledge(&g.durability, |v| v.to_string())
            )
        });
        line(
            out,
            format!(
                "{} · {character} · hand {hand} · built groups {inventory}",
                literal(&p.label)
            ),
        );
    }
    section(out, "Next decision");
    let conventions: Vec<_> = s
        .decisions
        .iter()
        .filter(|d| d.evidence.basis == Basis::HouseConvention)
        .collect();
    for d in conventions {
        line(out, format!("Table convention · {}", literal(&d.text)));
    }
    let options: Vec<_> = s
        .decisions
        .iter()
        .filter(|d| d.kind == DecisionKind::Option)
        .collect();
    if options.is_empty() {
        line(out, "No current options recorded.");
    }
    for d in options {
        let refs = d
            .number_refs
            .iter()
            .map(|r| format!("{} ({:?})", literal(&r.number.0), r.role))
            .collect::<Vec<_>>()
            .join(", ");
        let suffix = if refs.is_empty() {
            String::new()
        } else {
            format!(" · references {refs}")
        };
        line(out, format!("{}{suffix}", literal(&d.text)));
    }
    if earlier_unresolved > 0 {
        line(
            out,
            format!(
                "{earlier_unresolved} earlier unresolved observation(s) remain in the historical section."
            ),
        );
    } else {
        line(out, "No earlier unresolved observations recorded.");
    }
    section(out, "Detailed records and evidence");
    for d in s
        .decisions
        .iter()
        .filter(|d| d.kind == DecisionKind::Option || d.evidence.basis == Basis::HouseConvention)
    {
        line(out, decision(d, s));
    }
}

/// Render a deterministic human recovery report for the selected checkpoint.
///
/// # Errors
/// Returns NotFound for an unknown selection.
pub fn render_report(history: &History, id: Option<&str>) -> Result<String, HistoryError> {
    let selected = history.select(id)?;
    let index = history
        .snapshots()
        .iter()
        .position(|s| s.snapshot_id == selected.snapshot_id)
        .ok_or(HistoryError::NotFound)?;
    let mut out = format!(
        "# Expedition resume\n\nCheckpoint {} · {}\n\n",
        literal(&selected.snapshot_id.0),
        literal(&selected.session_date)
    );
    line(
        &mut out,
        format!(
            "Checkpoint type: {}",
            knowledge(&selected.checkpoint, |v| format!("{v:?}"))
        ),
    );
    line(
        &mut out,
        format!(
            "Record counts: {} cards, {} players, {} placements, {} figures, {} decisions",
            selected.cards.len(),
            selected.players.len(),
            selected.board.placements.items.len(),
            selected.board.figures.items.len(),
            selected.decisions.len()
        ),
    );
    line(
        &mut out,
        "Players decide what happens next. Consult physical cards and the rules for rulings. Unknown and partial records do not establish absence.",
    );
    let unresolved = history.snapshots()[..index]
        .iter()
        .flat_map(|s| s.decisions.iter())
        .filter(|d| d.kind == DecisionKind::Unresolved)
        .map(|d| &d.id)
        .collect::<HashSet<_>>()
        .len();
    overview(&mut out, selected, unresolved);
    records(&mut out, selected);
    if index == 0 {
        section(&mut out, "Changes in recorded knowledge");
        line(&mut out, "No earlier checkpoint in this history.");
    } else {
        changes(&mut out, &history.snapshots()[index - 1], selected);
    }
    section(&mut out, "Earlier unresolved observations");
    let mut seen = HashSet::new();
    for prior in &history.snapshots()[..index] {
        for d in prior
            .decisions
            .iter()
            .filter(|d| d.kind == DecisionKind::Unresolved)
        {
            if seen.insert(&d.id) {
                line(
                    &mut out,
                    format!(
                        "At {} · {}",
                        literal(&prior.snapshot_id.0),
                        decision(d, prior)
                    ),
                );
            }
        }
    }
    if seen.is_empty() {
        line(&mut out, "No earlier unresolved observations recorded.");
    }
    line(
        &mut out,
        "Historical observations remain historical. Omission or a different outcome does not establish resolution.",
    );
    Ok(out)
}

/// Export a private Markdown report to a new explicit file.
///
/// # Errors
/// Returns an unknown selection, existing destination, or I/O failure.
/// Existing files are never overwritten.
pub fn export_report(history: &History, id: Option<&str>, path: &Path) -> Result<(), HistoryError> {
    let report = render_report(history, id)?;
    let path = destination(path)?;
    absent(&path)?;
    publish_new(&path, report.as_bytes())
}
