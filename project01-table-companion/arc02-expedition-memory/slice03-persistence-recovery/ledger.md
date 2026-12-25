# Slice03 acceptance

Initial review at1257f5e: R01/R02/R05 reproduced; R03/R04/R06 require correction01. CDC independent review and Sofie's separate arc composition gate remain required.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| R01 | Typed versioned history preserves and selects records | Public parse/load/create/append, semantic roundtrip and date/ID controls | serious | Arc02 A03 | done | [CDC initial review](cdc-verification.md) | Existing snapshot schema reused |
| R02 | Safe explicit persistence and refusals preserve prior state | Real overwrite/lock/invalid/path controls and byte comparisons | correctness-grade | Arc02 A03/A05 | done | [CDC initial review](cdc-verification.md) | Atomic publication scope documented; no hidden writes |
| R03 | Human report and changes preserve knowledge/evidence | Actual and fictional readback, unknown/conflict/reference/earlier-unresolved controls | serious | Arc02 A04 | open | | Current options and conditional next actor; no invented events |
| R04 | Practical public/private workflow works without chat | Clean archive fictional route, ignored actual history/resume with direct entrypoint | serious | Usable increment | open | | Add third session without rewriting prior snapshots |
| R05 | Rust/privacy/previous rules and native gates survive | Eight-path audit, original hashes, current/MSRV exact archive gates | correctness-grade | Operator/A05/A06 | done | [CDC initial review](cdc-verification.md) | All28 previous tests remain active |
| R06 | Attributable self-review ready for independent arc assembly | Timely intake, exact revisions, sanitized report/private evidence and reconciliation | correctness-grade | Arc02 A07 | open | | CDC retrospective and composition report follow acceptance |
