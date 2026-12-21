#!/usr/bin/env bash
# Takes the README screenshots in demo mode (invented values; nothing is read from or written to Windows' settings).
# Each run captures only TintForge's own window (PrintWindow on its HWND) and closes it.
# Usage: scripts/screenshots.sh [path-to-TintForge.exe]
set -euo pipefail
cd "$(dirname "$0")/.."
exe="${1:-${CARGO_TARGET_DIR:-target}/release/TintForge.exe}"
out=docs/screenshots
mkdir -p "$out"
shot() { # name view [--light]
  "$exe" --demo --screenshot "$out/$1.png" --view "$2" ${3:-}
  echo "$out/$1.png"
}
shot theme theme
shot taskbar taskbar
shot preview preview
shot start start
shot explorer explorer
shot desktop desktop
shot mouse mouse
shot effects effects
shot lock lock
shot review review
shot history history
shot profiles profiles
shot search search
shot settings settings
shot theme-light theme --light
shot review-light review --light
shot history-light history --light
