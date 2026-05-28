//! Atomic state file: a single ISO date string recording the last day
//! a strip was printed. PRD AC3 (idempotency) and AC4 (atomicity) both
//! rest on the rename-into-place semantics here.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result};

/// File name under the state directory.
pub const FILE_NAME: &str = "last-printed-date.txt";

/// State directory under `XDG_STATE_HOME` (or `~/.local/state` fallback).
///
/// Override-able via `DAILY_RECEIPT_STATE_DIR` so tests can sandbox
/// without colliding with the live user state.
#[must_use]
pub fn dir() -> PathBuf {
    if let Ok(v) = std::env::var("DAILY_RECEIPT_STATE_DIR") {
        return PathBuf::from(v);
    }
    if let Ok(v) = std::env::var("XDG_STATE_HOME") {
        return PathBuf::from(v).join("daily-receipt");
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".local/state/daily-receipt")
}

/// Resolved path to the state file.
#[must_use]
pub fn file_path() -> PathBuf {
    dir().join(FILE_NAME)
}

/// Read the recorded last-printed ISO date, or `None` if missing.
///
/// I/O errors surface as `Err`; a missing file is not an error.
///
/// # Errors
/// Bubbles up I/O errors other than `NotFound`.
pub fn read_last(path: &Path) -> Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(s) => Ok(Some(s.trim().to_string())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).with_context(|| format!("read {}", path.display())),
    }
}

/// Atomically replace the state file with `date`.
///
/// Creates the parent directory if missing. The write goes to a
/// tempfile in the same directory and is renamed into place — the
/// target either holds the old contents or the new contents at any
/// point, never partial.
///
/// # Errors
/// Returns the underlying I/O error if directory creation, tempfile
/// allocation, write, or rename fails.
pub fn write_atomic(path: &Path, date: &str) -> Result<()> {
    let parent = path
        .parent()
        .with_context(|| format!("state path has no parent: {}", path.display()))?;
    fs::create_dir_all(parent)
        .with_context(|| format!("mkdir -p {}", parent.display()))?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent)
        .with_context(|| format!("alloc tempfile in {}", parent.display()))?;
    tmp.as_file_mut()
        .write_all(date.as_bytes())
        .context("write date to tempfile")?;
    tmp.as_file_mut().sync_all().context("fsync tempfile")?;
    tmp.persist(path)
        .map_err(|e| anyhow::anyhow!("persist tempfile to {}: {}", path.display(), e.error))?;
    Ok(())
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn read_missing_returns_none() {
        let dir = tempfile::tempdir().expect("mkdtemp");
        let path = dir.path().join("missing.txt");
        let out = read_last(&path).expect("ok");
        assert!(out.is_none());
    }

    #[test]
    fn write_then_read_roundtrips() {
        let dir = tempfile::tempdir().expect("mkdtemp");
        let path = dir.path().join("d.txt");
        write_atomic(&path, "2026-05-28").expect("write");
        let got = read_last(&path).expect("ok");
        assert_eq!(got.as_deref(), Some("2026-05-28"));
    }

    #[test]
    fn write_replaces_existing_atomically() {
        let dir = tempfile::tempdir().expect("mkdtemp");
        let path = dir.path().join("d.txt");
        write_atomic(&path, "2026-05-27").expect("write 1");
        write_atomic(&path, "2026-05-28").expect("write 2");
        let got = read_last(&path).expect("ok");
        assert_eq!(got.as_deref(), Some("2026-05-28"));
    }
}
