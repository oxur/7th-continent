//! Exact, bounded comparisons for explicitly supplied Action Deck profiles.

use super::{
    Answer, AnswerDetails, Command, InclusiveRange, QueryError, Reply, RuleBook, Status,
    SuccessModifiers, SuccessSymbols, score_successes, scoring::score_doubled,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap},
    fmt, fs,
    io::Read,
    path::Path,
};

const MAX_BYTES: u64 = 65_536;
const MAX_CARDS: u32 = 100;
const MAX_STATES: usize = 200_000;
const MAX_TRANSITIONS: u64 = 5_000_000;

fn invalid(detail: &str) -> QueryError {
    QueryError::InvalidInput {
        detail: detail.into(),
    }
}

/// A multiplicity of physical cards sharing all draw-strip symbols.
#[derive(Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct DrawGroup {
    /// Number of such cards.
    pub count: u32,
    /// Full stars per card.
    pub whole: u32,
    /// Left halves per card.
    pub left: u32,
    /// Right halves per card.
    pub right: u32,
    /// Lucky 7s per card.
    pub sevens: u32,
}

/// An explicit joint profile of the remaining Action Deck.
#[derive(Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct DrawProfile {
    /// Profile schema version.
    pub schema_version: u32,
    /// A human-readable label.
    pub label: String,
    /// Declared number of cards in the pile.
    pub remaining: u32,
    /// Whether all cards are represented.
    pub complete: bool,
    /// Whether card order is known or constrained.
    pub ordered: bool,
    /// Joint symbol counts, including blanks.
    pub groups: Vec<DrawGroup>,
}

impl fmt::Debug for DrawProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DrawProfile")
    }
}

impl DrawProfile {
    /// Parse a bounded JSON profile and validate its primitive counts.
    ///
    /// # Errors
    /// Returns invalid input for malformed, oversized or overflowing profiles.
    pub fn parse(bytes: &[u8]) -> Result<Self, QueryError> {
        if bytes.len() as u64 > MAX_BYTES {
            return Err(invalid("profile exceeds 64 KiB"));
        }
        let profile: Self =
            serde_json::from_slice(bytes).map_err(|_| invalid("invalid profile JSON or schema"))?;
        profile.validate()?;
        Ok(profile)
    }

    /// Read an explicit regular, non-symlink profile file.
    ///
    /// # Errors
    /// Returns an I/O error for an unavailable file or invalid input for an unsafe file or profile.
    pub fn load(path: &Path) -> Result<Self, QueryError> {
        let io_error = |source| QueryError::Io {
            path: "profile".into(),
            source,
        };
        let meta = fs::symlink_metadata(path).map_err(io_error)?;
        if !meta.file_type().is_file() || meta.file_type().is_symlink() {
            return Err(invalid("profile must be a regular non-symlink file"));
        }
        if meta.len() > MAX_BYTES {
            return Err(invalid("profile exceeds 64 KiB"));
        }
        let file = fs::File::open(path).map_err(io_error)?;
        if !file.metadata().map_err(io_error)?.is_file() {
            return Err(invalid("profile must be a regular non-symlink file"));
        }
        let mut bytes = Vec::new();
        file.take(MAX_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(io_error)?;
        Self::parse(&bytes)
    }

    fn totals(&self) -> Result<(u32, SuccessSymbols), QueryError> {
        if self.schema_version != 1
            || self.label.trim().is_empty()
            || self.label.chars().count() > 128
            || self.groups.len() > 128
        {
            return Err(invalid(
                "profile requires version 1, a label of 1–128 characters and at most 128 groups",
            ));
        }
        let overflow = || invalid("profile counts exceed the supported u32 range");
        let mut count = 0u32;
        let mut symbols = SuccessSymbols::default();
        for g in &self.groups {
            count = count.checked_add(g.count).ok_or_else(overflow)?;
            for (total, per_card) in [
                (&mut symbols.whole, g.whole),
                (&mut symbols.left, g.left),
                (&mut symbols.right, g.right),
                (&mut symbols.sevens, g.sevens),
            ] {
                *total = total
                    .checked_add(per_card.checked_mul(g.count).ok_or_else(overflow)?)
                    .ok_or_else(overflow)?;
            }
        }
        Ok((count, symbols))
    }

    /// Validate schema and aggregate symbol counts.
    ///
    /// # Errors
    /// Returns invalid input for invalid fields or overflowing counts.
    pub fn validate(&self) -> Result<(), QueryError> {
        self.totals().map(|_| ())
    }
}

/// Explicit model inputs. No profile is loaded implicitly.
#[derive(Clone, PartialEq, Eq)]
pub struct ModelOddsRequest {
    /// Joint card profile.
    pub profile: DrawProfile,
    /// Inclusive draw sizes.
    pub cards: InclusiveRange,
    /// Inclusive success thresholds.
    pub stars: InclusiveRange,
    /// Confirmed and unresolved effects.
    pub modifiers: SuccessModifiers,
    /// Final minimum cost, when known.
    pub minimum: Option<u32>,
    /// Only the exact final cost is permitted.
    pub locked: bool,
}

impl fmt::Debug for ModelOddsRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelOddsRequest")
    }
}

