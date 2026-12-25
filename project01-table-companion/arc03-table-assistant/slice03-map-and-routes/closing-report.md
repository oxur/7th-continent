# Arc03 Slice03 Correction01 · CC closing report

## Corrective intake before source edits

Planning a6391d65e0c8c1dc2002ee2e73006c55254158e4 and clean source 624ce1070bd96a4b66722674b61ede3eabee1057 on the assigned branch were verified. The correction prompt digest is 712afe7f9b459edc13be3f29712138be51e75022a14e3ca92e4adb303491cf65.

The correction, current sibling plan/ledger/CDC verification, source AGENTS, complete map module and map tests were read. The original report's intake qualification was read. Current query.rs lines 105–235 and the render_text dispatch were recovered in bounded reads together with their answer/candidate dependencies. The current expedition selected/selection, evidence-source, literal and evidence helpers and expedition test root/example/fixture/parse/known/unknown/conflict helpers and both specified validation tests were read in bounded chunks. Parent arc authority/shared contract and original assignment gates/privacy were read. Original framework and Rust role/Autonomous/closure and TD05/06, EH04/22, DC05/08, CLI05/26/27/35/37/55/56 and PF01/05/23 coverage is retained from the prior assignment. Skill guide modification times were checked against the prior report and no changed guide files were found. No new source edits preceded this corrective readback.

F01 — The binding slice Selection and graph behavior says explicit --from selects terrain without asserting figure locations. map.rs reachable resolves origin first and records explicit placement evidence, while shared mode validates all figures. The typed origin_mode, nullable endpoints and already_here path already carry the distinction. render_route currently ignores mode, so an explicit zero-step query can falsely say the figures are there. Qualify all explicit results and evidence, distinguish a failed origin with target unchecked from a failed target, and reserve a figure-location claim for a verified shared origin. Preserve typed JSON, graph traversal, source scoping and old assertions. Sources include map.rs OriginMode/RouteResult/RouteAnswer, reachable and render_route, and the sibling plan and CDC F01.

F02 — The original report explicitly records late query.rs and validation-helper recovery after implementation/commit. That historical sequence remains qualified, with its development failures preserved. The current required definitions, helpers and tests have now been read before this correction's edits. This establishes timely corrective intake only. Sources include the original Intake qualification and CDC F02. Only map.rs rendering and map_queries.rs regressions may change. Preserve all previous graph, selection, provenance, privacy and release gates, and keep private inputs read-only. CDC independently reviews; no acceptance is claimed here.

## Corrective implementation and proposed disposition

Clean source 47eb43ab24cc16b59d3ea9431a0f67ba87567afc on the assigned branch.
The commit changes only src/query/map.rs and tests/map_queries.rs. The
renderer identifies an explicit starting point, describes zero steps without
asserting a figure location, and labels its placement evidence accordingly.
Shared already-here refers to the recorded figures. A failed origin says the
target was not checked, while a failed target is named as such. No resolver,
graph, source projection, storage or JSON changes were made.

- M01, M03 and M05 remain the previously independently retained rows.
- M02 and M04 are proposed done for F01. A rejecting regression first failed
  on the old explicit zero-step claim. The new test exercises the production
  API and binary with both fictional figures elsewhere, shared zero-step,
  explicit positive, missing and non-terrain endpoints, evidence literalization,
  input immutability and JSON equality between API and CLI.
- M06 is proposed done for F02 as a timely corrective intake and readback.
  The original late recovery remains a historical qualification. Independent
  disposition and the final retrospective remain with CDC. Sofie retains A08.

## Gates and scope

The source and fresh exact archive each passed locked offline formatting,
all-target check, warning-denied Clippy, current and Rust 1.92 tests,
warning-denied rustdoc and binary builds. Each of the four test runs passed
65 tests with zero failures or ignored tests, retaining the prior 64.
The source-local release and archive releases were built on distinct targets.
The source release is usable at target/local-arc03/release/seventh.

All seven commands were walked in text and JSON on clean and populated roots.
The 14 JSON outputs matched the previous revision byte for byte. Explicit and
shared zero-step JSON also matched the previous revision. The unchanged
resolver and projection boundaries were verified by the two-file diff.
The existing independent private graph walker passed five map projections
and 35 terrain pairs, including witness and source checks. Current and earlier
explicit zero-step text was checked privately. All 133 original file hashes
matched before and after. Public and populated maintenance validation,
fictional snapshot validation, scratch history create/append/reload and queries
passed. No owner inputs, edition or private reports were modified.

The first targeted test deliberately failed on the old wording. The first
source-local release build was denied a build lock by the sandbox and passed
when retried with the authorized write permission. A walkthrough started before
the archive release finished and was rerun successfully after it completed.
These attempts are retained in the private receipt. The original assignment's
development failures also remain historical, including the import/formatting
compile errors, duplicate fictional coordinate, Clippy conditional, misplaced
replacement and rejected unmatched scratch replacement. Its original report
remains unchanged.

## Process timing

The existing untracked Rust timer used one discarded warm-up and ten successful
new text processes per command per root. It captured stdout and checked empty
stderr and successful exit. Times include startup, rendering and capture under
normal OS caching. No flushed-cache result or latency threshold is claimed.
Host macOS 15.7.9 arm64, rustc and Cargo 1.100.1, MSRV rustc 1.92.0.

```text
clean | rules movement | n=10 | median=2.462 ms | min=2.279 ms | max=2.568 ms
clean | icon mandatory | n=10 | median=2.602 ms | min=2.466 ms | max=2.995 ms
clean | card 007 | n=10 | median=2.403 ms | min=2.244 ms | max=2.602 ms
clean | state | n=10 | median=2.404 ms | min=2.311 ms | max=2.597 ms
clean | map | n=10 | median=2.398 ms | min=2.173 ms | max=2.763 ms
clean | reachable 007 | n=10 | median=2.621 ms | min=2.335 ms | max=2.902 ms
clean | odds 3/2 | n=10 | median=2.613 ms | min=2.463 ms | max=4.741 ms
populated | rules movement | n=10 | median=2.523 ms | min=2.375 ms | max=2.711 ms
populated | icon mandatory | n=10 | median=2.694 ms | min=2.533 ms | max=3.098 ms
populated | card 007 | n=10 | median=4.123 ms | min=3.986 ms | max=4.634 ms
populated | state | n=10 | median=4.289 ms | min=4.042 ms | max=4.750 ms
populated | map | n=10 | median=4.215 ms | min=4.129 ms | max=4.353 ms
populated | reachable 007 | n=10 | median=4.248 ms | min=3.890 ms | max=4.749 ms
populated | odds 3/2 | n=10 | median=2.629 ms | min=2.331 ms | max=3.255 ms
```

## Handoff

The requested two-file correction and gates are delivered. No new dependency,
Python, planning edit, remote action, merge, publication or later work occurred.
The original report and private inputs were preserved. This is a CC proposal
for independent review, with actual inputs, paths, output and custody recorded
separately.
