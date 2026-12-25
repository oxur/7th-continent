//! Exercise checkpoint-scoped queries against fictional, validated records.
use serde_json::{Value, json};
use seventh_rules::{
    expedition::{load_snapshot, parse_snapshot},
    history,
    query::{self, ExpeditionContext, ExpeditionInput, QueryError, Status},
};
use std::{
    error::Error,
    fs,
    path::Path,
    process::{Command, Output},
};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}
fn example(name: &str) -> Value {
    serde_json::from_slice(
        &fs::read(root().join(format!("examples/expedition/{name}.json"))).unwrap(),
    )
    .unwrap()
}
fn write(path: &Path, v: &Value) {
    fs::write(path, serde_json::to_vec_pretty(v).unwrap()).unwrap();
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
fn snapshot(path: &Path, v: &Value) -> query::ExpeditionContext {
    write(path, v);
    ExpeditionContext::load(root(), ExpeditionInput::Snapshot { path }).unwrap()
}
fn json_reply(r: &query::Reply) -> Value {
    serde_json::from_str(&query::render_json(r).unwrap()).unwrap()
}
fn cli(args: &[&str], cwd: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_seventh"))
        .current_dir(cwd)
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
fn cli_json(args: &[&str], cwd: &Path) -> Value {
    let o = cli(args, cwd);
    ok(&o);
    assert!(o.stdout.ends_with(b"\n"));
    assert_eq!(o.stdout.iter().filter(|b| **b == b'\n').count(), 1);
    serde_json::from_slice(&o.stdout).unwrap()
}
fn known(v: Value) -> Value {
    json!({"status":"known","value":v})
}
fn conflict(a: Value, b: Value, evidence: Value) -> Value {
    json!({"status":"conflicted","reason":"Fictional disagreement","alternatives":[
        {"value":a,"evidence":evidence},{"value":b,"evidence":evidence}]})
}
fn answer(r: &query::Reply) -> Value {
    json_reply(r)["answer"].clone()
}

#[test]
fn default_absence_errors_and_selector_usage() {
    let t = fixture();
    let root = t.path();
    let c = ExpeditionContext::load(root, ExpeditionInput::Default { checkpoint: None }).unwrap();
    assert!(c.selected().is_none());
    assert_eq!(c.state().status, Status::Unknown);
    assert_eq!(
        answer(&c.card("007").unwrap())["match_kind"],
        "no_expedition"
    );
    assert!(!root.join("expedition").exists());
    assert!(
        ExpeditionContext::load(
            root,
            ExpeditionInput::Default {
                checkpoint: Some("absent")
            }
        )
        .is_err()
    );
    let root_s = root.to_str().unwrap();
    let j = cli_json(&["--root", root_s, "--json", "state"], root);
    assert_eq!(j["status"], "unknown");
    assert!(j["answer"]["state"].is_null());
    for args in [
        vec!["--history", "", "state"],
        vec!["--checkpoint", " ", "state"],
        vec!["--snapshot", "", "state"],
        vec!["state", "--checkpoint", "x", "--snapshot", "x"],
        vec!["--history", "x", "--snapshot", "y", "state"],
        vec!["--history", "x", "rules", "movement"],
        vec!["icon", "mandatory", "--checkpoint", "x"],
        vec!["odds", "--cards", "1", "--stars", "1", "--snapshot", "x"],
        vec!["card", ""],
        vec!["card", "?!"],
        vec!["card", "17"],
        vec!["card", "0000"],
        vec!["card", "１２３"],
        vec!["card"],
    ] {
        let mut full = vec!["--root", "/no/such/root"];
        full.extend(args.iter().copied());
        let o = cli(&full, root);
        assert_eq!(
            o.status.code(),
            Some(2),
            "{args:?}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        assert!(o.stdout.is_empty() && !o.stderr.is_empty());
    }
    let o = cli(
        &["--root", root_s, "--checkpoint", "missing", "state"],
        root,
    );
    assert_eq!(o.status.code(), Some(1));
    assert!(o.stdout.is_empty());
    fs::create_dir(root.join("expedition")).unwrap();
    fs::write(
        root.join("expedition/history.json"),
        b"private malformed sentinel",
    )
    .unwrap();
    let o = cli(&["--root", root_s, "--json", "state"], root);
    assert_eq!(o.status.code(), Some(1));
    assert!(o.stdout.is_empty());
    assert!(!String::from_utf8_lossy(&o.stderr).contains("sentinel"));
    let j = cli_json(&["--root", root_s, "--json", "rules", "movement"], root);
    assert_eq!(j["answer"]["kind"], "rule");
    let path = root.join("expedition/history.json");
    let err = ExpeditionContext::load(
        root,
        ExpeditionInput::History {
            path: &path,
            checkpoint: None,
        },
    )
    .unwrap_err();
    assert!(matches!(err, QueryError::History { .. }));
    assert!(err.source().is_some());
    assert!(!format!("{err} {err:?}").contains(root_s));
    let missing = root.join("missing-snapshot.json");
    let err =
        ExpeditionContext::load(root, ExpeditionInput::Snapshot { path: &missing }).unwrap_err();
    assert!(matches!(err, QueryError::Expedition { .. }));
    assert!(err.source().is_some());
    assert!(!format!("{err} {err:?}").contains(root_s));
}

#[test]
fn selections_are_time_scoped_and_sources_do_not_cross_namespaces() {
    let t = fixture();
    let root = t.path();
    let mut early = example("complete");
    early["cards"][0]["title"] = known(json!("Early shore"));
    early["decisions"][1]["card_ids"] = json!(["card.a"]);
    early["sources"].as_array_mut().unwrap().push(
        json!({"id":"source.unused","kind":"synthetic","label":"Unused source","sha256":null}),
    );
    let mut late = example("partial");
    late["cards"][0]["title"] = known(json!("Late shore"));
    late["sources"][0]["label"] = json!("Later source metadata");
    late["decisions"]
        .as_array_mut()
        .unwrap()
        .retain(|d| d["kind"] != "unresolved");
    let a = parse_snapshot(&serde_json::to_vec(&early).unwrap(), root).unwrap();
    let b = parse_snapshot(&serde_json::to_vec(&late).unwrap(), root).unwrap();
    let path = root.join("history.json");
    history::create_history(&path, &a, root).unwrap();
    history::append_snapshot(&path, &b, root).unwrap();
    let before = fs::read(&path).unwrap();
    let latest = ExpeditionContext::load(
        root,
        ExpeditionInput::History {
            path: &path,
            checkpoint: None,
        },
    )
    .unwrap();
    let old = ExpeditionContext::load(
        root,
        ExpeditionInput::History {
            path: &path,
            checkpoint: Some("snapshot.demo"),
        },
    )
    .unwrap();
    assert_eq!(latest.selected().unwrap().snapshot_id.0, "snapshot.partial");
    assert_eq!(old.selected().unwrap().snapshot_id.0, "snapshot.demo");
    assert_eq!(
        answer(&old.card("Early shore").unwrap())["match_kind"],
        "observed"
    );
    assert_eq!(
        answer(&old.card("Late shore").unwrap())["match_kind"],
        "unobserved"
    );
    assert_eq!(
        answer(&latest.card("Early shore").unwrap())["match_kind"],
        "unobserved"
    );
    assert_eq!(
        answer(&latest.card("Late shore").unwrap())["match_kind"],
        "observed"
    );
    let state = answer(&latest.state());
    assert_eq!(
        state["state"]["sources"][0]["label"],
        "Later source metadata"
    );
    let h = &state["state"]["historical_unresolved"][0];
    assert_eq!(h["selection"]["snapshot_id"], "snapshot.demo");
    assert_eq!(h["sources"][0]["label"], "Fictional table sketch");
    assert_eq!(h["cards"][0]["title"]["value"], "Early shore");
    assert_eq!(
        state["state"]["historical_unresolved"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert!(
        answer(&old.state())["state"]["historical_unresolved"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let old_state = answer(&old.state());
    assert!(
        !old_state["state"]["sources"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["id"] == "source.unused")
    );
    assert!(
        !old_state["state"]["cards"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"] == "card.f")
    );
    assert_eq!(fs::read(&path).unwrap(), before);
    fs::create_dir(root.join("expedition")).unwrap();
    fs::write(root.join("expedition/history.json"), b"broken default").unwrap();
    let single = root.join("single.json");
    write(&single, &late);
    let standalone =
        ExpeditionContext::load(root, ExpeditionInput::Snapshot { path: &single }).unwrap();
    let st = answer(&standalone.state());
    assert_eq!(st["selection"]["input_kind"], "snapshot");
    assert!(
        st["state"]["historical_unresolved"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(query::render_text(&standalone.state()).contains("Earlier history was not supplied"));
    let j = cli_json(
        &[
            "--root",
            root.to_str().unwrap(),
            "--snapshot",
            single.to_str().unwrap(),
            "--json",
            "state",
        ],
        root,
    );
    assert_eq!(j["answer"]["selection"]["input_kind"], "snapshot");
    assert!(
        ExpeditionContext::load(
            root,
            ExpeditionInput::History {
                path: &path,
                checkpoint: Some("absent")
            }
        )
        .is_err()
    );
    assert!(ExpeditionContext::load(root, ExpeditionInput::Default { checkpoint: None }).is_err());
}

#[test]
fn card_identity_conflicts_locations_and_typed_references() {
    let t = tempfile::tempdir().unwrap();
    let path = t.path().join("snapshot.json");
    let mut v = example("partial");
    let e = v["evidence"].clone();
    let cards = v["cards"].as_array_mut().unwrap();
    let i = cards.iter().position(|c| c["id"] == "card.i").unwrap();
    let j = cards.iter().position(|c| c["id"] == "card.j").unwrap();
    cards[i]["title"] = known(json!("Fictional tool"));
    cards[j]["title"] = known(json!("Fictional tool"));
    cards[i]["variant"] = known(json!("green"));
    cards[j]["variant"] = known(json!("gold"));
    cards[i]["printed_number"] = conflict(json!("017"), json!("018"), e.clone());
    v["players"][1]["inventory"] = json!({"completeness":"complete","items":[]});
    v["players"][0]["character_card"] = conflict(json!("card.p"), json!("card.q"), e);
    v["decisions"][0]["number_refs"] =
        json!([{"number":"017","role":"terrain"},{"number":"017","role":"summoned"}]);
    v["decisions"][1]["text"] = json!("A note mentions 099");
    let c = snapshot(&path, &v);
    let r = c.card("017").unwrap();
    assert_eq!(r.status, Status::Ambiguous);
    assert_eq!(r.candidates.len(), 2);
    assert_eq!(r.candidates[0].id, "card.i");
    assert_eq!(r.candidates[1].id, "card.j");
    let jv = json_reply(&r);
    assert_eq!(
        jv["candidates"][0]["observation"]["match_certainty"],
        "conflicted"
    );
    assert_eq!(
        jv["candidates"][0]["observation"]["references"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let text = query::render_text(&r);
    assert!(
        text.contains("green")
            && text.contains("gold")
            && text.contains("card.i")
            && text.contains("card.j")
    );
    assert_eq!(c.card("fictional TOOL").unwrap().status, Status::Ambiguous);
    let id = answer(&c.card("CARD.I").unwrap());
    assert_eq!(id["observation"]["match_certainty"], "known");
    assert_eq!(
        id["observation"]["card"]["printed_number"]["status"],
        "conflicted"
    );
    assert_eq!(c.card("018").unwrap().status, Status::Ambiguous);
    let only = answer(&c.card("007").unwrap());
    assert_eq!(only["match_kind"], "reference_only");
    assert!(only["observation"].is_null());
    assert_eq!(only["references"][0]["role"], "hidden");
    assert_eq!(answer(&c.card("099").unwrap())["match_kind"], "unobserved");
    assert_eq!(answer(&c.card("000").unwrap())["lookup"]["value"], "000");
    let unplaced = answer(&c.card("card.k").unwrap());
    assert_eq!(
        unplaced["observation"]["locations"]["completeness"],
        "unknown"
    );
    let alt = answer(&c.card("card.q").unwrap());
    assert!(
        alt["observation"]["locations"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l["kind"] == "character" && l["certainty"] == "conflicted")
    );
    for q in ["", "?!", "7", "0007", "００７"] {
        assert!(matches!(c.card(q), Err(QueryError::InvalidInput { .. })));
    }
}

#[test]
fn partial_state_literal_safety_and_redacted_debug() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("snapshot.json");
    let mut v = example("partial");
    let payload = "secret-marker\u{1b}[31m [click](https://example.invalid) <script>\n# title";
    v["decisions"][0]["text"] = json!(payload);
    v["sources"][0]["label"] = json!("private-label-marker");
    v["decisions"][0]["evidence"]["source_refs"][0]["locator"] = json!(payload);
    let c = snapshot(&p, &v);
    let r = c.state();
    let j = json_reply(&r);
    let text = query::render_text(&r);
    assert_eq!(j["answer"]["state"]["decisions"][0]["text"], payload);
    assert!(!text.contains('\u{1b}') && !text.contains("<script>") && !text.contains("[click]("));
    assert!(text.contains("unknown") && text.contains("partial"));
    for s in [
        format!("{c:?}"),
        format!("{r:?}"),
        format!("{:?}", c.card("017").unwrap()),
    ] {
        assert!(
            !s.contains("secret-marker")
                && !s.contains("private-label-marker")
                && !s.contains("card.i")
        );
    }
    assert_eq!(
        j["answer"]["state"]["players"][0]["hand"]["completeness"],
        "partial"
    );
    assert_eq!(
        j["answer"]["state"]["figures"]["items"][1]["terrain_id"]["status"],
        "unknown"
    );
    assert_eq!(j["answer"]["state"]["piles"].as_object().unwrap().len(), 6);
    assert_eq!(
        j["answer"]["state"]["players"][1]["hand"]["items"],
        json!([])
    );
    assert_eq!(
        j["answer"]["state"]["players"][1]["hand"]["completeness"],
        "complete"
    );
}

#[test]
fn explicit_paths_cli_round_trip_and_preserved_bytes() {
    let t = fixture();
    let root = t.path();
    let early = load_snapshot(&root.join("rules/../examples-missing"), root);
    assert!(early.is_err());
    let a = load_snapshot(&self_example("complete"), root).unwrap();
    let b = load_snapshot(&self_example("partial"), root).unwrap();
    fs::create_dir(root.join("expedition")).unwrap();
    let path = root.join("expedition/history.json");
    history::create_history(&path, &a, root).unwrap();
    history::append_snapshot(&path, &b, root).unwrap();
    let bytes = fs::read(&path).unwrap();
    let cwd = tempfile::tempdir().unwrap();
    let root_s = root.to_str().unwrap();
    let j = cli_json(&["state", "--root", root_s, "--json"], cwd.path());
    assert_eq!(j["answer"]["selection"]["snapshot_id"], "snapshot.partial");
    let old = cli_json(
        &[
            "--root",
            root_s,
            "card",
            "017",
            "--checkpoint",
            "snapshot.demo",
            "--json",
        ],
        cwd.path(),
    );
    assert_eq!(old["status"], "ambiguous");
    assert_eq!(old["candidates"][0]["kind"], "card");
    assert!(old["candidates"][0].get("observation").is_some());
    let selected = cli_json(
        &[
            "--root",
            root_s,
            "--history",
            path.to_str().unwrap(),
            "--checkpoint",
            "snapshot.demo",
            "--json",
            "state",
        ],
        cwd.path(),
    );
    assert_eq!(
        selected["answer"]["selection"]["snapshot_id"],
        "snapshot.demo"
    );
    let text = cli(&["--root", root_s, "card", "card.a"], cwd.path());
    ok(&text);
    assert!(
        String::from_utf8(text.stdout)
            .unwrap()
            .contains("board Terrain")
    );
    assert_eq!(fs::read(&path).unwrap(), bytes);
    let invalid = cli(
        &[
            "--root",
            root_s,
            "--checkpoint",
            "missing",
            "--json",
            "state",
        ],
        cwd.path(),
    );
    assert_eq!(invalid.status.code(), Some(1));
    assert!(invalid.stdout.is_empty());
    let public = cli_json(
        &["--root", root_s, "--json", "rules", "movement"],
        cwd.path(),
    );
    assert_eq!(public["answer"]["kind"], "rule");
    let ambiguous = cli_json(&["--root", root_s, "--json", "rules", "and"], cwd.path());
    assert!(ambiguous["candidates"][0].get("observation").is_none());
}

fn self_example(name: &str) -> std::path::PathBuf {
    root().join(format!("examples/expedition/{name}.json"))
}

#[cfg(unix)]
#[test]
fn unsafe_default_and_explicit_files_are_refused() {
    use std::os::unix::fs::symlink;
    let t = fixture();
    let root = t.path();
    let real = root.join("real");
    fs::create_dir(&real).unwrap();
    write(&real.join("history.json"), &example("complete"));
    symlink(&real, root.join("expedition")).unwrap();
    assert!(ExpeditionContext::load(root, ExpeditionInput::Default { checkpoint: None }).is_err());
    let link = root.join("link.json");
    symlink(self_example("complete"), &link).unwrap();
    assert!(ExpeditionContext::load(root, ExpeditionInput::Snapshot { path: &link }).is_err());
    assert!(
        ExpeditionContext::load(
            root,
            ExpeditionInput::History {
                path: &link,
                checkpoint: None
            }
        )
        .is_err()
    );
    assert!(ExpeditionContext::load(root, ExpeditionInput::Snapshot { path: &real }).is_err());
}

#[test]
fn human_piles_use_natural_labels_and_explain_repeated_reasons_once() {
    let t = tempfile::tempdir().unwrap();
    let mut v = example("partial");
    for name in [
        "action_deck",
        "discard",
        "past",
        "banished",
        "adventure_deck",
        "exploration_deck",
    ] {
        v["piles"][name]["count"] = json!({"status":"unknown","reason":"Shared <reason>"});
        v["piles"][name]["face"] = json!({"status":"unknown","reason":"Different reason"});
    }
    let c = snapshot(&t.path().join("snapshot.json"), &v);
    let r = c.state();
    let before = json_reply(&r);
    let text = query::render_text(&r);
    assert!(text.contains("action deck"));
    assert!(text.contains("exploration deck"));
    assert_eq!(text.matches("Shared &lt;reason&gt;").count(), 1);
    assert_eq!(text.matches("Different reason").count(), 1);
    assert_eq!(json_reply(&r), before);
    assert_eq!(
        before["answer"]["state"]["piles"]["action_deck"]["count"]["reason"],
        "Shared <reason>"
    );
}
