// ALLOW-BLOCK: test files use unwrap()/[..] freely; src/ stays strict.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing, clippy::missing_panics_doc, clippy::missing_docs_in_private_items, clippy::doc_markdown, clippy::missing_const_for_fn, clippy::print_stderr)]

//! AC2: With no $DAILY_RECEIPT_* env vars and no flags, `receipt today
//! --dry-run --date 2026-05-27` synthesizes a quiet-day glyph and
//! renders without panicking. Output contains GS '*' raster command
//! bytes (0x1D 0x2A).

mod common;

#[test]
fn ac2_quiet_fallback_emits_raster() {
    let work = common::tmp_dir("ac2");
    let state = work.join("state");
    let home = work.join("home_no_fixtures");
    std::fs::create_dir_all(&home).unwrap();
    let (code, stdout, err) = common::run_with_state(
        &state,
        &[("HOME", home.as_path())],
        &["today", "--dry-run", "--date", "2026-05-27"],
    );
    assert_eq!(code, 0, "exit 0 expected; stderr={}", String::from_utf8_lossy(&err));
    let has_raster = stdout.windows(2).any(|w| w == [0x1D, 0x2A]);
    assert!(has_raster, "expected GS * (0x1D 0x2A) raster bytes; got {} bytes", stdout.len());
}
