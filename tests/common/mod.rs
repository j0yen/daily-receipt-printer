//! Shared helpers for `receipt` acceptance tests.

#![allow(dead_code, unreachable_pub)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::missing_const_for_fn
)]

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

/// Path to the freshly built `receipt` binary.
pub fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_receipt"))
}

/// Unique tempdir per test, isolated by pid + monotonic counter.
pub fn tmp_dir(prefix: &str) -> PathBuf {
    static C: AtomicU64 = AtomicU64::new(0);
    let id = C.fetch_add(1, Ordering::SeqCst);
    let pid = std::process::id();
    let base = option_env!("CARGO_TARGET_TMPDIR")
        .map_or_else(std::env::temp_dir, PathBuf::from);
    let p = base.join(format!("receipt-{prefix}-{pid}-{id}"));
    std::fs::create_dir_all(&p).unwrap();
    p
}

/// Run the binary with the given arguments and a clean state dir.
/// Returns `(status_code, stdout_bytes, stderr_bytes)`.
pub fn run_with_state(
    state_dir: &Path,
    extra_env: &[(&str, &Path)],
    args: &[&str],
) -> (i32, Vec<u8>, Vec<u8>) {
    let mut cmd = Command::new(bin());
    cmd.env("DAILY_RECEIPT_STATE_DIR", state_dir);
    // Always neutralize HOME so /etc/group lookups in status::collect
    // don't depend on the runner user.
    cmd.env_remove("XDG_STATE_HOME");
    for (k, v) in extra_env {
        cmd.env(k, v);
    }
    cmd.args(args);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let out = cmd.output().expect("spawn");
    let code = out.status.code().unwrap_or(-1);
    (code, out.stdout, out.stderr)
}

/// Write a fixture summary JSON. Date = `2026-05-27` quiet day.
pub fn write_summary(dir: &Path, date: &str) -> PathBuf {
    let p = dir.join(format!("{date}.summary.json"));
    let s = format!(
        r#"{{"date":"{date}","repos":["wintermute"],"commits":["chore: tidy"],"special_stamp_id":null,"journal_note":null}}"#
    );
    std::fs::write(&p, s).unwrap();
    p
}

/// Write a fixture workday summary JSON (3 distinct repos → `DayType::Workday`,
/// the only classification that accepts haiku content).
pub fn write_summary_workday(dir: &Path, date: &str) -> PathBuf {
    let p = dir.join(format!("{date}.summary.json"));
    let s = format!(
        r#"{{"date":"{date}","repos":["wintermute","recall","agorabus"],"commits":["chore: tidy","feat: a","feat: b"],"special_stamp_id":null,"journal_note":null}}"#
    );
    std::fs::write(&p, s).unwrap();
    p
}

/// Write a fixture haiku-content JSON.
pub fn write_content_haiku(dir: &Path, date: &str) -> PathBuf {
    let p = dir.join(format!("{date}.content.json"));
    let s = r#"{"kind":"haiku","lines":["line one","line two and a bit","line three closes"]}"#;
    std::fs::write(&p, s).unwrap();
    p
}

/// Write a fixture glyph-content JSON.
pub fn write_content_glyph(dir: &Path, date: &str, seed: u64) -> PathBuf {
    let p = dir.join(format!("{date}.content.json"));
    let s = format!(r#"{{"kind":"glyph","seed":{seed}}}"#);
    std::fs::write(&p, s).unwrap();
    p
}
