# Arc 01 · Acceptance

[Arc plan](arc-plan.md) · [Project ledger](../ledger.md) · Closed locally · 8 of 8 accepted. CDC verified A01–A07. Sofie independently verified A08.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence |
|---|---|---|---|---|---|---|
| A01 | Cited opening recipe | Check the printed setup against several player and Clue counts and the unsupported-mode response | serious | P01 | done | [Final CDC composition](closing-report.md); [Slice01](slice01-count-pool/cdc-verification.md), [Slice02](slice02-composition/cdc-verification.md) |
| A02 | Live comparison | Run complete, changed, partial, pending and inferred counts including zero, shortages and overages | correctness-grade | P01 | done | [Final CDC composition](closing-report.md); [Slice01](slice01-count-pool/cdc-verification.md), [Slice02](slice02-composition/cdc-verification.md) |
| A03 | Composition | Replace a common Skill with an unused portrait at a balanced total. Test each participating portrait and both kinds of Curse | correctness-grade | P02 | done | [Final CDC composition](closing-report.md); [Slice01](slice01-count-pool/cdc-verification.md), [Slice02](slice02-composition/cdc-verification.md) |
| A04 | Honest limits | Compare earned and unexpected Skills, unknown categories, contradictory totals and counts without identities | serious | P02 | done | [Final CDC composition](closing-report.md); [Slice01](slice01-count-pool/cdc-verification.md), [Slice02](slice02-composition/cdc-verification.md) |
| A05 | Input and privacy | Malformed, overflow, bad selector and unavailable private data. Check status, diagnostics and no writes | serious | P06 | done | [Final CDC composition](closing-report.md); [Slice01](slice01-count-pool/cdc-verification.md), [Slice02](slice02-composition/cdc-verification.md) |
| A06 | Consumable answers | Check actual text, JSON, examples, quick reference, setup guidance and one-command use against the baseline | serious | P01–P02 | done | [Final CDC composition](closing-report.md); [Slice01](slice01-count-pool/cdc-verification.md), [Slice02](slice02-composition/cdc-verification.md) |
| A07 | Release composition | Reproduce locked offline gates, old commands and new workflow, preserve prior contracts and review all findings | serious | P06 | done | [Final CDC composition](closing-report.md); [Slice01](slice01-count-pool/cdc-verification.md), [Slice02](slice02-composition/cdc-verification.md) |
| A08 | Independent verdict | Sofie repeats the consumer checks at exact candidate and inspects evidence and outstanding issues | serious | Authority | done | [Independent verdict](closing-report.md#independent-arc-verdict) |

2026-12-25 · Slice01 opened for A01/A02/A05/A06/A07: [assignment](slice01-count-pool/cc-prompt.md), [child ledger](slice01-count-pool/ledger.md). All arc rows remain open; whole-pool composition A03/A04 stays the second useful slice.

2026-12-25 · Slice01 accepted faa89d2, six/six rows done. [Slice02 opened](slice02-composition/cc-prompt.md) for A03/A04 and final A05–A07 composition; A01/A02 receive final regression retention. A08 remains open for Sofie's independent verdict. No project status change.

2026-12-25 · CDC final composition at clean ae8736d7c1425355084e08ad3300c9c6586e5f80: A01–A07 done,A08 open. Both planned slices accepted with all 12 child rows done and all failures preserved. [Closing packet](closing-report.md), [retrospective](cdc-retrospective.md). Sole planning/index and source worktree returned to Sofie for A08; no project-row/status amendment or later work.

2026-12-25 · Sofie accepted A08 on the unchanged `ae8736d` release after reviewing the CDC packet at `5df916a` and reproducing the complete workflow. The approved run ends here.
