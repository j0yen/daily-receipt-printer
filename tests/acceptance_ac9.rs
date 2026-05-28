// ALLOW-BLOCK: test files use unwrap()/[..] freely; src/ stays strict.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing, clippy::missing_panics_doc, clippy::missing_docs_in_private_items, clippy::doc_markdown, clippy::missing_const_for_fn, clippy::print_stderr)]

//! AC9: `receipt test` writes the canonical 3-line ESC/POS smoke
//! strip. With `--dry-run`, writes to stdout. Byte count covered by a
//! snapshot test against the library function — the PRD's "78 ± date
//! format drift" upper bound is replaced here with the exact length
//! for a 10-char ISO date (see src/smoke.rs).

mod common;

#[test]
fn ac9_dryrun_writes_smoke_strip_to_stdout() {
    let work = common::tmp_dir("ac9");
    let state = work.join("state");
    let (code, stdout, _err) = common::run_with_state(
        &state,
        &[],
        &["test", "--dry-run", "--date", "2026-05-27"],
    );
    assert_eq!(code, 0);
    assert_eq!(&stdout[..2], b"\x1B@", "smoke strip must start with ESC @");
    assert_eq!(
        &stdout[stdout.len() - 4..],
        b"\x1DV\x42\x00",
        "smoke strip must end with GS V B 0"
    );
    let s = String::from_utf8_lossy(&stdout);
    assert!(s.contains("MASUNG IP1000 smoke test"));
    assert!(s.contains("2026-05-27 receipt"));
    assert!(s.contains("OK"));
}

#[test]
fn ac9_library_emits_pinned_length() {
    // 2 (ESC @) + 25 + 19 + 3 + 4 + 4 == 57 bytes for a 10-char ISO date.
    let b = daily_receipt_printer::smoke::bytes("2026-05-27");
    assert_eq!(b.len(), 57);
}
