#!/bin/sh
# Take away what install.sh put in place: the program, its icons and its desktop entry.
set -e
BIN="${XDG_BIN_HOME:-$HOME/.local/bin}"
DATA="${XDG_DATA_HOME:-$HOME/.local/share}"
rm -f "$BIN/audiocraft" "$DATA/applications/audiocraft.desktop"
for size in 16x16 24x24 32x32 48x48 64x64 128x128 256x256 512x512; do
  rm -f "$DATA/icons/hicolor/$size/apps/audiocraft.png"
done
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$DATA/applications" >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -f -t "$DATA/icons/hicolor" >/dev/null 2>&1 || true
fi
echo "AudioCraft is uninstalled (your settings in ~/.config stay)."
