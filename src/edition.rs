use crate::{
    EditionMode, ValidationError,
    data::{Data, INPUTS, SOURCE_ID, SOURCE_SHA},
    json, links, read,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Entry {
    pub(crate) path: String,
    pub(crate) sha256: String,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Manifest {
    pub(crate) schema_version: u32,
    pub(crate) source_id: String,
    pub(crate) source_sha256: String,
    pub(crate) page_count: u32,
    pub(crate) inputs: Vec<Entry>,
    pub(crate) files: Vec<Entry>,
}

pub(crate) fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn fail(path: &Path, detail: impl Into<String>) -> ValidationError {
    ValidationError::Edition {
        path: path.to_owned(),
        detail: detail.into(),
    }
}
fn metadata(path: &Path) -> Result<std::fs::Metadata, ValidationError> {
    std::fs::symlink_metadata(path).map_err(|source| ValidationError::Io {
        path: path.to_owned(),
        source,
    })
}
fn inventory(dir: &Path, base: &Path, found: &mut HashSet<String>) -> Result<(), ValidationError> {
    let entries = std::fs::read_dir(dir).map_err(|source| ValidationError::Io {
        path: dir.to_owned(),
        source,
    })?;
    for entry in entries {
        let entry = entry.map_err(|source| ValidationError::Io {
            path: dir.to_owned(),
            source,
        })?;
        let p = entry.path();
        let m = metadata(&p)?;
        if m.is_symlink() {
            return Err(fail(&p, "symlink in edition"));
        }
        if m.is_dir() {
            inventory(&p, base, found)?;
        } else if m.is_file() {
            let rel = p
                .strip_prefix(base)
                .map_err(|_| fail(&p, "outside edition"))?;
            let name = rel.to_str().ok_or_else(|| fail(&p, "non-UTF-8 path"))?;
            found.insert(name.replace('\\', "/"));
        } else {
            return Err(fail(&p, "non-regular edition entry"));
        }
    }
    Ok(())
}
fn entries<'a>(
    items: &'a [Entry],
    path: &Path,
) -> Result<HashMap<&'a str, &'a str>, ValidationError> {
    let mut map = HashMap::new();
    for e in items {
        if e.sha256.len() != 64
            || !e
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            || map.insert(e.path.as_str(), e.sha256.as_str()).is_some()
        {
            return Err(fail(path, "invalid or duplicate manifest entry"));
        }
    }
    Ok(map)
}
fn png(bytes: &[u8]) -> bool {
    bytes.len() >= 33
        && bytes.starts_with(b"\x89PNG\r\n\x1a\n")
        && bytes.get(8..12) == Some(&[0, 0, 0, 13])
        && bytes.get(12..16) == Some(b"IHDR")
        && bytes.get(16..20).is_some_and(|b| b.iter().any(|v| *v != 0))
        && bytes.get(20..24).is_some_and(|b| b.iter().any(|v| *v != 0))
}

pub(crate) fn check(root: &Path, data: &Data) -> Result<(EditionMode, usize), ValidationError> {
    let local = root.join(".local");
    let dir = local.join("rulebook");
    match std::fs::symlink_metadata(&local) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok((EditionMode::PublicOnly, 0));
        }
        Err(source) => {
            return Err(ValidationError::Io {
                path: local,
                source,
            });
        }
        Ok(m) if m.is_symlink() || !m.is_dir() => {
            return Err(fail(&local, "local directory is not a real directory"));
        }
        Ok(_) => {}
    }
    match std::fs::symlink_metadata(&dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok((EditionMode::PublicOnly, 0));
        }
        Err(source) => return Err(ValidationError::Io { path: dir, source }),
        Ok(m) if m.is_symlink() || !m.is_dir() => {
            return Err(fail(&dir, "edition is not a real directory"));
        }
        Ok(_) => {}
    }
    Ok((
        EditionMode::ValidatedLocal,
        verify_dir(root, &dir, data, true)?,
    ))
}

