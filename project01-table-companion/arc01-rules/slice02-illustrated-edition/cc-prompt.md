# CC assignment · Slice 02 illustrated edition

Implement `project01-table-companion / arc01-rules / slice02-illustrated-edition`, initial assignment. Current assignment: `arc01-rules/slice02-illustrated-edition/cc-prompt.md`; check the sibling plan. Return to CDC through Sofie. This prompt is immutable once issued.

CC is OpenAI Codex `gpt-6-luna` High; CDC `gpt-6.1-sol` High independently reviews; Sofie dispatches and independently gates arc composition. Preserve requested versus reported identity. Duncan authorized Autonomous Mode through Arc 01 only. No substitutions, agents, network, push, merge, publication or later-arc work. CC owns source mutation/index; CDC owns planning mutation/index. No planning edits by CC. No player CLI, campaign state, service, odds calculator or game automation.

## Baseline and intake

Source `/Users/oubiwann/lab/oxur/7th-continent/.worktrees/arc01-rules`, branch `project01/arc01-rules`, clean `4f3219807e338ddee16dcd9fc2992cfa813fc378`. Revalidate branch/HEAD/status, applicable instructions and protected changes. Slice 01 is independently accepted, with 7 topic IDs, 36 semantic icons, 21 action pictures and five schema-1 JSON files. Preserve its rule meanings, IDs, limits, probabilities, unknowns and physical-card authority. Planning is the opening commit containing this prompt, descending from `729236d1bc4a865b588a90ae5010646739bcdcd7`; record actual HEAD. Unexpected drift blocks affected edits.

Let `P=/Users/oubiwann/lab/oxur/7th-continent/.worktrees/planning/project01-table-companion`, `K=/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills`, `R=K/rust-guidelines/guides`. Required reads are complete at their stated extent, including tables/code/notes. Recover truncation in bounded ranges. Text receipts, structured coverage and visual inspection are separate evidence.

| Category | Exact input/extent | Why |
|---|---|---|
| Required-full | This prompt, sibling `slice-plan.md` and `ledger.md`; `P/project-plan.md`, project ledger, `P/arc01-rules/arc-plan.md` and arc ledger | Binding design, every row, endpoint and arc composition. The plan's Binding design contains exact schemas/failure behavior; do not redesign them silently. |
| Required-full | Source AGENTS, README, `.gitignore`, `rules/README.md`, `rules/data/README.md`, quick reference and icon key | Actual routing, privacy, accepted behavior and integration sites. |
| Required-data | All five accepted JSON files, every record/field/reference; Slice 01 final report's Reusable visual witnesses table (21 IDs/pages/bounds) and Page coverage | Derive complete crop population, preserve contracts and reuse already inspected locations. Do not infer completeness from a chosen output list. |
| Required-section | `P/arc01-rules/slice01-table-reference/cdc-verification.md`: Attempt 2 and Attempt 3 acceptance; `cdc-retrospective.md` entire document; final attributed report in `closing-report.md`: Visual sweep, Page coverage and Reusable visual witnesses | Accepted revision/evidence, unreadable exclusions, actionable lessons and tested crop inputs. Prior reports remain historical, not current instructions. |
| Required-full | `K/collaboration-framework/SKILL.md`, `K/rust-guidelines/SKILL.md`, `K/project-management/guides/README.md`, `K/project-management/guides/04-closing-slices.md`, `K/work-verification/guides/03-row-closure.md` | Framework, arc scope, self-review and proposed close. |
| Required-section | `K/engineering-methods/guides/01-engineering-methodology.md`: Notes for Codex through Two-Contributor Workflow and Autonomous Mode; `07-implementation-prompt-authoring.md`: Required reading and CC intake | Roles/ownership and complete intake/readback. |
| Required-section | `R/11-anti-patterns.md`: AP-01/02/06/09/25/33/54/55/65/67 and Critical Reminders; `01-core-idioms.md`: ID-08/13/18/30/39/44; `03-error-handling.md`: EH-01/04/07/10/14; `05-type-design.md`: TD-04/05/06/12; `12-project-structure.md`: PS-01/05/11/12/21/25/29; `13-documentation.md`: DC-01/05/17/19 | Applied API, typed error, null, fixed-array, RAII, MSRV/lock, tests and documentation guidance. Load additional relevant sections if implementation triggers them; unrelated async/FFI/CLI guides are not required. |
| Required-section/data | Actual read-only owner PDF pp.1–24 for complete page output; full visual/caption context of every semantic/action/example crop, especially pp.6/12/13/16/19/20/21/24 | Actual-source comparison and output QA. Text extraction is searchable evidence, not semantic authority. |
| Conditional | Applicable newly encountered binding dependencies or source behavior needed for a changed API; report unresolved contract changes to CDC before dependent work | No silent change to design or gates. |
| Reference-only | Other historical records and future arc designs | Preserve, but do not execute future work. |

