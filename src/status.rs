//! Device-status JSON for `receipt status`. Pure-data, no I/O failure
//! is propagated — every field is best-effort and the report is always
//! emit-able (PRD AC5: exit 0 even with the printer absent).

use std::path::Path;

use serde::Serialize;

use crate::state;

/// Snapshot of the device + state at one moment in time.
#[derive(Debug, Clone, Serialize)]
pub struct StatusReport {
    /// Whether the device file exists at the resolved path.
    pub device_present: bool,
    /// Resolved device path (default or override).
    pub device_path: String,
    /// `lp` group existing on the system (best-effort: checks `/etc/group`).
    pub group_ok: bool,
    /// Effective-user membership in `lp` (checks `/etc/group` + current uid;
    /// reports `false` when uncertain rather than panicking).
    pub user_in_lp: bool,
    /// ISO date string from the state file, or `null` when missing.
    pub last_printed_date: Option<String>,
    /// Resolved state-file path.
    pub state_file: String,
}

/// Build a status report from the resolved device path. Never errors —
/// every component falls back to a conservative `false` / `None` when
/// the underlying lookup is uncertain.
#[must_use]
pub fn collect(device_path: &Path) -> StatusReport {
    let state_path = state::file_path();
    let last = state::read_last(&state_path).ok().flatten();
    let (group_ok, user_in_lp) = lp_membership();
    StatusReport {
        device_present: device_path.exists(),
        device_path: device_path.display().to_string(),
        group_ok,
        user_in_lp,
        last_printed_date: last,
        state_file: state_path.display().to_string(),
    }
}

/// `(group_ok, user_in_lp)` — both false when `/etc/group` is unreadable.
fn lp_membership() -> (bool, bool) {
    let Ok(s) = std::fs::read_to_string("/etc/group") else {
        return (false, false);
    };
    let user = std::env::var("USER").or_else(|_| std::env::var("LOGNAME")).ok();
    let mut group_ok = false;
    let mut user_in = false;
    for line in s.lines() {
        let Some((name, rest)) = line.split_once(':') else {
            continue;
        };
        if name != "lp" {
            continue;
        }
        group_ok = true;
        // Format: lp:x:7:user1,user2
        if let Some(members) = rest.split(':').nth(2) {
            if let Some(u) = user.as_deref() {
                user_in = members.split(',').any(|m| m == u);
            }
        }
    }
    (group_ok, user_in)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]
    use super::*;

    #[test]
    fn collects_when_device_missing() {
        let report = collect(Path::new("/tmp/this/does/not/exist"));
        assert!(!report.device_present);
        assert_eq!(report.device_path, "/tmp/this/does/not/exist");
    }

    #[test]
    fn serializes_to_required_keys() {
        let report = collect(Path::new("/tmp/x"));
        let v = serde_json::to_value(&report).expect("ser");
        let obj = v.as_object().expect("obj");
        for k in [
            "device_present",
            "device_path",
            "group_ok",
            "user_in_lp",
            "last_printed_date",
            "state_file",
        ] {
            assert!(obj.contains_key(k), "missing key {k}");
        }
    }
}
