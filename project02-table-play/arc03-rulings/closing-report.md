# Arc 03 · Find a ruling by sight

**Accepted locally · 2026-12-26.** Both slices and all eight [arc criteria](ledger.md) are complete. Source `ef43b4c4f7719cca046c6a43e892470916e26957` remains on `project02/arc03-rulings`. Main remains at `046fd98`.

## Independent arc verdict

Sofie reviewed the two slice decisions, correction, [retrospective](cdc-retrospective.md) and packet at planning `b8df99b4e3556a04a47eaa5d27d5c419c2406cd1`. I accept A08 and P03. The picture lookup and compatibility evidence contributes to P06. The full walkthrough and Duncan's acceptance remain open.

### What changed at the table

I checked the two coloured allowances in the p. 12 Satchel illustration against p. 7 and an enlarged rendering. The inherited shared hand limit was wrong. Each player in a two-player game can hold **three Skills and three Bonuses**. With three players, a hand of three Skills and three Bonuses must lose one Bonus. The three Skills can stay. States and Characters use neither allowance.

At the old release, eleven of seventeen phrases missed entirely. Four answers opened with a different subject, one picked replacement from colour alone and one identified a banner. On the new release, fourteen give direct answers, one gives alternatives and two preserve an unknown identification with guidance. These are results for the specified phrases, without an assumption about open-ended language.

| Question | Baseline at ca3b7d4 | First usable answer at ef43b4c | Book pages |
| --- | --- | --- | --- |
| rules draw | Miss | Choose extras before revealing if unlocked. A lock also prevents the group trade. | 11, 17 |
| rules hand limit | Setup recipe | Separate Skills 5/3/3/2 and Bonuses 4/3/2/2 for 1–4 players | 12, 23 |
| rules starting deck | Miss | 35 common, five per explorer, four general Curses, one per selected Clue. Use the deck check. | 9 |
| rules advanced skills | Miss | Experience purchase cost, acquisition during play and the deck check | 6, 23 |
| rules turn | Setup recipe | Agreement, repeat allowed, fallback to the left, permission to join on the same terrain | 10 |
| rules exploration | Movement | Resolve fog before opening the space. Movement is separate. | 18–19 |
| icon cuneiform | Miss | Letter-like marks, matching brown effect | 5, 11 |
| icon decipher | Miss | Same picture and effect. Both phrases are informal. | 5, 11 |
| icon eye | Miss | Identification unknown. Distinguish a free white action, brown effect and action already performed in a placement arrow. | 10–11, 15, 24 |
| icon gold arrow | Replacement assumed | Ambiguous. Compare placement, an action inside the arrow and green-to-gold diamonds. | 6, 15, 17, 24 |
| rules permanent event | Miss | Point to active terrain. A pictured action in the arrow cannot be repeated there while attached. | 15, 6 |
| rules banish | Discard first | Banished divider until game end. Replacement needs its own instruction. | 17, 16 |
| rules food | Miss | Using inventory food costs one durability. Read the particular recovery and destination. | 5, 10–11, 21 |
| icon eat | Miss | Crossed utensils in a white action square | 10–11, 21 |
| rules quest item | Miss | Shared Satchel & Journal, available to consult | 15, 23 |
| icon banner | Partial match | Keep base or add matching value. Check design and qualifying use. Colour alone is insufficient. | 14, 21, 24 |
| icon totem | Miss | Unknown. Conditional guidance for a number banner without revealing an alternate card. | 14 |

The same picture previously required finding the descriptive term in the icon key after a failed `icon cuneiform` lookup. One command now returns the meaning and the existing checked crop when the illustrated edition is present. For an ambiguous arrow, the player can choose a candidate ID after comparing the actual shape. An unseen card's meaning stays open.

### Independent reproduction


I built a locked offline release from a fresh Git archive of `ef43b4c` with Rust 1.100.1. Formatting, all-target release Clippy with warnings denied, docs with warnings denied, 99 native tests, one doctest, reference validation and the full branch whitespace check passed. The receipt-failure diagnostics in the test output came from intentional failure cases.

