# Arc 02 · Compare draws

**Accepted locally · 2026-12-25.** Both slices and all eight [arc criteria](ledger.md) are complete. Source `ca3b7d44e317326b6bc70e74611ef891d1ae5abf` remains on `project02/arc02-compare-draws`. Main remains at `046fd98`.

## Independent arc verdict

Sofie reviewed the slice decisions, corrections, [retrospective](cdc-retrospective.md) and assembled evidence at planning `464efb6`. I accept A08 and the draw capabilities P05, P08 and P09 for this revision. P06 remains open for the full project walkthrough. P07 stays with Duncan.

### At the table

One printed query now compares several draws. The original single lookup for six cards and six successes still reads 22%. The fictional twelve-card pile gives a computed 0% for those same arguments. Both are correct for their stated inputs. The [guide](../design.md#compare-draws) gives the hand check. On the source branch, run this from the checkout root.

```sh
target/release/seventh odds --profile examples/draws/half-stars.json --cards 8..10 --stars 6
```

| Draw | Winning hands | Chance | Gain | Cards left |
| ---: | ---: | ---: | ---: | ---: |
| 8 | 72 / 495 | 14.55% | — | 4 |
| 9 | 118 / 220 | 53.64% | +39.09 pp | 3 |
| 10 | 66 / 66 | 100% | +46.36 pp | 2 |

The earlier CLI had no printed values for these three draws. The new command compares all three before revealing. After revealing, `target/release/seventh tally --whole 3 --left 4 --right 2` gives five successes and two spare left halves. The confirmed lucky 7 example on p. 13 gives two successes from one pair and one active 7. The final release corrects the first candidate's singular wording and active-effect note.

### Independent reproduction

I inspected the page 13 chart, compared the source changes with the scoring rules and built separate Git archives of the accepted deck checker and the candidate with isolated Cargo targets. On Rust 1.100.1, the candidate passed locked offline release tests (87 native, one doctest, zero ignored), formatting, release Clippy with warnings denied and validation of 197 public links. Independent Rust probes exercised the real release commands. I repeated the comparisons against the executable built in the dedicated source worktree. The first slice's late reading of specific test and guide passages remains recorded. I accept the independent checks of those passages and their consumers as sufficient to close the software work.

| Check | Evidence |
| --- | --- |
| Prior consumers | 258/258 replies in text and JSON were byte-identical to `ae8736d`. This included every printed cell, deck counts and composition, both snapshot examples, rules, icons and routes. |
| Printed comparison and tally | 34 percentages, eight blanks and 14 outside cells across seven ranges. 125 tally cases including unresolved totals, both half orientations and active and inactive effects. Seven invalid inputs rejected. |
| Small decks | Enumerated 4,720 physical subsets across nine fictional cases, including repetitions and bonuses. Verified binomial mass for every draw and 602 cells in text and JSON. Joint profiles with two stars together or apart gave 1/4 and 2/4 for a one-card draw. |
| Larger deck | Independently walked group selections for a ten-group 50-card profile with fixed and per-7 benefits of one. Checked all 143 cells for draws 0–12 and thresholds 0–10, including exact counts and rational gains. At twelve draws and six successes there were 121,393,762,490 wins among 121,399,651,100 hands. |
| Bounds | Verified a denominator of 100891344545564193334812497256 for 50 of 100, tiny and near-certain displays, incomplete, ordered and conflicting inputs, unresolved effects, minimum, lock, missing cost, oversized profile and requests. In a 12-card pile, draws 11 and 12 remain computed alongside unavailable draw 13. |
| Privacy | Repeated model, chart and tally checks in a clean archive, with a two-checkpoint fictional history and with a corrupt history. The private state lookup detected the corrupt file. Public replies remained available. Compared both histories and example profiles byte for byte after use. |

One local `/usr/bin/time -l` measurement of the release CLI including JSON output for `examples/draws/fifty-cards.json --cards 0..12 --stars 1..10` reported 0.01 s elapsed and 3,096,576 bytes maximum resident set. The independent 143-cell case reported 0.00 s at that timer's resolution and 3,440,640 bytes. These are sample measurements on this host.

The profile must account for the unordered pile and preserve symbols together on each physical card. A pool count alone cannot supply those facts. Results are conditional on the supplied profile and effects. The implementation covers at most 100 cards within explicit resource limits. Ordered piles and draws into the Discard Pile remain outside the model. The two examples are fictional.

## CDC handoff at planning `464efb6`

The following packet records the state before the independent verdict above.

CDC composition ready ·2026-12-25 · clean `ca3b7d44e317326b6bc70e74611ef891d1ae5abf`, project02/arc02-compare-draws. Both approved increments compose into printed comparisons, revealed-hand tally and opt-in exact profile-based draw tables. **A01–A07 done; A08 remains open for Sofie.** Project status is unchanged. [Ledger](ledger.md), [retrospective](cdc-retrospective.md).

| Slice | Independently accepted capability |
|---|---|
| [01 chart/tally](slice01-chart-and-tally/cdc-verification.md) |0dc7c6c, six/six rows. Legacy chart cells preserved, bounded multi-draw comparison, complementary halves and confirmed/unresolved effects. |
| [02 model](slice02-modelled-odds/cdc-verification.md) |ca3b7d4, six/six rows. Explicit joint profiles, exact without-replacement hand counts/gains, both axes/grid, honest boundaries and bounded work. |

Two planned slices delivered; twelve child rows done, no dropped/deferred/no-op row or third slice. Issued prompts and CC reports remain intact. Source delivery is local and frozen; no merge/push or publication by this team.

### Arc composition walk

| Row | Evidence and CDC disposition |
|---|---|
| A01 | Done. Actual pinned p.13 matches34 values/eight blanks. All42 legacy scalar cells and boundaries stay byte-compatible; ranges retain valid cells, blanks and outside-chart distinctions.6/6 remains22%; six is never a legal cap. |
| A02 | Done. Five successes/two spare halves, same-side/zero, inactive/confirmed7s and fixed bonuses pass. Unresolved effects retain known subtotal with final absent. Model and tally now use the same checked scoring primitive; all tally JSON stays unchanged. |
| A03 | Done. Independent physical-subset oracle covers42 grids/3,614 cells, every k/threshold, repeated/mixed symbols, correlations, bonuses, 7s, blanks and extremes. Actual mass equals C(N,k); unreduced winning/total decimal strings and exact gains match the independent oracle. |
| A04 | Done. Final optimized release gives72/495,118/220,66/66 with gains39.09/46.36pp and cards left4/3/2. Single/both axes and extended grid run from bundled fictional profiles.54 consumed tables/grids,3,752 text cells match validated JSON coordinates and values. Rounding, tiny/near-certain and >2^53 controls pass. |
| A05 | Done. Incomplete/contradictory/ordered profiles, unknown effects, minimum/lock/missing cost and k=N/N+1 have explicit typed outcomes. Valid rows survive. Counts alone cannot activate the model; profiles require all symbols. Explicit reads only, no hidden-card/state inference, no mixed-pile estimate. |
| A06 | Done. Checked N100/u128,64KiB,128-group/axis,4096-cell,200k-state/map and5m-transition bounds verified against hostile inputs. Mixed50 through12 ×ten thresholds measured5.191–11.281ms including wrapper and2,981,888–3,227,648 bytes peak RSS locally. Rich100-card exhaustion returns promptly and preserves k0/N. |
| A07 | Done. Exact source/archive current 1.100.1+MSRV 1.92 gates pass87 native + 1 doctest each, fmt/check/Clippy/rustdoc/bins/validation and independent optimized release. Full oracle/edge corpus repeats on clean, fictional populated+valid edition and corrupt-private roots with unchanged inputs.342 legacy comparisons and25 exact Slice01 response files pass; three authorised tally text refinements are accounted for. Cargo, data, old tests and saved schemas remain unchanged. |

The final release demonstrates the assembled before-draw and after-reveal workflow; individual child acceptance is not substituted for composition. Printed/modelled provenance, rounded display, provisional baselines, missing-minimum legality and actionable unsupported hints were checked in the consumed output. Sofie's separately reported independent release probes corroborate CDC evidence; A08 is still her decision.

### Preserved history and limits

Slice01's required test-tail/guide recovery occurred late and is explicitly accepted as a nonblocking process deviation after independent coverage; it is not relabelled timely. Its malformed patch and CDC populated-root/visual-context mistakes remain preserved. Slice02 records initial compiler/Clippy failures and the5758e89→ca3b7d4 refinement for literal labels, scoring references and draw headings. CDC's private socket sandbox/name/filter repairs are separately attributed. No unresolved material source finding remains.

Arc versions1.1/1.2 opened and accepted the two planned capabilities;1.3 records this composition packet. N100 and common-denominator integer gains refine the approved bounded model with Sofie's input. No structural expansion, dependency or verified standard profile was introduced. All mathematical results remain conditional on supplied complete unordered Action Deck profiles and stated effects. Optional recipes, ordered/mixed piles, hidden contents and game decisions remain outside the authorised model.

### Bubble-up and ownership

This delivers the Arc02 parts of P05/P08/P09 and affected P06 compatibility. Sofie owns project-row/status disposition after A08; P06 still requires full project integration. No project-plan structural amendment is indicated. Future approved work should retain lossless count strings, actual joint correlations and explicit uncertainty; deck totals or the printed chart do not establish a live scoring profile. No later arc was opened.

CDC returns sole planning/index and the source worktree to Sofie for A08. CC has stopped. Raw logs, fictional fixtures, owner-book copies and helper attempts remain outside Git; no real expedition or private game fact entered the tracked close set.
