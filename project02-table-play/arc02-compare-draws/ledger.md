# Arc 02 · Acceptance

[Arc plan](arc-plan.md) · [Project ledger](../ledger.md) · Active · 2 of 8 accepted; A08 pending.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence |
|---|---|---|---|---|---|---|
| A01 | Printed table | Reproduce 34 values and eight blanks, out-of-range and multi-draw comparisons. Preserve the six-card example and chart assumptions | correctness-grade | P05, P09 | done | [Slice01 CDC acceptance](slice01-chart-and-tally/cdc-verification.md); retained at final composition |
| A02 | Score a hand | Verify five successes and two spare halves, same-sided pairs, zero, confirmed bonuses, inactive and unresolved 7s | correctness-grade | P05 | done | [Slice01 CDC acceptance](slice01-chart-and-tally/cdc-verification.md); retained at final composition |
| A03 | Exact model | Independently enumerate small decks for every k and threshold. Include mixed symbols, repeated cards, identical totals with different correlations, bonuses, blanks and extremes. Verify binomial mass and both output formats | correctness-grade | P08 | open | Pending |
| A04 | Expanded table | Match the worked example including gains and remaining cards. Check single values, the grid, overlap, display precision, exact counts and runnable profile guidance | correctness-grade | P08, P09 | open | Pending |
| A05 | Honest boundaries | Check missing, contradictory, ordered, unknown and restricted cases, both pile boundaries, no hidden reads, preserve valid rows | serious | P09 | open | Pending |
| A06 | Resource use and input | Measure a 50-card case through twelve draws. Check oversized counts, unsafe inputs, computability limits and actionable diagnostics | serious | P08, P09 | open | Pending |
| A07 | Release composition | Reproduce offline gates, preserved queries and examples, privacy and read-only checks, review findings and correction history | serious | P06 | open | Pending |
| A08 | Independent verdict | Sofie checks the exact release in both formats and reviews CDC evidence and outstanding findings | serious | Authority | open | Pending |

2026-12-25 · Slice01 opened for A01/A02 and affected A05–A07: [plan](slice01-chart-and-tally/slice-plan.md),[assignment](slice01-chart-and-tally/cc-prompt.md). Six child rows open; all eight arc rows remain open. Exact model/expanded grid remains the second approved increment.

2026-12-25 · Slice01 accepted0dc7c6c,six/six child rows done. [Slice02 opened](slice02-modelled-odds/cc-prompt.md) for A03–A06 and final A07; A01/A02 receive final regression/shared-scoring retention. Late intake and fixture failures remain disclosed. A08 stays open,Sofie owns project status. No later arc opened.
