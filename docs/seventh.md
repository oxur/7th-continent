# Table queries

From the checkout root, use the offline Rust CLI for a quick ruling.

```sh
cargo run --offline --locked --bin seventh -- rules movement
cargo run --offline --locked --bin seventh -- icon mandatory
cargo run --offline --locked --bin seventh -- odds --cards 3 --stars 2
```

The movement answer starts with the action and explains reachability. An icon
answer gives the checked meaning or identifies a picture in its frame. Check
the physical card for its instructions. The printed odds example gives 75%
under the table's initial-Skills assumptions. It does not calculate the odds
of the current deck.

## Compare printed draws and tally a hand

```sh
cargo run --offline --locked --bin seventh -- odds --cards 0..7 --stars 6
cargo run --offline --locked --bin seventh -- tally --whole 3 --left 4 --right 2
cargo run --offline --locked --bin seventh -- tally --sevens 2 --seven-bonus 1
```

A single `--cards 6` keeps the original printed lookup. An explicit
`A..B` compares up to 128 inclusive draw sizes, even if A equals B.
Blank means the printed cell is empty. Outside chart means the requested
row or column is absent. Neither supplies a percentage. Page 13 uses initial
Skills and excludes lucky-7 effects and Advanced Skills. Six is the last
printed column, not a legal draw limit.

Choose the draw cost before revealing. For a revealed hand, count full stars
and left and right halves separately. Pair opposite halves on cards facing
the same way. The example gives five base successes and two spare left
halves. `--bonus` adds confirmed fixed successes. `--seven-bonus` adds
the confirmed benefit per `--sevens`. All counts default to zero, so 7s
are inactive without a supplied benefit. Use `--unresolved-effect` when
an effect still needs checking. The known subtotal then has no final total.
Compare the final count with the action's required successes yourself.
Use `--json` for the typed rows, score and supplied effects. See
[Book pp. 11–13](../rules/topics/action-resolution.md) and
[life force](../rules/topics/states-and-life-force.md) for draw boundaries.

## Modelled draw odds

```sh
cargo run --offline --locked --release --bin seventh -- odds --profile examples/draws/half-stars.json --cards 8..10 --stars 6
cargo run --offline --locked --release --bin seventh -- odds --profile examples/draws/fifty-cards.json --cards 6..12 --stars 1..10
```

These fictional profiles demonstrate exact odds for a uniformly shuffled
Action Deck drawn without replacement. The first gives 72/495, 118/220 and
66/66 winning hands, with gains of 39.09 and 46.36 percentage points. The
second shows a grid. Use `--json` for exact counts and gains. Printed odds
remain available by omitting `--profile`. The two sources can differ.

Record a profile before shuffling at setup. Count physical Action cards
sharing the same whole stars, left halves, right halves and lucky 7s together.
Include blank cards and ordinary Curses. Supply every field, even zero.
The example files show the JSON format. Set `complete` only when all cards
are accounted for. A known order makes the shuffled model unavailable.

During play, subtract known cards outside the draw pile and include known
additions only when all changes are accounted for. Keep joint symbols on each
card together. Leave the profile incomplete when information is missing.
Do not inspect hidden cards to fill gaps. Keep real profiles outside Git.

Use the final difficulty and cost after reductions or group trades.
`--minimum N` excludes smaller draws. `--locked` permits only that exact
cost and needs a minimum. Without a supplied minimum, legality is unverified.
`--bonus` and `--seven-bonus` apply confirmed effects. With
`--unresolved-effect`, only known-effects odds are shown. They are provisional.
Drawing exactly the pile size is covered. Larger draws enter the Discard Pile,
where a Curse can end the game. No mixed-pile probability is calculated.

The model supports up to 100 cards, 128 groups, 128 values per axis and
4096 cells. It limits each state map to 200,000 entries and work to five
million transitions. Unsupported cells remain visible with their reason.
Profile files must be regular, non-symlink JSON files no larger than 64 KiB.

## Query syntax and output

For an immediate ruling, try `seventh rules draw`,
`seventh rules "hand limit"` or `seventh rules "permanent event"`.
Focused phrases give the relevant condition and printed pages first.
Use `seventh rules rule.action-resolution` or another stable topic ID for
the broader answer. Try `seventh rules "keep a Skill"` or
`seventh rules "locked cost"` for the related exceptions.

