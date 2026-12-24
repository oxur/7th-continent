use crate::{ValidationError, read};
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

fn link_error(path: &Path, detail: impl Into<String>) -> ValidationError {
    ValidationError::Link {
        path: path.to_owned(),
        detail: detail.into(),
    }
}
fn canonical(path: &Path) -> Result<PathBuf, ValidationError> {
    path.canonicalize().map_err(|source| ValidationError::Io {
        path: path.to_owned(),
        source,
    })
}
fn markdown(path: &Path) -> Result<String, ValidationError> {
    String::from_utf8(read(path)?).map_err(|_| link_error(path, "Markdown is not UTF-8"))
}

// GFM-style headings retain letters, digits, underscores and hyphens, drop
// punctuation, replace whitespace with hyphens and suffix repeated slugs.
fn headings(text: &str) -> HashSet<String> {
    let mut result = HashSet::new();
    let mut current: Option<String> = None;
    for event in Parser::new_ext(text, Options::ENABLE_TABLES) {
        match event {
            Event::Start(Tag::Heading { .. }) => current = Some(String::new()),
            Event::Text(s) | Event::Code(s) => {
                if let Some(h) = current.as_mut() {
                    h.push_str(&s);
                }
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some(h) = current.take() {
                    let base: String = h
                        .to_lowercase()
                        .chars()
                        .filter_map(|c| {
                            if c.is_alphanumeric() || c == '_' || c == '-' {
                                Some(c)
                            } else if c.is_whitespace() {
                                Some('-')
                            } else {
                                None
                            }
                        })
                        .collect();
                    let mut slug = base.clone();
                    let mut n = 0;
                    while !result.insert(slug.clone()) {
                        n += 1;
                        slug = format!("{base}-{n}");
                    }
                }
            }
            _ => {}
        }
    }
    result
}
fn decode(s: &str) -> Option<String> {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let pair = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
            out.push(u8::from_str_radix(pair, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

pub(crate) fn check_files(root: &Path, files: &[PathBuf]) -> Result<usize, ValidationError> {
    let mut count = 0;
    let mut cache: HashMap<PathBuf, HashSet<String>> = HashMap::new();
    for file in files {
        let text = markdown(file)?;
        for event in Parser::new_ext(&text, Options::ENABLE_TABLES) {
            let dest = match event {
                Event::Start(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }) => dest_url,
                _ => continue,
            };
            let dest = dest.as_ref();
            if dest.starts_with("https://")
                || dest.starts_with("http://")
                || dest.starts_with("mailto:")
            {
                continue;
            }
            let (path, fragment) = dest.split_once('#').unwrap_or((dest, ""));
            let path = path.split('?').next().unwrap_or("");
            let path =
                decode(path).ok_or_else(|| link_error(file, format!("bad encoding: {dest}")))?;
            let fragment = decode(fragment)
                .ok_or_else(|| link_error(file, format!("bad fragment: {dest}")))?;
            if Path::new(&path).is_absolute() || path.contains(':') || path.contains('\\') {
                return Err(link_error(file, format!("non-local destination: {dest}")));
            }
            let target = if path.is_empty() {
                file.clone()
            } else {
                file.parent().unwrap_or(root).join(path)
            };
            let resolved = target
                .canonicalize()
                .map_err(|_| link_error(file, format!("missing: {dest}")))?;
            if !resolved.starts_with(root) || !resolved.is_file() {
                return Err(link_error(
                    file,
                    format!("outside checkout or not a file: {dest}"),
                ));
            }
            if !fragment.is_empty() {
                if !cache.contains_key(&resolved) {
                    cache.insert(resolved.clone(), headings(&markdown(&resolved)?));
                }
                if !cache.get(&resolved).is_some_and(|h| h.contains(&fragment)) {
                    return Err(link_error(file, format!("missing heading: {dest}")));
                }
            }
            count += 1;
        }
    }
    Ok(count)
}
fn collect(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), ValidationError> {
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
        let ty = entry.file_type().map_err(|source| ValidationError::Io {
            path: p.clone(),
            source,
        })?;
        if ty.is_symlink() {
            return Err(link_error(&p, "symlinks are not followed in rules"));
        }
        if ty.is_dir() {
            collect(&p, out)?;
        } else if p.extension().is_some_and(|e| e == "md") {
            out.push(p);
        }
    }
    Ok(())
}
pub(crate) fn check_public(root: &Path) -> Result<usize, ValidationError> {
    let mut files = vec![root.join("README.md"), root.join("AGENTS.md")];
    let rules = canonical(&root.join("rules"))?;
    if !rules.starts_with(root) {
        return Err(link_error(&rules, "rules directory escapes checkout"));
    }
    collect(&rules, &mut files)?;
    files.sort();
    check_files(root, &files)
}
