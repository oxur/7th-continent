//! Exercise the shared resume projection using fictional checkpoints only.
use serde_json::{Value, json};
use seventh_rules::{
    expedition::parse_snapshot,
    history,
    query::{self, ExpeditionContext, ExpeditionInput, Status},
};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}
fn example(n: &str) -> Value {
    serde_json::from_slice(
        &fs::read(root().join(format!("examples/expedition/resume-{n}.json"))).unwrap(),
    )
    .unwrap()
}
fn parse(v: &Value) -> seventh_rules::expedition::Snapshot {
    parse_snapshot(&serde_json::to_vec(v).unwrap(), root()).unwrap()
}
fn history_file(dir: &Path, values: &[Value]) -> PathBuf {
    let path = dir.join("history.json");
    history::create_history(&path, &parse(&values[0]), root()).unwrap();
    for v in &values[1..] {
        history::append_snapshot(&path, &parse(v), root()).unwrap();
    }
    path
}
fn context(path: &Path, checkpoint: Option<&str>) -> ExpeditionContext {
    ExpeditionContext::load(root(), ExpeditionInput::History { path, checkpoint }).unwrap()
}
fn json_reply(r: &query::Reply) -> Value {
    serde_json::from_str(&query::render_json(r).unwrap()).unwrap()
}
fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_seventh"))
        .current_dir(root())
        .args(args)
        .output()
        .unwrap()
}
fn success(o: &Output) {
    assert!(
        o.status.success(),
        "{}: {}",
        o.status,
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(o.stderr.is_empty());
}
fn text(r: &query::Reply) -> String {
    query::render_text(r)
}

#[test]
fn selected_summary_is_full_typed_payload_and_grounded_human_view() {
    let dir = tempfile::tempdir().unwrap();
    let path = history_file(dir.path(), &[example("001"), example("002")]);
    let first = context(&path, Some("snapshot.resume-001"));
    let full = json_reply(&first.state());
    let mut short = json_reply(&first.state_short());
    assert_eq!(short["answer"]["kind"], "state_summary");
    short["answer"]["kind"] = json!("state");
    assert_eq!(full, short);
    let s = text(&first.state_short());
    for expected in [
        "Amber · on Amber shore (041)",
        "Cobalt · on Cobalt ridge (042)",
        "attached event Bell tower",
        "The bell action was used",
        "reported",
        "action deck 9 (inferred)",
        "Lost compass (018)",
        "holder/location unknown",
        "If alternating, Cobalt decides next",
        "house convention",
        "availability remain unknown",
        "041 (Terrain), 041 (Hidden)",
    ] {
        assert!(s.contains(expected), "missing {expected}: {s}");
    }
    assert_eq!(s.matches("041 (Terrain)").count(), 1);
    assert!(!s.contains("later ridge option") && !s.contains("Earlier unresolved"));
    let latest = text(&context(&path, None).state_short());
    assert!(latest.contains("Amber · on Cobalt ridge (042)"));
    assert!(latest.contains("Cobalt · on Amber shore (041)"));
    assert!(latest.contains("Earlier unresolved · snapshot.resume-001"));
    assert!(!latest.contains("Check the shore path"));
    let path_s = path.to_str().unwrap();
    let output = cli(&[
        "--history",
        path_s,
        "--checkpoint",
        "snapshot.resume-001",
        "--json",
        "state",
        "--short",
    ]);
    success(&output);
    assert_eq!(
        serde_json::from_slice::<Value>(&output.stdout).unwrap(),
        json_reply(&first.state_short())
    );
    let output = cli(&["--history", path_s, "state", "--short"]);
    success(&output);
    assert_eq!(String::from_utf8(output.stdout).unwrap().trim_end(), latest);
}

#[test]
fn card_links_are_physical_and_event_attachment_is_conditional() {
    let dir = tempfile::tempdir().unwrap();
    let mut a = example("001");
    // A number alone does not link a choice to the other terrain.
    let mut number_only = a["decisions"][0].clone();
    number_only["id"] = json!("decision.number-only");
    number_only["card_ids"] = json!([]);
    number_only["text"] = json!("Only a printed reference");
    number_only["number_refs"] = json!([{"number":"042","role":"terrain"}]);
    a["decisions"].as_array_mut().unwrap().push(number_only);
    let path = history_file(dir.path(), &[a.clone()]);
    let c = context(&path, None);
    let ridge = c.card("card.b").unwrap();
    let r = json_reply(&ridge);
    let related = r["answer"]["observation"]["related_decisions"]
        .as_array()
        .unwrap();
    assert_eq!(related.len(), 1);
    assert_eq!(related[0]["id"], "decision.used");
    assert!(text(&ridge).contains("attached event Bell tower"));
    let shore = json_reply(&c.card("card.a").unwrap());
    assert_eq!(
        shore["answer"]["observation"]["related_decisions"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let ambiguous = json_reply(&c.card("017").unwrap());
    let candidates = ambiguous["candidates"].as_array().unwrap();
    assert_eq!(candidates.len(), 2);
    assert!(
        candidates
            .iter()
            .all(|c| c["observation"].get("related_decisions").is_none())
    );
    a["board"]["placements"]["items"][4]["attached_to"] =
        json!({"status":"unknown","reason":"Attachment not photographed"});
    let path2 = dir.path().join("other");
    history::create_history(&path2, &parse(&a), root()).unwrap();
    let c = context(&path2, None);
    assert!(
        json_reply(&c.card("card.b").unwrap())["answer"]["observation"]
            .get("related_decisions")
            .is_none()
    );
    assert_eq!(
        json_reply(&c.card("card.e").unwrap())["answer"]["observation"]["related_decisions"][0]["id"],
        "decision.used"
    );
    let s = text(&c.state_short());
    assert!(s.contains("Event Bell tower") && s.contains("attachment unknown"));
    assert!(!s.contains("attached event Bell tower"));
    let ev = a["evidence"].clone();
    a["board"]["placements"]["items"][4]["attached_to"] = json!({
    "status":"conflicted","reason":"Two sketches","alternatives":[
        {"value":"place.a","evidence":ev},{"value":"place.b","evidence":ev}
    ]});
    let path3 = dir.path().join("conflict");
    history::create_history(&path3, &parse(&a), root()).unwrap();
    let c = context(&path3, None);
    assert!(
        json_reply(&c.card("card.b").unwrap())["answer"]["observation"]
            .get("related_decisions")
            .is_none()
    );
    assert!(text(&c.state_short()).contains("attachment conflicted"));
}

#[test]
fn prose_cannot_establish_positions_actors_or_rewards() {
    let dir = tempfile::tempdir().unwrap();
    let mut a = example("001");
    a["board"]["figures"]["items"][1]["terrain_id"] =
        json!({"status":"unknown","reason":"Outside frame"});
    a["decisions"][1]["text"] = json!("Cobalt moved to 041, gained the compass and decides next");
    a["decisions"][1]["card_ids"] = json!([]);
    a["players"][1]["hand"] = json!({"completeness":"partial","items":[]});
    let path = history_file(dir.path(), &[a]);
    let c = context(&path, None);
    let s = text(&c.state_short());
    assert!(s.contains("Cobalt · on unknown (Outside frame)"));
    assert!(s.contains("Cobalt · 002 · hand partial, none recorded"));
    assert!(s.contains("holder/location unknown"));
    assert!(s.contains("If alternating, Cobalt decides next"));
    assert!(!s.contains("Cobalt · on Amber shore"));
    let j = json_reply(&c.state_short());
    assert_eq!(
        j["answer"]["state"]["figures"]["items"][1]["terrain_id"]["status"],
        "unknown"
    );
    assert!(j["answer"]["state"].get("next_actor").is_none());
    assert!(j["answer"]["state"].get("available_actions").is_none());
}

#[test]
fn ambiguous_cards_keep_their_own_related_decisions() {
    let dir = tempfile::tempdir().unwrap();
    let mut a = example("001");
    let mut d = a["decisions"][0].clone();
    d["id"] = json!("decision.copper");
    d["card_ids"] = json!(["card.i"]);
    d["text"] = json!("Check the copper lens");
    a["decisions"].as_array_mut().unwrap().push(d);
    let path = history_file(dir.path(), &[a]);
    let c = context(&path, None);
    let r = json_reply(&c.card("017").unwrap());
    let candidates = r["candidates"].as_array().unwrap();
    assert_eq!(candidates.len(), 2);
    let copper = candidates
        .iter()
        .find(|c| c["observation"]["card"]["id"] == "card.i")
        .unwrap();
    let silver = candidates
        .iter()
        .find(|c| c["observation"]["card"]["id"] == "card.j")
        .unwrap();
    assert_eq!(
        copper["observation"]["related_decisions"][0]["id"],
        "decision.copper"
    );
    assert!(silver["observation"].get("related_decisions").is_none());
    assert!(text(&c.card("card.i").unwrap()).contains("Check the copper lens"));
    assert!(!text(&c.card("card.j").unwrap()).contains("Check the copper lens"));
}

#[test]
fn repeated_local_ids_keep_each_checkpoint_and_its_evidence() {
    let dir = tempfile::tempdir().unwrap();
    let mut a = example("001");
    let mut b = example("002");
    let mut d = a["decisions"][3].clone();
    d["id"] = json!("decision.old");
    d["kind"] = json!("unresolved");
    d["text"] = json!("First question");
    d["evidence"]["source_refs"][0]["locator"] = json!("First sketch margin");
    a["decisions"] = json!([d.clone()]);
    d["text"] = json!("Second question");
    d["evidence"]["source_refs"][0]["locator"] = json!("Second sketch margin");
    b["decisions"] = json!([d]);
    let mut end = b.clone();
    end["snapshot_id"] = json!("snapshot.resume-003");
    end["session_date"] = json!("2040-03-02");
    end["decisions"] = json!([]);
    let path = history_file(dir.path(), &[a, b, end]);
    for (id, expected) in [
        (Some("snapshot.resume-001"), 0),
        (Some("snapshot.resume-002"), 1),
        (None, 2),
    ] {
        let c = context(&path, id);
        let full = json_reply(&c.state());
        let short = json_reply(&c.state_short());
        let history = full["answer"]["state"]["historical_unresolved"]
            .as_array()
            .unwrap();
        assert_eq!(history.len(), expected);
        assert_eq!(
            history,
            short["answer"]["state"]["historical_unresolved"]
                .as_array()
                .unwrap()
        );
        let s = text(&c.state_short());
        for (i, (question, checkpoint, locator)) in [
            (
                "First question",
                "snapshot.resume-001",
                "First sketch margin",
            ),
            (
                "Second question",
                "snapshot.resume-002",
                "Second sketch margin",
            ),
        ]
        .iter()
        .enumerate()
        {
            assert_eq!(s.contains(question) && s.contains(locator), i < expected);
            if i < expected {
                assert_eq!(history[i]["selection"]["snapshot_id"], *checkpoint);
                assert_eq!(history[i]["decision"]["text"], *question);
                assert_eq!(
                    history[i]["decision"]["evidence"]["source_refs"][0]["locator"],
                    *locator
                );
            }
        }
        let h = history::load_history(&path, root()).unwrap();
        let report = history::render_report(&h, id).unwrap();
        let historical = report
            .split_once("## Earlier unresolved observations")
            .unwrap()
            .1;
        assert_eq!(historical.contains("First question"), expected >= 1);
        assert_eq!(historical.contains("Second question"), expected >= 2);
        if expected == 2 {
            assert!(
                historical.contains("First sketch margin")
                    && historical.contains("Second sketch margin")
            );
        }
    }
}

#[test]
fn unsafe_text_is_inert_but_raw_json_remains_exact() {
    let dir = tempfile::tempdir().unwrap();
    let mut a = example("001");
    let payload = "Don't cross the north-east path! \u{1b}[2J\u{009b}31m\u{202e}abc\u{2066} <img> [click](https://example.invalid)\n# Heading";
    a["decisions"][0]["text"] = json!(payload);
    a["decisions"][0]["evidence"]["source_refs"][0]["locator"] =
        json!("/nonexistent-fictional-locator/never-open");
    let path = history_file(dir.path(), &[a]);
    let c = context(&path, None);
    let s = text(&c.state_short());
    assert!(s.contains("Don't cross the north-east path!"));
    for hazard in ['\u{1b}', '\u{009b}', '\u{202e}', '\u{2066}', '<'] {
        assert!(!s.contains(hazard), "unsafe {hazard:?}");
    }
    assert!(!s.contains("[click](") && !s.contains("https://example.invalid"));
    assert_eq!(
        json_reply(&c.state_short())["answer"]["state"]["decisions"][0]["text"],
        payload
    );
    let h = history::load_history(&path, root()).unwrap();
    let report = history::render_report(&h, None).unwrap();
    assert!(
        !report.contains("<img>") && !report.contains('\u{202e}') && !report.contains('\u{1b}')
    );
    assert!(!report.contains("https://example.invalid"));
    for event in pulldown_cmark::Parser::new(&report) {
        assert!(!matches!(
            event,
            pulldown_cmark::Event::Start(
                pulldown_cmark::Tag::Link { .. } | pulldown_cmark::Tag::Image { .. }
            ) | pulldown_cmark::Event::Html(_)
                | pulldown_cmark::Event::InlineHtml(_)
        ));
    }
}

#[test]
fn missing_invalid_and_no_clobber_leave_inputs_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let path = history_file(dir.path(), &[example("001"), example("002")]);
    let before = fs::read(&path).unwrap();
    let dest = dir.path().join("resume.md");
    fs::write(&dest, b"sentinel").unwrap();
    let h = history::load_history(&path, root()).unwrap();
    assert!(history::export_report(&h, None, &dest).is_err());
    assert_eq!(fs::read(&dest).unwrap(), b"sentinel");
    assert_eq!(fs::read(&path).unwrap(), before);
    let missing = dir.path().join("missing");
    let path_s = path.to_str().unwrap();
    let missing_s = missing.to_str().unwrap();
    assert_eq!(
        cli(&[
            "--history",
            path_s,
            "--checkpoint",
            "missing",
            "state",
            "--short"
        ])
        .status
        .code(),
        Some(1)
    );
    assert_eq!(
        cli(&["--history", missing_s, "state", "--short"])
            .status
            .code(),
        Some(1)
    );
    assert_eq!(
        cli(&[
            "--snapshot",
            missing_s,
            "--checkpoint",
            "x",
            "state",
            "--short"
        ])
        .status
        .code(),
        Some(2)
    );
    fs::write(&missing, b"{").unwrap();
    assert_eq!(
        cli(&["--history", missing_s, "state", "--short"])
            .status
            .code(),
        Some(1)
    );
    assert_eq!(fs::read(&missing).unwrap(), b"{");
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(fs::read(&dest).unwrap(), b"sentinel");
}

#[test]
fn absent_default_stays_unknown() {
    let dir = tempfile::tempdir().unwrap();
    // Only copy public rule data; no private directory is created.
    fs::create_dir_all(dir.path().join("rules")).unwrap();
    fn copy(from: &Path, to: &Path) {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let dst = to.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy(&entry.path(), &dst);
            } else {
                fs::copy(entry.path(), dst).unwrap();
            }
        }
    }
    copy(&root().join("rules"), &dir.path().join("rules"));
    let c =
        ExpeditionContext::load(dir.path(), ExpeditionInput::Default { checkpoint: None }).unwrap();
    let short = c.state_short();
    assert_eq!(short.status, Status::Unknown);
    assert_eq!(json_reply(&short)["answer"]["kind"], "state_summary");
    assert!(json_reply(&short)["answer"]["state"].is_null());
    assert!(!dir.path().join("expedition").exists());
}

