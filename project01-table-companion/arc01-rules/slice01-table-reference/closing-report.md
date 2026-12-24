# Slice 01 CC closing report

## Intake

Assignment `arc01-rules/slice01-table-reference/cc-prompt.md` at planning b2904818ee0adf3577ffc4c0e73b0edaee1ff084, descending from 9b69db8d33e9f815daed7c03a62acec1e73d0bd8. Source worktree arc01-rules, project01/arc01-rules at 191c2bd8964966ac682b2aa1caa48a5402b34127 clean. Requested OpenAI Codex gpt-6-luna High. Backend identity not independently reported. CDC owns planning and independent review. CC owns only source and index.

Read manifest and source baseline README, ignore and license; no local AGENTS at source or lab ancestor. Read project plan and ledger, arc plan and ledger, slice plan and ledger and initial prompt. Loaded collaboration-framework SKILL (1–587) and rust-guidelines SKILL (1–611), engineering methodology Notes for Codex through Two-Contributor Closure and Autonomous Mode (26–157, 330–554), prompt intake (305–406), project-management README (1–232), closing slices (1–122), row closure (1–81). Initial combined output truncated; recovered skill portions by bounded ranges. Rust chapters are conditional on Rust work, absent here. Planning changes and later slices are outside assignment.

PDF SHA-256 4f7f252f3b13e221c2172daef4f4c3228ec80a68dd751875b499852b86c3fd36, 24 pages, PyMuPDF 1.26.7. Extracted all pages, read text in ranges 1–350, 351–700, 701–1050, 1051–1268. Visually inspected all 24 pages in pairs, including p.13 table and p.24 legend. Extraction omits symbols and misorders columns. Private renders and text are temporary inspection material only. Detailed inventories and table checks follow.

## Contract readback

The slice prompt sections 3–5 and rows S01–S10 require a plain offline route from AGENTS to concise explanations, seven topics, symbol key and versioned JSON. The physical card overrides the book. Keep private source material, artwork, personal state and unseen card outcomes out of Git. A number can summon a card or identify terrain already in play; its role and leading zeros matter. The action sequence must track each drawn card's origin when the deck runs out, and a Curse from the discard then ends play. State loss precedes replacement. Mandatory actions follow the current action, while locked costs and all-character participation have distinct meanings. The data must link stable IDs and pages, preserve unknowns and printed odds blanks, and reject future unsupported versions in consumers. Only the 21 named files may change. Check structure, visual meaning, walkthrough and privacy, commit named paths locally, return attested evidence for CDC review. No executable product, private edition, publishing, planning writes or other arcs.

## Candidate and source review

Source commit `2d13ee4fdc9ac76e05a08288a4a32610071a4b98` on `project01/arc01-rules`, parent `191c2bd8964966ac682b2aa1caa48a5402b34127`. Local commit only. Status clean after commit. No push, merge, planning edits, external actions or later-slice work. The license is unchanged.

The 21 changed paths are

```
.gitignore
AGENTS.md
README.md
rules/README.md
rules/data/README.md
rules/data/actions.json
rules/data/icons.json
rules/data/odds.json
rules/data/sources.json
rules/data/topics.json
rules/glossary.md
rules/icons.md
rules/index.md
rules/quick-reference.md
rules/topics/action-resolution.md
rules/topics/consequences.md
rules/topics/exploration-and-movement.md
rules/topics/items-and-crafting.md
rules/topics/saving-and-endings.md
rules/topics/setup-and-limits.md
rules/topics/states-and-life-force.md
```

Self-review compared prose, data and page images. The all-character symbol is one red stepped fist. A board reset is a possible consequence, not a separate glyph. The red frame concerns mandatory timing for the involved group. The movement examples distinguish walking, snowshoes and an anchor, with the anchor named swim/sail on p. 14. Corrected the initial conflation before commit. The p. 10 item example includes crossed utensils, recorded descriptively without assigning an unprinted effect. The p. 19 movement route leads from the icon record to the icon key, movement topic and quick reference/index. Checked the action sequence, card origin across exhaustion, State replacement order, stack limits and transfer cost together with the corresponding exceptions. The quick reference has 1770 words by wc. No private payload or adventure catalogue is included.

## Checks and limitations

Executed the following commands against the actual source worktree (`S`) and unique inspection directory (`D`), with the full paths shown by these assignments.

```bash
D=/private/tmp/seventh-slice01-cc-FslNtv
S="$HOME/lab/oxur/7th-continent/.worktrees/arc01-rules"
python3 "$D/check.py" "$S"
git -C "$S" diff --check 191c2bd8964966ac682b2aa1caa48a5402b34127 HEAD
git -C "$S" diff --name-only 191c2bd8964966ac682b2aa1caa48a5402b34127 HEAD
git -C "$S" status --porcelain=v1
git -C "$S" rev-parse HEAD
shasum -a 256 "$D/check.py"
git -C "$S" check-ignore -v -- .local/example.md private/example.md expedition/example.md example.pdf rules/example.pdf
wc -w "$S/rules/quick-reference.md"
```

All exited 0. Diff check had no output, name-only listed the 21 paths above, porcelain was empty, and HEAD was the candidate above. The one-off script SHA-256 was 842fd9e0698cc3afeda8657667cb901bc25cce070f391dc40a944f3593566dee. It rejected duplicate JSON keys, checked exact shapes, versions, types, unique IDs, references, relative topic paths, page bounds, nonempty strings and UTF-8. It checked all 5 JSON files, 7 topics, 36 icons, 10 action records, 1 source and 42 odds cells. It checked 15 Markdown files and 143 local links, with zero fragment links in the delivered files. It checked all files as UTF-8. Shared aliases cost, explore and hidden number resolve by record type and context. No JSON paths use fragments. The 3-card/2-success cell is 75; 1-card/4-success is null; 7 cards is outside the table. These are structural and printed-table checks, not independent proof of semantic correctness.

Before commit, `git diff --check` and `git diff --cached --check` exited 0. Inspected `git diff --cached --stat`, `git diff --cached --name-only`, `git diff --cached --numstat` and the Markdown diff, with truncated output supplemented by the authored sections. Staged and committed only the named paths with `git add --` and the exact `git commit --only` command in the assignment. `git ls-files` showed the 21 paths plus LICENSE. Ignore checks matched all five hypothetical paths. The original Rust ignores remain.

Initial combined skill output and a large diff output were truncated. Read skill ranges in smaller chunks and inspected the authored Markdown sections. A temporary locator-edit script raised KeyError 20 after writing topics and actions in the temporary copy. Corrected its page lookup and reran the icon update, then copied the corrected named files and reran checks. No failed check or transient private file was committed. One source-reference refinement occurred after staging and was restaged before commit. No automated product gates exist at this baseline. No Rust or Python product was delivered.

## Table walkthrough

Each route starts at AGENTS → quick reference. The following are manual source comparisons against the owner’s pages and the tracked route.

| Question | Route after quick reference | Result |
|---|---|---|
| Curse in discard | states-and-life-force | An ordinary deck-origin Curse is zero and discarded. A Curse from the shuffled discard while the deck is empty loses immediately, including State reveals. Preserve origin in mixed draws. pp. 6, 12, 16–18 |
| Seven steps, Skill, full hand | action-resolution | Item, Cost, Result, Skill, Discard, Consequence, Hand limit. At most one Skill across the action, eligible owner only. Temporary excess is cleaned after consequence. pp. 11–13, 22 |
| Locked, mandatory, all-character | action-resolution → icons | Lock prevents extra draws and the group trade; hand/inventory effects may reduce cost. Mandatory waits for the current action with the same involved group. All-character requires everyone. pp. 10–11, 15, 24 |
| Half-stars and lucky 7 | action-resolution → icons | Complementary halves require cards facing the same way. A 7 gives no success without a matching effect. Left-strip symbols count only when revealed in Result. pp. 12–13, 24 |
| Character plus two States | states-and-life-force | A loss-marked State costs three cards before adding it. A duplicate still pays using the old hand before replacement. Prevention avoids acquisition and loss. p. 16 |
| Move, block, explore, numbox | exploration-and-movement → consequences | One available action pays its printed cost. All involved move to one connected terrain, possibly across several cards. Events can interrupt. Exploration resolves fog before replacement and does not move figures. Numbox takes from the deck. pp. 14, 18–19 |
| Unseen 007 | consequences | Role and variant unknown without text. Preserve leading zeros. A visible terrain ID is distinct from an instruction to take a card. pp. 14, 16, 19 |
| Two players and joining | setup-and-limits → saving-and-endings | Three Skills/Bonuses, three items, three cards per item per player. Hand limits for 1–4 are 5,3,3,2; item limits 4,3,2,2; cards per item 4,3,3,2. Joining enforces new limits immediately. pp. 7, 15, 22 |
| Craft, combine, transfer | items-and-crafting | Missing resources do not prevent crafting. Compare new card to the top keyword, add durability up to six, respect stack limits. Give/swap complete items on the same terrain for two Action cards. Received items cannot be recombined. pp. 20–21 |
| Photograph or save | saving-and-endings | Photo records observations. Formal save requires shared terrain and no action or mandatory action pending. Preserve groups and durability, then restore decks, terrain, figures, shared cards and items in order. pp. 21–22 |
| Discard, return, banish, green/gold | consequences | Action discard goes to Discard Pile, Adventure/Exploration discard to Past. Return restores original deck. Banish stores separately until game end. Take green before gold, check Past/banished if only gold, and restore the Past when no matching card is available. pp. 14–17, 23 |

