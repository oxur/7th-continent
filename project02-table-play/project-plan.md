---
project: project02-table-play
status: paused
version: 1.10
depends-on: [project01-table-companion]
blocks: []
related: [oxur/7th-continent]
---

# Project 02 · Keep the game moving

**[All four arcs on main](arc04-resume/closing-report.md#independent-arc-verdict) · Awaiting player acceptance · v1.10 · 2026-12-26.** [Arc 01 accepted locally](arc01-deck/closing-report.md#independent-arc-verdict) · [Design](design.md) · [Acceptance ledger](ledger.md) · [Project 01 closeout](../project01-table-companion/closing-report.md)

The offline companion already makes a session easier to resume. The long interruptions came when we needed to reconcile a real deck, describe a picture without knowing its name, or combine several replies to decide what to do. The next release should answer those questions in the words players use. The most useful answer often ends with one specific thing to check on the table.

## First useful result

A player partway through a game asks how many cards should be left. With two explorers and one selected curse, the standard opening total is 50. Suppose we count 37 in the draw pile, 10 discarded and 3 in hand. A useful answer would be

> 50 of 50 accounted for. Card identities still unchecked. If you're sorting, look first for a grey experience cost or a portrait of an explorer who stayed home.

The same total could include an Advanced Skill acquired legitimately later. Ask about additions and removals before drawing conclusions. Nobody should have to mix their hand or discards back into the deck to use this feature.

## Roadmap

| Order | What players get | Delivery and inputs |
| --- | --- | --- |
| 01 · Check the deck | First ship the standard opening recipe and live count comparison together. Follow with category checks for common Skills, participating portraits and selected Curses. Show exactly which pile or category still needs checking. | Delivered `seventh deck`, `rules setup`, quick reference and CLI guide. Uses the pinned English setup rules on p. 9 and explicit counts. Independent of private history. |
| 02 · Compare draws | [Extend the probability table](design.md#compare-draws) beyond six cards using exact counts for a supplied deck. Show the gain from one more card, then tally actual successes with the same scoring rules. | Delivered printed `odds`, explicit `odds --profile` and `tally` commands. Requires the scoring rules on pp. 11–13 and an explicit card profile. The deck check can verify totals. A synthetic profile makes this work independent of any private session. |
| 03 · Find a ruling by sight | Ask about a drawing or a rule in ordinary language. Distinguish similar symbols and show the condition that changes the ruling. | Delivered focused `rules` and `icon` replies, alternatives and conditional guidance for the [example questions](design.md#questions-in-the-players-words). Includes checked pages, validation and illustrated routes. |
| 04 · Resume and choose | See where everyone is, what is recorded here, where we can walk and what needs checking. Keep estimates visible beside the figures they qualify. | Delivered `state --short`, the detailed and exported resume, linked `card` context, numbered `map` and `reachable` with or without a target. Reads existing snapshots and histories. |

Order reflects the proposed priority. Each increment includes help, offline examples, text and JSON, tests and review. [Arc 01](arc01-deck/arc-plan.md) closed at `ae8736d` on the local branch `project02/arc01-deck`. Arc 02 continues that branch and closed locally at `ca3b7d4` on `project02/arc02-compare-draws`. Arc 03 continued that branch and closed locally at `ef43b4c` on `project02/arc03-rulings`. [Arc 04](arc04-resume/closing-report.md#independent-arc-verdict) continued that branch and closed locally at `75500d1` on `project02/arc04-resume`. The first deck comparison leads directly to the next question, “What does one more card buy us?” Prioritise that comparison over extra catalogue work. Keep the existing printed lookup intact and make modelled results opt-in.

## Definition of done

A fresh offline session can use the four capabilities together on a fictional game. A player can tell what was printed, what someone observed, what follows from arithmetic and what remains unknown. [P01–P09](ledger.md) specify the demonstrations, counterexamples and approval. Compare the number of lookups needed for the same questions before and after. Keep the first playtest's speed impression qualitative.

Keep the accepted seven commands usable, preserve existing saved records and keep public queries independent of private files. Use Rust throughout, including helper tools and tests. Keep gameplay decisions at the table. No automatic deck repair, live game engine, new service, card harvesting, setup catalogue for unverified editions or extrapolation from rounded percentages. Generate the new table from card counts. Keep exact results conditional on the stated profile, draw process and effects. The first model covers the Action Deck only.

## Authority and status

Duncan selected the same Autonomous Mode as [Project 01](../project01-table-companion/project-plan.md) and initially limited the run to Arc 01. After its acceptance on 2026-12-25 he explicitly continued into Arc 02. On 2026-12-26 he continued the same mode for **Arc 03 only**. After the [Arc 03 verdict](arc03-rulings/closing-report.md#independent-arc-verdict) he explicitly continued with the same team for **Arc 04 only**. The run ends at the independent arc verdict. P07 remains Duncan’s. See the [fictional walkthrough](arc04-resume/closing-report.md#try-it-with-a-fictional-table). That run ended before integration.

On 2026-12-26 Duncan separately authorised merging and pushing the work. Main advanced by fast-forward from `046fd98` to `75500d1`. The planning branch carries the separate acceptance records. Hold tags and leave P07 open for the play session. Project acceptance stays with Duncan.

Sofie leads design, manages scope and independently checks the arc. Resume the same OpenAI Codex contexts and requested settings. CDC (`/root/cdc`, gpt-6.1-sol High) owns technical planning, CC assignments, independent slice review, integration review and retrospectives. CC (`/root/cc`, gpt-6-luna High) implements and tests. No substitutions or CRC. Settings are the recorded team selection, with no separate runtime attestation. Use the [arc preflight](arc04-resume/arc-plan.md) for ownership and gates.

## Version history

- v1.0 · 2026-12-25 · Proposed four increments from the first live playtest. All acceptance rows remain open.
- v1.1 · 2026-12-25 · Duncan endorsed expanding the probability table. Proposed moving draw decisions from fourth to second, after the deck check. Added P08–P09 for exact modelling and limits. The model design and order are proposals. Implementation remains unopened.
- v1.2 · 2026-12-25 · Duncan opened only Arc 01 with the previous team. Local commits and independent checks included. All subsequent arcs held.
- v1.3 · 2026-12-25 · Closed Arc 01 after independent release and table checks at `ae8736d`. P01 and P02 are complete. P06 has partial evidence only. No changes to the remaining roadmap. Counts alone cannot provide the scoring profile for Arc 02. The run ends here with main unchanged.
- v1.4 · 2026-12-25 · Duncan continued into Arc 02 with the same team. Opened the [expanded table and tally](arc02-compare-draws/arc-plan.md) against the accepted deck checker. Later arcs stay closed to implementation.
- v1.5 · 2026-12-25 · [Closed Arc 02](arc02-compare-draws/closing-report.md#independent-arc-verdict). P05, P08 and P09 accepted independently. P06 has further compatibility evidence and remains open for the integrated walkthrough. The model requires an explicit unordered profile. No later work or publication authorised.
- v1.6 · 2026-12-26 · Duncan opened [Arc 03](arc03-rulings/arc-plan.md) with the same Autonomous Mode team. Focus on player phrasing and rulings grounded in verified pictures.
- v1.7 · 2026-12-26 · Closed Arc 03 at `ef43b4c` after the ruling and picture walkthrough. P03 accepted. P04, the full P06 walkthrough and Duncan’s P07 decision remain open.
- v1.8 · 2026-12-26 · Duncan authorised [Arc 04](arc04-resume/arc-plan.md) on the same Autonomous Mode terms. P04 and the integrated P06 walkthrough are in scope.
- v1.9 · 2026-12-26 · Arc 04 accepted at `75500d1`. P04 and P06 complete. All four arcs are accepted locally. The project remains open for Duncan’s P07 decision.
- v1.10 · 2026-12-26 · Integrated and verified the [playtest revision](ledger.md#decision-history) on main. Tagging deferred.