fn line_containing<'a>(text: &'a str, needle: &str) -> &'a str {
    text.lines()
        .find(|line| line.contains(needle))
        .unwrap_or_else(|| panic!("missing {needle}: {text}"))
}

#[test]
fn displayed_counts_and_physical_context_keep_their_own_evidence() {
    let dir = tempfile::tempdir().unwrap();
    let mut a = example("001");
    a["piles"]["action_deck"]["count"] = json!({"status":"known","value":31});
    a["piles"]["discard"]["evidence"]["basis"] = json!("reported");
    a["players"][0]["inventory"]["items"][0]["evidence"]["basis"] = json!("inferred");
    let base = a["decisions"][0].clone();
    for (id, card, label) in [
        ("decision.fog", "card.f", "Check the fog"),
        ("decision.inventory", "card.i", "Check the lens"),
        ("decision.shared", "card.quest", "Check the quest"),
        ("decision.pile", "card.deck", "Check the deck"),
        ("decision.hand", "card.hand", "Check the hand"),
    ] {
        let mut d = base.clone();
        d["id"] = json!(id);
        d["text"] = json!(label);
        d["card_ids"] = json!([card, card]);
        d["number_refs"] = json!([]);
        a["decisions"].as_array_mut().unwrap().push(d);
    }
    let mut b = a.clone();
    b["snapshot_id"] = json!("snapshot.resume-002");
    b["session_date"] = json!("2040-03-01");
    b["piles"]["action_deck"]["count"] = json!({"status":"known","value":32});
    b["players"][0]["inventory"]["items"][0]["durability"] = json!({"status":"known","value":4});
    let path = history_file(dir.path(), &[a, b]);
    let before = fs::read(&path).unwrap();
    let c = context(&path, None);
    let full = text(&c.state());
    let short = text(&c.state_short());
    let card = text(&c.card("card.deck").unwrap());
    let h = history::load_history(&path, root()).unwrap();
    let report = history::render_report(&h, None).unwrap();
    assert!(line_containing(&full, "action deck · count 32").contains("32 (inferred)"));
    assert!(!line_containing(&full, "discard · count 1").contains("inferred"));
    assert!(line_containing(&short, "action deck 32").contains("32 (inferred)"));
    assert!(line_containing(&card, "action deck (").contains("count 32 (inferred)"));
    assert!(line_containing(&report, "Action deck · cards").contains("count 32 (inferred)"));
    let change = line_containing(&report, "Action deck · knowledge changed");
    assert!(change.contains("31 (inferred)") && change.contains("32 (inferred)"));
    assert!(line_containing(&full, "durability 4").contains("4 (inferred)"));
    assert!(line_containing(&report, "Group group.p").contains("durability 4 (inferred)"));
    assert!(
        line_containing(&report, "Item group group.p · knowledge changed").contains("4 (inferred)")
    );
    for view in [&full, &short, &report] {
        assert!(view.contains("Check the fog"));
        assert!(view.contains("Fog 043 [card.f] · placement place.f · attachment place.a"));
        assert!(view.contains("Amber inventory (inferred)"));
        assert!(view.contains("shared") && view.contains("action deck"));
        assert!(view.contains("Amber hand") && view.contains("holder/location unknown"));
    }
    assert!(
        line_containing(&text(&c.card("card.f").unwrap()), "board Fog")
            .contains("attachment place.a")
    );
    let j = json_reply(&c.state());
    assert_eq!(
        j["answer"]["state"]["piles"]["action_deck"]["count"]["value"],
        32
    );
    let dest = dir.path().join("existing.md");
    fs::write(&dest, b"sentinel").unwrap();
    assert!(history::export_report(&h, None, &dest).is_err());
    assert_eq!(fs::read(&dest).unwrap(), b"sentinel");
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn fog_attachment_and_count_conflicts_remain_uncertain() {
    let dir = tempfile::tempdir().unwrap();
    let mut a = example("001");
    let mut d = a["decisions"][0].clone();
    d["id"] = json!("decision.fog");
    d["card_ids"] = json!(["card.f"]);
    d["text"] = json!("Check the fog");
    a["decisions"].as_array_mut().unwrap().push(d);
    a["board"]["placements"]["items"][2]["attached_to"] =
        json!({"status":"unknown","reason":"Not visible"});
    let path = history_file(dir.path(), &[a.clone()]);
    let c = context(&path, None);
    assert!(
        line_containing(&text(&c.state()), "Check the fog")
            .contains("attachment unknown (Not visible)")
    );
    assert!(text(&c.card("card.f").unwrap()).contains("attachment unknown (Not visible)"));
    let inferred = a["evidence"].clone();
    let mut inferred = inferred;
    inferred["basis"] = json!("inferred");
    let reported = a["evidence"].clone();
    let mut reported = reported;
    reported["basis"] = json!("reported");
    a["board"]["placements"]["items"][2]["attached_to"] = json!({
    "status":"conflicted","reason":"Two sketches","alternatives":[
        {"value":"place.a","evidence":inferred},{"value":"place.b","evidence":reported}
    ]});
    a["piles"]["action_deck"]["count"] = json!({
    "status":"conflicted","reason":"Two counts","alternatives":[
        {"value":30,"evidence":inferred},{"value":31,"evidence":reported}
    ]});
    let other = dir.path().join("conflict");
    history::create_history(&other, &parse(&a), root()).unwrap();
    let c = context(&other, None);
    let full = text(&c.state());
    let count = line_containing(&full, "action deck · count conflicted");
    assert!(
        count.contains("30")
            && count.contains("inferred")
            && count.contains("31")
            && count.contains("reported")
    );
    let fog = line_containing(&full, "Check the fog");
    assert!(
        fog.contains("attachment conflicted") && fog.contains("place.a") && fog.contains("place.b")
    );
    assert!(!fog.contains("attached event"));
    assert!(text(&c.state_short()).contains("attachment conflicted"));
    let h = history::load_history(&other, root()).unwrap();
    assert!(
        line_containing(
            &history::render_report(&h, None).unwrap(),
            "Action deck · cards"
        )
        .contains("conflicted")
    );
}

#[test]
fn partial_empty_hand_never_becomes_complete_empty() {
    let dir = tempfile::tempdir().unwrap();
    let mut a = example("001");
    a["players"][1]["hand"] = json!({"completeness":"partial","items":[]});
    let path = history_file(dir.path(), &[a]);
    let c = context(&path, None);
    assert!(line_containing(&text(&c.state()), "hand partial, none recorded").contains("Cobalt"));
    assert!(
        line_containing(&text(&c.state_short()), "Cobalt · 002").contains("partial, none recorded")
    );
    let h = history::load_history(&path, root()).unwrap();
    assert!(
        line_containing(
            &history::render_report(&h, None).unwrap(),
            "Cobalt [player.q]"
        )
        .contains("partial, nothing recorded")
    );
    let complete = context(&history_file_in_new_dir(dir.path()), None);
    assert!(line_containing(&text(&complete.state()), "hand empty").contains("Cobalt"));
}

fn history_file_in_new_dir(dir: &Path) -> PathBuf {
    let sub = dir.join("complete");
    fs::create_dir(&sub).unwrap();
    history_file(&sub, &[example("001")])
}
