# Slice 01 · Expedition model

Open · v1.0 · 2026-12-24. Parent: [Arc02](../arc-plan.md); [seven acceptance rows](ledger.md). Baseline clean `e2ad4308637c5da952f38559746b950aa392e7e6`, source worktree `.worktrees/arc02-expedition-memory`, branch `project01/arc02-expedition-memory`. Planning opening baseline `460dbac3bc0e6976585577cf2118c1041769ddb7`. CDC gpt-6.1-sol High owns planning/index and independent review; CC gpt-6-luna High alone implements source. Sofie dispatches existing CC and independently gates the arc. Same approved two-contributor Autonomous Mode, at most five corrections; no agents, pushes, merges, external effects or Arc03 work.

Deliver a documented schema1 snapshot, typed Rust read/validate API, complete and partial fictional examples, and a read-only maintenance command. A later curator can record missing/conflicting evidence without inventing empty holdings, positions or unseen card facts. Actual owner-record curation, history persistence, summaries and diffs belong to Slices02/03. Read no owner journals/photos for this slice; no private game facts or owner asset names/paths in source/planning. All tooling/helpers/tests, including one-offs, remain Rust.

## Binding format and semantics

One public `expedition` module in the existing unpublished Rust2024/MSRV1.92 crate, using existing serde/serde_json/thiserror only. No new crate/workspace/dependencies, database, graph engine, event-sourcing framework, generic importer or player CLI. JSON structs reject unknown/duplicate/missing fields and wrong scalar types; no silent defaults. All fields below are required. Public DTOs may be passive serializable records; the validated Snapshot wrapper has private fields, read-only accessors and no unchecked Deserialize. Typed consumers must not parse prose. Field/private helper names not shown below are local discretion; changing this wire contract/API requires CDC first.

Common shapes:

- `Knowledge<T>` internally tagged `status`: `known {value:T}`, `unknown {reason:string}`, `conflicted {reason:string, alternatives:[{value:T, evidence:Evidence},...]}`, `not_applicable {reason:string}`. Reasons must be nonblank; conflicts have at least two distinct, individually valid values with valid evidence. No value/alternatives accepted on unknown/not_applicable. Not-applicable is allowed only for card printed_number/variant/area/title and a terrain placement's attached_to, not position, location, checkpoint, count or durability. Every known value and every alternative receives the same domain validation. Unknown is valid knowledge, not a validation error.
- `ObservedSet<T>`: `{completeness: complete|partial|unknown, items:[T]}`. Unknown requires no items. Complete empty means observed empty; partial may contain a known subset (including zero observations), never proves absence. It does not assert completeness of other fields in its records. No inferred removal/acquisition from a partial collection.
- `Evidence`: `{basis: observed|reported|inferred|house_convention, source_refs:[{source_id,locator}], rule_ids:[string], note:string}`. At least one source reference; nonblank locators; rule IDs resolve to actual accepted topic IDs. Note may be empty. Evidence is record-level and applies conservatively to its claims; specify field context in locators/notes when sources cover different aspects. Conflict alternatives carry their own Evidence. Inference/house convention remains explicitly distinct from observed printed rules.
- IDs are local stable strings, 1–64 ASCII bytes, begin lowercase letter, remaining lowercase letters/digits/dot/underscore/hyphen; no slash, whitespace, `.`/`..` or generated path role. Entity/source IDs are unique across the snapshot. Never derive card identity solely from printed number/title. Printed numbers are exactly three ASCII digits as strings, preserving zeros. Two instances/variants may share a printed number.

Top-level exact keys: `schema_version`(1), `snapshot_id`, `session_date`(valid Gregorian YYYY-MM-DD), `checkpoint`(Knowledge of `photo|formal_save|other`), `evidence`, `sources`, `cards`, `board`, `players`, `shared`, `piles`, `decisions`. Registry arrays sources/cards describe recorded identities, not the entire unseen game. Known values do not acquire additional card facts through their number.

