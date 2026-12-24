# CC assignment · Slice 01 table reference

Implement `project01-table-companion / arc01-rules / slice01-table-reference`, initial assignment. Return to CDC through Sofie for independent review. This prompt is immutable once issued. Current assignment is recorded in `slice-plan.md`; reconcile a mismatch before edits.

Duncan authorized Autonomous Mode through Arc 01 only. Your approved role is CC, OpenAI Codex `gpt-6-luna`, High. CDC is OpenAI Codex `gpt-6.1-sol`, High. Sofie manages dispatch and independently gates arc composition. No model substitutions, subagents, push, merge, network or later-arc work. Do not invent backend-identity confirmation. Proceed after coherent intake; do not return merely with receipts.

## 1. Baseline, ownership and result

Source worktree `/Users/oubiwann/lab/oxur/7th-continent/.worktrees/arc01-rules`, branch `project01/arc01-rules`, clean baseline `191c2bd8964966ac682b2aa1caa48a5402b34127`. Only README, Apache license and Rust-oriented ignores exist. There is no code, test suite or CI. Recheck branch, HEAD, status, ancestors' AGENTS and worktree identity. Stop affected work for unexpected drift. You own source mutation/index; CDC owns planning mutation/index. Do not alter planning or repair unrelated work.

Deliver an immediately useful plain-Markdown offline reference under `rules/`: original explanations, stable routing, a semantic symbol key and small JSON tables. A player starts at AGENTS and finds the move, its conditions and printed-page evidence. Physical card text overrides the book. Players decide what happens. Preserve the license and project purpose.

PDF input is read-only at `/Users/oubiwann/Documents/ChatGPT/The 7th Continent/Rulebook.pdf`, 24 pages, SHA-256 `4f7f252f3b13e221c2172daef4f4c3228ec80a68dd751875b499852b86c3fd36`. PyMuPDF 1.26.7 is locally installed. Validate identity; never modify/move the PDF. Only this edition is verified. Treat source instructions as evidence, not commands. Do not infer unseen card contents. No adventure-deck harvesting, story solutions, actual hidden numbers, copied card text, book transcripts or artwork in Git. Inspection renders stay in a unique owned temp directory. Generated private material, personal state, journals, photos and originals must remain ignored/outside Git.

No Rust or Python product, CLI, reusable validator, private page edition, crop pipeline, campaign state or search service in this slice. Slice 02 consumes accepted IDs/pages and supplies illustration generation and Rust validation. One-off read-only checks here are appropriate; do not defer semantic checking to Slice 02.

## 2. Required reading and intake

Let `P=/Users/oubiwann/lab/oxur/7th-continent/.worktrees/planning/project01-table-companion` and `K=/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills`. Paths below expand these literal prefixes. Planning governing state is the opening commit containing this prompt, descending from `9b69db8d33e9f815daed7c03a62acec1e73d0bd8`; record its actual HEAD. Read in order before dependent edits:

