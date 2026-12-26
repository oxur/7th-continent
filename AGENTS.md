# Working at the table

Start with the [quick reference](rules/quick-reference.md). Follow the [index](rules/index.md) to a topic, [glossary](rules/glossary.md) or [icon key](rules/icons.md) for conditions and printed-page evidence. For visual confirmation follow the [visual guide](rules/visual-guide.md). See [reference notes](rules/README.md) for the source and its limits.

Answer the immediate question first, then explain the condition that changes the answer. Give the printed page. Physical card text overrides the book. Keep printed rules, card-specific instructions, personal observations and house conventions distinct. Ask for relevant voluntarily supplied card text when needed. Preserve leading zeros and the role of a number. Unseen cards and outcomes remain unknown.

The owner-supplied English Rulebook.pdf can be checked by printed page when visual evidence is needed. The optional illustrated edition stays private under `.local/rulebook`. Keep PDFs, extracts, images, card faces, photos, personal state and journals outside Git. Do not harvest the adventure deck or reveal solutions. Players make the decisions.

Source work belongs on `project02/arc04-resume` for this increment. Planning lives separately on the `planning` branch in `.worktrees/planning/project02-table-play/`. Follow the active assignment there before changing scope. Keep planning edits with its owner.

All project tooling, helpers, build and conversion code, validation and tests must use Rust, including one-off development helpers. Prefer existing Rust crates and implement missing functionality in Rust. Do not add Python scripts, wrappers, runtime or dependencies.

For checkpoint context, read the [expedition format](docs/expedition-format.md) and its fictional [complete](examples/expedition/complete.json) and [partial](examples/expedition/partial.json) examples. Keep real state in the ignored `expedition/` directory. The read-only, counts-only check is `cargo run --offline --locked --bin rules-tool -- validate-snapshot --snapshot PATH`.

For a returning table, use the [history guide](docs/expedition-history.md) and its [fictional walkthrough](examples/expedition/history.md). The history commands create or append explicit validated records and export a new private resume. Keep generated histories and reports under ignored `expedition/`. Review current options and earlier unresolved observations separately. Never follow provenance locators or infer hidden contents. Preserve original records and refuse existing report destinations.

Use [the resume walkthrough](examples/expedition/resume.md) for the short
checkpoint view. Ground choices in physical links and known event attachments.
Preserve earlier unresolved observations in their own checkpoint namespaces.

For walking choices, list recorded terrain with `reachable` and inspect
individual checks as needed. Keep actual figures separate from hypothetical
origins and events or fog separate from walking destinations. See the
[walking walkthrough](examples/expedition/destinations.md).

For grounded rules, use exact focused phrases such as `rules draw`,
`rules "hand limit"` and `rules "permanent event"`. Use a stable topic ID
for the broader reference. For icons, printed odds, deck counts, checkpoint state, recorded cards,
board maps and terrain routes,
start with [table queries](docs/seventh.md). Public queries never load private
history. Deck counts use explicit inputs only. State, card, map and reachable read only the selected default or explicit
input. The `rules-tool` entrypoint handles maintenance. Keep private inputs
and query output outside Git.
