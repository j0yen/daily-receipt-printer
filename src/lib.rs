//! daily-receipt-printer — drive daily-receipt's byte stream at a
//! kernel character device (`/dev/usb/lp0` by default) on a daily
//! cadence. The library exposes the mechanical building blocks; the
//! `receipt` binary in `src/main.rs` wires them under a clap CLI.
//!
//! Module map mirrors PRD §"Crate shape":
//!
//! - [`state`]: atomic state file at
//!   `~/.local/state/daily-receipt/last-printed-date.txt`.
//! - [`status`]: JSON device-status report for `receipt status`.
//! - [`smoke`]: canonical 3-line ESC/POS smoke strip for `receipt test`.
//! - [`today`]: render + push flow for `receipt today`.

#![cfg_attr(not(test), forbid(unsafe_code))]

pub mod smoke;
pub mod state;
pub mod status;
pub mod today;

/// Exit codes documented in the PRD §Non-functional.
pub mod exit {
    /// Success or already-printed-today.
    pub const OK: u8 = 0;
    /// Bad CLI arguments (clap also uses 2).
    pub const CLI: u8 = 2;
    /// Render failure delegated from daily-receipt.
    pub const RENDER: u8 = 3;
    /// Device not present / not writable.
    pub const DEVICE: u8 = 4;
    /// State-file write failure.
    pub const STATE: u8 = 5;
}

/// Default device path. Overridable via `DAILY_RECEIPT_DEVICE` env or
/// `--device` flag on `receipt today` / `receipt test`.
pub const DEFAULT_DEVICE: &str = "/dev/usb/lp0";
