//! Selected-checkpoint presentation. Associations use physical identities only.
use crate::expedition::*;

#[derive(Clone, Copy)]
enum Link<'a> {
    Terrain(&'a Placement),
    Event(&'a Placement, Option<&'a Placement>),
    Fog(&'a Placement),
    Other(&'a EntityId),
}

fn links<'a>(s: &'a SnapshotData, d: &'a Decision) -> Vec<Link<'a>> {
    let mut seen = Vec::new();
    let mut result = Vec::new();
    for id in &d.card_ids {
        if seen.contains(&id) {
            continue;
        }
        seen.push(id);
        let placements: Vec<_> = s
            .board
            .placements
            .items
            .iter()
            .filter(|p| p.card_id == *id)
            .collect();
        if placements.is_empty() {
            result.push(Link::Other(id));
        }
        for p in placements {
            result.push(match p.kind {
                PlacementKind::Terrain => Link::Terrain(p),
                PlacementKind::Event => {
                    let terrain = match &p.attached_to {
                        Knowledge::Known { value } => s
                            .board
                            .placements
                            .items
                            .iter()
                            .find(|t| t.id == *value && t.kind == PlacementKind::Terrain),
                        _ => None,
                    };
                    Link::Event(p, terrain)
                }
                PlacementKind::Fog => Link::Fog(p),
            });
        }
    }
    result
}

/// Decisions about this physical card, including events attached to this terrain.
pub(crate) fn related(s: &SnapshotData, id: &EntityId) -> Vec<Decision> {
    s.decisions
        .iter()
        .filter(|d| {
            links(s, d).iter().any(|link| match link {
                Link::Terrain(p) => p.card_id == *id,
                Link::Fog(p) => p.card_id == *id,
                Link::Event(p, t) => p.card_id == *id || t.is_some_and(|t| t.card_id == *id),
                Link::Other(other) => *other == id,
            })
        })
        .cloned()
        .collect()
}

/// Decision identities belong to their own checkpoint.
pub(crate) fn prior_unresolved(
    prior: &[SnapshotData],
) -> impl Iterator<Item = (&SnapshotData, &Decision)> {
    prior.iter().flat_map(|s| {
        s.decisions
            .iter()
            .filter(|d| d.kind == DecisionKind::Unresolved)
            .map(move |d| (s, d))
    })
}

pub(crate) fn basis(e: &Evidence) -> &'static str {
    match e.basis {
        Basis::Observed => "observed",
        Basis::Reported => "reported",
        Basis::Inferred => "inferred",
        Basis::HouseConvention => "house convention",
    }
}

fn qualified(value: String, e: &Evidence) -> String {
    if e.basis == Basis::Inferred {
        format!("{value} (inferred)")
    } else {
        value
    }
}

/// Whole-record inference applies to an asserted value, not an unknown field.
pub(crate) fn qualify_known<T>(k: &Knowledge<T>, value: String, e: &Evidence) -> String {
    if matches!(k, Knowledge::Known { .. }) {
        qualified(value, e)
    } else {
        value
    }
}

fn knowledge<T>(k: &Knowledge<T>, show: impl Fn(&T) -> String, esc: fn(&str) -> String) -> String {
    match k {
        Knowledge::Known { value } => show(value),
        Knowledge::Unknown { reason } => format!("unknown ({})", esc(reason)),
        Knowledge::NotApplicable { .. } => "not applicable".into(),
        Knowledge::Conflicted {
            alternatives,
            reason,
        } => format!(
            "conflicted [{}] ({})",
            alternatives
                .iter()
                .map(|a| qualified(show(&a.value), &a.evidence))
                .collect::<Vec<_>>()
                .join(" / "),
            esc(reason)
        ),
    }
}

fn card(s: &SnapshotData, id: &EntityId, esc: fn(&str) -> String) -> String {
    let Some(c) = s.cards.iter().find(|c| c.id == *id) else {
        return esc(&id.0);
    };
    card_name(c, esc)
}

pub(crate) fn card_name(c: &Card, esc: fn(&str) -> String) -> String {
    let number = knowledge(&c.printed_number, |v| esc(&v.0), esc);
    let label = match &c.title {
        Knowledge::NotApplicable { .. } => number,
        k => format!("{} ({number})", knowledge(k, |v| esc(v), esc)),
    };
    qualified(label, &c.evidence)
}

pub(crate) fn terrain_label(s: &SnapshotData, id: &EntityId, esc: fn(&str) -> String) -> String {
    match s
        .board
        .placements
        .items
        .iter()
        .find(|p| p.id == *id && p.kind == PlacementKind::Terrain)
    {
        Some(p) => format!(
            "{} · {} [{}]",
            esc(&p.id.0),
            terrain(s, p, esc),
            esc(&p.card_id.0)
        ),
        None => esc(&id.0),
    }
}

/// Describe every recorded figure, retaining uncertain locations independently of coverage.
pub(crate) fn figure_lines(
    s: &SnapshotData,
    target: Option<&EntityId>,
    esc: fn(&str) -> String,
) -> Vec<String> {
    let mut lines = vec![format!(
        "Figures · {:?} coverage",
        s.board.figures.completeness
    )];
    for f in &s.board.figures.items {
        let player = s
            .players
            .iter()
            .find(|p| p.id == f.player_id)
            .map(|p| qualified(esc(&p.label), &p.evidence))
            .unwrap_or_else(|| esc(&f.player_id.0));
        let place = knowledge(&f.terrain_id, |id| terrain_label(s, id, esc), esc);
        let relation = match (&f.terrain_id, target) {
            (Knowledge::Known { value }, Some(t)) if value == t => " · on target",
            (Knowledge::Known { .. }, Some(_)) => " · elsewhere",
            (Knowledge::Conflicted { alternatives, .. }, Some(t))
                if alternatives.iter().any(|a| a.value == *t) =>
            {
                " · possible target"
            }
            (Knowledge::Conflicted { .. }, Some(_)) => " · location conflicted",
            (Knowledge::Unknown { .. }, _) => " · unlocated",
            _ => "",
        };
        lines.push(qualified(
            format!("- {player} · {place}{relation}"),
            &f.evidence,
        ));
    }
    lines
}

fn terrain(s: &SnapshotData, p: &Placement, esc: fn(&str) -> String) -> String {
    qualified(card(s, &p.card_id, esc), &p.evidence)
}

#[derive(Clone, Copy)]
enum Location<'a> {
    Character(&'a Player),
    Hand(&'a Player),
    Inventory(&'a Player, &'a ItemGroup),
    Shared(&'a Evidence),
    Pile(&'static str, &'a Pile),
}

fn location_record<'a>(s: &'a SnapshotData, id: &EntityId) -> Option<Location<'a>> {
    for p in &s.players {
        if matches!(&p.character_card, Knowledge::Known { value } if value == id) {
            return Some(Location::Character(p));
        }
        if p.hand.items.contains(id) {
            return Some(Location::Hand(p));
        }
        if let Some(g) = p.inventory.items.iter().find(|g| {
            g.cards.items.contains(id)
                || matches!(&g.top_card, Knowledge::Known { value } if value == id)
        }) {
            return Some(Location::Inventory(p, g));
        }
    }
    if s.shared.cards.items.contains(id) {
        return Some(Location::Shared(&s.shared.evidence));
    }
    for (name, pile) in piles(s) {
        if pile.cards.items.contains(id) {
            return Some(Location::Pile(name, pile));
        }
    }
    None
}

fn location(s: &SnapshotData, id: &EntityId, esc: fn(&str) -> String) -> String {
    match location_record(s, id) {
        Some(Location::Character(p)) => {
            qualified(format!("{} character", esc(&p.label)), &p.evidence)
        }
        Some(Location::Hand(p)) => qualified(format!("{} hand", esc(&p.label)), &p.evidence),
        Some(Location::Inventory(p, g)) => {
            qualified(format!("{} inventory", esc(&p.label)), &g.evidence)
        }
        Some(Location::Shared(e)) => qualified("shared".into(), e),
        Some(Location::Pile(name, pile)) => qualified(name.into(), &pile.evidence),
        None => "holder/location unknown".into(),
    }
}

fn piles(s: &SnapshotData) -> [(&'static str, &Pile); 6] {
    [
        ("action deck", &s.piles.action_deck),
        ("discard", &s.piles.discard),
        ("past", &s.piles.past),
        ("banished", &s.piles.banished),
        ("adventure deck", &s.piles.adventure_deck),
        ("exploration deck", &s.piles.exploration_deck),
    ]
}

fn context(s: &SnapshotData, link: Link<'_>, esc: fn(&str) -> String) -> String {
    match link {
        Link::Terrain(p) => format!("Terrain {} [{}]", terrain(s, p, esc), esc(&p.card_id.0)),
        Link::Event(p, Some(t)) => format!(
            "Terrain {} [{}] · attached event {} [{}] ({})",
            terrain(s, t, esc),
            esc(&t.card_id.0),
            terrain(s, p, esc),
            esc(&p.card_id.0),
            basis(&p.evidence)
        ),
        Link::Event(p, None) => format!(
            "Event {} [{}] · attachment {}",
            terrain(s, p, esc),
            esc(&p.card_id.0),
            knowledge(&p.attached_to, |id| esc(&id.0), esc)
        ),
        Link::Fog(p) => format!(
            "Fog {} [{}] · placement {} · attachment {} ({})",
            terrain(s, p, esc),
            esc(&p.card_id.0),
            esc(&p.id.0),
            knowledge(&p.attached_to, |id| esc(&id.0), esc),
            basis(&p.evidence)
        ),
        Link::Other(id) => format!(
            "{} [{}] · {}",
            card(s, id, esc),
            esc(&id.0),
            location(s, id, esc)
        ),
    }
}

fn decision(d: &Decision, esc: fn(&str) -> String) -> String {
    let mut refs = Vec::new();
    for r in &d.number_refs {
        if !refs.contains(&r) {
            refs.push(r);
        }
    }
    let suffix = if refs.is_empty() {
        String::new()
    } else {
        format!(
            " · refs {}",
            refs.iter()
                .map(|r| format!("{} ({:?})", esc(&r.number.0), r.role))
                .collect::<Vec<_>>()
                .join(", ")
        )
    };
    let kind = if d.evidence.basis == Basis::HouseConvention {
        "Table convention".into()
    } else {
        format!("{:?}", d.kind)
    };
    format!("{kind} · {} · {}{suffix}", esc(&d.text), basis(&d.evidence))
}

/// Shared overview lines. The caller supplies its own escaping for the output medium.
pub(crate) fn overview(
    s: &SnapshotData,
    prior: &[SnapshotData],
    esc: fn(&str) -> String,
    show_historical_sources: bool,
) -> Vec<String> {
    let mut lines = Vec::new();
    for f in &s.board.figures.items {
        let player = s
            .players
            .iter()
            .find(|p| p.id == f.player_id)
            .map(|p| esc(&p.label))
            .unwrap_or_else(|| esc(&f.player_id.0));
        let pos = knowledge(
            &f.terrain_id,
            |id| {
                s.board
                    .placements
                    .items
                    .iter()
                    .find(|p| p.id == *id && p.kind == PlacementKind::Terrain)
                    .map(|p| terrain(s, p, esc))
                    .unwrap_or_else(|| esc(&id.0))
            },
            esc,
        );
        lines.push(qualified(format!("{player} · on {pos}"), &f.evidence));
    }
    if s.board.figures.completeness != Completeness::Complete || s.board.figures.items.is_empty() {
        lines.push(format!(
            "Figure coverage: {:?}",
            s.board.figures.completeness
        ));
    }
    for p in &s.players {
        let hand = if p.hand.items.is_empty() {
            match p.hand.completeness {
                Completeness::Complete => "empty".into(),
                Completeness::Partial => "partial, none recorded".into(),
                Completeness::Unknown => "unknown".into(),
            }
        } else {
            let cards = p
                .hand
                .items
                .iter()
                .map(|id| card(s, id, esc))
                .collect::<Vec<_>>()
                .join(", ");
            if p.hand.completeness == Completeness::Partial {
                format!("{cards} (partial)")
            } else {
                cards
            }
        };
        let character = knowledge(&p.character_card, |id| card(s, id, esc), esc);
        lines.push(qualified(
            format!("{} · {character} · hand {hand}", esc(&p.label)),
            &p.evidence,
        ));
    }
    let mut contexts: Vec<(String, Vec<String>)> = Vec::new();
    for d in &s.decisions {
        let links = links(s, d);
        let labels = if links.is_empty() {
            vec!["No physical link recorded".into()]
        } else {
            links.into_iter().map(|l| context(s, l, esc)).collect()
        };
        for label in labels {
            if let Some((_, ds)) = contexts.iter_mut().find(|(l, _)| *l == label) {
                ds.push(decision(d, esc));
            } else {
                contexts.push((label, vec![decision(d, esc)]));
            }
        }
    }
    for (label, ds) in contexts {
        lines.push(label);
        for d in ds {
            lines.push(format!("  {d}"));
        }
    }
    if s.decisions.is_empty() {
        lines.push("No current decisions recorded; action availability unknown.".into());
    } else {
        lines.push("Unrecorded actions and availability remain unknown.".into());
    }
    let counts = piles(s)
        .iter()
        .map(|(name, p)| {
            let count = knowledge(&p.count, u32::to_string, esc);
            format!("{name} {}", qualify_known(&p.count, count, &p.evidence))
        })
        .collect::<Vec<_>>()
        .join(" · ");
    lines.push(counts);
    let mut historical = Vec::new();
    for (old, d) in prior_unresolved(prior) {
        let sources = if show_historical_sources {
            let refs = d
                .evidence
                .source_refs
                .iter()
                .map(|r| format!("{} / {}", esc(&r.source_id.0), esc(&r.locator)))
                .collect::<Vec<_>>()
                .join(", ");
            format!(" · {refs}")
        } else {
            String::new()
        };
        historical.push(format!(
            "Earlier unresolved · {} · {} · {}{}",
            esc(&old.snapshot_id.0),
            esc(&d.text),
            basis(&d.evidence),
            sources
        ));
    }
    if !historical.is_empty() {
        lines.push(format!(
            "{} earlier unresolved observation(s)",
            historical.len()
        ));
        lines.extend(historical);
    }
    lines
}

pub(crate) fn decision_context(s: &SnapshotData, d: &Decision, esc: fn(&str) -> String) -> String {
    links(s, d)
        .into_iter()
        .map(|l| context(s, l, esc))
        .collect::<Vec<_>>()
        .join(" / ")
}

/// Physical records consumed by the same links and location choices as the context text.
pub(crate) struct ContextDependencies<'a> {
    pub(crate) cards: Vec<&'a EntityId>,
    pub(crate) evidence: Vec<&'a Evidence>,
    pub(crate) attachments: Vec<&'a Knowledge<EntityId>>,
}

impl<'a> ContextDependencies<'a> {
    fn placement(&mut self, p: &'a Placement) {
        self.cards.push(&p.card_id);
        self.evidence.push(&p.evidence);
    }
}

pub(crate) fn decision_dependencies<'a>(
    s: &'a SnapshotData,
    d: &'a Decision,
) -> ContextDependencies<'a> {
    let mut deps = ContextDependencies {
        cards: Vec::new(),
        evidence: Vec::new(),
        attachments: Vec::new(),
    };
    for link in links(s, d) {
        match link {
            Link::Terrain(p) => deps.placement(p),
            Link::Event(p, Some(t)) => {
                deps.placement(p);
                deps.placement(t);
            }
            Link::Event(p, None) | Link::Fog(p) => {
                deps.placement(p);
                deps.attachments.push(&p.attached_to);
            }
            Link::Other(id) => {
                deps.cards.push(id);
                match location_record(s, id) {
                    Some(Location::Character(p) | Location::Hand(p)) => {
                        deps.evidence.push(&p.evidence)
                    }
                    Some(Location::Inventory(p, g)) => {
                        deps.evidence.push(&p.evidence);
                        deps.evidence.push(&g.evidence);
                    }
                    Some(Location::Shared(e)) => deps.evidence.push(e),
                    Some(Location::Pile(_, p)) => deps.evidence.push(&p.evidence),
                    None => {}
                }
            }
        }
    }
    deps
}