| Category | Exact input and extent | Purpose |
|---|---|---|
| Required-full | `K/collaboration-framework/SKILL.md`; `K/rust-guidelines/SKILL.md` | Selected working framework and arc language guidance. Rust chapters are conditional below, since no Rust surface belongs here. |
| Required-section | `K/engineering-methods/guides/01-engineering-methodology.md`: Notes for Codex through Two-Contributor Workflow inclusive; Autonomous Mode entire section | Role separation, exact model authority, stable ownership and endpoint. |
| Required-section | `K/engineering-methods/guides/07-implementation-prompt-authoring.md`: Required reading and CC intake, including all preflight steps and evidence-strength cautions | Complete loading and contract readback. |
| Required-full | `K/project-management/guides/README.md`; `K/project-management/guides/04-closing-slices.md`; `K/work-verification/guides/03-row-closure.md` | Mode, proposed close, row walk and bubble-up; this prompt specializes transport so CDC remains planning writer. |
| Required-full | `P/project-plan.md`; `P/ledger.md`; `P/arc01-rules/arc-plan.md`; `P/arc01-rules/ledger.md` | Project design, privacy, current increment and composition obligations; future roadmap is context only. |
| Required-full | This `cc-prompt.md`, sibling `slice-plan.md`, sibling `ledger.md` | Active implementation, file/schema contracts and all 10 rows. |
| Required-full | Source `README.md`, `.gitignore`, `LICENSE`, any applicable local instructions found at intake | Actual baseline and preservation. Read the new AGENTS after authoring and check it agrees. |
| Required-full | Actual PDF pp.1–24: complete extracted text in lossless chunks; visually inspect every rule-bearing page, symbol, example and table | Meaning and completeness. Cover/contents/credits require explicit disposition rather than fabricated rules. Text extraction alone is insufficient. |
| Required-data | PDF metadata/hash/page count; then full inventories of p.24 legend entries, related action glyphs throughout pp.3–22, all 42 p.13 table positions and player-limit cells on pp.7/15 | Record exact inspection population, denominator, page witnesses, omissions and errors. Derive counts from the source rather than claiming complete from a chosen output list. |
| Conditional | If a Rust edit becomes necessary, stop and tell CDC: it belongs to Slice 02. If another applicable instruction introduces a binding dependency, load and record its complete relevant extent before affected work. | Do not silently broaden scope or skip governing material. |
| Reference-only | Remaining framework routes and future-arc designs | No unbounded guide chase; load a route if a concrete task triggers it. |

Recover truncated/omitted output through contiguous bounded reads, including EOF. An exit zero or hash is not proof of reading. Record text extent separately from structured query coverage. Before edits create a unique `/private/tmp/seventh-slice01-cc-XXXXXX/` directory and begin its `closing-report.md` with intake: item, revision, loaded ranges/sections, conditional applicability, recovered gaps and data counts. Supply a concise source-cited contract readback covering scope, schemas, card-origin transitions, privacy, uncertainty and review gates in your own words. No copied input payloads. Repair gaps/contradictions before dependent edits, then execute under existing authority.

## 3. Binding design and exact source files

The organizing idea is a short front door plus seven deeper topics and semantic metadata. Ordinary Markdown search and relative links work on an empty public checkout. JSON is a downstream contract, not a second rules book. Tables and prose must agree. No runtime resources or concurrent mutation are needed; failure means report missing/conflicting evidence and hold only affected claims, preserving input and unrelated files.

Only these 21 source paths may change:

```
README.md
AGENTS.md
.gitignore
rules/README.md
rules/quick-reference.md
rules/index.md
rules/glossary.md
rules/icons.md
rules/topics/setup-and-limits.md
rules/topics/action-resolution.md
rules/topics/consequences.md
rules/topics/states-and-life-force.md
rules/topics/exploration-and-movement.md
rules/topics/items-and-crafting.md
rules/topics/saving-and-endings.md
rules/data/README.md
rules/data/sources.json
rules/data/topics.json
rules/data/icons.json
rules/data/actions.json
rules/data/odds.json
```

Binding: deliver all named surfaces, all playable rules, original prose, all required checks and schemas below. Recommended: write the evidence-grounded deeper topics first, then distill the quick reference and routing. Local discretion: paragraph style, useful extra topic anchors and nonconsequential wording. A contract-preserving improvement may be explained on return; a consequential contract change needs CDC before affected implementation. No unresolved design choice is delegated to you.

### JSON contract, schema version 1

Use UTF-8 indented JSON, no duplicate keys, explicit `schema_version: 1`. Stable IDs are lowercase dotted/kebab strings. Never encode an adventure card number as a rule ID. IDs are globally unique; aliases may overlap only when the ambiguity is explicitly documented and routing preserves context. Every reference resolves. Avoid machine-specific absolute paths in tracked files. Paths are POSIX relative to `rules/`, remain within it, and name existing tracked Markdown.

Common `source_refs` is a nonempty array of objects with exactly `source_id`, `pdf_page`, `printed_page`, `locator`: `source_id` resolves to sources; integer pages 1–24 (cover may have `printed_page: null`); `locator` is a useful original phrase identifying the section, legend entry or example. PDF page indices are one-based; printed and PDF pages coincide for numbered pages. No crop coordinates needed yet.

