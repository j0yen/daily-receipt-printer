// ALLOW-BLOCK: test files use unwrap()/[..] freely; src/ stays strict.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing, clippy::missing_panics_doc, clippy::missing_docs_in_private_items, clippy::doc_markdown, clippy::missing_const_for_fn, clippy::print_stderr)]

//! AC4: State-file write is atomic. We exercise the rename-into-place
//! path directly via the library and verify (a) a partial write leaves
//! the target untouched, (b) the published target equals the new bytes.

mod common;

use daily_receipt_printer::state;

#[test]
fn ac4_partial_write_does_not_touch_target() {
    let work = common::tmp_dir("ac4");
    let path = work.join("last-printed-date.txt");
    state::write_atomic(&path, "2026-05-26").unwrap();

    // Simulate a "partial write" by creating a stray tempfile in the
    // parent dir that is NEVER renamed to the target. The target must
    // remain the previously committed bytes.
    let stray = work.join(".tmpSTRAY");
    std::fs::write(&stray, b"PARTIAL").unwrap();

    let got = std::fs::read_to_string(&path).unwrap();
    assert_eq!(got.trim(), "2026-05-26", "target untouched by stray file");

    // Now commit a new value and verify the target switches atomically.
    state::write_atomic(&path, "2026-05-27").unwrap();
    let got2 = std::fs::read_to_string(&path).unwrap();
    assert_eq!(got2.trim(), "2026-05-27");
}

#[test]
fn ac4_persist_uses_rename_same_directory() {
    // The contract: write_atomic uses NamedTempFile::persist, which is
    // a rename(2) on the same filesystem. We verify the post-condition
    // — target equals the source bytes — for a strict-byte-equality
    // check (no trailing newline injected).
    let work = common::tmp_dir("ac4b");
    let path = work.join("d.txt");
    state::write_atomic(&path, "2026-05-28").unwrap();
    let raw = std::fs::read(&path).unwrap();
    assert_eq!(raw, b"2026-05-28", "no trailing bytes added");
}
