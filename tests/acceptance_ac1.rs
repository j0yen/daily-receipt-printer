// ALLOW-BLOCK: test files use unwrap()/[..] freely; src/ stays strict.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing, clippy::missing_panics_doc, clippy::missing_docs_in_private_items, clippy::doc_markdown, clippy::missing_const_for_fn, clippy::print_stderr)]

//! AC1: `receipt today --dry-run` with a fixture summary + content
//! writes a non-empty byte stream to stdout that begins with ESC '@'
//! (0x1B 0x40).

mod common;

#[test]
fn ac1_dryrun_writes_escpos_init() {
    let work = common::tmp_dir("ac1");
    let state = work.join("state");
    let summary = common::write_summary_workday(&work, "2026-05-27");
    let content = common::write_content_haiku(&work, "2026-05-27");
    let (code, stdout, _err) = common::run_with_state(
        &state,
        &[],
        &[
            "today",
            "--dry-run",
            "--date",
            "2026-05-27",
            "--summary",
            summary.to_str().unwrap(),
            "--content",
            content.to_str().unwrap(),
        ],
    );
    assert_eq!(code, 0, "expected exit 0");
    assert!(stdout.len() >= 2, "stdout too short: {} bytes", stdout.len());
    assert_eq!(&stdout[..2], b"\x1B@", "expected ESC @ at start");

    // Determinism: same payload twice should produce the same bytes.
    let work2 = common::tmp_dir("ac1b");
    let state2 = work2.join("state");
    let summary2 = common::write_summary_workday(&work2, "2026-05-27");
    let content2 = common::write_content_haiku(&work2, "2026-05-27");
    let (_c, stdout2, _e) = common::run_with_state(
        &state2,
        &[],
        &[
            "today",
            "--dry-run",
            "--date",
            "2026-05-27",
            "--summary",
            summary2.to_str().unwrap(),
            "--content",
            content2.to_str().unwrap(),
        ],
    );
    assert_eq!(stdout, stdout2, "same payload must produce identical bytes");
}