- I replayed the 17 questions and eight additional probes in text and schema v1 JSON, both quoted and split into arguments. The extra probes covered keeping a Skill, an eye inside an arrow, placement, green-to-gold replacement, magnifying glass, fire and two invented terms. With a populated two-entry synthetic history and again with a malformed one, public replies matched the clean run byte for byte and history bytes stayed unchanged. The state command distinguished the two histories.
- The illustrated walk yielded 18 answers among the 25 probes. I checked 49 visual references including the guidance on unresolved questions. After accounting for visual references the JSON matched the text-only edition's JSON. All 20 additional nonmatch and control cases passed.
- I compared 266 outputs with `ca3b7d4` in each of two matched environments. Both with and without illustrations, 236 were identical and 30 changed as intended. These were 15 rulings in two formats covering setup and limits, turn, hand limit, decks, setup, State, Bonus, Permanent event, available and performed actions, matching effects, replacement, banner, utensils and letter marks. The snapshot, route, deck, printed probability, profile and tally checks were unchanged. An intervening rerun paired an illustrated candidate with a plain baseline. Only 40 of 266 matched because visual references differ. I discarded that comparison and replicated both matched runs.
- The archived edition and the new ignored edition built directly in the Arc 03 checkout matched fully. Both validated with seven topics, 36 icons, 21 actions, 63 crops and 763 local links. All 24 page images and 63 crops matched the original edition byte for byte. The PDF and original manifest hashes stayed unchanged. The new manifest SHA-256 is `637009b25504b2469f08eb0a2264a3a15150b5b04c6df535b1dc23afcca51b84`. All 25 illustrated replies matched the release in the checkout in both formats.

### Findings and limits

I withheld acceptance of `e6585b6`. Banishment pointed to an extra page, nonexistent dotted identifiers could reach ordinary search aliases, and the matching-effect description needed its conditions. I read the guard and checked the corrected release. `icon banish` points to p. 17, `icon action.decipher` stays unknown and `icon decipher` still retrieves the checked picture. The earlier hand-limit misreading and the failed controls remain in the slice reports.

CDC checked the same final revision on Rust 1.100.1 and 1.92, including the 99 native tests and one doctest on each. The 1,350 comparisons in that review measure the second slice against the first. My 266 per environment measure the whole arc against Arc 02. Both sets preserve unrelated commands. I accept the technical evidence with the recorded process deviation. Some early additions used messages and plan history in place of numbered prompts. The initial assignments and correction remain available. Future changes should receive their own numbered instructions when issued.

Run these from the Arc 03 checkout with its own illustrated reference.

```sh
target/release/seventh icon cuneiform
target/release/seventh icon 'eye in gold arrow'
target/release/seventh rules hand limit
target/release/seventh --json rules permanent event
```

This release searches descriptions. It cannot identify arbitrary pictures or infer a card outcome from artwork. Keep the existing edition in main intact. When integrating later, build a fresh edition for the changed reference metadata. No merge, push or next arc was authorised.

## CDC handoff at planning `b8df99b`

The following records the state before the independent arc decision above.

CDC technical close complete at clean source `ef43b4c4f7719cca046c6a43e892470916e26957`, branch `project02/arc03-rulings`. A01–A07 pass; A08 is reserved for Sofie's independent disposition. No later arc or project acceptance is claimed.

[Project](../project-plan.md) · [Arc plan](arc-plan.md) · [Ledger](ledger.md) · [Retrospective](cdc-retrospective.md).

### Delivered and composed

[Slice01](slice01-focused-rules/cdc-verification.md) adds focused rule briefs while keeping broad canonical topics. [Slice02](slice02-symbol-context/cdc-verification.md) adds checked symbol context, informal hints, alternatives, strict IDs and safe runtime text/diagnostics. Both have separate verbatim CC reports, independent verification and retrospectives. Source stayed CC-owned; CDC edited planning only. Same authorized two-contributor team, Rust only, no dependency change, merge, push, publication or private-original mutation.

