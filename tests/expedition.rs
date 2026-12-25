//! Exercise the real read-only snapshot API and maintenance command.
use serde_json::{Value, json};
use seventh_rules::expedition::{
    ExpeditionError, SnapshotData, load_snapshot, parse_snapshot, validate_snapshot,
};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}
fn example(name: &str) -> PathBuf {
    root().join(format!("examples/expedition/{name}.json"))
}
fn bytes(name: &str) -> Vec<u8> {
    fs::read(example(name)).unwrap()
}
fn fixture(name: &str) -> Value {
    serde_json::from_slice(&bytes(name)).unwrap()
}
fn parse(v: &Value) -> Result<seventh_rules::expedition::Snapshot, ExpeditionError> {
    parse_snapshot(&serde_json::to_vec(v).unwrap(), root())
}
fn known(value: Value) -> Value {
    json!({"status":"known","value":value})
}
fn unknown() -> Value {
    json!({"status":"unknown","reason":"Outside the sketch"})
}
fn conflict(a: Value, b: Value, e: Value) -> Value {
    json!({"status":"conflicted","reason":"Notes disagree","alternatives":[
        {"value":a,"evidence":e},{"value":b,"evidence":e}]})
}

#[test]
fn examples_round_trip_without_writes() {
    for name in ["complete", "partial"] {
        let path = example(name);
        let before = fs::read(&path).unwrap();
        let snap = load_snapshot(&path, root()).unwrap();
        let s = snap.summary();
        assert_eq!(
            (
                s.sources,
                s.cards,
                s.placements,
                s.connections,
                s.figures,
                s.players,
                s.item_groups,
                s.decisions
            ),
            (1, 14, 5, 1, 2, 2, 2, 2)
        );
        if name == "complete" {
            assert_eq!(
                (
                    s.unknown_values,
                    s.conflicted_values,
                    s.partial_sets,
                    s.unknown_sets
                ),
                (0, 0, 0, 0)
            );
        } else {
            assert_eq!(
                (
                    s.unknown_values,
                    s.conflicted_values,
                    s.partial_sets,
                    s.unknown_sets
                ),
                (3, 1, 3, 1)
            );
        }
        let encoded = serde_json::to_vec(&snap).unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&encoded).unwrap(),
            serde_json::from_slice::<Value>(&before).unwrap()
        );
        let again = parse_snapshot(&encoded, root()).unwrap();
        assert_eq!(snap.data(), again.data());
        assert_eq!(validate_snapshot(snap.data(), root()).unwrap(), *s);
        assert_eq!(fs::read(path).unwrap(), before);
        let debug = format!("{snap:?}");
        assert!(
            !debug.contains("Amber") && !debug.contains("source.demo") && !debug.contains("sketch")
        );
    }
}

#[test]
fn wire_schema_rejects_malformed_and_ambiguous_fields() {
    let base = bytes("complete");
    let text = String::from_utf8(base).unwrap();
    for bad in [
        "{".to_owned(),
        text.replacen(
            "\"schema_version\": 1",
            "\"schema_version\": 1, \"schema_version\": 1",
            1,
        ),
        text.replacen("\"sha256\": null", "\"sha256\": null, \"sha256\": null", 1),
        text.replacen("\"sha256\": null", "\"extra\": null", 1),
        text.replacen("\"sha256\": null", "", 1),
    ] {
        assert!(matches!(
            parse_snapshot(bad.as_bytes(), root()),
            Err(ExpeditionError::Json { .. })
        ));
    }
    for case in 0..13 {
        let mut v = fixture("complete");
        match case {
            0 => {
                v.as_object_mut().unwrap().remove("checkpoint");
            }
            1 => v["extra"] = json!(1),
            2 => v["schema_version"] = json!(true),
            3 => v["board"]["placements"]["items"][0]["position"]["value"]["x"] = json!(false),
            4 => v["piles"]["past"]["count"]["value"] = json!(true),
            5 => v["players"][0]["inventory"]["items"][0]["durability"]["value"] = json!(false),
            6 => v["cards"][0]["printed_number"]["value"] = json!(41),
            7 => v["checkpoint"]["unexpected"] = json!(1),
            8 => v["checkpoint"] = json!({"status":"unknown","reason":"x","value":"photo"}),
            9 => v["sources"][0]["sha256"] = json!(3),
            10 => v["board"]["placements"]["items"][0]["position"]["value"]["z"] = json!(0),
            11 => v["piles"]
                .as_object_mut()
                .unwrap()
                .remove("past")
                .map(|_| ())
                .unwrap(),
            12 => {
                v["sources"][0].as_object_mut().unwrap().remove("sha256");
            }
            _ => unreachable!(),
        }
        assert!(
            matches!(parse(&v), Err(ExpeditionError::Json { .. })),
            "case {case}"
        );
    }
}