## Page coverage

Visual inspection covered all 24 pages in addition to the complete text extraction. The page map below records the main uses. The cover and credits add no playable rule.

| Page | Disposition |
|---|---|
| 1 | Cover, source identity |
| 2 | Introduction, component list and contents |
| 3 | Objective and action overview, setup/action/endings topics |
| 4 | Adventure types, consequences and setup |
| 5 | Item, Quest, State and Bonus, setup/items/States |
| 6 | Exploration and Action types, setup/life force |
| 7 | Character, shared card, Clues and Save cards, setup/saving |
| 8 | Board and player zones, setup |
| 9 | Setup sequence and deck ordering, setup |
| 10 | Turn selection, sources and mandatory timing, setup/action |
| 11 | Item and Cost steps, lock and participation, action |
| 12 | Result through hand limit, action/life force |
| 13 | Action example and printed odds, action/data |
| 14 | Numbered consequences and terrain, consequences |
| 15 | Revealed card handling and item limits, consequences/items |
| 16 | State acquisition, back links and discard, States/consequences |
| 17 | Banish, return, durability, movement and life force, consequences/States |
| 18 | Exhaustion example and exploration, States/movement |
| 19 | Reachability, hidden numbers and table space, movement/items |
| 20 | Crafting, stacking and relinquishment, items |
| 21 | Use, transfer, save and resume, items/endings |
| 22 | Endings, joining/leaving and reminders, endings/action |
| 23 | Definitions used in glossary, credits non-rule |
| 24 | Symbol legend, icon key and data |

## Visual symbol inventory

Descriptions below map the inspected legend and examples to the stable IDs. The red stepped fist is one entry, including the board-reset possibility. The blue and purple banners share a number-adjustment rule. The additional half-star and back-link entries come from the action and hidden-number examples.

| ID | Visual witness | Pages |
|---|---|---|
| icon.action-deck | Blue diamond | 6, 24 |
| icon.adventure-deck | Green or gold diamond | 4, 14, 24 |
| icon.exploration-deck | Grey diamond | 6, 18, 24 |
| icon.curse | Skull | 6, 17, 24 |
| icon.skill | Blue hand | 6, 12, 24 |
| icon.state | Orange hand | 5, 7, 16, 24 |
| icon.bonus | Green hand | 5, 15, 24 |
| icon.item | Black die | 5, 15, 20, 24 |
| icon.quest | Brown book | 5, 7, 15, 24 |
| icon.temporary | Hourglass | 5, 15, 24 |
| icon.permanent | Curved placement arrow | 4, 15, 24 |
| icon.purchase | Grey ornate X | 6, 23, 24 |
| icon.available | White square | 10, 11, 24 |
| icon.performed | White square in a placement arrow | 10, 15, 24 |
| icon.mandatory | White square with red jagged frame | 10, 15, 19, 24 |
| icon.matching-effect | Brown square | 11, 12, 21, 24 |
| icon.lock | Red padlock | 11, 24 |
| icon.all-character | Red stepped fist | 10, 11, 24 |
| icon.terrain-prohibition | Red barred circle | 20, 24 |
| icon.cost | Blue diamond X+ | 11, 24 |
| icon.cost-reduction | Blue diamond with minus X | 11, 24 |
| icon.difficulty | Gold star with X | 11, 24 |
| icon.success | Full gold star | 12, 24 |
| icon.half-star | Left or right half of a gold star | 12, 13 |
| icon.lucky-seven | Dark stylized 7 | 12, 13, 24 |
| icon.success-per-seven | Gold star over stylized 7 | 12, 24 |
| icon.success-panel | White panel | 11, 12, 24 |
| icon.failure-panel | Dark panel | 11, 12, 24 |
| icon.numbox | Dark-green numbered box | 14, 24 |
| icon.explore-replace | Grey diamond arrow to green | 18, 24 |
| icon.banish-replace | Green diamond arrow to gold | 17, 24 |
| icon.move-consequence | Black four-way arrow | 19, 24 |
| icon.banner | Blue or purple flag with pictograph and value | 14, 24 |
| icon.durability-loss | Minus and black X die | 17, 24 |
| icon.state-loss | Crossed cards beside orange hand | 16, 24 |
| icon.hidden-link | Number with question marks or back-link marker | 16, 19 |

## Action picture inventory

Named examples use the book’s action names. Snowshoes and crossed utensils are descriptive labels only. The anchor is the swim/sail example on p. 14. Page 19 shows three movement pictures. Page 4 and the terrain on p. 8 show walking and its consequence. Page 8 also shows the pathfinding picture on the Exploration card. The p. 10 item illustrates the crossed-utensil picture.

| ID | Visual witness | Pages |
|---|---|---|
| action.fight | Sword in white square | 3 |
| action.dig | Shovel in white square | 11, 13, 21 |
| action.pathfind | Pathfinding sign in white square | 18 |
| action.move | Walking figure in white square | 19 |
| action.swim-sail | Anchor in white square | 14, 19 |
| action.snowshoes | Pair of snowshoes in white square | 19 |
| action.craft | Crafting tool in white square | 20, 21 |
| action.make-fire | Flame in white square | 20, 21, 24 |
| action.rest | Bed in white square | 24 |
| action.crossed-utensils | Crossed utensils in white square on the item example | 10 |

## Printed table comparison

The p. 13 visual table was checked row by row, with columns 1–6 drawn cards and rows 1–7 required successes. The 42 positions comprise 34 printed integers and 8 unprinted cells. A dash below denotes an unprinted cell.

| Required | 1 | 2 | 3 | 4 | 5 | 6 |
|---|---|---|---|---|---|---|
| 1 | 55% | 88% | 97% | 99% | 99% | 99% |
| 2 | 6% | 45% | 75% | 90% | 97% | 99% |
| 3 | 2% | 14% | 39% | 65% | 82% | 91% |
| 4 | — | 2% | 14% | 34% | 55% | 72% |
| 5 | — | — | 3% | 12% | 27% | 45% |
| 6 | — | — | 1% | 4% | 11% | 22% |
| 7 | — | — | — | 1% | 3% | 9% |

The printed model uses 35 common initial Skills and five specific Skills per character, constant across player counts. It excludes lucky-7 icons and Advanced Skills. No current-deck calculation or extrapolation is supplied. The player-limit rows were visually checked on pp. 7 and 15 and cross-checked against the setup and quick tables.

## Proposed row dispositions

All ten are proposed done with attested evidence. CDC owns reproduction and acceptance. No ledger was edited by CC.

| Row | Proposal | Evidence |
|---|---|---|
| S01 | proposed done | AGENTS → quick reference, index, glossary and topics; walkthrough above, 1770 words, 143 local links |
| S02 | proposed done | setup-and-limits and action-resolution; visual pp. 3–11, 15, 22–24, all four player-limit rows |
| S03 | proposed done | action-resolution and states-and-life-force; seven-step, lock, half-star and mixed-origin cases above |
| S04 | proposed done | consequences and states-and-life-force; numbered roles, State payment and destination routes above |
| S05 | proposed done | exploration-and-movement and consequences; reachable chain, interruption, hidden link and table-space procedure |
| S06 | proposed done | items-and-crafting; resource, top-card keyword, cap and transfer comparison on pp. 20–21 |
| S07 | proposed done | saving-and-endings; save order, resume, elimination and joining on pp. 21–22 |
| S08 | proposed done | icons.md, icons.json and actions.json; visual inventory above, including separate frame, lock and participation meanings |
| S09 | proposed done | five JSON files and data/README; structural check and all printed table cells above |
| S10 | proposed done | exact 21-file commit, full source inspection, clean status, ignore checks and this report; independent review pending |

