# Arc 01 · Check the deck

**Accepted locally · 2026-12-25.** All eight [arc criteria](ledger.md) and both slices are complete. Source `ae8736d7c1425355084e08ad3300c9c6586e5f80` remains on `project02/arc01-deck`. Main remains at `046fd98`.

## Independent arc verdict

Sofie reviewed the two slice decisions, the retained failures and fixes, the [CDC retrospective](cdc-retrospective.md) and the assembled evidence at planning `5df916a`. I checked the standard recipe against the English reference and inspected what a player sees in the actual CLI. I accept A08 and the deck capabilities P01 and P02. The remaining project criteria stay open.

One command now gives the standard recipe and checks the supplied counts. The old setup lookup led with hand limits and required another step to locate the formula. A single combined check now reports all 50 cards accounted for **and** flags one missing common Skill alongside one extra nonparticipating portrait. An inferred draw count stays distinct from an observed total. Adding one earned Skill correctly changes the total to 51 while retaining the original categories for comparison.

### Independent reproduction

I built the prior release and the final candidate from separate Git archives with separate Cargo targets. At the final revision, locked offline release tests passed on Rust 1.100.1 (73 native and one doctest, zero ignored). Formatting, release Clippy with warnings denied and validation of 192 public links passed. The following independent Rust checks ran against both the archive release and the local worktree release. Counts are per binary.

| Check | Result |
| --- | --- |
| Locations and arithmetic | 219 passed. Twelve recipes, all 32 location-presence patterns for six count sets, four adjusted pools and eleven rejected inputs. |
| Composition | 176 passed. All 127 nonempty subsets of seven categories in a two-player example, 30 one-card substitutions, ten changed, incomplete, contradictory or unsupported cases and nine malformed inputs. |
| Existing commands | 250 output comparisons. Of these 240 matched the baseline byte for byte. Only the setup topic and its four aliases changed in text and JSON. All printed chance cells were preserved. |

The archive also loaded two fictional checkpoints in sequence. A separate corrupt history caused the state query to fail as expected. Public deck checks still worked in text and JSON and left the sentinel unchanged. My first verification sequence attempted a Git lookup inside the archive after the comparisons. It stopped before the native gates. I resolved the revision from the source worktree and reran the outstanding checks on that same archive.

The command is ready at `target/release/seventh` inside the dedicated source worktree. It accepts explicit counts. It cannot certify individual card identities or compute probabilities from category counts. The following record preserves the technical review before this verdict.

## CDC handoff at planning `5df916a`

CDC composition ready ·2026-12-25 · `ae8736d7c1425355084e08ad3300c9c6586e5f80` on project02/arc01-deck, clean. The approved two increments deliver a cited Action-pool recipe, live count comparison and optional whole-pool composition check. At handoff A01–A07 were done and A08 awaited independent review. [Ledger](ledger.md), [retrospective](cdc-retrospective.md).

## Two-slice walk

| Slice | Delivered and independently accepted |
|---|---|
| [01 count pool](slice01-count-pool/cdc-verification.md) | faa89d2, six/six rows. Standard35+5/player+4+selected Clues; live complete/partial/pending/adjusted comparisons; honest inferred draw; setup guidance and count provenance. |
| [02 composition](slice02-composition/cdc-verification.md) | ae8736d, six/six rows. Optional independent categories for common,each portrait,excluded portraits,both Curse kinds and exceptional; simultaneous offsets,unknown categories,changed pool and contradictory observations. |

Two planned slices delivered, twelve child rows done. No dropped, deferred or no-op slice/row and no third slice. Original prompts and CC reports remain intact; detailed failures and independently attributable evidence live in the child close sets.

## Arc composition walk

| Row | Assembled capability and disposition |
|---|---|
| A01 | Done. Visual p.9 recipe matches typed/API/CLI 1–4 player and multiple-Clue cases. Setup, quick reference and guide distinguish selected Clues, matching Curses and owned expansions. Unsupported modes remain unsupported. |
| A02 | Done. Final release retains complete50,shortage/excess,zero/adjusted0,pending,unknown built,partial excess and inferred37/0. Inference never supplies its own independent counted total. |
| A03 | Done. With50 cards accounted for, common34/other1 still exposes both offsets. Participating portrait4/6 and matching/general Curse0/5 errors remain visible together. |
| A04 | Done. Earned exceptional addition and net-zero pool changes have opening-relative comparisons, not an invented current recipe. Missing categories stay unknown; independent accounts can contradict while two partial accounts or inferred draw do not prove agreement/disagreement. Identity/duplicate certification is always withheld. |
| A05 | Done. API/CLI reject malformed,range,overflow,duplicate-slot and public-selector errors before data access. Public queries work identically with corrupt private files; entire fixture trees stay unchanged. No owner state or hidden cards were needed. |
| A06 | Done. Final optimized executable runs actual count/composition guide examples in text and typed schema1 JSON. Results and offsets precede recipe context; ordinary replies remain compact and sorting details stay in help/guide.32 count-only and14 older-command outputs match their independent baselines. Setup guidance is the intentional old-command change. |
| A07 | Done. Exact clean source/archive locked offline fmt/check/clippy/tests/rustdoc/bins/validation pass,73 native + 1 doctest on current 1.100.1 and MSRV 1.92. Independent final-archive optimized release and clean/broken-root walkthroughs pass. Existing six edition metadata inputs,Cargo dependencies and unrelated tests are unchanged. |

The final release walkthrough composes both increments in one command rather than relying only on child test totals. Independent retained evidence plus final16 count and14 composition scenarios, malformed controls, byte regressions and the copyable balanced-count/wrong-membership example support the rows above. Sofie's separately reported larger matrices are corroboration; CDC's child records identify its own checks.

## Plan drift, failures and limits

Arc v1.0's two-increment structure is preserved. v1.1 opened the explicit count contract; v1.2 accepted Slice01 and refined optional category slots/opening baselines for Slice02; v1.3 records composition readiness. No scope change or added dependency was needed.

Slice01 retained an initial setup-citation test failure, a mistaken broken-history walkthrough success expectation and a scratch wording helper's ambiguous match. Repairs and three implementation commits are preserved. Late singular grammar was fixed before final handoff with regressions. Slice02's missing sorting citation was caught during implementation and resolved before its single candidate. CDC's private driver compile mistake and clarification of native-versus-doctest denominators are disclosed. No material unresolved finding or hidden correction remains.

The checker uses explicit user counts and the standard opening recipe. It cannot verify individual identities,duplicates,optional-mode recipes or edition inventories. Additions/removals do not identify which categories changed. It makes no saved-state inference, redistribution, repairs or game decisions. No PDF,photo,card face,private game fact or generated private report entered Git. No Python,new agent,merge,push or publication occurred.

## Bubble-up to Project02 and handoff

This implements the deck portion of P01/P02 promised by the roadmap. P06 still belongs to full project composition; Sofie independently dispositions project rows/status after A08. No project-plan structural amendment is indicated. Future probability work still requires an explicit verified scoring profile: total counts,matching categories and Curse counts alone cannot establish success odds. That is an existing design boundary, not new work authorized here.

CDC returns sole planning/index ownership and the frozen source worktree to Sofie for A08 and any branch-local build. CC has stopped source work. Nothing beyond Arc01 was opened. Canonical evidence is linked above; temporary raw logs and fictional probes remain outside Git under the recorded custody contract.