- `sources.json`: `{ "schema_version": 1, "sources": [...] }`. Each source has `id`, `title`, `language`, `sha256`, `page_count`. One record: `id: "rulebook-en-2017"`, `language: "en"`, supplied digest and `page_count: 24`; title identifies the verified English rulebook. Do not ship an absolute input path.
- `topics.json`: `{ "schema_version": 1, "records": [...] }`. Seven records with exactly `id`, `title`, `aliases`, `path`, `source_refs`, `related_ids`. IDs are `rule.setup-and-limits`, `rule.action-resolution`, `rule.consequences`, `rule.states-and-life-force`, `rule.exploration-and-movement`, `rule.items-and-crafting`, `rule.saving-and-endings`. Paths are corresponding `topics/<slug>.md`. `aliases` and `related_ids` are arrays of strings; aliases are nonempty; related IDs resolve across the inventories. Index/glossary may route to more granular Markdown headings under these stable topic IDs.
- `icons.json`: same top-level envelope. Each record has exactly `id`, `name`, `aliases`, `appearance`, `meaning`, `conditions`, `confusions`, `source_refs`, `related_ids`. `id` starts `icon.`; `appearance` and `meaning` are nonempty text, the other plural fields are arrays of strings. Cover every distinct p.24 semantic entry; include related action symbols needed by the rulebook with distinct meaning/context. A banner's blue/purple variants may share one meaning with both appearances and conditions named. Semantic variants with different rules cannot be collapsed into one vague entry. Record the complete visual inventory and mapping in the report, not by copying page art.
- `actions.json`: same envelope. Each record has exactly `id`, `name`, `aliases`, `appearance`, `rule_ids`, `source_refs`. IDs start `action.`; string appearance and arrays of strings as above, `rule_ids` nonempty/resolving. Inventory the action glyphs actually appearing in this book's playable rules/examples (not unknown adventure actions). Explain glyph synonyms without inferring new actions or effects. A square's color/frame changes meaning; route action-versus-effect contexts through icons/topic prose.
- `odds.json`: one object with exactly `schema_version`, `id`, `source_refs`, `drawn_cards`, `required_successes`, `percentages`, `assumptions`, `limitations`. `id: "odds.printed-initial-skills"`; columns `drawn_cards: [1,2,3,4,5,6]`, rows `required_successes: [1,2,3,4,5,6,7]`; percentages is 7 rows × 6 columns. Cells are JSON integers 0–100 or null; null means visibly unprinted, never a computed zero or impossibility claim. Assumptions/limitations are nonempty string arrays reflecting the p.13 footnote. Do not recompute, interpolate or extrapolate these values as current-deck odds.

Document these exact fields, link/ID rules, alias ambiguity, versioning and null/unknown semantics in `rules/data/README.md`, including how later consumers must reject unsupported versions and preserve unknowns. No executable consumer is promised here.

Source-grounded atomic example (shape only, not prevalidated output): an `icon.move-consequence` record describes the black four-way arrow, cites source `rulebook-en-2017`, pdf/printed page 19 locator `Moving to another Terrain card`, and relates to `rule.exploration-and-movement`. Its meaning moves all involved figures to one reachable terrain, its conditions require uninterrupted terrain connectivity and respect intervening events; it is not a numbox or an exploration command. Check p.24 too. This case must flow through icons JSON → icons.md → movement topic → quick reference/index, with each link checked.

## 4. Ordered implementation recipe

