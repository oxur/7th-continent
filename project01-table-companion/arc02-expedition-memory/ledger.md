# Arc 02 acceptance

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| A01 | Versioned Rust snapshot supports complete and partial knowledge | Inspect Slice 01 disposition, fixture and invalid cases | serious | Model | done | [CDC acceptance](slice01-expedition-model/cdc-verification.md#correction01-disposition--accepted), [slice ledger](slice01-expedition-model/ledger.md) |7/7 at f802e26; original failures preserved |
| A02 | Two private dated snapshots preserve evidence and uncertainty | Compare both sessions with journals and photographs, reconcile discrepancies | serious | History | done | [Slice02 CDC acceptance](slice02-session-history/cdc-verification.md#correction01-disposition--accepted), [ledger](slice02-session-history/ledger.md) | Six rows closed at unchanged0f915e5 plus corrected private records; failures preserved |
| A03 | Durable offline recovery and extension | Round-trip, append and reload with failure and overwrite controls | serious | Recovery | open | [Slice03 assignment](slice03-persistence-recovery/cc-prompt.md), [ledger](slice03-persistence-recovery/ledger.md) | Initial review1257f5e: storage/native rows reproduced; report correction01 required; final composition pending |
| A04 | Returning player can identify the board, holdings, changes and choices | Inspect generated Markdown and diff against actual inputs, including unknowns and save type | serious | Composition | open | | |
| A05 | Private material stays private and spoilers stay hidden | Audit both branches, synthetic fixtures, output paths and unobserved references, compare original hashes | serious | Project | open | | |
| A06 | Rust-only integration preserves Arc 01 and supports later consumers | Locked offline native gates, public and private paths, real rule references, MSRV and docs | correctness-grade | Project | open | | |
| A07 | All findings reconciled and handed up | Review all slice ledgers, CDC records, retrospectives, arc report and outstanding limits | correctness-grade | Governance | open | | |
| A08 | Sofie accepts integrated result independently | Exact source and planning commits, fresh public and private walkthrough and verdict | serious | Authority | open | | |
