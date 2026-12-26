//! Shared scoring for revealed Action cards.

use super::QueryError;
use serde::Serialize;

/// Symbols observed on revealed cards.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct SuccessSymbols {
    /// Full stars.
    pub whole: u32,
    /// Left half-stars.
    pub left: u32,
    /// Right half-stars.
    pub right: u32,
    /// Lucky 7 symbols.
    pub sevens: u32,
}

/// Confirmed effects and unresolved information.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct SuccessModifiers {
    /// Fixed additional successes.
    pub bonus: u32,
    /// Additional successes per revealed lucky 7.
    pub seven_bonus: u32,
    /// An effect still needs to be resolved.
    pub unresolved_effect: bool,
}

/// A score with unmatched halves and explicit finality.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SuccessScore {
    /// Complementary pairs.
    pub paired: u32,
    /// Unpaired left halves.
    pub spare_left: u32,
    /// Unpaired right halves.
    pub spare_right: u32,
    /// Full stars and complementary pairs.
    pub base_successes: u32,
    /// Confirmed successes from lucky 7s.
    pub seven_successes: u32,
    /// Base plus supplied bonuses.
    pub known_successes: u32,
    /// Final total when all effects are resolved.
    pub total_successes: Option<u32>,
}

// The doubled sum and signed half imbalance retain exactly the information
// needed to count complementary pairs. The model uses the same operation.
pub(super) fn score_doubled(total: u64, imbalance: i64, bonus: u32) -> Result<u32, QueryError> {
    let invalid = || QueryError::InvalidInput {
        detail: "success count exceeds the supported range".into(),
    };
    let paired_twice = total
        .checked_sub(imbalance.unsigned_abs())
        .ok_or_else(invalid)?;
    if paired_twice % 2 != 0 {
        return Err(invalid());
    }
    u32::try_from(paired_twice / 2)
        .ok()
        .and_then(|n| n.checked_add(bonus))
        .ok_or_else(invalid)
}

/// Score revealed symbols using only supplied effects.
///
/// # Errors
/// Returns invalid input if any reported count exceeds u32.
pub fn score_successes(
    symbols: &SuccessSymbols,
    modifiers: &SuccessModifiers,
) -> Result<SuccessScore, QueryError> {
    let invalid = || QueryError::InvalidInput {
        detail: "success count exceeds the supported range".into(),
    };
    let paired = symbols.left.min(symbols.right);
    let base_successes = symbols.whole.checked_add(paired).ok_or_else(invalid)?;
    let seven_successes = symbols
        .sevens
        .checked_mul(modifiers.seven_bonus)
        .ok_or_else(invalid)?;
    let total = 2 * (u64::from(symbols.whole) + u64::from(seven_successes))
        + u64::from(symbols.left)
        + u64::from(symbols.right);
    let imbalance = i64::from(symbols.left) - i64::from(symbols.right);
    let known_successes = score_doubled(total, imbalance, modifiers.bonus)?;
    Ok(SuccessScore {
        paired,
        spare_left: symbols.left - paired,
        spare_right: symbols.right - paired,
        base_successes,
        seven_successes,
        known_successes,
        total_successes: (!modifiers.unresolved_effect).then_some(known_successes),
    })
}

/// Inputs for a revealed-hand tally.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TallyRequest {
    /// Observed symbols.
    pub symbols: SuccessSymbols,
    /// Confirmed and unresolved effects.
    pub modifiers: SuccessModifiers,
}

impl TallyRequest {
    /// Validate the resulting score before loading reference data.
    ///
    /// # Errors
    /// Returns invalid input if the score cannot be represented.
    pub fn validate(&self) -> Result<(), QueryError> {
        score_successes(&self.symbols, &self.modifiers).map(|_| ())
    }
}

/// A tally of supplied symbols and effects.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct TallyAnswer {
    /// Grounding and presentation details.
    #[serde(flatten)]
    pub details: super::AnswerDetails,
    /// Observed symbols.
    pub symbols: SuccessSymbols,
    /// Supplied effects.
    pub modifiers: SuccessModifiers,
    /// Computed score.
    pub score: SuccessScore,
    /// Scope of the calculation.
    pub assumptions: Vec<String>,
}

impl std::fmt::Debug for TallyAnswer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TallyAnswer")
    }
}

impl super::RuleBook {
    /// Tally a revealed hand without deciding whether the action succeeds.
    ///
    /// # Errors
    /// Returns invalid input if a count cannot be represented.
    pub fn tally(&self, request: &TallyRequest) -> Result<super::Reply, QueryError> {
        let score = score_successes(&request.symbols, &request.modifiers)?;
        let topic = self
            .data
            .topics
            .iter()
            .find(|t| t.id == "rule.action-resolution");
        let refs = topic.map(|t| t.source_refs.as_slice()).unwrap_or_default();
        let mut details = self.details(
            "tally.revealed",
            "Revealed successes",
            "Count the revealed symbols and supplied effects.",
            "rules/topics/action-resolution.md",
            refs,
        );
        details
            .source_refs
            .sort_by_key(|r| r.printed_page != Some(12));
        let mut assumptions = vec![
            "Only supplied bonuses are counted. Lucky 7s are inactive without a matching effect."
                .into(),
        ];
        if request.modifiers.unresolved_effect {
            assumptions.push("An unresolved effect may change the total.".into());
        }
        Ok(super::Reply {
            schema_version: 1,
            command: super::Command::Tally,
            status: if score.total_successes.is_some() {
                super::Status::Answered
            } else {
                super::Status::Unknown
            },
            answer: Some(super::Answer::Tally(Box::new(TallyAnswer {
                details,
                symbols: request.symbols,
                modifiers: request.modifiers,
                score,
                assumptions,
            }))),
            candidates: Vec::new(),
            uncertainties: Vec::new(),
        })
    }
}

pub(super) fn render(a: &TallyAnswer) -> String {
    let s = a.score;
    let result = match s.total_successes {
        Some(1) => "1 success".into(),
        Some(n) => format!("{n} successes"),
        None if s.known_successes == 1 => "1 known success. Final total unresolved".into(),
        None => format!(
            "{} known successes. Final total unresolved",
            s.known_successes
        ),
    };
    let pair = if s.paired == 1 { "pair" } else { "pairs" };
    let effects = if a.modifiers.unresolved_effect {
        "Only supplied bonuses are counted. An unresolved effect may change the total."
    } else if a.modifiers.seven_bonus > 0 && a.symbols.sevens > 0 {
        "The confirmed lucky 7 benefit is included. Only supplied bonuses are counted."
    } else {
        "Only supplied bonuses are counted. Lucky 7s are inactive without a matching effect."
    };
    format!(
        "{result} · {} left and {} right halves spare.\n{} full + {} {pair} + {} fixed + {} from 7s.\n{}\nBook p. 12 · {}",
        s.spare_left,
        s.spare_right,
        a.symbols.whole,
        s.paired,
        a.modifiers.bonus,
        s.seven_successes,
        effects,
        a.details.reference_path
    )
}
