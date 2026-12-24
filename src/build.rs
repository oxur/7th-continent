use crate::{
    ValidationError,
    data::{self, Crop, Data},
    edition, invalid, links, pdf,
};
use hayro::RenderCache;
use std::{
    fs,
    path::{Path, PathBuf},
    time::Instant,
};

fn io(path: &Path, source: std::io::Error) -> ValidationError {
    ValidationError::Io {
        path: path.to_owned(),
        source,
    }
}
fn write(path: &Path, bytes: impl AsRef<[u8]>) -> Result<(), ValidationError> {
    fs::write(path, bytes).map_err(|e| io(path, e))
}
fn mkdir(path: &Path) -> Result<(), ValidationError> {
    fs::create_dir(path).map_err(|e| io(path, e))
}
fn root_path(root: &Path) -> Result<PathBuf, ValidationError> {
    root.canonicalize().map_err(|e| io(root, e))
}
fn destination(root: &Path, output: &Path) -> Result<PathBuf, ValidationError> {
    let local = root.join(".local");
    let path = if output.is_absolute() {
        output.to_owned()
    } else {
        root.join(output)
    };
    let name_ok = path.file_name().and_then(|s| s.to_str()).is_some_and(|s| {
        s.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    });
    if path.parent() != Some(local.as_path())
        || !name_ok
        || output
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err(invalid(
            &path,
            "output must be a simple direct child of .local",
        ));
    }
    match fs::symlink_metadata(&local) {
        Ok(m) if !m.is_dir() || m.is_symlink() => {
            return Err(invalid(&local, ".local must be a real directory"));
        }
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(io(&local, e)),
        _ => {}
    }
    match fs::symlink_metadata(&path) {
        Ok(_) => Err(invalid(&path, "output already exists")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(path),
        Err(e) => Err(io(&path, e)),
    }
}
fn label(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if "\\[]*_<>".contains(c) || c == char::from(96) {
            out.push('\\');
        }
        out.push(if c == '\n' || c == '\r' { ' ' } else { c });
    }
    out
}
fn fence(text: &str) -> String {
    let tick = char::from(96);
    let mut run = 0;
    let mut max = 0;
    for c in text.chars() {
        if c == tick {
            run += 1;
            max = max.max(run);
        } else {
            run = 0;
        }
    }
    let mark = tick.to_string().repeat(3.max(max + 1));
    format!("{mark}text\n{text}\n{mark}\n")
}
fn page_link(n: u32) -> String {
    format!("[p. {n}](pages/page-{n:02}.md)")
}
fn crop_link(c: &Crop) -> String {
    format!("[crop](crops/{}.png)", c.id)
}
fn topic_link(data: &Data, id: &str, prefix: &str) -> String {
    data.topics
        .iter()
        .find(|t| t.id == id)
        .map(|t| format!("[{}]({prefix}rules/{})", label(&t.title), t.path))
        .unwrap_or_default()
}
fn routes(data: &Data, crop: &Crop, prefix: &str) -> String {
    crop.rule_ids
        .iter()
        .map(|id| topic_link(data, id, prefix))
        .collect::<Vec<_>>()
        .join(" · ")
}
fn indices(stage: &Path, data: &Data) -> Result<(), ValidationError> {
    let mut topics = String::from("# Topics\n\n[Edition index](README.md)\n\n");
    for t in &data.topics {
        let mut pages: Vec<_> = t.source_refs.iter().map(|r| r.pdf_page).collect();
        pages.sort();
        pages.dedup();
        topics.push_str(&format!(
            "## {} · {}\n\n{} · {}\n",
            label(&t.title),
            t.id,
            topic_link(data, &t.id, "../../"),
            pages
                .into_iter()
                .map(page_link)
                .collect::<Vec<_>>()
                .join(" · ")
        ));
        for c in data.crops.iter().filter(|c| c.rule_ids.contains(&t.id)) {
            topics.push_str(&format!(
                "- {} · {} · {}\n",
                label(&c.label),
                page_link(c.page),
                crop_link(c)
            ));
        }
        topics.push('\n');
    }
    write(&stage.join("topics.md"), topics)?;
    let mut icons = String::from(
        "# Icon and action pictures\n\n[Edition index](README.md)\n\n| Picture | Name | Sources |\n|---|---|---|\n",
    );
    let mut examples = String::from("# Worked examples\n\n[Edition index](README.md)\n\n");
    let mut crops: Vec<_> = data.crops.iter().collect();
    crops.sort_by_key(|c| &c.id);
    let tick = char::from(96);
    for c in crops {
        let id = &c.id;
        let text = label(&c.label);
        let route = routes(data, c, "../../");
        if c.kind == "example" {
            examples.push_str(&format!(
                "- {tick}{id}{tick} · {text} · {} · {} · {route}\n",
                page_link(c.page),
                crop_link(c)
            ));
        } else {
            icons.push_str(&format!("| [![{text}](crops/{id}.png)](crops/{id}.png) | {tick}{id}{tick} · {text} | {} · {} · {route} |\n",page_link(c.page),crop_link(c)));
        }
    }
    write(&stage.join("icons.md"), icons)?;
    write(&stage.join("examples.md"), examples)?;
    let pages = (1..=24)
        .map(|n| format!("- {}", page_link(n)))
        .collect::<Vec<_>>()
        .join("\n");
    write(
        &stage.join("README.md"),
        format!(
            "# Private illustrated rulebook\n\n[Topics](topics.md) · [Icons and actions](icons.md) · [Examples](examples.md)\n\nThe owner's PDF is authoritative for the printed rule. Physical card text takes precedence. Pages are rendered with hayro 0.10.0 at 1.5× and crops at 6×. Text is extracted with lopdf 0.48.0 and may omit symbols or mix columns. Check the page image for a ruling.\n\n## Pages\n\n{pages}\n"
        ),
    )
}

