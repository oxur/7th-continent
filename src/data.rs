use crate::{ValidationError, invalid, json};
use serde::{Deserialize, Deserializer};
use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

pub(crate) const SOURCE_ID: &str = "rulebook-en-2017";
pub(crate) const SOURCE_SHA: &str =
    "4f7f252f3b13e221c2172daef4f4c3228ec80a68dd751875b499852b86c3fd36";
pub(crate) const INPUTS: [&str; 6] = [
    "rules/data/actions.json",
    "rules/data/crops.json",
    "rules/data/icons.json",
    "rules/data/odds.json",
    "rules/data/sources.json",
    "rules/data/topics.json",
];
const TOPICS: [&str; 7] = [
    "setup-and-limits",
    "action-resolution",
    "consequences",
    "states-and-life-force",
    "exploration-and-movement",
    "items-and-crafting",
    "saving-and-endings",
];
const EXAMPLES: [(&str, u32); 6] = [
    ("example.action-worked", 13),
    ("example.printed-odds", 13),
    ("example.state-acquisition", 16),
    ("example.movement-reachability", 19),
    ("example.item-combination", 20),
    ("example.save-resume", 21),
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Sources {
    schema_version: u32,
    sources: Vec<Source>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    id: String,
    title: String,
    language: String,
    sha256: String,
    page_count: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Records<T> {
    schema_version: u32,
    records: Vec<T>,
}

fn required_nullable<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u32>, D::Error> {
    Option::<u32>::deserialize(d)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Reference {
    pub(crate) source_id: String,
    pub(crate) pdf_page: u32,
    #[serde(deserialize_with = "required_nullable")]
    pub(crate) printed_page: Option<u32>,
    pub(crate) locator: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Topic {
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) aliases: Vec<String>,
    pub(crate) path: String,
    pub(crate) source_refs: Vec<Reference>,
    pub(crate) related_ids: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Icon {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) aliases: Vec<String>,
    pub(crate) appearance: String,
    pub(crate) meaning: String,
    pub(crate) conditions: Vec<String>,
    pub(crate) confusions: Vec<String>,
    pub(crate) source_refs: Vec<Reference>,
    pub(crate) related_ids: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Action {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) aliases: Vec<String>,
    pub(crate) appearance: String,
    pub(crate) rule_ids: Vec<String>,
    pub(crate) source_refs: Vec<Reference>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Odds {
    schema_version: u32,
    pub(crate) id: String,
    pub(crate) source_refs: Vec<Reference>,
    pub(crate) drawn_cards: [u32; 6],
    pub(crate) required_successes: [u32; 7],
    pub(crate) percentages: [[Option<u8>; 6]; 7],
    pub(crate) assumptions: Vec<String>,
    pub(crate) limitations: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Crops {
    schema_version: u32,
    source_id: String,
    crops: Vec<Crop>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Crop {
    pub(crate) id: String,
    pub(crate) kind: String,
    pub(crate) page: u32,
    pub(crate) bounds: [f64; 4],
    pub(crate) label: String,
    pub(crate) rule_ids: Vec<String>,
}
pub(crate) struct Data {
    pub(crate) topics: Vec<Topic>,
    pub(crate) icons: Vec<Icon>,
    pub(crate) actions: Vec<Action>,
    pub(crate) crops: Vec<Crop>,
    pub(crate) odds: Odds,
}

pub(crate) fn text(s: &str) -> bool {
    !s.trim().is_empty() && !s.chars().any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
}
pub(crate) fn texts(v: &[String]) -> bool {
    !v.is_empty() && v.iter().all(|s| text(s))
}
fn identifier(s: &str) -> bool {
    let mut parts = s.split('.');
    parts.clone().count() == 2
        && parts.all(|p| {
            !p.is_empty()
                && p.split('-').all(|w| {
                    !w.is_empty()
                        && w.bytes()
                            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
                })
        })
}
pub(crate) fn references(refs: &[Reference]) -> bool {
    !refs.is_empty()
        && refs.iter().all(|r| {
            r.source_id == SOURCE_ID
                && (1..=24).contains(&r.pdf_page)
                && (r.printed_page == Some(r.pdf_page)
                    || (r.pdf_page == 1 && r.printed_page.is_none()))
                && text(&r.locator)
        })
}
fn version(v: u32, path: &Path) -> Result<(), ValidationError> {
    if v == 1 {
        Ok(())
    } else {
        Err(invalid(path, "unsupported schema version"))
    }
}
fn add_id<'a>(
    ids: &mut HashSet<&'a str>,
    id: &'a str,
    prefix: &str,
    path: &Path,
) -> Result<(), ValidationError> {
    if !identifier(id) || !id.starts_with(prefix) || !ids.insert(id) {
        return Err(invalid(path, "invalid or duplicate ID"));
    }
    Ok(())
}

pub(crate) fn load(root: &Path) -> Result<Data, ValidationError> {
    let p = |name: &str| root.join("rules/data").join(name);
    let sources: Sources = json(&p("sources.json"))?;
    version(sources.schema_version, &p("sources.json"))?;
    if sources.sources.len() != 1
        || sources.sources.iter().any(|s| {
            s.id != SOURCE_ID
                || !text(&s.title)
                || s.language != "en"
                || s.sha256 != SOURCE_SHA
                || s.page_count != 24
        })
    {
        return Err(invalid(&p("sources.json"), "unsupported source"));
    }
    let topics: Records<Topic> = json(&p("topics.json"))?;
    let icons: Records<Icon> = json(&p("icons.json"))?;
    let actions: Records<Action> = json(&p("actions.json"))?;
    let odds: Odds = json(&p("odds.json"))?;
    let crops: Crops = json(&p("crops.json"))?;
    for (v, file) in [
        (topics.schema_version, "topics.json"),
        (icons.schema_version, "icons.json"),
        (actions.schema_version, "actions.json"),
        (odds.schema_version, "odds.json"),
        (crops.schema_version, "crops.json"),
    ] {
        version(v, &p(file))?;
    }
    if topics.records.len() != 7
        || icons.records.len() != 36
        || actions.records.len() != 21
        || crops.crops.len() != 63
        || crops.source_id != SOURCE_ID
    {
        return Err(invalid(
            &root.join("rules/data"),
            "incorrect record population",
        ));
    }
    let mut ids = HashSet::new();
    let topic_ids: HashSet<&str> = topics.records.iter().map(|r| r.id.as_str()).collect();
    for r in &topics.records {
        add_id(&mut ids, &r.id, "rule.", &p("topics.json"))?;
        let suffix = r.id.strip_prefix("rule.").unwrap_or("");
        let rel = PathBuf::from(&r.path);
        if !TOPICS.contains(&suffix)
            || r.path != format!("topics/{suffix}.md")
            || rel.components().any(|c| !matches!(c, Component::Normal(_)))
            || !text(&r.title)
            || !texts(&r.aliases)
            || !references(&r.source_refs)
        {
            return Err(invalid(
                &p("topics.json"),
                format!("invalid topic {}", r.id),
            ));
        }
        let target = root.join("rules").join(rel);
        let canonical = target
            .canonicalize()
            .map_err(|source| ValidationError::Io {
                path: target.clone(),
                source,
            })?;
        if !canonical.starts_with(root.join("rules")) || !canonical.is_file() {
            return Err(invalid(
                &p("topics.json"),
                "topic path escapes rules or is not a file",
            ));
        }
    }
    for r in &icons.records {
        add_id(&mut ids, &r.id, "icon.", &p("icons.json"))?;
        if !text(&r.name)
            || !texts(&r.aliases)
            || !text(&r.appearance)
            || !text(&r.meaning)
            || !r.conditions.iter().all(|s| text(s))
            || !r.confusions.iter().all(|s| text(s))
            || !references(&r.source_refs)
        {
            return Err(invalid(&p("icons.json"), "invalid icon"));
        }
    }
    for r in &actions.records {
        add_id(&mut ids, &r.id, "action.", &p("actions.json"))?;
        if !text(&r.name)
            || !texts(&r.aliases)
            || !text(&r.appearance)
            || !references(&r.source_refs)
            || !texts(&r.rule_ids)
            || !r.rule_ids.iter().all(|id| topic_ids.contains(id.as_str()))
        {
            return Err(invalid(&p("actions.json"), "invalid action"));
        }
    }
    add_id(&mut ids, &odds.id, "odds.", &p("odds.json"))?;
    if !references(&odds.source_refs)
        || !texts(&odds.assumptions)
        || !texts(&odds.limitations)
        || odds.drawn_cards != [1, 2, 3, 4, 5, 6]
        || odds.required_successes != [1, 2, 3, 4, 5, 6, 7]
        || odds
            .percentages
            .iter()
            .flatten()
            .any(|v| v.is_some_and(|n| n > 100))
        || odds.percentages.iter().enumerate().any(|(row, values)| {
            values.iter().enumerate().any(|(col, value)| {
                let blank = match row {
                    3 => col == 0,
                    4 | 5 => col < 2,
                    6 => col < 3,
                    _ => false,
                };
                value.is_none() != blank
            })
        })
    {
        return Err(invalid(
            &p("odds.json"),
            "invalid printed odds dimensions or values",
        ));
    }
    if topics
        .records
        .iter()
        .flat_map(|r| &r.related_ids)
        .chain(icons.records.iter().flat_map(|r| &r.related_ids))
        .any(|id| !ids.contains(id.as_str()))
    {
        return Err(invalid(&root.join("rules/data"), "unknown related ID"));
    }
    let mut crop_ids = HashSet::new();
    for c in &crops.crops {
        let [x0, y0, x1, y1] = c.bounds;
        let kind_ok = match c.kind.as_str() {
            "icon" => c.id.starts_with("icon.") && icons.records.iter().any(|r| r.id == c.id),
            "action" => c.id.starts_with("action.") && actions.records.iter().any(|r| r.id == c.id),
            "example" => EXAMPLES
                .iter()
                .any(|(id, page)| *id == c.id && *page == c.page),
            _ => false,
        };
        if !identifier(&c.id)
            || !crop_ids.insert(c.id.as_str())
            || !kind_ok
            || !text(&c.label)
            || !(1..=24).contains(&c.page)
            || ![x0, y0, x1, y1].iter().all(|v| v.is_finite())
            || !(0.0 <= x0 && x0 < x1 && x1 <= 1.0 && 0.0 <= y0 && y0 < y1 && y1 <= 1.0)
            || !texts(&c.rule_ids)
            || !c.rule_ids.iter().all(|id| topic_ids.contains(id.as_str()))
        {
            return Err(invalid(&p("crops.json"), "invalid crop"));
        }
    }
    if !icons
        .records
        .iter()
        .map(|r| r.id.as_str())
        .chain(actions.records.iter().map(|r| r.id.as_str()))
        .chain(EXAMPLES.map(|(id, _)| id))
        .all(|id| crop_ids.contains(id))
    {
        return Err(invalid(&p("crops.json"), "missing required crop"));
    }
    Ok(Data {
        topics: topics.records,
        icons: icons.records,
        actions: actions.records,
        crops: crops.crops,
        odds,
    })
}
