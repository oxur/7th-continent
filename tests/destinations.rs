//! Compare destination lists with individual checks on fictional boards.
use serde_json::{Value, json};
use seventh_rules::{
    expedition::parse_snapshot,
    history,
    query::{self, ExpeditionContext, ExpeditionInput},
};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}
fn graph() -> Value {
    serde_json::from_slice(&fs::read(root().join("examples/expedition/destinations.json")).unwrap())
        .unwrap()
}
fn known(v: Value) -> Value {
    json!({"status":"known","value":v})
}
fn unknown() -> Value {
    json!({"status":"unknown","reason":"Outside the sketch"})
}
fn conflict(a: Value, b: Value, e: &Value) -> Value {
    json!({"status":"conflicted","reason":"Two sketches","alternatives":[{"value":a,"evidence":e},{"value":b,"evidence":e}]})
}
fn write(path: &Path, v: &Value) {
    fs::write(path, serde_json::to_vec_pretty(v).unwrap()).unwrap();
}
fn case(v: &Value) -> (tempfile::TempDir, PathBuf, ExpeditionContext) {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("snapshot.json");
    write(&p, v);
    let c = ExpeditionContext::load(root(), ExpeditionInput::Snapshot { path: &p }).unwrap();
    (dir, p, c)
}
fn value(r: &query::Reply) -> Value {
    serde_json::to_value(r).unwrap()
}
fn text(r: &query::Reply) -> String {
    query::render_text(r)
}
fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_seventh"))
        .current_dir(root())
        .args(args)
        .output()
        .unwrap()
}
fn ok(o: &Output) {
    assert!(
        o.status.success(),
        "{}: {}",
        o.status,
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(o.stderr.is_empty());
}
fn cli_json(args: &[&str]) -> Value {
    let o = cli(args);
    ok(&o);
    serde_json::from_slice(&o.stdout).unwrap()
}
fn cli_text(args: &[&str]) -> String {
    let o = cli(args);
    ok(&o);
    String::from_utf8(o.stdout).unwrap().trim_end().to_owned()
}

fn compare_list(
    c: &ExpeditionContext,
    path: &Path,
    from: Option<&str>,
    expected: &[&str],
) -> Value {
    let r = c.reachable_all(from).unwrap();
    let j = value(&r);
    assert_eq!(j["command"], "reachable");
    assert_eq!(j["answer"]["kind"], "destinations");
    assert_eq!(j["answer"]["requested_from"], json!(from));
    let mut args = vec!["--snapshot", path.to_str().unwrap(), "reachable"];
    if let Some(f) = from {
        args.extend(["--from", f]);
    }
    let mut json_args = args.clone();
    json_args.insert(0, "--json");
    assert_eq!(cli_json(&json_args), j);
    assert_eq!(cli_text(&args), text(&r));
    let entries = j["answer"]["destinations"].as_array().unwrap();
    assert_eq!(entries.len(), expected.len());
    for (entry, expected) in entries.iter().zip(expected) {
        let id = entry["destination"]["placement"]["id"].as_str().unwrap();
        let individual = c.reachable(id, from).unwrap();
        assert_eq!(entry["check"], value(&individual), "{id} from {from:?}");
        assert_eq!(
            entry["check"]["answer"]["result"], *expected,
            "{id} from {from:?}"
        );
        let mut args = vec![
            "--snapshot",
            path.to_str().unwrap(),
            "--json",
            "reachable",
            id,
        ];
        if let Some(f) = from {
            args.extend(["--from", f]);
        }
        assert_eq!(cli_json(&args), entry["check"]);
        assert!(!text(&individual).is_empty());
    }
    j
}

#[test]
fn ordered_destinations_use_the_existing_route_witness() {
    let (_dir, p, c) = case(&graph());
    let before = fs::read(&p).unwrap();
    let j = compare_list(&c, &p, None, &["already_here", "reachable", "reachable"]);
    let ds = j["answer"]["destinations"].as_array().unwrap();
    assert_eq!(
        ds.iter()
            .map(|d| d["destination"]["placement"]["id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["place.a", "place.b", "place.c"]
    );
    assert_eq!(
        ds[1]["check"]["answer"]["path"],
        json!(["place.a", "place.c", "place.b"])
    );
    assert_eq!(
        ds[1]["check"]["answer"]["connections"][0]["evidence"]["basis"],
        "inferred"
    );
    assert_eq!(j["answer"]["non_terrain"].as_array().unwrap().len(), 3);
    assert_eq!(j["status"], "answered");
    let s = text(&c.reachable_all(None).unwrap());
    for expected in [
        "Shared origin",
        "Amber shore (041)",
        "Cobalt ridge (042)",
        "Marsh crossing (046)",
        "open route",
        "inferred connection",
        "Events and fog",
        "not walking destinations",
        "printed movement action on the departure terrain",
        "mandatory arrival",
    ] {
        assert!(s.contains(expected), "{expected}: {s}");
    }
    assert!(
        !s.lines()
            .any(|l| l.starts_with("- place.e") && l.contains("open route"))
    );
    assert_eq!(fs::read(&p).unwrap(), before);
}

#[test]
fn negative_and_incomplete_graphs_are_distinct() {
    let mut blocked = graph();
    blocked["board"]["connections"]["items"][1]["kind"] = json!("blocked");
    let (_dir, p, c) = case(&blocked);
    let j = compare_list(&c, &p, None, &["already_here", "blocked", "blocked"]);
    assert!(
        !j["answer"]["destinations"][1]["check"]["answer"]["blocking_connections"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(text(&c.reachable_all(None).unwrap()).contains("blocked"));
    let mut disconnected = graph();
    disconnected["board"]["connections"]["items"] = json!([]);
    let (_dir, p, c) = case(&disconnected);
    compare_list(
        &c,
        &p,
        None,
        &["already_here", "unreachable", "unreachable"],
    );
    disconnected["board"]["connections"]["completeness"] = json!("partial");
    let (_dir, p, c) = case(&disconnected);
    let j = compare_list(
        &c,
        &p,
        None,
        &[
            "already_here",
            "insufficient_information",
            "insufficient_information",
        ],
    );
    assert_eq!(j["answer"]["coverage"]["connections"], "partial");
    assert!(text(&c.reachable_all(None).unwrap()).contains("incomplete coverage"));
}

#[test]
fn split_unknown_conflicted_and_partial_figures_require_an_origin() {
    let e = graph()["board"]["evidence"].clone();
    for (location, partial) in [
        (known(json!("place.b")), false),
        (unknown(), false),
        (conflict(json!("place.a"), json!("place.b"), &e), false),
        (known(json!("place.a")), true),
    ] {
        let mut v = graph();
        v["board"]["figures"]["items"][1]["terrain_id"] = location;
        if partial {
            v["board"]["figures"]["completeness"] = json!("partial");
        }
        let (_dir, p, c) = case(&v);
        let j = compare_list(
            &c,
            &p,
            None,
            &["origin_required", "origin_required", "origin_required"],
        );
        assert_eq!(j["status"], "unknown");
        let s = text(&c.reachable_all(None).unwrap());
        assert!(s.contains("targets not checked") && s.contains("--from"));
        let explicit = compare_list(
            &c,
            &p,
            Some("place.b"),
            &["reachable", "already_here", "reachable"],
        );
        assert_eq!(explicit["answer"]["origin_mode"], "explicit");
        let s = text(&c.reachable_all(Some("place.b")).unwrap());
        assert!(s.contains("Hypothetical origin") && s.contains("same hypothetical origin"));
        assert!(!s.contains("already here"));
    }
}

#[test]
fn origins_resolve_before_targets_and_numbers_never_merge_terrain() {
    let mut v = graph();
    v["cards"][1]["printed_number"] = known(json!("041"));
    let e = v["board"]["evidence"].clone();
    let last = v["cards"].as_array().unwrap().len() - 1;
    v["cards"][last]["printed_number"] = conflict(json!("046"), json!("047"), &e);
    let (_dir, p, c) = case(&v);
    compare_list(&c, &p, None, &["already_here", "reachable", "reachable"]);
    for from in ["missing", "place.f"] {
        let expected = if from == "missing" {
            "unobserved"
        } else {
            "non_terrain"
        };
        let j = compare_list(&c, &p, Some(from), &[expected, expected, expected]);
        assert_eq!(
            j["status"],
            if from == "missing" {
                "unknown"
            } else {
                "answered"
            }
        );
        assert!(j["answer"]["destinations"][0]["check"]["answer"]["target"].is_null());
        assert!(text(&c.reachable_all(Some(from)).unwrap()).contains("not checked"));
    }
    let ambiguous = value(&c.reachable_all(Some("041")).unwrap());
    assert_eq!(
        ambiguous,
        value(&c.reachable("place.a", Some("041")).unwrap())
    );
    assert_eq!(ambiguous["status"], "ambiguous");
    assert_eq!(
        value(&c.reachable_all(Some("047")).unwrap())["status"],
        "ambiguous"
    );
    assert_eq!(
        cli_json(&[
            "--snapshot",
            p.to_str().unwrap(),
            "--json",
            "reachable",
            "--from",
            "041"
        ]),
        ambiguous
    );
    let s = text(&c.map());
    assert!(s.contains("conflicted") && s.contains("Marsh crossing"));
}

#[test]
fn figures_retain_actual_locations_alternatives_coverage_and_sources() {
    let mut v = graph();
    let mut alternative = v["board"]["evidence"].clone();
    v["sources"].as_array_mut().unwrap().push(json!({"id":"source.alternative","kind":"synthetic","label":"Alternative sketch","sha256":null}));
    alternative["source_refs"][0]["source_id"] = json!("source.alternative");
    let base = v["board"]["evidence"].clone();
    v["board"]["figures"]["items"][1]["terrain_id"] = json!({"status":"conflicted","reason":"Two sketches","alternatives":[
        {"value":"place.a","evidence":base},{"value":"place.b","evidence":alternative}
    ]});
    v["board"]["figures"]["completeness"] = json!("partial");
    let (_dir, _path, c) = case(&v);
    let card = c.card("card.b").unwrap();
    let cj = value(&card);
    let fc = &cj["answer"]["observation"]["figure_context"];
    assert_eq!(fc["figures"], v["board"]["figures"]);
    assert_eq!(fc["players"].as_array().unwrap().len(), 2);
    assert!(text(&card).contains("possible target") && text(&card).contains("elsewhere"));
    assert!(
        cj["answer"]["sources"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["id"] == "source.alternative")
    );
    let r = c.reachable("place.b", Some("place.b")).unwrap();
    let rj = value(&r);
    assert_eq!(
        rj["answer"]["figure_context"]["figures"],
        v["board"]["figures"]
    );
    assert!(
        rj["answer"]["sources"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["id"] == "source.alternative")
    );
    let s = text(&r);
    assert!(s.contains("hypothetical") && s.contains("possible target") && s.contains("elsewhere"));
    assert!(!s.contains("recorded figures are already"));
    assert!(text(&c.map()).contains("Marsh crossing (046)"));
    assert!(
        value(&c.card("card.e").unwrap())["answer"]["observation"]
            .get("figure_context")
            .is_none()
    );
    v["board"]["figures"]["items"][1]["terrain_id"] = unknown();
    let (_dir, _path, c) = case(&v);
    assert!(text(&c.card("card.b").unwrap()).contains("unlocated"));
    assert!(text(&c.reachable("place.b", Some("place.a")).unwrap()).contains("unlocated"));
    assert!(format!("{:?}", c.reachable_all(None).unwrap()).contains("Reply"));
}

#[test]
fn selected_history_never_reads_future_graph_or_sources() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("history.json");
    let a = graph();
    let mut b = a.clone();
    b["snapshot_id"] = json!("snapshot.later");
    b["session_date"] = json!("2040-03-01");
    b["board"]["connections"]["items"] = json!([]);
    b["sources"][0]["label"] = json!("Later sketch");
    for (i, v) in [&a, &b].iter().enumerate() {
        let snap = parse_snapshot(&serde_json::to_vec(v).unwrap(), root()).unwrap();
        if i == 0 {
            history::create_history(&path, &snap, root()).unwrap();
        } else {
            history::append_snapshot(&path, &snap, root()).unwrap();
        }
    }
    let before = fs::read(&path).unwrap();
    let old = ExpeditionContext::load(
        root(),
        ExpeditionInput::History {
            path: &path,
            checkpoint: Some("snapshot.destinations"),
        },
    )
    .unwrap();
    let new = ExpeditionContext::load(
        root(),
        ExpeditionInput::History {
            path: &path,
            checkpoint: None,
        },
    )
    .unwrap();
    let oldj = value(&old.reachable_all(None).unwrap());
    let newj = value(&new.reachable_all(None).unwrap());
    assert_eq!(
        oldj["answer"]["destinations"][1]["check"]["answer"]["result"],
        "reachable"
    );
    assert_eq!(
        newj["answer"]["destinations"][1]["check"]["answer"]["result"],
        "unreachable"
    );
    assert_eq!(
        oldj["answer"]["sources"][0]["label"],
        "Fictional table sketch"
    );
    assert!(!text(&old.reachable_all(None).unwrap()).contains("Later sketch"));
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn hostile_selectors_and_record_text_are_safe_without_changing_json() {
    let payload = "Captain's north-east path! \u{1b}[2J\u{009b}31m\u{202e}abc\u{2066} <img> [click](https://example.invalid)\n# Heading";
    let mut v = graph();
    let idx = v["cards"].as_array().unwrap().len() - 1;
    v["cards"][idx]["title"] = known(json!(payload));
    v["players"][0]["label"] = json!(payload);
    let (_dir, p, c) = case(&v);
    let before = fs::read(&p).unwrap();
    let selector = "\u{1b}[2J\u{202e}unknown\u{2066}<img>";
    let r = c.reachable_all(Some(selector)).unwrap();
    assert_eq!(value(&r)["answer"]["requested_from"], selector);
    for s in [
        text(&r),
        text(&c.map()),
        text(&c.card("card.c").unwrap()),
        text(&c.reachable("place.c", Some("place.a")).unwrap()),
    ] {
        assert!(s.contains("Captain's north-east path!"));
        for ch in ['\u{1b}', '\u{009b}', '\u{202e}', '\u{2066}', '<'] {
            assert!(!s.contains(ch), "{ch:?}: {s}");
        }
        assert!(!s.contains("https://example.invalid"));
    }
    assert_eq!(
        value(&c.card("card.c").unwrap())["answer"]["observation"]["card"]["title"]["value"],
        payload
    );
    assert_eq!(fs::read(&p).unwrap(), before);
}

#[test]
fn absent_empty_invalid_and_refused_outputs_are_explicit() {
    let dir = tempfile::tempdir().unwrap();
    let mut v = graph();
    v["board"]["placements"] = json!({"completeness":"partial","items":[]});
    v["board"]["connections"] = json!({"completeness":"partial","items":[]});
    v["board"]["figures"] = json!({"completeness":"partial","items":[]});
    let (_dir, _path, c) = case(&v);
    let empty = value(&c.reachable_all(Some("missing")).unwrap());
    assert_eq!(empty["status"], "answered");
    assert_eq!(empty["answer"]["destinations"], json!([]));
    assert!(text(&c.reachable_all(None).unwrap()).contains("No origin or target was checked"));
    for bad in ["", " ", "7", "0000", "１２３"] {
        assert!(c.reachable_all(Some(bad)).is_err());
        let o = cli(&["--root", "/no/such/root", "reachable", "--from", bad]);
        assert_eq!(o.status.code(), Some(2));
    }
    let path = dir.path().join("history.json");
    let snap = parse_snapshot(&serde_json::to_vec(&graph()).unwrap(), root()).unwrap();
    let h = history::create_history(&path, &snap, root()).unwrap();
    let before = fs::read(&path).unwrap();
    let report = dir.path().join("existing.md");
    fs::write(&report, b"sentinel").unwrap();
    assert!(history::export_report(&h, None, &report).is_err());
    assert_eq!(fs::read(&report).unwrap(), b"sentinel");
    assert_eq!(fs::read(&path).unwrap(), before);
}

fn copy_rules(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_rules(&e.path(), &dest);
        } else {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}

#[test]
fn fresh_root_public_queries_ignore_broken_private_history() {
    let dir = tempfile::tempdir().unwrap();
    let root_s = dir.path().to_str().unwrap();
    copy_rules(&root().join("rules"), &dir.path().join("rules"));
    let c =
        ExpeditionContext::load(dir.path(), ExpeditionInput::Default { checkpoint: None }).unwrap();
    let absent = value(&c.reachable_all(None).unwrap());
    assert_eq!(absent["status"], "unknown");
    assert!(absent["answer"]["selection"].is_null());
    assert!(
        absent["answer"]["destinations"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let profile = root().join("examples/draws/half-stars.json");
    let requests = [
        vec!["rules", "draw"],
        vec!["icon", "cuneiform"],
        vec!["odds", "--cards", "5", "--stars", "3"],
        vec![
            "odds",
            "--cards",
            "4",
            "--stars",
            "2",
            "--profile",
            profile.to_str().unwrap(),
        ],
        vec!["tally", "--whole", "2"],
        vec!["deck", "--players", "2", "--curses", "1"],
    ];
    let mut baseline = Vec::new();
    for args in &requests {
        for json in [false, true] {
            let mut a = vec!["--root", root_s];
            if json {
                a.push("--json");
            }
            a.extend(args);
            let out = cli(&a);
            ok(&out);
            baseline.push(out.stdout);
        }
    }
    fs::create_dir(dir.path().join("expedition")).unwrap();
    let history_path = dir.path().join("expedition/history.json");
    fs::write(&history_path, b"{broken").unwrap();
    for (i, args) in requests.iter().enumerate() {
        for (j, json) in [false, true].into_iter().enumerate() {
            let mut a = vec!["--root", root_s];
            if json {
                a.push("--json");
            }
            a.extend(args);
            let out = cli(&a);
            ok(&out);
            assert_eq!(out.stdout, baseline[2 * i + j]);
        }
    }
    assert_eq!(cli(&["--root", root_s, "reachable"]).status.code(), Some(1));
    let explicit = cli(&[
        "--root",
        root_s,
        "--snapshot",
        root()
            .join("examples/expedition/destinations.json")
            .to_str()
            .unwrap(),
        "reachable",
    ]);
    ok(&explicit);
    assert_eq!(fs::read(history_path).unwrap(), b"{broken");
}
