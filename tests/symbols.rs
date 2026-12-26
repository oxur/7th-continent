//! Checked symbol hints retain uncertainty and the printed frame.
use serde_json::{Value, json};
use seventh_rules::query::{self, Answer, RuleBook, Status};
use std::{fs, path::Path, process::Command};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let dest = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &dest);
        } else {
            fs::copy(entry.path(), dest).unwrap();
        }
    }
}

fn fixture() -> tempfile::TempDir {
    let temp = tempfile::tempdir().unwrap();
    for name in ["README.md", "AGENTS.md"] {
        fs::copy(root().join(name), temp.path().join(name)).unwrap();
    }
    for name in ["rules", "docs", "examples"] {
        copy_tree(&root().join(name), &temp.path().join(name));
    }
    seventh_rules::validate_checkout(temp.path()).unwrap();
    temp
}

fn cli(root: &Path, q: &str, json: bool) -> std::process::Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_seventh"));
    cmd.arg("--root").arg(root);
    if json {
        cmd.arg("--json");
    }
    cmd.args(["icon", q]).output().unwrap()
}

#[test]
fn prompts_and_frames_agree_in_api_and_cli() {
    let book = RuleBook::load(root()).unwrap();
    for (q, status, id, witnesses) in [
        (
            "cuneiform",
            Status::Answered,
            Some("action.letter-marks"),
            vec!["informal", "brown", "matching"],
        ),
        (
            "decipher",
            Status::Answered,
            Some("action.letter-marks"),
            vec!["informal", "outcome"],
        ),
        (
            "eat",
            Status::Answered,
            Some("action.crossed-utensils"),
            vec!["informal", "one durability", "specific recovery"],
        ),
        (
            "cutlery",
            Status::Answered,
            Some("action.crossed-utensils"),
            vec!["white", "durability"],
        ),
        (
            "eye",
            Status::Unknown,
            None,
            vec!["unverified", "white", "Brown", "placement arrow"],
        ),
        (
            "eye in placement arrow",
            Status::Unknown,
            None,
            vec!["unverified", "already performed"],
        ),
        (
            "eye in a placement arrow",
            Status::Unknown,
            None,
            vec![
                "already performed",
                "from that terrain",
                "while the event remains",
            ],
        ),
        (
            "eye in gold arrow",
            Status::Unknown,
            None,
            vec!["unverified", "placement arrow"],
        ),
        (
            "eye in a white square",
            Status::Unknown,
            None,
            vec!["white", "Brown"],
        ),
        (
            "eye in a brown square",
            Status::Unknown,
            None,
            vec!["matching effect"],
        ),
        (
            "gold arrow",
            Status::Ambiguous,
            None,
            vec!["curve", "green and gold diamonds", "fog"],
        ),
        ("curved arrow", Status::Ambiguous, None, vec!["Plain fog"]),
        (
            "banish",
            Status::Unknown,
            None,
            vec!["Banishment alone", "divider", "green-to-gold"],
        ),
        (
            "banner",
            Status::Answered,
            Some("icon.banner"),
            vec!["base number", "pictograph", "value", "Colour alone", "once"],
        ),
        (
            "totem",
            Status::Unknown,
            None,
            vec!["unverified", "pictograph", "value"],
        ),
        (
            "green to gold",
            Status::Answered,
            Some("icon.banish-replace"),
            vec!["green", "gold"],
        ),
        (
            "icon.permanent",
            Status::Answered,
            Some("icon.permanent"),
            vec!["pictured", "performed"],
        ),
        (
            "icon.performed",
            Status::Answered,
            Some("icon.performed"),
            vec!["cannot be repeated"],
        ),
        (
            "icon.available",
            Status::Answered,
            Some("icon.available"),
            vec!["free white"],
        ),
        (
            "icon.matching-effect",
            Status::Answered,
            Some("icon.matching-effect"),
            vec!["brown"],
        ),
    ] {
        let reply = book.icon(q).unwrap();
        assert_eq!(reply.status, status, "{q}");
        if let Some(expected) = id {
            let actual = match reply.answer.as_ref().unwrap() {
                Answer::Icon(a) => &a.details.id,
                Answer::Action(a) => &a.details.id,
                _ => panic!("unexpected answer"),
            };
            assert_eq!(actual, expected, "{q}");
        } else {
            assert!(reply.answer.is_none(), "{q}");
            assert!(!reply.candidates.is_empty(), "{q}");
        }
        let text = query::render_text(&reply);
        for witness in witnesses {
            assert!(text.contains(witness), "{q}: missing {witness}: {text}");
        }
        for json in [false, true] {
            let out = cli(root(), q, json);
            assert!(out.status.success(), "{q}");
            assert!(out.stderr.is_empty());
            let expected = if json {
                query::render_json(&reply).unwrap()
            } else {
                text.clone()
            };
            assert_eq!(
                String::from_utf8(out.stdout).unwrap(),
                format!("{expected}\n"),
                "{q}"
            );
        }
        if reply.answer.is_none() {
            let first = text.lines().next().unwrap();
            assert!(
                first.contains("unverified")
                    || first.contains("curve")
                    || first.contains("Banishment alone"),
                "{q}"
            );
        }
    }
    let wrong = book.icon("eye on a face").unwrap();
    assert_ne!(wrong.status, Status::Answered);
}