| Record | Required fields and types |
|---|---|
| Source | `id`, `kind`(journal/photo/statement/synthetic), `label`(nonblank), `sha256`(required nullable string, null=not recorded, otherwise64 lowercase hex). Metadata only; loading never follows labels/locators as paths. |
| Card | `id`, `kind`(Knowledge of terrain/exploration/permanent_event/temporary_event/item/skill/state/bonus/character/quest/clue/curse/save), `printed_number`/`variant`/`area`/`title`(Knowledge of string), `evidence`. Known metadata text nonblank; number rule above. Not-applicable states cover genuinely unprinted metadata. |
| Board | `placements`(ObservedSet of Placement), `connections`(ObservedSet of Connection), `figures`(ObservedSet of Figure), `evidence` |
| Placement | `id`, `card_id`, `kind`(terrain/fog/event), `position`(Knowledge of `{x:i32,y:i32}`), `attached_to`(Knowledge of placement ID), `evidence`. Terrain attachment is not_applicable by structural design. Fog/event attachment may be known or unknown/conflicted, never inferred from proximity. |
| Connection | `id`, `from`/`to`(terrain placement IDs), `kind`(open/blocked), `evidence`. Explicit observed connection, undirected; no self-edge/duplicate pair. No automatic reachability or adjacency inference. |
| Figure | `id`, `player_id`, `terrain_id`(Knowledge of terrain placement ID), `evidence` |
| Player | `id`, `label`(nonblank), `character_card`(Knowledge of card ID), `hand`(ObservedSet of card IDs), `inventory`(ObservedSet of ItemGroup), `evidence`. Character slot is separate from hand for storage accounting. |
| ItemGroup | `id`, `cards`(ObservedSet of card IDs in observed relative stack order), `top_card`(Knowledge of card ID), `durability`(Knowledge of integer0–6), `evidence`. A complete stack is nonempty; known top must be among recorded cards and first when complete. Partial/unknown stack contents and unknown top are valid. Preserve group identity; zero may be an observed transitional state, no automatic discard. |
| Shared | `cards`(ObservedSet of card IDs), `evidence`; includes recorded shared Quest/Clue material |
| Piles | exact six named keys `action_deck`, `discard`, `past`, `banished`, `adventure_deck`, `exploration_deck`, each Pile |
| Pile | `cards`(ObservedSet of card IDs), `count`(Knowledge of u32), `face`(Knowledge of `up|down`), `evidence`. Known count must equal complete list length or be at least partial list length. Unknown contents may coexist with a known count. |
| Decision | `id`, `kind`(option/unresolved/observation), `text`(nonblank), `card_ids`/`rule_ids`(arrays), `number_refs`(array of `{number,role}` where number is three digits and role is terrain/summoned/hidden/unspecified), `evidence`. Number references do not create card identities or disclose unseen contents. Preserve unresolved actions/next options/house notes; never execute them. |

References to recorded card/player/placement/source identities must resolve to the correct category, including conflict alternatives. All rule_ids use the runtime accepted topics, not copied constants or .local. Known terrain/fog/event roles cannot contradict a known card kind (event allows permanent/temporary event). Known positions of asserted placements must not overlap; conflicting positions remain alternatives and are not asserted simultaneously. Known attachments/figure destinations/connections must target terrain placements; no self-attachment. At most one figure record per player. A physical card ID occurs in at most one asserted current storage location across placements, character slots, hands, inventory groups, shared cards and pile lists; the cards registry is not itself a location. Unknown/conflicted values do not choose a location. Do not reject valid partial records simply because an unobserved relation is unknown. Do not enforce game action legality, player limits, mandatory actions, connectivity, formal-save preconditions or unseen deck contents. Explicit checkpoint metadata is a claim with provenance; a photograph never implies formal save.

## Rust surface and integration

Binding functions under `seventh_rules::expedition`:

```
load_snapshot(path: &Path, rules_root: &Path) -> Result<Snapshot, ExpeditionError>
parse_snapshot(bytes: &[u8], rules_root: &Path) -> Result<Snapshot, ExpeditionError>
validate_snapshot(data: &SnapshotData, rules_root: &Path) -> Result<SnapshotSummary, ExpeditionError>
```

Snapshot wraps validated SnapshotData privately, implements Serialize in the exact schema shape, exposes `data(&self)->&SnapshotData` and `summary(&self)->&SnapshotSummary`, and uses a counts-only Debug representation. SnapshotData/nested DTOs are typed Serialize+Deserialize+Clone+PartialEq records; no Value bag for game state. Summary counts recorded entities and unknown/conflicted/partial scopes, without labels or facts. Public non-exhaustive ExpeditionError variants are `Io {path:PathBuf, source:io::Error}`, `Json {source:serde_json::Error}`, `Invalid {field:String, detail:String}`, `Rules {source:ValidationError}`. Preserve source chains; loading adds path context to I/O while parse errors identify line/column and invalid fields use structural locators. Do not dump snapshots or private values. No panic on external inputs. Functions read explicit snapshot/rule paths only and never write, follow provenance paths, load original assets or require the optional edition.