#[test]
fn invalid_scalars_and_knowledge_are_rejected() {
    for case in 0..22 {
        let mut v = fixture("complete");
        let e = v["evidence"].clone();
        match case {
            0 => v["schema_version"] = json!(2),
            1 => v["snapshot_id"] = json!("bad/id"),
            2 => v["cards"][0]["id"] = json!("Upper"),
            3 => v["cards"][0]["id"] = json!("a".repeat(65)),
            4 => v["session_date"] = json!("2041-02-29"),
            5 => v["session_date"] = json!("0000-01-01"),
            6 => v["session_date"] = json!("2040-13-01"),
            7 => v["cards"][0]["printed_number"] = known(json!("41")),
            8 => v["cards"][0]["printed_number"] = known(json!("０４１")),
            9 => v["cards"][0]["title"] = known(json!("  ")),
            10 => v["sources"][0]["sha256"] = json!("A".repeat(64)),
            11 => v["sources"][0]["label"] = json!(""),
            12 => v["checkpoint"] = json!({"status":"unknown","reason":" "}),
            13 => v["checkpoint"] = json!({"status":"not_applicable","reason":"none"}),
            14 => v["checkpoint"] = json!({"status":"conflicted","reason":"x","alternatives":[]}),
            15 => v["checkpoint"] = conflict(json!("photo"),json!("photo"),e),
            16 => v["checkpoint"] = conflict(json!("photo"),json!("other"),json!({"basis":"observed","source_refs":[],"rule_ids":[],"note":""})),
            17 => v["checkpoint"] = conflict(json!("photo"),json!("other"),e).as_object().map(|_| json!({"status":"conflicted","reason":"","alternatives":[{"value":"photo","evidence":v["evidence"]},{"value":"other","evidence":v["evidence"]}]})).unwrap(),
            18 => v["players"][0]["character_card"] = json!({"status":"not_applicable","reason":"none"}),
            19 => v["board"]["placements"]["items"][0]["position"] = json!({"status":"not_applicable","reason":"none"}),
            20 => v["piles"]["past"]["count"] = json!({"status":"not_applicable","reason":"none"}),
            21 => v["players"][0]["inventory"]["items"][0]["durability"] = known(json!(7)),
            _ => unreachable!(),
        }
        assert!(
            matches!(parse(&v), Err(ExpeditionError::Invalid { .. })),
            "case {case}"
        );
    }
}