## Findings and artifact inventory

No known unresolved implementation finding. The symbol descriptions for unnamed pictures are intentionally descriptive, and card-specific text still governs. Source comparison is self-review, with particular uncertainty around small illustrations of unnamed actions. CDC should independently inspect the visual inventory and source locators. The temporary directory contains inspection renders, text, a one-off check and authoring material. None are source deliverables. The report is the only slice supporting evidence returned for preservation by CDC.

## Bubble-up to the arc

The candidate delivers the first usable plain offline reference on the dedicated source branch. A fresh reader can follow the table routes and inspect printed-page evidence without generated material. The source is locally committed and unmerged. The checked IDs and page references provide the input for the planned illustrated edition.

Visual extraction loses symbols and misorders the printed odds. The all-character fist and red mandatory frame require separate interpretations, and the movement pictures need visual checking. Those observations support the planned visual QA in Slice 02. No additional arc or scope change is proposed.

Specified versus delivered includes all 21 named source paths, seven topics, the icon and action key, five JSON contracts, original explanatory Markdown and the requested checks. No executable consumer, private edition, campaign data, artwork, or later-arc capability was delivered, as specified. Independent acceptance and the arc composition gate remain pending.


---

<!-- CC correction 01 report, preserved verbatim by CDC; source 81fefcd -->

# Slice 01 correction 01 · CC closing report

## Intake

Current assignment `arc01-rules/slice01-table-reference/cc-prompt-iteration01.md`, planning 2a011bc95a86f588cd857e38750969267c3001f2, descending from b2904818ee0adf3577ffc4c0e73b0edaee1ff084. Source `project01/arc01-rules` at 2d13ee4fdc9ac76e05a08288a4a32610071a4b98, clean at intake. Requested CC OpenAI Codex gpt-6-luna High. Backend identity was not independently reported. CDC owns planning and review, Sofie owns dispatch and arc gate. Source and index exclusively assigned to CC. No delegation, external action or later slice.

The current iteration, original assignment, slice plan and ledger, CDC verification and prior closing report were loaded in the preceding live pass. Project and arc plans and ledgers were loaded in the preceding pass. Original source local instructions and all deliverable Markdown and data were inspected. Collaboration-framework SKILL 1–587 and rust-guidelines SKILL 1–611 were loaded before context recovery. Project-management guides README 1–232 and closing-slices 1–122, work-verification row-closure 1–81, engineering-methodology required sections 26–157 and 330–554, prompt-authoring 305–406, canonical-worktree iteration section 302–end and top-down iteration section 202–256 were loaded. Required contracts are being reloaded in bounded ranges following context recovery. Rust work is outside scope.

Source readback. The book controls the rules, and cards override the book. Keep the seven topics and five versioned JSON contracts, all IDs, odds, limits and private material boundaries. Follow the action sequence and preserve card origin on exhaustion. Collective failure takes structural card 100 after the consequence when multiple characters participated, even without a black panel. A group-loss ending requires every character in the game to have participated, while a Curse from the empty-deck discard ends play separately. Final-use item effects survive the Item-step payment through Cost and Result, with discard at Discard. Check actual locators, the red staircase and nested save groups against the pages. Treat unseen content as unknown. Only ten named source files may change. CDC independently accepts rows.

## Intake extent and source review

Planning assignment and all required contracts were loaded in bounded reads. The preceding live pass loaded the original assignment, slice plan and ledger, review and original report, project and arc plans and ledgers, source instructions and deliverables. Following context recovery, the current iteration, original schema and oracle sections, source prose and data, and selected planning evidence were reloaded. The collaboration-framework and Rust entrypoints were reloaded across their 1–587 and 1–611 line ranges. A combined output truncated, so overlapping ranges were read again. The required project-management README 1–232, closing-slices 1–122, row-closure 1–81, methodology 26–157 and 330–554, prompt-authoring 305–406, canonical-worktree iteration section 302–334, and top-down iteration section 202–256 were retained from the preceding live intake. No Rust code or reusable validator is in scope. The previous report records the full original PDF text intake in ranges 1–350, 351–700, 701–1050 and 1051–1268. Its visual assurances are historical evidence.

Fresh PDF identity check matched the pinned SHA-256 and 24 pages. Re-rendered all pages privately with PyMuPDF 1.26.7. Visually revisited rule pages and examples, including pp. 3–8, 10–19, 20–24. Used additional high-resolution private crops for p. 4 terrain, permanent and temporary actions, p. 5 item/Quest/State symbols, p. 10 hand and shared examples, and p. 24 legend. The cover, contents and credits have no additional playable rule. Extraction misses symbol meaning and table ordering. Read every record and field in five JSON files and audited the full source-reference population against the cited sections or examples. Original 130 references, final 143. The appendix records final witnesses and all removed or replaced witnesses per record. No extracted book text, artwork or personal state is included here.

## Finding dispositions

All findings are proposed corrected for independent review.

| Finding | Candidate evidence | Source comparison and discriminating result |
|---|---|---|
| F01 | quick-reference.md:64, topics/saving-and-endings.md:15 | p. 22 distinguishes an action involving all characters from an ending applicable to one participant. With two characters and only one involved, eliminate that character. With both involved, the collective ending loses the game. Empty-deck discard Curse remains a separate immediate loss. |
| F02 | quick-reference.md:24, topics/action-resolution.md:14, icons.md:116, data/icons.json failure-panel | pp. 12, 16, 22. After a failed action with multiple participants, active player must take 100 even when no black panel exists. A solo failure has no general 100 penalty. Normal State acquisition applies. No unseen card effect is asserted. |
| F03 | data/icons.json all-character, icons.md:75, topics/action-resolution.md:5, quick-reference.md:15, data/actions.json, icons.md action pictures | pp. 10, 11, 24 show the red staircase and its all-character meaning. Board reset is a possible consequence. p. 10 hand-Skill shows a black head profile. p. 5 Quest and p. 10 shared card show an open hand. p. 4 permanent event shows a climbing figure. p. 4 terrain shows walking legs and a distinct folded sheet with arrow. p. 5 item shows brown letter-like marks, magnifier and fire. p. 5 and p. 10 State show a hammock, matching the p. 24 rest restriction. p. 4 and p. 10 Temporary event use the fight picture. pp. 14 and 19 distinguish anchor swim/sail, walking and snowshoes. p. 10 also shows crossed utensils. Added descriptive IDs only for witnessed omissions, with no invented official names or card effects. Rest routes to items-and-crafting, which explains the restriction. |
| F04 | README.md coverage, data/topics.json, data/icons.json, data/actions.json, appendix | p. 4 Temporary event, p. 6 Exploration cards, p. 15 Permanent event placement note, p. 17 life force and banish, p. 21 item use and save/resume, p. 24 specific legend entries. Removed unsupported p. 20 make-fire and terrain-restriction witnesses. Every final locator names a section or example on its page. |
| F05 | topics/items-and-crafting.md:13, topics/action-resolution.md:9, quick-reference.md:19, data/icons.json durability-loss | pp. 11–12 and 17. A one-pip item pays at Item, loses its die and can supply selected matching effects at Cost/Result before its cards go to their proper destinations at Discard. Direct loss to zero destroys the item immediately and cannot lower it further. |
| F06 | quick-reference.md:43, topics/exploration-and-movement.md retained | p. 18 and pp. 14–15. After resolving fog, take the arrow's Adventure card. Fit and add fog only if it is terrain. A hypothetical other type resolves by its own rules. No unseen card is identified. |
| F07 | topics/consequences.md:17 | p. 17. A numbered banish takes from the Adventure Deck, green if possible without looking. A specified card and green-to-gold replacement remain distinct. No inventory search is implied. |
| F08 | topics/saving-and-endings.md:7, quick-reference.md:62 | p. 21. Each Character owns its hand and item groups below it. Each item has its oriented Save card above the complete stack. Above character groups come Discard Pile, Action Deck, Satchel/Quest and occupied terrain. |

