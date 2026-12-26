//! Focused rulings use checked runtime records and preserve broad lookups.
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
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn fixture() -> tempfile::TempDir {
    let temp = tempfile::tempdir().unwrap();
    copy_tree(&root().join("rules"), &temp.path().join("rules"));
    temp
}

fn public_fixture() -> tempfile::TempDir {
    let temp = fixture();
    for name in ["README.md", "AGENTS.md"] {
        fs::copy(root().join(name), temp.path().join(name)).unwrap();
    }
    for name in ["docs", "examples"] {
        copy_tree(&root().join(name), &temp.path().join(name));
    }
    seventh_rules::validate_checkout(temp.path()).unwrap();
    temp
}

fn read_briefs(root: &Path) -> Value {
    serde_json::from_slice(&fs::read(root.join("rules/data/query-answers.json")).unwrap()).unwrap()
}

fn write_briefs(root: &Path, value: &Value) {
    fs::write(
        root.join("rules/data/query-answers.json"),
        serde_json::to_vec(value).unwrap(),
    )
    .unwrap();
}

fn cli(root: &Path, query: &str, json: bool) -> String {
    let mut command = Command::new(env!("CARGO_BIN_EXE_seventh"));
    command.arg("--root").arg(root);
    if json {
        command.arg("--json");
    }
    let output = command.args(["rules", query]).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn focused_rulings_answer_the_question_in_both_formats() {
    let book = RuleBook::load(root()).unwrap();
    for (phrase, topic, page, witnesses) in [
        (
            "draw",
            "rule.action-resolution",
            11,
            vec!["face down", "before revealing", "lock", "used-item"],
        ),
        (
            "lock",
            "rule.action-resolution",
            11,
            vec!["forbids extra draws", "hands and used items", "reduce cost"],
        ),
        (
            "locked cost",
            "rule.action-resolution",
            11,
            vec!["higher difficulty", "down to zero"],
        ),
        (
            "hand limit",
            "rule.setup-and-limits",
            12,
            vec![
                "5/3/3/2 Skills",
                "4/3/2/2 Bonuses",
                "States",
                "After the action",
                "each over-limit category",
            ],
        ),
        (
            "keep a Skill",
            "rule.action-resolution",
            12,
            vec!["at most one", "involved", "matching character"],
        ),
        (
            "keep skill",
            "rule.action-resolution",
            12,
            vec!["portrait", "involved", "Curse cannot"],
        ),
        (
            "starting deck",
            "rule.setup-and-limits",
            9,
            vec![
                "35 common",
                "five Skills",
                "four general",
                "per selected Clue",
                "shared",
            ],
        ),
        (
            "advanced skills",
            "rule.setup-and-limits",
            6,
            vec![
                "experience purchasing cost",
                "opportunity",
                "not ordinary",
                "seventh deck",
            ],
        ),
        (
            "turn",
            "rule.setup-and-limits",
            10,
            vec!["Agree", "act again", "left", "same terrain", "permission"],
        ),
        (
            "exploration",
            "rule.exploration-and-movement",
            18,
            vec![
                "printed cost",
                "resolve the fog card",
                "usually terrain",
                "does not move",
                "separate",
            ],
        ),
        (
            "permanent event",
            "rule.consequences",
            15,
            vec![
                "placement arrow",
                "active figure",
                "inside the placement arrow",
                "plain placement arrow",
            ],
        ),
        (
            "banish",
            "rule.consequences",
            17,
            vec![
                "Banished cards divider",
                "green if possible",
                "original deck",
                "green-to-gold",
            ],
        ),
        (
            "food",
            "rule.items-and-crafting",
            5,
            vec![
                "no universal recovery",
                "supplied card",
                "white-square action",
                "brown-square effect",
                "one durability",
                "return or discard",
            ],
        ),
        (
            "quest item",
            "rule.consequences",
            15,
            vec![
                "shared Satchel",
                "at any time",
                "not automatically",
                "printed instructions",
            ],
        ),
    ] {
        let reply = book.rules(phrase).unwrap();
        assert_eq!(reply.status, Status::Answered, "{phrase}");
        let Some(Answer::Rule(answer)) = &reply.answer else {
            panic!("expected rule")
        };
        assert_eq!(answer.details.id, topic);
        assert_eq!(answer.details.source_refs[0].printed_page, Some(page));
        assert!(answer.details.reference_path.starts_with("rules/topics/"));
        let text = query::render_text(&reply);
        let structured = query::render_json(&reply).unwrap();
        for witness in witnesses {
            assert!(
                text.to_lowercase().contains(&witness.to_lowercase()),
                "{phrase}: {witness}"
            );
            assert!(
                structured.to_lowercase().contains(&witness.to_lowercase()),
                "{phrase}: {witness}"
            );
        }
        assert_eq!(cli(root(), phrase, false), format!("{text}\n"));
        assert_eq!(cli(root(), phrase, true), format!("{structured}\n"));
        let normalized = format!("  {}  ", phrase.to_uppercase().replace(' ', "---"));
        assert_eq!(book.rules(&normalized).unwrap(), reply);
    }
}

#[test]
fn canonical_and_nonfocused_queries_keep_their_roles() {
    let book = RuleBook::load(root()).unwrap();
    for (phrase, topic) in [
        ("setup", "rule.setup-and-limits"),
        ("action resolution", "rule.action-resolution"),
        ("movement", "rule.exploration-and-movement"),
        ("craft", "rule.items-and-crafting"),
        ("Curse", "rule.states-and-life-force"),
        ("saving", "rule.saving-and-endings"),
        ("cost", "rule.action-resolution"),
    ] {
        let reply = book.rules(phrase).unwrap();
        let Some(Answer::Rule(a)) = reply.answer else {
            panic!("{phrase}")
        };
        assert_eq!(a.details.id, topic);
        assert_eq!(book.rules(topic).unwrap().answer, Some(Answer::Rule(a)));
    }
    assert_eq!(book.rules("and").unwrap().status, Status::Ambiguous);
    for phrase in [
        "draw extra unknown",
        "food from unseen card",
        "permanent event eye",
        "locked cost extra",
    ] {
        assert_ne!(
            book.rules(phrase).unwrap().status,
            Status::Answered,
            "{phrase}"
        );
    }
    assert!(book.rules("?!").is_err());
}

#[test]
fn focused_records_are_strict_and_shared_with_checkout_validation() {
    for case in 0..15 {
        let temp = public_fixture();
        let mut v = read_briefs(temp.path());
        match case {
            0 => v["schema_version"] = json!(99),
            1 => v["focused"][0]["topic_id"] = json!("rule.missing"),
            2 => v["focused"][0]["summary"] = json!(" "),
            3 => v["focused"][0]["conditions"] = json!([]),
            4 => v["focused"][0]["source_refs"][0]["pdf_page"] = json!(25),
            5 => v["focused"][0]["source_refs"][0]["source_id"] = json!("other"),
            6 => v["focused"][0]["extra"] = json!(true),
            7 => v["focused"][1]["phrases"] = json!(["DRAW---"]),
            8 => v["focused"][0]["phrases"] = json!(["Action resolution"]),
            9 => v["focused"][0]["phrases"] = json!(["?!"]),
            10 => v["focused"] = json!([]),
            11 => v["focused"] = Value::Null,
            12 => v["focused"][0]["summary"] = json!("\u{001b}[31munsafe"),
            13 => v["focused"][0]["conditions"] = json!(["line\nbreak"]),
            _ => v["focused"][0]["source_refs"][0]["locator"] = json!("bad\u{001b}"),
        }
        write_briefs(temp.path(), &v);
        assert!(RuleBook::load(temp.path()).is_err(), "{case}");
        let error = seventh_rules::validate_checkout(temp.path()).unwrap_err();
        let path = match error {
            seventh_rules::ValidationError::Json { path, .. }
            | seventh_rules::ValidationError::Invalid { path, .. } => path,
            other => panic!("unexpected validation failure: {other}"),
        };
        assert!(
            path.ends_with("rules/data/query-answers.json"),
            "{case}: {path:?}"
        );
    }
    let temp = fixture();
    let mut v = read_briefs(temp.path());
    v["focused"][0]["summary"] = json!("Runtime focused <witness>.");
    write_briefs(temp.path(), &v);
    let book = RuleBook::load(temp.path()).unwrap();
    let reply = book.rules("draw").unwrap();
    assert!(query::render_text(&reply).contains("Runtime focused <witness>."));
    assert!(
        query::render_json(&reply)
            .unwrap()
            .contains("Runtime focused <witness>.")
    );
    assert!(
        !query::render_text(&book.rules("action resolution").unwrap()).contains("Runtime focused")
    );
}

#[test]
fn old_schema_and_broken_private_data_do_not_change_public_queries() {
    let temp = fixture();
    let mut v = read_briefs(temp.path());
    v.as_object_mut().unwrap().remove("focused");
    v["schema_version"] = json!(1);
    write_briefs(temp.path(), &v);
    assert!(RuleBook::load(temp.path()).is_ok());
    let before = cli(temp.path(), "setup", true);
    fs::create_dir_all(temp.path().join(".local/rulebook")).unwrap();
    fs::create_dir_all(temp.path().join("expedition")).unwrap();
    fs::write(temp.path().join(".local/rulebook/manifest.json"), b"broken").unwrap();
    fs::write(temp.path().join("expedition/history.json"), b"broken").unwrap();
    assert_eq!(before, cli(temp.path(), "setup", true));
    assert_eq!(
        fs::read(temp.path().join(".local/rulebook/manifest.json")).unwrap(),
        b"broken"
    );
    assert_eq!(
        fs::read(temp.path().join("expedition/history.json")).unwrap(),
        b"broken"
    );
}

#[test]
fn three_player_excess_is_category_specific() {
    let book = RuleBook::load(root()).unwrap();
    let reply = book.rules("hand limit").unwrap();
    let Some(Answer::Rule(answer)) = reply.answer else {
        panic!("expected rule")
    };
    let words: Vec<_> = answer.details.summary.split_whitespace().collect();
    let skills: Vec<u32> = words
        .iter()
        .find(|w| w.starts_with("5/"))
        .unwrap()
        .split('/')
        .map(|n| n.parse().unwrap())
        .collect();
    let bonuses: Vec<u32> = words
        .iter()
        .find(|w| w.starts_with("4/"))
        .unwrap()
        .split('/')
        .map(|n| n.parse().unwrap())
        .collect();
    assert_eq!(skills, [5, 3, 3, 2]);
    assert_eq!(bonuses, [4, 3, 2, 2]);
    assert_eq!(
        (
            3u32.saturating_sub(skills[2]),
            3u32.saturating_sub(bonuses[2])
        ),
        (0, 1)
    );
    assert!(
        answer
            .conditions
            .iter()
            .any(|c| c.contains("each over-limit category"))
    );
}