impl ModelOddsRequest {
    /// Validate bounds and shared scoring before computing any hands.
    ///
    /// # Errors
    /// Returns invalid input for invalid ranges, profile fields or scoring overflow.
    pub fn validate(&self) -> Result<(), QueryError> {
        self.cards.validate()?;
        self.stars.validate()?;
        let cells = (u64::from(self.cards.end) - u64::from(self.cards.start) + 1)
            * (u64::from(self.stars.end) - u64::from(self.stars.start) + 1);
        if cells > 4096 {
            return Err(invalid("model grid exceeds 4096 cells"));
        }
        let (_, symbols) = self.profile.totals()?;
        score_successes(&symbols, &self.modifiers)?;
        Ok(())
    }
}

/// Availability of a modelled cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelResult {
    /// Final probability calculated.
    Computed,
    /// Only known effects can be calculated.
    BaseOnly,
    /// Draw would enter the Discard Pile.
    CrossesDiscard,
    /// Draw is below the supplied minimum.
    BelowMinimum,
    /// A lock permits only the supplied cost.
    Locked,
    /// A lock was supplied without a cost.
    UnknownCost,
    /// The profile is incomplete.
    IncompleteProfile,
    /// Declared and supplied counts conflict.
    ContradictoryProfile,
    /// The pile is ordered.
    OrderedPile,
    /// Exact computation exceeds the supported budget.
    ResourceLimit,
}

/// Exact physical hand counts and their display percentage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExactProbability {
    /// Winning hands, in decimal.
    pub winning_hands: String,
    /// All physical hands, in decimal.
    pub total_hands: String,
    /// Rounded percentage with honest extreme guards.
    pub display: String,
}

/// Exact gain in percentage points.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExactGain {
    /// Numerator of the percentage-point ratio.
    pub numerator: String,
    /// Denominator of the percentage-point ratio.
    pub denominator: String,
    /// Rounded percentage-point display.
    pub display: String,
}

/// A requested draw and threshold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ModelRow {
    /// Draw size.
    pub cards: u32,
    /// Required successes.
    pub stars: u32,
    /// Cards remaining when the draw stays in the pile.
    pub remaining: Option<u32>,
    /// Availability and finality.
    pub result: ModelResult,
    /// Final probability.
    pub probability: Option<ExactProbability>,
    /// Final gain over the preceding requested draw.
    pub gain: Option<ExactGain>,
    /// Known-effects probability when effects remain unresolved.
    pub base_probability: Option<ExactProbability>,
    /// Known-effects gain when effects remain unresolved.
    pub base_gain: Option<ExactGain>,
}

