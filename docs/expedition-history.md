# Reading an expedition history

A checkpoint records what the table knows at a particular time. Select a dated snapshot, trace its evidence and validate it before using it to rebuild the table. The players make the decisions. A photograph alone does not establish a formal save.

## Record and reconcile by hand

1. Preserve the original journal and voluntarily supplied photographs in their existing private location. Work on copies in the ignored `expedition/` directory. Keep source names, dates, photographs and personal state out of Git.
2. List the copies in a private source manifest with stable IDs, relative paths, byte sizes, SHA-256 hashes and source kinds. Keep journal bytes intact even when their contextual links point outside the copied set.
3. Read the journal and inspect the relevant parts of each photograph at useful resolution. Record the source ID and a locator for each claim. Distinguish direct observations, reports, inferences and house conventions. Use accepted topic IDs for rule context.
4. Give each discovered physical card a stable local ID when the evidence supports continuity. Preserve three-digit printed references separately. Record board placements, attachments, figures, holdings, shared material, piles and decisions using the [snapshot format](expedition-format.md). Keep unbuilt plans in hand and built item groups in inventory.
5. Mark unobserved fields unknown and incomplete collections partial. An empty partial collection establishes no absence. Preserve conflicting alternatives with their own evidence. A later photograph can establish a later position or holding without proving an earlier position or a new acquisition.
6. Compare the sources again. Keep unresolved actions separate from reported outcomes. Record future numbers as references until the relevant cards are actually revealed. Describe table practices separately from printed rules. Retain a private reconciliation of disagreements and gaps.

## Select and check

The optional `expedition/` directory may contain a private chronological entrypoint, snapshots, source copies and reconciliation. From the checkout root, select a snapshot and run the read-only check with its explicit path.

```sh
cargo run --offline --locked --bin rules-tool -- validate-snapshot --snapshot PATH
```

For a public walkthrough, follow the [fictional history](../examples/expedition/history.md). Validation checks structure, references and knowledge states. It does not establish the accuracy of a transcription, execute actions, infer hidden contents or certify an in-game save. Compare the original evidence before setting up the table.
