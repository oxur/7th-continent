//! Independent physical-subset and consumer checks for modelled draws.

use serde_json::Value;
use seventh_rules::query::{
    Answer, DrawGroup, DrawProfile, InclusiveRange, ModelOddsAnswer, ModelOddsRequest, ModelResult,
    RuleBook, Status, SuccessModifiers,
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
fn profile(groups: &[(u32, u32, u32, u32, u32)]) -> DrawProfile {
    DrawProfile {
        schema_version: 1,
        label: "Fictional".into(),
        remaining: groups.iter().map(|g| g.0).sum(),
        complete: true,
        ordered: false,
        groups: groups
            .iter()
            .map(|&(count, whole, left, right, sevens)| DrawGroup {
                count,
                whole,
                left,
                right,
                sevens,
            })
            .collect(),
    }
}
fn request(profile: DrawProfile, cards: (u32, u32), stars: (u32, u32)) -> ModelOddsRequest {
    ModelOddsRequest {
        profile,
        cards: InclusiveRange {
            start: cards.0,
            end: cards.1,
        },
        stars: InclusiveRange {
            start: stars.0,
            end: stars.1,
        },
        modifiers: SuccessModifiers::default(),
        minimum: None,
        locked: false,
    }
}
fn answer(req: &ModelOddsRequest) -> ModelOddsAnswer {
    let reply = book().modelled_odds(req).unwrap();
    let Some(Answer::ModelledOdds(a)) = reply.answer else {
        panic!("expected model")
    };
    *a
}
fn number(s: &str) -> u128 {
    s.parse().unwrap()
}
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_seventh"))
        .current_dir(root())
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn exhaustive_physical_subsets_match_every_cell_and_gain() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("profile.json");
    type Group = (u32, u32, u32, u32, u32);
    let decks: &[&[Group]] = &[
        &[(3, 0, 0, 0, 0)],
        &[(2, 0, 1, 0, 0), (2, 0, 0, 1, 0), (1, 0, 2, 0, 0)],
        &[
            (2, 1, 1, 0, 1),
            (1, 0, 1, 1, 0),
            (2, 1, 0, 1, 0),
            (1, 0, 0, 0, 0),
        ],
        &[
            (5, 1, 0, 0, 0),
            (3, 0, 1, 0, 0),
            (3, 0, 0, 1, 0),
            (1, 0, 0, 0, 0),
        ],
        &[(1, 1, 0, 0, 0), (1, 0, 1, 1, 0)],
        &[(1, 1, 1, 0, 0), (1, 0, 0, 1, 0)],
    ];
    for groups in decks {
        let p = profile(groups);
        let n = p.remaining;
        fs::write(&file, serde_json::to_vec(&p).unwrap()).unwrap();
        let mut cards = Vec::new();
        for g in &p.groups {
            for _ in 0..g.count {
                cards.push(*g);
            }
        }
        for (bonus, seven_bonus) in [(0, 0), (2, 0), (1, 2)] {
            let mut req = request(p.clone(), (0, n), (0, 10));
            req.modifiers = SuccessModifiers {
                bonus,
                seven_bonus,
                unresolved_effect: false,
            };
            let a = answer(&req);
            let cards_arg = format!("0..{n}");
            let bonus_arg = bonus.to_string();
            let seven_arg = seven_bonus.to_string();
            let args = [
                "odds",
                "--profile",
                file.to_str().unwrap(),
                "--cards",
                &cards_arg,
                "--stars",
                "0..10",
                "--bonus",
                &bonus_arg,
                "--seven-bonus",
                &seven_arg,
            ];
            let text = run(&args);
            assert!(text.status.success());
            let text = String::from_utf8(text.stdout).unwrap();
            let mut json_args = vec!["--json"];
            json_args.extend(args);
            let json = run(&json_args);
            assert!(json.status.success());
            let json: Value = serde_json::from_slice(&json.stdout).unwrap();
            assert_eq!(
                json["answer"]["rows"],
                serde_json::to_value(&a.rows).unwrap()
            );
            let mut wins = vec![vec![0u128; 11]; n as usize + 1];
            let mut mass = vec![0u128; n as usize + 1];
            for mask in 0u32..(1u32 << n) {
                let (mut w, mut l, mut r, mut s) = (0, 0, 0, 0);
                for (i, c) in cards.iter().enumerate() {
                    if mask & (1 << i) != 0 {
                        w += c.whole;
                        l += c.left;
                        r += c.right;
                        s += c.sevens;
                    }
                }
                let k = mask.count_ones() as usize;
                let score = w + l.min(r) + bonus + seven_bonus * s;
                mass[k] += 1;
                for threshold in 0..=10 {
                    if score >= threshold {
                        wins[k][threshold as usize] += 1;
                    }
                }
            }
            for row in &a.rows {
                assert_eq!(row.result, ModelResult::Computed);
                let prob = row.probability.as_ref().unwrap();
                assert!(text.contains(&prob.display));
                let k = row.cards as usize;
                let t = row.stars as usize;
                assert_eq!(number(&prob.winning_hands), wins[k][t]);
                assert_eq!(number(&prob.total_hands), mass[k]);
                assert_eq!(row.remaining, Some(n - row.cards));
                if k == 0 {
                    assert!(row.gain.is_none());
                } else {
                    let gain = row.gain.as_ref().unwrap();
                    let num = (wins[k][t] * mass[k - 1] - wins[k - 1][t] * mass[k]) * 100;
                    let den = mass[k] * mass[k - 1];
                    assert_eq!(
                        number(&gain.numerator) * den,
                        num * number(&gain.denominator)
                    );
                }
            }
            for (k, count) in mass.iter().enumerate() {
                assert_eq!(a.rows.iter().filter(|r| r.cards as usize == k).count(), 11);
                assert!(*count > 0);
            }
        }
    }
}