/// A comparison conditional on the supplied joint profile.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct ModelOddsAnswer {
    /// Grounding and presentation details.
    #[serde(flatten)]
    pub details: AnswerDetails,
    /// Supplied profile label.
    pub profile_label: String,
    /// Declared pile size.
    pub declared_size: u32,
    /// Sum of supplied group counts.
    pub profiled_size: u32,
    /// Supplied effects.
    pub modifiers: SuccessModifiers,
    /// Supplied final minimum.
    pub minimum: Option<u32>,
    /// Whether the action is locked.
    pub locked: bool,
    /// Requested draw range.
    pub cards: InclusiveRange,
    /// Requested threshold range.
    pub stars: InclusiveRange,
    /// Ordered by draw size, then threshold.
    pub rows: Vec<ModelRow>,
    /// Model assumptions and limits.
    pub assumptions: Vec<String>,
}

impl fmt::Debug for ModelOddsAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelOddsAnswer")
    }
}

fn choose(n: u32, k: u32) -> Option<u128> {
    if k > n {
        return Some(0);
    }
    let k = k.min(n - k);
    let mut value = 1u128;
    for j in 1..=k {
        value = value.checked_mul(u128::from(n - k + j))? / u128::from(j);
    }
    Some(value)
}

// Each state retains draw count, doubled symbol total and signed half imbalance.
// This is sufficient for the same complementary-half score used by tally.
type State = (u32, u64, i64);
type Distribution = Vec<Vec<(u32, u128)>>;

fn distribution(
    profile: &DrawProfile,
    modifiers: SuccessModifiers,
    max_draw: u32,
) -> Option<Distribution> {
    let mut groups = BTreeMap::new();
    for g in &profile.groups {
        if g.count != 0 {
            let count = groups
                .entry((g.whole, g.left, g.right, g.sevens))
                .or_insert(0u32);
            *count = count.checked_add(g.count)?;
        }
    }
    let mut states: HashMap<State, u128> = HashMap::from([((0, 0, 0), 1u128)]);
    let mut transitions = 0u64;
    for ((whole, left, right, sevens), count) in groups {
        let seven = u64::from(sevens).checked_mul(u64::from(modifiers.seven_bonus))?;
        let total = u64::from(whole)
            .checked_add(seven)?
            .checked_mul(2)?
            .checked_add(u64::from(left))?
            .checked_add(u64::from(right))?;
        let diff = i64::from(left) - i64::from(right);
        let weights: Vec<_> = (0..=count.min(max_draw))
            .map(|j| choose(count, j))
            .collect::<Option<_>>()?;
        let mut next: HashMap<State, u128> = HashMap::new();
        for (&(k, t, d), &ways) in &states {
            for j in 0..=count.min(max_draw - k) {
                transitions = transitions.checked_add(1)?;
                if transitions > MAX_TRANSITIONS {
                    return None;
                }
                let key = (
                    k + j,
                    t.checked_add(total.checked_mul(u64::from(j))?)?,
                    d.checked_add(diff.checked_mul(i64::from(j))?)?,
                );
                let weight = ways.checked_mul(weights[j as usize])?;
                if let Some(existing) = next.get_mut(&key) {
                    *existing = existing.checked_add(weight)?;
                } else {
                    if next.len() >= MAX_STATES {
                        return None;
                    }
                    next.insert(key, weight);
                }
            }
        }
        states = next;
    }
    let mut scores: Vec<BTreeMap<u32, u128>> = (0..=max_draw).map(|_| BTreeMap::new()).collect();
    for ((k, total, diff), ways) in states {
        let score = score_doubled(total, diff, modifiers.bonus).ok()?;
        let count = scores[k as usize].entry(score).or_default();
        *count = count.checked_add(ways)?;
    }
    let mut result = Vec::with_capacity(scores.len());
    for (k, scores) in scores.into_iter().enumerate() {
        let mass = scores.values().try_fold(0u128, |a, b| a.checked_add(*b))?;
        if mass != choose(profile.remaining, k as u32)? {
            return None;
        }
        // Store suffix mass for quick threshold queries.
        let mut suffix = 0u128;
        let mut row = Vec::with_capacity(scores.len());
        for (score, count) in scores.into_iter().rev() {
            suffix = suffix.checked_add(count)?;
            row.push((score, suffix));
        }
        row.reverse();
        result.push(row);
    }
    Some(result)
}

