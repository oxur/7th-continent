//! Standard Action pool arithmetic over explicitly supplied counts.
use super::{
    Answer, AnswerDetails, Command, QueryError, Reply, RuleBook, Status, expedition::literal,
};
use serde::Serialize;
use std::fmt;

/// Counts supplied for a standard Action pool check.
#[derive(Clone)]
pub struct DeckRequest {
    /// Number of participating players.
    pub players: u32,
    /// Number of selected Clues.
    pub curses: u32,
    /// Named setup mode.
    pub mode: String,
    /// Action cards in the draw pile.
    pub draw: Option<u32>,
    /// Action cards in the discard pile.
    pub discard: Option<u32>,
    /// Action cards held by all players.
    pub held: Option<u32>,
    /// Individual Action cards in built items.
    pub built: Option<u32>,
    /// Action cards temporarily outside the other locations.
    pub pending: Option<u32>,
    /// Known additions to the pool.
    pub added: Option<u32>,
    /// Known removals from the pool.
    pub removed: Option<u32>,
    /// Optional whole-pool category observations.
    pub composition: Option<DeckCompositionRequest>,
}

/// Components of the printed standard opening pool.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeckRecipe {
    /// Skills common to all characters.
    pub common_skills: u32,
    /// Skills for each participating portrait.
    pub skills_per_player: u32,
    /// Skills across participating portraits.
    pub portrait_skills: u32,
    /// General death Curses.
    pub general_curses: u32,
    /// One matching Curse per selected Clue.
    pub matching_curses: u32,
    /// Opening Action pool size.
    pub opening_total: u32,
}

/// Provenance of a quantity in the comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DeckCountBasis {
    /// Entered by the caller.
    Supplied,
    /// Omitted under a stated zero assumption.
    AssumedZero,
    /// Calculated from the other locations and expected pool.
    Inferred,
    /// Not supplied or inferred.
    Unknown,
}

/// A count and its provenance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeckQuantity {
    /// Count when available.
    pub value: Option<u32>,
    /// How this count was obtained.
    pub basis: DeckCountBasis,
}

/// Locations for individual Action cards.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeckLocations {
    /// Draw pile.
    pub draw: DeckQuantity,
    /// Discard pile.
    pub discard: DeckQuantity,
    /// All players' hands.
    pub held: DeckQuantity,
    /// Action cards in item stacks.
    pub built: DeckQuantity,
    /// Temporarily revealed or set aside.
    pub pending: DeckQuantity,
}

/// Changes to the opening pool.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeckAdjustments {
    /// Added Action cards.
    pub added: DeckQuantity,
    /// Removed Action cards.
    pub removed: DeckQuantity,
}

/// Outcome of a pool count comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DeckResult {
    /// No locations supplied.
    RecipeOnly,
    /// All independently counted locations match.
    Balanced,
    /// Complete count is below expectation.
    Shortage,
    /// Complete or known partial count exceeds expectation.
    Excess,
    /// Missing locations prevent a conclusion.
    Incomplete,
    /// Draw count was inferred from the other locations.
    DrawInferred,
    /// No verified recipe for the named mode.
    UnsupportedMode,
}

/// Optional mutually exclusive counts across the entire Action pool.
#[derive(Clone)]
pub struct DeckCompositionRequest {
    /// Common initial Skills.
    pub common: Option<u32>,
    /// One count per participating portrait, in player-selected slot order.
    pub portraits: Vec<Option<u32>>,
    /// Initial Skills for nonparticipating portraits.
    pub other_portraits: Option<u32>,
    /// Curses matching selected Clues.
    pub matching_curses: Option<u32>,
    /// General death Curses.
    pub general_curses: Option<u32>,
    /// Advanced or other unclassified Action cards.
    pub exceptional: Option<u32>,
}

