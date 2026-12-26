# Arc 02 · Compare draws

**Accepted locally · v1.4 · 2026-12-25.** [Project](../project-plan.md) · [Design](../design.md#compare-draws) · [Ledger](ledger.md)

## Authority and preflight

Duncan reopened Autonomous Mode for Arc 02 following local acceptance of Arc 01. Sofie owns scope and final independent review. CDC takes sole planning and index ownership in the planning worktree after this opening. Use the same two contexts and settings recorded in the [project](../project-plan.md#authority-and-status). CDC manages CC directly, issues immutable assignments, reviews each candidate independently and records numbered corrections (up to five per slice), receipts, cdc-verification.md, closing reports and retrospectives. Return planning to Sofie for A08. Escalate scope changes, exhausted retries or permission blockers. No merge, push, integration into main or later arc.

CC owns only `project02/arc02-compare-draws` in `.worktrees/p02-arc02-compare-draws` from accepted `ae8736d7c1425355084e08ad3300c9c6586e5f80`. Check identity before edits and handoffs. Update branch routing in AGENTS.md. Use only Rust for code, tests and tools including ad hoc verification. Use separate Cargo targets, locked offline builds and fictional data. Follow the pinned English rulebook pp. 11–13 and 17–18 and local reference, checking the private source if needed. Keep all extracts, household details and real game records out of Git.

## Delivery

1. **Read the chart and count a hand.** Preserve every existing single printed lookup. Offer a printed comparison spanning multiple draws with explicit gaps and boundaries. Deliver a usable tally of observed symbols, including unmatched halves, confirmed bonuses and unresolved effects. Explain the difference between choosing a draw size and counting a revealed hand.
2. **Compare modelled draws.** Deliver the [specified opt-in model](../design.md#compare-draws) for single values and inclusive ranges on both axes, including the extended grid. Supply a runnable fictional profile and practical setup and update guidance. Share scoring with tally. Count exact joint hands without replacement, retain lossless counts and derive gains before display rounding. Bound resource use and identify assumptions and unsupported cases. Preserve valid rows when a range crosses a restriction or the end of the pile.

CDC can refine interfaces and slice boundaries within the design. Each increment includes user-facing help, text and typed JSON, guide and quick reference, regression and adversarial tests. No implicit private reads, guessed icon inventory, ordered or mixed-pile modelling, live engine, catalogue work, simulation, interpolation or hidden-card inspection. Existing deck checks and saved data remain compatible.

## Composition and stop

Independently compare exhaustive subset counts with the release and reproduce the hand-worked example. Measure an explicit 50-card case through draw twelve. Run release consumers with clean, populated and broken private roots. Exercise prior commands, reference validation, locked offline tests, formatting and Clippy. Preserve misses and corrections and identify exact source and planning revisions. CDC returns A01–A07 evidence and frozen worktrees. Sofie checks the whole result before deciding P05, P08 and P09. P06 stays open for full integration.

## Version history

- v1.0 · 2026-12-25 · Opened printed comparisons, hand scoring and expanded modelled odds in two useful increments.

- v1.1 ·2026-12-25 · CDC opened [Slice01 chart and tally](slice01-chart-and-tally/slice-plan.md),[six-row ledger](slice01-chart-and-tally/ledger.md) and immutable [assignment](slice01-chart-and-tally/cc-prompt.md). Inspected actual query/CLI/data contracts and pinned pages. Explicit ranges preserve legacy singles; shared scoring distinguishes inactive/confirmed/unresolved effects. Profile model,expanded axes and resource stress remain Slice02. No structural/scope change.

- v1.2 ·2026-12-25 · [Slice01 accepted](slice01-chart-and-tally/cdc-verification.md) at0dc7c6c; printed/tally capability delivered with six/six rows and retained reading/fixture failures. Opened final [Slice02 exact model](slice02-modelled-odds/slice-plan.md),[ledger](slice02-modelled-odds/ledger.md),immutable [assignment](slice02-modelled-odds/cc-prompt.md). N<=100 checked u128 and exact common-denominator gains follow Sofie's decision input; measured bounds and strict joint profiles implement the approved model,not a new inventory. Include bounded singular-pair/active7 wording follow-through. Two-slice structure unchanged; A08/project status remain Sofie's.

- v1.3 ·2026-12-25 · [Slice02 accepted](slice02-modelled-odds/cdc-verification.md) at ca3b7d4, six/six rows. [Arc composition](closing-report.md)/[retrospective](cdc-retrospective.md) account for both slices, all 12 child rows, A01–A07 and retained failures. No structural change or silent drop; only A08 pending. Planning/index and source return to Sofie; project status/later arcs untouched.

- v1.4 · 2026-12-25 · Sofie accepted A08 after an [independent release check](closing-report.md#independent-arc-verdict) at `ca3b7d4`. All eight criteria are complete. The approved run stops here.
