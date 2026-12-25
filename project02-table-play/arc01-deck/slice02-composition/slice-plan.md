# Slice02 · Check composition

Accepted · v1.1 ·2026-12-25. [Arc](../arc-plan.md), [ledger](ledger.md), immutable [assignment](cc-prompt.md). Start clean faa89d22a7704802996be6d5f69d252183fe29f2 on project02/arc01-deck in .worktrees/p02-arc01-deck. Same existing CDC Sol High/CC Luna High, sole CDC planning/index and CC source ownership. Arc01 only; no new agents, Python, dependencies, private facts/writes, merge/push or later work. Sofie owns A08.

Add an optional whole-Action-pool category comparison. Preserve the accepted count query when no categories are supplied. Balanced totals cannot detect replacing a common Skill with an unused portrait, nor establish individual identities. Use only the pinned public book and fictional inputs.

## Contract

Extend DeckRequest with composition:Option<DeckCompositionRequest>, default None. DeckCompositionRequest::unknown(players:u32)->Result<Self,QueryError> rejects players outside1–4 before allocation and gives unknown counts for every category and a players-length Vec<Option<u32>> for participating portraits. Fields common,other_portraits,matching_curses,general_curses,exceptional:Option<u32>; portraits:Vec<Option<u32>>. Validate portrait-vector length against players; no index/name catalogue. Every omitted category remains unknown, including excluded portraits and exceptional cards. A supplied0 stays known. Category sums use checked wide intermediates with u32 final bound and shared API/CLI validation before root load.

CLI adds --common N, repeated --portrait SLOT=COUNT (slots1..players), --other-portraits N, --matching-curses N, --general-curses N and --exceptional N. Any category flag enables composition; unspecified slots/categories stay unknown. Reject malformed, duplicate or out-of-range slots2 before reading root/private files. No selector or mode behaviour changes.

DeckAnswer gains composition:Option<DeckCompositionAnswer>, omitted from serialized JSON when None. Keep all existing schema1 shapes/values and count-only text unchanged. The composition answer exposes each category's stable id/label, observed:Option<u32>, opening_expected:Option<u32>, difference:Option<i64>; known_total:u32, counted_total:Option<u32> only when all categories known, pool_changed:bool, locations_contradict:bool and result. Choose compact public DTO names around those fields. No duplicated identity certification: existing identities_checked alwaysfalse.

Standard opening expectations: common35, each participating portrait5, other portraits0, matching Curses=selected Clues, general death Curses4, exceptional0. Difference=observed−opening_expected, None for unknown observation or unsupported mode. Show every known mismatch together even if differences cancel. These are opening comparisons, never a claimed current composition after changes.

Composition result precedence: contradictory, unsupported_mode, changed_pool, incomplete, mismatch, matched. Contradictory means two independently observed accounts cannot agree: both totals complete and unequal; complete category total below known location lower bound; or complete location total below known category lower bound. Never compare against inferred draw as an independent count. Both partial accounts alone do not prove contradiction. Set locations_contradict independently even for unsupported modes.

pool_changed is true when either declared adjustment is nonzero, including net-zero additions/removals. With a changed pool, retain opening offsets but explain they may be legitimate and that aggregate adjustments do not identify affected categories. Unknown category observations remain unknown. For unsupported modes use no opening category expectations or membership judgment, though independent accounts can still contradict. Overall Reply status is unknown if the count result is already unknown or composition is unsupported_mode/changed_pool/incomplete; otherwise answered. Findings remain normal exit0, malformed/overflow2, data/root1.

## Human use and source boundary

Keep the count finding first, then a compact grouped composition result and mismatches/missing categories. Give contradictory totals explicitly. Counts and even matching categories never certify individual identities or duplicates. Do not repeat a long sorting procedure or assumptions in ordinary answers. Put a clear copyable balanced-total/wrong-composition example plus full sorting guidance in the CLI guide/help, and brief links in README/quick reference/setup topic.

Sorting counts are mutually exclusive across the entire Action pool, not just the draw pile. Skills with the printed experience purchasing cost are Advanced and go in exceptional, even if another cue looks familiar; then distinguish common initial Skills, each participating portrait and other initial portraits. Separate matching Clue Curses from the four general death Curses. Other/unclassified Action cards belong in exceptional. Exclude Adventure items, Clues and other non-Action cards. An earned Advanced Skill can legitimately change the pool; an unexpected cost-bearing Skill at unchanged setup prompts a check, not an automatic removal. Verify these cues visually against pp.6,9,23. No card-ID catalogue, new pictures, identity lookup, probabilities, saves or repairs.

Exactly7 editable source paths: src/query/deck.rs, src/bin/seventh.rs, tests/deck.rs, docs/seventh.md, rules/topics/setup-and-limits.md, rules/quick-reference.md, README.md. Existing wildcard reexport needs no query.rs change. No metadata/edition-input/Cargo/other tests edits.

## Discriminating verification

All71 accepted checks stay active (70 native plus1 doctest). API and actual text/JSON CLI must cover: complete standard2/1 categories35,5/5,0,1,4,0 =>50 matched; common34/other1 =>50 with both offsets; portraits4/6 and matching0/general5 expose simultaneous offsets; missing other/exceptional stays incomplete, explicit0 resolves it; unknown categories with a known mismatch still show that mismatch; added1 with exceptional1 is changed_pool, not certified wrong; nonzero added/removed cancelling still changed_pool; count-only inference is never independent corroboration; independent complete or one-sided-bound contradictions; both partial accounts remain inconclusive; unsupported mode has no opening expectations; category overflow/duplicate/bad slot fail2 before bad root. Retest no-category text/JSON equality, safe literal modes, bad selectors, help, broken-private sentinels and no writes.

At final committed clean revision run locked offline fmt/check-all-targets/clippy(-D), current+1.92 native tests and doctest, rustdoc(-D), bins/reference validation and an exact fresh archive with a distinct target. Read actual ordinary replies for clarity/length. Use unique temporary report/evidence paths, preserve failures, exact counts and self-review each C01–C06. CDC independently verifies, closes this slice and assembles arc A01–A07; A08 stays Sofie's.

## Author readiness and history

CDC inspected accepted deck calculation/DTOs, CLI parse order, existing tests, safe renderers and source boundaries; retained unchanged framework/Rust guidance and checked book pp.6/9/23. The optional composition field preserves count-only consumers; observed categories and opening comparisons stay distinct from identity proof. No unresolved architecture or new dependency. Public DTO helper layout is CC's choice.

- v1.0 ·2026-12-25 · Second and final useful increment. Separate participating slots catch cancelling portrait errors; explicit partial counts and changed-pool baselines avoid invented current membership. No new standalone slice.

Accepted predecessor: [Slice01 verification](../slice01-count-pool/cdc-verification.md). Its singular wording follow-through is already delivered; preserve it.

- v1.1 ·2026-12-25 · CDC accepted ae8736d7c1425355084e08ad3300c9c6586e5f80 after six/six rows and exact native/release consumer review. [Verification](cdc-verification.md), [CC report](closing-report.md), [retrospective](cdc-retrospective.md). Early citation follow-through resolved before commit; no correction prompt or scope change. Final approved slice; arc packet leaves only A08 pending.
