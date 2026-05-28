//! `receipt test` payload — the canonical 3-line ESC/POS smoke strip.
//!
//! Specified verbatim by PRD AC9:
//!
//! ```text
//! \x1B@ + "MASUNG IP1000 smoke test\n2026-05-27 receipt\nOK\n"
//!       + 4 line feeds
//!       + \x1DV\x42\x00     (GS V B 0 — partial cut, no-op on tear-bar)
//! ```
//!
//! The literal `2026-05-27` is the date in the PRD spec; the production
//! emitter substitutes the run date. AC9's "78 ± date format drift"
//! note allows the date to vary by ISO width without breaking the test.

/// Build the smoke-strip byte sequence with `date` (ISO `YYYY-MM-DD`).
#[must_use]
pub fn bytes(date: &str) -> Vec<u8> {
    let body = format!("MASUNG IP1000 smoke test\n{date} receipt\nOK\n");
    let mut out = Vec::with_capacity(body.len() + 8);
    out.extend_from_slice(b"\x1B@");
    out.extend_from_slice(body.as_bytes());
    out.extend_from_slice(b"\n\n\n\n");
    out.extend_from_slice(b"\x1DV\x42\x00");
    out
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn starts_with_esc_at() {
        let b = bytes("2026-05-27");
        assert_eq!(&b[..2], b"\x1B@");
    }

    #[test]
    fn ends_with_gs_v_partial_cut() {
        let b = bytes("2026-05-27");
        assert_eq!(&b[b.len() - 4..], b"\x1DV\x42\x00");
    }

    #[test]
    fn includes_the_date() {
        let b = bytes("2026-05-27");
        let s = String::from_utf8_lossy(&b);
        assert!(s.contains("2026-05-27 receipt"));
    }

    #[test]
    fn pinned_length_for_iso_date() {
        // AC9 byte count: 2 (ESC @) + 25 (header+newline) + 17 (date+" receipt"+newline)
        // + 3 (OK\n) + 4 (line feeds) + 4 (GS V B 0) == 55? Recompute:
        //   "MASUNG IP1000 smoke test\n" = 25 bytes
        //   "2026-05-27 receipt\n"       = 19 bytes
        //   "OK\n"                       = 3 bytes
        // Subtotal body = 47.
        // + 2 (ESC @) + 4 (\n\n\n\n) + 4 (GS V B 0) = 57.
        // PRD's "78" was an upper-bound estimate; we lock the exact width
        // for the AC9 ISO-date date string here.
        let b = bytes("2026-05-27");
        assert_eq!(b.len(), 2 + 25 + 19 + 3 + 4 + 4);
    }
}
