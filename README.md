# The 7th Continent · Table companion

[Quick reference](rules/quick-reference.md) · [Find a ruling](rules/index.md) · [Icon key](rules/icons.md) · [Glossary](rules/glossary.md) · [CLI guide](docs/seventh.md)

An offline companion for the physical board game. Look up a rule, identify a
symbol, or pick up an expedition where you left it. The Markdown reference
works in a fresh checkout. The optional Rust CLI reads local JSON files and
builds the terrain graph in memory. It needs no server or database.

**Can we walk there?** Start with [movement on page 19](rules/topics/exploration-and-movement.md#move-to-reachable-terrain).
One movement action can take the group along an uninterrupted chain of terrain
cards. An event can block the way. Use `seventh map` to see the layout and
`seventh reachable` to check the recorded connections. The physical card's
instructions take precedence.

[Quick start](#quick-start) · [Commands](#the-table-queries) · [Try the demo](#try-a-fictional-expedition) · [Document layout](#where-the-documents-live)

## Quick start

Use Rust 1.92 or newer. From the repository root, build both binaries and
try a lookup. The first build may need network access to fetch dependencies.
Once they're cached, add `--offline` to the build command.

```sh
cargo build --locked --release --bins
./target/release/seventh rules movement
./target/release/seventh icon mandatory
```

For a quick probability check, the first line gives the printed value.

```console
$ ./target/release/seventh odds --cards 3 --stars 2
Printed odds — For 3 cards and 2 successes, the printed chance is 75%.
```

That's the value in the [printed table on page 13](rules/topics/action-resolution.md#printed-chances).
It uses the initial Skills and excludes Lucky 7 and Advanced Skills. It
doesn't estimate your current deck. A blank cell returns `unknown`.
Compare printed draws with `seventh odds --cards 3..6 --stars 2` and count
revealed symbols with `seventh tally --whole 3 --left 4 --right 2`.
See the [draw guide](docs/seventh.md#compare-printed-draws-and-tally-a-hand)
for spare halves and confirmed or unresolved effects.
For exact comparisons from an explicit fictional profile, see
[modelled draw odds](docs/seventh.md#modelled-draw-odds).

## The table queries

`seventh` is read-only. Rules, icons, odds and deck counts work without a PDF or
expedition. State, card, map and reachable use the latest checkpoint in
`expedition/history.json` by default. Without a history they return
`unknown`. Try them with the fictional board below.
The table abbreviates `./target/release/seventh` to `seventh`.

| Command | What it answers |
|---|---|
| `seventh rules curse` | Where does a Curse go, and when does drawing one end the game? |
| `seventh rules "hand limit"` | How many Skills and Bonuses can each player hold? |
| `seventh rules draw` | When may we draw extra cards? |
| `seventh icon mandatory` | What does the red burst mean? How does it differ from a lock? |
| `seventh odds --cards 3 --stars 2` | What chance does the book give for this draw? |
| `seventh deck --players 2 --curses 1` | How many Action cards belong in the standard opening pool? |
| `seventh deck --players 2 --curses 1 --common 35` | Which opening categories still need counting? |
| `seventh state` | Where are the explorers, what are they carrying and what decisions remain? |
| `seventh card 041` | Which physical card did we see, and where was it recorded? |
| `seventh map` | Where are the terrain, fog, attached events and figures? |
| `seventh reachable 042 --from 041` | Is there an open route from the chosen terrain to the target? |

Use `--help` for arguments, `--root PATH` to point at a checkout from elsewhere,
or `--json` for a versioned reply. Check the JSON `status` for `answered`,
`ambiguous` or `unknown`. All three are successful queries. The
[CLI guide](docs/seventh.md) covers aliases, IDs, selection and errors.

## Try a fictional expedition

The [sample board](examples/expedition/complete.json) has two explorers on
different terrain cards. Try these commands in the same shell.

```sh
board=examples/expedition/complete.json
./target/release/seventh --snapshot "$board" state
./target/release/seventh --snapshot "$board" map
./target/release/seventh --snapshot "$board" reachable 042 --from 041
./target/release/seventh --snapshot "$board" card 007
./target/release/seventh --snapshot "$board" --json card 041
```

The map includes this grid and a legend identifying each letter.

```text
y/x  0 1 2
  0  A B E
  1  C D
```

- **A and B** are terrain 041 and 042. They touch, but the only recorded
  connection is blocked. Because the figures are split, `--from 041` supplies
  a starting point for this question. It leaves both figures in place.
- **C and D** are fog. **E** is an event attached to B. None is a travel destination.
- **007** appears only as a reference. The lookup keeps the leading zeros
  and leaves the card's contents unknown. **041** has an observed card record.

### Compare two checkpoints

`rules-tool` handles validation and writes. This example creates a separate
history in a temporary directory, appends a [partial checkpoint](examples/expedition/partial.json)
and exports a Markdown summary. Compare the latest state with the first one.

```sh
demo=$(mktemp -d)
./target/release/rules-tool history-create --history "$demo/history.json" --snapshot examples/expedition/complete.json
./target/release/rules-tool history-append --history "$demo/history.json" --snapshot examples/expedition/partial.json
./target/release/rules-tool history-report --history "$demo/history.json" --output "$demo/resume.md"
./target/release/seventh --history "$demo/history.json" state
./target/release/seventh --history "$demo/history.json" --checkpoint snapshot.demo state
```

The later record leaves a figure's location unknown. An omitted card in a
partial record doesn't establish that it was lost. Selecting the earlier
checkpoint shows only what was known then. See the [history walkthrough](examples/expedition/history.md)
for adding another session.

## Where the documents live

Follow a question from the quick reference to a topic and its printed page.
The JSON files supply stable IDs, aliases, page references and short answers
for the CLI. For example, [the icon key](rules/icons.md) explains a symbol,
[the icon records](rules/data/icons.json) make it searchable, and the optional
illustrated edition shows the original artwork.

```text
7th-continent/
├── AGENTS.md                    How to help at the table
├── rules/
│   ├── README.md                Source edition and coverage
│   ├── quick-reference.md       Common questions during play
│   ├── index.md                 Questions linked to detailed rules
│   ├── glossary.md
│   ├── icons.md                 Symbol meanings and lookalikes
│   ├── topics/
│   │   ├── setup-and-limits.md
│   │   ├── action-resolution.md
│   │   ├── consequences.md
│   │   ├── states-and-life-force.md
│   │   ├── exploration-and-movement.md
│   │   ├── items-and-crafting.md
│   │   └── saving-and-endings.md
│   ├── data/
│   │   ├── README.md            JSON formats and conventions
│   │   ├── topics.json
│   │   ├── query-answers.json
│   │   ├── icons.json
│   │   ├── actions.json
│   │   ├── odds.json
│   │   ├── sources.json
│   │   └── crops.json           Image coordinates
│   └── visual-guide.md
├── docs/
│   ├── seventh.md               CLI guide
│   ├── expedition-format.md     Snapshot fields and evidence
│   └── expedition-history.md    Recording and recovering sessions
├── examples/expedition/         Fictional snapshots and walkthrough
├── .local/rulebook/             Optional private edition, ignored by Git
│   ├── pages/                   Searchable text and full-page images
│   └── crops/                   Symbols, actions and worked examples
└── expedition/                  Your private records, ignored by Git
    ├── snapshots/               One JSON record per checkpoint
    ├── history.json             Checkpoints in session order
    └── resume.md                Exported summary and changes
```

## Your rulebook and your table

- **Check a symbol.** The [reference notes](rules/README.md) identify the
  English 2017 edition. The [visual guide](rules/visual-guide.md) covers
  `rules-tool build` with your own PDF, `rules-tool validate` for checking the
  reference, and `rules-tool compare` for comparing two builds. The private
  edition contains 24 pages and 63 crops.
- **Record a session.** Use the [snapshot format](docs/expedition-format.md)
  to transcribe observations and mark gaps. Check the file with
  `rules-tool validate-snapshot --snapshot PATH` before following the
  [history guide](docs/expedition-history.md). A photo records the table.
  A formal save follows the [game's save procedure](rules/topics/saving-and-endings.md).
- **Keep it private.** Back up your ignored directories separately. Keep the
  PDF, artwork, photographs, journals, personal records and real query output
  out of Git. [AGENTS.md](AGENTS.md) explains how to use the reference and
  recorded evidence without revealing unseen cards.

## Resume a recorded table

For a compact checkpoint view, use `seventh state --short` with an explicit
history or snapshot. The [fictional resume walkthrough](examples/expedition/resume.md)
shows the full workflow and evidence report.

For recorded walking choices, use `seventh reachable` with a selected history
or snapshot. The [fictional walking walkthrough](examples/expedition/destinations.md)
shows the list, individual routes, map and card views.