Add `rules-tool validate-snapshot --snapshot PATH`, using existing global --root for the rules checkout; prints summary only, exits0 for valid partial/complete snapshots and nonzero for malformed input. Extend private CLI error adapter, keep existing build/validate/compare behavior. Use fallible stdout writes with clean BrokenPipe handling while touching that adapter. README/AGENTS route to tracked format docs and synthetic examples; AGENTS source branch becomes project01/arc02-expedition-memory and retains Rust/privacy requirements. Existing fixture-copy helpers must include any new publicly linked docs/examples so old tests remain meaningful.

SnapshotSummary has public usize counts `sources`, `cards`, `placements`, `connections`, `figures`, `players`, `item_groups`, `decisions`, `unknown_values`, `conflicted_values`, `partial_sets`, `unknown_sets`. Entity counts describe recorded records, not unseen totals. Count each Knowledge unknown/conflicted node and each ObservedSet partial/unknown scope once; not_applicable and nullable unrecorded source hashes do not increase unknown_values. Derive Debug/Clone/PartialEq/Eq. The CLI may print this counts-only Debug representation; tests use its actual public fields.

## Proof, delivery and readiness

Two entirely fictional fixtures cover two explorers, multiple terrain/fog placements, an attached event, an explicit blocked connection, ordered item groups, shared material and distinct piles/decisions. Complete fixture demonstrates observed empty scopes; partial fixture demonstrates unknown figure location, subset holdings, unknown pile contents with known count, conflicting scalar alternatives and an unknown future reference without invented card facts. Use invented labels/dates, not owner journals, names, card descriptions or filenames. Document every field, one compact knowledge example, both commands and incompleteness-versus-invalid behavior.

Native tests use the real API/binary and start each mutation from a passing synthetic fixture. Cover malformed/duplicate/unknown/missing fields/version, bool-as-integer, lost number zeros, duplicate local IDs versus legitimate duplicate printed numbers, invalid source/rule/category references, duplicate current ownership/coordinates/connection pairs, invalid attachment/figure target/group/count/durability, empty conflict reasons/alternatives and not-applicable misuse. Positive partial/empty/conflicted cases, source metadata path non-following, JSON semantic serialize→parse round trip and unchanged input/sentinels are mandatory. Retain all19 Arc01 tests and actual public rules validation. No PDF build repetition is needed for this independent additive model.

Run fmt/check/clippy(-D warnings)/tests/rustdoc(-D warnings) offline+locked, tests at current and1.92, with a unique Cargo target per checkout identity. At committed candidate create a clean archive, no expedition/.local/owner files, rerun gates and both example commands. Prove current public rules and previous CLI still work. No ignored tests or private fixtures. CC returns a unique private-temp report with all seven rows, intake/readback, exact revisions/file list/counts/failures/privacy/self-review. CDC preserves it verbatim and independently reviews/retrospects before opening Slice02.

Author readiness: inspected actual lib/data/CLI/fixture helpers, existing dependencies/ignore and accepted rules contracts at e2ad430; source clean, no owner input needed. Applied TD03/05/06/12 and AP06/09/54 to separate passive DTOs from validated wrapper, explicit knowledge states, typed errors and counts-only outer output. Required-nullable source hash uses the established deserialize_with pattern, avoiding Option's missing-key default. No serde feature split is useful for this unpublished serialization tool. Concrete schema/API/negative oracles resolve current decisions; private helper layout remains discretionary. No held investigation or new dependency.

## Assignment history

Current: `arc02-expedition-memory/slice01-expedition-model/cc-prompt.md`.

| Prompt | Date | Predecessor | Reason | Status |
|---|---|---|---|---|
| cc-prompt.md |2026-12-24 | accepted Arc01 e2ad430 | Approved expedition-model increment | ready for Sofie dispatch |

- v1.0 · 2026-12-24 · Opened the approved first slice with explicit knowledge/coverage/provenance, typed read-only API, structural checks and synthetic-only proof. Later curation/persistence remains unstarted.
