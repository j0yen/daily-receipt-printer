#!/usr/bin/env bash
# install.sh — idempotently install systemd-user units for daily-receipt
# and (optionally) enable the timer. Supports an isolated $HOME override
# for the AC8 idempotency test.
#
# Usage:
#   ./install.sh                  # install + enable
#   ./install.sh --no-enable      # install only (skip systemctl)
#   HOME=/tmp/sandbox ./install.sh --no-enable
#
# Idempotent: copy is byte-equal to source when run twice, exit 0.

set -uo pipefail

NO_ENABLE=0
for arg in "$@"; do
  case "$arg" in
    --no-enable) NO_ENABLE=1 ;;
    -h|--help)
      sed -n '2,/^$/p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *) echo "install.sh: unknown arg: $arg" >&2; exit 2 ;;
  esac
done

src_dir="$(cd "$(dirname "$0")" && pwd)/units"
dest_dir="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
mkdir -p "$dest_dir"

for unit in daily-receipt.service daily-receipt.timer; do
  src="$src_dir/$unit"
  dest="$dest_dir/$unit"
  if [[ ! -f $src ]]; then
    echo "install.sh: missing $src" >&2
    exit 1
  fi
  if [[ -f $dest ]] && cmp -s "$src" "$dest"; then
    continue
  fi
  install -m 0644 "$src" "$dest"
done

if (( NO_ENABLE == 0 )); then
  if command -v systemctl >/dev/null 2>&1; then
    systemctl --user daemon-reload || true
    systemctl --user enable --now daily-receipt.timer || true
  fi
fi

echo "installed to $dest_dir"
