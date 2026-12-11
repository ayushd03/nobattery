#!/bin/sh
# Installs the latest NoBattery desktop release and starts it.
#   curl -fsSL https://raw.githubusercontent.com/ayushd03/nobattery/main/install.sh | sh
# NOBATTERY_DIR sets the install folder (default ~/.local/bin).
set -eu

REPO="https://github.com/ayushd03/nobattery"

case "$(uname -s)-$(uname -m)" in
  Darwin-*) asset=nobattery-macos-universal ;;
  Linux-x86_64) asset=nobattery-linux-x86_64 ;;
  *)
    echo "No prebuilt binary for $(uname -s) $(uname -m). Build from source: $REPO#build-from-source" >&2
    exit 1
    ;;
esac

url="${NOBATTERY_URL:-$REPO/releases/latest/download/$asset}"
dest="${NOBATTERY_DIR:-$HOME/.local/bin}"
tmp="$(mktemp)"
trap 'rm -f "$tmp"' EXIT

echo "Downloading $asset..."
if ! curl -fsSL "$url" -o "$tmp"; then
  echo "Download failed. Build from source instead: $REPO#build-from-source" >&2
  exit 1
fi

mkdir -p "$dest"
chmod 755 "$tmp"
mv "$tmp" "$dest/nobattery"
echo "Installed $dest/nobattery"

# Replace a running copy instead of adding a second tray icon.
pkill -x nobattery 2>/dev/null || true
nohup "$dest/nobattery" >/dev/null 2>&1 &
echo "NoBattery is running in your menu bar. Turn on \"Start at login\" from its menu."

case ":$PATH:" in
  *":$dest:"*) ;;
  *) echo "Tip: add $dest to your PATH to run nobattery from a terminal." ;;
esac
