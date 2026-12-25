# Arc03 Slice03 CC closing report

## Intake before implementation

Planning 7940257ec9849506ce67922aa8b92325e0cc3b8e and source
9450ecbcccca0d4ab280bc392182bec6175e6a80 on
project01/arc03-table-assistant were checked. Source was clean. The immutable
prompt, sibling plan/ledger, project and Arc03 plans/ledgers, Slice02 CDC
verification/retrospective, source instructions, README, query guide,
expedition format, movement topic and query/CLI modules were read. Core
expedition definitions and validation, history selection and write APIs,
and relevant production test helpers were inspected. The two fictional
snapshots' complete board, player, card and source projections and movement
topic source rows were inspected separately. The 133-file private inventory
matched the accepted preceding slice. Actual custody is recorded privately.

The collaboration-framework and Rust entrypoints and project-management
wayfinder were loaded. Previously completed role/Autonomous/closure and Rust
TD05/06, EH04/22, DC05/08 and CLI05/26/27/35/37/55/56 coverage is retained from
the preceding unchanged assignment. The prompt-authoring intake and readiness
sections and new performance PF01/05/23 sections were loaded for this slice.
The initially truncated combined guide output was recovered in bounded reads
for the required sections. No planning writes or new dependency are authorized.

## Contract readback

- M01 — Preserve Board's placement, connection and figure coverage and all
  position/attachment alternatives, with card and player references scoped to
  the selected snapshot. A known-position grid is bounded to 80x24 with i64
  extent arithmetic. Sparse or extreme coordinates use a full coordinate
  list. Unknown/conflicted records remain listed. Sources are metadata.
  Sources: slice API/map contract and expedition Placement/Board validation.
- M02 — Resolve origin first, then target, with explicit placement and card IDs
  preceding exact three-digit number matches. Duplicate/conflicted matches
  require an ID. Shared origin needs complete figures and a known common
  terrain for every player. BFS follows explicit undirected terrain connections
  only. An open alternate wins; negative conclusions require complete
  placements and connections. Preserve blocked witnesses and edge evidence.
  Sources: slice Selection and graph behavior, Connection validation,
  movement topic p.19.
- M03 — Reuse validated ExpeditionContext and selected-time facts. Preserve
  schema1 and omit new optional candidate data for old kinds. Public commands
  reject selectors before loading; validate target/from syntax first.
  Never open a source locator. Sources: Slice02 accepted context, slice typed
  replies and CLI selection contract.
- M04 — Human text must distinguish observation, inference and convention,
  use natural labels and show each repeated unknown pile reason once.
  Literalize supplied text and leave JSON unchanged. Test all seven commands
  on clean and populated roots and exercise negative controls. Sources:
  Slice02 F01, slice Human map and practical text.
- M05 — Run all offline native gates on source and exact fresh archive with
  distinct targets. Build actual source-local and archive release binaries.
  Use an untracked Rust process timer with one discarded warm-up and ten
  successful text launches per command/root. Report median/range and machine
  context without a cold-cache claim. Preserve all private hashes, and test
  create/append/reload only in scratch. Sources: slice Gates and return,
  PF01/05/23, history APIs.
- M06 — Limit changes to the nine named paths, retain previous checks, inspect
  all rows and diff, commit those exact paths and return separate sanitized
  and private receipts. CDC reviews independently and Sofie owns the arc
  gate. Sources: slice ledger, immutable assignment and Arc03 authority.

## Intake qualification

The combined source read truncated a short part of query.rs. Its unchanged
shared answer definitions had been read in the preceding slice. The original
revision's lines 105–235 were recovered in a bounded read after implementation
and commit. This recovery is late and is recorded here as such. The prior
snapshot-validation test helpers were also rechecked after commit. No source
changes resulted from either read.

## Proposed close

Source 624ce1070bd96a4b66722674b61ede3eabee1057 is clean on
project01/arc03-table-assistant. Commit
`feat(seventh): map recorded terrain and check routes` contains exactly the
nine authorized paths.

- src/query/map.rs
- src/query.rs
- src/query/expedition.rs
- src/bin/seventh.rs
- tests/map_queries.rs
- tests/expedition_queries.rs
- docs/seventh.md
- README.md
- AGENTS.md

### M01 · proposed done

Map returns the selected Board unchanged, with only placement cards and
figure-referenced players. Source metadata is scoped to projected evidence,
including alternatives. The human map has a labelled grid and complete
legend for compact coordinates. The 80-column and 24-row bounds use i64
extents before allocation. Sparse or extreme geometry falls back to a list.
Unknown and conflicted positions stay explicit, as do attachments, figures
and separate open or blocked connections. Tests exercise extreme values,
uncertain positions and source filtering.

### M02 · proposed done

