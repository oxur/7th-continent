# CDC independent acceptance · Slice 03

2026-12-24 · CDC OpenAI Codex gpt-6.1-sol High. **Accepted7/7 rows** at clean source `e2ad4308637c5da952f38559746b950aa392e7e6`, branch `project01/arc01-rules`, parent `58f4b81`. Planning intake `77a8ed3cbba44d3bbb7e0706af2e2609bbf343c1`. CC implemented; CDC made no source edits. No corrective assignment was necessary. Arc composition is separately recorded; Sofie's independent A07 gate remains open.

## Attribution and inspected scope

Preserved CC's report verbatim from `/private/tmp/seventh-slice03-cc-181P08/closing-report.md` as sibling `closing-report.md`, SHA256 `e286e4d59cd5ad154bfb8f2da84b2580af6bffa2352beeaf411c3a33394bde98`. Its proposed findings are attributed to CC, not adopted without review. Sofie's reported checks corroborate but do not replace CDC reproduction.

Inspected all18 changed paths: Cargo manifest/entire lockfile; lib/data/edition/build/pdf/binary source; both integration test files; AGENTS and four other changed documentation files; three obsolete file deletions. Recovered truncated combined source reads separately. Five accepted JSON files and all seven topic files are byte-identical to Slice01 `4f32198`; crops.json, quick reference and icon prose are byte-identical to Slice02. Production data is loaded at runtime; build and validate use the same loader. Typed I/O/JSON causes remain preserved. No unsafe/external renderer/process wrapper in product source; subprocess tests invoke the actual Rust binary.

AGENTS explicitly covers Rust-only tooling, helpers, build/conversion, validation/tests and one-offs, preferring crates and implementing missing functionality in Rust. Its negative textual Python mention is the authorized prohibition. No tracked PDF, PNG, bytecode, retired script or requirements file remains. Known bytecode cache is absent from source; .local defaults/peers are ignored. No Python command was executed in this review.

## Reproduced gates and harness history

Private review scratch `/private/tmp/seventh-cdc-s03-sCt0SU` contains exact archives, isolated Cargo targets, Rust-only inspection clients and logs. No generated source-book material is in planning. Successful native runs each had3 library tests+4 binary integration tests+11 validation tests+1 doctest=19; zero failures/ignored tests. The thin binary has0 unit tests, covered by subprocess integration tests.

| Actual setup | Reproduced verifier | Result/evidence |
|---|---|---|
| Exact archive `checkout`, initially no PDF/.local | Current1.100.1 fmt/check(all targets)/clippy(-D warnings)/tests/rustdoc(-D warnings), offline+locked; real release validate |19 tests, PublicOnly,164 links; `public-gates.log` |
| Separate exact archive `clean-msrv`, no PDF/.local | Rust1.92 tests and actual validate, offline+locked, unique `target-clean-msrv` |19 tests, actual checkout and binary both PublicOnly/164 links; `clean-msrv-isolated.log` |
| Actual populated source | Rust1.92 tests/release validate/default-peer comparison/legacy comparison, offline+locked, unique initial `target-msrv` |19 tests, ValidatedLocal/726 links; both comparisons116/116; `populated-msrv.log` |
| Actual populated source | Current fmt/check(all targets)/clippy(-D warnings)/tests/rustdoc(-D warnings), offline+locked, unique `target-source-current`; exact binary with explicit source root |19 tests, actual checkout and binary both ValidatedLocal/726 links; `source-current-isolated.log` |
| Exact archive `checkout` then populated by CDC | Two real release Rust builds from pinned owner PDF, compare, validate and source-default comparison |Both24-page builds zero warnings; two peer outputs and source/archive outputs identical116/116;19 populated tests; `real-builds.log` |

Commands are the issued native gates and real build/compare/validate commands, with CARGO_TARGET_DIR directed to scratch and explicit root when invoking the previously built exact binary. Production PDF identity was never bypassed. The new manifest is `5ac05495217e4db58610de3804d2d67c7ce01c0afefd88dec515eac43ad7409f`. Default and peer remain populated at the actual source checkout. No sysctl timing wrapper was used by CDC; CC's nonzero wrapper outcome is retained in its report, while independent direct builds succeeded.

**Reviewer harness correction:** sharing a Cargo target across identical copied checkouts reused test binaries containing the earlier compile-time CARGO_MANIFEST_DIR. An initially named clean-MSRV run's CLI correctly saw PublicOnly, but its actual-checkout test saw the earlier populated root. CDC rejected that matrix evidence, retained its logs, and reran clean 1.92 and actual-source current gates with distinct targets, obtaining the explicit modes above. Earlier `clean-msrv.log`, `archive-msrv.log` and `source-current.log` are not the authoritative checkout-specific matrix. This was not a source defect. The independent Rust inspection client also first selected the sha2 0.11 rlib and failed to compile its LowerHex formatting; changing its private hash formatting to iterate bytes resolved the harness error. Production code was not repaired by CDC.

## Independent controls and source comparison

