# Arc 02 · Acceptance

[Arc plan](arc-plan.md) · [Project ledger](../ledger.md) · Accepted locally · 8 of 8 accepted.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence |
|---|---|---|---|---|---|---|
| A01 | Printed table | Reproduce 34 values and eight blanks, out-of-range and multi-draw comparisons. Preserve the six-card example and chart assumptions | correctness-grade | P05, P09 | done | [Final CDC composition](closing-report.md); [Slice01](slice01-chart-and-tally/cdc-verification.md), [Slice02](slice02-modelled-odds/cdc-verification.md) |
| A02 | Score a hand | Verify five successes and two spare halves, same-sided pairs, zero, confirmed bonuses, inactive and unresolved 7s | correctness-grade | P05 | done | [Final CDC composition](closing-report.md); [Slice01](slice01-chart-and-tally/cdc-verification.md), [Slice02](slice02-modelled-odds/cdc-verification.md) |
| A03 | Exact model | Independently enumerate small decks for every k and threshold. Include mixed symbols, repeated cards, identical totals with different correlations, bonuses, blanks and extremes. Verify binomial mass and both output formats | correctness-grade | P08 | done | [Final CDC composition](closing-report.md); [Slice01](slice01-chart-and-tally/cdc-verification.md), [Slice02](slice02-modelled-odds/cdc-verification.md) |
| A04 | Expanded table | Match the worked example including gains and remaining cards. Check single values, the grid, overlap, display precision, exact counts and runnable profile guidance | correctness-grade | P08, P09 | done | [Final CDC composition](closing-report.md); [Slice01](slice01-chart-and-tally/cdc-verification.md), [Slice02](slice02-modelled-odds/cdc-verification.md) |
| A05 | Honest boundaries | Check missing, contradictory, ordered, unknown and restricted cases, both pile boundaries, no hidden reads, preserve valid rows | serious | P09 | done | [Final CDC composition](closing-report.md); [Slice01](slice01-chart-and-tally/cdc-verification.md), [Slice02](slice02-modelled-odds/cdc-verification.md) |
| A06 | Resource use and input | Measure a 50-card case through twelve draws. Check oversized counts, unsafe inputs, computability limits and actionable diagnostics | serious | P08, P09 | done | [Final CDC composition](closing-report.md); [Slice01](slice01-chart-and-tally/cdc-verification.md), [Slice02](slice02-modelled-odds/cdc-verification.md) |
| A07 | Release composition | Reproduce offline gates, preserved queries and examples, privacy and read-only checks, review findings and correction history | serious | P06 | done | [Final CDC composition](closing-report.md); [Slice01](slice01-chart-and-tally/cdc-verification.md), [Slice02](slice02-modelled-odds/cdc-verification.md) |
| A08 | Independent verdict | Sofie checks the exact release in both formats and reviews CDC evidence and outstanding findings | serious | Authority | done | [Independent release verdict](closing-report.md#independent-arc-verdict) |

2026-12-25 · Slice01 opened for A01/A02 and affected A05–A07: [plan](slice01-chart-and-tally/slice-plan.md),[assignment](slice01-chart-and-tally/cc-prompt.md). Six child rows open; all eight arc rows remain open. Exact model/expanded grid remains the second approved increment.

2026-12-25 · Slice01 accepted0dc7c6c,six/six child rows done. [Slice02 opened](slice02-modelled-odds/cc-prompt.md) for A03–A06 and final A07; A01/A02 receive final regression/shared-scoring retention. Late intake and fixture failures remain disclosed. A08 stays open,Sofie owns project status. No later arc opened.

2026-12-25 · CDC final composition at clean ca3b7d44e317326b6bc70e74611ef891d1ae5abf: A01–A07 done, A08 open. Both planned slices accepted; all 12 child rows done, all failures/deviations retained. [Closing packet](closing-report.md), [retrospective](cdc-retrospective.md). Sole planning/index and source returned to Sofie; no project-row/status change or later work.

2026-12-25 · Sofie accepted A08 after reviewing planning `464efb6` and independently checking the archive and local executable at `ca3b7d4`. The preceding handoff records status before this decision.
