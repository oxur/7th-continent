# Project02 Arc01 Slice02 · CC closing report

## Intake before implementation

Planning b20aec3fd1759dc5d410ebf1111fe56498e4eaab and clean source
faa89d22a7704802996be6d5f69d252183fe29f2 on project02/arc01-deck were
verified. The immutable prompt digest is
4d647ecc14ea245073cb461a49de70e45abe47c89432bce44f3f05c7f5b604db.

The prompt, slice plan and ledger, current arc plan and ledger, project plan,
design and ledger were loaded in full. Source AGENTS, deck.rs in contiguous
1–260 and 261–end chunks, CLI, deck tests and CLI guide were loaded in full.
Setup topic, quick-reference setup and README query examples were read.
The query envelope, boxed Deck answer, reexport, dispatch and safe literal
renderer were inspected. The initially combined planning output truncated.
The design tail and ledger were recovered in bounded reads before edits.
Complete illustrated pages 6, 9 and 23 were viewed directly. Page 6
distinguishes Skill and Curse, page 9 identifies portrait-specific Skills
and matching Curses, and page 23 defines the purchasing cost for Advanced
Skills. No edition inventory was inferred.

Framework and Rust guidance, project-management wayfinder and prompt-authoring
intake/readiness were retained from the completed previous slice after checking
guide modification times. No drift was found. Current prompt-authoring intake
and readiness sections were reloaded. No unresolved required material remains.
Private visual paths and custody are recorded separately.

## Contract readback

- C01 · Slice Contract extends DeckRequest with optional composition. Missing
  categories, including each portrait slot, stay unknown. Explicit zero is
  known. Validate vector length and all counts before root loading. Omit
  composition from count-only JSON and retain its exact text.
- C02 · Standard opening expects 35 common, five per participating portrait,
  zero other portraits, one matching Curse per selected Clue, four general
  Curses and zero exceptional. Report each observed offset even when
  cancelling offsets leave the total balanced.
- C03 · The precedence is contradictory, unsupported, changed, incomplete,
  mismatch, matched. Compare only independent accounts or decisive complete
  versus lower bounds. Never use an inferred draw as evidence. Any nonzero
  addition or removal marks a changed pool even if net zero. Opening offsets
  remain context and cannot identify which current cards changed.
- C04 · CLI parses unique 1-based slots and checked u32 totals before loading.
  Bad requests exit 2, root errors 1, valid findings 0. Public requests do
  not read private inputs. Unsupported modes have no opening expectations.
- C05 · Keep the count result first and compact, group differences and gaps,
  and state that categories cannot certify identities. Sorting guidance and a
  copyable balanced-total mismatch belong in the guide. Advanced purchasing
  cost takes priority when classifying exceptional Skills.
- C06 · Change only seven named paths. Preserve the 71 baseline checks,
  run source and fresh exact archive native gates, reference validation and
  actual clean/broken-private output walks. CDC independently reviews.
  No private writes, new catalogue, dependencies or later arc are authorized.

## Implementation and proposed dispositions

Committed the seven authorized paths at
ae8736d7c1425355084e08ad3300c9c6586e5f80. The source is clean. The optional
composition field is omitted for count-only requests. Category sums use
checked bounds before loading. The CLI validates unique one-based portrait
slots and preserves explicit zero observations.

- C01 · Proposed done. Optional categories retain unknowns and explicit zeros.
  Each participating portrait has a distinct slot. Count-only output keeps its
  existing text and JSON shape.
- C02 · Proposed done. A balanced total with a swapped common Skill and other
  portrait shows both offsets. Tests also show simultaneous portrait, matching
  Curse and general Curse offsets.
- C03 · Proposed done. Changed pools retain opening offsets, including net-zero
  changes. Incomplete observations remain visible. Contradictions compare only
  independent complete accounts or a complete account against a lower bound.
  An inferred draw never corroborates categories. Unsupported modes have no
  opening expectations.
- C04 · Proposed done. Invalid slots, duplicate slots, overflow and selectors
  fail before root loading. Broken private sentinels remain unchanged.
  Supplied mode text uses the existing literal renderer.
- C05 · Proposed done. Count findings lead, followed by grouped offsets and
  missing categories. The guide cites pp. 6, 9 and 23, explains mutually
  exclusive sorting and provides a copyable balanced-total mismatch.
  Advanced Skills can be legitimately earned. Categories cannot certify
  identities or duplicates.
- C06 · Proposed done. All 71 prior checks remain active. The source and exact
  archive gates and release walks are recorded below. CDC independently
  dispositions the slice and arc rows. Sofie owns A08.

## Verification and scope

The source and fresh exact archive each passed offline locked formatting,
all-target checks, warning-denied Clippy, current and Rust 1.92 tests,
warning-denied rustdoc, binary builds and reference validation. Each test run
passed 73 non-doc tests and one doctest, with zero failures or ignored tests.
Both release builds completed on distinct targets.

The production API and binary tests cover matched and cancelling offsets,
partial and changed pools, independent contradictions, inferred draws,
unsupported modes, invalid inputs and privacy. Actual release replies were
read for compactness and source guidance. Clean and broken-private release
walks and baseline comparisons are recorded in the separate private receipt.
No catalogue, metadata, dependency, history or edition input changed.
No later arc, merge, push or publication occurred. All six rows are proposals
for independent review.

The final release walkthrough covered 10 category cases in text and JSON on
clean and broken-private roots. Source and archive outputs matched. Eight
count-only cases per root matched the accepted predecessor byte for byte.
Four invalid-input precedence controls and help passed. Both private sentinel
hashes remained unchanged. The complete diff contains the seven named paths
and no other changes. The candidate remains frozen for CDC review.