#[test]
fn structural_mutations_are_rejected() {
    for case in 0..24 {
        let mut v = fixture("complete");
        match case {
            0 => v["cards"][1]["id"] = v["cards"][0]["id"].clone(),
            1 => v["sources"][0]["id"] = v["cards"][0]["id"].clone(),
            2 => v["evidence"]["source_refs"][0]["source_id"] = json!("source.missing"),
            3 => v["evidence"]["source_refs"][0]["locator"] = json!(" "),
            4 => v["evidence"]["rule_ids"] = json!(["rule.missing"]),
            5 => v["decisions"][0]["card_ids"] = json!(["place.a"]),
            6 => v["board"]["placements"]["items"][0]["card_id"] = json!("player.p"),
            7 => v["board"]["placements"]["items"][0]["card_id"] = json!("card.p"),
            8 => {
                v["board"]["placements"]["items"][1]["position"] =
                    v["board"]["placements"]["items"][0]["position"].clone()
            }
            9 => v["board"]["placements"]["items"][2]["attached_to"] = known(json!("place.f")),
            10 => v["board"]["placements"]["items"][0]["attached_to"] = unknown(),
            11 => v["board"]["figures"]["items"][0]["terrain_id"] = known(json!("place.f")),
            12 => v["board"]["figures"]["items"][1]["player_id"] = json!("player.p"),
            13 => {
                let mut edge = v["board"]["connections"]["items"][0].clone();
                edge["id"] = json!("edge.ba");
                edge["from"] = json!("place.b");
                edge["to"] = json!("place.a");
                v["board"]["connections"]["items"]
                    .as_array_mut()
                    .unwrap()
                    .push(edge);
            }
            14 => v["board"]["connections"]["items"][0]["to"] = json!("place.a"),
            15 => v["players"][0]["hand"]["items"] = json!(["card.p"]),
            16 => v["shared"]["cards"]["items"] = json!(["card.i"]),
            17 => v["players"][0]["inventory"]["items"][0]["top_card"] = known(json!("card.j")),
            18 => v["players"][0]["inventory"]["items"][0]["cards"]["items"] = json!([]),
            19 => v["piles"]["discard"]["count"] = known(json!(2)),
            20 => v["piles"]["discard"]["cards"]["completeness"] = json!("unknown"),
            21 => {
                v["piles"]["discard"]["cards"]["completeness"] = json!("partial");
                v["piles"]["discard"]["count"] = known(json!(0));
            }
            22 => v["decisions"][0]["number_refs"][0]["number"] = json!("7"),
            23 => {
                v["board"]["figures"]["items"][0]["terrain_id"] =
                    conflict(json!("place.a"), json!("place.f"), v["evidence"].clone())
            }
            _ => unreachable!(),
        }
        assert!(
            matches!(parse(&v), Err(ExpeditionError::Invalid { .. })),
            "case {case}"
        );
    }
}

#[test]
fn uncertain_values_are_validated_without_asserting_them() {
    let mut v = fixture("partial");
    let e = v["evidence"].clone();
    // Both candidate positions coincide with asserted placements. Neither is asserted.
    v["board"]["placements"]["items"][4]["position"] =
        conflict(json!({"x":0,"y":0}), json!({"x":1,"y":0}), e.clone());
    v["players"][0]["character_card"] = conflict(json!("card.p"), json!("card.q"), e.clone());
    v["piles"]["discard"]["count"] = conflict(json!(0), json!(3), e.clone());
    v["players"][0]["inventory"]["items"][0]["top_card"] =
        conflict(json!("card.i"), json!("card.j"), e);
    let snap = parse(&v).unwrap();
    assert_eq!(snap.summary().conflicted_values, 5);
    assert_eq!(snap.summary().unknown_sets, 1);
    // Empty partial observations and complete observed emptiness remain distinct.
    v["players"][0]["hand"] = json!({"completeness":"partial","items":[]});
    assert!(parse(&v).is_ok());
    // The same printed number is allowed on separate physical identities.
    assert_eq!(
        v["cards"][7]["printed_number"],
        v["cards"][8]["printed_number"]
    );
}