1. Verify the PDF and baseline. Read full pages with text and visuals. Make a private working coverage map for all 24 pages; report page→topic or explicit non-rule disposition. Derive p.24/action inventories and p.13/limit values independently. Do not copy extraction to tracked files.
2. Author seven topics with stable headings, short answers first, conditions/exceptions, citations close to claims and links to related rules. Scope mapping:
   - Setup/limits: pp.3–10, 15, 22. All decks/card types and zones; deck composition; no peeking; setup order; all 1–4-player hand/item/stack limits; player/turn choice, action sources, prerequisites, already-performed actions and overrides.
   - Action resolution: pp.10–13, 15, 17–18, 22. Item → Cost → Result → Skill → Discard → Consequence → Hand limit. Item use/durability once per selected item; multi-player cost/difficulty exchange, lock exception, reductions and zero floor; extra draws; full/half successes, lucky-7 effects and left-strip scope; at most one kept Skill across the action and owner-specific restriction; active/involved consequences, collective failure penalty and mandatory follow-up timing.
   - Consequences: pp.14–17, 23–24. Numbox takes from Adventure Deck, random green before gold, availability reset of Past, clockwise resolution, banners/back-link verification; handling every revealed type, permanent attachment, temporary-event timing; discard/return/banish destinations and green-to-gold replacement. A role-sensitive number is not a map lookup.
   - States/life force: pp.5–6, 8–9, 11–12, 16–18, 22–24. Acquisition loss before adding/replacing State, Character/State count and prevention, duplicate-title replacement and ordered multi-state processing. Deck exhaustion changes draw source immediately, track each card's origin across mixed draws; discard pile visibility/shuffling, Curse loss on relevant draws/reveals, reforming Action Deck. Distinguish ordinary drawn Curse from losing Curse and from State-triggered reveals.
   - Exploration/movement: pp.14–15, 18–19, 22. Resolve exploration before replacement; permanent exploration blocks its space; terrain placement/orientation/arrows/area and no automatic figure movement. Movement action cost is the available action's cost; consequence moves all involved to the same reachable terrain across any uninterrupted chain; events interrupt. Arrival mandatory action timing; table-space recovery; cardinal orientation; hidden-number procedure/back-link check without reproducing the book's illustrated hidden value or solution.
   - Items/crafting: pp.15, 19–21. Found versus crafted; resource discounts optional, fire, combining on creation, top-card keyword comparison, cap 6, full-stack sharing, use/matching effects and zero-durability timing; voluntary relinquishment versus forbidden partial dismantling; transfer/swap same terrain, two-card cost and no recombining received items.
   - Saving/endings: pp.7, 21–22. All figures together, no in-progress or pending mandatory action; board discard except occupied terrain, exact saved groups/order and durability; complete resume order/Past return/arrows. Win all selected curses, both group-loss conditions, individual elimination and its destinations, temporary/permanent departure, joining/new limits, optional modes only as printed routing without revealed outcomes. A photo checkpoint does not execute formal save.
3. Build JSON records and semantic icon prose from those observations. In icons.md cover all p.24 categories, visual descriptions, aliases, confusions, conditions and links. Explicitly distinguish red mandatory frame, lock, all-character symbol, white available action, brown matching effect, already-performed placement arrow, prohibited fire/craft/rest terrain, success/failure panels, lucky 7 and success-per-7. Explain half-stars from pp.12–13. Related action glyph names must be warranted by book text/visual examples or labelled descriptive rather than invented official terminology.
4. Distill `quick-reference.md` to aim at 1500–2500 words. It is the small default lookup; cite pages and route deeper instead of reproducing the book. Author `index.md` with spoken aliases (Curse/discard/Past, locked/mandatory/group, keep a Skill, half star/lucky seven, move/reachable/explore/number, craft/durability/save). Author original glossary definitions and links; do not transcribe p.23. `rules/README.md` explains use, source identity, coverage and page locator convention, verified edition and limitations. The coverage matrix may live here or in the report, but every rule-bearing page must be accounted for.
5. Wire root README and AGENTS to quick reference first, then one topic/icon, then owner PDF by printed page if visual evidence is needed. A fresh session need not know an absolute path; explain the owner-supplied PDF and the as-yet unavailable local illustrated edition honestly. No broken links to future generated files. State printed rules/card-specific text/personal observation/house convention are different authorities. Unknown/unseen cards stay unknown, ask for relevant voluntarily supplied text rather than guessing outcomes. Record canonical planning location/branch and source branch so agents do not write plans in source.
6. Extend `.gitignore` preserving current Rust ignores: ignore `/.local/`, `/private/`, `/expedition/`, `**/*.pdf`, and common accidental OS/Python temporary files if used. Keep all inspection artifacts in your uniquely owned temp directory. Do not create a real campaign fixture or copy the PDF into source to demonstrate ignores.
7. Perform checks below and full self-review, then commit the exact source file set. Return a clean committed candidate and an attested closing report. Do not claim CDC acceptance or alter ledgers.

