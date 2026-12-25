//! Exercise the public history API and maintenance binary with fictional records.
use serde_json::{Value, json};
use seventh_rules::{
    expedition::{Snapshot, load_snapshot, parse_snapshot},
    history::{self, HistoryError},
};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}
fn fixture(name: &str) -> PathBuf {
    root().join(format!("examples/expedition/{name}.json"))
}
fn snapshot(name: &str) -> Snapshot {
    load_snapshot(&fixture(name), root()).unwrap()
}
fn value(name: &str) -> Value {
    serde_json::from_slice(&fs::read(fixture(name)).unwrap()).unwrap()
}
fn parse(v: &Value) -> Snapshot {
    parse_snapshot(&serde_json::to_vec(v).unwrap(), root()).unwrap()
}
fn files(dir: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn roundtrip_select_append_preserves_prior_records() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("history.json");
    let a = snapshot("complete");
    let b = snapshot("partial");
    let first = history::create_history(&path, &a, root()).unwrap();
    assert_eq!(first.snapshots(), &[a.data().clone()]);
    let second = history::append_snapshot(&path, &b, root()).unwrap();
    let wire = serde_json::to_vec(&second).unwrap();
    let decoded = history::parse_history(&wire, root()).unwrap();
    assert_eq!(decoded.snapshots(), &[a.data().clone(), b.data().clone()]);
    assert_eq!(
        decoded.select(Some(&a.data().snapshot_id.0)).unwrap(),
        a.data()
    );
    assert_eq!(decoded.select(None).unwrap(), b.data());
    assert!(matches!(
        decoded.select(Some("missing")),
        Err(HistoryError::NotFound)
    ));
    assert_eq!(
        history::load_history(&path, root()).unwrap().snapshots(),
        decoded.snapshots()
    );
    let mut c = value("partial");
    c["snapshot_id"] = json!("snapshot.third");
    c["session_date"] = json!("2040-03-01");
    let third = history::append_snapshot(&path, &parse(&c), root()).unwrap();
    assert_eq!(&third.snapshots()[..2], decoded.snapshots());
    assert_eq!(third.select(None).unwrap().snapshot_id.0, "snapshot.third");
    let wire: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    assert_eq!(wire.as_object().unwrap().len(), 2);
    assert_eq!(wire["schema_version"], 1);
    assert_eq!(wire["snapshots"][0], value("complete"));
    assert_eq!(wire["snapshots"][1], value("partial"));
    assert!(!format!("{third:?}").contains("snapshot.third"));
}

#[test]
fn invalid_wire_and_append_leave_prior_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("history.json");
    let a = snapshot("complete");
    history::create_history(&path, &a, root()).unwrap();
    let old = fs::read(&path).unwrap();
    let mut back = value("partial");
    back["session_date"] = json!("2040-02-28");
    for bad in [a, parse(&back)] {
        assert!(history::append_snapshot(&path, &bad, root()).is_err());
        assert_eq!(fs::read(&path).unwrap(), old);
        assert_eq!(files(dir.path()), ["history.json"]);
    }
    let good: Value = serde_json::from_slice(&old).unwrap();
    let mut bad_version = good.clone();
    bad_version["schema_version"] = json!(2);
    let mut extra = good.clone();
    extra["extra"] = json!(true);
    let mut empty = good.clone();
    empty["snapshots"] = json!([]);
    let mut nested = good.clone();
    nested["snapshots"][0]["session_date"] = json!("secret-value");
    let mut missing = good.clone();
    missing.as_object_mut().unwrap().remove("snapshots");
    let mut duplicate = good.clone();
    duplicate["snapshots"] = json!([value("complete"), value("complete")]);
    for wire in [bad_version, extra, empty, nested, missing, duplicate] {
        assert!(history::parse_history(&serde_json::to_vec(&wire).unwrap(), root()).is_err());
    }
    for bytes in [
        b"{".as_slice(),
        b"{\"schema_version\":1,\"schema_version\":1,\"snapshots\":[]}",
        b"{\"schema_version\":1,\"snapshots\":[],\"snapshots\":[]}",
    ] {
        let err = history::parse_history(bytes, root()).unwrap_err();
        assert!(!format!("{err} {err:?}").contains("secret-value"));
    }
    let err = history::parse_history(
        &serde_json::to_vec(&json!({"schema_version":1,"snapshots":[{"secret-value":1}]})).unwrap(),
        root(),
    )
    .unwrap_err();
    assert!(!format!("{err} {err:?}").contains("secret-value"));
    assert!(std::error::Error::source(&err).is_some());
    assert!(
        history::append_snapshot(&path, &snapshot("partial"), &dir.path().join("missing")).is_err()
    );
    assert_eq!(fs::read(path).unwrap(), old);
}

