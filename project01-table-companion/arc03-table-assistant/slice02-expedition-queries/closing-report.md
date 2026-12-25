# Arc03 Slice02 CC closing report

## Intake before implementation

The immutable prompt, binding Slice02 plan/ledger, current project and arc
plans/ledgers, and Slice01 corrective verification and final retrospective were
read in full. Planning is 33997ea08f876367a2eb930ded280d5a14146964.
Source is clean e8905491a07e1c5d9f86f8ec190d1c16b987ee7f on
project01/arc03-table-assistant. AGENTS, README, seventh guide, query module
and binary were read. The expedition DTOs and validation/load boundary,
history selection, snapshot access and report overview/prior dedup sections
were read. The relevant fixture helpers and both complete fictional JSON
records, including their relations and evidence, were inspected. The runtime
source ID and seven topic IDs were checked against the actual public data.
Private inventory was pinned read-only. Actual custody and outputs are kept
in separate private evidence.

The collaboration/Rust entrypoints, project-management wayfinder and
prompt-authoring intake sections were loaded in the preceding correction.
Their unchanged relevant contracts were retained. Rust TD-05/06,
EH-04/22, DC-05/08 and CLI-05/26/27/35/37/55/56 were recovered in full in
bounded reads before this implementation. The initial Slice01 late-read
failure remains historical. No new dependency, private write, map/route
work, release measurement or planning edit is authorized.

## Contract readback

- E01 — The binding Selection API and history::select require validating the
  public root first, then the chosen input. A missing default without a
  checkpoint is unknown. A missing requested checkpoint, malformed file or
  unsafe input fails visibly. Selectors on public commands and malformed
  selector combinations fail as usage before opening inputs. Snapshot input
  never consults history. Sources: Slice02 Selection and API, history.rs
  load_history/select, expedition.rs load_snapshot.
- E02 — SnapshotData is a time-bounded record. Project current figures,
  holdings, decisions, six piles and their actual knowledge states. Use
  history::render_report's prior-prefix, first-unresolved-ID behavior for
  historical questions, with each earlier snapshot's own cards and sources.
  Standalone input cannot establish earlier history. Sources: expedition.rs
  Knowledge/ObservedSet/SnapshotData, history.rs render_report/overview.
- E03 — A local card ID selects one recorded identity. Exactly three ASCII
  digits match printed-number knowledge, and normalized titles match title
  knowledge. Alternatives stay conflicted, duplicate physical IDs stay
  ambiguous. Only current typed Decision.number_refs supply reference roles.
  A reference does not identify an unseen card or a variant. Sources:
  expedition.rs Card/Decision/NumberRef, Slice02 card resolution.
- E04 — Keep schema1 and existing public shapes. New typed locations and
  observations preserve evidence and source namespaces. Filter registries to
  actual projected references, including alternatives. The book citations
  describe context only. Literalize user text in the human view and retain
  original values in JSON. No locator is opened. Sources: binding typed
  replies, history.rs literal/brief_knowledge and expedition.rs Evidence.
- E05 — Existing validators remain authoritative. Only the seven named
  source/doc/test paths change. Read-only queries must never write history,
  inspect hidden decks or hash images. Run current/MSRV offline native
  gates, explicit archive and populated checks and unchanged private hashes.
  Sources: AGENTS, Slice02 gates, prior accepted custody and ledger.
- E06 — Record this readback before edits, preserve initial evidence and
  return all six rows as proposed only. CDC owns independent disposition and
  retrospective. Source revision, exact named files and separate private
  receipts make the result reproducible.

## Proposed close

Source 9450ecbcccca0d4ab280bc392182bec6175e6a80 is clean on
project01/arc03-table-assistant. Commit
`feat(seventh): query checkpoint state and observed cards` contains exactly
the eight named paths below. The eighth is the narrow, explicitly authorized
compatibility change recorded in the current plan and ledger. CDC has not
independently accepted this slice.

