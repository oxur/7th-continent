use super::normalize;
use crate::{ValidationError, data};
use serde::{Deserialize, Deserializer};
use std::{collections::HashSet, path::Path};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Briefs {
    schema_version: u32,
    pub(super) records: Vec<Brief>,
    #[serde(default, deserialize_with = "present_focused")]
    focused: Option<Vec<FocusedBrief>>,
}

fn present_focused<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Vec<FocusedBrief>>, D::Error> {
    Vec::deserialize(d).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Brief {
    pub(super) id: String,
    pub(super) summary: String,
    pub(super) conditions: Vec<String>,
    pub(super) source_refs: Vec<data::Reference>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FocusedBrief {
    pub(super) topic_id: String,
    phrases: Vec<String>,
    pub(super) summary: String,
    pub(super) conditions: Vec<String>,
    pub(super) source_refs: Vec<data::Reference>,
}

impl Briefs {
    pub(super) fn select(&self, normalized: &str) -> Option<&FocusedBrief> {
        self.focused
            .as_ref()?
            .iter()
            .find(|b| b.phrases.iter().any(|p| normalize(p) == normalized))
    }
}

pub(super) fn load(root: &Path, data: &data::Data) -> Result<Briefs, ValidationError> {
    let path = root.join("rules/data/query-answers.json");
    let briefs: Briefs = crate::json(&path)?;
    let invalid = || crate::invalid(&path, "invalid query answer records");
    let ids: HashSet<_> = briefs.records.iter().map(|b| b.id.as_str()).collect();
    if briefs.records.len() != data.topics.len()
        || ids.len() != data.topics.len()
        || !data.topics.iter().all(|t| ids.contains(t.id.as_str()))
        || briefs.records.iter().any(|b| {
            !data::text(&b.summary)
                || !data::texts(&b.conditions)
                || !data::references(&b.source_refs)
        })
    {
        return Err(invalid());
    }
    match (briefs.schema_version, &briefs.focused) {
        (1, None) => {}
        (2, Some(focused)) if !focused.is_empty() => {
            let mut phrases = HashSet::new();
            for b in focused {
                if !ids.contains(b.topic_id.as_str())
                    || !data::text(&b.summary)
                    || b.summary.chars().any(char::is_control)
                    || !data::texts(&b.conditions)
                    || b.conditions.iter().any(|s| s.chars().any(char::is_control))
                    || !data::references(&b.source_refs)
                    || b.source_refs
                        .iter()
                        .any(|r| r.locator.chars().any(char::is_control))
                    || b.phrases.is_empty()
                {
                    return Err(invalid());
                }
                for phrase in &b.phrases {
                    let q = normalize(phrase);
                    if q.is_empty()
                        || phrase.chars().any(char::is_control)
                        || !phrases.insert(q.clone())
                        || data
                            .topics
                            .iter()
                            .any(|t| normalize(&t.id) == q || normalize(&t.title) == q)
                    {
                        return Err(invalid());
                    }
                }
            }
        }
        _ => return Err(invalid()),
    }
    Ok(briefs)
}
