# Slice02 · Acceptance

[Plan](slice-plan.md) · [Assignment](cc-prompt.md) · 6 of 6 accepted by CDC at 75500d15b325bb1e5e2cdaeb8364af3d0703ed58. [Verification](cdc-verification.md#correction01-accepted) · [Final CC report](closing-report.md) · [Retrospective](cdc-retrospective.md).

| ID | Criterion | Verify | Significance | Origin | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| D01 | List recorded terrain | Bare reachable and API, text/JSON; each entry equals its individual physical-ID check; deterministic order and separate non-terrain records. | correctness-grade | A04 | done | CDC final verification: 324 scenarios/1,303 calls and exact list/individual equality at 75500d1. |
| D02 | Preserve route evidence | Shared/split/unknown/conflicted/explicit origins, explicit zero-step elsewhere, open/inferred/blocked/incomplete/disconnected graphs, ambiguous/missing selectors. | correctness-grade | A04, A05 | done | CDC final independent BFS/origin/coverage outcomes plus 26 extra controls. |
| D03 | Figures and printed numbers | Map/card/path/list agree on selected figures and named numbered terrain; inferred/conflicted fields and partial coverage stay explicit. | correctness-grade | A05 | done | CDC F02 resolved; raw figures and named numbered map/card/path/list readback. |
| D04 | Safe compatible consumers | Terminal/Markdown controls, raw JSON, valid unknowns, malformed private data, old families, Slice01 regressions, input bytes and no-clobber. | serious | A06 | done | CDC F01 resolved; mixed-source/exclusion, controls, source namespaces, raw JSON, bytes and no-clobber. |
| D05 | Practical walking choice | Help/docs/fictional walkthrough, compact result first, attached events distinct, printed departure action, honest measured player steps. | serious | A05, A07 | done | CDC actual steps 3-to-1 for two other terrains; fictional guides/help and departure cue. |
| D06 | Integrated exact release | Self-review, clean scoped source, current/MSRV locked offline gates and optimized archive release; P06 all prior/new paths on three roots. | serious | A07, P06 | done | CDC exact 123-native/one-doctest gates on both toolchains, release, public/legacy and illustrated integration. |

## Review history

- 2026-12-26 · Initial dbfd4e8 proposed done by CC; independent exact gates and 324 graph scenarios pass, but F01 missing displayed-context provenance blocks D04 and F02 explicit-heading label holds D03. All rows remain open for final disposition. [Initial report](reports/initial/closing-report.md), [verification](cdc-verification.md), [numbered Correction01](cc-prompt-iteration01.md). No silent deferral.
- 2026-12-26 · Correction01 at 75500d1 independently accepted. All six original rows and F01/F02 done; full final gates/consumers rerun. Initial failure/report retained. No deferred row or new slice. Arc A08/project/P07 reserved.
