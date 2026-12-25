# CC assignment · Arc02 Slice01 expedition model

Execute `arc02-expedition-memory/slice01-expedition-model/cc-prompt.md`, initial assignment, immutable when issued. CC OpenAI Codex gpt-6-luna High owns source/index; CDC gpt-6.1-sol High owns planning/index and independent review; Sofie dispatches and independently gates the arc. Same explicitly approved two-contributor Autonomous Mode through Arc02 only. No agents/substitutions, planning edits, pushes/merges/external effects or Arc03. All tooling/helpers/tests, including temporary one-offs, must be Rust. No Python, wrappers or new dependencies.

Source: repository `.worktrees/arc02-expedition-memory`, branch `project01/arc02-expedition-memory`, clean `e2ad4308637c5da952f38559746b950aa392e7e6`. Planning: `.worktrees/planning/project01-table-companion`, opening commit containing this prompt, descendant of `460dbac3bc0e6976585577cf2118c1041769ddb7`. Confirm actual branch/HEAD/status and applicable instructions; unexpected drift blocks affected edits. Source AGENTS still names the preceding Arc01 branch; this approved assignment authorizes updating that routing. Preserve unrelated changes and all existing rules/PDF behavior.

## Read and record intake before edits

Let P be the planning project above and K be `$CODEX_HOME/skills`, with R=K/rust-guidelines/guides. Load complete stated extents, recover truncated output in bounded ranges and keep text coverage distinct from data/visual coverage.

| Class | Required extent | Purpose |
|---|---|---|
| Full | This prompt, sibling slice-plan.md/ledger.md, P/project-plan.md and project ledger, P/arc02-expedition-memory/arc-plan.md and arc ledger | Current authority, full binding schema/API, all7 rows and endpoint |
| Full | Source AGENTS/README/.gitignore/Cargo.toml, src/lib.rs/data.rs/bin/rules-tool.rs, tests/tooling.rs/validation.rs | Actual reuse points, strict serde/reference behavior, CLI and fixture-copy integration |
| Data | Source rules/data/topics.json and sources.json: every record/field, seven topic IDs and locators | Real runtime rule/source identity; no copied identifier oracle |
| Sections | P/arc01-rules/closing-report.md: Delivered result, Findings and scope reconciliation, limitations; slice03-rust-only-edition/cdc-retrospective.md full | Accepted upstream contracts, unknown/privacy limits and unique-target lesson; no stale historical commands |
| Full | K/collaboration-framework/SKILL.md, rust-guidelines/SKILL.md, project-management/guides/README.md, 04-closing-slices.md, work-verification/guides/03-row-closure.md | Workflow, self-review and proposed close |
| Sections | K/engineering-methods/guides/01-engineering-methodology.md Notes for Codex, roles/shared invariants, Two-Contributor Workflow and Autonomous Mode; 07-implementation-prompt-authoring.md Required reading and CC intake | Explicit roles and complete source-cited contract readback |
| Sections | R/11-anti-patterns.md AP01/06/09/54/55; 05-type-design.md TD03/04/05/06/07/12; 03-error-handling.md EH01/04/07/10/14; 13-documentation.md DC01/05/17/19; 12-project-structure.md PS11/12/25/29 | Passive DTO versus validated wrapper, enums/IDs, typed fallibility, docs and MSRV; apply actual numbered content, not a remembered gloss |
| Sections | R/14-cli-tools/02-argument-parsing.md CLI05/10/14/15; 03-error-handling.md CLI16/17/20/55/56; 06-testing.md CLI35/37 | Existing clap extension, diagnostic/exit/BrokenPipe behavior and real subprocess tests |
| Conditional | Actual pinned serde/thiserror APIs if a derived generic/required-nullable interaction needs confirmation; additional relevant source/guidance | Resolve before dependent work; no redesign or research slice |
| Excluded now | Owner journals/photos/PDF, personal state and real session curation | Reserved for Slice02; do not read/import/copy them or record their filenames/paths/facts |

