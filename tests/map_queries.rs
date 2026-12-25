//! Map and route checks through the validated context and production CLI.
use serde_json::{Value, json};
use seventh_rules::{
    expedition::parse_snapshot,
    history,
    query::{self, ExpeditionContext, ExpeditionInput, Status},
};
use std::{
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
fn known(v: Value) -> Value {
    json!({"status":"known","value":v})
}
fn unknown() -> Value {
    json!({"status":"unknown","reason":"Not recorded"})
}
fn conflicted(a: Value, b: Value, e: &Value) -> Value {
    json!({"status":"conflicted","reason":"Fictional disagreement","alternatives":[{"value":a,"evidence":e},{"value":b,"evidence":e}]})
}
fn write(path: &Path, v: &Value) {
    fs::write(path, serde_json::to_vec(v).unwrap()).unwrap();
}
fn context(path: &Path, v: &Value) -> ExpeditionContext {
    write(path, v);
    ExpeditionContext::load(root(), ExpeditionInput::Snapshot { path }).unwrap()
}
fn value(r: &query::Reply) -> Value {
    serde_json::to_value(r).unwrap()
}
fn route(c: &ExpeditionContext, target: &str, from: Option<&str>) -> Value {
    value(&c.reachable(target, from).unwrap())
}
fn cli(args: &[&str], cwd: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_seventh"))
        .current_dir(cwd)
        .args(args)
        .output()
        .unwrap()
}
fn ok(o: &Output) {
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(o.stderr.is_empty());
}
fn cli_json(args: &[&str], cwd: &Path) -> Value {
    let o = cli(args, cwd);
    ok(&o);
    serde_json::from_slice(&o.stdout).unwrap()
}
fn graph() -> Value {
    let mut v = example("complete");
    let mut c = v["cards"][0].clone();
    c["id"] = json!("card.c");
    c["printed_number"] = known(json!("046"));
    v["cards"].as_array_mut().unwrap().push(c);
    let mut p = v["board"]["placements"]["items"][0].clone();
    p["id"] = json!("place.c");
    p["card_id"] = json!("card.c");
    p["position"] = known(json!({"x":50,"y":-20}));
    v["board"]["placements"]["items"]
        .as_array_mut()
        .unwrap()
        .push(p);
    let e = v["board"]["connections"]["items"][0]["evidence"].clone();
    v["board"]["connections"]["items"]
        .as_array_mut()
        .unwrap()
        .extend([
            json!({"id":"edge.ac","from":"place.a","to":"place.c","kind":"open","evidence":e}),
            json!({"id":"edge.cb","from":"place.c","to":"place.b","kind":"open","evidence":e}),
        ]);
    v["board"]["figures"]["items"][1]["terrain_id"] = known(json!("place.a"));
    v
}
#[test]
fn explicit_edges_stable_paths_and_blocked_witnesses() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("snapshot.json");
    let v = graph();
    let c = context(&p, &v);
    let a = route(&c, "042", None);
    assert_eq!(a["answer"]["result"], "reachable");
    assert_eq!(
        a["answer"]["path"],
        json!(["place.a", "place.c", "place.b"])
    );
    assert_eq!(a["answer"]["connections"][0]["id"], "edge.ac");
    assert_eq!(a["answer"]["blocking_connections"], json!([]));
    assert_eq!(
        route(&c, "place.a", None)["answer"]["result"],
        "already_here"
    );
    let mut blocked = v.clone();
    blocked["board"]["connections"]["items"][1]["kind"] = json!("blocked");
    let c = context(&p, &blocked);
    let r = route(&c, "place.b", None);
    assert_eq!(r["answer"]["result"], "blocked");
    assert_eq!(r["answer"]["connections"][0]["id"], "edge.ab");
    assert_eq!(
        r["answer"]["blocking_connections"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    blocked["board"]["connections"]["completeness"] = json!("partial");
    let c = context(&p, &blocked);
    let r = route(&c, "place.b", None);
    assert_eq!(r["status"], "unknown");
    assert_eq!(r["answer"]["result"], "insufficient_information");
    assert_eq!(
        r["answer"]["blocking_connections"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}
#[test]
fn proximity_and_attachments_do_not_create_edges() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("snapshot.json");
    let mut v = graph();
    v["board"]["connections"]["items"] = json!([]);
    let c = context(&p, &v);
    assert_eq!(
        route(&c, "place.b", None)["answer"]["result"],
        "unreachable"
    );
    assert_eq!(
        route(&c, "place.f", None)["answer"]["result"],
        "non_terrain"
    );
    assert_eq!(
        route(&c, "place.b", Some("place.e"))["answer"]["result"],
        "non_terrain"
    );
    let e = v["board"]["evidence"].clone();
    v["board"]["connections"]["items"] =
        json!([{"id":"edge.far","from":"place.a","to":"place.c","kind":"open","evidence":e}]);
    let c = context(&p, &v);
    assert_eq!(
        route(&c, "046", None)["answer"]["path"],
        json!(["place.a", "place.c"])
    );
    assert_eq!(
        route(&c, "place.b", None)["answer"]["result"],
        "unreachable"
    );
    v["board"]["placements"]["completeness"] = json!("partial");
    let c = context(&p, &v);
    assert_eq!(
        route(&c, "place.b", None)["answer"]["result"],
        "insufficient_information"
    );
}
#[test]
fn shared_origin_requires_all_figures_and_explicit_origin_resolves_first() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("snapshot.json");
    let mut v = graph();
    let e = v["board"]["evidence"].clone();
    v["board"]["figures"]["items"][1]["terrain_id"] = known(json!("place.b"));
    let c = context(&p, &v);
    assert_eq!(
        route(&c, "place.b", None)["answer"]["result"],
        "origin_required"
    );
    assert_eq!(
        route(&c, "place.b", Some("card.a"))["answer"]["result"],
        "reachable"
    );
    v["board"]["figures"]["items"][1]["terrain_id"] = unknown();
    let c = context(&p, &v);
    assert_eq!(
        route(&c, "place.b", None)["answer"]["result"],
        "origin_required"
    );
    v["board"]["figures"]["items"][1]["terrain_id"] =
        conflicted(json!("place.a"), json!("place.b"), &e);
    let c = context(&p, &v);
    assert_eq!(
        route(&c, "place.b", None)["answer"]["result"],
        "origin_required"
    );
    v["board"]["figures"]["items"][1]["terrain_id"] = known(json!("place.a"));
    v["board"]["figures"]["completeness"] = json!("partial");
    let c = context(&p, &v);
    assert_eq!(
        route(&c, "place.b", None)["answer"]["result"],
        "origin_required"
    );
    v["board"]["figures"]["completeness"] = json!("complete");
    v["board"]["figures"]["items"].as_array_mut().unwrap().pop();
    let c = context(&p, &v);
    assert_eq!(
        route(&c, "place.b", None)["answer"]["result"],
        "origin_required"
    );
    assert_eq!(
        route(&c, "absent", Some("missing"))["answer"]["result"],
        "unobserved"
    );
    assert_eq!(
        route(&c, "place.b", Some("place.a"))["answer"]["result"],
        "reachable"
    );
}
#[test]
fn selector_priority_conflicted_numbers_and_non_terrain() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("snapshot.json");
    let mut v = graph();
    let e = v["board"]["evidence"].clone();
    v["cards"][1]["printed_number"] = known(json!("041"));
    v["cards"][14]["printed_number"] = conflicted(json!("046"), json!("047"), &e);
    let c = context(&p, &v);
    let r = route(&c, "041", Some("place.a"));
    assert_eq!(r["status"], "ambiguous");
    assert!(r["answer"].is_null());
    assert_eq!(r["candidates"][0]["id"], "place.a");
    assert_eq!(r["candidates"][1]["id"], "place.b");
    assert!(r["candidates"][0].get("observation").is_none());
    assert!(r["candidates"][0]["placement_observation"].is_object());
    let r = route(&c, "047", Some("place.a"));
    assert_eq!(r["status"], "ambiguous");
    assert_eq!(r["candidates"].as_array().unwrap().len(), 1);
    assert_eq!(
        route(&c, "CARD.C", Some("PLACE.A"))["answer"]["result"],
        "reachable"
    );
    let r = route(&c, "place.b", Some("041"));
    assert_eq!(r["status"], "ambiguous");
    assert!(r["answer"].is_null());
    assert_eq!(
        route(&c, "043", Some("place.a"))["answer"]["result"],
        "non_terrain"
    );
    assert_eq!(
        route(&c, "007", Some("place.a"))["answer"]["result"],
        "unobserved"
    );
    assert_eq!(
        route(&c, "card.quest", Some("place.a"))["answer"]["result"],
        "unobserved"
    );
    for bad in ["", "  ", "7", "0000", "１２３"] {
        assert!(c.reachable(bad, None).is_err());
        assert!(c.reachable("missing", Some(bad)).is_err());
        let o = cli(&["--root", "/no/such/root", "reachable", bad], t.path());
        assert_eq!(o.status.code(), Some(2));
        assert!(o.stdout.is_empty());
    }
}
#[test]
fn map_bounds_uncertainty_literalization_and_scoped_sources() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("snapshot.json");
    let mut v = graph();
    let e = v["board"]["evidence"].clone();
    v["board"]["placements"]["items"][0]["position"] = known(json!({"x":i32::MIN,"y":i32::MIN}));
    v["board"]["placements"]["items"][1]["position"] = known(json!({"x":i32::MAX,"y":i32::MAX}));
    v["board"]["placements"]["items"][2]["position"] = unknown();
    v["board"]["placements"]["items"][3]["position"] =
        conflicted(json!({"x":-1,"y":-1}), json!({"x":-2,"y":-2}), &e);
    v["board"]["placements"]["items"][3]["attached_to"] =
        conflicted(json!("place.a"), json!("place.b"), &e);
    v["players"][0]["label"] = json!("<script>\n\u{1b}[31m [click](https://example.test)");
    v["sources"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"source.unused","kind":"synthetic","label":"unused","sha256":null}));
    let c = context(&p, &v);
    let r = c.map();
    let j = value(&r);
    assert_eq!(j["answer"]["map"]["board"], v["board"]);
    assert_eq!(j["answer"]["map"]["sources"].as_array().unwrap().len(), 1);
    assert_eq!(j["answer"]["map"]["players"].as_array().unwrap().len(), 2);
    let text = query::render_text(&r);
    assert!(text.contains("Coordinate list"));
    assert!(text.contains("conflicted"));
    assert!(text.contains("-2147483648"));
    assert!(text.contains("2147483647"));
    assert!(!text.contains("<script>"));
    assert!(!text.contains('\u{1b}'));
    assert!(!format!("{r:?}").contains("script"));
    v["board"]["placements"]["items"][0]["position"] = known(json!({"x":0,"y":0}));
    v["board"]["placements"]["items"][1]["position"] = known(json!({"x":1,"y":0}));
    v["board"]["placements"]["items"][5]["position"] = known(json!({"x":3,"y":0}));
    let c = context(&p, &v);
    let text = query::render_text(&c.map());
    assert!(text.contains("Legend"));
    assert!(text.contains("Unplotted"));
    assert!(text.contains("Explicit connections"));
}
#[test]
fn selected_time_graph_and_inferred_evidence_are_preserved() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("history.json");
    let mut early = graph();
    let mut late = early.clone();
    early["board"]["connections"]["items"][1]["evidence"]["basis"] = json!("inferred");
    late["snapshot_id"] = json!("snapshot.later");
    late["session_date"] = json!("2040-03-01");
    late["board"]["connections"]["items"] = json!([]);
    late["sources"][0]["label"] = json!("Later source");
    let a = parse_snapshot(&serde_json::to_vec(&early).unwrap(), root()).unwrap();
    let b = parse_snapshot(&serde_json::to_vec(&late).unwrap(), root()).unwrap();
    history::create_history(&p, &a, root()).unwrap();
    history::append_snapshot(&p, &b, root()).unwrap();
    let bytes = fs::read(&p).unwrap();
    let old = ExpeditionContext::load(
        root(),
        ExpeditionInput::History {
            path: &p,
            checkpoint: Some("snapshot.demo"),
        },
    )
    .unwrap();
    let new = ExpeditionContext::load(
        root(),
        ExpeditionInput::History {
            path: &p,
            checkpoint: None,
        },
    )
    .unwrap();
    let r = old.reachable("place.b", None).unwrap();
    let j = value(&r);
    assert_eq!(j["answer"]["result"], "reachable");
    assert!(query::render_text(&r).contains("inferred"));
    assert_eq!(j["answer"]["sources"][0]["label"], "Fictional table sketch");
    assert_eq!(
        route(&new, "place.b", None)["answer"]["result"],
        "unreachable"
    );
    assert_eq!(fs::read(&p).unwrap(), bytes);
    let j = value(&old.map());
    assert_eq!(j["answer"]["selection"]["snapshot_id"], "snapshot.demo");
}
#[test]
fn cli_defaults_errors_and_public_isolation() {
    let t = tempfile::tempdir().unwrap();
    let root_s = root().to_str().unwrap();
    let j = cli_json(
        &[
            "--root",
            root_s,
            "--json",
            "--snapshot",
            "examples/expedition/complete.json",
            "map",
        ],
        root(),
    );
    assert_eq!(j["status"], "answered");
    assert!(j["answer"]["map"]["board"].is_object());
    let p = t.path().join("snapshot.json");
    write(&p, &graph());
    let p_s = p.to_str().unwrap();
    let j = cli_json(
        &[
            "--root",
            root_s,
            "reachable",
            "042",
            "--from",
            "place.a",
            "--snapshot",
            p_s,
            "--json",
        ],
        t.path(),
    );
    assert_eq!(j["answer"]["result"], "reachable");
    for args in [
        vec!["--root", "/missing", "--history", "x", "rules", "movement"],
        vec!["--root", "/missing", "map", "--from", "place.a"],
        vec!["--root", "/missing", "reachable", "042", "--from", "7"],
        vec![
            "--root",
            "/missing",
            "--snapshot",
            "x",
            "--checkpoint",
            "x",
            "map",
        ],
    ] {
        let o = cli(&args, t.path());
        assert_eq!(o.status.code(), Some(2));
        assert!(o.stdout.is_empty());
    }
    let o = cli(
        &["--root", root_s, "--snapshot", "/missing", "map"],
        t.path(),
    );
    assert_eq!(o.status.code(), Some(1));
    assert!(o.stdout.is_empty());
    assert_eq!(
        Status::Answered,
        ExpeditionContext::load(root(), ExpeditionInput::Snapshot { path: &p })
            .unwrap()
            .map()
            .status
    );
}