Before edits, begin `/private/tmp/seventh-slice02-cc-XXXXXX/closing-report.md` with actual state, manifest coverage/retention, recovered gaps, full data denominators and a source-cited contract readback. Cover new-output-only ownership, required/nullable JSON fields, explicit public-only versus validated local mode, malformed input, private material and review gates. Reload governing contracts after context loss. Coherent intake permits implementation without a new approval; do not stop with receipts.

## Implementation spine

Binding design, exact crop/manifest schemas and failure semantics are in the sibling plan's **Binding design** sections. The following order is recommended; private helper names and equivalent contract-preserving implementation details are discretionary. Changes to consequential contracts need CDC first.

1. Add the one small unpublished Rust library/package and documented `validate_checkout(&Path)` surface with typed `ValidationError` and summary. Strictly deserialize real runtime JSON into private typed structs; `deny_unknown_fields` rejects duplicate/unknown fields, and required-nullable printed_page must not silently default when absent. Preserve null odds as unknown. Validate schema/IDs/references/pages/paths plus the new crop data. Keep I/O, parse/schema and link/integrity errors diagnosable with paths and sources; no panic on external input. Parser API verified in cached pulldown-cmark0.13.1: `Event::Start(Tag::Link{dest_url,..}|Tag::Image{dest_url,..})`, `Tag::Heading{..}`, `TagEnd::Heading(_)`, text/code events. Use the parser so reference-style links and fenced source text behave correctly. Support real heading fragments; do not fetch remote URLs.
2. Add `rules/data/crops.json` using the plan's exact schema: all36 semantic icons, all21 actions and the six named examples. Reuse the accepted action bounds; inspect/adjust framing only with evidence. Derive legend bounds from actual p.24 and other examples for half-star/back link. Capture context for the six examples; this is location metadata, not copied artwork or a new rulebook. Validate complete populations before generating.
3. Implement the Python tool with explicit `--pdf` and new `.local/NAME` output only. Read/version-check consumed inputs and crop set, verify pinned PDF hash/24 pages, render all pages plus crops in an owned private stage, generate safe searchable page Markdown, linked ID/topic/icon/example indices and deterministic manifest, then publish into the absent target. Existing outputs are always refused; no force/cleanup. Preserve the original PDF and unrelated files on every path. No timestamps or absolute paths in the manifest. Fixed page/crop scales and PyMuPDF1.26.7 produce identical peer builds. Use context managers and ordinary synchronous I/O; no framework/server.
4. Add Rust validation of the **actual** local edition when default `.local/rulebook` exists: complete manifest population, input/file hashes, pages/crops and local links/images. Public-only absence succeeds explicitly; malformed present edition fails. The validator never generates or repairs files. Use synthetic fixture roots for negative tests through this same production path, without copying private material or replacing the validator.
5. Wire the always-present visual guide from AGENTS, READMEs, quick reference and icons. Public links must work with no PDF/edition. Show absent private paths as code plus existence/fallback instructions. The local edition's indices link real images/pages and accepted public topics. Keep originals/extracts/renders/crops/journals ignored; do not harvest adventure cards, reconstruct unreadable fragments or infer unseen card outcomes.
6. Run direct real checks below, self-review the entire diff and every generated page/crop, commit named files, then validate a clean archive and real populated candidate at that exact commit. If corrections change source, commit them and rerun affected exact-revision gates; preserve failed attempts. Return proposed evidence only.

Applied Rust guidance is concrete: EH-01/04/10/14 and AP-09/54 give the named fallible API and preserved causes; ID-30 keeps absence/null explicit; AP-55 supports fixed crop/odds dimensions; TD-05/12 limits/publicly documents the summary/error surface; ID-18 owns temporary test resources; PS-11/12/25/29 pins/test MSRV, edition, lock and native lints. No `deny(warnings)` in library source (AP-01); enforce warning-free clippy/doc gates in commands. No user CLI means no clap/async/observability stack.