Start a unique private `/private/tmp/seventh-arc02-slice01-cc-XXXXXX/closing-report.md`. Record actual source/planning/model identity, loaded extents and recovered gaps, required-data coverage and a concise readback connecting M01–M07 to the binding schema/API, unknown-versus-empty, conflicts/provenance, structural-only validation, no-write/privacy and gates. Do not paste source text or claim receipts prove understanding. Missing/conflicting inputs block only dependent work; coherent intake permits implementation without another approval. Reload governing contracts after context loss.

## Implementation recipe

Sibling plan's Binding format/semantics and Rust surface are binding. Do not silently choose a different wire/API/failure contract. Private helper names/layout are discretionary; explain a contract-preserving improvement on return.

1. Add `pub mod expedition` in src/lib.rs and implement src/expedition.rs in the same crate. Introduce typed SnapshotData/common Knowledge/ObservedSet/Evidence/entity DTOs matching the plan's exact required keys and enums; serde deny_unknown_fields and no silent defaults. Keep ID and printed-number roles distinct (small transparent marker types are recommended), numbers as three-digit strings. Explicit required-nullable source sha256 follows the existing deserialize_with pattern in data::Reference; missing is an error, null means unrecorded. Generic knowledge alternatives retain their own evidence. No generic Value bag, blanket optional fields or default-empty state.
2. Add private-field validated Snapshot with borrowed data()/summary(), exact-shape Serialize and counts-only Debug; no unchecked Deserialize for Snapshot. Implement the prescribed load_snapshot/parse_snapshot/validate_snapshot signatures and typed ExpeditionError variants preserving I/O/JSON/rule causes. SnapshotData is an explicitly unvalidated passive DTO input; validation is the construction boundary. Reuse crate::data::load for actual accepted topic IDs, canonicalize selected rules root, ignore .local and never follow source labels/locators as file paths. Parsing/loading/validation are read-only, no hidden persistence.
3. Validate in clear passes: schema/scalars/knowledge-state shapes; collect unique identities and accepted rules; resolve every source/card/player/placement reference (including conflict alternatives); check asserted structural relationships. Enforce observed-set coverage, metadata/ID/number/date/range rules, terrain targets/roles, duplicate asserted coordinates/undirected edge pairs and unique current physical-card ownership. Include stack completeness/top-card/group ordering and pile counts. A conflicted value is not simultaneously asserted: validate its domain/references/evidence but do not select it or apply known-value cross-record assumptions. Unknown/partial holdings, figures and piles pass. Do not run game actions, derive terrain reachability, enforce player limits, infer unseen card text or certify a formal save from a photo.
4. Extend existing clap Command with `ValidateSnapshot { snapshot: PathBuf }` required --snapshot; global --root selects the rules checkout. Delegate to the production library and print only SnapshotSummary counts/coverage, not private IDs/labels/notes. Add a small private ToolError adapter so existing ValidationError and new ExpeditionError retain diagnostic context. Use fallible stdout writes and return ExitCode; BrokenPipe is success, expected input/data errors nonzero, usage errors remain2. Retain all existing build/validate/compare interfaces. No additional binary or player commands.
5. Add docs/expedition-format.md and examples/expedition/{complete,partial}.json, entirely fictional. Document the full schema, limits/provenance and API/commands. Use invented names/dates, not owner records or known card contents. Examples must exercise actual board/fog/event attachment, two explorers, hands/stacks/shared/piles/choices; partial adds unknown figure position, partial stack/holdings, known-count unknown pile, genuine conflicting alternatives and hidden reference uncertainty. Complete emptiness and unknown emptiness must visibly differ. Wire root README/AGENTS; update AGENTS source/planning routing and retain every Rust/privacy directive. Update existing fixture-copy helpers for publicly linked docs/examples; do not weaken old tests to accommodate broken routing.
6. Add tests/expedition.rs through actual library and binary, plus necessary existing test integration. Test positive complete/partial/conflicted/empty cases and semantic Serialize→parse round trip without writing owner state. Mutate passing fixtures independently: duplicate/missing/unknown keys and versions; invalid ID/number/date/types; bad alternative count/reason/value/evidence; not-applicable misuse; unknown/cross-category refs; duplicate known ownership/coordinates/connection pairs; bad attachment/figure/group/top/count/durability. Accept separate instances with the same printed number and legitimate partial/count combinations. Prove source metadata is never opened, input/sentinel bytes unchanged, Snapshot Debug/CLI omit fixture labels, explicit-root invocation from another cwd works, and missing/malformed CLI inputs fail. No ignored/private tests or test-only parser bypass.