#[test]
fn no_clobber_lock_and_path_refusals_preserve_files() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("history.json");
    let lock = dir.path().join("history.json.lock");
    let a = snapshot("complete");
    assert!(history::append_snapshot(&p, &a, root()).is_err());
    assert_eq!(files(dir.path()), Vec::<String>::new());
    fs::write(&p, b"sentinel").unwrap();
    assert!(matches!(
        history::create_history(&p, &a, root()),
        Err(HistoryError::Exists { .. })
    ));
    assert!(history::append_snapshot(&p, &a, root()).is_err());
    let h = history::parse_history(
        &serde_json::to_vec(&json!({"schema_version":1,"snapshots":[value("complete")]})).unwrap(),
        root(),
    )
    .unwrap();
    assert!(matches!(
        history::export_report(&h, None, &p),
        Err(HistoryError::Exists { .. })
    ));
    fs::write(&lock, b"someone else's lock").unwrap();
    assert!(matches!(
        history::create_history(&p, &a, root()),
        Err(HistoryError::Busy { .. })
    ));
    assert!(matches!(
        history::append_snapshot(&p, &a, root()),
        Err(HistoryError::Busy { .. })
    ));
    assert_eq!(fs::read(&p).unwrap(), b"sentinel");
    assert_eq!(fs::read(&lock).unwrap(), b"someone else's lock");
    assert!(history::create_history(dir.path(), &a, root()).is_err());
    assert!(history::export_report(&h, None, dir.path()).is_err());
    assert!(history::create_history(&dir.path().join("missing/file"), &a, root()).is_err());
    assert!(history::create_history(&dir.path().join("name/."), &a, root()).is_err());
    assert!(history::create_history(&dir.path().join("name/.."), &a, root()).is_err());
    assert!(history::export_report(&h, Some("missing"), &dir.path().join("new")).is_err());
    assert_eq!(files(dir.path()), ["history.json", "history.json.lock"]);
}

#[cfg(unix)]
#[test]
fn symbolic_links_are_never_followed_for_storage() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("target");
    let link = dir.path().join("link");
    fs::write(&target, b"untouched").unwrap();
    symlink(&target, &link).unwrap();
    let a = snapshot("complete");
    let h = history::parse_history(
        &serde_json::to_vec(&json!({"schema_version":1,"snapshots":[value("complete")]})).unwrap(),
        root(),
    )
    .unwrap();
    assert!(history::load_history(&link, root()).is_err());
    assert!(history::create_history(&link, &a, root()).is_err());
    assert!(history::append_snapshot(&link, &a, root()).is_err());
    assert!(history::export_report(&h, None, &link).is_err());
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read(target).unwrap(), b"untouched");
    assert_eq!(files(dir.path()), ["link", "target"]);
}

