//! Check the public Action pool query through the library and real CLI.
use serde_json::{Value, json};
use seventh_rules::query::{
    self, Answer, DeckCountBasis, DeckRequest, DeckResult, QueryError, RuleBook, Status,
};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}
fn run(args: &[&str], cwd: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_seventh"))
        .current_dir(cwd)
        .args(args)
        .output()
        .unwrap()
}
fn success(o: &Output) {
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(o.stderr.is_empty());
}
fn answer(book: &RuleBook, request: &DeckRequest) -> Value {
    let r = book.deck(request).unwrap();
    let text = query::render_text(&r);
    let j: Value = serde_json::from_str(&query::render_json(&r).unwrap()).unwrap();
    assert_eq!(j["schema_version"], 1);
    assert_eq!(j["command"], "deck");
    assert_eq!(j["answer"]["kind"], "deck");
    assert_eq!(j["answer"]["identities_checked"], false);
    assert!(text.contains("Book p. 9"));
    j
}
fn at_rest() -> DeckRequest {
    DeckRequest {
        draw: Some(37),
        discard: Some(10),
        held: Some(3),
        built: Some(0),
        ..DeckRequest::standard(2, 1)
    }
}
fn cli_request(r: &DeckRequest) -> Output {
    let mut args = vec![
        "--root".to_owned(),
        root().to_str().unwrap().to_owned(),
        "--json".into(),
        "deck".into(),
        "--players".into(),
        r.players.to_string(),
        "--curses".into(),
        r.curses.to_string(),
        "--mode".into(),
        r.mode.clone(),
    ];
    for (name, value) in [
        ("--draw", r.draw),
        ("--discard", r.discard),
        ("--held", r.held),
        ("--built", r.built),
        ("--pending", r.pending),
        ("--added", r.added),
        ("--removed", r.removed),
    ] {
        if let Some(n) = value {
            args.extend([name.into(), n.to_string()]);
        }
    }
    run(&args.iter().map(String::as_str).collect::<Vec<_>>(), root())
}

#[test]
fn recipe_and_cli_agree() {
    let book = RuleBook::load(root()).unwrap();
    for (players, curses, expected) in [
        (1, 1, 45),
        (2, 1, 50),
        (3, 1, 55),
        (4, 1, 60),
        (2, 2, 51),
        (4, 3, 62),
    ] {
        let r = DeckRequest::standard(players, curses);
        let j = answer(&book, &r);
        assert_eq!(j["status"], "answered");
        assert_eq!(j["answer"]["result"], "recipe_only");
        assert_eq!(j["answer"]["expected_total"], expected);
        assert_eq!(j["answer"]["recipe"]["common_skills"], 35);
        assert_eq!(j["answer"]["recipe"]["portrait_skills"], 5 * players);
        assert_eq!(j["answer"]["recipe"]["general_curses"], 4);
        assert_eq!(j["answer"]["recipe"]["matching_curses"], curses);
        assert_eq!(j["answer"]["source_refs"][0]["printed_page"], 9);
        assert_eq!(j["answer"]["locations"]["draw"]["basis"], "unknown");
        assert_eq!(j["answer"]["locations"]["pending"]["basis"], "assumed_zero");
        if players == 1 {
            assert!(query::render_text(&book.deck(&r).unwrap()).contains("1 character +"));
        }
        let o = cli_request(&r);
        success(&o);
        assert_eq!(serde_json::from_slice::<Value>(&o.stdout).unwrap(), j);
    }
}