Guide application is deliberate: TD06 models exclusive knowledge states; TD03 separates identity from printed references; AP06/TD05 put invariants behind the validated wrapper while DTO fields remain plain unvalidated input; AP09/54 and EH guidance produce typed errors rather than panic/string errors; TD12 yields counts-only outer Debug; PS/MSRV/docs guidance retains locked1.92/native checks. Existing serde is intrinsic to this unpublished tool, so no optional-feature framework is added. No filesystem mutation, concurrency, service or new dependency is needed.

## Gates, exact paths and return

From this source root run with a private **unique Cargo target per checkout path**, never a shared target across source and archive:

```
cargo fmt --all -- --check
cargo check --offline --locked --all-targets
cargo clippy --offline --locked --all-targets -- -D warnings
cargo test --offline --locked -- --nocapture
cargo +1.92 test --offline --locked -- --nocapture
RUSTDOCFLAGS='-D warnings' cargo doc --offline --locked --no-deps
cargo run --offline --locked --bin rules-tool -- validate
cargo run --offline --locked --bin rules-tool -- validate-snapshot --snapshot examples/expedition/complete.json
cargo run --offline --locked --bin rules-tool -- validate-snapshot --snapshot examples/expedition/partial.json
```

Retain all19 Arc01 tests, add discriminating model/CLI tests and state actual denominators. Validate both examples with .local/expedition absent; no original game files needed. At exact committed candidate create a fresh git archive in private scratch, containing no expedition/.local/PDF/photos, rerun native gates and the three commands using a separate target. Check actual observed root/mode to prevent stale compile-time manifest-path evidence. Existing build/compare error/help and rules validation tests must still pass; no repeated PDF rendering is required for this additive slice. Record failed attempts and corrected reruns. No network/dependency/owner-input acquisition.

Only these11 tracked paths may change:

```
src/expedition.rs
src/lib.rs
src/bin/rules-tool.rs
tests/expedition.rs
tests/tooling.rs
tests/validation.rs
docs/expedition-format.md
examples/expedition/complete.json
examples/expedition/partial.json
AGENTS.md
README.md
```

No Cargo/dependency changes, rules data/prose changes, owner/private files or planning edits. Preserve unrelated files. Before commit self-review the full diff, each row, JSON/docs consistency, partial/error semantics, fixture originality, no raw private data/path/media and existing behavior. Stage with explicit shell array slice01_files containing exactly these11 names, inspect staged paths, then `git add -- "${slice01_files[@]}"` and `git commit --only -m "feat(expedition): add typed snapshot model and validation" -- "${slice01_files[@]}"`. No broad add/-a/history rewrite. Source writes/commits outside the default cwd require escalation with this authorized-scope justification; report genuine rejection, continue unaffected work.

Return clean exact source SHA plus unique-temp report path/SHA256 to Sofie for CDC review. Report all7 rows, intake/readback/model/revisions, exact files, command outcomes/counts/failures, self-review/privacy, artifact inventory and bubble-up including specified-versus-delivered. Use repository-relative worktree locators, generic private scratch paths and public synthetic observations; no absolute personal paths or raw private output in the report that CDC preserves. Raw logs stay private. CDC preserves the report verbatim, independently reviews and writes a separate retrospective; only after acceptance opens Slice02. Stop after this implementation and report, no real session curation yet.