fn decimal_hundredths(n: u128) -> String {
    format!("{}.{:02}", n / 100, n % 100)
}

fn probability(w: u128, total: u128) -> Option<ExactProbability> {
    let display = if w == 0 {
        "0%".into()
    } else if w == total {
        "100%".into()
    } else {
        let rounded = w.checked_mul(10_000)?.checked_add(total / 2)? / total;
        match rounded {
            0 => "<0.01%".into(),
            10_000 => ">99.99%".into(),
            n => format!("{}%", decimal_hundredths(n)),
        }
    };
    Some(ExactProbability {
        winning_hands: w.to_string(),
        total_hands: total.to_string(),
        display,
    })
}

fn gain(n: u32, k: u32, w: u128, prev: u128, total: u128) -> Option<ExactGain> {
    let den = u128::from(k).checked_mul(total)?;
    let diff = u128::from(k)
        .checked_mul(w)?
        .checked_sub(u128::from(n - k + 1).checked_mul(prev)?)?;
    let num = diff.checked_mul(100)?;
    let rounded = num.checked_mul(100)?.checked_add(den / 2)? / den;
    let display = if num == 0 {
        "0.00 pp".into()
    } else if rounded == 0 {
        "<0.01 pp".into()
    } else {
        format!("+{} pp", decimal_hundredths(rounded))
    };
    Some(ExactGain {
        numerator: num.to_string(),
        denominator: den.to_string(),
        display,
    })
}

fn threshold_count(row: &[(u32, u128)], stars: u32) -> u128 {
    let i = row.partition_point(|(score, _)| *score < stars);
    row.get(i).map_or(0, |(_, count)| *count)
}

