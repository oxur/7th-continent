# Slice01 · Count the pool

Accepted · v1.2 ·2026-12-25. [Arc](../arc-plan.md), [ledger](ledger.md), immutable [assignment](cc-prompt.md). Source project02/arc01-deck in .worktrees/p02-arc01-deck starts clean046fd987e8a1825aa7e32443837f1644d06ab84b. CDC Sol High owns planning/index and independent review; existing CC Luna High alone implements. Same approved Autonomous team, Arc01 only, no new agents/dependencies/Python, merge/push or later arcs. Sofie owns A08. Category inputs remain Slice02.

Deliver one-command standard recipe and live location comparison, independent of private files. Keep expected pool distinct from remaining draw pile and counts distinct from card identities. Pinned book p.9 visibly specifies35 common initial Skills,5 per participating portrait,4 general death Curses and one matching Action Curse per selected Clue; the Clue stays shared. Owned expansions do not select Clues. Standard requests require1–4 players and at least1 selected curse/Clue. No inventory-based upper Clue limit or optional recipe is asserted.

## API, flags and output

Add src/query/deck.rs, reexport public DTOs and RuleBook::deck(&DeckRequest)->Result<Reply,QueryError>. DeckRequest::standard(players:u32,curses:u32) returns an editable request with mode="standard" and all optional counts None. Public request fields: players,curses,mode:String,draw/discard/held/built/pending/added/removed:Option<u32>. Expose validate() for the same primitive/arithmetic validation used by the library and CLI before root loading. Use one pure calculation behind text and JSON; source references come from the checked setup topic, p.9 first.

CLI: seventh deck --players P --curses C [--mode MODE] [--draw N --discard N --held N --built N --pending N --added N --removed N]. players/curses required. Mode defaults standard; validation/comparison and the returned mode use trimmed ASCII lowercase. Empty mode is invalid. Other nonempty modes return normal unknown with a named unsupported-mode explanation, no standard expected total/inference/comparison. Still validate primitive ranges/count sums. Public deck rejects history/snapshot/checkpoint selectors2 before root/input loading. No private history, photo, catalogue or image-content read.

Extend Command/boxed Answer with Deck, leaving old schema1 six-field envelopes and kinds unchanged. DeckAnswer flattens AnswerDetails (id query.deck, tracked setup-topic route, checked p.9 citation), plus the fields below. Candidate list empty; uncertainties contain concise limits. Redact DeckAnswer Debug so Reply Debug does not dump supplied counts. Old public matches/JSON remain unchanged except the intended setup guidance.

| DTO | Fields |
|---|---|
| DeckRecipe | common_skills,skills_per_player,portrait_skills,general_curses,matching_curses,opening_total:u32 |
| DeckQuantity | value:Option<u32>,basis:DeckCountBasis(supplied/assumed_zero/inferred/unknown) |
| DeckLocations | draw,discard,held,built,pending:DeckQuantity |
| DeckAdjustments | added,removed:DeckQuantity |
| DeckAnswer | flattened details; players,selected_curses:u32; mode:String; recipe:Option<DeckRecipe>; locations; adjustments; expected_total:Option<u32>; known_total:u32; counted_total:Option<u32>; difference:Option<i64>; difference_is_lower_bound:bool; result:DeckResult; identities_checked:bool(always false); assumptions:[String] |

DeckResult snake_case: recipe_only,balanced,shortage,excess,incomplete,draw_inferred,unsupported_mode. All are status answered except incomplete/unsupported_mode, which are unknown. Valid findings and unknowns exit0. Invalid request/overflow2, inaccessible root/public data1, no answer stdout on failure. Preserve help/version/BrokenPipe and literalize supplied mode text through existing safe rendering.

## Calculation and meaning — binding

Opening total =35+5×players+4+curses. Expected pool =opening+added−removed. All quantities/totals are u32; use checked wide intermediates and reject totals outside u32 or negative expected pool, never wrap/panic. Sum known location inputs with the same bound. Do not reject a valid shortage/excess as an input error.

Omitted draw/discard/held/built remain unknown. Omitted pending defaults to0 only under an explicitly printed at-rest assumption. Omitted added/removed default to0 under an explicitly printed unchanged-pool assumption; supplied0 stays supplied. Pending means Action cards temporarily outside the other four locations, including a current reveal/set-aside; avoid double counting. Held includes all players' Action cards. Built counts individual Action cards in item stacks, excluding Adventure items and other non-Action cards.

known_total sums supplied locations and assumed pending0, never inferred draw. counted_total is Some only when all five locations are supplied/default-pending, with no inferred count. difference is counted−expected for complete observations; if locations are missing but known_total exceeds expected, emit excess with positive difference and difference_is_lower_bound=true. This lower-bound excess takes priority over incompleteness. Missing quantities stay unknown; never manufacture negative draw counts.

