use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};

fn run(root: &Path, args: &[&str], success: bool) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_dmt-cli"))
        .current_dir(root)
        .args(["storage", "--dir", "library"])
        .args(args)
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(if success { 0 } else { 2 }),
        "{args:?}: {out:?}"
    );
    serde_json::from_slice(if success { &out.stdout } else { &out.stderr }).unwrap()
}

#[test]
fn shared_library_round_trip() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path();
    let ok = |args: &[&str]| run(path, args, true);
    let file = path.join("library/workspace.json");
    let csv = include_bytes!("../examples/observations.csv");
    fs::write(path.join("observations.csv"), csv).unwrap();
    fs::write(path.join("other.txt"), "private contents").unwrap();
    fs::write(
        path.join("offer.json"),
        include_bytes!("../examples/observations-offer.json"),
    )
    .unwrap();
    assert_eq!(ok(&["status"])["exists"], false);
    assert!(!path.join("library").exists());
    ok(&[
        "import",
        "observations.csv",
        "other.txt",
        "observations.csv",
    ]);
    ok(&["add-offer", "offer.json"]);
    ok(&["add-offer", "offer.json"]);
    let status = ok(&["status"]);
    assert_eq!(status["profiles"], 2);
    assert_eq!(status["offers"], 1);
    assert_eq!(status["unlisted"], 1);
    assert_eq!(
        status["workspace_bytes"],
        fs::metadata(&file).unwrap().len()
    );
    assert_eq!(status["indexed_bytes"], csv.len() + 16);
    assert!(status.get("path").is_none());
    assert!(!status.to_string().contains("observations"));
    ok(&["backup", "backup.json"]);
    let saved = fs::read_to_string(&file).unwrap();
    assert!(!saved.contains("private contents"));
    run(path, &["backup", "backup.json"], false);
    run(path, &["backup", "library/other.json"], false);
    assert_eq!(ok(&["clean", "unlisted"])["after"]["profiles"], 1);
    assert_eq!(fs::read_to_string(&file).unwrap(), saved);
    ok(&["clean", "unlisted", "--apply"]);
    assert_eq!(ok(&["clean", "profiles", "--apply"])["after"]["offers"], 1);
    assert_eq!(ok(&["clean", "offers", "--apply"])["after"]["offers"], 0);
    assert_eq!(ok(&["restore", "backup.json"])["applied"], false);
    assert_eq!(ok(&["status"])["profiles"], 0);
    ok(&["restore", "backup.json", "--apply"]);
    assert_eq!(fs::read_to_string(&file).unwrap(), saved);
    assert_eq!(fs::read(path.join("observations.csv")).unwrap(), csv);
    assert_eq!(
        fs::read_to_string(path.join("other.txt")).unwrap(),
        "private contents"
    );
}

#[test]
fn failures_preserve_workspace_and_recovery_bytes() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path();
    let file = path.join("library/workspace.json");
    let backup = path.join("new.json");
    fs::write(&backup, r#"{"version":1,"files":[],"offers":[]}"#).unwrap();
    run(path, &["restore", "new.json", "--apply"], true);
    let saved = fs::read(&file).unwrap();
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path.join("library/workspace.lock"))
        .unwrap();
    fs2::FileExt::lock_exclusive(&lock).unwrap();
    run(path, &["import", "new.json"], false);
    drop(lock);
    run(path, &["import", "new.json", "missing"], false);
    let profile =
        json!({"name":"photo.jpg","hash":"a".repeat(64),"bytes":42,"type":"Photo","width":100});
    for bad in [
        json!({"version":2,"files":[],"offers":[]}),
        json!({"files":[profile,profile],"offers":[]}),
        json!({"files":[{"name":"x"}],"offers":[]}),
        json!({"files":[],"offers":[{}]}),
    ] {
        fs::write(path.join("bad.json"), bad.to_string()).unwrap();
        run(path, &["restore", "bad.json", "--apply"], false);
    }
    assert_eq!(fs::read(&file).unwrap(), saved);
    fs::write(&file, b"\xff{broken").unwrap();
    run(path, &["recover", "raw.bin"], true);
    run(path, &["restore", "new.json", "--apply"], false);
    run(
        path,
        &[
            "restore",
            "new.json",
            "--apply",
            "--preserve-invalid",
            "raw.bin",
        ],
        false,
    );
    assert_eq!(fs::read(&file).unwrap(), b"\xff{broken");
    run(
        path,
        &[
            "restore",
            "new.json",
            "--apply",
            "--preserve-invalid",
            "old.bin",
        ],
        true,
    );
    assert_eq!(fs::read(path.join("old.bin")).unwrap(), b"\xff{broken");
    assert_eq!(fs::read(&file).unwrap(), saved);
}