impl DeckCompositionRequest {
    /// Start with every category unknown.
    ///
    /// # Errors
    /// Returns InvalidInput when players is outside 1–4.
    pub fn unknown(players: u32) -> Result<Self, QueryError> {
        if !(1..=4).contains(&players) {
            return Err(invalid());
        }
        Ok(Self {
            common: None,
            portraits: vec![None; players as usize],
            other_portraits: None,
            matching_curses: None,
            general_curses: None,
            exceptional: None,
        })
    }

    fn counts(&self) -> impl Iterator<Item = Option<u32>> + '_ {
        std::iter::once(self.common)
            .chain(self.portraits.iter().copied())
            .chain([
                self.other_portraits,
                self.matching_curses,
                self.general_curses,
                self.exceptional,
            ])
    }

    fn checked_total(&self, players: u32) -> Result<u32, QueryError> {
        if self.portraits.len() != players as usize {
            return Err(invalid());
        }
        bounded(self.counts().flatten().map(u64::from).sum())
    }

    fn compare(
        &self,
        request: &DeckRequest,
        answer: &DeckAnswer,
    ) -> Result<DeckCompositionAnswer, QueryError> {
        let known_total = self.checked_total(request.players)?;
        let complete = self.counts().all(|n| n.is_some());
        let counted_total = complete.then_some(known_total);
        let standard = answer.recipe.is_some();
        let mut categories = Vec::new();
        let mut add = |id: String, label: String, observed: Option<u32>, expected: u32| {
            let opening_expected = standard.then_some(expected);
            let difference = observed
                .zip(opening_expected)
                .map(|(a, b)| i64::from(a) - i64::from(b));
            categories.push(DeckCategory {
                id,
                label,
                observed,
                opening_expected,
                difference,
            });
        };
        add("common".into(), "common Skills".into(), self.common, 35);
        for (i, count) in self.portraits.iter().enumerate() {
            add(
                format!("portrait_{}", i + 1),
                format!("portrait {}", i + 1),
                *count,
                5,
            );
        }
        add(
            "other_portraits".into(),
            "other portraits".into(),
            self.other_portraits,
            0,
        );
        add(
            "matching_curses".into(),
            "matching Curses".into(),
            self.matching_curses,
            request.curses,
        );
        add(
            "general_curses".into(),
            "general death Curses".into(),
            self.general_curses,
            4,
        );
        add(
            "exceptional".into(),
            "exceptional cards".into(),
            self.exceptional,
            0,
        );
        // The location lower bound excludes any inferred draw. A complete
        // location count exists only for independently supplied main locations.
        let locations_contradict = (complete && known_total < answer.known_total)
            || answer.counted_total.is_some_and(|n| n < known_total);
        let pool_changed = request.added.unwrap_or(0) != 0 || request.removed.unwrap_or(0) != 0;
        let result = if locations_contradict {
            DeckCompositionResult::Contradictory
        } else if !standard {
            DeckCompositionResult::UnsupportedMode
        } else if pool_changed {
            DeckCompositionResult::ChangedPool
        } else if !complete {
            DeckCompositionResult::Incomplete
        } else if categories.iter().any(|c| c.difference != Some(0)) {
            DeckCompositionResult::Mismatch
        } else {
            DeckCompositionResult::Matched
        };
        Ok(DeckCompositionAnswer {
            categories,
            known_total,
            counted_total,
            pool_changed,
            locations_contradict,
            result,
        })
    }
}

/// One mutually exclusive category compared with the opening recipe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeckCategory {
    /// Stable category identifier, including the participating portrait slot.
    pub id: String,
    /// Human-readable category.
    pub label: String,
    /// Supplied count.
    pub observed: Option<u32>,
    /// Standard opening expectation when supported.
    pub opening_expected: Option<u32>,
    /// Observed minus opening expectation.
    pub difference: Option<i64>,
}

/// Outcome of comparing categories and independent locations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DeckCompositionResult {
    /// Independent accounts cannot agree.
    Contradictory,
    /// No verified opening recipe exists for this mode.
    UnsupportedMode,
    /// Additions or removals may change current categories.
    ChangedPool,
    /// Some categories are unknown.
    Incomplete,
    /// Complete categories differ from the opening recipe.
    Mismatch,
    /// Complete categories match the opening recipe.
    Matched,
}

