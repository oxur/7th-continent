---
project: project01-table-companion
status: closed
version: 1.8
depends-on: [owner-supplied English Rulebook.pdf for illustrated builds]
blocks: []
related: [oxur/7th-continent, private expedition journals]
---

# A companion for two explorers

**Closed · 2026-12-25.** Duncan accepted the integrated companion at `046fd98` on `main`. All six [project criteria](ledger.md) are complete. See the [closing report](closing-report.md) and [project retrospective](cdc-retrospective.md).

Duncan and Marjorie want to stay at the table. When somebody asks “Does the Curse go in the discard pile?” the first reply should give the move, the condition that changes the answer and a way to see the printed rule. They should be able to resume months later without a chat transcript. This is a local reference for the physical game. The players decide what happens.

## Design and evidence

The 24-page English book interleaves columns, symbols and examples. Extraction alone loses the movement consequence on p.19 and the meaning of several symbols on p.24. The session questions also revealed that one number can refer to a terrain in play or a card an action tells you to take. Preserve role, context, source and ambiguity at each layer.

- Use ordinary searchable Markdown for explanations, stable IDs and aliases for routing, and small versioned JSON tables for repeated facts and links. A relative path and printed page connect each interpretation to local visual evidence. Inspect the book when layers disagree. Keep observations, card-specific text and house conventions distinct from printed rules.
- Keep the default lookup small. Start with the quick reference, follow one topic or symbol, then open the relevant image if necessary. No service, database or network prerequisite. Consider a disposable search index only if measured misses or cold latency justify it.
- Originals belong to their owners. Keep the PDF, extracted material, image crops, card faces, photos, personal state and journals private and outside Git. Ship original explanatory prose, metadata, code and synthetic fixtures. Do not harvest the adventure deck, guess unrevealed outcomes or automate play.

## Roadmap and delivery

