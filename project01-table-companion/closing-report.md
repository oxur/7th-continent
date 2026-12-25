# Project 01 · Table companion

**Closed on 2026-12-25.** Duncan accepted [`046fd98`](https://github.com/oxur/7th-continent/commit/046fd987e8a1825aa7e32443837f1644d06ab84b) on `main`. All six [acceptance criteria](ledger.md) are complete. The reference, expedition history and offline CLI work together without a chat transcript.

## Roadmap delivered

CC implemented the three increments. CDC assembled the project evidence at planning `9bab085` after reviewing the three arc decisions and the final README change. Sofie reviewed the assembled result and independently [tested the published revision](#independent-project-review).

| Arc | What players can do | Evidence |
|---|---|---|
| 01 · Rules | Find a ruling, identify a symbol, check the printed odds or build a private illustrated reference from the pinned English PDF. | [Rules verdict at `e2ad430`](arc01-rules/closing-report.md#sofies-independent-gate) |
| 02 · Expedition memory | Record observations with sources, retain uncertainty, compare sessions and export a readable resume. | [Expedition verdict at `434f529`](arc02-expedition-memory/closing-report.md#independent-arc-verdict) |
| 03 · Table assistant | Use seven read-only queries in text or JSON to check the rules, a selected board and its recorded routes. | [CLI verdict at `47eb43a`](arc03-table-assistant/closing-report.md#independent-arc-verdict) |

## Acceptance decisions

| Criterion | Evidence for closure |
|---|---|
| P01 · Rules | The [rules review](arc01-rules/closing-report.md#sofies-independent-gate) verified the symbols and odds, the Rust-only replacement and the 116-file edition comparison. |
| P02 · Expedition memory | The [recovery checks](arc02-expedition-memory/closing-report.md#independent-reproduction) verified the history round trip, change reports, refusal of unsafe writes and preservation of private records. |
| P03 · CLI | The [query checks](arc03-table-assistant/closing-report.md#independent-reproduction) and [timings](arc03-table-assistant/closing-report.md#new-process-timings) cover both clean and populated checkouts. |
| P04 · Combined workflow | The [offline walkthrough](arc03-table-assistant/closing-report.md#offline-session-walkthrough) joins cited rules, printed odds, board queries and recovery. Earlier checkpoints withhold later discoveries. |
| P05 · Findings and privacy | The [cross-arc review](arc03-table-assistant/closing-report.md#cross-arc-findings-and-limits) and final checks cover the corrections and separation of private records from tracked files. |
| P06 · Operator acceptance | [Duncan accepted the integrated project](ledger.md#operator-decision) on 2026-12-25 and requested project closure and the planning push. |

## Evidence retained at integration

The [decision history](ledger.md#decision-history) at planning `95f4fdf` records the local fast-forward, locked offline release builds, tests, formatting and Clippy with warnings denied. All seven commands matched the accepted release byte for byte in text and JSON. Earlier visual checks, minimum Rust version tests and failure cases remain attributed to their original revisions.

## Findings and limits

Arc 01 replaced the original conversion method with Rust and corrected the symbol inventory. Arc 02 corrected evidence references and separated changes in sources from changes at the table. Arc 03 clarified how a Curse can end play and how to ask about a hypothetical starting point without claiming the explorers are there. The [plan history](project-plan.md#version-history) preserves the scope changes. The [CDC retrospective](cdc-retrospective.md) covers the failed checks, corrections and lessons for future work.

The verified edition is the pinned English rulebook. Offline builds require cached dependencies. Physical card instructions take precedence. Players must check transcribed observations, perform the formal save procedure and decide whether an action is available. A recorded route alone cannot establish permission. Keep original media, private records and generated reports backed up separately from Git.

## Independent project review

**Accepted and closed · Sofie · 2026-12-25.** I verified the integrated result at [`046fd98`](https://github.com/oxur/7th-continent/commit/046fd987e8a1825aa7e32443837f1644d06ab84b) against the [project plan](project-plan.md) and the three independent arc verdicts. All three accepted source commits are ancestors of that revision. The only change after the Arc 03 verdict was the expanded README. All 24 arc rows and 63 slice rows were complete. Duncan’s [explicit acceptance](ledger.md#operator-decision) closes P06.

I built both release binaries from a fresh Git archive of the published revision with locked dependencies and networking disabled in Cargo. Formatting and all 65 release tests passed with none ignored. Validation checked 190 links in the public checkout and 752 with the private edition. I ran all seven commands in text and JSON on both checkouts and checked 64 IDs, 214 lookup terms, 34 printed percentages and eight blank cells on each.

In temporary storage I recreated the two-session history and exported the resume. Both matched the originals byte for byte. Selecting the earlier record withheld later discoveries. Six route queries and the map survived reload, and 162 route cases distinguished open paths, detours, blocked or disconnected terrain and incomplete evidence. All 133 private files retained their paths and hashes. The project meets its definition of done. No further work is required for acceptance.