/// Build a private edition in a new direct child of the selected checkout's local directory.
///
/// # Errors
///
/// Returns a path-qualified error for invalid input, an existing output, PDF
/// processing failures, or an incomplete staged edition. Existing outputs are preserved.
pub fn build_edition(
    root: &Path,
    pdf_path: &Path,
    output: &Path,
) -> Result<PathBuf, ValidationError> {
    let root = root_path(root)?;
    let dest = destination(&root, output)?;
    let data = data::load(&root)?;
    links::check_public(&root)?;
    let book = pdf::Book::open(pdf_path)?;
    let local = root.join(".local");
    if !local.exists() {
        mkdir(&local)?;
    }
    destination(&root, output)?;
    let stage = tempfile::Builder::new()
        .prefix(".build-")
        .tempdir_in(&local)
        .map_err(|e| io(&local, e))?;
    let dir = stage.path();
    mkdir(&dir.join("pages"))?;
    mkdir(&dir.join("crops"))?;
    let cache = RenderCache::new();
    for page in 1..=24 {
        let start = Instant::now();
        let text = book.text(page)?;
        let image = book.render(page, 1.5, &cache)?;
        write(
            &dir.join(format!("pages/page-{page:02}.png")),
            pdf::png(image, pdf_path)?,
        )?;
        let mut ids: Vec<_> = data
            .topics
            .iter()
            .filter(|t| t.source_refs.iter().any(|r| r.pdf_page == page))
            .map(|t| t.id.as_str())
            .chain(
                data.crops
                    .iter()
                    .filter(|c| c.page == page)
                    .flat_map(|c| c.rule_ids.iter().map(String::as_str)),
            )
            .collect();
        ids.sort();
        ids.dedup();
        let routes = ids
            .into_iter()
            .map(|id| format!("- {}", topic_link(&data, id, "../../../")))
            .collect::<Vec<_>>()
            .join("\n");
        let body = format!(
            "# Rulebook page {page}\n\n[Edition index](../README.md) · [Full page image](page-{page:02}.png)\n\n{routes}\n\n## Searchable extraction\n\nExtraction can omit symbols and mix columns. Consult the page image and physical card.\n\n{}",
            fence(&text)
        );
        write(&dir.join(format!("pages/page-{page:02}.md")), body)?;
        let group: Vec<_> = data.crops.iter().filter(|c| c.page == page).collect();
        let mut mib = 0;
        if !group.is_empty() {
            let large = book.render(page, 6.0, &cache)?;
            mib = usize::from(large.width()) * usize::from(large.height()) * 4 / (1024 * 1024);
            for c in &group {
                let crop = pdf::crop(&large, c.bounds, pdf_path)?;
                write(
                    &dir.join(format!("crops/{}.png", c.id)),
                    pdf::png(crop, pdf_path)?,
                )?;
            }
        }
        eprintln!(
            "page {page:02}: {} crops, {mib} MiB grouped buffer, {:?}, zero warnings",
            group.len(),
            start.elapsed()
        );
    }
    indices(dir, &data)?;
    edition::write_manifest(&root, dir, &data)?;
    edition::verify_dir(&root, dir, &data, true)?;
    destination(&root, output)?;
    fs::rename(dir, &dest).map_err(|e| io(&dest, e))?;
    Ok(dest)
}

/// Compare two complete editions without writing or resolving relocated links.
///
/// # Errors
///
/// Returns an error for missing, stale, corrupt or unequal editions.
pub fn compare_editions(root: &Path, left: &Path, right: &Path) -> Result<usize, ValidationError> {
    let root = root_path(root)?;
    let data = data::load(&root)?;
    let resolve = |p: &Path| {
        if p.is_absolute() {
            p.to_owned()
        } else {
            root.join(p)
        }
    };
    edition::compare(&root, &resolve(left), &resolve(right), &data)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn safe_fences() {
        let ticks = char::from(96).to_string().repeat(4);
        assert!(fence(&ticks).starts_with(&char::from(96).to_string().repeat(5)));
    }
}
