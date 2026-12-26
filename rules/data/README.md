# Data contract

These UTF-8 JSON files describe the same rules as the [reference](../README.md). They carry facts and links for later consumers. The offline Rust validation library and private builder check these files at runtime. IDs are stable lowercase dotted names with kebab-case components. Do not derive an ID from an adventure card number.

## Version and references

Files have an integer `schema_version` of 1 unless noted below. Consumers must reject unsupported versions before using records. Reject duplicate keys and unresolved references. IDs are globally unique across sources, topics, icons, actions and the odds object. A source reference has exactly `source_id`, `pdf_page`, `printed_page` and `locator`. The source ID resolves in sources.json. Pages are one-based, 1–24 for this source. Printed and PDF pages coincide on numbered pages. A cover reference may have a null printed page. Locators identify sections or examples. Preserve references when presenting claims.

Paths use POSIX separators relative to `rules/` and must stay within it. They name existing tracked Markdown. ID arrays contain strings resolving to records. Aliases are search hints and may overlap, such as “fire” for an action and a resource. Resolve by record type and context, and present alternatives when ambiguous. An absent match remains unknown.

## Files

- `sources.json` has `schema_version` and `sources`. Each source has `id`, `title`, `language`, `sha256` and `page_count`.
- `topics.json` has `schema_version` and `records`. Each record has `id`, `title`, `aliases`, `path`, `source_refs` and `related_ids`.
- `icons.json` has the same envelope. Each record has `id`, `name`, `aliases`, `appearance`, `meaning`, `conditions`, `confusions`, `source_refs` and `related_ids`.
- `actions.json` has the same envelope. Each record has `id`, `name`, `aliases`, `appearance`, `rule_ids` and `source_refs`. Descriptive labels help identify pictured glyphs. They do not define new actions. A white action square and a brown matching-effect square have different roles.
- `odds.json` is one object with `schema_version`, `id`, `source_refs`, `drawn_cards`, `required_successes`, `percentages`, `assumptions` and `limitations`. Rows follow required successes and columns follow drawn cards. A number is a printed integer percentage. Null means visibly unprinted, and an out-of-range query has no value. Preserve both as unknown. Do not interpolate or present these as current-deck probabilities.

Text fields are nonempty strings. Plural alias, condition, confusion, reference and ID fields are arrays as applicable. Source references and action rule IDs are nonempty. The odds assumptions and limitations are nonempty string arrays. Changes to field meaning or shape require a new version and explicit consumer support.

## Crop locations

`crops.json` has `schema_version`, `source_id` and `crops`. Each crop has `id`, `kind`, `page`, `bounds`, `label` and `rule_ids`. Kinds are icon, action and example. Every icon and action has one crop, alongside six named examples. Bounds are normalized `[x0,y0,x1,y1]` on the displayed page from the top left, with positive area within the unit square. Pages are one-based. Labels describe the pictured context and rule IDs resolve to topics. Images are generated privately by the [visual guide](../visual-guide.md).

## Query presentation

`query-answers.json` schema_version 1 has seven records with exactly
`id`, `summary`, `conditions` and `source_refs`. IDs cover the topic
records exactly once. Text and conditions must be nonblank and references
follow the same source/page rules as the other records. The query library
validates these concise briefs when loading a reference. The topic Markdown
remains the underlying reference.

Schema version 2 retains those seven records and adds a nonempty `focused`
array. Each focused record has exactly `topic_id`, `phrases`, `summary`,
`conditions` and `source_refs`. The topic ID must resolve to a broad topic.
Phrases and conditions are nonempty strings in nonempty arrays. Phrases must
be unique after case and punctuation normalization and cannot equal a
canonical topic ID or title. Exact focused phrases take priority over broad
aliases, while canonical IDs and titles retain their broad answers. Other
queries use the existing alias and token search. References follow the same
page rules as broad briefs. Both query loading and checkout validation check
this contract. Schema 1 remains readable without a focused field. Reply JSON
remains schema 1.

These presentation records are not among the six rendering inputs. A change
only to query presentation does not require rebuilding an edition. Changes to
any of the six rendering inputs, including icon metadata, require a fresh
edition under the [visual guide](../visual-guide.md). See [table queries](../../docs/seventh.md).

## Symbol presentation

The optional `symbol-queries.json` has `schema_version` 1 and nonempty
`answers` and `queries` arrays. An answer has exactly `id`, `summary`,
`conditions` and `source_refs`. Its ID must resolve to an icon or action
and occur once. A query has exactly `phrases`, `status`, `candidate_ids`,
`uncertainties` and `source_refs`. Status is `unknown` or `ambiguous`.
Candidates must be distinct existing icon or action IDs. An ambiguous query
needs at least two. Unknown candidates provide context and do not establish
a glyph identity. Phrases must be unique after case and punctuation
normalization and cannot equal an ID or name. Text arrays are nonempty.
References follow the page contract above. Public text must be nonblank
and free of terminal controls. Reject unknown or duplicate fields.

Icon and action IDs must match exactly, ignoring case and surrounding
whitespace. An unknown dotted `icon.` or `action.` ID stays unknown.
Natural words remain searchable. Exact names precede checked phrases,
followed by ordinary aliases and token matching. An absent file preserves
the older presentation behavior.
Both query loading and checkout validation reject a malformed supplied file.
This presentation file is outside the six rendering inputs.