A separately written Rust client linked the actual production library and used isolated public fixture trees. Twenty additional mutations were rejected by **both** validate and build intake: six example IDs moved to page2; each of eight printed blanks replaced by0; one null/number swap preserving the null count; empty conditions/confusions entries; an unresolved cross-kind ID; boolean printed page and odds axis. A valid combination of empty optional arrays and rule/icon/action/odds related IDs passed validation and reached expected missing-PDF I/O in build, proving common intake accepted it. Each invalid mutation restored a passing baseline; no output was created. Native tests independently exercised the retained JSON/path/link/fragment/manifest controls and real binary missing/wrong input, existing/dangling/outside destination and symlinked-local refusal with preserved sentinels.

CDC's independent digest/inventory traversal verified both old trees and both actual new trees:116 regular files each, no symlinks/extras,6 correct current input hashes and115 output hashes. Legacy pair manifests still hash `b69ec6ba88bd70bd1e4d27d63679a495c9fc368313aa3ce83806b7c38ed7c47b` under `/private/tmp/seventh-legacy-custody-jLt8xS`. Production compare independently reported116/116 for that relocated pair. Two preserved bytecode hashes match CC's receipts (`71a7ff83…` and `3fc3e5e9…`). The custody helper/log were read; verified whole-tree rename, no copy/delete fallback. Original PDF remains SHA256 `4f7f252f3b13e221c2172daef4f4c3228ec80a68dd751875b499852b86c3fd36`. Source status remains clean. Historical pre-transfer events are attributable to CC's receipt; CDC independently verifies retained bytes/identities now, not a claim to have observed the rename live.

A separate Rust PNG decoder fully decoded87/87 generated frames, checked all24 full-page dimensions892×1262 and24/24 nonempty fenced extractions. Manifest checks alone were not treated as visual acceptance. CDC inspected all12 paired full-page sheets and all11 paired crop sheets with their complete slot mapping:24 pages and63 IDs. Original low-resolution embedded glyphs remain limited by the book; no reconstruction was introduced. Checked p6 plus, readable brown actions, p13 odds/halves/overlays, p19 movement arrows/back link, p24 actual stairs/mandatory/locked frames, and all six examples. No missing/replaced glyph or incorrect crop boundary was found. The decorative/unreadable p7 fragment stays unknown. Source-page witnesses were previously checked against the pinned PDF; metadata/locations are unchanged. This is visual correspondence, not cross-engine byte equality.

Independently audited actual locked Cargo metadata:151 packages,0 native links declarations,0 cc/cmake/Python wrapper/PDFium/MuPDF crates,17 custom build scripts, license declarations on every third-party package. Inspected build-script text for prohibited runtime/native converter invocations; none found. Direct PDF/CLI licenses and MSRVs agree with pinned crates. CC narrative says16 scripts; its raw graph list and CDC audit contain17. This is a corrected report denominator, not a product defect. Rust1.92 compilation/testing and current compilation/testing passed offline.

## Findings disposition and limits

F01 exact six example-page constraints: reproduced fixed. F02 exact8-position blank mask including count-preserving swap: reproduced fixed, separate42-cell oracle retained. F03 schema-valid empty optional arrays: reproduced fixed; invalid empty entries still fail. F04 complete cross-inventory related-ID universe: reproduced fixed; unknown IDs still fail and rule_ids remain topic-only. F05 typed boolean rejection: reproduced retained in the sole Rust intake; obsolete converter removed. All S02 obligations re-entered and are closed through R01–R07; no old Python candidate is retrospectively accepted.

No essential source finding remains. This accepts only the pinned24-page edition and existing reference contracts, with cached Cargo dependencies required for offline operation. Extraction can mix columns/omit symbols; rendered pages and physical card text remain necessary. The grouped high-resolution page buffer is68MiB, not total process memory: CC observed roughly1.4–2.2GiB peak process footprint from renderer/cache work. CDC observed successful full builds but did not independently measure peak memory. No cross-platform execution or other book edition is claimed. No later-arc work was started.

## Evidence receipts

Private scratch filenames below contain logs/helper observations, not tracked source-book payloads. Artifact placement follows the issued private-temp override; no slice artifacts directory is needed. CC report remains exact. SHA256:

| File under review scratch | Digest |
|---|---|
| public-gates.log |5e7618ae26910f856d6275eed9dc4017362f1fad2680d43521a70d4ad29ac291 |
| clean-msrv-isolated.log |c2c1164973ec6f570a5887fe9ef98b3d1f274e396b55b220697b4982787ef440 |
| populated-msrv.log |b6014053528cb7e5d206e292f91e3a9e827ab3bf7f21de3ede39b8a2f269fbe0 |
| source-current-isolated.log |ecd59f115ee6fea350c0c257ce52514ab88163c9b5a8a47d9d8bff3048127a92 |
| real-builds.log |b89ff1d7d917f27c365c4ce37b5bacb73e808557188cf7ba927c50759e486875 |
| independent.log |fad0fb5bdf1b36520b17b5b9d188e8580070ebaff0071070f2aee676bdc0b0b0 |
| images.log |947a98464ad41bf079d6c24dabdc25a68c7f95adec346f1b1d30d28d73be9e6d |
| graph.log |933f13266d46d311c6574abdad7ec62f02c8cdf18e6a02d9fe4c7f0ab80a0a20 |

All7 ledger rows have reproduced evidence above; [retrospective](cdc-retrospective.md) records lessons. Return planning ownership to Sofie after the close packet commit for her independent arc verdict/project update. No source mutation, push, merge or publication by CDC.