Routes resolve the origin first, then the target. Shared origin requires a
complete, nonempty, all-player figure set at one known terrain. Explicit
origins make no figure-location assertion. Stable BFS uses only validated
terrain connections. An open alternate wins. A negative verdict requires
complete placements and connections. Otherwise the answer stays insufficient.
The all-edge witness retains its blocked subset and evidence. Tests cover
zero-step, distant edges, adjacent nonedges, blocked paths, partial coverage,
split or uncertain figures and non-terrain targets. Human output qualifies
inferred connections and points to the printed movement action.

### M03 · proposed done

The accepted context supplies the selected snapshot and cached checked
movement references. New boxed answers and optional placement candidates
preserve earlier JSON shapes. ID priority, duplicate and conflicted numbers,
source closure and time isolation were tested. Alternative-only figure
evidence is retained for an unresolved origin. Input syntax is checked before
opening the root or history. Private Debug and errors remain redacted.

### M04 · proposed done

All seven commands were walked in text and JSON on clean and populated
roots. Scratch history creation, append, reload and queries passed. Existing
public and expedition JSON outputs matched the preceding release on the
canonical queries. Human pile and orientation labels use ordinary words.
Repeated unknown pile reasons appear once in a literal-safe legend, with
distinct reasons retained. The focused regression verifies unchanged JSON.

### M05 · proposed done

Source and fresh exact archive passed all offline native gates on separate
targets, including current and Rust 1.92 tests. Each of the four test runs
passed 64 tests with zero failures or ignored tests, including all 55 prior
checks. The source-local release was built at
`target/local-arc03/release/seventh`. The archive release was also built.
Maintenance validated public and populated roots and both fictional snapshots.
All 133 private file hashes matched before and after. Separate private
readback compared selected, earlier and standalone maps and routes against
their own records and an independent edge closure. Fourteen additional
negative, isolation and help controls passed.

The untracked Rust timer used one discarded warm-up and ten successful new
release processes per command per root. It captured stdout and checked empty
stderr and successful exit. The measurements include process startup and normal
OS caching. They do not establish flushed-cache performance or a latency
threshold. The machine was macOS 15.7.9 arm64 with rustc 1.100.1 and Cargo
1.100.1. Values below are milliseconds.

| Root | Command | n | Median | Min | Max |
|---|---|---:|---:|---:|---:|
| clean | rules movement | 10 | 2.424 | 2.359 | 2.544 |
| clean | icon mandatory | 10 | 2.526 | 2.372 | 2.967 |
| clean | card 007 | 10 | 2.345 | 2.243 | 2.783 |
| clean | state | 10 | 2.194 | 2.119 | 2.441 |
| clean | map | 10 | 2.705 | 2.353 | 3.037 |
| clean | reachable 007 | 10 | 2.483 | 2.196 | 3.393 |
| clean | odds 3/2 | 10 | 2.498 | 2.336 | 2.622 |
| populated | rules movement | 10 | 2.605 | 2.475 | 2.806 |
| populated | icon mandatory | 10 | 2.547 | 2.358 | 2.751 |
| populated | card 007 | 10 | 4.440 | 3.918 | 4.819 |
| populated | state | 10 | 4.185 | 3.704 | 4.590 |
| populated | map | 10 | 4.634 | 3.833 | 5.324 |
| populated | reachable 007 | 10 | 4.323 | 4.034 | 4.716 |
| populated | odds 3/2 | 10 | 2.832 | 2.655 | 3.140 |

### M06 · proposed done

The source commit and exact archive are verified. All six rows remain proposed
until CDC independently reviews them. Separate private evidence retains actual
custody and outputs. Sofie owns the final arc composition gate.

## Checks and development limits

Both checkouts ran `cargo fmt --all -- --check`,
`cargo check --offline --locked --all-targets`,
`cargo clippy --offline --locked --all-targets -- -D warnings`,
`cargo test --offline --locked`, `cargo +1.92 test --offline --locked`,
`RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked --no-deps`, and
`cargo build --offline --locked --bins`. Release builds and source diff
whitespace checks passed. No PDF rebuild or dependency change occurred.

Development failures remain recorded in private receipts. An initial compile
needed the redaction macro's fully qualified formatting path and the error
import. A fictional test accidentally placed two cards at one coordinate.
Its fixture was corrected. Clippy requested a collapsed conditional.
A later broad text replacement inserted rendering code into source collection.
The unintended insertion was removed and all gates rerun. Scratch edit helpers
also rejected an unmatched replacement before writing. These were development
failures and did not change the committed contract.

## Specified and delivered

The implementation uses only the nine named files and retains the accepted
storage, public data and dependencies. Route evidence includes the selected
board and figure alternatives. New graph tests exercise the production API and
binary. Existing expedition test changes cover only the transferred human
label and repeated-reason finding. The bounded grid can fall back when its
token alphabet is exhausted. No map geometry is used to infer an edge or
permission to act.

The result is ready for independent slice review. The arc composition and
project acceptance decisions remain with their designated owners.
