# CDC verification · Slice 01

## Current verdict

**Current: Slice 01 accepted, all 10 rows done at `4f3219807e338ddee16dcd9fc2992cfa813fc378`. See attempt 3 below.**

Historical attempt-1 verdict: changes required; Slice 01 remains open. CDC (assigned independent slice reviewer, OpenAI Codex gpt-6.1-sol High as requested) reviewed CC candidate `2d13ee4fdc9ac76e05a08288a4a32610071a4b98`, parent `191c2bd8964966ac682b2aa1caa48a5402b34127`, against planning `b2904818ee0adf3577ffc4c0e73b0edaee1ff084` and the immutable initial `cc-prompt.md`. This is review attempt 1, 2026-12-24. Source was clean before and after review; CDC made no source changes. Backend identity is not independently attested here.

CC's report was copied verbatim from `/private/tmp/seventh-slice01-cc-FslNtv/closing-report.md` to [closing-report.md](closing-report.md), SHA-256 `6dbe25447475653f9c9d1a941c477866df376877b1cb8365737ce9a0b1b87b45`. It remains CC-authored attestation, including its mistaken fist description. It is not edited to match this review. A later report will be preserved as a distinct attributed attempt.

## Scope and independently reproduced evidence

CDC read every changed Markdown file, `.gitignore`, all five JSON files in lossless record projections, the complete CC report and its actual one-off checking script. Compared the full 21-file baseline-to-candidate diff and tracked inventory. The Apache license is byte-identical. Revalidated the owner PDF SHA-256 `4f7f252f3b13e221c2172daef4f4c3228ec80a68dd751875b499852b86c3fd36`, 24 pages, using PyMuPDF 1.26.7. Read all 24 page renders independently in six ordered batches, with higher-resolution crops for small action pictures. Prior author intake included all extracted text; this review rechecked actual visual pages rather than trusting CC's inventory. Private renders remain solely in `/private/tmp/seventh-cdc-review01/` and are excluded from planning/source.

Reproduced at the exact candidate:

- `python3 /private/tmp/seventh-slice01-cc-FslNtv/check.py /Users/oubiwann/lab/oxur/7th-continent/.worktrees/arc01-rules` exited 0. Inspected the script first. It checks exact JSON shapes, duplicate keys, versions, IDs, references, types, paths and table values, and local Markdown links; it does not verify semantic correctness of locators, glyphs or prose.
- A separate CDC Python inspection over actual `git ls-files` and parsed JSON confirmed 22 tracked files, 21 changed, 15 Markdown, 143 local links, 130 source references with integer matching one-based pages, unchanged license, and no tracked PDF/media/private paths. Both checks found 7 topics, 36 icon records and 10 action records. Those counts describe delivery, not completeness: a missing p.10 action demonstrates the distinction.
- Compared the entire rendered p.13 matrix to the data: 42 positions, 34 integer values, 8 nulls, all exact. Three cards/two successes is printed 75%; one card/four successes is unprinted/null; seven cards is outside the table. Footnote limitations are preserved. Compared all player-limit cells visually against pp.7/15; all values match.
- `git diff --check 191c2bd8964966ac682b2aa1caa48a5402b34127 HEAD` exited 0. `git check-ignore -v -- .local/example.md private/example.md expedition/example.md example.pdf rules/example.pdf` matched all five hypothetical private paths. `wc -w rules/quick-reference.md` returned 1770. `git status --porcelain` remained empty.

Started from AGENTS and followed all eleven prescribed question routes. Routing, ordinary Curse/discard, mixed-origin draws, State acquisition count/replacement, seven action steps, half-stars, lock/mandatory distinctions, movement chain/obstacle, limits, crafting/transfer and unknown `007` have useful correct explanations. The full comparison also found the defects below. Printed-page and word-count checks do not discharge these semantic failures.

## Findings requiring correction

Each finding is within the original rule completeness/accuracy contract. No scope amendment or weakened check is proposed.

