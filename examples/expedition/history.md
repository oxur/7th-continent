# Fictional expedition history

These invented checkpoints demonstrate the manual reading route. Their dates, identities and evidence are fictional. The later record has partial coverage, so an omitted entry does not establish a loss.

1. [Complete checkpoint](complete.json) · 2040-02-29
2. [Partial checkpoint](partial.json) · 2040-03-01

Select either record, inspect its source registry and follow the evidence locators in the record. The fictional source is described in the JSON itself. Compare board placements and attachments, figure locations, hands, item groups, shared cards, piles and decisions. Notice how the partial record retains an unknown figure location and conflicting notes without choosing an answer.

From the checkout root, validate the selected record explicitly.

```sh
cargo run --offline --locked --bin rules-tool -- validate-snapshot --snapshot examples/expedition/complete.json
cargo run --offline --locked --bin rules-tool -- validate-snapshot --snapshot examples/expedition/partial.json
```

The check reports counts and coverage. It does not resolve the conflict or infer a change from missing coverage. For private source custody and reconciliation, follow the [manual history guide](../../docs/expedition-history.md).