fn mutate(root: &Path, file: &str, change: impl FnOnce(&mut Value)) {
    let p = root.join("rules/data").join(file);
    let mut value: Value = serde_json::from_slice(&fs::read(&p).unwrap()).unwrap();
    change(&mut value);
    fs::write(p, serde_json::to_vec(&value).unwrap()).unwrap();
}

#[test]
fn malformed_presentation_fails_both_loaders_from_valid_controls() {
    for case in 0..10 {
        let temp = fixture();
        let path = temp.path();
        let file = path.join("rules/data/symbol-queries.json");
        if case == 9 {
            let text = fs::read_to_string(&file).unwrap();
            fs::write(
                &file,
                text.replacen(
                    "\"schema_version\": 1",
                    "\"schema_version\": 1, \"schema_version\": 1",
                    1,
                ),
            )
            .unwrap();
        } else {
            mutate(path, "symbol-queries.json", |v| match case {
                0 => v["schema_version"] = json!(9),
                1 => v["answers"][0]["id"] = json!("action.missing"),
                2 => v["answers"][1]["id"] = v["answers"][0]["id"].clone(),
                3 => v["queries"][0]["phrases"][1] = json!("EYE!"),
                4 => v["queries"][1]["candidate_ids"] = json!(["icon.permanent"]),
                5 => v["queries"][0]["source_refs"][0]["pdf_page"] = json!(25),
                6 => v["answers"][0]["conditions"] = json!([]),
                7 => v["queries"][0]["phrases"][0] = json!("Number banner"),
                8 => v["answers"][0]["summary"] = json!("bad\u{1b}[2J"),
                _ => unreachable!(),
            });
        }
        let error = seventh_rules::validate_checkout(path)
            .unwrap_err()
            .to_string();
        assert!(error.contains("symbol-queries.json"), "{case}: {error}");
        assert!(RuleBook::load(path).is_err(), "{case}");
    }
    let temp = fixture();
    fs::remove_file(temp.path().join("rules/data/symbol-queries.json")).unwrap();
    seventh_rules::validate_checkout(temp.path()).unwrap();
    let old = RuleBook::load(temp.path())
        .unwrap()
        .icon("cuneiform")
        .unwrap();
    assert_eq!(old.status, Status::Answered);
    assert!(query::render_text(&old).contains("This picture identifies a symbol"));
}

#[test]
fn terminal_controls_never_reach_replies_or_diagnostics() {
    let book = RuleBook::load(root()).unwrap();
    for q in [
        "eye\u{1b}[2J",
        "eat\nforged",
        "banner\rspoof",
        "eye\u{202e}",
    ] {
        assert!(book.icon(q).is_err());
        assert!(book.rules(q).is_err());
        for json in [false, true] {
            let out = cli(root(), q, json);
            assert_eq!(out.status.code(), Some(2));
            assert!(out.stdout.is_empty());
            let err = String::from_utf8(out.stderr).unwrap();
            assert!(!err.contains('\u{1b}') && !err.contains("forged") && !err.contains("spoof"));
        }
    }
    for (file, key, bad) in [
        ("icons.json", "name", "bad\u{1b}[2J"),
        ("icons.json", "id", "bad\nforged"),
        ("icons.json", "meaning", "bad\nforged"),
        ("actions.json", "appearance", "bad\u{1b}[2J"),
        ("query-answers.json", "summary", "bad\nforged"),
    ] {
        let temp = fixture();
        let path = temp.path();
        mutate(path, file, |v| v["records"][0][key] = json!(bad));
        assert!(seventh_rules::validate_checkout(path).is_err());
        assert!(RuleBook::load(path).is_err());
        let out = cli(path, "banner", false);
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(!err.contains('\u{1b}') && !err.contains("forged"));
    }
}