#[test]
fn conflicted_origins_keep_alternative_only_evidence() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("snapshot.json");
    let mut v = graph();
    v["sources"].as_array_mut().unwrap().push(json!({
        "id":"source.alternative","kind":"synthetic","label":"Alternative sketch","sha256":null
    }));
    let evidence = v["board"]["evidence"].clone();
    let mut alternative = evidence.clone();
    alternative["source_refs"][0]["source_id"] = json!("source.alternative");
    let mut location = conflicted(json!("place.a"), json!("place.b"), &evidence);
    location["alternatives"][1]["evidence"] = alternative;
    v["board"]["figures"]["items"][0]["terrain_id"] = location;
    let c = context(&p, &v);
    let r = route(&c, "place.b", None);
    assert_eq!(r["answer"]["result"], "origin_required");
    assert!(
        r["answer"]["origin_evidence"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["source_refs"][0]["source_id"] == "source.alternative")
    );
    assert!(
        r["answer"]["sources"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["id"] == "source.alternative")
    );
}

#[test]
fn explicit_origins_are_chosen_starting_points_not_figure_locations() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("snapshot.json");
    let mut v = graph();
    assert!(
        v["board"]["figures"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|f| f["terrain_id"] == known(json!("place.a")))
    );
    v["board"]["placements"]["items"][1]["evidence"]["source_refs"][0]["locator"] =
        json!("<script>\n\u{1b}[31m [link](https://example.test)");
    let c = context(&p, &v);
    let original = fs::read(&p).unwrap();
    for (target, from, result, phrase) in [
        (
            "place.b",
            Some("place.b"),
            "already_here",
            "chosen starting point and target are the same terrain",
        ),
        (
            "place.a",
            None,
            "already_here",
            "recorded figures are already on this terrain",
        ),
        (
            "place.a",
            Some("place.b"),
            "reachable",
            "chosen starting point",
        ),
        (
            "place.b",
            Some("missing"),
            "unobserved",
            "chosen starting point has no recorded placement",
        ),
        (
            "place.b",
            Some("place.f"),
            "non_terrain",
            "chosen starting point is not terrain",
        ),
        (
            "missing",
            Some("place.a"),
            "unobserved",
            "target has no recorded placement",
        ),
        (
            "place.f",
            Some("place.a"),
            "non_terrain",
            "target is not terrain",
        ),
    ] {
        let reply = c.reachable(target, from).unwrap();
        let j = value(&reply);
        let text = query::render_text(&reply);
        assert_eq!(j["answer"]["result"], result);
        assert_eq!(
            j["answer"]["origin_mode"],
            if from.is_some() { "explicit" } else { "shared" }
        );
        let mut args = vec![
            "--root",
            root().to_str().unwrap(),
            "--snapshot",
            p.to_str().unwrap(),
            "reachable",
            target,
        ];
        if let Some(from) = from {
            args.extend(["--from", from]);
        }
        let o = cli(&args, t.path());
        ok(&o);
        assert_eq!(String::from_utf8(o.stdout).unwrap().trim_end(), text);
        args.push("--json");
        assert_eq!(cli_json(&args, t.path()), j);
        assert!(text.to_lowercase().contains(phrase), "{text}");
        assert!(!text.contains("<script>"));
        assert!(!text.contains('\u{1b}'));
        if from.is_some() {
            assert!(!text.contains("Already on this terrain."));
            assert!(!text.to_lowercase().contains("recorded figures are already"));
            assert!(text.contains("Chosen starting point"));
        }
        if from == Some("missing") || from == Some("place.f") {
            assert!(j["answer"]["target"].is_null());
            assert!(text.contains("Target was not checked"));
        }
        if target == "place.b" && from == Some("place.b") {
            assert_eq!(j["answer"]["origin"], "place.b");
            assert_eq!(j["answer"]["target"], "place.b");
            assert_eq!(j["answer"]["path"], json!(["place.b"]));
            assert!(text.contains("Chosen starting point evidence"));
            assert!(text.contains("&lt;script&gt;"));
        }
    }
    assert_eq!(fs::read(&p).unwrap(), original);
}
