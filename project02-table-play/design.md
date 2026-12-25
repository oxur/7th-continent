# Design · Questions at the table

[Project plan](project-plan.md) · [Acceptance ledger](ledger.md)

Proposed interactions below use fictional examples. Command spelling can change during arc planning. Start with the existing offline Rust query paths at `046fd98`. Keep one calculation or interpretation behind both renderers. Preserve the current versioned contract for existing requests and inspect all consumers before changing any response shape.

## Count without disturbing the game

```text
seventh deck --players 2 --curses 1
seventh deck --players 2 --curses 1 --draw 37 --discard 10 --held 3 --built 0
```

For the standard setup show 35 common Skills, five per participating explorer, four general death Curses and one matching Curse per selected Clue (p. 9). Owned expansions do not select Clues. Count the matching skull card, leaving the Clue itself in the shared journal. Explain how to recognise portrait Skills and the experience cost on Advanced Skills.

Keep two questions separate.

1. **Where are the cards?** Expected total equals the opening total plus known additions minus known removals. Account for draw, discard, hands, Action cards in built items and any temporarily set aside or currently revealed. Count individual Action cards in a stack, exclude Adventure items and avoid double counting. Ask for totals at rest or account for the pending draw. State the standard setup and unchanged-pool assumptions. Preserve omitted counts as unknown. If the only missing quantity is the draw pile, report its expected size and mark it inferred. Never describe an inferred count as a successful independent check.
2. **Which cards are they?** A matched total alone says nothing about membership. As a follow-up accept finer counts for common Skills, each participating portrait, other portraits, matching Curses, general death Curses and exceptional cards. Show a surplus and a shortfall together even when they cancel. Only identify a particular card if supplied evidence supports it. An eight-point Skill at setup merits a check. An earned Skill later may be legitimate.

Reject impossible inputs, including negative counts and overflowing arithmetic. A mismatch between valid counts deserves a useful answer. No writes or automatic redistribution. Defer lists of edition-specific IDs, duplicate detection by ID and optional mode recipes until verified inputs exist. Unsupported variants should be named explicitly.

## Compare draws

“What does it cost us to go from eight cards to ten, and how much safer does that make us?” Show the chance of meeting **at least** the requested number of successes, the change in percentage points for each additional card and the number of cards left. Players decide how much to spend. Draw size is chosen before revealing cards.

### Two ways to read the table

- **Printed.** Keep `seventh odds --cards 6 --stars 6` and the source table unchanged. Page 13 gives 22% here. Its six draw columns and seven difficulty rows contain 34 percentages and eight blank cells. Preserve blanks and out-of-range requests separately. The chart describes initial Skills and omits lucky 7 effects and Advanced Skills. It does not imply a legal draw cap.
- **Modelled.** A proposed `seventh odds --profile example.json --cards 6..12 --stars 6` compares draw sizes. With `--stars 1..10` show a grid. Allow single values too. Label the profile, remaining size, assumptions, modifiers and exact or rounded display. Keep printed and computed values distinct even where their ranges overlap. A calculated zero has a different meaning from missing data.

First deliver an offline comparison beyond six cards for an explicit, unordered profile. Include an immediately usable fictional example and a short guide for recording a real opening deck once during setup. In a later session, subtract known cards outside the draw pile and include known additions only when all changes are accounted for. Never ask players to inspect hidden cards during play. Verify any proposed standard profile against the correct edition and character selection before shipping it. No verified opening icon inventory is assumed here.

### Inputs and scoring

Each row counts physical cards with a particular combination of **whole stars, left halves, right halves and lucky 7s** on the draw strip. Include zero-scoring cards, including ordinary Curses. Preserve combinations on a single card. Separate totals for each symbol lose information about what can be drawn together.

For a hand, sum each component across its cards. With fixed guaranteed successes B and a confirmed benefit M per lucky 7, score

```text
whole + min(left, right) + B + M × sevens
```

Use the final difficulty and card cost after any group trade or reductions. Default to no bonuses and say so. Respect a supplied lock and minimum. An unknown effect can leave only base odds available. A separate `tally` uses the same arithmetic, reports spare halves and flags any unresolved effect. Three whole stars, four left halves and two right halves give five base successes and two spare left halves.

### Count combinations exactly

Assume a uniformly shuffled pile of N cards drawn without replacement. Group identical profiles. Starting at one empty hand, process each group of m cards by taking j copies in every feasible way. Add their joint symbols and increase the draw count by j. Multiply the incoming number of hands by the binomial coefficient C(m,j). Combine equal states and retain all requested draw sizes in one pass.

