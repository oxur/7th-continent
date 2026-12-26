# Project02 Arc03 Slice02 · CC correction01 proposed close

Current status — correction01 proposed done at ef43b4c. CDC owns independent disposition.

## Historical intake

Source e6585b68614771d6a7ff254c6748b35f5c8fbd05, clean project02/arc03-rulings. Planning e5c08b5f4bd8bff497f9c2cd17bdd3b41aec44cb. Correction prompt SHA256 cdb6337340035138b9cf73b15f2581ece7227968f233daba10ac9ed936d78dcc. Initial report preserved verbatim at SHA256 0d4cad6efd08e85f0290853fbacdea3e452e89ea4c75c45d274f759a64d7f357.

Read the complete correction, current slice plan/ledger/CDC verification, initial report, AGENTS, symbols helper, symbol JSON and symbol tests. Checked the complete lookup and render dispatch, primary icon metadata, CLI guide and data contract. Viewed pinned pp. 12, 16, 17, 24 and all other symbol citation pages 5, 6, 10, 11, 14, 15, 21 directly. Retained prior complete reading after checking unchanged framework, Rust and project-management guidance. The initial report's pending header is historical. Its proposed close and earlier failed readings remain preserved.

## Contract readback

F01 — src/query.rs currently checks exact IDs, then normalized names, checked phrases, aliases and tokens. Missing IDs can reach the last stages. A namespace followed by a dot requests an exact ID, case-insensitively. Unknown IDs must return unknown without an answer or token fallback. Natural words and the separate 'icon banish' phrase remain searchable. Test punctuation, case, every real ID and API/CLI.

F02 — p.16 covers State, indirect numbers and discard. P.17 contains Banish a card and green-to-gold replacement. Remove the p.16 locator and check each new symbol reference against its page. Preserve ordinary banishment versus replacement.

F03 — Primary icons metadata and the overlay must both make inventory durability conditional on inventory use. Pp. 12 and 24 support matching effects in their printed contexts; pp. 11 and 21 explain inventory use. Preserve eligible hand, Permanent and Quest effects and banner base-plus-value. Regenerate and inspect the private edition, including manifest and routes.

Prior 8db78e6 and e6585b6 proposals remain held. The first had banishment, banner and frame errors. The second added a special phrase without the general ID guard, retained an incorrect p.16 reference and left the primary inventory imperative unconditional. Green gates did not establish correctness. Preserve both candidates and all receipts. No source changes preceded this intake.

## Final proposed disposition

Source ef43b4c4f7719cca046c6a43e892470916e26957 is clean on project02/arc03-rulings. The named six-path commit is “fix(seventh): enforce exact icon IDs and grounded metadata”.

F01 — Dotted icon/action requests now require an exact existing ID, ignoring case and surrounding whitespace. Missing IDs return unknown without candidates or an answer. Tests exercise every real ID and missing IDs with case and punctuation variations through API and CLI. Natural decipher, cuneiform, green-to-gold and the separate icon banish guidance still work.

F02 — The banishment query cites only p. 17. A rejecting test checks the precise page and locator. All new symbol locators were checked against the pinned pages.

F03 — Primary matching-effect metadata makes inventory use conditional. The overlay retains eligible non-item effects. Primary and overlay banner wording retain base or base plus value. A public fixture without the optional overlay verifies primary behavior in text and JSON. The fresh edition manifest matches the corrected icon metadata hash. Its generated matching-effect and banner rows lead to the checked crops and page 24. The index displays labels and routes, while the query displays meaning and conditions.

Source and exact-archive gates passed offline with 99 native tests and one doctest on current Rust and 1.92. Formatting, all-target check, Clippy with warnings denied, rustdoc with warnings denied, bins, reference validation and optimized release passed. All 98 prior checks remain. The fresh real edition validated with zero rendering warnings and 87/87 PNGs match the accepted edition.

All 17 design prompts ran in both formats on public and illustrated roots. The ten rule answers match baseline byte for byte. Public results on the damaged-private root match the public-only root. Printed/model odds, tally and deck ran across all three roots. Fictional state, card, map and reachable succeeded, with bounded failures on damaged history. Input-tree hashes matched before and after.

The earlier candidates, reports, editions and failed readings remain preserved. No planning edits, merge, push, private-original writes or new dependencies. F01–F03 and V01–V06 are proposed done for independent review.