#[test]
fn report_distinguishes_current_history_coverage_and_literal_text() {
    let mut later = value("partial");
    later["decisions"]
        .as_array_mut()
        .unwrap()
        .retain(|d| d["kind"] == "option");
    later["decisions"][0]["text"] = json!(
        "Next [click](https://example.invalid) <img src=x> ![x](y) www.example.invalid user@example.invalid\n# Heading"
    );
    let mut convention = later["decisions"][0].clone();
    convention["id"] = json!("decision.house");
    convention["kind"] = json!("observation");
    convention["text"] = json!("If alternating, the next actor is the reader");
    convention["evidence"]["basis"] = json!("house_convention");
    later["decisions"].as_array_mut().unwrap().push(convention);
    let b = parse(&later);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("h");
    history::create_history(&path, &snapshot("complete"), root()).unwrap();
    let h = history::append_snapshot(&path, &b, root()).unwrap();
    let r = history::render_report(&h, None).unwrap();
    assert_eq!(r, history::render_report(&h, None).unwrap());
    assert!(r.contains("conflicted") && r.contains("unknown") && r.contains("Partial"));
    assert!(r.contains("007 (Hidden)") && r.contains("HouseConvention"));
    assert!(r.contains("If alternating") && r.contains("Earlier unresolved observations"));
    assert!(r.contains("future reference remains hidden") && r.contains("not recorded here"));
    assert!(
        !r.contains("https://example.invalid") && !r.contains("<img") && !r.contains("\n# Heading")
    );
    for event in pulldown_cmark::Parser::new(&r) {
        assert!(!matches!(
            event,
            pulldown_cmark::Event::Start(
                pulldown_cmark::Tag::Link { .. } | pulldown_cmark::Tag::Image { .. }
            ) | pulldown_cmark::Event::Html(_)
                | pulldown_cmark::Event::InlineHtml(_)
        ));
    }
    assert!(!r.contains("acquired") && !r.contains("lost") && !r.contains("moved"));
    let first = history::render_report(&h, Some("snapshot.demo")).unwrap();
    assert!(first.contains("No earlier checkpoint"));
    assert!(!first.contains("If alternating"));
    let report = dir.path().join("resume.md");
    history::export_report(&h, None, &report).unwrap();
    assert_eq!(fs::read_to_string(report).unwrap(), r);
}

