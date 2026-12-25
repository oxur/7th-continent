//! Integration checks for public and private checkout validation.
use serde_json::{Value, json};
use seventh_rules::{EditionMode, ValidationError, validate_checkout};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

fn source() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let dest = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &dest);
        } else {
            fs::copy(entry.path(), dest).unwrap();
        }
    }
}
fn public() -> TempDir {
    let temp = tempfile::tempdir().unwrap();
    for name in ["README.md", "AGENTS.md"] {
        fs::copy(source().join(name), temp.path().join(name)).unwrap();
    }
    copy_tree(&source().join("rules"), &temp.path().join("rules"));
    copy_tree(&source().join("docs"), &temp.path().join("docs"));
    copy_tree(&source().join("examples"), &temp.path().join("examples"));
    fs::write(temp.path().join("sentinel"), b"preserve").unwrap();
    validate_checkout(temp.path()).unwrap();
    temp
}
fn write_json(path: &Path, v: &Value) {
    fs::write(path, serde_json::to_vec_pretty(v).unwrap()).unwrap();
}
fn mutate(root: &Path, file: &str, f: impl FnOnce(&mut Value)) {
    let path = root.join("rules/data").join(file);
    let mut v = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    f(&mut v);
    write_json(&path, &v);
}
fn assert_sentinel(root: &Path) {
    assert_eq!(fs::read(root.join("sentinel")).unwrap(), b"preserve");
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn put(path: &Path, bytes: &[u8]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}
fn files(dir: &Path, base: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let p = entry.unwrap().path();
        if p.is_dir() {
            files(&p, base, out);
        } else {
            out.push(p.strip_prefix(base).unwrap().to_owned());
        }
    }
}
fn populated(root: &Path) {
    let dir = root.join(".local/rulebook");
    // A valid, synthetic one-pixel PNG, with no rulebook material.
    let png: &[u8] = &[
        137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 2,
        0, 0, 0, 144, 119, 83, 222, 0, 0, 0, 12, 73, 68, 65, 84, 120, 156, 99, 96, 96, 96, 0, 0, 0,
        4, 0, 1, 246, 23, 56, 85, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
    ];
    for name in ["README.md", "topics.md", "icons.md", "examples.md"] {
        put(&dir.join(name), b"# Synthetic\n");
    }
    for n in 1..=24 {
        put(
            &dir.join(format!("pages/page-{n:02}.md")),
            b"# Page\n\n![page](page-01.png)\n",
        );
        put(&dir.join(format!("pages/page-{n:02}.png")), png);
    }
    let crops: Value =
        serde_json::from_slice(&fs::read(root.join("rules/data/crops.json")).unwrap()).unwrap();
    for c in crops["crops"].as_array().unwrap() {
        put(
            &dir.join(format!("crops/{}.png", c["id"].as_str().unwrap())),
            png,
        );
    }
    let inputs: Vec<_> = ["actions", "crops", "icons", "odds", "sources", "topics"]
        .iter()
        .map(|n| {
            let path = format!("rules/data/{n}.json");
            json!({"sha256":hash(&fs::read(root.join(&path)).unwrap()),"path":path})
        })
        .collect();
    let mut paths = Vec::new();
    files(&dir, &dir, &mut paths);
    paths.sort();
    let entries: Vec<_> = paths
        .iter()
        .map(|p| {
            json!({"path":p.to_str().unwrap(),
        "sha256":hash(&fs::read(dir.join(p)).unwrap())})
        })
        .collect();
    write_json(
        &dir.join("manifest.json"),
        &json!({"schema_version":1,"source_id":"rulebook-en-2017",
        "source_sha256":"4f7f252f3b13e221c2172daef4f4c3228ec80a68dd751875b499852b86c3fd36",
        "page_count":24,"inputs":inputs,"files":entries}),
    );
    validate_checkout(root).unwrap();
}

