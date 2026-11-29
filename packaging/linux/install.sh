#!/bin/sh
# Install AudioCraft for this user, so it shows in the app menu and the taskbar with its icon:
# the program goes to ~/.local/bin/audiocraft, the icon into the icon theme
# (~/.local/share/icons/hicolor/<size>/apps/audiocraft.png) and the desktop entry to
# ~/.local/share/applications/audiocraft.desktop. No root needed. Run from the unpacked folder:
#   sh install.sh        (uninstall.sh takes it all away again)
set -e
HERE="$(cd "$(dirname "$0")" && pwd)"
BIN="${XDG_BIN_HOME:-$HOME/.local/bin}"
DATA="${XDG_DATA_HOME:-$HOME/.local/share}"

mkdir -p "$BIN" "$DATA/applications"
cp "$HERE/audiocraft-linux-x86_64" "$BIN/audiocraft"
chmod 755 "$BIN/audiocraft"

for apps in "$HERE"/icons/hicolor/*/apps; do
  size="$(basename "$(dirname "$apps")")"
  mkdir -p "$DATA/icons/hicolor/$size/apps"
  cp "$apps/audiocraft.png" "$DATA/icons/hicolor/$size/apps/audiocraft.png"
  chmod 644 "$DATA/icons/hicolor/$size/apps/audiocraft.png"
done

# the desktop entry runs the installed program by its full path (\, & and | in the path are
# escaped first: sed reads them as commands in a replacement)
EXE="$(printf '%s' "$BIN/audiocraft" | sed 's/[\\&|]/\\&/g')"
sed "s|^Exec=.*|Exec=\"$EXE\" %F|" "$HERE/audiocraft.desktop" > "$DATA/applications/audiocraft.desktop"
chmod 644 "$DATA/applications/audiocraft.desktop"

# refresh the menus' and the icon theme's caches where the desktop keeps them
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$DATA/applications" >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -f -t "$DATA/icons/hicolor" >/dev/null 2>&1 || true
fi
if command -v kbuildsycoca6 >/dev/null 2>&1; then
  kbuildsycoca6 >/dev/null 2>&1 || true
elif command -v kbuildsycoca5 >/dev/null 2>&1; then
  kbuildsycoca5 >/dev/null 2>&1 || true
fi

echo "AudioCraft is installed: $BIN/audiocraft"
echo "It is in the app menu with its icon (log out and in again if the menu has not caught up)."
