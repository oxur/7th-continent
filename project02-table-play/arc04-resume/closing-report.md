# Arc 04 · Resume and choose

**Accepted locally · 2026-12-26.** Both slices and all eight [arc criteria](ledger.md) are complete at `75500d15b325bb1e5e2cdaeb8364af3d0703ed58` on `project02/arc04-resume`. Main stays at `046fd98`.

## Independent arc verdict

Sofie reviewed the [first slice](slice01-short-state/cdc-verification.md), [second slice](slice02-destinations/cdc-verification.md), corrections, [retrospective](cdc-retrospective.md) and the CDC packet at planning `2f417c8f6a48d0d8f984d7815af1918592c3c8c6`. I accept A08, P04 and P06 at this revision. The [project ledger](../ledger.md) has one remaining decision. P07 belongs to Duncan after the walkthrough.

### Try it with a fictional table

From the Arc 04 checkout, build the two executables with `cargo build --release --locked --offline --bins`. The walkthrough uses a new temporary history. All observations are fictional.

```sh
DEMO=$(mktemp -d)
tool=target/release/rules-tool
cli=target/release/seventh
"$tool" history-create --history "$DEMO/history.json" --snapshot examples/expedition/resume-001.json
"$tool" history-append --history "$DEMO/history.json" --snapshot examples/expedition/resume-002.json
"$cli" --history "$DEMO/history.json" --checkpoint snapshot.resume-001 state --short
"$cli" --history "$DEMO/history.json" state --short
"$cli" --history "$DEMO/history.json" card 042
"$cli" --history "$DEMO/history.json" reachable
"$tool" history-report --history "$DEMO/history.json" --output "$DEMO/resume.md"
"$cli" --snapshot examples/expedition/destinations.json reachable
```

Check the earlier compass and conditional convention. The compass has no recorded holder. The later figures change places and the earlier question stays historical. Look for the inferred count beside the number. The bell belongs to the ridge. A reported use does not establish the current availability of any other action. The figures are split, so the list invites a hypothetical origin. The last command switches to a different sketch where both figures start together. The direct crossing is blocked. The recorded open path to 042 goes via 046 and includes an inferred connection. The event and fog stay off the walking list. The printed departure cost and arrival instructions remain a table check.

### Steps at the table

I rebuilt the Project 01 CLI at `046fd98` and compared the same questions with the final release. The step counts are for these examples. They do not measure elapsed play time.

| Question | Project 01 | Arc 04 |
| --- | --- | --- |
| How many cards should be left? | No deck command. The setup lookup still left the calculation to the player. | One deck command with two players, one curse, ten discarded, three held and none built returns 37 inferred. An independent draw count is still needed to verify the total. |
| Is that cuneiform? | The first query missed. A second lookup with the term “letter marks” found the picture. | One informal lookup gives the brown matching effect and a checked crop route when illustrated. |
| Which other recorded terrain can we reach? | Bare reachable failed. The player needed the map and two individual checks for the other terrains in the supplied example. | One list gives the origin, both routes, inference and separate attachments. Individual queries remain available. |

### What I verified

- I used eight synthetic variants plus a third checkpoint, two histories and a separate mixed-source case. Short and full views, the two report exports and card context agree about dates, figures, locations, linked choices, unknown holder, convention and inference. The prose-only mention of 041 stays unlinked. The earlier selection excludes the later question, reward, terrain and choices. Both report overwrites were refused.
- At the accepted Arc 03 baseline, reusing a local decision ID dropped the second of two historical questions. Short, full and Markdown now preserve both under their own checkpoint IDs. Ordinary full-state JSON was byte-identical on the two original checkpoints. The reused-ID case intentionally restores missing history without changing the storage schema.
- For each of five graphs I checked all 25 ordered terrain pairs in both formats. I verified the path and result independently, then compared every complete nested JSON reply with its individual check. I also compared all 25 implicit-origin replies, including split and unknown figures. That makes 150 list comparisons per environment. Duplicate printed numbers stayed separate, and two fog cards and one event remained non-terrain.
- I ran the optimized archive with no history, a two-checkpoint default and a deliberately broken default. Each run compared 272 public text and JSON outputs with Arc 03, checked 68 selected-checkpoint outputs and exercised default state, brief, map, card, list and individual routes in both formats. All 816 public comparisons were identical. The 136 queries include all 64 reference IDs, the 17 agreed phrases, all 42 printed cells, deck, model, tally and negative examples. The malformed default failed private lookups while explicit synthetic inputs and public queries continued to work. All three fixture trees and the ten original synthetic files passed byte checks.
- Sixteen invalid-input probes and fourteen hostile-input probes passed. The human rendering neutralised terminal controls while the JSON preserved the input values. My first test incorrectly applied a terminal direction-control assertion to raw JSON. I separated the two contracts and repeated the test. An intentionally repeated snapshot ID was refused before I issued the distinct third ID.
- At `dbfd4e8` a multi-card decision printed several labels but omitted the sources for them. I reproduced the failure independently. I removed an overbroad expectation for a fog attachment that displayed only a placement ID and reproduced the remaining 13 missing associations on the initial release. The corrected release returns the terrain, placement, item, inventory group, player, shared and pile sources without adding the unrelated source.
- On a fresh archive at `75500d1`, my locked offline optimized tests passed 123 native cases and one doctest. Formatting, all-target release Clippy and documentation with warnings denied passed. CDC separately verified the current and minimum Rust versions. Public validation found 205 local links. An initial combined invocation tried to enter the source checkout from inside the archive. I restarted the integration pass from the repository root and checked all three contexts. The checkout release also passed the mixed-source, invalid, hostile, checkpoint, graph and example checks with the copied Arc 03 illustrated edition. All reference inputs are unchanged and the edition matches the previous directory byte for byte. Validation found 767 links. No new PDF render was needed.