Manual nested-save oracle, reading each group from the Character downward

```
Character A
  A hand
  A item 1 Save (2 pips) / all A1 cards
  A item 2 Save (4 pips) / all A2 cards
Character B
  B hand
  B item 1 Save (1 pip) / all B1 cards
  B item 2 Save (3 pips) / all B2 cards
```

Each slash separates a Save card from its underlying cards. Reading bottom up reverses the displayed character groups and their contents, then adds the Discard Pile, Action Deck, Satchel/Quest and occupied terrain. The illustrative values identify distinct stacks only. The saved orientation records each value.

## Walkthrough

Every route begins AGENTS → quick reference. The deeper route and result below were checked against the book. Unseen cards remain unknown.

| Question | Deeper route and observed result |
|---|---|
| Curse in discard | States/life force, pp. 6, 12, 16–18. An ordinary deck-origin Curse gives zero and goes to discard. A Curse drawn or revealed from the empty-deck discard loses immediately, including State reveals. Track origin across a mixed draw. |
| Seven steps, Skill and full hand | Action resolution, pp. 11–13, 22. Item, Cost, Result, Skill, Discard, Consequence, Hand limit. At most one eligible Skill across the action. Hand excess is temporary until cleanup. A final-use item can still provide selected effects before Discard. |
| Locked, mandatory and all-character | Action resolution and icon key, pp. 10–11, 15, 24. Lock prevents the group trade and extra draws, while eligible hand/item reductions remain. Mandatory follow-up waits, then retains the required group. Red staircase requires everyone. Two participants failing without a black panel still require active player to take 100. Solo failure does not. |
| Half-stars and lucky 7 | Action resolution and icon key, pp. 12–13, 24. Complementary halves require matching card orientation. A 7 needs a matching effect. Left-strip symbols count only when revealed in Result. |
| Character plus two States | States/life force, p. 16. A loss-marked State costs three before acquisition. A duplicate still pays using the old hand before replacement. Prevention avoids payment. |
| Move, obstacle, explore and numbox | Exploration/movement and consequences, pp. 14–15, 18–19. One action pays its own cost and moves the involved group to one connected reachable terrain. An event can interrupt. Explore first resolves fog, then takes the indicated Adventure card. A terrain fits neighbors and adds arrows · another type resolves by type. A numbox takes from the deck. |
| Unseen 007 | Consequences, pp. 14, 16, 19. Preserve leading zeros and distinguish a terrain identifier from a summon. Without the role and card text, contents and variant remain unknown. |
| Two players and joining | Setup/limits and endings, pp. 7, 15, 22. Two-player limits are 3 Skills/Bonuses, 3 items and 3 cards per item. For 1–4 players, hands are 5/3/3/2, items 4/3/2/2 and cards per item 4/3/3/2. Enforce new limits immediately on joining. |
| Craft, combine and transfer | Items/crafting, pp. 20–21. Missing resources do not prohibit crafting. Compare new keyword to top card, cap durability at six and respect stack limit. Transfer whole items on the same terrain for two Action cards per gift/swap. Received items cannot be recombined. |
| Photograph or save | Saving/endings, pp. 21–22. Photo records observations. Formal save requires everyone together, no action or mandatory action pending, nested ownership and durability. Resume restores decks, terrain, figures, shared cards and items. With only one participant in a losing action, eliminate that participant. An all-character losing action ends the game. |
| Discard, return, banish, green/gold | Consequences, pp. 14–17, 23. Action discard goes to Discard Pile, Adventure/Exploration discard to Past, return to original deck, banish to separate storage. Numbox takes green first · check Past/banished before gold and restore Past if no match. Numbered banish uses Adventure Deck without looking. |

## Visual inventory

The 36 icon records cover 34 p. 24 entries plus the half-star and hidden-link examples. The complete mapping appears in icons.md and data/icons.json. The per-record page and locator appendix below covers each semantic entry and the related half-star/back-link examples. The action picture inventory has 16 entries. Existing IDs for fight, dig, pathfind, move, swim/sail, snowshoes, craft, make-fire, rest and crossed utensils remain. New descriptive entries cover head profile, climbing figure, folded map, open hand, and the two brown-only pictures for magnifier and letter-like marks. Brown-only examples describe matching effects and require the actual card for action context. No unseen action catalogue was built. The p. 24 all-character staircase was traced through JSON, icon key, action topic and quick reference. The red mandatory frame and padlock retain separate meanings.

## Checks and self-review

The original checker at /private/tmp/seventh-slice01-cc-FslNtv/check.py was inspected and rerun against the committed source. SHA-256 842fd9e0698cc3afeda8657667cb901bc25cce070f391dc40a944f3593566dee. It rejects duplicate JSON keys, checks exact shapes, versions, types, ID and reference resolution, paths, page bounds, local links, UTF-8 and all printed odds cells. The 5 JSON files contain 1 source, 7 topics, 36 icons, 16 actions and 1 odds object. All 42 odds positions match p. 13, including 34 integers and 8 nulls. Three cards/two successes gives 75%, one card/four successes is null, and seven cards are outside the table. All 15 Markdown files and 150 local links passed, with no fragment links. Shared aliases are cost, explore and hidden number, disambiguated by record type and context. The quick reference is 1861 words.

The supplemental /private/tmp/seventh-slice01-cc-BycWsp/regression.py has SHA-256 af8227703f57d01a9d7e493720f7934677f88dba3350f677347ef46312186d23. Comparing a read-only archive of the baseline against the candidate preserved all 7 topic, 36 icon and 10 original action IDs. Source and odds objects were identical. All eight limit rows across the two Markdown tables matched pp. 7/15. Cross-surface staircase, 100 and rest routing checks passed. Source and PDF SHA-256 agree. The script is temporary and has no product status.

Commands, with S the source worktree and D the fresh report directory

```bash
python3 /private/tmp/seventh-slice01-cc-FslNtv/check.py "$S"
python3 "$D/regression.py" "$D/baseline" "$S"
git -C "$S" diff --check 2d13ee4fdc9ac76e05a08288a4a32610071a4b98 HEAD
git -C "$S" diff --name-only 2d13ee4fdc9ac76e05a08288a4a32610071a4b98 HEAD
git -C "$S" status --porcelain=v1
git -C "$S" rev-parse HEAD
git -C "$S" check-ignore -v -- .local/example.md private/example.md expedition/example.md example.pdf rules/example.pdf
git -C "$S" ls-files
wc -w "$S/rules/quick-reference.md"
```

All exited zero. The diff check and clean porcelain produced no output. Five hypothetical privacy paths matched ignore rules. The tracked list remains the original 21 deliverable paths and license. Inspected the full prose delta and compared every source reference against its page, including visual examples. Initial temporary edit script failed on an unmatched replacement, before writing source. Reset the temporary candidate from the clean baseline and corrected the script. The first checker run rejected empty aliases on new action records. Added descriptive aliases and reran successfully. A combined output and one tool dispatch were interrupted or truncated. Bounded reads recovered the necessary content, and source writes were dispatched again after checking the clean baseline. Earlier failed attempt and independent findings remain preserved in planning.

Before commit, git diff --check and git diff --cached --check passed. Explicit git add and git commit --only used the ten paths listed below and the requested message. No identity changes or unrelated index entries. Source commit 81fefcd2aa86c9ed7041c425cb0ba34353787cef, parent 2d13ee4fdc9ac76e05a08288a4a32610071a4b98, branch project01/arc01-rules, clean. No planning edits, publishing, merge, network or later-slice work.

```
rules/README.md
rules/data/actions.json
rules/data/icons.json
rules/data/topics.json
rules/icons.md
rules/quick-reference.md
rules/topics/action-resolution.md
rules/topics/consequences.md
rules/topics/items-and-crafting.md
rules/topics/saving-and-endings.md
```

## Proposed row dispositions

All ten rows are proposed done with CC-attested evidence. CDC independently reproduces and accepts. Retained subchecks refer to attempt 1 and CDC's candidate-qualified verification.

