# Fictional expedition history

These invented checkpoints demonstrate the reading route. The later record has partial coverage, so an omitted entry does not establish a loss. The JSON contains fictional source descriptions and evidence locators.

From the checkout root, create a temporary directory and build a history from the [complete](complete.json) and [partial](partial.json) checkpoints.

```sh
DEMO=$(mktemp -d)
cargo run --offline --locked --bin rules-tool -- validate-snapshot --snapshot examples/expedition/complete.json
cargo run --offline --locked --bin rules-tool -- validate-snapshot --snapshot examples/expedition/partial.json
cargo run --offline --locked --bin rules-tool -- history-create --history "$DEMO/history.json" --snapshot examples/expedition/complete.json
cargo run --offline --locked --bin rules-tool -- history-append --history "$DEMO/history.json" --snapshot examples/expedition/partial.json
cargo run --offline --locked --bin rules-tool -- history-report --history "$DEMO/history.json" --output "$DEMO/latest.md"
cargo run --offline --locked --bin rules-tool -- history-report --history "$DEMO/history.json" --snapshot snapshot.demo --output "$DEMO/first.md"
```

Open the two Markdown files in the temporary directory. Compare the board, holdings, evidence and change section. The latest report retains the earlier unresolved observation separately from current options. A hidden number remains a reference. The partial record contains an unknown figure location and conflicting notes.

For another session, copy the fictional partial record to a new file. Edit `snapshot_id` to `snapshot.next` and `session_date` to `2040-03-02` before continuing. Update the recorded facts only where the new fictional evidence supports them.

```sh
cp examples/expedition/partial.json "$DEMO/next.json"
```

Validate the edited record, then append and export to a fresh filename.

```sh
cargo run --offline --locked --bin rules-tool -- validate-snapshot --snapshot "$DEMO/next.json"
cargo run --offline --locked --bin rules-tool -- history-append --history "$DEMO/history.json" --snapshot "$DEMO/next.json"
cargo run --offline --locked --bin rules-tool -- history-report --history "$DEMO/history.json" --output "$DEMO/next.md"
```

Existing reports and histories are never overwritten by creation or export. An append requires a valid history and refuses a busy sibling lock. See the [history guide](../../docs/expedition-history.md) for recovery limits and private source custody.
