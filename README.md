# daily-receipt-printer

Push today's daily-receipt strip to a real thermal printer, once a day, idempotently.

`daily-receipt` renders a byte-stable ESC/POS stream and stops there by design — it never touches hardware. This crate is the half that does: a small binary, `receipt`, plus a systemd-user timer that writes the day's bytes to a kernel character device at a fixed hour and records that it did. It composes nothing and overrides nothing; that all lives upstream. It writes bytes, marks the day done, and stays out of the way.

## Why it exists

A printer wrapper has exactly one job that's easy to get wrong: don't print twice. A timer that fires, a manual run, a retry after a paper jam — any of them can double-print the same day. So the contract here is idempotence. `receipt today` checks a state file; if today is already recorded, it exits 0 and prints nothing. The state write is atomic (tempfile + rename), so a crash mid-write can't corrupt the record. Everything else — device absent, bad cable, render failure — gets a distinct exit code rather than a silent miss.

## The printer

Built and tested against a **MASUNG IP1000**: 58 mm, USB, ESC/POS, no auto-cutter (tear bar only), VID:PID `0485:7541`, bound to the in-tree `usblp` driver as `/dev/usb/lp0`. Writing that device needs membership in group `lp` (`usermod -aG lp $USER`, then re-login). `receipt status` reports whether the device and the group are in place.

## Install

```sh
git clone https://github.com/j0yen/daily-receipt-printer
cd daily-receipt-printer
cargo build --release
install -Dm755 target/release/receipt ~/.local/bin/receipt
./install.sh        # copy units/ to ~/.config/systemd/user/ and enable the timer
```

`install.sh` is idempotent and installs `daily-receipt.timer`, which fires `OnCalendar=*-*-* 21:30:00` (Persistent, so a missed day catches up). The service runs only when `/dev/usb/lp0` exists.

## Quickstart

```sh
receipt today              # render + print today's strip; no-op if already printed
receipt today --force      # reprint even if today is marked done
receipt today --dry-run    # render to stdout, don't write to the printer
receipt status --json      # device-status JSON: present, group ok, last-printed-date
receipt test               # send the canonical 3-line smoke strip and exit
```

Start with `receipt test` to confirm the path end to end, then `receipt today --dry-run` to inspect the bytes before committing paper.

Exit codes: `0` printed or already-printed-today · `2` bad args · `3` render failure · `4` device absent or not writable · `5` state-file write failure.

## How it works

`receipt today` resolves the device (`--device`, else `$DAILY_RECEIPT_DEVICE`, else `/dev/usb/lp0`), renders the day's strip through the `daily-receipt` library, checks the state file, and — if today isn't recorded — writes the bytes and records the date atomically. `--summary` / `--content` override the inputs; otherwise it uses the upstream defaults. `status` is read-only and never errors on an absent printer: `device_present: false` is a fact, not a failure.

## Where it fits

The hardware end of the daily-receipt family. It depends on [`daily-receipt`](https://github.com/j0yen/daily-receipt) for the bytes; that core is fed by [`day-summarize`](https://github.com/j0yen/day-summarize), [`day-haiku`](https://github.com/j0yen/day-haiku), and [`day-stamps`](https://github.com/j0yen/day-stamps). [`daily-receipt-yearend-letter`](https://github.com/j0yen/daily-receipt-yearend-letter) closes the year. Built via the [`autobuilder`](https://github.com/j0yen/autobuilder) pipeline.

## License

MIT or Apache-2.0, at your option. © 2026 Joe Yen.