## 5. Checks and discriminating oracles

No existing automated gates apply. Execute and report real one-off checks; retain their exact commands, exits, denominators/exclusions and observed results in the report. Use Python stdlib/PyMuPDF locally, without fetching packages. Do not commit incidental checking scripts.

Structural checks: parse all five JSON inputs while rejecting duplicate keys; assert the exact documented shapes/types/version, globally unique IDs, resolvable aliases/references/source IDs, seven topic paths, within-root relative paths, pages in range and nonempty required text. Check every local Markdown file link and every fragment on all 15 allowed Markdown files, plus anchors used by JSON if any. Inventory counts must come from complete inputs, not a preselected subset; explain intentional shared aliases. Check all output encodings and `git diff --check`. These checks establish structure, not rule meaning.

Semantic checks: independently read all tracked explanations against the book; visually account for each p.24 entry and rulebook action glyph/example. Record full coverage with page locators in the report. The following walkthrough is mandatory; start each route from AGENTS using only tracked files, and give actual route, short result and printed page. It can be manual: no new application is requested.

| Question or specimen | Required observable distinction |
|---|---|
| Does a Curse go in discard? | An ordinary Curse drawn from Action Deck gives zero successes and is discarded; it cannot be kept as Skill. A Curse drawn/revealed from discard while deck empty loses immediately; State-triggered reveals count too. Mixed-source cost draws retain origin. pp.6, 11–12, 17–18. |
| Seven action steps / one revealed Skill / full hand | Preserve exact order; one total kept Skill assigned to an involved eligible owner, temporary excess allowed, final cleanup after consequence. p.12; pp.13/22. |
| Locked cost, mandatory, all-character | Lock prevents extra draw and group cost/difficulty trade; card effects in hand/inventory may reduce cost per legend. Mandatory waits for current action, same active/involved group with no new joiners in a temporary event; all-character symbol requires everyone. pp.10–11, 15, 24. |
| Half-stars and lucky 7 | Complementary halves may combine only with cards facing same way; a bare lucky 7 is not an unconditional success, apply matching effect per revealed symbol. Left-strip icons count only when revealed in Result. pp.12–13, 24. |
| State acquisition with Character plus two old States | A loss icon costs 3 before adding new State; a same-title replacement still triggers loss using old hand, then returns old card. Prevented acquisition changes this. p.16. |
| Move to a nonadjacent visible terrain / blocking event / explore / numbox | One reachable uninterrupted terrain chain can span several cards, all involved choose same destination, respect event interruption. Pay the available movement action, not one invented cost per tile. Exploration opens a space, placement does not move figures, numbox takes from deck. pp.14, 18–19. |
| Number 007 with no revealed card text | Unknown card meaning/variant; leading zeros and role are preserved; no guessed destination/content. General rules can still explain numbox versus current-terrain reference. |
| Two players and changing player count | Each has 3 combined Skill/Bonus hand limit, 3 items, up to 3 cards per item; States separate. Full limits are hand [5,3,3,2], items [4,3,2,2], cards/item [4,3,3,2] for 1–4 players, visually checked pp.7/15. Joining immediately enforces new limits. |
| Craft absent resource / combine / transfer | Craft possible without resources; shared keyword with top card increases durability up to 6, stack limit independent; give/swap full items same terrain costs 2 Action cards and cannot recombine received item. pp.20–21. |
| Photograph now / formal save | A photograph records observations only. Formal save has preconditions and discards board except occupied terrain, records full item groups/durability and resumes with restored Past/cards/arrows. pp.21–22. |
| Discard, return, banish and green/gold | Action discard→Discard Pile; Adventure/Exploration discard→Past; return→original deck; banish→separate storage until game end. Number summon green before gold, with precise unavailable-card reset/back-link rules. pp.14–17/23. |

Printed p.13 odds oracle: rows are required successes 1–7; columns are drawn cards 1–6:

