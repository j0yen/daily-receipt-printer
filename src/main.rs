//! `receipt` — kernel-character-device client for the daily-receipt
//! ESC/POS encoder. Owns the CLI surface; mechanical building blocks
//! live in `daily_receipt_printer::{today,state,status,smoke}`.

#![allow(clippy::print_stdout, clippy::print_stderr)]

use std::io::{self, Write as _};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use daily_receipt_printer::{DEFAULT_DEVICE, exit as ec, smoke, state, status, today};

#[derive(Parser, Debug)]
#[command(
    name = "receipt",
    about = "Push a daily-receipt strip at a kernel character device",
    version
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand, Debug)]
enum Cmd {
    /// Render + push today's strip; idempotent against the state file.
    Today {
        /// Reprint even if today is already recorded.
        #[arg(long)]
        force: bool,
        /// Write bytes to stdout instead of the device.
        #[arg(long)]
        dry_run: bool,
        /// Override the date (`YYYY-MM-DD`); defaults to `chrono::Local`.
        #[arg(long)]
        date: Option<String>,
        /// Explicit content JSON.
        #[arg(long)]
        content: Option<PathBuf>,
        /// Explicit summary JSON.
        #[arg(long)]
        summary: Option<PathBuf>,
        /// Override device path (otherwise `$DAILY_RECEIPT_DEVICE` or `/dev/usb/lp0`).
        #[arg(long)]
        device: Option<PathBuf>,
    },
    /// Emit a JSON snapshot of device + state.
    Status {
        /// Pretty-print JSON output.
        #[arg(long)]
        json: bool,
        /// Override device path.
        #[arg(long)]
        device: Option<PathBuf>,
    },
    /// Send the canonical 3-line ESC/POS smoke strip and exit.
    Test {
        /// Write to stdout instead of the device.
        #[arg(long)]
        dry_run: bool,
        /// Override device path.
        #[arg(long)]
        device: Option<PathBuf>,
        /// Override the embedded date.
        #[arg(long)]
        date: Option<String>,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("{e:#}");
            ExitCode::from(1)
        }
    }
}

fn run(cli: Cli) -> anyhow::Result<u8> {
    match cli.cmd {
        Cmd::Today {
            force,
            dry_run,
            date,
            content,
            summary,
            device,
        } => Ok(cmd_today(TodayArgs {
            force,
            dry_run,
            date,
            content,
            summary,
            device,
        })),
        Cmd::Status { json, device } => cmd_status(json, device),
        Cmd::Test {
            dry_run,
            device,
            date,
        } => cmd_test(dry_run, device, date),
    }
}

struct TodayArgs {
    force: bool,
    dry_run: bool,
    date: Option<String>,
    content: Option<PathBuf>,
    summary: Option<PathBuf>,
    device: Option<PathBuf>,
}

fn cmd_today(a: TodayArgs) -> u8 {
    let opts = today::Options {
        date: a.date,
        content_path: a.content,
        summary_path: a.summary,
        device_path: resolve_device(a.device),
        dry_run: a.dry_run,
        force: a.force,
    };
    let state_path = state::file_path();
    let stdout = io::stdout();
    let stderr = io::stderr();
    let mut out = stdout.lock();
    let mut err = stderr.lock();
    match today::run(&opts, &state_path, &mut out, &mut err) {
        Ok(today::Outcome::Printed { .. } | today::Outcome::AlreadyPrinted { .. }) => ec::OK,
        Err(e) => {
            let kind = classify_today_err(&e);
            eprintln!("{e:#}");
            kind
        }
    }
}

fn classify_today_err(e: &anyhow::Error) -> u8 {
    let s = format!("{e:#}");
    if s.contains("update state file") {
        ec::STATE
    } else if s.contains("render failed") {
        ec::RENDER
    } else {
        ec::DEVICE
    }
}

fn cmd_status(json_pretty: bool, device: Option<PathBuf>) -> anyhow::Result<u8> {
    let device = resolve_device(device);
    let report = status::collect(&device);
    let s = if json_pretty {
        serde_json::to_string_pretty(&report)?
    } else {
        serde_json::to_string(&report)?
    };
    let mut out = io::stdout().lock();
    out.write_all(s.as_bytes())?;
    out.write_all(b"\n")?;
    Ok(ec::OK)
}

fn cmd_test(dry_run: bool, device: Option<PathBuf>, date: Option<String>) -> anyhow::Result<u8> {
    let date = date.unwrap_or_else(|| chrono::Local::now().format("%Y-%m-%d").to_string());
    let bytes = smoke::bytes(&date);
    if dry_run {
        io::stdout().lock().write_all(&bytes)?;
    } else {
        let device = resolve_device(device);
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .open(&device)
            .map_err(|e| anyhow::anyhow!("open {} — check the cable: {e}", device.display()))?;
        f.write_all(&bytes)?;
    }
    Ok(ec::OK)
}

fn resolve_device(override_: Option<PathBuf>) -> PathBuf {
    override_
        .or_else(|| std::env::var_os("DAILY_RECEIPT_DEVICE").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from(DEFAULT_DEVICE))
}