For each k, sum counts of hands that reach the threshold and divide by C(N,k). Reuse the score distribution for every difficulty. Keep integer counts exact with checked arithmetic or arbitrary precision. Round only for display, including gains computed from the unrounded probabilities. Give the successful and total hand counts in machine output with lossless integer representation. Check resource limits before allocating, and return a clear unsupported result if exact computation exceeds them. Exercise a standard 50-card size through twelve draws before accepting the implementation.

### A small table we can check by hand

Imagine twelve cards. Five show one whole star each, three have only a left half, three only a right half, and one is blank. We need six successes with no bonuses. This is a fictional arithmetic check.

| Cards | Winning hands / all hands | Chance | Gain over preceding row | Cards left |
| ---: | ---: | ---: | ---: | ---: |
| 8 | 72 / 495 | 14.55% | — | 4 |
| 9 | 118 / 220 | 53.64% | +39.09 pp | 3 |
| 10 | 66 / 66 | 100% | +46.36 pp | 2 |

For eight draws, taking all five whole stars allows 27 ways to choose three more cards containing at least one of each half. Taking four whole stars gives five choices of the omitted star and nine ways to take two halves of each kind. That gives 27 + 45 = 72. For nine draws the contributions from five, four and three whole stars are 33, 75 and 10. With ten draws even the two most damaging omissions leave six successes.

### When to withhold a number

Knowing the pile size or its Curse count alone cannot determine success odds. With missing profiles, conflicting counts, a known rearranged top or bottom, or an unmodelled effect, explain which assumption fails. Offer a clearly labelled hypothetical baseline only when its own inputs are complete. Do not silently load a private checkpoint or assume independent draws.

Drawing exactly N cards is covered. A request for N+1 or more crosses into the Discard Pile and a Curse there can end the game (pp. 11–12, 17–18). Flag those rows individually. Preserve valid rows. Defer mixed-pile risk, ordered cards and effects that depend on player choices to a separate design decision.

## Questions in the players’ words

Use existing topic IDs, checked source locations and context before adding records. A hit that answers a different question still counts as a miss. Start with these examples and keep the expected distinction in each test.

| Input | What the first answer should resolve |
| --- | --- |
| `rules draw`, `rules hand limit` | Show the optional draw and lock condition, or actual capacity, as appropriate. For keeping a Skill distinguish participation from portrait eligibility. |
| `rules starting deck`, `rules advanced skills` | Show the initial components or the significance of the XP cost and point to the deck check. |
| `rules turn`, `rules exploration` | Identify who can act or how to open fog. Keep movement and actions on revealed terrain distinct. |
| `icon cuneiform`, `icon decipher`, `icon eye` | Use a verified picture, give the action name and explain how its frame affects use. An eye inside a placement arrow has already been used on the attached terrain. |
| `icon gold arrow`, `rules permanent event`, `rules banish` | Distinguish a placement arrow, ordinary banishment and a replacement instruction. If the shape is unclear, present the alternatives. |
| `rules food`, `icon eat`, `rules quest item` | Identify the relevant location and procedure. Recovery amounts and return instructions come from the specific card. |
| `icon banner`, `icon totem` | Explain the matching design and value. Colour alone cannot establish a match. Leave unverified shapes unidentified and alternate contents unseen. |

Check `rules/data`, the shared Rust data validation, visual references and the consumed CLI output together. New pictures need checked evidence. If the pinned book lacks a glyph, preserve the unknown until an approved source supports it. Do not add a guessed crop to satisfy coverage.

## Resume and choose

- Offer a short view with checkpoint date, figures on named numbered terrain, recorded choices and immediate loose ends. Keep evidence available in the full reply. Mark a conditional next turn as a house convention. A reported item with no recorded holder stays unassigned. Preserve historical questions separately.
- Put uncertainty beside each inferred count. Render punctuation naturally in terminal text while preserving control-character protection, Markdown safety and JSON values. Avoid deriving structured facts by parsing journal prose.
- Associate recorded choices with the selected terrain through recorded links. If an action was used, show why it is unavailable only when evidence supports that conclusion. An omitted action is unknown. Earlier checkpoints cannot see later discoveries.
- Let `reachable` list destinations without guessing a target first. Reuse the existing route checks and show printed numbers on paths and figure positions. Keep split or hypothetical origins explicit. A nearby event is not a destination. Mark inferred edges and incomplete coverage, and direct players to the departure cost. Check the same distinctions in `map` and `card`.
