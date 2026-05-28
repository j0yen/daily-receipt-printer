// ALLOW-BLOCK: test files use unwrap()/[..] freely; src/ stays strict.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing, clippy::missing_panics_doc, clippy::missing_docs_in_private_items, clippy::doc_markdown, clippy::missing_const_for_fn, clippy::print_stderr)]

//! AC6: `receipt today` against a non-existent device path exits with
//! code 4 and writes no state-file update. Error message names the
//! path and suggests checking the cable.

mod common;

#[test]
fn ac6_missing_device_exits_4_and_preserves_state() {
    let work = common::tmp_dir("ac6");
    let state = work.join("state");
    let summary = common::write_summary(&work, "2026-05-27");
    let content = common::write_content_glyph(&work, "2026-05-27", 1);
    let bogus = work.join("nope/lp0");
    let (code, _out, err) = common::run_with_state(
        &state,
        &[("DAILY_RECEIPT_DEVICE", bogus.as_path())],
        &[
            "today",
            "--date",
            "2026-05-27",
            "--summary",
            summary.to_str().unwrap(),
            "--content",
            content.to_str().unwrap(),
        ],
    );
    assert_eq!(code, 4, "expected exit 4 (device); stderr={}", String::from_utf8_lossy(&err));
    let err_s = String::from_utf8_lossy(&err).to_string();
    assert!(err_s.contains("nope/lp0"), "stderr should name the path; got: {err_s}");
    assert!(
        err_s.contains("cable") || err_s.contains("`lp`") || err_s.contains("printer is connected"),
        "stderr should suggest checking the cable; got: {err_s}"
    );

    // State file untouched.
    let state_file = state.join("last-printed-date.txt");
    assert!(!state_file.exists(), "state file should not exist after failure");
}