Use an ID, name, alias or words from a label. Symbol queries also accept the
checked appearance. Exact IDs take priority, followed by normalized names,
aliases and appearances, then all-token matches. Exact focused rule phrases
take priority over broad aliases. Ambiguous queries list stable
IDs to choose from. Unknown queries remain unknown. A blank printed cell or a
combination outside the table has no percentage.

Add `--json` before or after the command for a single schema-version-1 JSON
object. The reply includes command, status, a nullable typed answer, candidates
and uncertainties. Answers carry source references, a tracked reference path
and optional relative visual routes. Visual routes indicate existing local files
and carry no query-time integrity guarantee. The text view offers at most one.
Without a private edition, printed pages and tracked paths remain available.

Use `--root PATH` to select a checkout from another directory. The global
options work before or after the command. Help and version exit successfully.
Answers, ambiguity and unknowns exit 0. Invalid usage exits 2. Root or public
data failures exit 1 with a diagnostic on stderr. Queries make no writes.

For the source and limits, see the [quick reference](../rules/quick-reference.md),
[icon key](../rules/icons.md), [data contract](../rules/data/README.md) and
[visual guide](../rules/visual-guide.md). Public rule, icon, odds and deck queries never load private history. Players decide
what happens.

## Count the Action pool

```sh
cargo run --offline --locked --bin seventh -- deck --players 2 --curses 1
cargo run --offline --locked --bin seventh -- deck --players 2 --curses 1 --draw 37 --discard 10 --held 3 --built 0
```

Standard setup uses 35 common Skills, five per participating character, four general death Curses and one matching Curse per selected Clue. Keep the Clue itself in the shared journal. Owning an expansion does not select a Clue. The first command gives the opening pool. The second compares all locations at rest.

Count all players' hands and individual Action cards in built items, excluding Adventure items. Use `--pending` for cards currently revealed or set aside, without counting them twice. Use `--added` and `--removed` for known changes to the pool. Omitted pending and adjustments assume zero. Other omitted locations remain unknown. If only draw is missing, the answer labels its expected count inferred and cannot independently verify it. A known excess remains visible even with missing locations.

`--mode` accepts a named mode. Only `standard` has a verified recipe. Other modes return unknown. Use `--json` for count provenance, assumptions and results. Counts cannot verify identities. When sorting, look for the character portrait on a Skill and the grey experience cost on an Advanced Skill. An earned Skill may legitimately change the pool.

### Check the whole pool

Count mutually exclusive categories across draw, discard, hands, built items and pending cards. Count each Action card once. Start with Skills that have a printed experience purchasing cost and put them in exceptional. Then separate common initial Skills, each participating character's portrait and other initial portraits. Separate matching Clue Curses from the four general death Curses. Put other or unclassified Action cards in exceptional. Exclude Clues, Adventure items and other non-Action cards. [Book pp. 6, 9, 23](../rules/topics/setup-and-limits.md)

Number participating portraits from 1 in any consistent order. Supply each count with `--portrait SLOT=COUNT`. Omitted categories and slots stay unknown. Use an explicit 0 for a category you checked and found empty.

This fictional pool totals 50, but one common Skill has been replaced by an
excluded portrait. The count balances and both category offsets appear.

```sh
cargo run --offline --locked --bin seventh -- deck --players 2 --curses 1 \
  --draw 37 --discard 10 --held 3 --built 0 \
  --common 34 --portrait 1=5 --portrait 2=5 --other-portraits 1 \
  --matching-curses 1 --general-curses 4 --exceptional 0
```

Category offsets compare with opening, even when additions or removals
changed the pool. A purchased Advanced Skill may be legitimate. An unexpected
cost-bearing Skill at unchanged setup merits a check. Aggregate changes cannot
identify the affected categories. Contradictory location and category totals
need recounting. An inferred draw is never independent evidence. Matching
categories cannot certify individual identities or detect duplicates.

## Recorded state and cards

```sh
cargo run --offline --locked --bin seventh -- state
cargo run --offline --locked --bin seventh -- card 017
cargo run --offline --locked --bin seventh -- --snapshot examples/expedition/partial.json state
cargo run --offline --locked --bin seventh -- --snapshot examples/expedition/resume-001.json state --short
```

