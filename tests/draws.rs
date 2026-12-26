//! Printed comparisons and revealed-hand scoring through the API and CLI.

use serde_json::{Value, json};
use seventh_rules::query::{
    self, Answer, InclusiveRange, OddsCell, PrintedOddsRequest, RuleBook, Status, SuccessModifiers,
    SuccessSymbols, TallyRequest, score_successes,
};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}
fn book() -> RuleBook {
    RuleBook::load(root()).unwrap()
}
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_seventh"))
        .args(args)
        .current_dir(root())
        .output()
        .unwrap()
}
fn json_reply(args: &[&str]) -> Value {
    let out = run(args);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.stderr.is_empty());
    serde_json::from_slice(&out.stdout).unwrap()
}
fn request(s: &str, stars: u32) -> PrintedOddsRequest {
    PrintedOddsRequest {
        cards: s.parse().unwrap(),
        stars,
    }
}

#[test]
fn chart_matches_every_legacy_cell_and_boundaries() {
    let b = book();
    let mut printed = 0;
    let mut blank = 0;
    for stars in 1..=7 {
        let r = b.printed_odds(&request("0..7", stars)).unwrap();
        let Some(Answer::PrintedComparison(a)) = r.answer else {
            panic!()
        };
        assert_eq!(a.rows.len(), 8);
        for row in a.rows {
            let Some(Answer::Odds(old)) = b.odds(row.cards, stars).answer else {
                panic!()
            };
            assert_eq!((row.percentage, row.cell), (old.percentage, old.cell));
            match row.cell {
                OddsCell::Printed => printed += 1,
                OddsCell::Blank => blank += 1,
                OddsCell::OutOfRange => assert!(row.cards == 0 || row.cards == 7),
            }
        }
    }
    assert_eq!((printed, blank), (34, 8));
    let r = b.printed_odds(&request("0..7", 6)).unwrap();
    assert_eq!(r.status, Status::Unknown);
    let Some(Answer::PrintedComparison(a)) = r.answer else {
        panic!()
    };
    assert_eq!(
        a.rows.iter().map(|r| r.percentage).collect::<Vec<_>>(),
        vec![None, None, None, Some(1), Some(4), Some(11), Some(22), None]
    );
    let one = b.printed_odds(&request("6..6", 6)).unwrap();
    assert_eq!(one.status, Status::Answered);
    let high = b
        .printed_odds(&request("4294967294..4294967295", 1))
        .unwrap();
    assert_eq!(high.status, Status::Unknown);
}

#[test]
fn range_validation_is_bounded_and_checks_direct_construction() {
    for s in [
        "",
        "1",
        "1...2",
        "1..",
        "..2",
        "-1..2",
        "2..1",
        "0..128",
        "0..4294967296",
        "1..2..3",
        "1..+2",
    ] {
        assert!(s.parse::<InclusiveRange>().is_err(), "{s}");
    }
    for s in ["0..127", "4294967295..4294967295", "00..01"] {
        assert!(s.parse::<InclusiveRange>().is_ok(), "{s}");
    }
    let b = book();
    assert!(
        b.printed_odds(&PrintedOddsRequest {
            cards: InclusiveRange {
                start: 0,
                end: u32::MAX
            },
            stars: 1
        })
        .is_err()
    );
    assert!(
        b.printed_odds(&PrintedOddsRequest {
            cards: InclusiveRange { start: 2, end: 1 },
            stars: 1
        })
        .is_err()
    );
}

#[test]
fn scoring_cases_and_finality() {
    let cases = [
        (3, 4, 2, 0, 0, 0, false, 5, 2, 0, Some(5)),
        (0, 2, 0, 0, 0, 0, false, 0, 2, 0, Some(0)),
        (0, 0, 0, 0, 0, 0, false, 0, 0, 0, Some(0)),
        (0, 0, 0, 3, 0, 0, false, 0, 0, 0, Some(0)),
        (0, 0, 0, 3, 0, 2, false, 6, 0, 0, Some(6)),
        (1, 1, 1, 0, 2, 0, false, 4, 0, 0, Some(4)),
        (3, 2, 4, 1, 0, 0, true, 5, 0, 2, None),
    ];
    let b = book();
    for (whole, left, right, sevens, bonus, seven_bonus, unresolved_effect, known, sl, sr, total) in
        cases
    {
        let req = TallyRequest {
            symbols: SuccessSymbols {
                whole,
                left,
                right,
                sevens,
            },
            modifiers: SuccessModifiers {
                bonus,
                seven_bonus,
                unresolved_effect,
            },
        };
        let score = score_successes(&req.symbols, &req.modifiers).unwrap();
        assert_eq!(
            (
                score.known_successes,
                score.spare_left,
                score.spare_right,
                score.total_successes
            ),
            (known, sl, sr, total)
        );
        let reply = b.tally(&req).unwrap();
        assert_eq!(
            reply.status,
            if total.is_some() {
                Status::Answered
            } else {
                Status::Unknown
            }
        );
        let Some(Answer::Tally(a)) = reply.answer else {
            panic!()
        };
        assert_eq!(a.score, score);
        assert_eq!(a.details.source_refs[0].printed_page, Some(12));
        assert!(!format!("{a:?}").contains("whole"));
    }
}