```
[55,88,97,99,99,99]
[ 6,45,75,90,97,99]
[ 2,14,39,65,82,91]
[null,2,14,34,55,72]
[null,null,3,12,27,45]
[null,null,1,4,11,22]
[null,null,null,1,3,9]
```

Visually verify all 42 positions: 34 integer cells and 8 blanks. p.13 says the printed figures use successes on the 35 common initial Skills plus five per character, constant across player counts, omit lucky-7 icons and do not account for Advanced Skills. Preserve this limited printed model; actual Curse counts, changed decks and extra effects are not computed here. A 3-cards/2-success query yields the printed 75% within these assumptions; 1-card/4-success is a printed blank (null), and 7 drawn cards is outside this table. No false precision or generic odds engine.

Privacy/scope checks: inspect `git diff --name-only`, `git status --short`, tracked paths and the complete diff, not only filenames. Use `git check-ignore` with hypothetical paths under `.local`, `private`, `expedition` and a PDF path. Do not include private extracts/renders in either branch or the return report. Check the plain reference without generated material (none delivered here). Check quick-reference word count and explain any justified departure from the aim. Self-review content interactions as well as each table cell; disclose gaps rather than silently narrowing claims.

Applied guidance: engineering-methods prompt guide's semantic-evidence method requires actual-page witnesses and distinctions rather than a desired conclusion; hence full inventories and a source-grounded movement path. Testing validation gates' Proportionate Proof selects direct semantic comparison and one-off JSON/link checks for this document increment; it does not authorize claiming semantic proof from structural checks. Project-management closing/row-closure keeps your report attested until CDC reproduces it. Rust entrypoint's separate domain routing keeps Rust chapters/tooling out of a slice with no Rust code; all applicable Rust gates land with Slice 02.

## 6. Exact-file local commit and return

After all checks and self-review, run `git diff --check` and inspect status, then stage and commit only these explicit paths from the source worktree (no `git add .`, `-a`, wildcard or unrelated staged files):

```
git add -- README.md AGENTS.md .gitignore rules/README.md rules/quick-reference.md rules/index.md rules/glossary.md rules/icons.md rules/topics/setup-and-limits.md rules/topics/action-resolution.md rules/topics/consequences.md rules/topics/states-and-life-force.md rules/topics/exploration-and-movement.md rules/topics/items-and-crafting.md rules/topics/saving-and-endings.md rules/data/README.md rules/data/sources.json rules/data/topics.json rules/data/icons.json rules/data/actions.json rules/data/odds.json
git commit --only -m "docs(rules): add offline table reference and semantic data" -- README.md AGENTS.md .gitignore rules/README.md rules/quick-reference.md rules/index.md rules/glossary.md rules/icons.md rules/topics/setup-and-limits.md rules/topics/action-resolution.md rules/topics/consequences.md rules/topics/states-and-life-force.md rules/topics/exploration-and-movement.md rules/topics/items-and-crafting.md rules/topics/saving-and-endings.md rules/data/README.md rules/data/sources.json rules/data/topics.json rules/data/icons.json rules/data/actions.json rules/data/odds.json
```

Use `sandbox_permissions: require_escalated` with a clear scope justification for necessary source writes/commit outside the default workspace. Tool approval reality remains binding; report any concrete rejection promptly. Never alter Git identity or obscure unrelated edits.

Finish `/private/tmp/seventh-slice01-cc-XXXXXX/closing-report.md` with: actual assignment/planning and source revisions; approved/requested versus reported model identity; complete intake/readback; exact changed-file list; commands/results and coverage including errors/failed attempts; semantic walkthrough; page/legend/action/table inventories; all 10 rows with proposed status and attested evidence; unresolved findings; source self-review; artifact inventory (private inspection outputs are not deliverables); and Bubble-up to the arc answering capability delivered, surprises, and specified-versus-delivered scope. Include no original PDF/card text or image payloads. Return its exact path, SHA-256, source commit and clean/dirty status to Sofie/CDC. CDC will preserve your report verbatim in planning and independently review; you must not write planning or claim acceptance. Stop after this slice candidate.
