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

Use an ID, name, alias or words from a label. Symbol queries also accept the
checked appearance. Exact IDs take priority, followed by normalized names,
aliases and appearances, then all-token matches. Ambiguous queries list stable
IDs to choose from. Unknown queries remain unknown. A blank printed cell or a
combination outside the table has no percentage.

Add `--json` before or after the command for a single schema-version-1 JSON
object. The reply includes command, status, a nullable typed answer, candidates
and uncertainties. Answers carry source references, a tracked reference path
and optional relative visual routes. Visual routes indicate existing local files
and carry no query-time integrity guarantee. The text view offers at most one.
Without a private edition, printed pages and tracked paths remain available.

Use `--root PATH` to select a checkout from another directory. Both global
options work before or after the command. Help and version exit successfully.
Answers, ambiguity and unknowns exit 0. Invalid usage exits 2. Root or public
data failures exit 1 with a diagnostic on stderr. Queries make no writes.

For the source and limits, see the [quick reference](../rules/quick-reference.md),
[icon key](../rules/icons.md), [data contract](../rules/data/README.md) and
[visual guide](../rules/visual-guide.md). Private history is never loaded by
these queries. Players decide what happens.