| Arc row | Concrete disposition | Evidence |
|---|---|---|
| A01 | Draw/lock, eligible one-Skill retention, portrait participation, independent Skill/Bonus capacities, initial pool and XP distinction pass | [Slice01 R01/R02](slice01-focused-rules/cdc-verification.md); final84 unchanged rule/follow-up outputs |
| A02 | Active/joining rules, paid fog action, discovery without figure movement and separate movement pass | [Slice01 R02](slice01-focused-rules/cdc-verification.md) |
| A03 | Placement, ordinary banish versus replacement, card destinations, actual inventory-food procedure and shared Quest location pass | [Slice01 R03](slice01-focused-rules/cdc-verification.md), [Slice02 V03](slice02-symbol-context/cdc-verification.md) |
| A04 | Actual letter-marks/utensils pictures, informal labels, white/brown/attached-arrow roles, non-item effects and conditional unknown eye pass | [Slice02 V01/V02](slice02-symbol-context/cdc-verification.md) |
| A05 | Gold/curved alternatives, precise linked-diamond replacement, base-plus-matching-banner value, colour insufficient and unknown totem pass | [Slice02 V03/V04](slice02-symbol-context/cdc-verification.md) |
| A06 | All 17 design prompts replayed both formats; first answers, alternatives, pages, guides and real picture routes checked. Final14 answered, 2 deliberately unknown with context, 1 ambiguous | [Both slice walks](slice02-symbol-context/cdc-verification.md) |
| A07 | Exact release, prior families, strict data/controls, optional older-root fallback, fresh real edition, unchanged inputs and preserved history pass | [Final release evidence](slice02-symbol-context/cdc-verification.md) |

The initial baseline had11 unmatched prompts; several matches led with the wrong rule, and gold arrow selected replacement too confidently. Ten rule questions now lead with their actual answer. Eye and totem remain unverified rather than receiving invented identities. Conditional eye-in-arrow guidance contains the full attached-terrain/while-present restriction. Verified glyphs open their crop route; uncertain shapes provide a page route and candidate IDs for further frame comparison.

### Exact final evidence

The independently exported final archive matches all 67 tracked source files. Current Rust 1.100.1 and MSRV 1.92 each pass 99 native checks plus one doctest; formatting, all-target check, warning-denied Clippy/rustdoc, bins, validation and optimized release pass. No existing assertion was weakened; the earlier unsupported-version witness changed only its injected value under explicit authority.

Final independent consumers include 150 three-context text/JSON walks and 216 additional symbol cases. All 84 accepted rule/follow-up outputs remain byte-identical. Across 1,350 old/new comparisons against Slice01, 1,206 remain identical; 144 changes are confined to 24 queries over eight intentionally improved symbol records. Strict checks reject 32 malformed symbol datasets and seven unsafe runtime-field datasets through both entrypoints after valid positive controls;24 hostile-query cases and directory/symlink inputs also pass the intended rejection controls.

A fresh real private edition validates 24 pages, 7 topics, 36 icons, 21 actions, 63 crops and 763 links, with zero warnings on every rendered page. All 87 PNGs remain byte-identical, all six manifest input hashes independently match, and actual generated crop/page rows and 45 returned visual routes resolve. The generated index displays labels/images/routes; primary JSON, fallback and normal replies establish the semantic conditions. Source/public/private fixtures preserve 67/149/34 input files across queries. Owner PDF and 116 edition files remain unchanged.

### Retained failures and technical bubble-up

The inherited combined hand cap was wrong. Sofie found the chart's separate green/blue columns; CDC confirmed at 6×, and broad/focused data, tables, glossary and icons were corrected. Current rules supersede that incorrect claim; earlier project acceptance records remain historical.

Other retained findings include the inaccurate initial alias-precedence readback, an invalid shared-validation fixture, a missing chart citation, incomplete food/deck guidance, wrong primary banner arithmetic, a phrase-only missing-ID workaround, unqualified inventory wording and the false p. 16 Banish locator. Correction01 resolves the remaining symbol class of errors. CC test/Clippy failures and reviewer harness/cwd/syntax failures remain attributable in slice records; green gates were not treated as factual acceptance.

Early additive instructions used committed history/direct messages rather than numbered prompts. That discrepancy is explicit; original prompts and reports remain intact, and Correction01 uses the canonical next-unused path. No timeline or missing assignment was reconstructed.

Integration needs the updated public data with the reader. The optional presentation file's absence preserves older presentation behavior. Changed icon/action rendering inputs require a fresh private edition through the documented new-output route; the old owner edition was preserved. This is operator integration follow-through, not unfinished CC source work. P03 and affected P06 disposition, project status and A08 remain with Sofie. The authorized endpoint is Arc03; no further work opened.
