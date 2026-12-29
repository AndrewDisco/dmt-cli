use serde_json::{Value, json};
use std::{fs, process::Command};

#[test]
fn network_writes_preview_offline_and_reject_local_records() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("reviewed.json");
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_dmt-cli"))
            // An invalid endpoint makes accidental network calls fail the test.
            .env("IPTO_NETWORK_ENV", "offline")
            .arg("network")
            .args(args)
            .output()
            .unwrap()
    };
    let name = path.to_str().unwrap();
    let listing = json!({"name":"RLPack rollouts","kind":"dataset","modality":"trajectories","volume":"3","volume_unit":"steps"});
    fs::write(&path, listing.to_string()).unwrap();
    let result = run(&["draft", name]);
    assert!(result.status.success());
    let preview: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(preview["preview"], listing);
    assert_eq!(preview["sent"], false);
    let id = "12e99e93-9dfd-4573-81de-eebda12aa8ea";
    fs::write(&path, r#"{"note":"Available","price":5}"#).unwrap();
    assert!(run(&["respond", id, name]).status.success());
    assert!(
        run(&["submit", id, "--updated-at", "2026-12-29T00:00:00Z"])
            .status
            .success()
    );
    fs::write(&path, r#"{"hash":"private-fingerprint"}"#).unwrap();
    for args in [
        vec!["draft", name, "--confirm"],
        vec!["respond", id, name, "--confirm"],
    ] {
        let result = run(&args);
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
        let message = String::from_utf8(result.stderr).unwrap();
        assert!(message.contains("Only supplier metadata"));
        assert!(!message.contains("private-fingerprint"));
    }
}
