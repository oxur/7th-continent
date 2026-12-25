# Arc03 Slice01 correction01 CC closing report

## Intake before edits

The immutable correction prompt, current slice plan, ledger and CDC verification
were read in full at planning 1e85b599509d2c71caefbaecf2f246bab09cd34b.
The source was clean at 636227edaae1e8febdcd5953768f2927d55d7449 on
project01/arc03-table-assistant. The complete 7-record query-answers.json,
all three required topic texts and the affected grounded and binary test
functions were read. Pinned private pages 17 and 22 were visually inspected
read-only. The prior 133-file inventory was matched before edits. Private
custody locations and actual outputs are in separate private evidence.

The collaboration and Rust skill entrypoints, project-management wayfinder,
prompt-authoring Required reading and CC intake and Review readiness sections
were consulted. The original report's late recovery covered Rust TD-05/06/07
and CLI-01/05/14/15/26/27/35/37/55/56. Those extents were recovered in full
after initial implementation, so the original before-edit requirement failed.
They are loaded again for this correction, along with AP-06, EH-04, DC-05/08.
The initial failure remains recorded. No new API, loader, CLI, image build,
dependencies, private write or later-slice work is authorized.

## Corrective readback

- Q02 — The saving topic's Win, lose or leave section and printed p.22
  distinguish an applicable adventure-ending action consequence from an
  independent empty-deck Discard-origin Curse. Only the former tests whether
  all characters in the game were involved. Otherwise eliminate the involved
  subset. A blanket collective-ending statement would misrule the Curse case.
  Preserve formal suspension/resume and joining conditions.
- Q02 — States and life force, Drawing and discarding, pp.17–18 distinguish
  the ordinary deck-origin Curse from a discard-origin Curse. Put the former
  in the Action Discard Pile, with zero successes, no extra penalty and no
  retention. The discard is face up while the deck has cards. On exhaustion
  shuffle it face down and track origin. A deck-origin Curse remains harmless
  even if revealed later, while the discard-origin Curse with an empty deck
  ends play immediately. State loss precedes acquisition or replacement and
  prevention avoids it.
- Q02 — Items and crafting, Combine and use, pp.11–12, 17, 20–21 distinguishes
  Item-step payment to zero from direct loss to zero. Add p.17 to support the
  latter. Put p.19, p.17 and p.21 first for movement, Curse and saving
  respectively while retaining the other references and six unchanged
  rendering inputs. Real API and binary text/JSON tests will check these
  conditions and visual ordering with synthetic files.
- Q06 — Corrective intake and this readback precede edits. Preserve the
  original evidence and the four accepted rows. Only the presentation JSON and
  query tests may change. Run source native gates and exact-archive runtime
  checks with explicit root, retain previous full archive and population
  evidence, and recheck private custody. CDC independently decides closure.

## Delivered correction

Source e8905491a07e1c5d9f86f8ec190d1c16b987ee7f is clean after the
local two-path commit `fix(seventh): qualify endings and answer Curse disposal`.
Only rules/data/query-answers.json and tests/queries.rs changed.

- Q01 proposed-done, retained — The typed CLI and loader are unchanged.
- Q02 proposed-done — Saving now scopes the all-character condition to an
  applicable adventure-ending action consequence and separately states the
  empty-deck Discard-origin Curse loss. The Curse answer leads with its
  destination, preserves the face-up/face-down transition, origin across
  exhaustion and State acquisition conditions. The item brief cites p.17 for
  direct durability loss. The primary pages for movement, Curse and saving are
  19, 17 and 21, with other references retained.
- Q03 proposed-done, retained — Symbol and frame behavior is unchanged.
- Q04 proposed-done, retained — Printed odds and its 42 cells are unchanged.
- Q05 proposed-done, retained — Existing six rendering inputs, maintenance,
  history and private files remain unchanged.
- Q06 proposed-done — The corrective readback preceded edits. The original
  late-guide recovery remains a process failure. CDC owns independent closure.

## Verification and self-review

On the source checkout, with the same checkout-specific Cargo target, these
commands passed.

- `cargo fmt --all -- --check`
- `cargo check --offline --locked --all-targets`
- `cargo clippy --offline --locked --all-targets -- -D warnings`
- `cargo test --offline --locked` and `cargo +1.92 test --offline --locked`
- `RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked --no-deps`
- `cargo build --offline --locked --bins`

Both test runs passed 49/49, with zero ignored. No correction test failed.
The existing test functions remain active. The strengthened witnesses use
both public API and binary text/JSON, including source-page priority and
the independent loss conditions. Synthetic visual files verify page ordering.

The fresh exact-commit archive had no private files. Using the retained
source-built binaries with an explicit archive root, public maintenance
validation, both fictional snapshots and text/JSON queries for Curse, saving,
movement and crafting passed. Public validation reported 7 topics, 36 icons,
21 actions, 63 crops, 175 links and PublicOnly. Archive and populated JSON
matched after removing optional visual routes. Actual populated routes
prioritized the requested pages. The 133-file private SHA256 inventories
matched before and after. This archive check is a runtime/data check using
retained binaries. The earlier full archive compilation matrix and whole
population checks remain in the preserved initial evidence.

Self-review compared both changed files with the topic prose and printed
pages 17 and 22. The previous unqualified collective-ending claim is gone.
The independent Curse loss remains separate from action participation.
The tests require the actual destination and orientation in both output
formats and preserve the prior movement, item and action witnesses.
The original plan's broad collective-ending wording contributed to the
initial mistake. The corrected plan scopes it explicitly. No private data
or image contents were added to tracked files.