| ID | Severity / affected rows | Evidence, consequence and required correction |
|---|---|---|
| F01 | serious; S01, S07 | `rules/quick-reference.md:64` and `rules/topics/saving-and-endings.md:15` say a consequence ending the adventure for “all involved” loses the whole game. Printed p.22 requires an action in which **all characters** participate. One explorer ending their adventure in a two-explorer game is an individual elimination, not a collective loss. Restore the all-characters prerequisite in both routes, alongside the independent Curse loss condition. |
| F02 | serious; S01, S03, S08 | `rules/quick-reference.md:24` and `rules/topics/action-resolution.md:14` say “indicated paranoia State” without supplying the required number; no failure panel need indicate it. Printed pp.12/22 unconditionally require the active player to take card **100** after a multi-character failed action's consequence. Preserve this actionable printed structural number and explain that the rule also applies without a failure panel. Align failure-panel icon prose/data so “no failure effect” cannot erase the collective penalty. |
| F03 | serious; S08, S09 | `rules/icons.md:75` and `rules/data/icons.json:676` still call the p.24 all-character symbol a “Red stepped fist”; it is a red staircase/series of steps, with no fist. `rules/data/actions.json` and the action-picture table omit the black head/profile glyph visibly offered in the white square on p.10's hand-Skill example. Preserve existing IDs, correct the appearance, add a descriptive head/profile action entry and corresponding table route without assigning an unprinted official name or gameplay meaning. Re-enumerate the complete actual glyph population. `action.rest` currently routes only to `rule.states-and-life-force`, which says nothing about resting or its prohibition; route it to the relevant explanation. |
| F04 | correctness-grade; S08, S09 | Semantic locator verification fails despite structural validity. `icon.temporary` cites p.5 for Temporary event, but that section/glyph is on p.4; `icon.exploration-deck` points to p.6 Action cards rather than Exploration cards; `action.make-fire` cites p.20 “Using an item” even though that section is on p.21 and the p.20 fire resource is a different symbol; `icon.terrain-prohibition` cites p.20 where that restriction is not stated/shown. Many other refs carry generic sections from another page, e.g. p.17 Curse “Card types” and p.15 performed-action “A Temporary event.” Audit all 130 current source refs against actual pages, keep only real witnesses and supply meaningful section/entry/example locators; they need not be verbatim headings, but must identify the right content on that page. Correct reference-notes coverage saying resume is p.22; it is p.21. |
| F05 | serious; S03, S06 | `rules/topics/items-and-crafting.md:13` places “At zero, discard” directly after paying to use an item, suggesting immediate removal. Printed p.11 removes the die during Item but allows its selected effects during that action; p.12 discards the cards at Discard. The action topic already gets this right. Distinguish zero reached by Item-step use from a consequence's direct durability loss on p.17; a final-use item still provides its Cost/Result effects before discard. Align every affected explanation without weakening the direct-loss rule. |
| F06 | correctness-grade; S01, S05 | `rules/quick-reference.md:43` says to “take the terrain” after clearing Exploration. Printed p.18 says take the indicated Adventure card, generally a Terrain card, and only conditionally fit/add arrows if it is terrain. The deeper topic preserves this condition. Make the default quick answer equally accurate for a nonterrain Adventure result. |
| F07 | correctness-grade; S04 | `rules/topics/consequences.md:17` says “banish a numbered card, take green if possible without looking,” omitting that the numbered-card instruction banishes a green card **from the Adventure Deck** if possible (p.17 Important). Distinguish this from banishing an already identified in-play card or green-to-gold replacement; do not invite banishing a matching card in a player's possession. |
| F08 | correctness-grade; S07 | `rules/topics/saving-and-endings.md:7` describes bottom-to-top Character/hand followed by item Save cards, without saying that both hand cards and the item Save groups belong underneath that Character. Printed p.21 nests both under each Character; otherwise adjacent players' items can be misgrouped. Give an unambiguous grouping/order description, preserving each item under its oriented Save card and the subsequent Discard, Action Deck, Satchel and terrain groups. Align the quick save summary. |