#[test]
fn actual_checkout() {
    let s = validate_checkout(source()).unwrap();
    println!("actual checkout: {s:?}");
    assert_eq!((s.topics, s.icons, s.actions, s.crops), (7, 36, 21, 63));
    assert_eq!(
        s.edition,
        if source().join(".local/rulebook").exists() {
            EditionMode::ValidatedLocal
        } else {
            EditionMode::PublicOnly
        }
    );
}
#[test]
fn printed_odds_oracle() {
    let v: Value =
        serde_json::from_slice(&fs::read(source().join("rules/data/odds.json")).unwrap()).unwrap();
    let expected = json!([
        [55, 88, 97, 99, 99, 99],
        [6, 45, 75, 90, 97, 99],
        [2, 14, 39, 65, 82, 91],
        [null, 2, 14, 34, 55, 72],
        [null, null, 3, 12, 27, 45],
        [null, null, 1, 4, 11, 22],
        [null, null, null, 1, 3, 9]
    ]);
    assert_eq!(v["percentages"], expected);
}
#[test]
fn public_fixture() {
    let t = public();
    let s = validate_checkout(t.path()).unwrap();
    assert_eq!(s.edition, EditionMode::PublicOnly);
    assert_sentinel(t.path());
}
#[test]
fn rejects_data_mutations() {
    for case in 0..11 {
        let t = public();
        let root = t.path();
        match case {
            0 => mutate(root, "topics.json", |v| v["schema_version"] = json!(2)),
            1 => mutate(root, "icons.json", |v| {
                v["records"][1]["id"] = v["records"][0]["id"].clone()
            }),
            2 => mutate(root, "topics.json", |v| {
                v["records"][0]["source_refs"][0]
                    .as_object_mut()
                    .unwrap()
                    .remove("printed_page");
            }),
            3 => mutate(root, "actions.json", |v| {
                v["records"][0]["rule_ids"] = json!(["rule.missing"])
            }),
            4 => mutate(root, "icons.json", |v| {
                v["records"][0]["source_refs"][0]["pdf_page"] = json!(25)
            }),
            5 => mutate(root, "topics.json", |v| {
                v["records"][0]["path"] = json!("../README.md")
            }),
            6 => mutate(root, "crops.json", |v| {
                v["crops"][0]["bounds"] = json!([0.8, 0.2, 0.1, 0.3])
            }),
            7 => mutate(root, "crops.json", |v| {
                v["crops"].as_array_mut().unwrap().pop();
            }),
            8 => mutate(root, "odds.json", |v| v["percentages"][0][0] = json!("55")),
            9 => mutate(root, "odds.json", |v| v["percentages"][0][0] = json!(101)),
            10 => mutate(root, "odds.json", |v| v["percentages"][0] = json!([55])),
            _ => unreachable!(),
        }
        let err = validate_checkout(root).unwrap_err();
        if matches!(case, 2 | 8 | 10) {
            assert!(matches!(err, ValidationError::Json { .. }), "{case}: {err}");
        } else {
            assert!(
                matches!(err, ValidationError::Invalid { .. }),
                "{case}: {err}"
            );
        }
        assert_sentinel(root);
    }
}
#[test]
fn rejects_duplicate_json_key() {
    let t = public();
    let p = t.path().join("rules/data/topics.json");
    let s = fs::read_to_string(&p).unwrap().replacen(
        "\"schema_version\": 1",
        "\"schema_version\": 1, \"schema_version\": 1",
        1,
    );
    fs::write(p, s).unwrap();
    assert!(matches!(
        validate_checkout(t.path()),
        Err(ValidationError::Json { .. })
    ));
    assert_sentinel(t.path());
}
#[test]
fn rejects_bad_links() {
    for text in [
        "[bad][ref]\n\n[ref]: missing.md\n",
        "![bad](missing.png)",
        "![bad][image]\n\n[image]: missing.png\n",
        "[bad][heading]\n\n[heading]: rules/README.md#absent\n",
        "[bad](rules/README.md#absent)",
        "[bad](../outside.md)",
    ] {
        let t = public();
        fs::write(t.path().join("README.md"), text).unwrap();
        assert!(matches!(
            validate_checkout(t.path()),
            Err(ValidationError::Link { .. })
        ));
        assert_sentinel(t.path());
    }
}
#[test]
fn fenced_text_is_not_a_link() {
    let t = public();
    fs::write(
        t.path().join("README.md"),
        "```text\n[bad](missing.md)\n```\n\n[ok][ref]\n\n[ref]: rules/README.md\n",
    )
    .unwrap();
    validate_checkout(t.path()).unwrap();
    assert_sentinel(t.path());
}
#[test]
fn populated_fixture() {
    let t = public();
    populated(t.path());
    assert_eq!(
        validate_checkout(t.path()).unwrap().edition,
        EditionMode::ValidatedLocal
    );
    assert_sentinel(t.path());
}
#[test]
fn rejects_damaged_editions() {
    for case in 0..6 {
        let t = public();
        populated(t.path());
        let d = t.path().join(".local/rulebook");
        match case {
            0 => fs::remove_file(d.join("pages/page-03.png")).unwrap(),
            1 => fs::write(d.join("pages/page-03.md"), b"corrupt").unwrap(),
            2 => {
                mutate(t.path(), "topics.json", |v| {
                    v["records"][0]["title"] = json!("Changed")
                });
            }
            3 => {
                let p = d.join("manifest.json");
                let mut v: Value = serde_json::from_slice(&fs::read(&p).unwrap()).unwrap();
                v["files"][0]["sha256"] = json!("0".repeat(64));
                write_json(&p, &v);
            }
            4 => {
                let bad = d.join("pages/page-03.png");
                fs::write(&bad, b"not a PNG").unwrap();
                let manifest = d.join("manifest.json");
                let mut v: Value = serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
                let entry = v["files"]
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|e| e["path"] == "pages/page-03.png")
                    .unwrap();
                entry["sha256"] = json!(hash(&fs::read(bad).unwrap()));
                write_json(&manifest, &v);
            }
            5 => {
                let manifest = d.join("manifest.json");
                let mut v: Value = serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
                v["files"].as_array_mut().unwrap().pop();
                write_json(&manifest, &v);
            }
            _ => unreachable!(),
        }
        let err = validate_checkout(t.path()).unwrap_err();
        assert!(
            matches!(err, ValidationError::Edition { .. }),
            "{case}: {err}"
        );
        assert_sentinel(t.path());
    }
}

