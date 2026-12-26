# Visual guide

Start with the [quick reference](quick-reference.md), [icon key](icons.md) or [topic index](index.md). Their printed page references work with the owner's English Rulebook.pdf. The physical card takes precedence over the book. An unseen card remains unknown.

## Open the private edition

If `.local/rulebook/README.md` exists, open it from the checkout. Its topics, icons and examples link to private page images and crops. Each page also has searchable extracted text. Extraction can omit symbols and mix columns, so check the image for a ruling.

## Build and check

From the checkout root, with Rust 1.92 or newer and the pinned Cargo dependencies cached, run

```sh
cargo run --offline --locked --release --bin rules-tool -- build --pdf "/path/to/Rulebook.pdf"
cargo run --offline --locked --release --bin rules-tool -- validate
```

The tool checks the pinned English 2017 PDF hash and page count. It writes only to a new direct child of `.local/`. If the default already exists, keep it and choose an unused peer with `--output .local/rulebook-repeat`. Compare complete editions with

```sh
cargo run --offline --locked --release --bin rules-tool -- compare --left .local/rulebook --right .local/rulebook-repeat
```

For another working directory, supply `--root /path/to/checkout` before the subcommand and use `--manifest-path /path/to/checkout/Cargo.toml` with Cargo. The output and relative comparison paths are anchored to the selected checkout. The PDF path is supplied explicitly. Existing outputs are refused and the PDF is never altered. If no edition is available, open the owner's PDF at the printed page cited in the public reference.

The build contains private images and extracted text. Keep it in the ignored local directory. Do not commit the PDF, images, photos, journals or personal state. The builder does not inspect the adventure deck. Validation checks public files and also validates the default private edition when present. A partial or stale edition fails validation.

For a shape you cannot name, use the checked page or crop route returned by
`seventh icon`. Compare the frame as well as the picture. The letter-like
marks on p. 5 sit in a brown matching-effect square. The crossed utensils
on p. 10 sit in a white action square. A plain fog arrow on p. 6 does not
record a performed action. Compare the Permanent event on p. 15 and the
action frames on p. 24. An eye in an illustration does not establish an
action glyph. [Book pp. 5–6, 10–11, 15, 24](icons.md)
