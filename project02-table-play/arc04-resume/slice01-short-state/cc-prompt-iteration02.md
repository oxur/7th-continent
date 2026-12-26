# Slice01 · Numbered addendum 02 · Box the summary payload

2026-12-26 · Implementation representation correction during active work. Original [assignment](cc-prompt.md) and [history addendum](cc-prompt-iteration01.md) remain preserved. Same scope, roles, eligible paths, six rows, privacy and gates. Read and record this bounded additive intake before dependent edits.

CC reports Clippy rejects the large `StateSummary(StateAnswer)` variant. The original recipe chose an unboxed public variant while adjacent large answer variants already use Box. CDC corrects that author decision: use `Answer::StateSummary(Box<StateAnswer>)`, consistent with `Answer::State`. Do not add an allow for large_enum_variant. The required `state_short() -> Reply`, serialized state_summary kind, complete typed payload, schema/fields and every human behavior stay unchanged. This is an explicitly additive public API before first acceptance, not a JSON format change.

Adjust only the necessary variant construction and renderer borrowing in the existing eligible files; all previously binding tests and compatibility checks remain. Preserve the initial lint failure and record why the representation changed. Rerun affected and exact-final gates, then the fresh archive and consumer checks as already assigned. No new feature, file or acceptance row.