### Boundaries

The history format has no typed current actor or availability flag. The CLI shows recorded claims and their evidence without inferring either from prose. Long paths and histories can wrap in a narrow terminal. A list describes recorded connections and never spends cards or moves figures. These checks used fictional histories exclusively. The first Slice 01 Clippy failure is recorded in the handoff, but that original log was overwritten. Later independent gate receipts are separate.

No merge, push, publication or project acceptance took place.

## CDC handoff at planning `2f417c8`

The following packet records the state before the independent verdict above.

**CDC complete; A08 pending.** Final source 75500d15b325bb1e5e2cdaeb8364af3d0703ed58, clean project02/arc04-resume. [Ledger](ledger.md) · [Composition evidence](cdc-verification.md) · [Retrospective](cdc-retrospective.md).

The two planned increments deliver a short recorded-checkpoint resume and walking choices without supplying a target. Physical links, typed unknowns and evidence survive through state/card/map/route/Markdown. The list reuses every individual route check. Actual figures remain separate from hypothetical origins. Players still decide actions and movement.

| Slice | Outcome |
| --- | --- |
| [01 · Short state](slice01-short-state/ledger.md) | Accepted at b1cee98; six rows done. Short/API answer, shared context, card decisions, evidence-aware full/report views, two fictional checkpoints and guide. [CC report](slice01-short-state/closing-report.md) · [CDC review](slice01-short-state/cdc-verification.md) · [Retrospective](slice01-short-state/cdc-retrospective.md). |
| [02 · Destinations](slice02-destinations/ledger.md) | Accepted after Correction01 at 75500d1; six rows and F01/F02 done. Bare reachable/API, exact individual checks, raw figure context, named numbered views and integrated release. [Final CC report](slice02-destinations/closing-report.md) · [Initial held report](slice02-destinations/reports/initial/closing-report.md) · [CDC review](slice02-destinations/cdc-verification.md) · [Retrospective](slice02-destinations/cdc-retrospective.md). |

### Composition and P06

A01–A07 pass at the exact final revision. The [per-row walk](cdc-verification.md) reproduces two dated checkpoints, older selection, conditional convention, unknown reward holder, inferred/conflicting values, earlier unresolved questions and complete displayed-context sources. Walking checks cover 324 graph/origin scenarios with an independent oracle and 1,303 actual calls, plus 26 additional controls. Public/legacy families, safe output, unchanged inputs, report readback/refusal and offline operation compose with the new paths.

Fresh final gates pass 123 native tests and one doctest on both current Rust and 1.92, plus fmt/check/Clippy-D/rustdoc-D/bins/validation and optimized release.150 public old/new pairs across three roots retain all 17 design prompt distinctions. A copied accepted illustrated edition validates against the six unchanged inputs;34 pairs, six candidate followups and 23 actual visual paths pass, with 153 fixture and 116 library files unchanged. This is fresh integration validation, not a new render or household-state run.

The actual fictional step comparison against accepted Arc03 is explicit about the question counted:

| Task | Baseline | Delivered |
| --- | --- | --- |
| Choose between two other terrains | Map plus two checks: 3 commands/45 logical lines | One list: 1/15 |
| Check all three terrain entries, including current origin | Map plus three checks: 4/55 | One list: 1/15 |
| Resume selected checkpoint | One full-state command: 26 lines/1,580 bytes | One short-state command: 16/938 |
| Deck count or picture lookup | One command each | One each; unchanged output |

Logical lines are measured before terminal wrapping. Reproduce with the source [resume walkthrough](../../../p02-arc04-resume/examples/expedition/resume.md) and [walking walkthrough](../../../p02-arc04-resume/examples/expedition/destinations.md), or run the documented commands from the source checkout. Source artifacts are code, tests, fictional examples and guides; no supporting planning artifact or private data was added. Runtime evidence uses the assigned private temporary override.

### Changes, failures and bubble-up

The [arc history](arc-plan.md#version-history) retains the initial recipe and numbered directions. Slice01 added checkpoint-scoped historical identity after a baseline dropped one of two questions; corrected the author's unboxed API; and repaired full human inference/Fog context. Slice02's initial green candidate was held for missing displayed-context provenance and an unlabelled hypothetical heading. A02/A03 claims reopened and closed with contrasting-source proof. Every initial report/prompt and corrective record remains preserved. The first CC lint log was overwritten; its occurrence is documented but unavailable full output is not claimed. Other source/harness failures and their dispositions remain in the verification records.

The arc delivers the capability assigned by the project roadmap. Both planned slices landed; no row, promised behavior or capability was deferred or dropped. Stored formats, dependencies, rule/rendering metadata and prior numerical behavior remain unchanged; new response kinds/optional fields are documented. No new arc, resequencing or project-plan amendment is needed. The technical follow-through is the tested dependency/fixture discipline in the retrospective, not a new feature backlog.

Sofie owns A08, project P04/P06 disposition and any subsequent action. Duncan owns P07. Source is frozen and planning/source ownership return with this packet. No source repair by CDC, owner-history/PDF run, merge, push, publication or project close occurred.