/// Whole-pool category observations and their opening offsets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeckCompositionAnswer {
    /// Every category, including unknown observations.
    pub categories: Vec<DeckCategory>,
    /// Sum of supplied category counts.
    pub known_total: u32,
    /// Total only when every category is supplied.
    pub counted_total: Option<u32>,
    /// A declared addition or removal is nonzero.
    pub pool_changed: bool,
    /// Independent location and category observations cannot agree.
    pub locations_contradict: bool,
    /// Comparison outcome.
    pub result: DeckCompositionResult,
}

/// A count comparison with its assumptions and source.
#[derive(Clone, PartialEq, Serialize)]
pub struct DeckAnswer {
    /// Shared source and reference information.
    #[serde(flatten)]
    pub details: AnswerDetails,
    /// Participating players.
    pub players: u32,
    /// Selected Clues.
    pub selected_curses: u32,
    /// Normalized mode.
    pub mode: String,
    /// Standard recipe when supported.
    pub recipe: Option<DeckRecipe>,
    /// Counts by location.
    pub locations: DeckLocations,
    /// Declared or assumed pool changes.
    pub adjustments: DeckAdjustments,
    /// Opening total adjusted for changes.
    pub expected_total: Option<u32>,
    /// Sum of known input locations before inference.
    pub known_total: u32,
    /// Complete independently counted total.
    pub counted_total: Option<u32>,
    /// Counted minus expected, or a lower bound for partial excess.
    pub difference: Option<i64>,
    /// Whether the difference is a lower bound.
    pub difference_is_lower_bound: bool,
    /// Comparison outcome.
    pub result: DeckResult,
    /// Counts alone never establish identities.
    pub identities_checked: bool,
    /// Explicit assumptions used in the comparison.
    pub assumptions: Vec<String>,
    /// Optional category comparison.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composition: Option<DeckCompositionAnswer>,
}

impl fmt::Debug for DeckAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeckAnswer")
    }
}

fn invalid() -> QueryError {
    QueryError::InvalidInput {
        detail: "deck counts or player/Clue ranges are invalid or exceed the supported size".into(),
    }
}

fn bounded(value: u64) -> Result<u32, QueryError> {
    u32::try_from(value).map_err(|_| invalid())
}

impl DeckRequest {
    /// Start a standard request with all counts omitted.
    pub fn standard(players: u32, curses: u32) -> Self {
        Self {
            players,
            curses,
            mode: "standard".into(),
            draw: None,
            discard: None,
            held: None,
            built: None,
            pending: None,
            added: None,
            removed: None,
            composition: None,
        }
    }

    /// Validate ranges and arithmetic before loading reference data.
    ///
    /// # Errors
    /// Returns InvalidInput for an empty mode, invalid range or overflowing total.
    pub fn validate(&self) -> Result<(), QueryError> {
        self.calculate().map(|_| ())
    }

    fn mode(&self) -> String {
        self.mode.trim().to_ascii_lowercase()
    }

    fn calculate(&self) -> Result<Calculation, QueryError> {
        let mode = self.mode();
        if !(1..=4).contains(&self.players) || self.curses == 0 || mode.is_empty() {
            return Err(invalid());
        }
        if let Some(c) = &self.composition {
            c.checked_total(self.players)?;
        }
        let known_total = bounded(
            [self.draw, self.discard, self.held, self.built, self.pending]
                .into_iter()
                .flatten()
                .map(u64::from)
                .sum(),
        )?;
        let recipe = if mode == "standard" {
            let portrait_skills = self.players * 5;
            let opening_total =
                bounded(35 + u64::from(portrait_skills) + 4 + u64::from(self.curses))?;
            Some(DeckRecipe {
                common_skills: 35,
                skills_per_player: 5,
                portrait_skills,
                general_curses: 4,
                matching_curses: self.curses,
                opening_total,
            })
        } else {
            None
        };
        let expected = recipe
            .as_ref()
            .map(|r| {
                (u64::from(r.opening_total) + u64::from(self.added.unwrap_or(0)))
                    .checked_sub(u64::from(self.removed.unwrap_or(0)))
                    .ok_or_else(invalid)
                    .and_then(bounded)
            })
            .transpose()?;
        Ok(Calculation {
            mode,
            recipe,
            expected,
            known_total,
        })
    }
}