#[test]
fn maintenance_diagnostics_escape_hostile_fields() {
    let temp = fixture();
    let path = temp.path();
    let file = path.join("rules/data/query-answers.json");
    let original = fs::read_to_string(&file).unwrap();
    let altered = original.replacen("{", "{\"bad\\u001b[2J\\nforged\":0,", 1);
    assert_ne!(original, altered);
    fs::write(file, altered).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_rules-tool"))
        .arg("--root")
        .arg(path)
        .arg("validate")
        .output()
        .unwrap();
    assert!(!out.status.success());
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(!err.contains('\u{1b}'));
    assert_eq!(err.lines().count(), 1);
    let out = cli(path, "banner", false);
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(!err.contains('\u{1b}'));
    assert_eq!(err.lines().count(), 1);
}

#[test]
fn primary_metadata_and_non_item_frames_agree() {
    let records: Value =
        serde_json::from_slice(&fs::read(root().join("rules/data/icons.json")).unwrap()).unwrap();
    let icon = |id: &str| {
        records["records"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["id"] == id)
            .unwrap()
    };
    let banner = icon("icon.banner");
    let meaning = banner["meaning"].as_str().unwrap();
    assert!(meaning.contains("base number") && meaning.contains("add the banner value"));
    let matching = icon("icon.matching-effect");
    let condition = matching["conditions"][0].as_str().unwrap();
    for word in ["hand", "Permanent", "Quest", "inventory", "durability once"] {
        assert!(condition.contains(word), "{word}");
    }
    assert!(condition.contains("For an inventory item"));
    for page in [11, 12, 21, 24] {
        assert!(
            matching["source_refs"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["printed_page"] == page)
        );
    }
    let book = RuleBook::load(root()).unwrap();
    let text = query::render_text(&book.icon("icon.matching-effect").unwrap());
    for word in ["hand", "Permanent", "Quest", "inventory", "durability once"] {
        assert!(text.contains(word), "{word}");
    }
}

#[test]
fn dotted_ids_are_exact_and_natural_hints_remain_searchable() {
    let book = RuleBook::load(root()).unwrap();
    for file in ["icons.json", "actions.json"] {
        let data: Value =
            serde_json::from_slice(&fs::read(root().join("rules/data").join(file)).unwrap())
                .unwrap();
        for record in data["records"].as_array().unwrap() {
            let id = record["id"].as_str().unwrap();
            for query in [id.to_owned(), id.to_ascii_uppercase(), format!("  {id}  ")] {
                let reply = book.icon(&query).unwrap();
                assert_eq!(reply.status, Status::Answered, "{query}");
                let actual = match reply.answer.unwrap() {
                    Answer::Icon(a) => a.details.id,
                    Answer::Action(a) => a.details.id,
                    _ => panic!("unexpected kind"),
                };
                assert_eq!(actual, id, "{query}");
            }
        }
    }
    for query in [
        "action.decipher",
        "action.cuneiform",
        "icon.banner.value",
        "icon.permanent.event",
        "icon.banish",
        "ACTION.DECIPHER",
        "Icon.Banner.",
        "icon. banish",
        "action.letter-marks!",
    ] {
        let reply = book.icon(query).unwrap();
        assert_eq!(reply.status, Status::Unknown, "{query}");
        assert!(
            reply.answer.is_none() && reply.candidates.is_empty(),
            "{query}"
        );
        for json in [false, true] {
            let out = cli(root(), query, json);
            assert!(out.status.success());
            let expected = if json {
                query::render_json(&reply).unwrap()
            } else {
                query::render_text(&reply)
            };
            assert_eq!(
                String::from_utf8(out.stdout).unwrap(),
                format!("{expected}\n"),
                "{query}"
            );
        }
    }
    for query in ["decipher", "cuneiform", "green to gold"] {
        assert_eq!(
            book.icon(query).unwrap().status,
            Status::Answered,
            "{query}"
        );
    }
    let banish = book.icon("icon banish").unwrap();
    assert_eq!(banish.status, Status::Unknown);
    assert!(query::render_text(&banish).contains("Banishment alone"));
}

#[test]
fn banishment_references_use_the_verified_page() {
    let data: Value =
        serde_json::from_slice(&fs::read(root().join("rules/data/symbol-queries.json")).unwrap())
            .unwrap();
    let query = data["queries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|q| {
            q["phrases"]
                .as_array()
                .unwrap()
                .iter()
                .any(|p| p == "banish")
        })
        .unwrap();
    let refs = query["source_refs"].as_array().unwrap();
    assert!(!refs.is_empty());
    assert!(
        refs.iter()
            .all(|r| r["pdf_page"] == 17 && r["printed_page"] == 17)
    );
    assert!(
        refs.iter()
            .any(|r| r["locator"].as_str().unwrap().contains("Banish a card"))
    );
}