Sofie independently flagged F01/F02 and the p.18 type condition during review; CDC reproduced them against the pages. F03's red steps was explicitly called out in the review handoff; CDC verified the candidate still contains the error. These are corroborated findings, not accepted merely on another context's report. The p.4/p.10 Temporary event depicts the already catalogued fight symbol; it is not a novel action.

## Row disposition after attempt 1

All ten rows remain open pending the coherent correction. Passing subchecks retain their original candidate/time identity; none are silently promoted to completed acceptance. Opening denominator 10 equals CC's proposed row denominator and this review's denominator.

| Row | Independent result |
|---|---|
| S01 | Plain routes and compactness pass; F01/F02/F06 invalidate accurate quick answers. |
| S02 | Setup, player limits, precedence and action availability compare correctly to the source; retained as reproduced evidence for this candidate, with final row closure pending. |
| S03 | Core sequence/origin checks pass; F02/F05 leave consequence and lifecycle ambiguity. |
| S04 | State and card-zone distinctions pass; F07 leaves numbered banish incomplete. |
| S05 | Deeper movement/reachability/exploration and table-space procedure pass; F06 contradicts that result at the default quick route. |
| S06 | Craft/keyword/cap/transfer checks pass; F05 needs final-use timing correction. |
| S07 | Preconditions, resume, join/leave and main destinations useful; F01/F08 block accurate endings/save grouping. |
| S08 | Most legend meanings correctly distinguished; F02/F03/F04 block completeness and symbol verification. |
| S09 | Structural/table matrix checks pass; F03/F04 block semantic record/link contract. |
| S10 | Private scope and commit boundary pass; CC's no-known-findings/complete-inventory assertions are not borne out. Preserve the report, correct through a new assignment and return attributable fresh evidence. |

## Bubble-up and next action

The first increment is promising and locally usable, but not accepted. No extra arc or source implementation change is required beyond the existing contract. Keep Slice 02 held. The issue is semantic correctness and faithful evidence, not a failure of the Markdown-plus-JSON design. CDC issues `cc-prompt-iteration01.md` for these exact repairs, with accepted values/schema/privacy retained. This is corrective pass 1 of a maximum five; the original prompt and report remain preserved. CDC will independently check the repair and affected cross-surfaces at its exact returned revision. A retrospective belongs at actual closure, not a prefilled success record now.

## Attempt 2 · correction 01 review · 2026-12-24

**Current verdict: changes required solely for remaining F03 action-picture coverage; other seven findings and the specified red-staircase/head repairs are accepted at this candidate.** CDC independently reviewed clean source `81fefcd2aa86c9ed7041c425cb0ba34353787cef`, parent `2d13ee4fdc9ac76e05a08288a4a32610071a4b98`, against planning `2a011bc95a86f588cd857e38750969267c3001f2` and `cc-prompt-iteration01.md`. Read the entire ten-file delta, complete updated prose/data, CC's new report and its temporary regression script. No source changes by CDC.

CC report `/private/tmp/seventh-slice01-cc-BycWsp/closing-report.md`, SHA-256 `683f5bea991b9404f583d5e732aae783e08078fdee49becd64bb055e1120c8b2`, is appended verbatim as a distinct attributed attempt in the canonical closing report. Original report bytes remain intact. Claims of complete coverage in either CC report remain attested and are contradicted by the evidence below.

### Reproduction and accepted corrections

Reran the inspected initial one-off checker against the actual current checkout: exit 0, 5 JSON, 7 topics, 36 icons, 16 actions, 15 Markdown, 150 local links and all 42 probability positions (34 integers/8 null). `git diff --check 2d13ee4 HEAD` passed; status remained clean. A separate CDC direct check confirmed original source/odds bytes unchanged, all previous topic/icon/action IDs preserved, all eight limit rows unchanged and 143 final source references. No product code, private material or unauthorized files were added.