struct Calculation {
    mode: String,
    recipe: Option<DeckRecipe>,
    expected: Option<u32>,
    known_total: u32,
}

fn quantity(value: Option<u32>, default_zero: bool) -> DeckQuantity {
    match value {
        Some(n) => DeckQuantity {
            value: Some(n),
            basis: DeckCountBasis::Supplied,
        },
        None if default_zero => DeckQuantity {
            value: Some(0),
            basis: DeckCountBasis::AssumedZero,
        },
        None => DeckQuantity {
            value: None,
            basis: DeckCountBasis::Unknown,
        },
    }
}

impl RuleBook {
    /// Compare an explicitly supplied Action pool with the standard recipe.
    ///
    /// # Errors
    /// Returns InvalidInput for invalid ranges, mode or arithmetic.
    pub fn deck(&self, request: &DeckRequest) -> Result<Reply, QueryError> {
        let c = request.calculate()?;
        let mut locations = DeckLocations {
            draw: quantity(request.draw, false),
            discard: quantity(request.discard, false),
            held: quantity(request.held, false),
            built: quantity(request.built, false),
            pending: quantity(request.pending, true),
        };
        let adjustments = DeckAdjustments {
            added: quantity(request.added, true),
            removed: quantity(request.removed, true),
        };
        let complete = [request.draw, request.discard, request.held, request.built]
            .iter()
            .all(Option::is_some);
        let counted_total = complete.then_some(c.known_total);
        let any_location = [
            request.draw,
            request.discard,
            request.held,
            request.built,
            request.pending,
        ]
        .iter()
        .any(Option::is_some);
        let mut difference = None;
        let mut lower_bound = false;
        let result = match c.expected {
            None => DeckResult::UnsupportedMode,
            Some(_) if !any_location => DeckResult::RecipeOnly,
            Some(expected) if complete => {
                let delta = i64::from(c.known_total) - i64::from(expected);
                difference = Some(delta);
                match delta.cmp(&0) {
                    std::cmp::Ordering::Less => DeckResult::Shortage,
                    std::cmp::Ordering::Equal => DeckResult::Balanced,
                    std::cmp::Ordering::Greater => DeckResult::Excess,
                }
            }
            Some(expected) if c.known_total > expected => {
                difference = Some(i64::from(c.known_total) - i64::from(expected));
                lower_bound = true;
                DeckResult::Excess
            }
            Some(expected)
                if request.draw.is_none()
                    && request.discard.is_some()
                    && request.held.is_some()
                    && request.built.is_some() =>
            {
                locations.draw = DeckQuantity {
                    value: Some(expected - c.known_total),
                    basis: DeckCountBasis::Inferred,
                };
                DeckResult::DrawInferred
            }
            Some(_) => DeckResult::Incomplete,
        };
        let mut assumptions = Vec::new();
        if request.pending.is_none() {
            assumptions.push("At rest, no Action cards are pending (assumed 0).".into());
        }
        if request.added.is_none() || request.removed.is_none() {
            assumptions.push("Unspecified additions and removals are assumed 0.".into());
        }
        let brief = self
            .briefs
            .records
            .iter()
            .find(|b| b.id == "rule.setup-and-limits")
            .expect("loaded setup brief");
        let mut refs: Vec<_> = brief.source_refs.iter().map(Into::into).collect();
        refs.sort_by_key(|r: &super::SourceRef| r.printed_page != Some(9));
        let mut answer = DeckAnswer {
            details: AnswerDetails {
                id: "query.deck".into(),
                label: "Action pool".into(),
                summary: "Count Action cards across all locations.".into(),
                source_refs: refs,
                reference_path: "rules/topics/setup-and-limits.md".into(),
                visual_routes: Vec::new(),
            },
            players: request.players,
            selected_curses: request.curses,
            mode: c.mode,
            recipe: c.recipe,
            locations,
            adjustments,
            expected_total: c.expected,
            known_total: c.known_total,
            counted_total,
            difference,
            difference_is_lower_bound: lower_bound,
            result,
            identities_checked: false,
            assumptions,
            composition: None,
        };
        answer.composition = request
            .composition
            .as_ref()
            .map(|c| c.compare(request, &answer))
            .transpose()?;
        let composition_unknown = answer.composition.as_ref().is_some_and(|c| {
            matches!(
                c.result,
                DeckCompositionResult::UnsupportedMode
                    | DeckCompositionResult::ChangedPool
                    | DeckCompositionResult::Incomplete
            )
        });
        let uncertainties = match result {
            DeckResult::UnsupportedMode => vec!["No verified recipe for this mode.".into()],
            DeckResult::Incomplete => vec!["Some Action card locations are unknown.".into()],
            _ => Vec::new(),
        };
        Ok(Reply {
            schema_version: 1,
            command: Command::Deck,
            status: if composition_unknown
                || matches!(result, DeckResult::Incomplete | DeckResult::UnsupportedMode)
            {
                Status::Unknown
            } else {
                Status::Answered
            },
            answer: Some(Answer::Deck(Box::new(answer))),
            candidates: Vec::new(),
            uncertainties,
        })
    }
}