#[test]
fn counts_adjustments_pending_and_inference() {
    let book = RuleBook::load(root()).unwrap();
    let mut r = at_rest();
    let j = answer(&book, &r);
    assert_eq!(j["answer"]["result"], "balanced");
    assert_eq!(j["answer"]["counted_total"], 50);
    assert_eq!(j["answer"]["difference"], 0);
    assert_eq!(j["answer"]["locations"]["built"]["basis"], "supplied");
    r.draw = Some(36);
    let j = answer(&book, &r);
    assert_eq!(j["answer"]["result"], "shortage");
    assert_eq!(j["answer"]["difference"], -1);
    assert!(query::render_text(&book.deck(&r).unwrap()).contains("1 card is missing."));
    r.draw = Some(38);
    assert_eq!(answer(&book, &r)["answer"]["difference"], 1);
    assert!(query::render_text(&book.deck(&r).unwrap()).contains("1 extra card."));
    r.draw = Some(0);
    r.discard = Some(0);
    r.held = Some(0);
    r.removed = Some(50);
    assert_eq!(answer(&book, &r)["answer"]["result"], "balanced");
    r = at_rest();
    r.draw = Some(36);
    r.pending = Some(1);
    assert_eq!(answer(&book, &r)["answer"]["result"], "balanced");
    r.added = Some(3);
    r.removed = Some(2);
    r.pending = Some(2);
    let j = answer(&book, &r);
    assert_eq!(j["answer"]["expected_total"], 51);
    assert_eq!(j["answer"]["result"], "balanced");
    assert_eq!(j["answer"]["adjustments"]["removed"]["basis"], "supplied");
    r = at_rest();
    r.draw = None;
    let j = answer(&book, &r);
    assert_eq!(j["answer"]["result"], "draw_inferred");
    assert_eq!(
        j["answer"]["locations"]["draw"],
        json!({"value":37,"basis":"inferred"})
    );
    assert!(j["answer"]["counted_total"].is_null() && j["answer"]["difference"].is_null());
    r.discard = Some(46);
    assert!(query::render_text(&book.deck(&r).unwrap()).contains("Expected draw pile 1 card,"));
    r.discard = Some(47);
    assert_eq!(answer(&book, &r)["answer"]["locations"]["draw"]["value"], 0);
    r.draw = Some(0);
    r.built = None;
    let j = answer(&book, &r);
    assert_eq!(j["answer"]["result"], "incomplete");
    assert_eq!(j["answer"]["locations"]["built"]["basis"], "unknown");
    assert!(j["answer"]["counted_total"].is_null());
    r.discard = Some(48);
    let j = answer(&book, &r);
    assert_eq!(j["answer"]["result"], "excess");
    assert_eq!(j["answer"]["difference"], 1);
    assert_eq!(j["answer"]["difference_is_lower_bound"], true);
    r = DeckRequest::standard(2, 1);
    r.added = Some(1);
    assert_eq!(answer(&book, &r)["answer"]["result"], "recipe_only");
    let text = query::render_text(&book.deck(&r).unwrap());
    assert!(text.contains("opening pool has 50") && text.contains("Expected pool · 51"));
}

#[test]
fn unsupported_and_invalid_inputs() {
    let book = RuleBook::load(root()).unwrap();
    let mut r = at_rest();
    r.mode = "  Variant <script>\n\u{1b}[31m  ".into();
    let reply = book.deck(&r).unwrap();
    assert_eq!(reply.status, Status::Unknown);
    let Some(Answer::Deck(a)) = &reply.answer else {
        panic!("deck")
    };
    assert_eq!(a.result, DeckResult::UnsupportedMode);
    assert!(a.recipe.is_none() && a.expected_total.is_none() && a.difference.is_none());
    assert_eq!(a.mode, "variant <script>\n\u{1b}[31m");
    assert_eq!(a.counted_total, Some(50));
    let text = query::render_text(&reply);
    assert!(!text.contains("<script>") && !text.contains('\u{1b}'));
    assert!(!format!("{reply:?}").contains("script"));
    r.mode = "  STANDARD  ".into();
    assert_eq!(answer(&book, &r)["answer"]["mode"], "standard");
    for r in [
        DeckRequest::standard(0, 1),
        DeckRequest::standard(5, 1),
        DeckRequest::standard(1, 0),
        DeckRequest::standard(1, u32::MAX),
        DeckRequest {
            mode: "  ".into(),
            ..at_rest()
        },
        DeckRequest {
            draw: Some(u32::MAX),
            discard: Some(1),
            ..at_rest()
        },
        DeckRequest {
            added: Some(u32::MAX),
            ..at_rest()
        },
        DeckRequest {
            removed: Some(51),
            ..at_rest()
        },
        DeckRequest {
            mode: "other".into(),
            draw: Some(u32::MAX),
            discard: Some(1),
            ..at_rest()
        },
    ] {
        assert!(matches!(r.validate(), Err(QueryError::InvalidInput { .. })));
        assert!(book.deck(&r).is_err());
        let o = cli_request(&r);
        assert_eq!(o.status.code(), Some(2));
        assert!(o.stdout.is_empty());
    }
    let mut r = at_rest();
    r.pending = Some(0);
    let Some(Answer::Deck(a)) = book.deck(&r).unwrap().answer else {
        panic!("deck")
    };
    assert_eq!(a.locations.pending.basis, DeckCountBasis::Supplied);
}