#[test]
fn checked_score_arithmetic() {
    let m = u32::MAX;
    assert_eq!(
        score_successes(
            &SuccessSymbols {
                whole: m,
                ..Default::default()
            },
            &Default::default()
        )
        .unwrap()
        .total_successes,
        Some(m)
    );
    for (symbols, modifiers) in [
        (
            SuccessSymbols {
                whole: m,
                left: 1,
                right: 1,
                sevens: 0,
            },
            SuccessModifiers::default(),
        ),
        (
            SuccessSymbols {
                sevens: m,
                ..Default::default()
            },
            SuccessModifiers {
                seven_bonus: m,
                ..Default::default()
            },
        ),
        (
            SuccessSymbols {
                whole: m,
                ..Default::default()
            },
            SuccessModifiers {
                bonus: 1,
                unresolved_effect: true,
                ..Default::default()
            },
        ),
        (
            SuccessSymbols {
                whole: m,
                sevens: 1,
                ..Default::default()
            },
            SuccessModifiers {
                seven_bonus: 1,
                ..Default::default()
            },
        ),
    ] {
        assert!(score_successes(&symbols, &modifiers).is_err());
        assert!(TallyRequest { symbols, modifiers }.validate().is_err());
    }
}

#[test]
fn cli_text_json_and_legacy_single_paths() {
    let a = json_reply(&["--json", "odds", "--cards", "0..7", "--stars", "6"]);
    assert_eq!(a["answer"]["kind"], "printed_comparison");
    assert_eq!(a["answer"]["rows"][0]["cell"], "out_of_range");
    assert_eq!(a["answer"]["rows"][1]["cell"], "blank");
    assert_eq!(a["answer"]["rows"][6]["percentage"], 22);
    let text = String::from_utf8(run(&["odds", "--cards", "0..7", "--stars", "6"]).stdout).unwrap();
    assert!(text.contains("blank") && text.contains("outside chart") && text.contains("22%"));
    let single = json_reply(&["--json", "odds", "--cards", "+003", "--stars", "2"]);
    assert_eq!(single["answer"]["kind"], "odds");
    assert_eq!(single["answer"]["percentage"], 75);
    let one = json_reply(&["--json", "odds", "--cards", "6..6", "--stars", "6"]);
    assert_eq!(one["answer"]["rows"].as_array().unwrap().len(), 1);
    let args = [
        "--json",
        "tally",
        "--whole",
        "3",
        "--left",
        "4",
        "--right",
        "2",
        "--unresolved-effect",
    ];
    let j = json_reply(&args);
    assert_eq!(j["status"], "unknown");
    assert_eq!(j["answer"]["score"]["known_successes"], 5);
    assert_eq!(j["answer"]["score"]["total_successes"], Value::Null);
    assert!(
        j["answer"]["assumptions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v.as_str().unwrap().contains("may change"))
    );
    let text = String::from_utf8(run(&args[1..]).stdout).unwrap();
    assert!(
        text.contains("5 known successes")
            && text.contains("unresolved")
            && text.contains("Book p. 12")
    );
    assert_eq!(
        query::render_json(&book().tally(&TallyRequest::default()).unwrap())
            .unwrap()
            .parse::<Value>()
            .unwrap()["answer"]["score"]["total_successes"],
        json!(0)
    );
}

#[test]
fn invalid_inputs_precede_root_loading_and_public_selectors_fail() {
    for args in [
        vec!["odds", "--cards", "2..1", "--stars", "2"],
        vec!["odds", "--cards", "0..128", "--stars", "2"],
        vec!["odds", "--cards", "1...2", "--stars", "2"],
        vec!["odds", "--cards", "4294967296", "--stars", "2"],
        vec![
            "tally",
            "--whole",
            "4294967295",
            "--left",
            "1",
            "--right",
            "1",
        ],
        vec![
            "tally",
            "--sevens",
            "4294967295",
            "--seven-bonus",
            "4294967295",
            "--unresolved-effect",
        ],
        vec!["--snapshot", "missing", "tally"],
        vec![
            "--history",
            "missing",
            "odds",
            "--cards",
            "1..2",
            "--stars",
            "1",
        ],
    ] {
        let mut full = vec!["--root", "/nonexistent-seventh-test"];
        full.extend(args.iter().copied());
        let out = run(&full);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty() && !out.stderr.is_empty());
    }
    for args in [vec!["tally", "--help"], vec!["odds", "--help"]] {
        assert!(run(&args).status.success());
    }
    let out = run(&["--root", "/nonexistent-seventh-test", "tally"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
}

#[test]
fn public_queries_ignore_corrupt_private_files_and_do_not_write() {
    let t = tempfile::tempdir().unwrap();
    let root = t.path();
    fn copy(from: &Path, to: &Path) {
        fs::create_dir_all(to).unwrap();
        for e in fs::read_dir(from).unwrap() {
            let e = e.unwrap();
            if e.file_type().unwrap().is_dir() {
                copy(&e.path(), &to.join(e.file_name()));
            } else {
                fs::copy(e.path(), to.join(e.file_name())).unwrap();
            }
        }
    }
    copy(&self::root().join("rules"), &root.join("rules"));
    fs::create_dir_all(root.join("expedition")).unwrap();
    fs::create_dir_all(root.join(".local/rulebook")).unwrap();
    let history = root.join("expedition/history.json");
    let manifest = root.join(".local/rulebook/manifest.json");
    fs::write(&history, b"bad history").unwrap();
    fs::write(&manifest, b"bad manifest").unwrap();
    for args in [
        vec!["odds", "--cards", "0..7", "--stars", "6"],
        vec!["tally", "--whole", "3", "--left", "4", "--right", "2"],
    ] {
        let mut full = vec!["--root", root.to_str().unwrap(), "--json"];
        full.extend(args.iter().copied());
        assert!(run(&full).status.success());
    }
    assert_eq!(fs::read(history).unwrap(), b"bad history");
    assert_eq!(fs::read(manifest).unwrap(), b"bad manifest");
}