pub(super) fn render(a: &DeckAnswer) -> String {
    let expected = a.expected_total;
    let mut lines = vec![match a.result {
        DeckResult::RecipeOnly => format!(
            "The standard opening pool has {} Action cards.",
            a.recipe.as_ref().unwrap().opening_total
        ),
        DeckResult::Balanced => format!(
            "{} of {} accounted for. Card identities remain unchecked.",
            a.known_total,
            expected.unwrap()
        ),
        DeckResult::Shortage => {
            let missing = -a.difference.unwrap();
            let wording = if missing == 1 {
                "1 card is missing".into()
            } else {
                format!("{missing} cards are missing")
            };
            format!(
                "{} of {} accounted for. {wording}.",
                a.known_total,
                expected.unwrap()
            )
        }
        DeckResult::Excess => {
            let extra = a.difference.unwrap();
            let qualifier = if a.difference_is_lower_bound {
                "At least "
            } else {
                ""
            };
            let noun = if extra == 1 { "card" } else { "cards" };
            format!(
                "{} of {} accounted for. {qualifier}{extra} extra {noun}.",
                a.known_total,
                expected.unwrap()
            )
        }
        DeckResult::Incomplete => format!(
            "{} of {} accounted for. Some locations remain unknown.",
            a.known_total,
            expected.unwrap()
        ),
        DeckResult::DrawInferred => {
            let draw = a.locations.draw.value.unwrap();
            let noun = if draw == 1 { "card" } else { "cards" };
            format!(
                "Expected draw pile {draw} {noun}, inferred from the other counts. This is not an independent check."
            )
        }
        DeckResult::UnsupportedMode => format!(
            "No verified recipe for mode {}. Check the setup instructions before comparing counts.",
            literal(&a.mode)
        ),
    }];
    if let Some(r) = &a.recipe {
        let characters = if a.players == 1 {
            "character"
        } else {
            "characters"
        };
        let curses = if r.matching_curses == 1 {
            "Curse"
        } else {
            "Curses"
        };
        lines.push(format!(
            "Opening · {} common Skills + {} Skills × {} {characters} + {} general death Curses + {} matching {curses} = {}.",
            r.common_skills, r.skills_per_player, a.players, r.general_curses,
            r.matching_curses, r.opening_total
        ));
        lines.push("Clues stay in the shared journal. Count their matching Curses. Expansion ownership does not select Clues.".into());
    }
    let show = |q: &DeckQuantity| match (q.value, q.basis) {
        (Some(n), DeckCountBasis::Inferred) => format!("{n} (inferred)"),
        (Some(n), DeckCountBasis::AssumedZero) => format!("{n} (assumed)"),
        (Some(n), _) => n.to_string(),
        _ => "unknown".into(),
    };
    if !matches!(a.result, DeckResult::RecipeOnly)
        && (a.result != DeckResult::UnsupportedMode
            || [
                &a.locations.draw,
                &a.locations.discard,
                &a.locations.held,
                &a.locations.built,
                &a.locations.pending,
            ]
            .iter()
            .any(|q| q.basis == DeckCountBasis::Supplied))
    {
        lines.push(format!(
            "Locations · draw {}, discard {}, held {}, built {}, pending {}.",
            show(&a.locations.draw),
            show(&a.locations.discard),
            show(&a.locations.held),
            show(&a.locations.built),
            show(&a.locations.pending)
        ));
    }
    if a.adjustments.added.basis == DeckCountBasis::Supplied
        || a.adjustments.removed.basis == DeckCountBasis::Supplied
    {
        let total = expected
            .map(|n| format!(" Expected pool · {n}."))
            .unwrap_or_default();
        lines.push(format!(
            "Pool changes · added {}, removed {}.{total}",
            show(&a.adjustments.added),
            show(&a.adjustments.removed)
        ));
    }
    if a.result != DeckResult::Balanced {
        lines.push("Counts cannot verify card identities.".into());
    }
    if !a.assumptions.is_empty() {
        lines.push(a.assumptions.join(" "));
    }
    lines.push(format!("Book p. 9 · {}", a.details.reference_path));
    if let Some(c) = &a.composition {
        lines.splice(1..1, composition_lines(c, a));
    }
    lines.join("\n")
}