State and card read `expedition/history.json` under the selected root by
default. An absent default gives an unknown answer. Use `--history PATH` for
an explicit history, optionally with `--checkpoint ID` for an exact earlier
entry. Use `--snapshot PATH` for a standalone snapshot with no earlier
history. Explicit paths are relative to the working directory. These global
selectors work before or after the command and apply to state, card, map and
reachable. Snapshot cannot be combined with history or checkpoint.

Card queries accept a physical ID, an exact three-ASCII-digit number or a
recorded title. Multiple physical matches remain ambiguous. A number in a
decision may be a reference without an observed card. No hidden deck is
searched. State separates current observations and conventions from earlier
unresolved questions. Unknown, partial and conflicted records remain so.
Book citations provide rule context. Recorded evidence has its own source
metadata, which is never opened as a path.

Use `state --short` for figures, grounded choices, immediate checks and earlier
unresolved observations. The short view preserves recorded assertions and
conditional conventions without establishing action availability or a next
actor. Inferred values are labelled. Card lookup includes related decisions
linked by physical identity or a known event attachment. The short JSON has
kind `state_summary` and the same complete typed state payload as `state`.
See the [resume walkthrough](../examples/expedition/resume.md).

Use `--json` for typed schema-1 output. Keep real inputs and output private.
Malformed or missing explicit inputs and missing checkpoints exit 1. Invalid
selectors and numeric query forms exit 2. Unknown and ambiguous answers exit 0.
Queries do not modify the history. See the [history guide](expedition-history.md)
for creating and appending records.


## Board and routes

```sh
cargo build --offline --locked --release --bin seventh
target/release/seventh map
target/release/seventh reachable
target/release/seventh reachable 007
target/release/seventh reachable 007 --from place.a
target/release/seventh --snapshot examples/expedition/complete.json map
```

For a checkout-local release at the documented project target, build with

```sh
CARGO_TARGET_DIR=target/local-arc03 cargo build --offline --locked --release --bin seventh
target/local-arc03/release/seventh --help
```

Map shows the selected board, figures and explicit connections. Compact known
coordinates use a token grid and legend. Large or sparse coordinates use a
list. Unknown and conflicted positions remain unplotted. Fog and events retain
their recorded attachments. Nearby cards alone establish no connection.

Reachable accepts a placement ID, physical card ID or exact three-digit
number. Duplicate or conflicted number matches require an explicit ID. By
default the origin must be shared by all recorded players on a complete
figure list. Use `--from` after `reachable` to select a terrain explicitly.
Split or uncertain figures require that choice. An open recorded chain can
be followed in either direction. A blocked or unreachable result requires
complete placement and connection coverage. Incomplete records may leave a
route unknown. Check the printed movement action and mandatory arrival effects
on page 19. The players decide what happens.

Omit the target to list each recorded terrain and its individual route check.
Events and fog are shown separately. Use `--from` for a hypothetical origin,
including when the figures are split or unlocated. The figures remain as
recorded. A list may contain blocked or unknown checks even when the list
itself is answered. Empty or partial placement coverage cannot establish
that no other terrain exists.

The `destinations` JSON answer includes each physical destination and its
complete `check` reply, the origin mode, original `requested_from` selector,
coverage, non-terrain records and sources. Terrain-card observations and
selected route answers include an optional `figure_context` with the raw
figure coverage and referenced players. Unknown and conflicted locations
remain uncertain. Card observations also include `related_decisions` when
nonempty. See the [fictional walking walkthrough](../examples/expedition/destinations.md).

Map and reachable use the same history, checkpoint and snapshot selectors as
state and card. All four support `--json`. Keep their real output private.

## Reading a symbol

Try `seventh icon cuneiform`, `seventh icon eat`, or
`seventh icon 'gold arrow'`. Cuneiform and eat are informal search hints.
An unknown shape stays unknown. For an ambiguous arrow, follow a candidate
ID and compare the printed frame. A free white square offers an action,
a brown square marks a matching effect, and an action pictured inside an
attached Permanent event's placement arrow was already performed.
A plain curve does not establish an action. For a banner, match the
pictograph and value as well as checking the involved item. Colour alone
is insufficient. Use the returned visual route when a local edition exists.
Stable `icon.` and `action.` IDs must match exactly, ignoring case. A missing
ID stays unknown. Use an ordinary word such as `decipher` to search hints.
[Icon key](../rules/icons.md) · [Visual guide](../rules/visual-guide.md)