fn cli(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_rules-tool"))
        .arg("--root")
        .arg(root())
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn real_cli_status_help_and_private_output() {
    let dir = tempfile::tempdir().unwrap();
    let h = dir.path().join("h.json");
    let r = dir.path().join("resume.md");
    let a = fixture("complete");
    let b = fixture("partial");
    let p = |v: &Path| v.to_str().unwrap().to_owned();
    let (hs, rs, aa, bb) = (p(&h), p(&r), p(&a), p(&b));
    assert!(cli(&["history-create", "--help"]).status.success());
    assert_eq!(cli(&["history-create"]).status.code(), Some(2));
    for (args, expected) in [
        (
            vec!["history-create", "--history", &hs, "--snapshot", &aa],
            "1 snapshots",
        ),
        (
            vec!["history-append", "--history", &hs, "--snapshot", &bb],
            "2 snapshots",
        ),
        (
            vec!["history-report", "--history", &hs, "--output", &rs],
            "Report written:",
        ),
    ] {
        let out = cli(&args);
        assert!(out.status.success(), "{:?}", out.stderr);
        let stdout = String::from_utf8(out.stdout).unwrap();
        assert!(stdout.contains(expected));
        assert!(!stdout.contains("Consider the recorded route"));
    }
    let before = fs::read(&h).unwrap();
    let report = fs::read(&r).unwrap();
    assert!(
        !cli(&["history-append", "--history", &hs, "--snapshot", &bb])
            .status
            .success()
    );
    assert!(
        !cli(&["history-report", "--history", &hs, "--output", &rs])
            .status
            .success()
    );
    assert!(
        !cli(&[
            "history-report",
            "--history",
            &hs,
            "--output",
            &p(&dir.path().join("new")),
            "--snapshot",
            "missing"
        ])
        .status
        .success()
    );
    assert_eq!(fs::read(&h).unwrap(), before);
    assert_eq!(fs::read(&r).unwrap(), report);
    assert_eq!(files(dir.path()), ["h.json", "resume.md"]);
}

fn report_pair(a: Value, mut b: Value) -> String {
    b["snapshot_id"] = json!("snapshot.followup");
    b["session_date"] = json!("2040-03-02");
    let first = parse(&a);
    let second = parse(&b);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("history.json");
    history::create_history(&path, &first, root()).unwrap();
    let history = history::append_snapshot(&path, &second, root()).unwrap();
    history::render_report(&history, None).unwrap()
}

fn change_section(report: &str) -> &str {
    report
        .split_once("## Changes in recorded knowledge")
        .unwrap()
        .1
        .split_once("## Source catalogue changes")
        .unwrap()
        .0
}

#[test]
fn provenance_only_updates_do_not_claim_changed_facts() {
    let a = value("complete");
    let mut b = a.clone();
    b["cards"][0]["evidence"]["note"] = json!("A second observation");
    let report = report_pair(a, b);
    let changes = change_section(&report);
    assert!(changes.contains("No factual or coverage differences"));
    assert!(!changes.contains("knowledge changed"));
    let evidence = report.split_once("## Evidence updates").unwrap().1;
    assert!(evidence.contains("Card card.a · evidence updated"));
    assert!(evidence.contains("A second observation"));
}

#[test]
fn same_text_reference_and_link_changes_are_visible() {
    let a = value("complete");
    let mut b = a.clone();
    b["decisions"][0]["number_refs"] = json!([{"number":"008","role":"hidden"}]);
    let report = report_pair(a.clone(), b);
    let changes = change_section(&report);
    assert!(changes.contains("041 (Terrain)") && changes.contains("008 (Hidden)"));
    assert!(changes.contains("Consider the recorded route"));
    let mut b = a.clone();
    b["decisions"][0]["card_ids"] = json!(["card.b"]);
    b["decisions"][0]["rule_ids"] = json!(["rule.setup-and-limits"]);
    let report = report_pair(a, b);
    let changes = change_section(&report);
    assert!(changes.contains("cards [card.a]") && changes.contains("cards [card.b]"));
    assert!(changes.contains("rule.setup-and-limits"));
}

#[test]
fn pile_counts_faces_and_group_ownership_are_visible() {
    let mut a = value("complete");
    a["piles"]["discard"]["cards"]["completeness"] = json!("partial");
    let mut b = a.clone();
    b["piles"]["discard"]["count"] = json!({"status":"known","value":2});
    b["piles"]["discard"]["face"] = json!({"status":"known","value":"down"});
    let group = b["players"][0]["inventory"]["items"]
        .as_array_mut()
        .unwrap()
        .remove(0);
    b["players"][1]["inventory"]["items"]
        .as_array_mut()
        .unwrap()
        .push(group);
    let moved = &mut b["players"][1]["inventory"]["items"][1];
    moved["cards"]["items"] = json!(["card.j", "card.i"]);
    moved["top_card"] = json!({"status":"known","value":"card.j"});
    moved["durability"] = json!({"status":"known","value":4});
    let report = report_pair(a, b);
    let changes = change_section(&report);
    assert!(changes.contains("count 1 · face Up") && changes.contains("count 2 · face Down"));
    assert!(changes.contains("owner player.p") && changes.contains("owner player.q"));
    assert!(changes.contains("top card.i") && changes.contains("top card.j"));
    assert!(changes.contains("durability 3") && changes.contains("durability 4"));
}

#[test]
fn overview_resolves_selected_identities_before_evidence() {
    let mut a = value("complete");
    for (id, title) in [
        ("card.a", "Amber shore"),
        ("card.b", "Cobalt ridge"),
        ("card.hand", "Compass"),
        ("card.p", "Pioneer"),
    ] {
        let card = a["cards"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|c| c["id"] == id)
            .unwrap();
        card["title"] = json!({"status":"known","value":title});
    }
    let mut b = a.clone();
    b["board"]["figures"]["items"][1]["terrain_id"] =
        json!({"status":"unknown","reason":"Outside the sketch"});
    b["players"][0]["hand"]["completeness"] = json!("partial");
    b["decisions"]
        .as_array_mut()
        .unwrap()
        .retain(|d| d["kind"] != "unresolved");
    let mut house = b["decisions"][0].clone();
    house["id"] = json!("decision.house");
    house["kind"] = json!("observation");
    house["text"] = json!("If alternating, Cobalt decides next");
    house["evidence"]["basis"] = json!("house_convention");
    b["decisions"].as_array_mut().unwrap().push(house);
    let report = report_pair(a, b);
    let overview = report
        .split_once("## Detailed records and evidence")
        .unwrap()
        .0;
    assert!(
        overview.contains("Amber · on Amber shore") && overview.contains("Cobalt · on unknown")
    );
    assert!(overview.contains("Pioneer") && overview.contains("Compass (023) (partial)"));
    assert!(
        overview.contains("If alternating, Cobalt decides next")
            && overview.contains("Consider the recorded route")
    );
    assert!(overview.contains("1 earlier unresolved"));
    assert!(
        !overview.contains("source.demo")
            && !overview.contains("rule.exploration")
            && !overview.contains("SHA-256")
    );
    assert!(report.contains("A future reference remains hidden"));
}