fn composition_lines(c: &DeckCompositionAnswer, a: &DeckAnswer) -> Vec<String> {
    let result = match c.result {
        DeckCompositionResult::Contradictory => {
            let category = if c.counted_total.is_some() {
                "complete"
            } else {
                "at least"
            };
            let location = if a.counted_total.is_some() {
                "complete"
            } else {
                "at least"
            };
            format!(
                "Category and location counts contradict · categories {category} {}, locations {location} {}.",
                c.known_total, a.known_total
            )
        }
        DeckCompositionResult::UnsupportedMode => {
            "No verified opening categories for this mode.".into()
        }
        DeckCompositionResult::ChangedPool => {
            "The pool changed. Category offsets compare with opening only.".into()
        }
        DeckCompositionResult::Incomplete => "Category counts are incomplete.".into(),
        DeckCompositionResult::Mismatch => "Categories differ from the standard opening.".into(),
        DeckCompositionResult::Matched => {
            "Categories match the standard opening. Individual identities remain unchecked.".into()
        }
    };
    let mut lines = vec![result];
    let offsets: Vec<_> = c
        .categories
        .iter()
        .filter_map(|v| {
            v.difference
                .filter(|d| *d != 0)
                .map(|d| format!("{} {d:+}", v.label))
        })
        .collect();
    if !offsets.is_empty() {
        lines.push(format!("Opening offsets · {}.", offsets.join(", ")));
    }
    let missing: Vec<_> = c
        .categories
        .iter()
        .filter(|v| v.observed.is_none())
        .map(|v| v.label.as_str())
        .collect();
    if !missing.is_empty() {
        lines.push(format!("Unknown categories · {}.", missing.join(", ")));
    }
    if c.pool_changed {
        lines.push("Additions and removals do not identify which categories changed. Earned Skills may be legitimate.".into());
    }
    lines
}