| Row | Fresh evidence | Retained evidence |
|---|---|---|
| S01 | Quick reference, 1861 words, 150 local links, F01/F02/F06 and walkthrough | Index, glossary and original routing review |
| S02 | Full limits regression, action and setup route compared to pp. 7, 10–11, 15, 22–24 | Setup sequence and card types unchanged, prior independent review |
| S03 | F02/F05 action sequence, final-use and no-panel counterexamples, pp. 11–12, 22 | Cost, half-star, Skill and mixed-origin checks retained |
| S04 | F07 deck source, specified banish and replacement, pp. 14–17 | Number roles, State acquisition and destinations retained |
| S05 | F06 quick-to-topic conditional placement and nonterrain oracle, p. 18 | Reachability, hidden link, table-space recovery retained |
| S06 | F05 item payment versus direct loss, pp. 11–12, 17 | Craft, combine, transfer limits retained |
| S07 | F01/F08 group loss and nested save, pp. 21–22, two-character paper oracle | Resume and joining checks retained |
| S08 | F02/F03/F04 full legend, action pictures and per-record page audit below | Previously reproduced unaffected symbols retained |
| S09 | All five JSON shapes, 143 refs, 42 odds cells, unchanged source/odds, IDs and links | Earlier printed odds comparison retained and checker rerun |
| S10 | Exact ten-file diff, clean status, ignore checks and this report | Original 21-file delivery and prior report preserved |

## Bubble-up

The corrected plain offline reference remains the first usable increment. The review exposed how a plausible visual label or broad page locator can misdirect a player even when the data validates structurally. The correction preserves the seven topics, five JSON contracts, stable IDs and printed values, and adds six source-witnessed descriptive action IDs. No private edition, executable product, campaign state or later arc was delivered. The specified correction is accounted for, with no known silent drop. Independent slice acceptance and arc composition remain pending.

Temporary artifacts include the private PDF renders, crops, text, isolated candidate, baseline archive, edit helpers and one-off checks. They remain outside Git and are not deliverables. The report is the only evidence returned for planning preservation. No unresolved implementation finding is known. The visual labels for unnamed pictures remain descriptive and should be independently checked against the owner’s edition.

## Complete source-witness disposition

Each row gives the final page and locator population. Unchanged entries are retained from the baseline. Removed entries include old locators replaced on the same page. Added entries are the final new or replacement witnesses. All refer to the pinned English edition.

### topics

- `rule.setup-and-limits` — p. 9 Setup · p. 10 Turn sequence. Retained 2. 
- `rule.action-resolution` — p. 11 Action resolution · p. 12 Result. Retained 2. 
- `rule.consequences` — p. 14 Consequences of actions and events — terrain and numbox · p. 15 A Permanent event · p. 16 Discard a card · p. 17 Banish a card. Retained 3. Removed/replaced p. 14 Consequences of actions and events. Added/replaced p. 14 Consequences of actions and events — terrain and numbox. 
- `rule.states-and-life-force` — p. 16 A State · p. 17 Life force – Action Deck and Discard Pile · p. 18 Life force — deck exhaustion example. Retained 2. Removed/replaced p. 18 Life force – Action Deck and Discard Pile. Added/replaced p. 18 Life force — deck exhaustion example. 
- `rule.exploration-and-movement` — p. 18 Exploring the continent · p. 19 Moving to another Terrain card. Retained 2. 
- `rule.items-and-crafting` — p. 20 Combining an item · p. 21 Using an item. Retained 2. 
- `rule.saving-and-endings` — p. 21 Saving the game · p. 22 Win or die!. Retained 2. 

### icons

- `icon.action-deck` — p. 6 Action cards · p. 24 Decks — Action cards. Retained 1. Removed/replaced p. 24 Decks. Added/replaced p. 24 Decks — Action cards. 
- `icon.adventure-deck` — p. 4 Adventure cards · p. 14 Take a card summoned by a numbox · p. 24 Decks — Adventure cards. Retained 2. Removed/replaced p. 24 Decks. Added/replaced p. 24 Decks — Adventure cards. 
- `icon.exploration-deck` — p. 6 Exploration cards — card back and area · p. 18 Opening the space occupied by an Exploration card · p. 24 Decks — Exploration cards. Retained 1. Removed/replaced p. 6 Action cards · p. 24 Decks. Added/replaced p. 6 Exploration cards — card back and area · p. 24 Decks — Exploration cards. 
- `icon.curse` — p. 6 Curse · p. 17 Life force – Action Deck and Discard Pile, empty-deck Curse · p. 24 Card types — Curse. Retained 1. Removed/replaced p. 17 Card types · p. 24 Card types. Added/replaced p. 17 Life force – Action Deck and Discard Pile, empty-deck Curse · p. 24 Card types — Curse. 
- `icon.skill` — p. 6 Skill · p. 12 Skill step · p. 24 Card types — Skill. Retained 1. Removed/replaced p. 12 Card types · p. 24 Card types. Added/replaced p. 12 Skill step · p. 24 Card types — Skill. 
- `icon.state` — p. 5 State · p. 7 Character cards · p. 16 A State · p. 24 Card types — State or Character. Retained 3. Removed/replaced p. 24 Card types. Added/replaced p. 24 Card types — State or Character. 
- `icon.bonus` — p. 5 Bonus · p. 15 Card types · p. 24 Card types — Bonus. Retained 2. Removed/replaced p. 24 Card types. Added/replaced p. 24 Card types — Bonus. 
- `icon.item` — p. 5 Item · p. 15 An Item · p. 20 Combining an item — die on item · p. 24 Card types — Item. Retained 2. Removed/replaced p. 20 Card types · p. 24 Card types. Added/replaced p. 20 Combining an item — die on item · p. 24 Card types — Item. 
- `icon.quest` — p. 5 Quest item · p. 7 Clue cards · p. 15 A Quest item · p. 24 Card types — Quest item. Retained 3. Removed/replaced p. 24 Card types. Added/replaced p. 24 Card types — Quest item. 
- `icon.temporary` — p. 4 Temporary event · p. 15 A Temporary event · p. 24 Card types — Temporary event. Retained 1. Removed/replaced p. 5 Temporary event · p. 24 Card types. Added/replaced p. 4 Temporary event · p. 24 Card types — Temporary event. 
- `icon.permanent` — p. 4 Permanent event · p. 15 A Permanent event · p. 24 Card types — Permanent event. Retained 1. Removed/replaced p. 15 Card types · p. 24 Card types. Added/replaced p. 15 A Permanent event · p. 24 Card types — Permanent event. 
- `icon.purchase` — p. 6 Purchasing cost · p. 23 Purchasing cost · p. 24 Card types — Purchasing cost of an Advanced Skill. Retained 2. Removed/replaced p. 24 Purchasing cost. Added/replaced p. 24 Card types — Purchasing cost of an Advanced Skill. 
- `icon.available` — p. 10 Take an action · p. 11 Action resolution · p. 24 Actions — white square. Retained 2. Removed/replaced p. 24 Actions. Added/replaced p. 24 Actions — white square. 
- `icon.performed` — p. 10 Take an action — placement-arrow restriction · p. 15 A Permanent event, placement-arrow note · p. 24 Actions — white square in placement arrow. Retained 0. Removed/replaced p. 10 Take an action · p. 15 A Temporary event · p. 24 Actions. Added/replaced p. 10 Take an action — placement-arrow restriction · p. 15 A Permanent event, placement-arrow note · p. 24 Actions — white square in placement arrow. 
- `icon.mandatory` — p. 10 Take an action — mandatory follow-up · p. 15 A Temporary event, mandatory follow-up · p. 19 Moving to another Terrain card, arrival · p. 24 Actions — red-framed white square. Retained 0. Removed/replaced p. 10 Take an action · p. 15 A Temporary event · p. 19 Moving to another Terrain card · p. 24 Actions. Added/replaced p. 10 Take an action — mandatory follow-up · p. 15 A Temporary event, mandatory follow-up · p. 19 Moving to another Terrain card, arrival · p. 24 Actions — red-framed white square. 
- `icon.matching-effect` — p. 11 Item step — matching brown-square effects · p. 12 Result — applying effects · p. 21 Using an item · p. 24 Actions — brown square. Retained 1. Removed/replaced p. 11 Action resolution · p. 12 Result · p. 24 Actions. Added/replaced p. 11 Item step — matching brown-square effects · p. 12 Result — applying effects · p. 24 Actions — brown square. 
- `icon.lock` — p. 11 Action resolution · p. 24 Actions — locked default cost. Retained 1. Removed/replaced p. 24 Actions. Added/replaced p. 24 Actions — locked default cost. 
- `icon.all-character` — p. 10 Take an action — all-character restriction · p. 11 Action resolution — all-character warning · p. 24 Actions — all-character red staircase. Retained 0. Removed/replaced p. 10 Take an action · p. 11 Action resolution · p. 24 Actions. Added/replaced p. 10 Take an action — all-character restriction · p. 11 Action resolution — all-character warning · p. 24 Actions — all-character red staircase. 
- `icon.terrain-prohibition` — p. 24 Actions — terrain restriction. Retained 0. Removed/replaced p. 20 Crafting an item · p. 24 Actions. Added/replaced p. 24 Actions — terrain restriction. 
- `icon.cost` — p. 11 Action resolution · p. 24 Actions — default cost. Retained 1. Removed/replaced p. 24 Actions. Added/replaced p. 24 Actions — default cost. 
- `icon.cost-reduction` — p. 11 Action resolution · p. 24 Actions — cost reduction. Retained 1. Removed/replaced p. 24 Actions. Added/replaced p. 24 Actions — cost reduction. 
- `icon.difficulty` — p. 11 Action resolution · p. 24 Actions — difficulty. Retained 1. Removed/replaced p. 24 Actions. Added/replaced p. 24 Actions — difficulty. 
- `icon.success` — p. 12 Result · p. 24 Actions — full gold star. Retained 1. Removed/replaced p. 24 Actions. Added/replaced p. 24 Actions — full gold star. 
- `icon.half-star` — p. 12 Result · p. 13 Result. Retained 2. 
- `icon.lucky-seven` — p. 12 Result · p. 13 Step 3 · p. 24 Actions — lucky 7. Retained 2. Removed/replaced p. 24 Actions. Added/replaced p. 24 Actions — lucky 7. 
- `icon.success-per-seven` — p. 12 Result · p. 24 Actions — success per lucky 7. Retained 1. Removed/replaced p. 24 Actions. Added/replaced p. 24 Actions — success per lucky 7. 
- `icon.success-panel` — p. 11 Action resolution · p. 12 Result · p. 24 Actions — success consequence. Retained 2. Removed/replaced p. 24 Actions. Added/replaced p. 24 Actions — success consequence. 
- `icon.failure-panel` — p. 11 Action resolution · p. 12 Result · p. 24 Actions — failure consequence. Retained 2. Removed/replaced p. 24 Actions. Added/replaced p. 24 Actions — failure consequence. 
- `icon.numbox` — p. 14 Take a card summoned by a numbox · p. 24 Action consequences and card effects — numbox. Retained 0. Removed/replaced p. 14 Action consequences and card effects · p. 24 Action consequences and card effects. Added/replaced p. 14 Take a card summoned by a numbox · p. 24 Action consequences and card effects — numbox. 
- `icon.explore-replace` — p. 18 Opening the space occupied by an Exploration card · p. 24 Action consequences and card effects — Exploration replacement. Retained 0. Removed/replaced p. 18 Action consequences and card effects · p. 24 Action consequences and card effects. Added/replaced p. 18 Opening the space occupied by an Exploration card · p. 24 Action consequences and card effects — Exploration replacement. 
- `icon.banish-replace` — p. 17 Banish and replace — green to gold · p. 24 Action consequences and card effects — green-to-gold replacement. Retained 0. Removed/replaced p. 17 Action consequences and card effects · p. 24 Action consequences and card effects. Added/replaced p. 17 Banish and replace — green to gold · p. 24 Action consequences and card effects — green-to-gold replacement. 
- `icon.move-consequence` — p. 19 Moving to another Terrain card · p. 24 Action consequences and card effects — move to reachable terrain. Retained 1. Removed/replaced p. 24 Moving to another Terrain card. Added/replaced p. 24 Action consequences and card effects — move to reachable terrain. 
- `icon.banner` — p. 14 If the numbox is associated with a banner · p. 24 Action consequences and card effects — number banner. Retained 0. Removed/replaced p. 14 Action consequences and card effects · p. 24 Action consequences and card effects. Added/replaced p. 14 If the numbox is associated with a banner · p. 24 Action consequences and card effects — number banner. 
- `icon.durability-loss` — p. 17 Lower item durability · p. 24 Action consequences and card effects — lower durability. Retained 1. Removed/replaced p. 24 Lower item durability. Added/replaced p. 24 Action consequences and card effects — lower durability. 
- `icon.state-loss` — p. 16 A State · p. 24 Action consequences and card effects — discard per Character or State. Retained 1. Removed/replaced p. 24 A State. Added/replaced p. 24 Action consequences and card effects — discard per Character or State. 
- `icon.hidden-link` — p. 16 Spotting a hidden number · p. 19 Spotting a hidden number. Retained 2. 

