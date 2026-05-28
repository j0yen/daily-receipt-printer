//! `receipt today` flow — resolve content + summary, render via the
//! `daily_receipt` library, push to device or stdout, update state.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result};
use daily_receipt::{Content, DaySummary};

use crate::state;

/// Outcome of a `receipt today` run.
#[derive(Debug)]
pub enum Outcome {
    /// Bytes were written (to device or stdout in dry-run mode).
    Printed {
        /// Number of bytes emitted by the renderer.
        bytes: usize,
        /// ISO date used for this run.
        date: String,
    },
    /// Today's strip was already printed and `--force` was not set.
    AlreadyPrinted {
        /// ISO date the state file already recorded.
        date: String,
    },
}

/// Options for a single `receipt today` invocation. Built by the CLI.
#[derive(Debug, Clone)]
pub struct Options {
    /// Override today's date (otherwise `Local::now`).
    pub date: Option<String>,
    /// Explicit content JSON path; falls back to the env / synth path.
    pub content_path: Option<PathBuf>,
    /// Explicit summary JSON path; falls back to env / synth.
    pub summary_path: Option<PathBuf>,
    /// Resolved device path; ignored under `dry_run`.
    pub device_path: PathBuf,
    /// `true` to write bytes to stdout and skip the device write.
    pub dry_run: bool,
    /// Reprint even when the state file matches today.
    pub force: bool,
}

/// Execute one `receipt today` flow against the supplied stdout/stderr
/// writers. `state_path` is the resolved state-file path (overridable
/// via env for tests).
///
/// # Errors
/// Render errors, device-open errors, and state-write errors all
/// surface as `Err`; callers map these to the documented exit codes.
pub fn run<W: Write, E: Write>(
    opts: &Options,
    state_path: &Path,
    stdout: &mut W,
    stderr: &mut E,
) -> Result<Outcome> {
    let date = resolve_date(opts.date.as_deref());
    let last = state::read_last(state_path).unwrap_or(None);
    if last.as_deref() == Some(date.as_str()) && !opts.force {
        writeln!(stderr, "already printed {date}").ok();
        return Ok(Outcome::AlreadyPrinted { date });
    }
    let summary = resolve_summary(opts.summary_path.as_deref(), &date)?;
    let content = resolve_content(opts.content_path.as_deref(), &date)?;
    let bytes = daily_receipt::render(&summary, &content).map_err(|e| {
        anyhow::anyhow!("daily-receipt render failed: {e}")
    })?;

    if opts.dry_run {
        stdout.write_all(&bytes).context("write to stdout")?;
    } else {
        write_to_device(&opts.device_path, &bytes)?;
    }
    state::write_atomic(state_path, &date).context("update state file")?;
    Ok(Outcome::Printed {
        bytes: bytes.len(),
        date,
    })
}

/// Write `bytes` to the device path, creating no directories and
/// opening write-only. The caller is responsible for translating the
/// `io::Error` into the device exit code (4).
fn write_to_device(device: &Path, bytes: &[u8]) -> Result<()> {
    let mut f = fs::OpenOptions::new()
        .write(true)
        .open(device)
        .with_context(|| {
            format!(
                "open {} for write — check that the printer is connected and that you are in the `lp` group",
                device.display()
            )
        })?;
    f.write_all(bytes)
        .with_context(|| format!("write bytes to {}", device.display()))?;
    Ok(())
}

/// `Write` trait alias used by `run`. Re-exported so the CLI can pass
/// `&mut io::Stdout` and tests can pass `Vec<u8>` (which implements
/// `io::Write`).
pub trait Write: std::io::Write {}
impl<T: std::io::Write> Write for T {}

fn resolve_date(override_: Option<&str>) -> String {
    if let Some(d) = override_ {
        return d.to_string();
    }
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

fn resolve_summary(explicit: Option<&Path>, date: &str) -> Result<DaySummary> {
    if let Some(p) = explicit {
        return load_summary(p);
    }
    if let Some(p) = env_path("DAILY_RECEIPT_SUMMARY_DIR", date) {
        if p.exists() {
            return load_summary(&p);
        }
    }
    if let Some(p) = default_dir(date) {
        let q = p.with_file_name(format!("{date}.summary.json"));
        if q.exists() {
            return load_summary(&q);
        }
    }
    // Synth fallback: minimal quiet day.
    Ok(DaySummary {
        date: date.to_string(),
        repos: vec![],
        commits: vec![],
        special_stamp_id: None,
        journal_note: None,
    })
}

fn resolve_content(explicit: Option<&Path>, date: &str) -> Result<Content> {
    if let Some(p) = explicit {
        return load_content(p);
    }
    if let Some(p) = env_path("DAILY_RECEIPT_CONTENT_DIR", date) {
        if p.exists() {
            return load_content(&p);
        }
    }
    if let Some(p) = default_dir(date) {
        if p.exists() {
            return load_content(&p);
        }
    }
    // Synth fallback: deterministic glyph from date.
    Ok(Content::Glyph {
        seed: date_seed(date),
    })
}

fn load_summary(p: &Path) -> Result<DaySummary> {
    let s = fs::read_to_string(p)
        .with_context(|| format!("read summary {}", p.display()))?;
    serde_json::from_str(&s).with_context(|| format!("parse summary {}", p.display()))
}

fn load_content(p: &Path) -> Result<Content> {
    let s = fs::read_to_string(p)
        .with_context(|| format!("read content {}", p.display()))?;
    serde_json::from_str(&s).with_context(|| format!("parse content {}", p.display()))
}

fn env_path(var: &str, date: &str) -> Option<PathBuf> {
    std::env::var_os(var)
        .map(|v| PathBuf::from(v).join(format!("{date}.json")))
}

fn default_dir(date: &str) -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(PathBuf::from(home).join(".claude/daily-receipt").join(format!("{date}.json")))
}

/// Deterministic `u64` seed from a `YYYY-MM-DD` string. AC2 invariant.
#[must_use]
pub fn date_seed(date: &str) -> u64 {
    // Parse digits only; ignore dashes. Result fits in u32 for normal
    // ISO dates, widened to u64 to match Content::Glyph.seed.
    let digits: String = date.chars().filter(char::is_ascii_digit).collect();
    digits.parse::<u64>().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_is_deterministic() {
        assert_eq!(date_seed("2026-05-27"), 20_260_527);
    }

    #[test]
    fn resolve_date_default_is_today() {
        let d = resolve_date(None);
        assert_eq!(d.len(), 10);
        assert_eq!(d.chars().filter(|c| *c == '-').count(), 2);
    }

    #[test]
    fn resolve_date_honors_override() {
        let d = resolve_date(Some("2026-05-27"));
        assert_eq!(d, "2026-05-27");
    }
}