#[test]
fn worked_example_correlation_and_rounding() {
    let a = answer(&request(
        profile(&[
            (5, 1, 0, 0, 0),
            (3, 0, 1, 0, 0),
            (3, 0, 0, 1, 0),
            (1, 0, 0, 0, 0),
        ]),
        (8, 10),
        (6, 6),
    ));
    let values: Vec<_> = a
        .rows
        .iter()
        .map(|r| {
            let p = r.probability.as_ref().unwrap();
            (
                p.winning_hands.as_str(),
                p.total_hands.as_str(),
                r.gain.as_ref().map(|g| g.display.as_str()),
            )
        })
        .collect();
    assert_eq!(
        values,
        [
            ("72", "495", None),
            ("118", "220", Some("+39.09 pp")),
            ("66", "66", Some("+46.36 pp"))
        ]
    );
    let a = answer(&request(
        profile(&[(1, 1, 0, 0, 0), (1, 0, 1, 1, 0)]),
        (1, 1),
        (1, 1),
    ));
    let b = answer(&request(
        profile(&[(1, 1, 1, 0, 0), (1, 0, 0, 1, 0)]),
        (1, 1),
        (1, 1),
    ));
    assert_eq!(a.rows[0].probability.as_ref().unwrap().winning_hands, "2");
    assert_eq!(b.rows[0].probability.as_ref().unwrap().winning_hands, "1");
    let c = answer(&request(
        profile(&[(1, 1, 0, 0, 0), (2, 0, 0, 0, 0)]),
        (1, 2),
        (1, 1),
    ));
    assert_eq!(c.rows[0].probability.as_ref().unwrap().display, "33.33%");
    assert_eq!(c.rows[1].probability.as_ref().unwrap().display, "66.67%");
    assert_eq!(c.rows[1].gain.as_ref().unwrap().display, "+33.33 pp");
}

#[test]
fn hundred_card_extremes_are_lossless_and_honest() {
    let a = answer(&request(
        profile(&[(50, 1, 0, 0, 0), (50, 0, 0, 0, 0)]),
        (49, 51),
        (1, 50),
    ));
    let row = |k, t| {
        a.rows
            .iter()
            .find(|r| r.cards == k && r.stars == t)
            .unwrap()
    };
    let tiny = row(50, 50).probability.as_ref().unwrap();
    assert_eq!(tiny.winning_hands, "1");
    assert_eq!(tiny.total_hands, "100891344545564193334812497256");
    assert_eq!(tiny.display, "<0.01%");
    assert_eq!(row(50, 1).probability.as_ref().unwrap().display, ">99.99%");
    assert_eq!(row(50, 50).gain.as_ref().unwrap().display, "<0.01 pp");
    assert_eq!(row(51, 50).probability.as_ref().unwrap().display, "<0.01%");
    assert_eq!(row(49, 50).probability.as_ref().unwrap().display, "0%");
}

