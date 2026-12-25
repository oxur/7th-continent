# CDC independent review · Slice 02

Reviewer: OpenAI Codex gpt-6.1-sol High (CDC), 2026-12-24. Candidate `58f4b81e36ea07843ff0971720fd5edfb4fd5187`, clean source branch `project01/arc01-rules`; planning intake `d8ac29469596c5491f90b589cd48df4b4a22296e`. CC alone implemented. CDC made no source edits. Sofie separately reported passing clean/populated gates and all116 byte comparisons; that report is corroboration, not substituted independent evidence.

## Provenance and verdict

CC's proposed report from `/private/tmp/seventh-slice02-cc-57jMKb/closing-report.md` is preserved verbatim as sibling `closing-report.md`, SHA-256 `af81eca4e61fe11da85e044aab4bc70709e038d33ef16af835d118b0dc7c3488`. Its assertions remain attributed to CC. CDC inspected all18 changed paths, including the full lockfile, six JSON inputs/all crop fields, Rust validation/link/edition code, tests and historical conversion code. The five accepted JSON files and seven topic files are byte-identical to accepted Slice 01 `4f32198`.

**Delivery superseded, not accepted.** During review Duncan explicitly required all tooling/tests in Rust. Sofie authorized a third corrective slice, Rust1.92 and dependency acquisition, retaining the same scope/privacy boundaries. No Python commands were executed after that direction. Earlier execution evidence below is retained as historical evidence only. Open findings F01–F04 and final build/QA/gates transfer to Slice 03. Arc 01 remains open for Sofie's separate final gate.

## Independent evidence at the candidate

Scratch `/private/tmp/seventh-cdc-s02-4pfuciwi` holds an exact candidate archive (`checkout`), separate target directories, `public-gates.log`, and `negative-results.txt`. The first scratch API probe looked for a current-toolchain rlib under an obsolete output layout and failed before testing; CDC corrected the harness to link the actual Rust1.90 library artifact. That harness failure is not a candidate defect.

A clean archive contained no PDF, .local edition or images. Independently ran fmt/check/clippy (`-D warnings`), native tests, Rust1.90 tests and rustdoc (`-D warnings`), all offline/locked. Each native test run had 9 integration tests plus 1 doctest, none ignored. The actual root validator reported PublicOnly with 7 topics,36 icons,21 actions,63 crops and165 links. Before the direction change only, historical compile/unittest checks passed with7 conversion tests. Those obsolete language gates confer no current acceptance.

After the direction change, reran **only Rust** populated gates against the actual clean candidate using scratch target directories `target-populated` and `target-populated-msrv`: fmt, check/all-targets, clippy/all-targets with warnings denied, tests on current1.100.1 and1.90, and rustdoc with warnings denied passed. Each test run again had9 integration tests+1 doctest, no ignored tests. Actual root validation reported ValidatedLocal and727 links. The old default/peer editions each contain116 files and all relative-file bytes matched independently; manifest SHA-256 `b69ec6ba88bd70bd1e4d27d63679a495c9fc368313aa3ce83806b7c38ed7c47b`. These are old-engine evidence, not a Rust build claim.

CDC traced public routing from AGENTS through the visual guide and printed-page fallback; the 11 accepted question routes retain Slice 01's prose and actual-book interpretation. All six example metadata assignments agree with pp.13,13,16,19,20,21 in the real delivered data. CDC visually inspected all36 generated semantic icon crops and all6 examples against their printed context, with particular attention to the red stairs, mandatory/locked frames, halves, hidden backlink, odds blanks, movement and save ownership. The21 action locations match accepted Slice 01 witnesses and were independently visually reviewed there; CDC does not claim a new complete visual pass of all24 old full-page renders/all21 old action PNGs in this review. That complete fresh engine-output pass is mandatory in Slice03 R04/R05. No new rule or symbol naming defect was found in these reviewed outputs. Decorative/unreadable fragments remain excluded and unknown.

Native negative fixtures in the9 integration tests exercised unsupported versions, duplicate/missing fields, IDs/pages/paths, crop shape/population, odds types/ranges/dimensions, broken local links/images/fragments/reference links, corrupt/stale/missing edition files. CDC additionally ran a separate Rust client against the actual `validate_checkout` library and isolated archive mutations, restoring a passing baseline between cases. Reproduced outcomes:

| ID | Mutation and actual outcome | Finding and required disposition |
|---|---|---|
| F01 | Set `example.printed-odds.page=1`: Rust accepts PublicOnly; historical converter rejects invalid context | Shared Rust intake must enforce all six prescribed example-page pairs, not just page1–24. R02 |
| F02 | Change one printed null to0: Rust rejects (8-null count); historical converter accepts | One Rust intake policy for builder/validator; reject changed blank positions (including swapping a null with a number, preserving count). Retain independent exact42-cell oracle. R02 |
| F03 | `conditions=[]`: both reject; code shows same nonempty guard for `confusions` | Accepted schema permits empty arrays here; keep string/type checks and nonempty aliases/source_refs/action rule_ids. Positive tests for both empty arrays. R02 |
| F04 | Existing cross-kind related ID `icon.cost` on an icon: both reject as non-topic | Accepted `related_ids` resolves to existing IDs across inventories. Build complete known-ID set before resolving these links. Keep `rule_ids` topic-only. R02 |
| F05 | Boolean printed page/odds axis accepted by historical converter; Rust rejects Json with u32 type context | Retire obsolete converter; preserve typed Rust rejection in common intake tests. R02/R01 |

F03/F04 are over-restriction, not defects in the delivered current data. F01/F02 expose consistency/acceptance boundaries and must not be dismissed because the current file is valid. Tests must exercise the real production loader in builder and validator, not duplicate permissive fixture logic.

## Transfers and limits

V02 public routing is accepted at this revision. V09's provenance/privacy checks passed, but its full readiness criterion is deferred with the delivery. V01 stays open until R02 resolves the findings; V03–V09 defer to named Slice03 rows because current delivery requirements changed and full new-engine acceptance remains outstanding. No missing row is silently closed. S02's original prompt is immutable; this review and amendment are later authority.

Before final delivery, preserve both old owned editions in unique private scratch after checking manifests, exact inventories, symlinks and file hashes; leave unrelated files untouched. Then create Rust-generated default and peer editions and compare those with one another, not against the previous engine's bytes. Remove only the two known generated bytecode files after inventory, and the three tracked obsolete conversion/dependency files. Current source remains unchanged by CDC. All owner PDF/extracts/images stay private and ignored. No later-arc work is authorized.

## Replacement resolution · later decision

2026-12-24 · CDC independently accepted Slice03 at `e2ad4308637c5da952f38559746b950aa392e7e6`, R01–R07 reproduced. All nine S02 obligations are now dispositioned under the explicit Rust-only amendment, including F01–F05 and final full-page/crop/ownership/gate evidence. See [replacement verification](../slice03-rust-only-edition/cdc-verification.md) and current [ledger](ledger.md). This later decision leaves the earlier review, actual deferrals and superseded Python candidate intact; it does not claim that58f4b81 met the changed requirement. Sofie's separate final arc gate remains open.