#[test]
fn shared_policy_resolves_review_findings() {
    for page in 0..6 {
        let t = public();
        mutate(t.path(), "crops.json", |v| {
            let i = v["crops"]
                .as_array()
                .unwrap()
                .iter()
                .position(|c| c["kind"] == "example")
                .unwrap()
                + page;
            v["crops"][i]["page"] = json!(1);
        });
        let e = validate_checkout(t.path()).unwrap_err();
        assert!(matches!(e, ValidationError::Invalid { .. }), "{e}");
        let e = seventh_rules::build_edition(
            t.path(),
            Path::new("missing.pdf"),
            Path::new(".local/new"),
        )
        .unwrap_err();
        assert!(matches!(e, ValidationError::Invalid { .. }), "{e}");
        assert_sentinel(t.path());
    }
    for case in 0..5 {
        let t = public();
        match case {
            0 => mutate(t.path(), "odds.json", |v| {
                v["percentages"][3][0] = json!(0);
            }),
            1 => mutate(t.path(), "odds.json", |v| {
                v["percentages"][3][0] = json!(2);
                v["percentages"][3][1] = serde_json::Value::Null;
            }),
            2 => mutate(t.path(), "odds.json", |v| {
                v["drawn_cards"][0] = json!(true);
            }),
            3 => mutate(t.path(), "topics.json", |v| {
                v["records"][0]["source_refs"][0]["printed_page"] = json!(true);
            }),
            4 => mutate(t.path(), "crops.json", |v| {
                v["crops"][0]["page"] = json!(false);
            }),
            _ => unreachable!(),
        }
        let e = validate_checkout(t.path()).unwrap_err();
        assert!(
            matches!(
                e,
                ValidationError::Invalid { .. } | ValidationError::Json { .. }
            ),
            "{case}: {e}"
        );
        let e = seventh_rules::build_edition(
            t.path(),
            Path::new("missing.pdf"),
            Path::new(".local/new"),
        )
        .unwrap_err();
        assert!(
            matches!(
                e,
                ValidationError::Invalid { .. } | ValidationError::Json { .. }
            ),
            "{case}: {e}"
        );
        assert_sentinel(t.path());
    }
    let t = public();
    mutate(t.path(), "icons.json", |v| {
        v["records"][0]["conditions"] = json!([]);
        v["records"][0]["confusions"] = json!([]);
        v["records"][0]["related_ids"] =
            json!(["icon.cost", "action.move", "odds.printed-initial-skills"]);
    });
    mutate(t.path(), "topics.json", |v| {
        v["records"][0]["related_ids"] = json!(["icon.cost"]);
    });
    validate_checkout(t.path()).unwrap();
    let e =
        seventh_rules::build_edition(t.path(), Path::new("missing.pdf"), Path::new(".local/new"))
            .unwrap_err();
    assert!(matches!(e, ValidationError::Io { .. }), "{e}");
    assert_sentinel(t.path());
}

#[test]
fn compares_relocated_editions_without_link_repair() {
    let t = public();
    populated(t.path());
    let left = t.path().join(".local/rulebook");
    let right = t.path().join("relocated");
    copy_tree(&left, &right);
    assert_eq!(
        seventh_rules::compare_editions(t.path(), &left, &right).unwrap(),
        116
    );
    let manifest = right.join("manifest.json");
    let mut m: Value = serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
    let file = right.join("README.md");
    fs::write(&file, b"# Different synthetic content\n").unwrap();
    let entry = m["files"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|e| e["path"] == "README.md")
        .unwrap();
    entry["sha256"] = json!(hash(&fs::read(file).unwrap()));
    write_json(&manifest, &m);
    assert!(seventh_rules::compare_editions(t.path(), &left, &right).is_err());
    assert_sentinel(t.path());
}
