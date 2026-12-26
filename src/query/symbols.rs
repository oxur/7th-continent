use super::{Status, normalize};
use crate::{ValidationError, data};
use serde::Deserialize;
use std::{collections::HashSet, fs, path::Path};

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Symbols {
    schema_version: u32,
    answers: Vec<SymbolAnswer>,
    queries: Vec<SymbolQuery>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SymbolAnswer {
    pub(super) id: String,
    pub(super) summary: String,
    pub(super) conditions: Vec<String>,
    pub(super) source_refs: Vec<data::Reference>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SymbolQuery {
    phrases: Vec<String>,
    status: String,
    pub(super) candidate_ids: Vec<String>,
    pub(super) uncertainties: Vec<String>,
    pub(super) source_refs: Vec<data::Reference>,
}

impl Symbols {
    pub(super) fn answer(&self, id: &str) -> Option<&SymbolAnswer> {
        self.answers.iter().find(|a| a.id == id)
    }

    pub(super) fn select(&self, q: &str) -> Option<(&SymbolQuery, Status)> {
        self.queries.iter().find_map(|r| {
            r.phrases.iter().any(|p| normalize(p) == q).then(|| {
                (
                    r,
                    if r.status == "ambiguous" {
                        Status::Ambiguous
                    } else {
                        Status::Unknown
                    },
                )
            })
        })
    }
}

pub(super) fn load(root: &Path, data: &data::Data) -> Result<Symbols, ValidationError> {
    let path = root.join("rules/data/symbol-queries.json");
    match fs::symlink_metadata(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Symbols::default()),
        Ok(m) if m.is_file() && !m.file_type().is_symlink() => {}
        Err(source) => return Err(ValidationError::Io { path, source }),
        _ => {
            return Err(crate::invalid(
                &path,
                "symbol presentation must be a regular file",
            ));
        }
    }
    let symbols: Symbols = crate::json(&path)?;
    let invalid = || crate::invalid(&path, "invalid symbol presentation");
    let entries: Vec<_> = data
        .icons
        .iter()
        .map(|r| (r.id.as_str(), r.name.as_str()))
        .chain(
            data.actions
                .iter()
                .map(|r| (r.id.as_str(), r.name.as_str())),
        )
        .collect();
    let known: HashSet<_> = entries.iter().map(|(id, _)| *id).collect();
    let mut answers = HashSet::new();
    if symbols.schema_version != 1 || symbols.answers.is_empty() || symbols.queries.is_empty() {
        return Err(invalid());
    }
    for a in &symbols.answers {
        if !known.contains(a.id.as_str())
            || !answers.insert(a.id.as_str())
            || !data::text(&a.summary)
            || !data::texts(&a.conditions)
            || !data::references(&a.source_refs)
        {
            return Err(invalid());
        }
    }
    let mut phrases = HashSet::new();
    for q in &symbols.queries {
        let ids: HashSet<_> = q.candidate_ids.iter().map(String::as_str).collect();
        if !matches!(q.status.as_str(), "unknown" | "ambiguous")
            || q.phrases.is_empty()
            || ids.is_empty()
            || ids.len() != q.candidate_ids.len()
            || !ids.iter().all(|id| known.contains(id))
            || (q.status == "ambiguous" && ids.len() < 2)
            || !data::texts(&q.uncertainties)
            || !data::references(&q.source_refs)
        {
            return Err(invalid());
        }
        for p in &q.phrases {
            let n = normalize(p);
            if !data::text(p)
                || n.is_empty()
                || !phrases.insert(n.clone())
                || entries
                    .iter()
                    .any(|(id, name)| normalize(id) == n || normalize(name) == n)
            {
                return Err(invalid());
            }
        }
    }
    Ok(symbols)
}