impl RuleBook {
    /// Compare exact odds for an explicit shuffled Action Deck profile.
    ///
    /// # Errors
    /// Returns invalid input for malformed ranges, profile counts or scoring overflow.
    pub fn modelled_odds(&self, request: &ModelOddsRequest) -> Result<Reply, QueryError> {
        request.validate()?;
        let profile = &request.profile;
        let (count, full_symbols) = profile.totals()?;
        let n = profile.remaining;
        let profile_error = if count > n || (profile.complete && count != n) {
            Some(ModelResult::ContradictoryProfile)
        } else if !profile.complete {
            Some(ModelResult::IncompleteProfile)
        } else if profile.ordered {
            Some(ModelResult::OrderedPile)
        } else if n > MAX_CARDS {
            Some(ModelResult::ResourceLimit)
        } else {
            None
        };
        let restriction = |k| {
            if let Some(error) = profile_error {
                return Some(error);
            }
            if k > n {
                return Some(ModelResult::CrossesDiscard);
            }
            if request.locked && request.minimum.is_none() {
                return Some(ModelResult::UnknownCost);
            }
            if request.minimum.is_some_and(|m| k < m) {
                return Some(ModelResult::BelowMinimum);
            }
            if request.locked && request.minimum != Some(k) {
                return Some(ModelResult::Locked);
            }
            None
        };
        let max_intermediate = (request.cards.start..=request.cards.end)
            .filter(|&k| k > 0 && k < n && restriction(k).is_none())
            .max();
        let dist = max_intermediate.and_then(|k| distribution(profile, request.modifiers, k));
        let full_score = score_successes(&full_symbols, &request.modifiers)?.known_successes;
        let mut previous: Vec<Option<u128>> =
            vec![None; (request.stars.end - request.stars.start + 1) as usize];
        let mut rows = Vec::new();
        for k in request.cards.start..=request.cards.end {
            let reason = restriction(k).or_else(|| {
                (k != 0 && k != n && dist.is_none()).then_some(ModelResult::ResourceLimit)
            });
            for stars in request.stars.start..=request.stars.end {
                let idx = (stars - request.stars.start) as usize;
                let prev = previous[idx].take();
                let mut row = ModelRow {
                    cards: k,
                    stars,
                    remaining: if profile_error.is_none() && k <= n {
                        Some(n - k)
                    } else {
                        None
                    },
                    result: reason.unwrap_or(if request.modifiers.unresolved_effect {
                        ModelResult::BaseOnly
                    } else {
                        ModelResult::Computed
                    }),
                    probability: None,
                    gain: None,
                    base_probability: None,
                    base_gain: None,
                };
                if reason.is_none() {
                    let total = choose(n, k)
                        .ok_or_else(|| invalid("exact count exceeds supported range"))?;
                    let w = if k == 0 {
                        u128::from(request.modifiers.bonus >= stars)
                    } else if k == n {
                        u128::from(full_score >= stars)
                    } else {
                        threshold_count(
                            &dist.as_ref().expect("eligible distribution")[k as usize],
                            stars,
                        )
                    };
                    let prob = probability(w, total)
                        .ok_or_else(|| invalid("exact count exceeds supported range"))?;
                    let delta = if k > request.cards.start && k > 0 {
                        prev.map(|p| gain(n, k, w, p, total))
                            .transpose_option()
                            .ok_or_else(|| invalid("exact gain exceeds supported range"))?
                    } else {
                        None
                    };
                    if request.modifiers.unresolved_effect {
                        row.base_probability = Some(prob);
                        row.base_gain = delta;
                    } else {
                        row.probability = Some(prob);
                        row.gain = delta;
                    }
                    previous[idx] = Some(w);
                }
                rows.push(row);
            }
        }
        let mut details = self.details(
            "modelled.action-odds",
            "Modelled draw odds",
            "Exact odds for the supplied joint profile.",
            "docs/seventh.md#modelled-draw-odds",
            &[],
        );
        for id in ["rule.action-resolution", "rule.states-and-life-force"] {
            if let Some(t) = self.data.topics.iter().find(|t| t.id == id) {
                details.source_refs.extend(
                    t.source_refs
                        .iter()
                        .filter(|r| matches!(r.printed_page, Some(11 | 12 | 17 | 18)))
                        .map(super::SourceRef::from),
                );
            }
        }
        let assumptions = vec![
            "Uniformly shuffled Action Deck, drawn without replacement.".into(),
            "Only supplied effects are counted. An unresolved effect may change the total.".into(),
            "Draw costs are chosen before revealing. A supplied minimum or lock applies to the final cost.".into(),
            "Drawing beyond the Action Deck enters the Discard Pile, where a Curse can end the game.".into(),
        ];
        Ok(Reply {
            schema_version: 1,
            command: Command::Odds,
            status: if rows.iter().all(|r| r.result == ModelResult::Computed) {
                Status::Answered
            } else {
                Status::Unknown
            },
            answer: Some(Answer::ModelledOdds(Box::new(ModelOddsAnswer {
                details,
                profile_label: profile.label.clone(),
                declared_size: n,
                profiled_size: count,
                modifiers: request.modifiers,
                minimum: request.minimum,
                locked: request.locked,
                cards: request.cards,
                stars: request.stars,
                rows,
                assumptions,
            }))),
            candidates: Vec::new(),
            uncertainties: Vec::new(),
        })
    }
}

// Turn an optional checked calculation into a checked optional result.
trait TransposeOption<T> {
    fn transpose_option(self) -> Option<Option<T>>;
}
impl<T> TransposeOption<T> for Option<Option<T>> {
    fn transpose_option(self) -> Option<Option<T>> {
        match self {
            Some(Some(v)) => Some(Some(v)),
            Some(None) => None,
            None => Some(None),
        }
    }
}

