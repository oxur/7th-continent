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
