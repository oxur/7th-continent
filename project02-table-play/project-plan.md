---
project: project02-table-play
status: proposed
version: 1.1
depends-on: [project01-table-companion]
blocks: []
related: [oxur/7th-continent]
---

# Project 02 · Keep the game moving

**Proposed · v1.1 · 2026-12-25.** [Design](design.md) · [Acceptance ledger](ledger.md) · [Project 01 closeout](../project01-table-companion/closing-report.md)

The offline companion already makes a session easier to resume. The long interruptions came when we needed to reconcile a real deck, describe a picture without knowing its name, or combine several replies to decide what to do. The next release should answer those questions in the words players use. The most useful answer often ends with one specific thing to check on the table.

## First useful result

A player partway through a game asks how many cards should be left. With two explorers and one selected curse, the standard opening total is 50. Suppose we count 37 in the draw pile, 10 discarded and 3 in hand. A useful answer would be

> 50 of 50 accounted for. Card identities still unchecked. If you're sorting, look first for a grey experience cost or a portrait of an explorer who stayed home.

The same total could include an Advanced Skill acquired legitimately later. Ask about additions and removals before drawing conclusions. Nobody should have to mix their hand or discards back into the deck to use this feature.

## Roadmap

| Order | What players get | Delivery and inputs |
| --- | --- | --- |
| 01 · Check the deck | First ship the standard opening recipe and live count comparison together. Follow with category checks for common Skills, participating portraits and selected Curses. Show exactly which pile or category still needs checking. | Proposed `seventh deck`, `rules setup`, quick reference and CLI guide. Uses the pinned English setup rules on p. 9 and explicit counts. Independent of private history. |
| 02 · Compare draws | [Extend the probability table](design.md#compare-draws) beyond six cards using exact counts for a supplied deck. Show the gain from one more card, then tally actual successes with the same scoring rules. | Existing printed `odds`, proposed model and `tally` paths. Requires the scoring rules on pp. 11–13 and an explicit card profile. The deck check can verify totals. A synthetic profile makes this work independent of any private session. |
| 03 · Find a ruling by sight | Ask about a drawing or a rule in ordinary language. Distinguish similar symbols and show the condition that changes the ruling. | Existing `rules` and `icon`, reference data, validation and visual guide. Uses checked printed sources and the [example questions](design.md#questions-in-the-players-words). Can proceed independently of deck arithmetic. |
| 04 · Resume and choose | See where everyone is, what is recorded here, where we can walk and what needs checking. Keep estimates visible beside the figures they qualify. | `state`, `card`, `map`, `reachable` and the exported resume. Uses selected checkpoint evidence and existing terrain links. No new save format assumed. |

Order reflects the proposed priority. Each increment includes help, offline examples, text and JSON, tests and review. No arc is active. Plan each in detail when it comes up. The first deck comparison leads directly to the next question, “What does one more card buy us?” Prioritise that comparison over extra catalogue work. Keep the existing printed lookup intact and make modelled results opt-in.

## Definition of done

A fresh offline session can use the four capabilities together on a fictional game. A player can tell what was printed, what someone observed, what follows from arithmetic and what remains unknown. [P01–P09](ledger.md) specify the demonstrations, counterexamples and approval. Compare the number of lookups needed for the same questions before and after. Keep the first playtest's speed impression qualitative.

Keep the accepted seven commands usable, preserve existing saved records and keep public queries independent of private files. Use Rust throughout, including helper tools and tests. Keep gameplay decisions at the table. No automatic deck repair, live game engine, new service, card harvesting, setup catalogue for unverified editions or extrapolation from rounded percentages. Generate the new table from card counts. Keep exact results conditional on the stated profile, draw process and effects. The first model covers the Action Deck only.

## Authority and status

Planning only. Source baseline `main` at `046fd98`, planning baseline `628ebad`. Project 01 stays closed. Keep this proposal in the planning worktree and all actual game records, photos and playtest notes private. No staffing, autonomous run, source edits, integration or publication requested.

If opened under the default two-contributor workflow, CDC owns planning and independent review, CC implements in a separate source worktree, and Duncan decides scope changes and final acceptance. Record the actual assignments before starting. Keep slice reviews in `cdc-verification.md` and project evidence in the ledger and eventual closing report. Revisit any change to compatibility, supported editions or privacy with Duncan before committing to it.

## Version history

- v1.0 · 2026-12-25 · Proposed four increments from the first live playtest. All acceptance rows remain open.
- v1.1 · 2026-12-25 · Duncan endorsed expanding the probability table. Proposed moving draw decisions from fourth to second, after the deck check. Added P08–P09 for exact modelling and limits. The model design and order are proposals. Implementation remains unopened.
