//! Bounded comparisons of the printed odds chart.

use super::{Answer, AnswerDetails, Command, OddsCell, QueryError, Reply, RuleBook, Status};
use serde::Serialize;
use std::str::FromStr;

/// An inclusive range of at most 128 values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct InclusiveRange {
    /// First value.
    pub start: u32,
    /// Last value.
    pub end: u32,
}

impl InclusiveRange {
    /// Validate an explicitly constructed range.
    ///
    /// # Errors
    /// Returns invalid input for a reversed or oversized range.
    pub fn validate(&self) -> Result<(), QueryError> {
        if self.end.checked_sub(self.start).is_none_or(|n| n >= 128) {
            return Err(invalid());
        }
        Ok(())
    }
}

fn invalid() -> QueryError {
    QueryError::InvalidInput {
        detail: "use an inclusive A..B range of at most 128 values".into(),
    }
}

impl FromStr for InclusiveRange {
    type Err = QueryError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (start, end) = s.split_once("..").ok_or_else(invalid)?;
        let number = |v: &str| -> Result<u32, QueryError> {
            if v.is_empty() || !v.bytes().all(|b| b.is_ascii_digit()) {
                return Err(invalid());
            }
            v.parse().map_err(|_| invalid())
        };
        let range = Self {
            start: number(start)?,
            end: number(end)?,
        };
        range.validate()?;
        Ok(range)
    }
}

/// A comparison across printed draw columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrintedOddsRequest {
    /// Inclusive draw range.
    pub cards: InclusiveRange,
    /// Required successes.
    pub stars: u32,
}

/// One printed chart cell or its absence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PrintedOddsRow {
    /// Draw size.
    pub cards: u32,
    /// Printed percentage if present.
    pub percentage: Option<u8>,
    /// Reason for availability or absence.
    pub cell: OddsCell,
}

/// Printed comparison with its original chart limits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PrintedComparison {
    /// Grounding and presentation details.
    #[serde(flatten)]
    pub details: AnswerDetails,
    /// Requested range.
    pub cards: InclusiveRange,
    /// Required successes.
    pub stars: u32,
    /// Chart cells in draw order.
    pub rows: Vec<PrintedOddsRow>,
    /// Chart assumptions.
    pub assumptions: Vec<String>,
    /// Chart limits.
    pub limitations: Vec<String>,
}

impl RuleBook {
    /// Compare printed cells without interpolation.
    ///
    /// # Errors
    /// Returns invalid input for an invalid range.
    pub fn printed_odds(&self, request: &PrintedOddsRequest) -> Result<Reply, QueryError> {
        request.cards.validate()?;
        let mut rows = Vec::new();
        for cards in request.cards.start..=request.cards.end {
            let Some(Answer::Odds(a)) = self.odds(cards, request.stars).answer else {
                unreachable!("odds always returns a printed answer")
            };
            rows.push(PrintedOddsRow {
                cards,
                percentage: a.percentage,
                cell: a.cell,
            });
        }
        let o = &self.data.odds;
        let details = self.details(
            &o.id,
            "Printed comparison",
            "Compare the printed chances.",
            "rules/topics/action-resolution.md#printed-chances",
            &o.source_refs,
        );
        Ok(Reply {
            schema_version: 1,
            command: Command::Odds,
            status: if rows.iter().all(|r| r.percentage.is_some()) {
                Status::Answered
            } else {
                Status::Unknown
            },
            answer: Some(Answer::PrintedComparison(Box::new(PrintedComparison {
                details,
                cards: request.cards,
                stars: request.stars,
                rows,
                assumptions: o.assumptions.clone(),
                limitations: o.limitations.clone(),
            }))),
            candidates: Vec::new(),
            uncertainties: Vec::new(),
        })
    }
}

pub(super) fn render(a: &PrintedComparison) -> String {
    let mut lines = vec![format!("Printed chance of at least {} successes", a.stars)];
    for row in &a.rows {
        let value = match (row.percentage, row.cell) {
            (Some(p), _) => format!("{p}%"),
            (_, OddsCell::Blank) => "blank".into(),
            _ => "outside chart".into(),
        };
        let unit = if row.cards == 1 { "card" } else { "cards" };
        lines.push(format!("{} {unit} · {value}", row.cards));
    }
    lines.push("Initial Skills only, excluding lucky 7 effects and Advanced Skills. Six is a chart boundary, not a draw limit.".into());
    lines.push(format!("Book p. 13 · {}", a.details.reference_path));
    lines.join("\n")
}