Compared every changed rule against the original rendered pages and performed the contrasting paper cases: one participant's elimination versus an all-character loss (p.22); multi-character/no-panel failure still takes 100 while solo failure does not (pp.12/22); final-use item effects remain through Cost/Result and cards leave at Discard versus direct consequence loss (pp.11–12/17); nonterrain Adventure resolution (p.18); numbered banish from Adventure Deck (p.17); and full item/hand groups underneath each Character with the subsequent shared save groups (p.21). F01/F02/F05/F06/F07/F08 are corrected. The source identity, corrected reference-note page map and full page/locator population were checked against the relevant page context; F04 is corrected within the locator contract (locators may be original subject descriptions, not necessarily exact headings).

For F03, fresh high-resolution witnesses of pp.4/5/7/9/10/13/14/20 plus p.24 confirm the new descriptive head-profile, open-hand, climbing-figure, folded-map, magnifier, letter-mark and hammock labels. Existing IDs are preserved. The all-character symbol is now correctly red stairs, and rest routes to the explanation containing its prohibition. These parts of F03 pass. Readable brown matching-effect pictures remain incomplete, as shown below.

### Remaining F03 finding: actual input population still exceeds inventory

The delivered 16 action records and action-picture table omit four distinct visible matching-effect pictures:

- Two musical notes in the left item example on p.9.
- A key, separate from a magnifying glass, in the enlarged brown effect strip in the lower half of p.13.
- Concentric target rings in the combined item's lower effect row on p.20.
- An angled archery/rod picture, distinct from a shovel and walking legs, on the Bonus example p.5 and lower combined-item effect row p.20.

All are in the assigned book examples. The meaning of a brown frame is already explained; no official action name or unseen gameplay effect should be inferred. Their distinct visible shapes can be catalogued descriptively with genuine witnesses. A count copied from the output cannot establish the population's completeness. This is persistence of F03, not a new scope requirement or four separate workflow failures. CDC's first review identified the missing p.10 head but did not then consolidate these other omissions; that review coverage gap contributed to the extra round and belongs in the closing retrospective.

Sofie concurred that readable brown examples are in scope and directed one high-zoom, page-by-page glyph strip/contact-sheet sweep or equivalent, with explicit dispositions for unreadable/decorative fragments and reusable positions for Slice 02. This is a concrete verification method for the existing coverage requirement, not an adventure-deck investigation. The four figures above were observed directly in independent private crops; those crops remain under `/private/tmp/seventh-cdc-review02/`, excluded from both Git branches.

### Row walk and retained evidence

S01–S07 now meet their claims at `81fefcd`: fresh rule corrections and routes were reproduced; unchanged initial setup, State, movement, limits, odds and ordinary item/Curse behavior retain the attempt-1 independent evidence because source/input/contracts affecting those claims are unchanged. S08 remains open for F03; S09's schemas/IDs/probabilities/references pass but its semantic inventory contract remains open; S10's privacy/self-review/commit checks pass but its complete-evidence claim remains open. The denominator remains 10.

Issue correction 02, touching only `rules/icons.md` and `rules/data/actions.json`, plus private inspection/report evidence. Preserve all accepted repairs. A single complete visual sweep of the pinned book, with readable white/brown glyph identities, one reusable page/normalized rectangle per distinct glyph and explicit exclusion reasons, supplies a falsifiable coverage check and useful Slice 02 crop inputs. No new source evidence registry or checker product. All unmodified accepted row evidence can be retained only after CDC checks the returned delta does not affect it; all schema/link and affected inventory checks rerun. Slice 02 stays held pending acceptance; corrective pass 2 of maximum 5. No architecture/roadmap change.

Planning-record check note: the raw second CC report contains trailing spaces and an extra EOF blank line. Full `git diff --check` therefore flags 61 preserved-report whitespace warnings; all owning CDC documents pass when that exact report path is excluded. The report is kept verbatim under its recorded SHA; no implementation failure or hidden edit is inferred.

