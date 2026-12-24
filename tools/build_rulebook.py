"""Build a private, deterministic illustrated reference from the pinned owner PDF."""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import re
import sys
import tempfile

import fitz

ROOT = Path(__file__).resolve().parent.parent
SOURCE_ID = "rulebook-en-2017"
SOURCE_SHA = "4f7f252f3b13e221c2172daef4f4c3228ec80a68dd751875b499852b86c3fd36"
INPUTS = tuple(f"rules/data/{n}.json" for n in
               ("actions", "crops", "icons", "odds", "sources", "topics"))
EXAMPLES = {"example.action-worked": 13, "example.printed-odds": 13,
            "example.state-acquisition": 16, "example.movement-reachability": 19,
            "example.item-combination": 20, "example.save-resume": 21}
PAGE_SCALE = 1.5
CROP_SCALE = 6


def digest(data):
    return hashlib.sha256(data).hexdigest()


def require(condition, message):
    if not condition:
        raise ValueError(message)


def unique_pairs(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, f"duplicate JSON key {key}")
        result[key] = value
    return result


def shape(obj, keys):
    require(isinstance(obj, dict) and set(obj) == set(keys.split()), f"expected fields {keys}")


def text(value):
    return isinstance(value, str) and bool(value.strip())


def load_inputs(root):
    data = {}
    for name in INPUTS:
        path = root / name
        try:
            value = json.loads(path.read_text(encoding="utf-8"), object_pairs_hook=unique_pairs)
            require(isinstance(value, dict) and type(value.get("schema_version")) is int
                    and value["schema_version"] == 1, "unsupported schema")
            data[path.stem] = value
        except (OSError, ValueError) as error:
            raise ValueError(f"{name}: {error}") from error
    shape(data["sources"], "schema_version sources")
    sources = data["sources"]["sources"]
    require(isinstance(sources, list) and len(sources) == 1, "source population")
    shape(sources[0], "id title language sha256 page_count")
    source = sources[0]
    require(source["id"] == SOURCE_ID and source["sha256"] == SOURCE_SHA
            and source["page_count"] == 24 and source["language"] == "en"
            and text(source["title"]), "unsupported source")
    ids = {}
    for kind, count, fields in (
        ("topics", 7, "id title aliases path source_refs related_ids"),
        ("icons", 36, "id name aliases appearance meaning conditions confusions source_refs related_ids"),
        ("actions", 21, "id name aliases appearance rule_ids source_refs"),
    ):
        shape(data[kind], "schema_version records")
        records = data[kind]["records"]
        require(isinstance(records, list) and len(records) == count, f"{kind} population")
        ids[kind] = set()
        for record in records:
            shape(record, fields)
            id_ = record["id"]
            prefix = {"topics": "rule", "icons": "icon", "actions": "action"}[kind]
            require(isinstance(id_, str) and re.fullmatch(prefix + r"\.[a-z0-9]+(?:-[a-z0-9]+)*", id_)
                    and id_ not in ids[kind], f"invalid {kind} ID")
            ids[kind].add(id_)
            for key in ("title", "name", "appearance", "meaning", "path"):
                if key in record:
                    require(text(record[key]), f"{id_}: empty {key}")
            for key in ("aliases", "conditions", "confusions", "rule_ids", "related_ids"):
                if key in record:
                    values = record[key]
                    require(isinstance(values, list) and all(text(v) for v in values)
                            and (key == "related_ids" or bool(values)), f"{id_}: {key}")
            refs = record["source_refs"]
            require(isinstance(refs, list) and refs, f"{id_}: references")
            for ref in refs:
                shape(ref, "source_id pdf_page printed_page locator")
                n = ref["pdf_page"]
                require(ref["source_id"] == SOURCE_ID and type(n) is int and 1 <= n <= 24
                        and (ref["printed_page"] == n or (n == 1 and ref["printed_page"] is None))
                        and text(ref["locator"]), f"{id_}: invalid reference")
            if kind == "topics":
                require(record["path"] == f"topics/{id_[5:]}.md"
                        and (root / "rules" / record["path"]).is_file(), f"{id_}: topic path")
    for kind in ("topics", "icons", "actions"):
        for record in data[kind]["records"]:
            require(set(record.get("rule_ids", record.get("related_ids", []))) <= ids["topics"],
                    f'{record["id"]}: unknown topic')
    odds = data["odds"]
    shape(odds, "schema_version id source_refs drawn_cards required_successes percentages assumptions limitations")
    require(odds["drawn_cards"] == list(range(1, 7))
            and odds["required_successes"] == list(range(1, 8))
            and isinstance(odds["percentages"], list) and len(odds["percentages"]) == 7
            and all(isinstance(row, list) and len(row) == 6 and
                    all(v is None or type(v) is int and 0 <= v <= 100 for v in row)
                    for row in odds["percentages"]), "invalid odds")
    crops = data["crops"]
    shape(crops, "schema_version source_id crops")
    require(crops["source_id"] == SOURCE_ID and isinstance(crops["crops"], list), "crop source")
    expected = ids["icons"] | ids["actions"] | set(EXAMPLES)
    found = set()
    for crop in crops["crops"]:
        shape(crop, "id kind page bounds label rule_ids")
        id_ = crop["id"]
        require(isinstance(id_, str) and id_ in expected and id_ not in found, "invalid crop ID")
        found.add(id_)
        kind = "icon" if id_ in ids["icons"] else "action" if id_ in ids["actions"] else "example"
        require(crop["kind"] == kind and type(crop["page"]) is int and 1 <= crop["page"] <= 24
                and (kind != "example" or crop["page"] == EXAMPLES[id_]) and text(crop["label"]),
                f"{id_}: invalid crop context")
        bounds = crop["bounds"]
        require(isinstance(bounds, list) and len(bounds) == 4
                and all(type(v) in (int, float) and math.isfinite(v) for v in bounds)
                and 0 <= bounds[0] < bounds[2] <= 1 and 0 <= bounds[1] < bounds[3] <= 1,
                f"{id_}: invalid bounds")
        rules = crop["rule_ids"]
        require(isinstance(rules, list) and rules and all(isinstance(r, str) and r in ids["topics"] for r in rules),
                f"{id_}: invalid topic")
    require(found == expected, "missing required crops")
    return data


