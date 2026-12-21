#!/usr/bin/env bash
# Build AudioCraft as an AppImage: target/dist/AudioCraft-<version>-x86_64.AppImage, one file that
# runs on most Linux desktops (chmod +x it, then start it).
#
#   bash scripts/build-appimage.sh             builds the release first (scripts/build-linux.sh)
#   bash scripts/build-appimage.sh --no-build  packs the release that is already built
#
# It uses tools/appimage/appimagetool-x86_64.AppImage and tools/appimage/runtime-x86_64 (the
# official AppImage tools, see tools/appimage/SOURCE.md, kept so nothing is downloaded). appimagetool
# is unpacked and run from its folder, so FUSE is not needed to build. Set CARGO_TARGET_DIR as
# for build-linux.sh.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

VERSION="$(sed -n 's/^version *= *"\([^"]*\)".*/\1/p' Cargo.toml | head -n1)"
OUT="${CARGO_TARGET_DIR:-target}/release"
TOOL="$ROOT/tools/appimage/appimagetool-x86_64.AppImage"
RUNTIME="$ROOT/tools/appimage/runtime-x86_64"
for need in "$TOOL" "$RUNTIME"; do
  if [ ! -f "$need" ]; then
    echo "$need is missing (the AppImage tools are kept in tools/appimage)." >&2
    exit 1
  fi
done
# the tools are the files tools/appimage/SOURCE.md describes, or nothing is built (REVIEW 179)
if ! (cd "$ROOT/tools/appimage" && sha256sum -c --quiet SHA256SUMS); then
  echo "The AppImage tools in tools/appimage do not match SHA256SUMS (see tools/appimage/SOURCE.md)." >&2
  exit 1
fi

if [ "${1:-}" != "--no-build" ]; then
  bash scripts/build-linux.sh --no-deps
fi
if [ ! -x "$OUT/audiocraft" ]; then
  echo "$OUT/audiocraft is missing: build the release first (bash scripts/build-linux.sh)." >&2
  exit 1
fi

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
APPDIR="$WORK/AudioCraft.AppDir"
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" "$APPDIR/usr/share/metainfo"

cp "$OUT/audiocraft" "$APPDIR/usr/bin/audiocraft"
chmod +x "$APPDIR/usr/bin/audiocraft"
cp "$OUT/audiocraft.desktop" "$APPDIR/audiocraft.desktop"
cp "$OUT/audiocraft.desktop" "$APPDIR/usr/share/applications/audiocraft.desktop"
cp "$OUT/audiocraft.png" "$APPDIR/audiocraft.png"
cp "$OUT/audiocraft.png" "$APPDIR/.DirIcon"
if [ -d "$OUT/icons" ]; then
  mkdir -p "$APPDIR/usr/share"
  cp -r "$OUT/icons" "$APPDIR/usr/share/icons"
fi
mkdir -p "$APPDIR/usr/share/doc/audiocraft"
cp README.md LICENSE CHANGELOG.md "$APPDIR/usr/share/doc/audiocraft/"
# every crate's licence and the vendored notices (REVIEW item 168)
python3 scripts/third-party-licenses.py "$APPDIR/usr/share/doc/audiocraft/THIRD-PARTY-LICENSES.txt"
# the runtime that starts the AppImage: its parts and their licences (libfuse is LGPL-2.1)
cp tools/appimage/SOURCE.md "$APPDIR/usr/share/doc/audiocraft/APPIMAGE-RUNTIME.md"

# AppStream metadata, so software centres and appimagetool know what this is
cat > "$APPDIR/usr/share/metainfo/audiocraft.appdata.xml" <<XML
<?xml version="1.0" encoding="UTF-8"?>
<component type="desktop-application">
  <id>audiocraft</id>
  <metadata_license>MIT</metadata_license>
  <project_license>MIT</project_license>
  <name>AudioCraft</name>
  <summary>Audio editor and multitrack mixer</summary>
  <description>
    <p>Waveform editing, a multitrack editor and mixer, effects, spectral display and recording.</p>
  </description>
  <launchable type="desktop-id">audiocraft.desktop</launchable>
  <releases>
    <release version="$VERSION"/>
  </releases>
  <content_rating type="oars-1.1"/>
</component>
XML

# the program inside the AppImage starts from here
cat > "$APPDIR/AppRun" <<'RUN'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
export XDG_DATA_DIRS="$HERE/usr/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
exec "$HERE/usr/bin/audiocraft" "$@"
RUN
chmod +x "$APPDIR/AppRun"

# appimagetool is itself an AppImage: unpacked, it runs without FUSE
cp "$TOOL" "$WORK/appimagetool"
chmod +x "$WORK/appimagetool"
(cd "$WORK" && ./appimagetool --appimage-extract >/dev/null)

mkdir -p target/dist
TARGET="target/dist/AudioCraft-$VERSION-x86_64.AppImage"
rm -f "$TARGET"
ARCH=x86_64 "$WORK/squashfs-root/AppRun" --no-appstream --runtime-file "$RUNTIME" "$APPDIR" "$TARGET"
chmod +x "$TARGET"
echo
echo "AppImage ready: $ROOT/$TARGET"
echo "Run it with: chmod +x $TARGET && ./$TARGET"
