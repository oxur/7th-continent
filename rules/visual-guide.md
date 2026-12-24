# Visual guide

Start with the [quick reference](quick-reference.md), [icon key](icons.md) or [topic index](index.md). Their printed page references work with the owner's English Rulebook.pdf. The physical card takes precedence over the book. An unseen card remains unknown.

## Open the private edition

If `.local/rulebook/README.md` exists, open it from the checkout. Its topics, icons and examples link to the corresponding private page images and crops. Each page also has searchable extracted text. Extraction can omit symbols and mix columns, so check the image for a ruling.

To build it, use the owner's verified English 2017 PDF and PyMuPDF 1.26.7 as listed in [requirements](../tools/requirements.txt). From the checkout run

```sh
python3 tools/build_rulebook.py --pdf "/path/to/Rulebook.pdf"
```

The tool checks the PDF hash and page count. It writes only to a new directory under `.local/`. If the default already exists, keep it and choose an unused peer with `--output .local/rulebook-repeat`. The default remains `.local/rulebook`. The tool refuses existing outputs and never alters the PDF. If no edition is available, open the owner's PDF at the printed page cited in the public reference.

The build contains private images and extracted text. Keep it in the ignored local directory. Do not commit the PDF, images, photos, journals or personal state. The builder does not inspect the adventure deck.

## Check the checkout

With the pinned dependencies already cached, run `cargo test --offline --locked -- --nocapture`. The validation library checks the public reference in a plain checkout and also validates the default private edition when present. A partial or stale edition fails validation. A peer build can be compared separately and does not replace the default.
