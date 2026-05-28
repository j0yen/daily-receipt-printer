// ALLOW-BLOCK: test files use unwrap()/[..] freely; src/ stays strict.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing, clippy::missing_panics_doc, clippy::missing_docs_in_private_items, clippy::doc_markdown, clippy::missing_const_for_fn, clippy::print_stderr)]

//! AC5: `receipt status --json` returns valid JSON with all required
//! keys present even when the printer is absent. `device_present:
//! false` is not an error — exit 0.

mod common;

#[test]
fn ac5_status_json_includes_all_keys_when_device_absent() {
    let work = common::tmp_dir("ac5");
    let state = work.join("state");
    let fake_device = work.join("nope/lp0");
    let (code, stdout, err) = common::run_with_state(
        &state,
        &[("DAILY_RECEIPT_DEVICE", fake_device.as_path())],
        &["status", "--json"],
    );
    assert_eq!(code, 0, "exit 0 expected; stderr={}", String::from_utf8_lossy(&err));
    let s = String::from_utf8(stdout).unwrap();
    let v: serde_json::Value = serde_json::from_str(s.trim()).unwrap();
    let obj = v.as_object().unwrap();
    for k in [
        "device_present",
        "device_path",
        "group_ok",
        "user_in_lp",
        "last_printed_date",
        "state_file",
    ] {
        assert!(obj.contains_key(k), "missing key {k} in status JSON");
    }
    assert_eq!(obj["device_present"], serde_json::Value::Bool(false));
}