#[test]
fn restrictions_and_unknowns_preserve_valid_rows() {
    let p = profile(&[(2, 1, 0, 0, 0), (1, 0, 0, 0, 1)]);
    let mut req = request(p.clone(), (0, 4), (1, 1));
    req.minimum = Some(1);
    let a = answer(&req);
    assert_eq!(
        a.rows.iter().map(|r| r.result).collect::<Vec<_>>(),
        [
            ModelResult::BelowMinimum,
            ModelResult::Computed,
            ModelResult::Computed,
            ModelResult::Computed,
            ModelResult::CrossesDiscard
        ]
    );
    assert_eq!(a.rows[3].remaining, Some(0));
    assert_eq!(a.rows[4].remaining, None);
    req.locked = true;
    let a = answer(&req);
    assert_eq!(a.rows[2].result, ModelResult::Locked);
    assert!(a.rows[1].probability.is_some());
    req.minimum = None;
    assert_eq!(answer(&req).rows[0].result, ModelResult::UnknownCost);
    req.locked = false;
    req.modifiers.unresolved_effect = true;
    let a = answer(&req);
    assert_eq!(a.rows[1].result, ModelResult::BaseOnly);
    assert!(a.rows[1].probability.is_none() && a.rows[1].base_probability.is_some());
    assert!(a.rows[2].gain.is_none() && a.rows[2].base_gain.is_some());
    req.modifiers.unresolved_effect = false;
    req.profile.complete = false;
    assert_eq!(answer(&req).rows[1].result, ModelResult::IncompleteProfile);
    req.profile.remaining = 2;
    assert_eq!(
        answer(&req).rows[1].result,
        ModelResult::ContradictoryProfile
    );
    req.profile = p;
    req.profile.ordered = true;
    assert_eq!(answer(&req).rows[1].result, ModelResult::OrderedPile);
    req.profile = profile(&[(101, 0, 0, 0, 0)]);
    assert_eq!(answer(&req).rows[1].result, ModelResult::ResourceLimit);
    assert_eq!(book().modelled_odds(&req).unwrap().status, Status::Unknown);
}

#[test]
fn bounded_work_preserves_trivial_draws() {
    let groups = (0..100)
        .map(|i| DrawGroup {
            count: 1,
            whole: i * 1000,
            left: i * 13 % 31,
            right: i * 19 % 29,
            sevens: i % 7,
        })
        .collect();
    let p = DrawProfile {
        schema_version: 1,
        label: "Stress".into(),
        remaining: 100,
        complete: true,
        ordered: false,
        groups,
    };
    let a = answer(&request(p, (0, 100), (1, 1)));
    assert_eq!(a.rows[0].result, ModelResult::Computed);
    assert_eq!(a.rows[100].result, ModelResult::Computed);
    assert!(
        a.rows
            .iter()
            .any(|r| r.result == ModelResult::ResourceLimit)
    );
}