### actions

- `action.fight` — p. 3 Action overview — fight picture · p. 4 Temporary event — fight picture · p. 10 Take an action — Temporary event. Retained 0. Removed/replaced p. 3 Fight action. Added/replaced p. 3 Action overview — fight picture · p. 4 Temporary event — fight picture · p. 10 Take an action — Temporary event. 
- `action.dig` — p. 11 Action resolution — dig example · p. 13 Action example — dig · p. 21 Using an item — dig example. Retained 0. Removed/replaced p. 11 Dig action · p. 13 Dig action · p. 21 Dig action. Added/replaced p. 11 Action resolution — dig example · p. 13 Action example — dig · p. 21 Using an item — dig example. 
- `action.pathfind` — p. 18 Opening the space occupied by an Exploration card. Retained 1. 
- `action.move` — p. 19 Moving to another Terrain card — walking figure · p. 4 Terrain card example — walking action · p. 18 Opening the space occupied by an Exploration card — move example. Retained 0. Removed/replaced p. 19 Moving to another Terrain card. Added/replaced p. 19 Moving to another Terrain card — walking figure · p. 4 Terrain card example — walking action · p. 18 Opening the space occupied by an Exploration card — move example. 
- `action.swim-sail` — p. 14 If the numbox is associated with a banner — swim/sail anchor · p. 19 Moving to another Terrain card — anchor. Retained 0. Removed/replaced p. 14 If the numbox is associated with a banner · p. 19 Moving to another Terrain card. Added/replaced p. 14 If the numbox is associated with a banner — swim/sail anchor · p. 19 Moving to another Terrain card — anchor. 
- `action.snowshoes` — p. 19 Moving to another Terrain card. Retained 1. 
- `action.craft` — p. 20 Crafting an item · p. 21 Using an item — crafting tool example. Retained 1. Removed/replaced p. 21 Crafting an item. Added/replaced p. 21 Using an item — crafting tool example. 
- `action.make-fire` — p. 5 Item card example — fire matching-effect picture · p. 21 Using an item — make-fire example · p. 24 Actions — terrain restriction, make fire. Retained 0. Removed/replaced p. 20 Using an item · p. 21 Using an item · p. 24 Using an item. Added/replaced p. 5 Item card example — fire matching-effect picture · p. 21 Using an item — make-fire example · p. 24 Actions — terrain restriction, make fire. 
- `action.rest` — p. 5 State card example — hammock action · p. 10 Take an action — hand-State example · p. 24 Actions — terrain restriction, rest. Retained 0. Removed/replaced p. 24 Icons. Added/replaced p. 5 State card example — hammock action · p. 10 Take an action — hand-State example · p. 24 Actions — terrain restriction, rest. 
- `action.crossed-utensils` — p. 10 Take an action. Retained 1. 
- `action.head-profile` — p. 10 Take an action — hand-Skill example. Retained 0. Added/replaced p. 10 Take an action — hand-Skill example. 
- `action.magnifying-glass` — p. 5 Item card example — matching-effect pictures. Retained 0. Added/replaced p. 5 Item card example — matching-effect pictures. 
- `action.letter-marks` — p. 5 Item card example — matching-effect pictures. Retained 0. Added/replaced p. 5 Item card example — matching-effect pictures. 
- `action.open-hand` — p. 5 Quest item card example — open-hand action · p. 10 Take an action — shared Quest item example. Retained 0. Added/replaced p. 5 Quest item card example — open-hand action · p. 10 Take an action — shared Quest item example. 
- `action.climbing-figure` — p. 4 Permanent event card example — climbing action · p. 10 Take an action — attached Permanent event example. Retained 0. Added/replaced p. 4 Permanent event card example — climbing action · p. 10 Take an action — attached Permanent event example. 
- `action.folded-map` — p. 4 Terrain card example — upper-right action. Retained 0. Added/replaced p. 4 Terrain card example — upper-right action. 

