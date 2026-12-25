# 7th-continent

A helper for playing The 7th Continent board game. Start with the [table reference](rules/quick-reference.md) for a quick ruling, or use the [index](rules/index.md) to find a topic. [AGENTS](AGENTS.md) describes the route and privacy boundaries for a fresh session.

The reference works offline in a plain checkout. The players decide what happens. Consult the physical card when its text differs from the rulebook. The owner can consult their English Rulebook PDF by printed page when a symbol needs visual confirmation. The optional Rust [visual guide](rules/visual-guide.md) explains how to build a private illustrated edition.

For a read-only record of a checkpoint, see the [expedition format](docs/expedition-format.md) and its fictional examples. Keep real snapshots in the ignored `expedition/` directory. The maintenance tool validates explicit snapshots and prints counts only.

The [history guide](docs/expedition-history.md) explains how to create and append validated histories and export a directly readable private resume. The [fictional walkthrough](examples/expedition/history.md) exercises the same commands without owner data. An optional private `expedition/` directory stays outside Git.

For immediate rulings, use the offline [table queries](docs/seventh.md).
The `seventh` binary answers rules, symbols and printed odds with optional
versioned JSON output.

The same [table queries](docs/seventh.md) can show a selected checkpoint,
find a recorded card, map the board or check a recorded terrain route. Keep real query output private.
