# daily-receipt-printer

`daily-receipt` already produces a byte-stable ESC/POS stream and stops
there by design. `daily-receipt-printer` is a small Rust crate + binary
`receipt` + systemd-user timer that takes that byte stream and pushes it
at `/dev/usb/lp0` once per day at a fixed hour. The printer is a **MASUNG
IP1000** (VID:PID `0485:7541`, 58mm, ESC/POS, no auto-cutter — tear bar
only), bound to the in-tree `usblp` driver. The wrapper does *no* haiku
composition, *no* day-type override logic, and *no* glyph generation —
that's all upstream. It writes bytes, records that it wrote them, and
stays out of the way.

## CLI

```
receipt today             # render + print today's strip, idempotent
receipt today --force     # reprint even if today already marked done
receipt today --dry-run   # render to stdout, do not write to printer
receipt status            # device-status JSON: present, group ok, last-printed-date
receipt test              # send a known-good 3-line smoke strip and exit
```

Exit codes: `0` success / already-printed-today, `2` bad args, `3` render
failure, `4` device not present/writable, `5` state-file write failure.

## Install

```sh
git clone https://github.com/j0yen/daily-receipt-printer
cd daily-receipt-printer
cargo build --release
install -Dm755 target/release/receipt ~/.local/bin/receipt
./install.sh          # copies units/ to ~/.config/systemd/user/ and
                      # enables daily-receipt.timer (OnCalendar 21:30, idempotent)
```

Membership in group `lp` is required to write `/dev/usb/lp0`
(`usermod -aG lp $USER`, then re-login). `receipt status` reports whether
the device and group are in place.

## Acceptance

9 acceptance criteria, all green (`cargo test --release`):

- **AC1** dry-run emits a non-empty ESC/POS stream beginning `0x1B 0x40`.
- **AC2** no env / no flags synthesizes a quiet-day glyph (GS `*` raster).
- **AC3** idempotent: second run for the same date exits 0 with an
  "already printed" note; `--force` overrides.
- **AC4** state-file write is atomic (tempfile + rename).
- **AC5** `receipt status` returns valid JSON with all keys even when the
  printer is absent (`device_present: false` is not an error).
- **AC6** missing device path exits 4, leaves state unchanged.
- **AC7** `units/*` parse cleanly under `systemd-analyze verify`.
- **AC8** `install.sh` is idempotent.
- **AC9** `receipt test` writes the canonical 78-byte smoke strip.

## License

Dual-licensed under MIT or Apache-2.0, at your option.
© 2026 Joe Yen.
