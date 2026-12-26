//! Exercise grounded queries through the public API and actual binary.
use serde_json::{Value, json};
use seventh_rules::query::{self, Answer, OddsCell, QueryError, Reply, RuleBook, Status};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}
fn read_json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}
fn data(file: &str) -> Value {
    read_json(&root().join("rules/data").join(file))
}
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_tree(&e.path(), &dest);
        } else {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}
fn fixture() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    copy_tree(&root().join("rules"), &t.path().join("rules"));
    t
}
fn mutate(root: &Path, file: &str, change: impl FnOnce(&mut Value)) {
    let p = root.join("rules/data").join(file);
    let mut v = read_json(&p);
    change(&mut v);
    fs::write(p, serde_json::to_vec_pretty(&v).unwrap()).unwrap();
}
fn id_set(reply: &Reply) -> Vec<String> {
    match &reply.answer {
        Some(Answer::Rule(a)) => vec![a.details.id.clone()],
        Some(Answer::Icon(a)) => vec![a.details.id.clone()],
        Some(Answer::Action(a)) => vec![a.details.id.clone()],
        Some(Answer::Odds(a)) => vec![a.details.id.clone()],
        Some(_) => panic!("unexpected expedition answer for a rule lookup"),
        None => reply.candidates.iter().map(|c| c.id.clone()).collect(),
    }
}
fn run(args: &[&str], cwd: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_seventh"))
        .current_dir(cwd)
        .args(args)
        .output()
        .unwrap()
}
fn success(o: &Output) {
    assert!(
        o.status.success(),
        "status {} stderr {}",
        o.status,
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(o.stderr.is_empty());
}
fn output_json(o: &Output) -> Value {
    success(o);
    assert!(o.stdout.ends_with(b"\n"));
    assert_eq!(o.stdout.iter().filter(|b| **b == b'\n').count(), 1);
    serde_json::from_slice(&o.stdout).unwrap()
}

#[test]
fn whole_population_names_aliases_and_appearances() {
    let book = query::load(root()).unwrap();
    for (file, is_rule, count) in [
        ("topics.json", true, 7),
        ("icons.json", false, 36),
        ("actions.json", false, 21),
    ] {
        let v = data(file);
        let records = v["records"].as_array().unwrap();
        assert_eq!(records.len(), count);
        for r in records {
            let id = r["id"].as_str().unwrap();
            let mut terms = vec![
                id,
                r.get("title")
                    .or_else(|| r.get("name"))
                    .unwrap()
                    .as_str()
                    .unwrap(),
            ];
            terms.extend(
                r["aliases"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_str().unwrap()),
            );
            if !is_rule {
                terms.push(r["appearance"].as_str().unwrap());
            }
            for term in terms {
                let result = if is_rule {
                    book.rules(term)
                } else {
                    book.icon(term)
                }
                .unwrap();
                assert!(
                    matches!(result.status, Status::Answered | Status::Ambiguous),
                    "{term}"
                );
                assert!(
                    id_set(&result).iter().any(|x| x == id),
                    "{term}: {result:?}"
                );
                let ids = id_set(&result);
                assert!(ids.windows(2).all(|w| w[0] < w[1]));
                assert_eq!(
                    result,
                    if is_rule {
                        book.rules(term)
                    } else {
                        book.icon(term)
                    }
                    .unwrap()
                );
            }
            let upper = format!("  {}  ", id.to_uppercase());
            let result = if is_rule {
                book.rules(&upper)
            } else {
                book.icon(&upper)
            }
            .unwrap();
            assert_eq!(id_set(&result), [id]);
        }
    }
}

#[test]
fn tiers_normalization_and_unknowns() {
    let book = RuleBook::load(root()).unwrap();
    assert_eq!(
        id_set(&book.rules("MOVEMENT").unwrap()),
        ["rule.exploration-and-movement"]
    );
    assert_eq!(id_set(&book.icon("mandatory").unwrap()), ["icon.mandatory"]);
    assert_eq!(
        id_set(&book.rules("  hand---limit ").unwrap()),
        ["rule.setup-and-limits"]
    );
    let ambiguous = book.rules("and").unwrap();
    assert_eq!(ambiguous.status, Status::Ambiguous);
    assert_eq!(
        id_set(&ambiguous),
        [
            "rule.exploration-and-movement",
            "rule.items-and-crafting",
            "rule.saving-and-endings",
            "rule.setup-and-limits",
            "rule.states-and-life-force"
        ]
    );
    assert!(ambiguous.answer.is_none() && !ambiguous.uncertainties.is_empty());
    for q in ["no-such-symbol-000", "not a rule at all"] {
        let r = book.icon(q).unwrap();
        assert_eq!(r.status, Status::Unknown);
        assert!(r.answer.is_none() && r.candidates.is_empty() && !r.uncertainties.is_empty());
    }
    for q in ["", "   ", "?!"] {
        assert!(matches!(
            book.rules(q),
            Err(QueryError::InvalidInput { .. })
        ));
        assert!(matches!(book.icon(q), Err(QueryError::InvalidInput { .. })));
    }
    let t = fixture();
    mutate(t.path(), "icons.json", |v| {
        v["records"][0]["aliases"] = json!(["shared-écho"]);
        v["records"][1]["aliases"] = json!(["SHARED ÉCHO"]);
    });
    let b = RuleBook::load(t.path()).unwrap();
    let r = b.icon("shared---ÉCHO").unwrap();
    assert_eq!(r.status, Status::Ambiguous);
    assert_eq!(id_set(&r), ["icon.action-deck", "icon.adventure-deck"]);
    assert_eq!(
        id_set(&b.icon("icon.action-deck").unwrap()),
        ["icon.action-deck"]
    );
}

fn assert_brief_witness(q: &str, text: &str, j: &Value) {
    let answer = &j["answer"];
    let conditions = answer["conditions"].as_array().unwrap();
    let mut structured = answer["summary"].as_str().unwrap().to_owned();
    for c in conditions {
        structured.push(' ');
        structured.push_str(c.as_str().unwrap());
    }
    let witnesses: &[&str] = match q {
        "Curse" => &[
            "Discard an ordinary deck-origin Curse to the Action Discard Pile",
            "zero successes, cannot be kept and has no extra penalty",
            "While the Action Deck has cards, the Discard Pile is face up",
            "shuffle the discard face down",
            "deck-origin Curse stays harmless even if revealed after exhaustion",
            "Curse drawn or revealed from the discard with an empty deck ends play immediately",
            "State life-force loss occurs before acquisition or replacement",
            "Preventing acquisition also prevents that loss",
        ],
        "saving" => &[
            "all figures share terrain and no action or mandatory action is pending",
            "Preserve the saved ordering and restore the Past on resume",
            "applicable adventure-ending action consequence causes collective loss if every character in the game was involved",
            "Otherwise eliminate the involved characters",
            "Independently, a Curse drawn or revealed from the Discard Pile while the Action Deck is empty ends play collectively",
            "Joining immediately changes everyone's limits",
            "Unseen effects remain unknown",
        ],
        "movement" => &[
            "Move all involved figures",
            "cost once",
            "uninterrupted chain",
            "does not move figures",
        ],
        "craft" => &[
            "one durability",
            "Direct durability loss destroys the item at zero immediately",
            "top card",
            "Missing resources",
            "cannot combine",
        ],
        _ => panic!("unexpected witness"),
    };
    for witness in witnesses {
        assert!(text.contains(witness), "{q} text missing {witness}");
        assert!(structured.contains(witness), "{q} JSON missing {witness}");
    }
    assert!(!structured.contains("A collective ending requires"));
    let primary = match q {
        "Curse" => 17,
        "saving" => 21,
        "movement" => 19,
        _ => 11,
    };
    assert_eq!(answer["source_refs"][0]["pdf_page"], primary);
    let pages: Vec<_> = answer["source_refs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["pdf_page"].as_u64().unwrap())
        .collect();
    match q {
        "saving" => {
            assert!(pages.contains(&9) && pages.contains(&22));
        }
        "Curse" => {
            assert!(pages.contains(&18) && pages.contains(&16));
        }
        "craft" => {
            assert!(
                answer["source_refs"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|r| r["pdf_page"] == 17 && r["locator"] == "Lower item durability")
            );
        }
        _ => {}
    }
}

#[test]
fn grounded_short_answers_and_frames() {
    let b = RuleBook::load(root()).unwrap();
    for (q, phrases) in [
        (
            "movement",
            vec![
                "Move all involved figures",
                "cost once",
                "uninterrupted chain",
                "does not move figures",
            ],
        ),
        (
            "action resolution",
            vec![
                "Blue X+",
                "locked",
                "card 100",
                "without a failure panel",
                "Solo actions",
            ],
        ),
        (
            "craft",
            vec![
                "one durability",
                "top card",
                "Missing resources",
                "cannot combine",
            ],
        ),
    ] {
        let r = b.rules(q).unwrap();
        assert_eq!(r.status, Status::Answered, "{q}");
        let text = query::render_text(&r);
        for phrase in phrases {
            assert!(
                text.to_lowercase().contains(&phrase.to_lowercase()),
                "{q}: missing {phrase}: {text}"
            );
        }
        let j: Value = serde_json::from_str(&query::render_json(&r).unwrap()).unwrap();
        assert_eq!(j["schema_version"], 1);
        assert_eq!(j["command"], "rules");
        assert_eq!(j["status"], "answered");
        assert_eq!(j["answer"]["kind"], "rule");
        assert!(text.contains(j["answer"]["summary"].as_str().unwrap()));
        assert!(j["answer"]["source_refs"][0]["locator"].is_string());
    }
    for q in ["Curse", "saving", "movement", "craft"] {
        let r = b.rules(q).unwrap();
        let text = query::render_text(&r);
        let j: Value = serde_json::from_str(&query::render_json(&r).unwrap()).unwrap();
        assert_brief_witness(q, &text, &j);
    }
    for (id, phrase) in [
        ("action.fight", "white action square"),
        ("action.magnifying-glass", "brown item square"),
    ] {
        let r = b.icon(id).unwrap();
        let Some(Answer::Action(a)) = r.answer else {
            panic!("expected action")
        };
        assert!(a.conditions.iter().any(|s| s.contains(phrase)));
        assert!(!a.rule_ids.is_empty());
    }
    let Some(Answer::Icon(a)) = b.icon("mandatory").unwrap().answer else {
        panic!("expected icon")
    };
    assert!(a.details.summary.contains("immediately") && !a.confusions.is_empty());
}

#[test]
fn odds_match_every_raw_cell_and_boundaries() {
    let b = RuleBook::load(root()).unwrap();
    let raw = data("odds.json");
    let mut printed = 0;
    let mut blank = 0;
    for (row, stars) in raw["required_successes"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        for (col, cards) in raw["drawn_cards"].as_array().unwrap().iter().enumerate() {
            let r = b.odds(
                cards.as_u64().unwrap() as u32,
                stars.as_u64().unwrap() as u32,
            );
            let Some(Answer::Odds(a)) = &r.answer else {
                panic!("expected odds")
            };
            let expected = raw["percentages"][row][col].as_u64().map(|v| v as u8);
            assert_eq!(a.percentage, expected);
            assert_eq!(
                a.cell,
                if expected.is_some() {
                    printed += 1;
                    OddsCell::Printed
                } else {
                    blank += 1;
                    OddsCell::Blank
                }
            );
            assert_eq!(
                r.status,
                if expected.is_some() {
                    Status::Answered
                } else {
                    Status::Unknown
                }
            );
            let j: Value = serde_json::from_str(&query::render_json(&r).unwrap()).unwrap();
            assert!(j["answer"].as_object().unwrap().contains_key("percentage"));
            assert_eq!(j["answer"]["percentage"], json!(expected));
            assert_eq!(j["answer"]["assumptions"], raw["assumptions"]);
            assert_eq!(j["answer"]["limitations"], raw["limitations"]);
        }
    }
    assert_eq!((printed, blank), (34, 8));
    for (cards, stars) in [(0, 0), (0, 1), (1, 0), (7, 1), (1, 8), (u32::MAX, u32::MAX)] {
        let r = b.odds(cards, stars);
        let Some(Answer::Odds(a)) = r.answer else {
            panic!("expected odds")
        };
        assert_eq!(
            (a.percentage, a.cell, r.status),
            (None, OddsCell::OutOfRange, Status::Unknown)
        );
    }
    let Some(Answer::Odds(a)) = b.odds(3, 2).answer else {
        panic!("expected odds")
    };
    assert_eq!(a.percentage, Some(75));
}

#[test]
fn brief_validation_and_runtime_data() {
    for change in 0..6 {
        let t = fixture();
        mutate(t.path(), "query-answers.json", |v| match change {
            0 => v["schema_version"] = json!(99),
            1 => v["records"][1]["id"] = v["records"][0]["id"].clone(),
            2 => {
                v["records"].as_array_mut().unwrap().pop();
            }
            3 => v["records"][0]["source_refs"][0]["pdf_page"] = json!(25),
            4 => v["records"][0]["unexpected"] = json!(true),
            _ => v["records"][0]["conditions"] = json!([]),
        });
        assert!(
            matches!(RuleBook::load(t.path()), Err(QueryError::Rules { .. })),
            "{change}"
        );
    }
    let t = fixture();
    mutate(t.path(), "query-answers.json", |v| {
        v["records"][0]["summary"] = json!("Runtime brief.")
    });
    mutate(t.path(), "odds.json", |v| {
        v["percentages"][1][2] = json!(74)
    });
    let b = RuleBook::load(t.path()).unwrap();
    assert!(query::render_text(&b.rules("setup").unwrap()).contains("Runtime brief."));
    let Some(Answer::Odds(a)) = b.odds(3, 2).answer else {
        panic!("expected odds")
    };
    assert_eq!(a.percentage, Some(74));
    assert!(matches!(
        RuleBook::load(&t.path().join("absent")),
        Err(QueryError::Io { .. })
    ));
}

#[test]
fn private_files_are_optional_and_never_validated() {
    let t = fixture();
    let root = t.path();
    let b = RuleBook::load(root).unwrap();
    let Some(Answer::Icon(a)) = b.icon("mandatory").unwrap().answer else {
        panic!()
    };
    assert!(a.details.visual_routes.is_empty());
    fs::create_dir_all(root.join(".local/rulebook/crops")).unwrap();
    fs::create_dir_all(root.join(".local/rulebook/pages")).unwrap();
    fs::create_dir_all(root.join("expedition")).unwrap();
    {
        let visual_fixture = fixture();
        let root = visual_fixture.path();
        fs::create_dir_all(root.join(".local/rulebook/pages")).unwrap();
        let b = RuleBook::load(root).unwrap();
        for page in [9, 11, 17, 19, 21, 22] {
            fs::write(
                root.join(format!(".local/rulebook/pages/page-{page:02}.png")),
                b"synthetic",
            )
            .unwrap();
        }
        for (q, page) in [("Curse", 17), ("saving", 21), ("movement", 19)] {
            let r = b.rules(q).unwrap();
            let Some(Answer::Rule(a)) = r.answer else {
                panic!("expected rule")
            };
            assert_eq!(
                a.details.visual_routes.first(),
                Some(&format!(".local/rulebook/pages/page-{page:02}.png"))
            );
        }
    }
    fs::write(root.join(".local/rulebook/manifest.json"), b"invalid").unwrap();
    fs::write(root.join("expedition/history.json"), b"invalid").unwrap();
    fs::write(
        root.join(".local/rulebook/crops/icon.mandatory.png"),
        b"not an image",
    )
    .unwrap();
    fs::write(
        root.join(".local/rulebook/pages/page-10.png"),
        b"not an image",
    )
    .unwrap();
    fs::write(
        root.join(".local/rulebook/crops/example.printed-odds.png"),
        b"not an image",
    )
    .unwrap();
    let b = RuleBook::load(root).unwrap();
    let Some(Answer::Odds(odds)) = b.odds(3, 2).answer else {
        panic!()
    };
    assert_eq!(
        odds.details.visual_routes.first().map(String::as_str),
        Some(".local/rulebook/crops/example.printed-odds.png")
    );
    let Some(Answer::Icon(a)) = b.icon("mandatory").unwrap().answer else {
        panic!()
    };
    assert_eq!(
        a.details.visual_routes,
        [
            ".local/rulebook/crops/icon.mandatory.png",
            ".local/rulebook/pages/page-10.png"
        ]
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        fs::remove_file(root.join(".local/rulebook/crops/icon.mandatory.png")).unwrap();
        symlink(
            root.join("rules/index.md"),
            root.join(".local/rulebook/crops/icon.mandatory.png"),
        )
        .unwrap();
        fs::rename(
            root.join(".local/rulebook/pages"),
            root.join(".local/rulebook/real-pages"),
        )
        .unwrap();
        symlink(
            root.join(".local/rulebook/real-pages"),
            root.join(".local/rulebook/pages"),
        )
        .unwrap();
        let Some(Answer::Icon(a)) = b.icon("mandatory").unwrap().answer else {
            panic!()
        };
        assert!(a.details.visual_routes.is_empty());
        fs::rename(root.join(".local"), root.join("real-local")).unwrap();
        symlink(root.join("real-local"), root.join(".local")).unwrap();
        let Some(Answer::Icon(a)) = b.icon("mandatory").unwrap().answer else {
            panic!()
        };
        assert!(a.details.visual_routes.is_empty());
    }
}

#[test]
fn binary_contract_and_exit_codes() {
    let t = tempfile::tempdir().unwrap();
    let path = root().to_str().unwrap();
    for args in [
        vec!["--root", path, "--json", "rules", "movement"],
        vec!["rules", "movement", "--root", path, "--json"],
        vec!["--root", path, "icon", "mandatory", "--json"],
        vec![
            "odds", "--cards", "3", "--stars", "2", "--json", "--root", path,
        ],
    ] {
        let j = output_json(&run(&args, t.path()));
        assert_eq!(j.as_object().unwrap().len(), 6);
        assert_eq!(j["status"], "answered");
        assert!(j["candidates"].as_array().unwrap().is_empty());
        let a = j["answer"].as_object().unwrap();
        for k in [
            "kind",
            "id",
            "label",
            "summary",
            "source_refs",
            "reference_path",
            "visual_routes",
        ] {
            assert!(a.contains_key(k), "{k}");
        }
        for r in a["source_refs"].as_array().unwrap() {
            for k in ["source_id", "pdf_page", "printed_page", "locator"] {
                assert!(r.as_object().unwrap().contains_key(k));
            }
        }
    }
    let o = run(&["--root", path, "rules", "movement"], t.path());
    success(&o);
    assert!(
        String::from_utf8(o.stdout)
            .unwrap()
            .contains("Move all involved figures")
    );
    for q in ["Curse", "saving", "movement", "craft"] {
        let plain = run(&["--root", path, "rules", q], t.path());
        success(&plain);
        let text = String::from_utf8(plain.stdout).unwrap();
        let j = output_json(&run(&["--root", path, "--json", "rules", q], t.path()));
        assert_brief_witness(q, &text, &j);
    }
    for args in [
        &["--help"][..],
        &["--version"],
        &["rules", "--help"],
        &["icon", "--help"],
        &["odds", "--help"],
    ] {
        let o = run(args, t.path());
        success(&o);
        assert!(!o.stdout.is_empty());
    }
    for args in [
        &["rules"][..],
        &["icon", "?!"],
        &["rules", " "],
        &["odds", "--cards", "-1", "--stars", "2"],
        &["odds", "--cards", "no", "--stars", "2"],
        &["odds", "--cards", "4294967296", "--stars", "2"],
        &["odds", "--cards", "3"],
    ] {
        let mut full = vec!["--root", path];
        full.extend(args);
        let o = run(&full, t.path());
        assert_eq!(o.status.code(), Some(2), "{args:?}");
        assert!(o.stdout.is_empty() && !o.stderr.is_empty());
    }
    let unknown = output_json(&run(
        &["--root", path, "--json", "icon", "zzzzzz"],
        t.path(),
    ));
    assert_eq!(unknown["status"], "unknown");
    assert!(unknown["answer"].is_null());
    let ambiguous = output_json(&run(&["--root", path, "--json", "rules", "and"], t.path()));
    assert_eq!(ambiguous["status"], "ambiguous");
    let blank = output_json(&run(
        &[
            "--root", path, "--json", "odds", "--cards", "1", "--stars", "7",
        ],
        t.path(),
    ));
    assert_eq!(blank["answer"]["cell"], "blank");
    assert!(blank["answer"]["percentage"].is_null());
    let missing = run(
        &[
            "--root",
            t.path().to_str().unwrap(),
            "--json",
            "rules",
            "movement",
        ],
        t.path(),
    );
    assert_eq!(missing.status.code(), Some(1));
    assert!(missing.stdout.is_empty() && !missing.stderr.is_empty());
}

#[cfg(unix)]
#[test]
fn binary_closed_stdout_succeeds() {
    use std::{os::unix::net::UnixStream, process::Stdio};
    let (reader, writer) = UnixStream::pair().unwrap();
    drop(reader);
    let status = Command::new(env!("CARGO_BIN_EXE_seventh"))
        .current_dir(root())
        .args(["rules", "movement"])
        .stdout(Stdio::from(std::os::fd::OwnedFd::from(writer)))
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    assert!(status.status.success(), "{status:?}");
    assert!(status.stderr.is_empty());
}

#[test]
fn debug_does_not_disclose_root() {
    let b = RuleBook::load(root()).unwrap();
    let d = format!("{b:?}");
    assert!(d.contains("topics") && !d.contains(root().to_str().unwrap()));
}

#[test]
fn setup_leads_with_the_cited_standard_recipe() {
    let b = RuleBook::load(root()).unwrap();
    let r = b.rules("setup").unwrap();
    let Some(Answer::Rule(a)) = &r.answer else {
        panic!("setup rule")
    };
    assert_eq!(a.details.source_refs[0].printed_page, Some(9));
    let text = query::render_text(&r);
    for phrase in [
        "35 common Skills",
        "five Skills per participating character",
        "four general death Curses",
        "one matching Curse per selected Clue",
        "shared journal",
        "hand limits",
        "prerequisites",
    ] {
        assert!(text.contains(phrase), "missing {phrase}");
    }
}
