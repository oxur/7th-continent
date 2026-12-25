//! Exercise the maintenance binary and its output ownership checks.
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

fn source() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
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
    for name in ["AGENTS.md", "README.md"] {
        fs::copy(source().join(name), t.path().join(name)).unwrap();
    }
    copy_tree(&source().join("rules"), &t.path().join("rules"));
    copy_tree(&source().join("docs"), &t.path().join("docs"));
    copy_tree(&source().join("examples"), &t.path().join("examples"));
    fs::create_dir(t.path().join(".local")).unwrap();
    fs::write(t.path().join(".local/sentinel"), b"preserve").unwrap();
    t
}
fn run(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rules-tool"))
        .arg("--root")
        .arg(root)
        .args(args)
        .output()
        .unwrap()
}
fn fail(root: &Path, args: &[&str], diagnostic: &str) {
    let o = run(root, args);
    assert!(!o.status.success(), "{args:?}");
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains(diagnostic), "{args:?}: {err}");
    assert_eq!(fs::read(root.join(".local/sentinel")).unwrap(), b"preserve");
}
#[test]
fn help_and_usage() {
    let t = fixture();
    for args in [
        &["--help"][..],
        &["build", "--help"],
        &["compare", "--help"],
    ] {
        let o = run(t.path(), args);
        assert!(o.status.success());
        assert!(String::from_utf8_lossy(&o.stdout).contains("Usage:"));
    }
    for args in [&["build"][..], &["compare", "--left", "x"], &["unknown"]] {
        assert_eq!(run(t.path(), args).status.code(), Some(2));
    }
}
#[test]
fn public_and_invalid_modes() {
    let t = fixture();
    let o = run(t.path(), &["validate"]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(String::from_utf8_lossy(&o.stdout).contains("PublicOnly"));
    fs::create_dir(t.path().join(".local/rulebook")).unwrap();
    fail(t.path(), &["validate"], "manifest.json");
}
#[test]
fn output_and_input_refusals_preserve_files() {
    let t = fixture();
    let root = t.path();
    let wrong = root.join("wrong.pdf");
    fs::write(&wrong, b"wrong source").unwrap();
    let wrong_s = wrong.to_str().unwrap();
    fail(root, &["build", "--pdf", "missing.pdf"], "missing.pdf");
    fail(root, &["build", "--pdf", wrong_s], "SHA-256");
    fs::create_dir(root.join(".local/rulebook")).unwrap();
    let marker = root.join(".local/rulebook/marker");
    fs::write(&marker, b"existing").unwrap();
    fail(root, &["build", "--pdf", wrong_s], "already exists");
    fail(
        root,
        &["build", "--pdf", wrong_s, "--output", "../outside"],
        "direct child",
    );
    fail(
        root,
        &["build", "--pdf", wrong_s, "--output", ".local/../outside"],
        "direct child",
    );
    assert_eq!(fs::read(marker).unwrap(), b"existing");
    assert_eq!(fs::read(wrong).unwrap(), b"wrong source");
    assert!(!root.join(".local/new").exists());
}
#[cfg(unix)]
#[test]
fn symlinks_are_never_followed() {
    use std::os::unix::fs::symlink;
    let t = fixture();
    let root = t.path();
    let dest: PathBuf = root.join(".local/dangling");
    symlink(root.join("absent"), &dest).unwrap();
    fail(
        root,
        &["build", "--pdf", "missing", "--output", ".local/dangling"],
        "already exists",
    );
    assert!(fs::symlink_metadata(dest).unwrap().file_type().is_symlink());
    fs::rename(root.join(".local"), root.join("owned-local")).unwrap();
    symlink(root.join("owned-local"), root.join(".local")).unwrap();
    let o = run(root, &["build", "--pdf", "missing"]);
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("real directory"));
    assert_eq!(
        fs::read(root.join("owned-local/sentinel")).unwrap(),
        b"preserve"
    );
}
