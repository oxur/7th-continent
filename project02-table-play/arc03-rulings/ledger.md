# Arc 03 · Acceptance

[Arc plan](arc-plan.md) · [Project ledger](../ledger.md) · Active · 3 of 8 accepted by CDC; final composition and A08 remain open.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence |
|---|---|---|---|---|---|---|
| A01 | Draw and keep | Check extra draws, locks, actual capacity by player count, participation and portrait eligibility, initial components and XP | correctness-grade | P03 | done | [Slice01 verification](slice01-focused-rules/cdc-verification.md) |
| A02 | Take a turn | Check active player and joining, opening fog versus moving and using revealed terrain | serious | P03 | done | [Slice01 verification](slice01-focused-rules/cdc-verification.md) |
| A03 | Resolve cards | Distinguish placement, banishment and replacement. Check food, Quest item location and procedure. Keep card-specific outcomes conditional | correctness-grade | P03 | done | [Slice01 verification](slice01-focused-rules/cdc-verification.md) |
| A04 | Pictures and frames | Inspect the glyph, eye and utensils against pinned pictures. Verify free, matching and already-performed cases. Reject a similar wrong picture | correctness-grade | P03 | open | Pending |
| A05 | Arrows and banners | Test ambiguous descriptions, matching design and value, colour alone, totem and unverified shapes. Keep unseen contents unknown | serious | P03 | open | Pending |
| A06 | Answers a player can use | Walk every design group in both formats. Compare baseline and candidate, first answers, misses and alternatives, printed pages, guide and real visual routes | serious | P03, P06 | partial | [Slice01 verification](slice01-focused-rules/cdc-verification.md); Slice02 pending |
| A07 | Release composition | Check reference integrity, all prior command families, escaping, negative controls, privacy, exact offline gates and unchanged input bytes | serious | P06 | partial | [Slice01 verification](slice01-focused-rules/cdc-verification.md); Slice02 pending |
| A08 | Independent verdict | Sofie checks the exact release, prior findings, evidence and unresolved questions | serious | Authority | open | Pending |

2026-12-26 · CDC opened [Slice01 focused rules](slice01-focused-rules/slice-plan.md), with [six open rows](slice01-focused-rules/ledger.md) and immutable [CC assignment](slice01-focused-rules/cc-prompt.md). Baseline 17 prompts captured in both formats; no acceptance inferred from a matching topic. Symbol ambiguity and picture verification remain assigned to the second approved slice.

2026-12-26 · A01/A06/A07 now explicitly include correcting the inherited combined hand-cap error: separate Bonus and Skill limits from p.12/p.7, all affected references, rejecting category tests and fresh private edition validation for changed icons metadata. Initial author/intake misreading is preserved in Slice01 history; no historical acceptance silently rewritten.

2026-12-26 · CDC accepted Slice01 `2ac3b6d`, six/six. A01–A03 done; A04/A05 remain open and A06/A07 partial. [Independent evidence](slice01-focused-rules/cdc-verification.md) includes the enlarged chart, 92 native plus one doctest on both compilers, 150 walks, 1,350 compatibility comparisons, fresh real edition/87 unchanged PNGs and preserved original inputs. [Slice02](slice02-symbol-context/cc-prompt.md) owns the remaining icon questions, control-character safety and final A01–A07 composition. A08 and project status remain Sofie's.