fn reason(result: ModelResult) -> &'static str {
    match result {
        ModelResult::Computed => "computed",
        ModelResult::BaseOnly => "known effects only",
        ModelResult::CrossesDiscard => "crosses into discard",
        ModelResult::BelowMinimum => "below minimum",
        ModelResult::Locked => "locked to another cost",
        ModelResult::UnknownCost => "locked cost unknown",
        ModelResult::IncompleteProfile => "incomplete profile",
        ModelResult::ContradictoryProfile => "contradictory profile",
        ModelResult::OrderedPile => "ordered pile unsupported",
        ModelResult::ResourceLimit => "resource limit",
    }
}

pub(super) fn render(a: &ModelOddsAnswer) -> String {
    let label = super::expedition::legacy_literal(&a.profile_label);
    let mut lines = vec![format!(
        "Modelled before draw · {label} · {} cards",
        a.declared_size
    )];
    let effect = if a.modifiers.unresolved_effect {
        "Provisional known-effects baseline"
    } else {
        "Confirmed effects"
    };
    lines.push(format!(
        "Uniform draws without replacement · rounded display · {effect} · fixed +{}, per 7 +{}",
        a.modifiers.bonus, a.modifiers.seven_bonus
    ));
    if let Some(min) = a.minimum {
        lines.push(format!(
            "Final minimum {min} · locked {}",
            if a.locked { "yes" } else { "no" }
        ));
    } else if a.locked {
        lines.push("Locked cost unknown · legality unchecked".into());
    } else {
        lines.push("No minimum supplied · legality unchecked".into());
    }
    if a.stars.start == a.stars.end {
        lines.push(format!(
            "Draws · at least {} successes · chance · gain · left",
            a.stars.start
        ));
        for row in &a.rows {
            let p = row
                .probability
                .as_ref()
                .or(row.base_probability.as_ref())
                .map(|p| p.display.as_str())
                .unwrap_or_else(|| reason(row.result));
            let g = row
                .gain
                .as_ref()
                .or(row.base_gain.as_ref())
                .map_or("—", |g| g.display.as_str());
            let left = row.remaining.map_or_else(|| "—".into(), |n| n.to_string());
            lines.push(format!("{} · {p} · {g} · {left}", row.cards));
        }
    } else {
        let width = (a.stars.end - a.stars.start + 1) as usize;
        for rows in a.rows.chunks(width) {
            for chunk in rows.chunks(5) {
                let mut cells = Vec::new();
                for row in chunk {
                    let p = row
                        .probability
                        .as_ref()
                        .or(row.base_probability.as_ref())
                        .map(|p| p.display.as_str())
                        .unwrap_or_else(|| reason(row.result));
                    let g = row
                        .gain
                        .as_ref()
                        .or(row.base_gain.as_ref())
                        .map_or("—", |g| g.display.as_str());
                    cells.push(format!("{}: {p} ({g})", row.stars));
                }
                let left = rows[0]
                    .remaining
                    .map_or_else(|| "—".into(), |n| n.to_string());
                lines.push(format!(
                    "Draw {} cards, {left} left · {}",
                    rows[0].cards,
                    cells.join(" | ")
                ));
            }
        }
        lines.push("Entries show required successes, chance and gain in percentage points.".into());
    }
    if a.rows
        .iter()
        .any(|r| r.result == ModelResult::ContradictoryProfile)
    {
        lines.push("Reconcile the group counts with the declared pile size.".into());
    } else if a
        .rows
        .iter()
        .any(|r| r.result == ModelResult::IncompleteProfile)
    {
        lines.push("Complete the profile only from known cards and changes.".into());
    } else if a.rows.iter().any(|r| r.result == ModelResult::OrderedPile) {
        lines.push("Known card order is outside the shuffled model.".into());
    } else if a
        .rows
        .iter()
        .any(|r| r.result == ModelResult::ResourceLimit)
    {
        lines.push("The model supports at most 100 cards. Narrow the requested draws if work exceeds the limit.".into());
    }
    lines.push("Choose cost before revealing. A Curse drawn from discard can end the game. Book pp. 11–13, 17–18.".into());
    lines.join("\n")
}
