# Reading an expedition history

A checkpoint records what the table knows at a particular time. The generated resume helps players recover the recorded layout and decide what to do next. A photograph alone does not establish a formal save.

## Record and reconcile

1. Preserve original journals and voluntarily supplied photographs in their private location. Work on copies in the ignored `expedition/` directory. Keep source names, dates, photographs and personal state out of Git.
2. List copies in a private source manifest with stable IDs, relative paths, byte sizes, SHA-256 hashes and source kinds. Keep journal bytes intact when contextual links point outside the copied set.
3. Read the journal and inspect relevant photograph regions. Record source IDs and locators for claims. Distinguish observations, reports, inferences and house conventions. Use accepted topic IDs for rule context.
4. Give discovered physical cards stable local IDs when evidence supports continuity. Preserve three-digit printed references separately. Record board placements, attachments, figures, holdings, shared material, piles and decisions using the [snapshot format](expedition-format.md). Keep unbuilt plans in hand and built groups in inventory.
5. Mark unobserved fields unknown and incomplete collections partial. An empty partial collection establishes no absence. Preserve conflicting alternatives with their own evidence. A later photograph can establish a later position without proving an earlier position or acquisition.
6. Compare sources again. Keep unresolved actions separate from reported outcomes. Record future numbers as references until cards are revealed. Describe table practices separately from printed rules. Retain a private reconciliation of disagreements and gaps.

## Create and read a history

From the checkout root, the [fictional walkthrough](../examples/expedition/history.md) demonstrates the complete workflow. The global `--root` selects the rules checkout. Input and output paths are explicit and relative to the current directory unless absolute. Choose a new filename for each report.

```sh
cargo run --offline --locked --bin rules-tool -- history-create --history expedition/history.json --snapshot expedition/snapshots/session-001.json
cargo run --offline --locked --bin rules-tool -- history-append --history expedition/history.json --snapshot expedition/snapshots/session-002.json
cargo run --offline --locked --bin rules-tool -- history-report --history expedition/history.json --output expedition/resume.md
```

Open the report directly for the compact table overview, current options and historical unresolved cue. Detailed records, provenance and changes follow. The change section separates factual differences from evidence updates and source catalogue changes. To select an earlier record, pass its exact snapshot ID with `--snapshot ID` and choose a new output path. For a new session, write and validate a new snapshot, then append it. Earlier records remain intact. Dates must be nondecreasing and IDs unique. Same-day records follow append order.

The overview shares its selected-checkpoint projection with `seventh state
--short`. Physical links and known event attachments ground choices. Number
references alone do not establish locations. Earlier unresolved observations
retain their checkpoint identity and evidence even when local IDs repeat.
The [resume walkthrough](../examples/expedition/resume.md) demonstrates the
short view and a fresh report with two fictional checkpoints.

To compare recorded walking choices at a selected checkpoint, use
`seventh --history PATH --checkpoint ID reachable`. Omit the checkpoint
for the latest entry. The [walking walkthrough](../examples/expedition/destinations.md)
shows individual checks and hypothetical origins on a fictional snapshot.
Events and fog are not walking destinations.

```sh
cargo run --offline --locked --bin rules-tool -- validate-snapshot --snapshot expedition/snapshots/session-003.json
cargo run --offline --locked --bin rules-tool -- history-append --history expedition/history.json --snapshot expedition/snapshots/session-003.json
cargo run --offline --locked --bin rules-tool -- history-report --history expedition/history.json --output expedition/resume-003.md
```

The library offers `history::parse_history`, `load_history`, `create_history`, `append_snapshot`, `render_report` and `export_report`. A validated history exposes read-only `snapshots()` and `select(None)` or `select(Some(id))`. Validation checks structure and rule references against the selected root. It cannot verify a transcription, execute actions, identify hidden contents or certify a formal save. Review evidence before setting up the table.

## Safe writes and recovery

Creation and report export refuse existing destinations. Append requires a valid regular history and preserves the previous bytes on ordinary failures before publication. Missing parents and symlink destinations are refused. History writers use a sibling `.lock` file and fail immediately when it exists. A crashed process can leave a lock. Confirm no writer is active and inspect the history before deliberately removing a stale lock. Keep a separate private backup before recovery. Never replace an unknown file to retry.

Writes use a synced temporary file in the destination directory, then publish the complete file. The lock coordinates cooperating writers. The workflow cannot guarantee power-loss durability or protection against hostile filesystem races. A successful write may be followed by a receipt warning if stdout fails. Check the destination before retrying.

Reports contain private table information. Keep them in the ignored directory. Source labels and locators are rendered as literal metadata and are never opened. Partial coverage, conflicts and omitted observations do not establish losses, acquisitions, movements or resolved questions. Players decide what happens next.