### odds

- `odds.printed-initial-skills` — p. 13 Here are your chances of succeeding. Retained 1. 

Totals old 130, final 143, retained 62, removed 68, added 81.

## Visual inventory by record

### icons

- `icon.action-deck` · Blue diamond · pp. 6, 24
- `icon.adventure-deck` · Green or gold diamond · pp. 4, 14, 24
- `icon.exploration-deck` · Grey diamond · pp. 6, 18, 24
- `icon.curse` · Skull · pp. 6, 17, 24
- `icon.skill` · Blue hand · pp. 6, 12, 24
- `icon.state` · Orange hand · pp. 5, 7, 16, 24
- `icon.bonus` · Green hand · pp. 5, 15, 24
- `icon.item` · Black die · pp. 5, 15, 20, 24
- `icon.quest` · Brown book · pp. 5, 7, 15, 24
- `icon.temporary` · Hourglass · pp. 4, 15, 24
- `icon.permanent` · Curved placement arrow · pp. 4, 15, 24
- `icon.purchase` · Grey ornate X · pp. 6, 23, 24
- `icon.available` · White square · pp. 10, 11, 24
- `icon.performed` · White square in a placement arrow · pp. 10, 15, 24
- `icon.mandatory` · White square with red jagged frame · pp. 10, 15, 19, 24
- `icon.matching-effect` · Brown square · pp. 11, 12, 21, 24
- `icon.lock` · Red padlock · pp. 11, 24
- `icon.all-character` · Red staircase · pp. 10, 11, 24
- `icon.terrain-prohibition` · Red barred circle · pp. 24
- `icon.cost` · Blue diamond X+ · pp. 11, 24
- `icon.cost-reduction` · Blue diamond with minus X · pp. 11, 24
- `icon.difficulty` · Gold star with X · pp. 11, 24
- `icon.success` · Full gold star · pp. 12, 24
- `icon.half-star` · Left or right half of a gold star · pp. 12, 13
- `icon.lucky-seven` · Dark stylized 7 · pp. 12, 13, 24
- `icon.success-per-seven` · Gold star over stylized 7 · pp. 12, 24
- `icon.success-panel` · White panel · pp. 11, 12, 24
- `icon.failure-panel` · Dark panel · pp. 11, 12, 24
- `icon.numbox` · Dark-green numbered box · pp. 14, 24
- `icon.explore-replace` · Grey diamond arrow to green · pp. 18, 24
- `icon.banish-replace` · Green diamond arrow to gold · pp. 17, 24
- `icon.move-consequence` · Black four-way arrow · pp. 19, 24
- `icon.banner` · Blue or purple flag with pictograph and value · pp. 14, 24
- `icon.durability-loss` · Minus and black X die · pp. 17, 24
- `icon.state-loss` · Crossed cards beside orange hand · pp. 16, 24
- `icon.hidden-link` · Number with question marks or back-link marker · pp. 16, 19

### actions

- `action.fight` · Sword in white square · pp. 3, 4, 10
- `action.dig` · Shovel in white square · pp. 11, 13, 21
- `action.pathfind` · Pathfinding sign in white square · pp. 18
- `action.move` · Walking figure in white square · pp. 19, 4, 18
- `action.swim-sail` · Anchor in white square · pp. 14, 19
- `action.snowshoes` · Pair of snowshoes in white square · pp. 19
- `action.craft` · Crafting tool in white square · pp. 20, 21
- `action.make-fire` · Flame in white square · pp. 5, 21, 24
- `action.rest` · Hammock between tree and post in white square · pp. 5, 10, 24
- `action.crossed-utensils` · Crossed utensils in white square on the item example · pp. 10
- `action.head-profile` · Black head profile in white square · pp. 10
- `action.magnifying-glass` · Magnifying glass in brown matching-effect square · pp. 5
- `action.letter-marks` · Letter-like marks in brown matching-effect square · pp. 5
- `action.open-hand` · Black open hand in white square · pp. 5, 10
- `action.climbing-figure` · Black climbing figure in white square · pp. 4, 10
- `action.folded-map` · Folded sheet with arrow in white square · pp. 4



---

<!-- CC correction 02 report, preserved verbatim by CDC; source 4f32198 -->

# Slice 01 correction 02 · CC closing report

## Intake

Assignment cc-prompt-iteration02.md at planning 729236d1bc4a865b588a90ae5010646739bcdcd7. Planning and source were clean. Source project01/arc01-rules at 81fefcd2aa86c9ed7041c425cb0ba34353787cef. Requested CC OpenAI Codex gpt-6-luna High. Backend identity is not independently reported. CDC owns planning and independent review, Sofie owns dispatch and arc gate, CC owns source and index.

The current prompt, ledger, source AGENTS and data contract were freshly read. The preceding pass loaded the complete original assignment and correction, source and planning contracts, collaboration-framework and Rust entrypoints, project-management and verification guides and required engineering sections. The current assignment's required text and visual coverage are checked below. No Rust edits, new product, planning writes, network, publishing or later slices. Only actions.json and icons.md may change.

Readback. Preserve the accepted rules, IDs and page witnesses. Re-examine all actual action pictures independently of the existing list, distinguishing white available actions from brown matching effects and other symbols. Add only source-witnessed descriptive identities. Provide one tight normalized rectangle per final action picture, with one-based page, frame and a visual check. Preserve unknown card contents and private book material outside Git. Recheck all structural contracts and leave acceptance to CDC.
## Visual sweep and F03 disposition

The pinned PDF SHA-256 is 4f7f252f3b13e221c2172daef4f4c3228ec80a68dd751875b499852b86c3fd36. PyMuPDF 1.26.7 rendered all 24 displayed pages at 1.4× for context. The first pass surveyed the page population before comparing the delivered IDs. Embedded raster bounds matching the small glyph dimensions produced 87 candidate regions across 21 pages, rendered at 8× into page contact strips. All strips were inspected. These bounds alone miss pictures baked into card illustrations, so additional 8× card-region crops on pp. 4–10, 13–14 and 20–21 and the p. 24 legend were inspected. The 21 selected crops were each rendered at 8× and inspected again. Full-page context supplies the frame distinction. No source imagery is included here or tracked. The map lists readable representative action identities and repeated examples. Tiny illegible fragments and non-action symbols are excluded.

F03 proposes correction of the full visual population. Five distinct brown-only records were added. Music notes use p. 9, key p. 13, target rings p. 20, angled rod pp. 5 and 20, and plus cross p. 6. The last is a separate white plus in a brown square. Labels describe the pictures without assigning unseen card effects. The accepted 16 IDs, meanings and routes remain unchanged. The union of 21 visually distinguished identities matches the JSON and Markdown table.

### Page coverage