#[test]
fn profile_parser_is_strict_and_bounded() {
    let good = br#"{"schema_version":1,"label":"x","remaining":1,"complete":true,"ordered":false,"groups":[{"count":1,"whole":0,"left":0,"right":0,"sevens":0}]}"#;
    assert!(DrawProfile::parse(good).is_ok());
    for text in [
        r#"{"schema_version":1,"label":"x","remaining":1,"complete":true,"ordered":false,"groups":[{"count":1}]}"#,
        r#"{"schema_version":1,"schema_version":1,"label":"x","remaining":0,"complete":true,"ordered":false,"groups":[]}"#,
        r#"{"schema_version":1,"label":"x","remaining":0,"complete":true,"ordered":false,"groups":[],"extra":1}"#,
        r#"{"schema_version":1,"label":"","remaining":0,"complete":true,"ordered":false,"groups":[]}"#,
        r#"{"schema_version":1,"label":"x","remaining":4294967296,"complete":true,"ordered":false,"groups":[]}"#,
    ] {
        assert!(DrawProfile::parse(text.as_bytes()).is_err());
    }
    assert!(DrawProfile::parse(&vec![b' '; 65_537]).is_err());
    let mut p = profile(&[(1, u32::MAX, 0, 0, 0), (1, 1, 0, 0, 0)]);
    assert!(p.validate().is_err());
    p = profile(&[(1, 0, 0, 0, 1)]);
    let mut req = request(p, (0, 1), (0, 1));
    req.modifiers.seven_bonus = u32::MAX;
    assert!(req.validate().is_ok());
    req.modifiers.bonus = 1;
    assert!(req.validate().is_err());
    req.cards = InclusiveRange { start: 0, end: 127 };
    req.stars = InclusiveRange { start: 0, end: 127 };
    assert!(req.validate().is_err());
}

#[test]
fn cli_provenance_labels_effects_and_preflight() {
    let path = "examples/draws/half-stars.json";
    let args = [
        "odds",
        "--profile",
        path,
        "--cards",
        "8..10",
        "--stars",
        "6",
    ];
    let out = run(&args);
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("14.55%") && text.contains("+39.09 pp") && text.contains("100%"));
    let mut json_args = vec!["--json"];
    json_args.extend(args);
    let out = run(&json_args);
    let j: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(j["answer"]["kind"], "modelled_odds");
    let refs = j["answer"]["source_refs"].as_array().unwrap();
    assert!(refs.iter().any(|r| r["printed_page"] == 12));
    assert!(refs.iter().any(|r| r["printed_page"] == 17));
    assert!(refs.iter().all(|r| r["printed_page"] != 13));
    assert_eq!(
        j["answer"]["rows"][1]["probability"]["winning_hands"],
        "118"
    );
    let tally = run(&[
        "tally",
        "--left",
        "1",
        "--right",
        "1",
        "--sevens",
        "1",
        "--seven-bonus",
        "2",
    ]);
    let text = String::from_utf8(tally.stdout).unwrap();
    assert!(text.contains("1 pair.") || text.contains("1 pair +"));
    assert!(text.contains("confirmed lucky 7 benefit") && !text.contains("inactive"));
    for args in [
        vec!["odds", "--cards", "1", "--stars", "1", "--bonus", "0"],
        vec!["odds", "--cards", "1", "--stars", "1..2"],
        vec![
            "odds",
            "--profile",
            "missing",
            "--cards",
            "2..1",
            "--stars",
            "1",
        ],
        vec![
            "odds",
            "--profile",
            "missing",
            "--cards",
            "0..127",
            "--stars",
            "0..127",
        ],
        vec![
            "--snapshot",
            "missing",
            "odds",
            "--profile",
            "missing",
            "--cards",
            "1",
            "--stars",
            "1",
        ],
    ] {
        let mut full = vec!["--root", "/missing-seventh-root"];
        full.extend(args);
        let out = run(&full);
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
    }
    let out = run(&[
        "odds",
        "--profile",
        "missing",
        "--cards",
        "1",
        "--stars",
        "1",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    let t = tempfile::tempdir().unwrap();
    let file = t.path().join("profile.json");
    let mut p = profile(&[(1, 1, 0, 0, 0)]);
    p.label = "a\n\u{1b}[31m<b>*".into();
    fs::write(&file, serde_json::to_vec(&p).unwrap()).unwrap();
    let out = run(&[
        "odds",
        "--profile",
        file.to_str().unwrap(),
        "--cards",
        "1",
        "--stars",
        "1",
    ]);
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(!text.contains('\u{1b}') && text.contains("a  "));
    assert!(text.contains("&lt;b&gt;\\*") && !text.contains("<b>"));
    #[cfg(unix)]
    {
        let link = t.path().join("link");
        std::os::unix::fs::symlink(&file, &link).unwrap();
        assert!(DrawProfile::load(&link).is_err());
    }
    assert!(DrawProfile::load(t.path()).is_err());
}