#[test]
fn cli_validation_precedes_root_and_private_selection() {
    let t = tempfile::tempdir().unwrap();
    for args in [
        vec!["deck", "--players", "-1", "--curses", "1"],
        vec!["deck", "--players", "2", "--curses", "0"],
        vec!["deck", "--players", "2", "--curses", "4294967296"],
        vec!["deck", "--players", "2", "--curses", "1", "--mode", ""],
        vec![
            "deck",
            "--players",
            "2",
            "--curses",
            "1",
            "--draw",
            "4294967295",
            "--held",
            "1",
        ],
        vec!["deck", "--players", "2"],
        vec![
            "--history",
            "missing",
            "deck",
            "--players",
            "2",
            "--curses",
            "1",
        ],
        vec![
            "deck",
            "--players",
            "2",
            "--curses",
            "1",
            "--snapshot",
            "missing",
        ],
        vec![
            "--checkpoint",
            "missing",
            "deck",
            "--players",
            "2",
            "--curses",
            "1",
        ],
    ] {
        let mut full = vec!["--root", "/missing/root"];
        full.extend(args);
        let o = run(&full, t.path());
        assert_eq!(
            o.status.code(),
            Some(2),
            "{}",
            String::from_utf8_lossy(&o.stderr)
        );
        assert!(o.stdout.is_empty() && !o.stderr.is_empty());
    }
    let o = run(
        &[
            "--root",
            "/missing/root",
            "deck",
            "--players",
            "2",
            "--curses",
            "1",
        ],
        t.path(),
    );
    assert_eq!(o.status.code(), Some(1));
    for args in [&["--help"][..], &["deck", "--help"], &["--version"]] {
        success(&run(args, t.path()));
    }
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let e = entry.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_tree(&e.path(), &dest);
        } else {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}

#[test]
fn public_queries_ignore_broken_private_files() {
    let t = tempfile::tempdir().unwrap();
    let r = t.path();
    copy_tree(&root().join("rules"), &r.join("rules"));
    fs::create_dir_all(r.join("expedition")).unwrap();
    fs::create_dir_all(r.join(".local/rulebook")).unwrap();
    let paths = [
        r.join("expedition/history.json"),
        r.join(".local/rulebook/manifest.json"),
    ];
    for p in &paths {
        fs::write(p, b"broken sentinel").unwrap();
    }
    for args in [
        vec!["deck", "--players", "2", "--curses", "1"],
        vec!["rules", "movement"],
        vec!["icon", "mandatory"],
        vec!["odds", "--cards", "3", "--stars", "2"],
    ] {
        for json in [false, true] {
            let mut full = vec!["--root", r.to_str().unwrap()];
            if json {
                full.push("--json");
            }
            full.extend(&args);
            success(&run(&full, r));
        }
    }
    for p in &paths {
        assert_eq!(fs::read(p).unwrap(), b"broken sentinel");
    }
}
