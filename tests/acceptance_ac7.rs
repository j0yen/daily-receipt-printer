// ALLOW-BLOCK: test files use unwrap()/[..] freely; src/ stays strict.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing, clippy::missing_panics_doc, clippy::missing_docs_in_private_items, clippy::doc_markdown, clippy::missing_const_for_fn, clippy::print_stderr)]

//! AC7: systemd unit files in `units/` parse cleanly with
//! `systemd-analyze verify`. Timer `OnCalendar` parses as `*-*-*
//! 21:30:00`. Test installs the units into a tempdir and runs verify
//! against them.

mod common;

use std::path::PathBuf;
use std::process::Command;

fn units_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("units")
}

#[test]
fn ac7_units_parse_with_systemd_analyze() {
    if Command::new("systemd-analyze")
        .arg("--version")
        .output()
        .map(|o| !o.status.success())
        .unwrap_or(true)
    {
        eprintln!("systemd-analyze unavailable; skipping (AC7 informational on this host)");
        return;
    }
    let src = units_dir();
    // Stage units in a tempdir and patch ExecStart to point at the
    // freshly built test binary; the source units use `%h/.local/bin/receipt`,
    // which need not yet exist on the test host.
    let tmp = common::tmp_dir("ac7-units");
    let bin = common::bin();
    let service_body = std::fs::read_to_string(src.join("daily-receipt.service"))
        .unwrap()
        .replace("%h/.local/bin/receipt", bin.to_str().unwrap());
    std::fs::write(tmp.join("daily-receipt.service"), service_body).unwrap();
    std::fs::copy(
        src.join("daily-receipt.timer"),
        tmp.join("daily-receipt.timer"),
    )
    .unwrap();
    let timer = tmp.join("daily-receipt.timer");
    let service = tmp.join("daily-receipt.service");

    // systemd-analyze verify requires the .timer's [Timer] Unit= to
    // resolve, so we point it at the sibling .service directly.
    let out = Command::new("systemd-analyze")
        .args(["verify", "--user"])
        .arg(&timer)
        .arg(&service)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "systemd-analyze verify failed:\n--- stdout ---\n{}\n--- stderr ---\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
    );

    // Direct text check of the OnCalendar literal — survives without
    // systemd-analyze.
    let body = std::fs::read_to_string(&timer).unwrap();
    assert!(body.contains("OnCalendar=*-*-* 21:30:00"), "timer body:\n{body}");
}

#[test]
fn ac7_oncalendar_literal_present_even_without_systemd() {
    let timer = units_dir().join("daily-receipt.timer");
    let body = std::fs::read_to_string(&timer).unwrap();
    assert!(body.contains("OnCalendar=*-*-* 21:30:00"));
}