#[test]
fn metadata_is_never_opened_and_errors_do_not_dump_values() {
    let tmp = tempfile::tempdir().unwrap();
    let sentinel = tmp.path().join("sentinel");
    fs::write(&sentinel, b"unchanged").unwrap();
    let mut v = fixture("complete");
    v["sources"][0]["label"] = json!(sentinel.join("not-a-file").display().to_string());
    v["evidence"]["source_refs"][0]["locator"] =
        json!(tmp.path().join("missing").display().to_string());
    let path = tmp.path().join("snapshot.json");
    let original = serde_json::to_vec(&v).unwrap();
    fs::write(&path, &original).unwrap();
    let snap = load_snapshot(&path, root()).unwrap();
    assert!(!format!("{snap:?}").contains("sentinel"));
    assert_eq!(fs::read(&path).unwrap(), original);
    assert_eq!(fs::read(&sentinel).unwrap(), b"unchanged");
    v["checkpoint"] = json!({"status":"private-secret"});
    let error = parse(&v).unwrap_err();
    assert!(!format!("{error:?}").contains("private-secret"));
    let err = error.to_string();
    assert!(!err.contains("private-secret"));
    assert!(err.contains("line") && err.contains("column"));
    assert!(matches!(
        load_snapshot(&tmp.path().join("absent"), root()),
        Err(ExpeditionError::Io { .. })
    ));
    assert!(matches!(
        parse_snapshot(&original, &tmp.path().join("absent")),
        Err(ExpeditionError::Rules { .. })
    ));
}

#[test]
fn cli_uses_explicit_root_from_another_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("input.json");
    let original = bytes("partial");
    fs::write(&path, &original).unwrap();
    let run = |snapshot: &Path| {
        Command::new(env!("CARGO_BIN_EXE_rules-tool"))
            .current_dir(tmp.path())
            .arg("--root")
            .arg(root())
            .args(["validate-snapshot", "--snapshot"])
            .arg(snapshot)
            .output()
            .unwrap()
    };
    let o = run(&path);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let out = String::from_utf8(o.stdout).unwrap();
    assert!(out.contains("conflicted_values: 1") && out.contains("unknown_sets: 1"));
    for private in ["Amber", "source.demo", "card.a", "sketch", "007"] {
        assert!(!out.contains(private));
    }
    assert_eq!(fs::read(&path).unwrap(), original);
    fs::write(&path, b"{invalid").unwrap();
    let o = run(&path);
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("snapshot JSON"));
    assert_eq!(fs::read(&path).unwrap(), b"{invalid");
    assert!(!run(&tmp.path().join("absent")).status.success());
    let o = Command::new(env!("CARGO_BIN_EXE_rules-tool"))
        .arg("validate-snapshot")
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(2));
    assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 1);
}

#[test]
fn passive_data_cannot_bypass_validation() {
    let mut data: SnapshotData = serde_json::from_slice(&bytes("complete")).unwrap();
    data.session_date = "1900-02-29".into();
    assert!(matches!(
        validate_snapshot(&data, root()),
        Err(ExpeditionError::Invalid { .. })
    ));
    data.session_date = "2000-02-29".into();
    assert!(validate_snapshot(&data, root()).is_ok());
}

#[test]
fn alternatives_obey_domains_without_asserting_cross_record_relations() {
    for case in 0..4 {
        let mut v = fixture("complete");
        let e = v["evidence"].clone();
        match case {
            0 => v["cards"][0]["printed_number"] = conflict(json!("041"), json!("4"), e),
            1 => {
                v["players"][0]["inventory"]["items"][0]["durability"] =
                    conflict(json!(0), json!(7), e)
            }
            2 => v["players"][0]["character_card"] = conflict(json!("card.p"), json!("place.a"), e),
            3 => {
                v["board"]["placements"]["items"][2]["attached_to"] =
                    conflict(json!("place.a"), json!("place.f"), e)
            }
            _ => unreachable!(),
        }
        assert!(
            matches!(parse(&v), Err(ExpeditionError::Invalid { .. })),
            "case {case}"
        );
    }
    let mut v = fixture("complete");
    v["board"]["connections"] = json!({"completeness":"unknown","items":[]});
    v["board"]["figures"] = json!({"completeness":"partial","items":[]});
    let snap = parse(&v).unwrap();
    assert_eq!((snap.summary().connections, snap.summary().figures), (0, 0));
    assert_eq!(
        (snap.summary().unknown_sets, snap.summary().partial_sets),
        (1, 1)
    );
}