// Integrity is shared by the builder, normal validation, and relocated comparisons.
pub(crate) fn verify_dir(
    root: &Path,
    dir: &Path,
    data: &Data,
    check_links: bool,
) -> Result<usize, ValidationError> {
    let mp = dir.join("manifest.json");
    let manifest: Manifest = json(&mp)?;
    if manifest.schema_version != 1
        || manifest.source_id != SOURCE_ID
        || manifest.source_sha256 != SOURCE_SHA
        || manifest.page_count != 24
    {
        return Err(fail(&mp, "unsupported manifest"));
    }
    let inputs = entries(&manifest.inputs, &mp)?;
    if inputs.len() != INPUTS.len() || !INPUTS.iter().all(|p| inputs.contains_key(p)) {
        return Err(fail(&mp, "incorrect input population"));
    }
    for p in INPUTS {
        if inputs.get(p).copied() != Some(digest(&read(&root.join(p))?).as_str()) {
            return Err(fail(&mp, format!("stale input {p}")));
        }
    }
    let mut expected: HashSet<String> = ["README.md", "topics.md", "icons.md", "examples.md"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    for n in 1..=24 {
        expected.insert(format!("pages/page-{n:02}.md"));
        expected.insert(format!("pages/page-{n:02}.png"));
    }
    for c in &data.crops {
        expected.insert(format!("crops/{}.png", c.id));
    }
    let files = entries(&manifest.files, &mp)?;
    if files.len() != expected.len() || !expected.iter().all(|p| files.contains_key(p.as_str())) {
        return Err(fail(&mp, "incorrect manifest file population"));
    }
    let mut found = HashSet::new();
    inventory(dir, dir, &mut found)?;
    let mut expected_actual = expected.clone();
    expected_actual.insert("manifest.json".into());
    if found != expected_actual {
        return Err(fail(dir, "incorrect on-disk file population"));
    }
    let mut md: Vec<PathBuf> = Vec::new();
    for p in &expected {
        let path = dir.join(p);
        let bytes = read(&path)?;
        if files.get(p.as_str()).copied() != Some(digest(&bytes).as_str()) {
            return Err(fail(&path, "file digest mismatch"));
        }
        if p.ends_with(".png") && !png(&bytes) {
            return Err(fail(&path, "invalid PNG header or dimensions"));
        }
        if p.ends_with(".md") {
            md.push(path);
        }
    }
    md.sort();
    if check_links {
        links::check_files(root, &md)
    } else {
        Ok(0)
    }
}

pub(crate) fn write_manifest(root: &Path, dir: &Path, data: &Data) -> Result<(), ValidationError> {
    fn entry(path: &str, file: &Path) -> Result<Entry, ValidationError> {
        Ok(Entry {
            path: path.to_owned(),
            sha256: digest(&read(file)?),
        })
    }
    let inputs = INPUTS
        .iter()
        .map(|p| entry(p, &root.join(p)))
        .collect::<Result<Vec<_>, _>>()?;
    let mut names: Vec<String> = ["README.md", "topics.md", "icons.md", "examples.md"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    for n in 1..=24 {
        names.push(format!("pages/page-{n:02}.md"));
        names.push(format!("pages/page-{n:02}.png"));
    }
    names.extend(data.crops.iter().map(|c| format!("crops/{}.png", c.id)));
    names.sort();
    let files = names
        .iter()
        .map(|p| entry(p, &dir.join(p)))
        .collect::<Result<Vec<_>, _>>()?;
    let manifest = Manifest {
        schema_version: 1,
        source_id: SOURCE_ID.into(),
        source_sha256: SOURCE_SHA.into(),
        page_count: 24,
        inputs,
        files,
    };
    let path = dir.join("manifest.json");
    let mut bytes = serde_json::to_vec_pretty(&manifest).map_err(|e| fail(&path, e.to_string()))?;
    bytes.push(b'\n');
    std::fs::write(&path, bytes).map_err(|source| ValidationError::Io { path, source })
}

pub(crate) fn compare(
    root: &Path,
    left: &Path,
    right: &Path,
    data: &Data,
) -> Result<usize, ValidationError> {
    for dir in [left, right] {
        let m = metadata(dir)?;
        if !m.is_dir() || m.is_symlink() {
            return Err(fail(dir, "edition is not a real directory"));
        }
        verify_dir(root, dir, data, false)?;
    }
    let mut paths = HashSet::new();
    inventory(left, left, &mut paths)?;
    for p in &paths {
        if read(&left.join(p))? != read(&right.join(p))? {
            return Err(fail(right, format!("different bytes: {p}")));
        }
    }
    Ok(paths.len())
}