01 · Cover. Decorative illustration and title, no action square.
02 · Introduction and contents. No action square.
03 · Fight. Action example and its card framing. Other marks are cost/result symbols.
04 · Folded map, move, climbing figure, fight. Terrain and Permanent event examples. Card type and number marks excluded.
05 · Letter marks, magnifying glass, make fire, open hand, angled rod, swim or sail, pathfind. White action and brown matching-effect examples. The Bonus rod is a brown match.
06 · Craft, make fire, plus cross. Skill example has a white plus on brown, distinct from the wrench. Card-type hands and stars excluded.
07 · Card and journal examples. The tiny clue-card square is too soft to identify separately even enlarged. No new identity assigned. Card-type and resource marks excluded.
08 · Board and component overview. Small card faces repeat the terrain and event pictures from p. 4. Deck backs, hand/card types, resource and decorative art excluded.
09 · Music notes, fight, move, craft, make fire, swim or sail, angled rod. Setup illustrations repeat action squares. Notes are a brown match on the left item.
10 · Fight, pathfind, folded map, move, climbing figure, head profile, rest, crossed utensils, open hand. Turn sequence shows repeated card pictures. State hand and mandatory frames are separate symbols.
11 · Dig. White action example and brown matching effect. Stars and numbered panels excluded.
12 · Consequences. Skull and other consequence marks are outside the action-picture set.
13 · Dig, fight, key. The enlarged brown row has separate shovel, crossed swords and key boxes. The key differs from the magnifier on p. 5.
14 · Swim or sail, craft. White anchor in the example and white crafting tool on the raft card. Resource pictographs and the blank banner are excluded.
15 · Placement and consequence examples. No additional readable action picture. Arrows, card backs and consequence marks excluded.
16 · States and life force. No distinct readable action picture. State, deck and loss symbols excluded.
17 · Card handling and consequence diagrams. No distinct readable action picture. Dice, discard and replacement marks excluded.
18 · Pathfind, move. White action squares in exploration and movement examples. Placement arrows are separate.
19 · Move, snowshoes, swim or sail. Three separate white movement pictures. No new action identity.
20 · Craft, move, fight, target rings, angled rod. White crafting action and brown item matches. The lower row separates swords, target and rod. The upper item repeats existing pictures.
21 · Craft, make fire, dig. White action examples and brown item matches. Resource symbols and durability dice excluded.
22 · Save and end conditions. No distinct readable action picture. Card types and rule symbols excluded.
23 · Glossary and reference. No distinct readable action picture. Text, reference marks and ornament excluded.
24 · Make fire, craft, rest. Legend restrictions show the hammock. The remaining legend marks describe frames, resources, consequences or other rules.

### Reusable visual witnesses

Each printed page equals the one-based PDF page. All displayed pages have rotation 0 and dimensions 595.276 × 841.890 PDF points. Rectangles use displayed top-left origin, x divided by width and y divided by height. Bounds include the picture frame and a small margin where available. Adjacent callout overlays occasionally touch the frame. Values are rounded outward to six decimals. These are visual crop locations for Slice 02, not a tracked registry.

| ID | Printed/PDF page | Frame | Normalized rectangle |
|---|---:|---|---|
| action.fight | 3 | white | [0.203267, 0.735250, 0.251984, 0.770885] |
| action.dig | 11 | white | [0.411573, 0.133034, 0.461971, 0.168669] |
| action.pathfind | 18 | white | [0.335138, 0.643789, 0.366217, 0.666358] |
| action.move | 19 | white | [0.274662, 0.095618, 0.309101, 0.121156] |
| action.swim-sail | 19 | white | [0.358657, 0.095618, 0.393095, 0.121156] |
| action.snowshoes | 19 | white | [0.316659, 0.095618, 0.351098, 0.121156] |
| action.craft | 21 | white | [0.508167, 0.162729, 0.536726, 0.183516] |
| action.make-fire | 21 | white | [0.420813, 0.195987, 0.451892, 0.217962] |
| action.rest | 24 | white | [0.453571, 0.553516, 0.481290, 0.575491] |
| action.crossed-utensils | 10 | white | [0.622400, 0.549953, 0.637520, 0.561832] |
| action.head-profile | 10 | white | [0.771910, 0.410980, 0.787030, 0.422859] |
| action.magnifying-glass | 5 | brown | [0.171349, 0.252408, 0.194868, 0.269038] |
| action.letter-marks | 5 | brown | [0.146150, 0.252408, 0.168830, 0.269038] |
| action.open-hand | 5 | white | [0.119272, 0.444832, 0.136912, 0.457899] |
| action.climbing-figure | 4 | white | [0.113392, 0.609937, 0.131872, 0.624785] |
| action.folded-map | 4 | white | [0.219226, 0.397320, 0.235186, 0.409793] |
| action.music-notes | 9 | brown | [0.077275, 0.722184, 0.095754, 0.735845] |
| action.key | 13 | brown | [0.765191, 0.484029, 0.790390, 0.502441] |
| action.target-rings | 20 | brown | [0.864304, 0.789295, 0.883624, 0.802956] |
| action.angled-archery | 5 | brown | [0.147830, 0.769696, 0.171350, 0.788702] |
| action.plus-cross | 6 | brown | [0.549325, 0.654479, 0.566964, 0.667546] |

## Checks and self-review

Applied the candidate to the two authorized files after verifying source HEAD and a clean index/worktree. Ran the existing full-source check.py from the previous pass against the actual worktree, then again after commit. Both runs passed. Five JSON files parsed with duplicate-key rejection and exact schemas. Results were 7 topics, 36 icons, 21 actions, one source, 42 odds positions, 34 integer percentages and 8 nulls. All 155 local Markdown links resolved across 15 Markdown files. The shared aliases cost, explore and hidden number span distinct record kinds and retain their existing routes. The odds examples returned 75 for three cards and two successes, null for one card and four successes, and no column for seven cards.

Compared the first 16 action records to 81fefcd and found them identical. Compared sources, odds, topics and icons JSON bytes to 81fefcd and found them identical. Diff inspection showed only the five appended action records and five Markdown rows. The accepted prose, limits, and all other source files remain unchanged. Compared all 21 source identities and picture names with the visual witnesses and Markdown rows. In particular, the p. 13 key has a bow and teeth and remains separate from the p. 5 magnifier. The p. 20 target and angled rod occupy distinct boxes. The p. 6 plus is distinct from the crafting tool. These names describe appearances and do not establish the effects of unseen cards.

Commands and results included git diff --check, the full checker, a baseline comparison using git show, git diff --name-only, git diff --cached --name-only, git ls-files --others --exclude-standard, and git status --short. All passed. The only changed paths were the two authorized files. No untracked or staged unrelated files were present. The PDF hash matched the pinned value. No PDF, raster, database or extracted card material was added. An early tool display truncated a long diagnostic listing and the bounded views recovered the relevant content. No source check failed.

Committed with git add -- rules/data/actions.json rules/icons.md and git commit --only -m "fix(rules): complete readable action picture inventory" -- rules/data/actions.json rules/icons.md. Source commit 4f3219807e338ddee16dcd9fc2992cfa813fc378 has parent 81fefcd2aa86c9ed7041c425cb0ba34353787cef. Post-commit git diff --check HEAD^ HEAD passed. git diff-tree listed only the two authorized files and git status --porcelain was empty. Branch remains project01/arc01-rules.

## Ten row proposals

| Row | CC proposal | Evidence |
|---|---|---|
| S01 | Retain done | CDC independently reproduced plain-checkout routing and word count at 81fefcd. No route prose changed. |
| S02 | Retain done | CDC independently reproduced setup, limits and action availability at 81fefcd. No rule prose changed. |
| S03 | Retain done | CDC independently reproduced action order, costs and consequences at 81fefcd. No rule prose changed. |
| S04 | Retain done | CDC independently reproduced State, discard and numbered-card distinctions at 81fefcd. No rule prose changed. |
| S05 | Retain done | CDC independently reproduced exploration, movement and hidden-number procedures at 81fefcd. No rule prose changed. |
| S06 | Retain done | CDC independently reproduced item costs, limits and transfer cases at 81fefcd. No rule prose changed. |
| S07 | Retain done | CDC independently reproduced save, end and joining/leaving cases at 81fefcd. No rule prose changed. |
| S08 | Propose done | Fresh complete page sweep, selected crops, page map and source/Markdown comparison above. F03 is proposed repaired. The remaining accepted findings were preserved. |
| S09 | Propose done | Fresh schema, reference, link and 42-position oracle checks on committed source. Odds and source metadata are byte-identical to the accepted baseline. The original rendered-page comparison remains revision-qualified at 81fefcd. |
| S10 | Propose done | Fresh scope, privacy, diff, clean status, commit and report inspection. Prior semantic evidence is retained where the two-file metadata addition cannot affect it. |

## Self-review and bubble-up

Only picture metadata and its offline table changed. The visual method can distinguish displayed shapes within the pinned book, subject to the documented tiny unreadable fragment. The actual card remains authoritative for names and effects. No new prose rule or adventure content is inferred. The selected rectangles are intended for Slice 02 crop configuration and have no tracked generator or registry.

Return this third attempt to CDC through Sofie for independent review of F03, the new inventory and links, and applicability of retained evidence. S08–S10 are CC proposals only. CDC owns acceptance and planning updates. Sofie owns the arc gate. Slice 02 remains held.


<!-- CDC closing coordination: accepted at 4f3219807e338ddee16dcd9fc2992cfa813fc378; independent verdict in cdc-verification.md; retrospective in cdc-retrospective.md. Arc gate remains pending. -->