## Checks and return

From source root run (with the actual candidate and test denominators):

```
cargo fmt --all -- --check
cargo check --offline --locked --all-targets
cargo clippy --offline --locked --all-targets -- -D warnings
cargo test --offline --locked -- --nocapture
cargo +1.90 test --offline --locked -- --nocapture
RUSTDOCFLAGS='-D warnings' cargo doc --offline --locked --no-deps
python3 -m py_compile tools/build_rulebook.py tools/test_build_rulebook.py
python3 -m unittest discover -s tools -p 'test_build_rulebook.py' -v
```

No current native baseline tests exist. Exact cached deps in the plan were resolved and compiled offline under Rust1.90 in CDC's scratch preflight, not in this source. Cargo may need authorized unpacking of already cached archives. No network/install of new packages. PyMuPDF1.26.7 is installed and requirements must pin it. Exercise the real validator with malformed data/link/manifest controls specified in the plan; each mutation starts from a passing fixture and asserts its typed failure. Cover duplicates/unsupported versions, missing nullable field, ID/page/path escape, bad odds/crop shape or missing crop, reference-style broken link/fragment/image, missing generated page and stale/corrupt hash. Do not implement semantic rule checking by string snapshots or claim structure proves the rules.

Mandatory real local build: `python3 tools/build_rulebook.py --pdf '/Users/oubiwann/Documents/ChatGPT/The 7th Continent/Rulebook.pdf'`, then a second build with `--output .local/rulebook-repeat`. Compare every relative file/hash. Validate the default populated edition with native gates. Inspect all24 page renders/searchable Markdown, all63 crops (36+21+6) and actual ID/topic/image routes. Compare tricky steps/mandatory/lock, half-stars, movement, State and odds regions to the actual book. Repeat the eleven accepted routes: Curse; steps/Skill; lock/mandatory/group; halves/lucky7; State count; movement/exploration/number; unknown007; limits/joining; craft/transfer; save/photo; and discard/return/banish destinations. Test existing output with sentinel, wrong/missing PDF, malformed crop input in a test-owned checkout copy and outside-output path: fail without changing pre-existing bytes. Never corrupt the actual owner edition to run a negative; use owned copies.

After committing, create a fresh public snapshot via `git archive HEAD` into a unique temporary directory. It must contain no original/generated/private files. Run the offline Rust gates and Python unit tests there; the real root validation must report public-only mode, while the source checkout with `.local/rulebook` reports validated local mode. Use the real build/test definitions in both places, no stub/test that silently bypasses the gate when data is absent. Record commands, results, test counts, errors and both modes. Recheck all original rules' values/IDs/prose changed only for the authorized visual routing additions.

Only these18 source files may change:

```
Cargo.toml
Cargo.lock
src/lib.rs
src/data.rs
src/links.rs
src/edition.rs
tests/validation.rs
tools/build_rulebook.py
tools/test_build_rulebook.py
tools/requirements.txt
rules/data/crops.json
rules/visual-guide.md
rules/data/README.md
rules/README.md
rules/quick-reference.md
rules/icons.md
AGENTS.md
README.md
```

Generated `.local` and ignored Python/Cargo outputs are authorized byproducts, never commit inputs. Preserve unrelated changes. Stage/commit with an explicit shell array containing exactly these18 names, `git add -- "${slice02_files[@]}"` then `git commit --only -m "feat(rules): add private illustrated build and offline validation" -- "${slice02_files[@]}"`; inspect actual staged paths first. No wildcard, `git add .`, `-a`, Git identity change or history rewrite. Necessary source writes/commits outside default cwd use `sandbox_permissions: require_escalated` with this authorized scope justification. Tool review remains binding; surface genuine rejection promptly.

Return a clean exact source SHA, fresh temp report path and SHA-256. The report includes intake/readback, source/planning/model attribution, exact files, self-review, all9 rows, real commands/counts/results/failures, clean/populated evidence, complete generated inventory, every page/crop QA, privacy/ignore checks, artifact inventory and Bubble-up to the arc including specified-versus-delivered scope. Keep report prose original: no PDF extracts, artwork, card payloads, private paths beyond necessary input/output provenance or personal state. CDC preserves it verbatim and independently reviews. On acceptance CDC closes this slice, performs retrospective and assembles Arc01 for Sofie's gate; do not start Arc02.
