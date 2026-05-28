// ALLOW-BLOCK: test files use unwrap()/[..] freely; src/ stays strict.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing, clippy::missing_panics_doc, clippy::missing_docs_in_private_items, clippy::doc_markdown, clippy::missing_const_for_fn, clippy::print_stderr)]

//! AC3: Idempotency. Running `receipt today --dry-run` twice for the
//! same date writes bytes the first time and exits 0 with an "already
//! printed YYYY-MM-DD" stderr message the second time. State file
//! matches today's ISO date. `--force` overrides.

mod common;

#[test]
fn ac3_idempotent_second_invocation_is_quiet() {
    let work = common::tmp_dir("ac3");
    let state = work.join("state");
    let summary = common::write_summary(&work, "2026-05-27");
    let content = common::write_content_glyph(&work, "2026-05-27", 1);
    let args = [
        "today",
        "--dry-run",
        "--date",
        "2026-05-27",
        "--summary",
        summary.to_str().unwrap(),
        "--content",
        content.to_str().unwrap(),
    ];

    let (c1, out1, _e1) = common::run_with_state(&state, &[], &args);
    assert_eq!(c1, 0);
    assert!(!out1.is_empty(), "first run should write bytes");

    // State file matches today.
    let recorded = std::fs::read_to_string(state.join("last-printed-date.txt")).unwrap();
    assert_eq!(recorded.trim(), "2026-05-27");

    let (c2, out2, err2) = common::run_with_state(&state, &[], &args);
    assert_eq!(c2, 0, "second run exit 0 (already printed)");
    assert!(out2.is_empty(), "second run writes no bytes");
    let err_s = String::from_utf8_lossy(&err2);
    assert!(err_s.contains("already printed 2026-05-27"), "stderr={err_s}");

    // --force reprints.
    let mut force_args: Vec<&str> = args.to_vec();
    force_args.push("--force");
    let (c3, out3, _e3) = common::run_with_state(&state, &[], &force_args);
    assert_eq!(c3, 0);
    assert!(!out3.is_empty(), "--force should reprint");
}