1. **[Arc 01 · Rules](arc01-rules/arc-plan.md)** — [accepted locally](arc01-rules/closing-report.md#sofies-independent-gate) at `e2ad430` on `project01/arc01-rules`. The Markdown reference works independently. A Rust tool builds and checks the optional private illustrated edition from the owner’s pinned PDF. The third slice resolved all transferred obligations under the Rust-only directive.
2. **[Arc 02 · Expedition memory](arc02-expedition-memory/arc-plan.md)** — [accepted locally](arc02-expedition-memory/closing-report.md#independent-arc-verdict) at `434f529` on `project01/arc02-expedition-memory`. Versioned snapshots and history preserve observed state, uncertainty and evidence. The Rust tools validate and append checkpoints and export a readable recovery report with separate changes to facts and sources. Keep private records in ignored `expedition/` and preserve them separately during integration.
3. **[Arc 03 · Rust table assistant](arc03-table-assistant/arc-plan.md)** — [accepted locally](arc03-table-assistant/closing-report.md#independent-arc-verdict) at `47eb43a` on `project01/arc03-table-assistant`. Read accepted rule files and optionally a validated expedition snapshot. Deliver a stateless `seventh` binary with help, human and JSON responses, source refs and explicit unknowns. Route rules and icon queries, show encountered cards and state, draw a map, check reachable destinations against connections and blocking events, and look up printed odds within their assumptions. Test `rules movement`, `icon mandatory`, `card 007`, `state`, `map`, `reachable 007` and `odds --cards 3 --stars 2`. Separate the terrain graph from rule cross-references. Prefer simple adjacency lists until evidence warrants a library. Measure representative cold queries and correctness on the target machine.

## Definition of done

Per Duncan's explicit 2026-12-24 direction, all delivered tooling and tests use Rust. No Python runtime, wrapper, scripts or dependency files remain in source. Earlier Python-specific build/test requirements and claims are historical evidence, superseded for current acceptance. Arc 01 now includes Slice 03 to make the same private illustrated edition through pure Rust dependencies, with direct offline build and user-visible validation from a clean checkout. Rust 1.92 is approved for this unpublished tool; dependency acquisition is authorized, followed by pinned/locked offline checks. All three arcs and the expanded README were published on `main` at `046fd98`. Duncan accepted that revision on 2026-12-25.

A fresh session can find and substantiate a ruling offline, resume the private expedition, and use the CLI against the same revision of both inputs. Unknown evidence stays unknown. The [closing report](closing-report.md) records checks on both a clean checkout and a populated local one. The [project ledger](ledger.md) records the independent review and Duncan’s decision.

## Authority and handoffs

Duncan approved integrating Arcs 01 and 02 into local main and Autonomous Mode through Arc 03 on 2026-12-24, retaining the named roles and settings. Sofie owns project design, management and the independent arc composition gate. Two contributors use OpenAI Codex, as requested. CDC is `gpt-6.1-sol` High for technical coordination, assignments, independent slice review, integration and retrospectives. CC is `gpt-6-luna` High for implementation, tests and evidence. “Hight” is read as High. No model substitutions. Record dispatch and any deviation. No CRC. Duncan authorized the local Arc 03 fast-forward on 2026-12-25. The original local-only scope was extended by Duncan’s instructions to push main and planning to GitHub, then push the planning closeout. No destructive cleanup was authorized. Duncan owns later integration and scope changes. Escalate material design changes, exhausted corrections or genuine permission blocks.

Use the orphan `planning` worktree under `.worktrees/planning/project01-table-companion/`. One writer per worktree. Sofie hands planning to CDC after each arc opening commit. CDC coordinates CC’s proposed closing report and evidence with explicit handoffs. CC alone edits the source candidate. CDC independently reviews each exact candidate in `cdc-verification.md`. Keep issued prompts immutable and number corrections, up to five per slice. Preserve findings, independent results and bubble-ups. CDC writes separate `cdc-retrospective.md` at each slice and arc close. Sofie verifies the assembled arc separately in its closing report. Status and evidence belong in the owning ledger.

## Version History

- v1.0 · 2026-12-24 · Opened the three-arc roadmap from the table discussion. Only the first arc is authorized for implementation.
- v1.1 · 2026-12-24 · Duncan required Rust for all tooling/tests. Superseded Python-only acceptance, added Arc 01's third corrective slice and approved Rust 1.92/dependency acquisition. CDC records this as Sofie's delegated scribe; final project status remains Sofie's handoff responsibility.
- v1.2 · 2026-12-24 · Sofie closed Arc 01 and P01 after the independent review. Apply the source AGENTS.md directive to future work, including one-off helpers. Prefer Rust crates and implement gaps in Rust. No Python. Arcs 02 and 03 remain planned. Integration and project acceptance remain open.
- v1.3 · 2026-12-24 · Duncan approved local integration of Arc 01 and the three-slice Arc 02 with the same autonomous team. Fast-forwarded main from `191c2bd` to `e2ad430`. Corrected the stale pre-verdict summary in the Arc 01 ledger against A07 and planning `b3ecbe8`. Project acceptance and Arc 03 remain outside this assignment.
- v1.4 · 2026-12-24 · Closed Arc 02 and P02 after independent composition review. Carry the typed history, distinctions between current options and historical questions, and verified separation of facts and evidence into future work. Human review of transcribed records remains necessary. Arc 03 and the project gates stay open.
- v1.5 · 2026-12-24 · Duncan opened Arc 03 and requested a fast-forward of Arc 02 first. Local main advanced from `e2ad430` to `434f529` before implementation. Main holds the active private history. The Arc 03 worktree has a verified read-only test copy. Preserve the independent technical gates and Duncan’s project acceptance.
- v1.6 · 2026-12-24 · Sofie accepted Arc 03 and P03–P05 after independent release, recovery and privacy checks. The [project ledger](ledger.md) retains P06 for the operator. Main remains at the accepted Arc 02 revision with the authoritative private records.
- v1.7 · 2026-12-25 · Integrated Arc 03 into local main by fast-forward from `434f529` to `046fd98`. Only the README changed after technical acceptance at `47eb43a`. The [project ledger](ledger.md) records the main checkout checks. P06 remains open.
- v1.8 · 2026-12-25 · Closed the project after Duncan explicitly accepted P06 for the published Arc 03 integration at `046fd98`. The [closing report](closing-report.md) brings together all three arc verdicts and the final checks. This supersedes v1.7’s pending acceptance.