def destination(root, output):
    local = root / ".local"
    path = Path(output)
    if not path.is_absolute():
        path = root / path
    require(path.parent == local and re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_-]*", path.name),
            "output must be a simple direct child of .local")
    require(not local.is_symlink() and (not local.exists() or local.is_dir()), ".local must be a real directory")
    require(not os.path.lexists(path), "output already exists")
    return path


def fenced(text_):
    longest = max((len(x) for x in re.findall(r"`+", text_)), default=0)
    fence = "`" * max(3, longest + 1)
    return f"{fence}text\n{text_}\n{fence}\n"


def label(s):
    return re.sub(r"([\\\[\]*_\x60<>])", r"\\\1", s.replace("\n", " "))


def write(path, contents):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(contents, encoding="utf-8")


def render(doc, data, stage, root):
    crops = data["crops"]["crops"]
    topics = data["topics"]["records"]
    topic_by_id = {t["id"]: t for t in topics}

    def topic_link(id_, prefix):
        topic = topic_by_id[id_]
        return f'[{label(topic["title"])}]({prefix}rules/{topic["path"]})'

    for n, page in enumerate(doc, 1):
        page_dir = stage / "pages"
        page_dir.mkdir(exist_ok=True)
        page.get_pixmap(matrix=fitz.Matrix(PAGE_SCALE, PAGE_SCALE), alpha=False).save(page_dir / f"page-{n:02}.png")
        ids = {t["id"] for t in topics if any(r["pdf_page"] == n for r in t["source_refs"])}
        ids.update(id_ for c in crops if c["page"] == n for id_ in c["rule_ids"])
        routes = "\n".join(f"- {topic_link(id_, '../../../')}" for id_ in sorted(ids))
        text_ = page.get_text()
        body = (f"# Rulebook page {n}\n\n[Edition index](../README.md) · "
                f"[Full page image](page-{n:02}.png)\n\n{routes}\n\n"
                "## Searchable extraction\n\nExtraction can omit symbols and mix columns. "
                "Consult the page image and physical card.\n\n" + fenced(text_))
        write(page_dir / f"page-{n:02}.md", body)
    for c in crops:
        page = doc[c["page"] - 1]
        w, h = page.rect.width, page.rect.height
        x0, y0, x1, y1 = c["bounds"]
        clip = fitz.Rect(x0*w, y0*h, x1*w, y1*h)
        crop_dir = stage / "crops"
        crop_dir.mkdir(exist_ok=True)
        page.get_pixmap(matrix=fitz.Matrix(CROP_SCALE, CROP_SCALE), clip=clip, alpha=False).save(crop_dir / f'{c["id"]}.png')

    def page_link(n):
        return f"[p. {n}](pages/page-{n:02}.md)"

    def crop_link(c):
        return f'[crop](crops/{c["id"]}.png)'

    topic_lines = ["# Topics", "", "[Edition index](README.md)", ""]
    for topic in topics:
        pages = sorted({r["pdf_page"] for r in topic["source_refs"]})
        linked = [c for c in crops if topic["id"] in c["rule_ids"]]
        topic_lines.append(f'## {label(topic["title"])} · `{topic["id"]}`')
        topic_lines.append(f'{topic_link(topic["id"], "../../")} · ' + ", ".join(map(page_link, pages)))
        topic_lines.extend(f'- {label(c["label"])} · {page_link(c["page"])} · {crop_link(c)}' for c in linked)
        topic_lines.append("")
    write(stage / "topics.md", "\n".join(topic_lines))
    for filename, kinds, title in (("icons.md", {"icon", "action"}, "Icon and action pictures"),
                                    ("examples.md", {"example"}, "Worked examples")):
        lines = [f"# {title}", "", "[Edition index](README.md)", ""]
        if filename == "icons.md":
            lines.extend(["| Picture | Name | Sources |", "|---|---|---|"])
        for c in sorted(crops, key=lambda c: c["id"]):
            if c["kind"] in kinds:
                routes = ", ".join(topic_link(id_, "../../") for id_ in c["rule_ids"])
                if filename == "icons.md":
                    picture = f'[![{label(c["label"])}](crops/{c["id"]}.png)](crops/{c["id"]}.png)'
                    lines.append(f'| {picture} | `{c["id"]}` · {label(c["label"])} | {page_link(c["page"])} · {crop_link(c)} · {routes} |')
                else:
                    lines.append(f'- `{c["id"]}` · {label(c["label"])} · {page_link(c["page"])} · {crop_link(c)} · {routes}')
        write(stage / filename, "\n".join(lines) + "\n")
    pages = "\n".join(f"- {page_link(n)}" for n in range(1, 25))
    write(stage / "README.md", "# Private illustrated rulebook\n\n"
          "[Topics](topics.md) · [Icons and actions](icons.md) · [Examples](examples.md)\n\n"
          "The owner’s PDF is authoritative for the printed rule. Extracted text may be incomplete. "
          "Physical card text takes precedence.\n\n## Pages\n\n" + pages + "\n")
    files = [{"path": p.relative_to(stage).as_posix(), "sha256": digest(p.read_bytes())}
             for p in sorted(stage.rglob("*")) if p.is_file()]
    inputs = [{"path": p, "sha256": digest((root / p).read_bytes())} for p in INPUTS]
    manifest = dict(schema_version=1, source_id=SOURCE_ID, source_sha256=SOURCE_SHA,
                    page_count=24, inputs=inputs, files=files)
    write(stage / "manifest.json", json.dumps(manifest, indent=2, ensure_ascii=False) + "\n")


def build(pdf, output=".local/rulebook", root=ROOT):
    require(fitz.VersionBind == "1.26.7", "PyMuPDF 1.26.7 is required")
    dest = destination(root, output)
    data = load_inputs(root)
    pdf = Path(pdf)
    require(digest(pdf.read_bytes()) == SOURCE_SHA, "PDF SHA-256 does not match the pinned edition")
    with fitz.open(pdf) as doc:
        require(len(doc) == 24 and all(p.rotation == 0 for p in doc), "PDF page count or rotation")
        dest.parent.mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(prefix=".build-", dir=dest.parent) as tmp:
            stage = Path(tmp) / "edition"
            stage.mkdir()
            render(doc, data, stage, root)
            destination(root, output)
            stage.rename(dest)
    return dest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pdf", required=True, type=Path)
    parser.add_argument("--output", default=".local/rulebook")
    args = parser.parse_args()
    try:
        print(f"Built {build(args.pdf, args.output)}")
    except (OSError, ValueError, RuntimeError, TypeError, KeyError) as error:
        print(f"Build failed: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