If no location flag is supplied, emit recipe_only (even if adjustments are supplied). Otherwise, when the only missing location is draw and known_total≤expected, infer expected−known_total into locations.draw with basis inferred. Emit draw_inferred, counted_total/difference None: it is not a successful independent check. Any other missing location yields incomplete unless known excess already proves a discrepancy. A known total equal to expected with another unknown location is still incomplete. For complete locations, balanced/shortage/excess follows signed difference. Unsupported modes have recipe/expected_total None, no inference or comparison; observed count totals may still be shown.

Human balanced answer: counts account for X of expected Y; identities remain unchecked. Show shortages/excesses and missing locations directly, expected draw only when labelled inferred, and actual/default adjustments/pending assumptions beside the result. Give the four recipe components and p.9. Keep physical sorting/identity certification out of this slice; a count cannot identify a particular wrong card, certify a formal save or imply a game-ending event.

## Source changes and verification

Exactly11 tracked paths: src/query/deck.rs, src/query.rs, src/bin/seventh.rs, tests/deck.rs, tests/queries.rs, rules/topics/setup-and-limits.md, rules/quick-reference.md, rules/data/query-answers.json, docs/seventh.md, README.md, AGENTS.md. Update branch/planning routing and deck usage. Setup brief must lead with the recipe/formula and selected-Clue distinction, retain hand/turn/prerequisite conditions, and prioritize p.9. Quick reference names35 common Skills and the deck check. Existing tests/queries.rs may change only setup-specific witnesses for this intentional content change; no weaker unrelated assertion. No topics/icons/actions/crops/odds/sources metadata changes, new catalogue/schema, Cargo/dependencies, history/model/maintenance or private writes. The existing rejecting id_set arm handles new Answer variants; other exhaustive dispatch is in allowed query/CLI files.

Discriminating tests via public API and real CLI: recipe table45/50/55/60 for1–4 players with1 Clue;51 for2/2 and62 for4/3; unchanged-mode assumptions;50 reported50 balanced, zero reported shortage, adjusted expected0/all locations0 balanced; additions/removals; pending revealed cards; omitted built versus explicit0; draw-only inference37 with discard10/held3/built0; inferred zero never balanced; unknown locations; partial known51 against50 excess(lower bound); negative/overflow/invalid players/curses/mode; valid optional modes unknown; selectors2 before missing root; literal mode output and no private reads/writes. Include API/CLI JSON equality and old public outputs other than setup.

Run locked offline fmt/check-all-targets/clippy(-D)/current+1.92 tests/rustdoc(-D), retain all65 baseline checks, validate reference links and build bins. At committed candidate export a fresh exact archive, unique Cargo target per checkout, repeat native gates and real text/JSON examples. Exercise clean roots plus disposable broken expedition/illustration files; deck/public queries still work and sentinels stay unchanged. No real history or PDF rebuild is needed. Return report from unique private scratch; CDC preserves it verbatim and independently reviews before opening Slice02.

## Author readiness and history

Inspected actual query/CLI factories, checked references, setup brief/topic/quick reference and existing enum consumers. Viewed the pinned main edition's complete p.9 image: counts, portraits, matching Clues and optional-mode distinction are clear;1–4 player scope comes from existing checked limits. Original six edition inputs remain unchanged. TD05/06 supports explicit count provenance/closed outcomes; EH04/22 and checked arithmetic preserve typed errors; CLI05/26/27/35/37/55/56 support parse precedence, one reply and production-process controls. Retain completed unchanged framework/Rust guidance, recover uncertain extents before dependent work. No unresolved design choice remains; CC may choose private helper layout/test grouping.

- v1.0 ·2026-12-25 · Opened the first useful pool-count result. Defaults are labelled assumptions; inference cannot certify itself. Composition remains the second increment.

- v1.1 ·2026-12-25 · Additive consumer emphasis from Sofie during active execution: inspect actual ordinary table-reply length; keep the result first, group assumptions once, and put long sorting/procedure detail in help/guide. D05/A06 retain precise status/provenance. Directly relayed to CC; no numerical length quota, new slice, API or allowlist change. Issued prompt remains immutable.

- v1.2 ·2026-12-25 · CDC accepted clean faa89d22a7704802996be6d5f69d252183fe29f2; six rows done with [independent evidence](cdc-verification.md) and [retrospective](cdc-retrospective.md). CC's two singular-wording follow-ons and intermediate evidence are retained. Composition opens as the planned Slice02; no structural arc change.