## Attempt 3 · correction 02 acceptance · 2026-12-24

**Current verdict: Slice 01 accepted at clean source `4f3219807e338ddee16dcd9fc2992cfa813fc378`; all 10 rows done.** CDC independently reviewed the exact two-file delta from `81fefcd2aa86c9ed7041c425cb0ba34353787cef`, active `cc-prompt-iteration02.md` under planning `729236d1bc4a865b588a90ae5010646739bcdcd7`. No source edits by CDC. Source branch remains `project01/arc01-rules`, local and unmerged. Arc composition and project acceptance are separate pending gates.

CC report `/private/tmp/seventh-slice01-cc-EdMdwJ/closing-report.md`, SHA-256 `cccf5b14b9c23e6ef857fe0d04f60776e9f5183792d0320fa11466af658f65a9`, is preserved verbatim as the third attributed attempt in closing-report.md. Earlier reports, findings, issued prompts and failed-review evidence remain preserved.

Read the entire delta and report. The five appended descriptive action entries and their Markdown rows add music notes, key, target rings, angled rod and the p.6 white plus on brown. Parsed all 21 reported normalized rectangles, checked positive unit-square bounds, matched every ID to actions.json, rendered each crop directly from the pinned PDF at 10× and inspected all 21. Distinct frames and shapes match their descriptions; small callout overlays near several tiny figures are disclosed and do not obscure their core shapes. Independently re-rendered the p.6 plus in its full Skill-example context. The key differs from the magnifier; the target and angled rod occupy separate matching-effect boxes. The accepted white/brown distinction and descriptive-name limits remain intact. Tiny unreadable clue-card fragments on p.7 and non-action/decorative symbols have explicit exclusions rather than fabricated names. This bounds the inventory to visually distinguishable pictures in the supplied book, as Sofie directed.

Independently reran the selector over actual `get_image_info` results: 87 candidate regions across 21 pages, matching CC. This is a candidate-region count, not semantic proof. Full source-page inspection from attempts 1–2, fresh high-zoom examples and the 21 individually inspected crops establish the accepted visual scope together. Crops remain private under `/private/tmp/seventh-cdc-review03/`. The report's location table is accepted metadata for Slice 02 reuse, subject to its real build/crop QA.

Reran the inspected real checker: exit 0, five JSON files, seven topics, 36 semantic icons, 21 action pictures, 15 Markdown files, 155 local links, all 42 odds positions (34 integers, eight nulls). The three-card/two-success value remains 75; one-card/four-success is null; seven drawn is outside bounds. `git diff --check 81fefcd HEAD` passed. `git check-ignore` matched the four tested private destinations; the previous nested-PDF case remains applicable because .gitignore is unchanged. Quick reference remains 1861 words. Post-review status stayed clean.

Verified the first 16 action records byte-for-value unchanged; source/odds/topics/icons and all rule prose are unchanged from `81fefcd`. Therefore retain S01–S07's attempt-2 independent evidence at its original revision: this additive two-file picture metadata delta cannot change those rules, limits, timing or save behavior. Original baseline setup/State/Curse/movement evidence remains qualified to its reviewed inputs. S08 now passes the complete distinguishable picture scope and F03 is closed. S09 passes fresh structure/link/reference/table checks with the accepted visual metadata. S10 passes fresh source scope, privacy, self-review and exact-commit evidence; all three attributable reports expose rather than hide earlier misses. Opening/closing denominators remain 10/10.

Bubble-up: the slice delivers the first usable plain offline reference and accepted metadata, with no known scope drop. The earlier visual-coverage misses required two corrections and strengthened the verification method; they did not change the architecture or roadmap. Reuse the 21 accepted action witness locations in Slice 02; add semantic-legend and example crops there. The unreadable fragment remains explicitly unknown rather than a new requirement to reconstruct it. Slice 02 can open now. Retrospective is recorded separately in cdc-retrospective.md. No Arc 02 work, merge, push or publication is authorized.
