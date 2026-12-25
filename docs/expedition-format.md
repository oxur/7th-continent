# Expedition snapshots

A snapshot records what the table knows at one checkpoint. The registry contains recorded physical cards, not a catalogue of the game. A number reference can remain hidden without creating a card. A photograph records a layout and never establishes a formal save by itself.

The JSON examples are entirely fictional. [Complete](../examples/expedition/complete.json) shows observed empty collections. [Partial](../examples/expedition/partial.json) shows a subset of holdings, a figure without a known location, an unknown pile with a known count, and conflicting notes. Unknown information is valid. Contradictory asserted structure is invalid.

## Read and validate

From the checkout root, using the locked cached Rust dependencies

```sh
cargo run --offline --locked --bin rules-tool -- validate-snapshot --snapshot examples/expedition/complete.json
cargo run --offline --locked --bin rules-tool -- validate-snapshot --snapshot examples/expedition/partial.json
```

The global `--root` selects the rules checkout. The snapshot path is explicit and relative to the current directory unless absolute. Successful output contains counts and coverage only. Invalid JSON, invalid structure and unavailable rules fail with a diagnostic. The command writes no snapshot or provenance files.

The library exposes `expedition::load_snapshot(path, rules_root)`, `parse_snapshot(bytes, rules_root)` and `validate_snapshot(data, rules_root)`. The first two return a validated `Snapshot` with borrowed `data()` and `summary()` access. Its serialized form is the original schema shape. `SnapshotData` and its nested records are passive input types. Validate them before treating them as a snapshot. `ExpeditionError` distinguishes I/O, JSON, invalid structure and rules failures. The selected checkout supplies accepted rule topic IDs. The optional illustrated edition is unnecessary.

## Common shapes

All fields are required, including nullable fields and empty arrays. Unknown and duplicate fields are rejected. A knowledge value has one of these shapes

```json
{"status":"unknown","reason":"Location was outside the sketch"}
```

- `known` has a `value` of the field's type.
- `unknown` has a nonblank `reason` and no value.
- `conflicted` has a nonblank `reason` and at least two distinct `alternatives`. Each alternative has its own `value` and `evidence`.
- `not_applicable` has a nonblank `reason`. It is allowed for card printed number, variant, area and title, and for terrain attachment only. Terrain attachment must use it.

An observed set has `completeness` and `items`. `complete` with no items means observed empty. `partial` records a subset, possibly empty, and establishes no absence. `unknown` requires an empty list and says nothing about the actual contents. Coverage of a collection does not determine the knowledge of its records.

Evidence has `basis` (`observed`, `reported`, `inferred`, `house_convention`), `source_refs` (one or more objects with `source_id` and nonblank `locator`), `rule_ids` (accepted topic IDs), and `note` (possibly empty). Evidence applies conservatively to the record. Use locators and notes to distinguish which fields a source supports. Conflicting alternatives carry separate evidence. Source labels and locators are descriptive metadata and are never opened as paths.

Local IDs are 1–64 ASCII bytes, beginning with a lowercase letter and continuing with lowercase letters, digits, dots, underscores or hyphens. Entity and source IDs are unique across the snapshot. A printed number is a string of exactly three ASCII digits. Distinct physical cards can share one printed number. Dates use valid Gregorian YYYY-MM-DD.

## Records

The top-level fields are `schema_version` (1), `snapshot_id`, `session_date`, `checkpoint` (knowledge of `photo`, `formal_save` or `other`), `evidence`, `sources`, `cards`, `board`, `players`, `shared`, `piles` and `decisions`. Sources, cards, players and decisions are arrays of the records below.

| Record | Fields |
|---|---|
| Source | `id`, `kind` (journal/photo/statement/synthetic), nonblank `label`, `sha256` (null or 64 lowercase hex digits) |
| Card | `id`, `kind` (knowledge of terrain/exploration/permanent_event/temporary_event/item/skill/state/bonus/character/quest/clue/curse/save), `printed_number` (knowledge of three digits), `variant`, `area`, `title` (knowledge of nonblank text), `evidence` |
| Board | `placements`, `connections`, `figures` (observed sets), `evidence` |
| Placement | `id`, `card_id`, `kind` (terrain/fog/event), `position` (knowledge of integer `x` and `y` in an object, each i32), `attached_to` (knowledge of terrain placement ID), `evidence` |
| Connection | `id`, `from`, `to` (terrain placement IDs), `kind` (open/blocked), `evidence` |
| Figure | `id`, `player_id`, `terrain_id` (knowledge of terrain placement ID), `evidence` |
| Player | `id`, nonblank `label`, `character_card` (knowledge of card ID), `hand` (observed set of card IDs), `inventory` (observed set of item groups), `evidence` |
| Item group | `id`, `cards` (observed set of card IDs in stack order), `top_card` (knowledge of card ID), `durability` (knowledge of integer 0–6), `evidence` |
| Shared | `cards` (observed set of card IDs), `evidence` |
| Pile | `cards` (observed set of card IDs), `count` (knowledge of u32), `face` (knowledge of up/down), `evidence` |
| Decision | `id`, `kind` (option/unresolved/observation), nonblank `text`, `card_ids`, `rule_ids`, `number_refs` (objects with three-digit `number` and `role` of terrain/summoned/hidden/unspecified), `evidence` |

The `piles` object contains exactly `action_deck`, `discard`, `past`, `banished`, `adventure_deck` and `exploration_deck`. A complete stack is nonempty. Its known top must be first. A known top of a partial stack must be among the recorded cards. A known pile count must equal the complete list length or be at least the partial list length. An unknown list can have a known count.

## Validation limits

References resolve to the appropriate recorded category, including conflict alternatives. Known terrain, fog and event placements must agree with known card kinds. Known positions cannot overlap, connections cannot repeat an undirected pair or connect a terrain to itself, and a player has at most one figure. A physical card may occupy only one asserted current location. Character slots are separate from hands. Conflicted values remain alternatives and do not establish simultaneous locations or counts.

Validation does not execute actions, infer adjacency or reachability, enforce player limits, certify a formal save, infer unseen card contents, or establish absence from partial observations. A summary counts recorded entities and unknown or conflicted knowledge nodes and partial or unknown sets. Inapplicable fields and unrecorded source hashes do not increase the unknown count.
