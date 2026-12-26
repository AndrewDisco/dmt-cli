use dmt_cli::{assess, draft, offer, verify};
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};

fn listing() -> Value {
    serde_json::from_str(include_str!("../examples/observations-offer.json")).unwrap()
}

#[test]
fn matches_desktop_export() {
    let p = assess(include_bytes!("../examples/observations.csv"), true).unwrap();
    assert_eq!(p["scores"], json!([91.7, 75.0, 100.0]));
    assert_eq!(p["missing"], 1);
    assert_eq!(p["duplicates"], 1);
    let mut meta: Value = serde_json::from_str(include_str!("../examples/metadata.json")).unwrap();
    meta["name"] = json!("private.txt");
    meta["hash"] = json!("ignored");
    assert_eq!(draft(&p, &meta).unwrap(), listing());
}

#[test]
fn detects_changed_stats_and_bytes() {
    let mut o = listing();
    let path = Path::new("examples/observations.csv");
    assert_eq!(verify(path, &o).unwrap()["matches"], true);
    o["score"] = json!(90);
    assert_eq!(verify(path, &o).unwrap()["reason"], "statistics");
    assert_eq!(
        verify(Path::new("examples/metadata.json"), &o).unwrap()["reason"],
        "fingerprint"
    );
}

#[test]
fn quoted_records_with_bom_crlf_and_ragged_rows() {
    let p = assess(
        b"\xef\xbb\xbfid,note\r\n1,\"hi,\r\n\"\"there\"\"\"\r\n\r\n2\r\n3,x,y",
        true,
    )
    .unwrap();
    assert_eq!(p["count"], 3);
    assert_eq!(p["irregular"], 2);
    assert_eq!(p["missing"], 1);
    assert_eq!(p["score"], 72);
    assert!(!p.to_string().contains("there"));
}

#[test]
fn rejects_invalid_csv() {
    for s in ["", "a,a\n1,2", "a,b", "a,b\n1,\"bad", "a,b\n1,\0"] {
        assert!(assess(s.as_bytes(), true).is_err());
    }
    assert!(assess(&[0xff], true).is_err());
}

#[test]
fn offer_constraints() {
    for (field, value) in [
        ("usdCents", json!(0)),
        ("license", json!("free")),
        ("score", json!(null)),
        ("terms", json!("😀".repeat(401))),
        ("columns", json!(257)),
        ("version", json!(2)),
    ] {
        let mut o = listing();
        o[field] = value;
        assert!(offer(&o).is_err());
    }
    let p = assess(b"hello", false).unwrap();
    let mut o = draft(&p, &listing()).unwrap();
    assert!(o["count"].is_null());
    o.as_object_mut().unwrap().remove("count");
    assert!(offer(&o).is_err());
}

#[test]
fn cli_exit_codes() {
    for (file, code) in [
        ("examples/observations.csv", 0),
        ("examples/metadata.json", 1),
        ("examples/no-file", 2),
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_dmt-cli"))
            .args(["verify", "examples/observations-offer.json", file])
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(code));
        let line = if code == 2 {
            &result.stderr
        } else {
            &result.stdout
        };
        assert!(serde_json::from_slice::<Value>(line).is_ok());
    }
}

#[test]
fn renamed_delivery_matches_until_edited() {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("renamed-delivery");
    let mut bytes = include_bytes!("../examples/observations.csv").to_vec();
    for (code, expected) in [
        (0, json!({"matches":true,"reason":"match"})),
        (1, json!({"matches":false,"reason":"fingerprint"})),
    ] {
        fs::write(&path, &bytes).unwrap();
        assert_eq!(verify(&path, &listing()).unwrap(), expected);
        let result = Command::new(env!("CARGO_BIN_EXE_dmt-cli"))
            .args(["verify", "examples/observations-offer.json"])
            .arg(&path)
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(code));
        assert_eq!(
            serde_json::from_slice::<Value>(&result.stdout).unwrap(),
            expected
        );
        *bytes.last_mut().unwrap() ^= 1;
    }
    fs::remove_file(path).unwrap();
}
