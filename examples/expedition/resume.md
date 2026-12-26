# Resume a fictional table

The shore and ridge are fictional. The first sketch records a shore option, a
reported bell action, an unassigned compass and a conditional convention. The
second sketch changes the figures' positions. The earlier question stays open
in its own checkpoint. Neither sketch establishes unrecorded action availability.

From the checkout root, create a fresh temporary directory and history.

```sh
DEMO=$(mktemp -d)
cargo run --offline --locked --bin rules-tool -- history-create --history "$DEMO/history.json" --snapshot examples/expedition/resume-001.json
cargo run --offline --locked --bin rules-tool -- history-append --history "$DEMO/history.json" --snapshot examples/expedition/resume-002.json
cargo run --offline --locked --bin seventh -- --history "$DEMO/history.json" state --short
cargo run --offline --locked --bin seventh -- --history "$DEMO/history.json" --checkpoint snapshot.resume-001 state --short
cargo run --offline --locked --bin seventh -- --history "$DEMO/history.json" card card.b
cargo run --offline --locked --bin rules-tool -- history-report --history "$DEMO/history.json" --output "$DEMO/resume.md"
```

Compare the current figures with the earlier sketch. Check the ridge card for
the attached bell observation. The inferred deck count remains labelled and
the compass holder is unknown. Use `state` for the detailed human view or
`--json state --short` for the complete typed state payload. Open the report
for detailed evidence and changes. Choose a fresh output filename for each
export. Keep real histories and reports in the ignored `expedition/` directory.