- src/query/expedition.rs
- src/query.rs
- src/bin/seventh.rs
- tests/expedition_queries.rs
- tests/queries.rs
- docs/seventh.md
- README.md
- AGENTS.md

### E01 · proposed done

The context validates public data before loading the selected input. Default
absence returns unknown without creating a directory. An explicit missing
input or requested checkpoint fails, as does malformed or unsafe input.
History selection retains only the preceding prefix. Standalone input never
consults history. Global selector conflicts and selectors on public commands
fail before input loading. The production binary and API tests cover these
paths, including another working directory and symlink rejection.

### E02 · proposed done

The state projection preserves the selected figures, terrain identities,
players, shared material, six separate piles, decisions, relevant cards and
their evidence. It keeps earlier unresolved observations in the first-seen
prior namespace, with their own cards and sources. Standalone text discloses
the absence of earlier history. Current conventions remain labelled as such.
Fictional evolving records and separate private readback verified selection,
prior deduplication and scoped provenance. Text retains uncertainty and
collection coverage.

### E03 · proposed done

Local ID, exact three-digit number and normalized title resolution use the
selected card registry. Conflicted fields remain conflicted and duplicate
physical IDs remain ambiguous. Typed current number references retain their
roles without identifying unseen cards. Tests cover zeros, variant ambiguity,
conflicted matches, unsupported and reference-only numbers, locations and
unknown ownership. Private readback checked physical ID results against the
selected records.

### E04 · proposed done

Schema 1 retains the six-field envelope and old public answer shapes.
Observational sources remain separate from book context and are filtered
against the appropriate checkpoint. Text literalizes supplied strings and
JSON preserves values. Outer Debug and private error displays are redacted
while error causes remain available. Candidate observations are omitted for
old kinds. Typed snapshot and history I/O failures keep distinct causes.

### E05 · proposed done

Both the source checkout and a fresh exact archive passed offline locked fmt,
check, Clippy, current and Rust 1.92 tests, warning-denied rustdoc and binary
builds. Each test run passed 55 tests including the prior 49, with zero
failures or ignored tests. Public and populated maintenance validation
passed, as did both fictional snapshot validations. Twelve public text/JSON
outputs matched the pre-change binary byte for byte. The fresh archive also
passed default, latest, named and standalone text/JSON checks using a scratch
history created and appended by maintenance. Private readback and all 133
inventory hashes passed unchanged. No PDF build, timing campaign, private
write or dependency change was made.

### E06 · proposed done

The intake and E01–E06 readback preceded source edits. The named-path commit
and fresh archive were checked after implementation. Separate private
evidence contains custody, actual outputs and verification receipts. Source
self-review checked selection boundaries, provenance, literalization,
compatibility and the authorized one-line old-test adaptation. All six rows
await independent CDC disposition.

## Checks and development limits

Both checkout runs used `cargo fmt --all -- --check`,
`cargo check --offline --locked --all-targets`,
`cargo clippy --offline --locked --all-targets -- -D warnings`,
`cargo test --offline --locked`,
`cargo +1.92 test --offline --locked`,
`RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked --no-deps` and
`cargo build --offline --locked --bins`. Source diff whitespace checks
passed. The archive used its own target directory.

An initial scratch compile confirmed the exhaustive-match compatibility
failure. The authorized rejecting arm resolves it without changing existing
assertions. Initial development Clippy findings on enum size and type
complexity were resolved by boxing the new answer variants and naming the
private selection tuple. An initial synthetic expectation overlooked a
conflicted match; the corrected test preserves both alternatives. A draft
patch failed to apply without changing source. A subsequent self-review
separated snapshot and history I/O error classification and added a test.
The full gates passed after these corrections.

## Specified and delivered

The new card observation includes an optional, omitted-when-empty typed
reference list for ambiguous candidates, preserving number roles when the
envelope has no answer. The new answer variants are boxed to avoid a large
enum. No existing schema, model, history, maintenance or public data changed.
The sole old-test change is the authorized rejecting match arm. The scope
ends at state and card queries. Map, route and release measurement remain
outside this slice.
