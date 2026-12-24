#!/usr/bin/env bash
# Build AudioCraft for macOS: target/dist/macos/AudioCraft-<version>-macos-<arch>.dmg holding
# AudioCraft.app beside a shortcut to Applications. Runs only on a Mac (the linker, hdiutil and
# codesign exist only there). It builds for the Mac's own processor (Apple silicon: arm64,
# Intel: x86_64); the macOS jobs in .github/workflows/build.yml run it on both kinds of GitHub Mac.
#
#   bash scripts/build-macos.sh             builds the release first
#   bash scripts/build-macos.sh --no-build  packs the release that is already built
#
# Needs Rust 1.95 or newer and the Xcode command-line tools (xcode-select --install). The app is
# signed ad hoc (Apple silicon refuses unsigned programs); with no Developer ID it opens the
# first time with right-click > Open. AudioCraft reads every format through CraftLibs; to convert
# the few it can't (WMA, WMV...), File > Convert Unsupported Files uses an FFmpeg you install
# (brew install ffmpeg).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

if [ "$(uname -s)" != "Darwin" ]; then
  echo "The macOS package is built on a Mac." >&2
  exit 1
fi

VERSION="$(sed -n 's/^version *= *"\([^"]*\)".*/\1/p' Cargo.toml | head -n1)"
case "$(uname -m)" in
  arm64) ARCH=arm64 ;;
  *) ARCH=x86_64 ;;
esac
OUT="${CARGO_TARGET_DIR:-target}/release"

if [ "${1:-}" != "--no-build" ]; then
  cargo build --release --offline --locked
fi
if [ ! -x "$OUT/audiocraft" ]; then
  echo "$OUT/audiocraft is missing: build the release first." >&2
  exit 1
fi

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
APP="$WORK/AudioCraft.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$OUT/audiocraft" "$APP/Contents/MacOS/audiocraft"
strip -x "$APP/Contents/MacOS/audiocraft" 2>/dev/null || true
# build.rs writes the icon beside the program
cp "$OUT/audiocraft.icns" "$APP/Contents/Resources/audiocraft.icns"
mkdir -p "$APP/Contents/Resources/doc"
cp README.md LICENSE CHANGELOG.md "$APP/Contents/Resources/doc/"
# every crate's licence and the vendored notices (REVIEW item 168)
python3 scripts/third-party-licenses.py "$APP/Contents/Resources/doc/THIRD-PARTY-LICENSES.txt"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>AudioCraft</string>
    <key>CFBundleDisplayName</key><string>AudioCraft</string>
    <key>CFBundleIdentifier</key><string>app.audiocraft.AudioCraft</string>
    <key>CFBundleVersion</key><string>$VERSION</string>
    <key>CFBundleShortVersionString</key><string>$VERSION</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleExecutable</key><string>audiocraft</string>
    <key>CFBundleIconFile</key><string>audiocraft</string>
    <key>LSMinimumSystemVersion</key><string>11.0</string>
    <key>NSHighResolutionCapable</key><true/>
    <key>NSMicrophoneUsageDescription</key><string>AudioCraft records from your audio input.</string>
</dict>
</plist>
PLIST

# No CFBundleDocumentTypes yet: Finder hands files over as Apple Events (application:openURLs:),
# which AudioCraft now takes (src/finder.rs, ISSUES #624) but which has not been tried on a Mac;
# without it "Open With > AudioCraft" opened an empty editor (REVIEW item 164). The document
# types come back once a file opened from Finder is seen to open.

codesign --force --deep --sign "${SIGN_IDENTITY:--}" "$APP"

STAGE="$WORK/stage"
mkdir -p "$STAGE"
cp -R "$APP" "$STAGE/"
ln -s /Applications "$STAGE/Applications"
mkdir -p target/dist/macos
TARGET="target/dist/macos/AudioCraft-$VERSION-macos-$ARCH.dmg"
rm -f "$TARGET"
hdiutil create -volname "AudioCraft" -srcfolder "$STAGE" -ov -format UDZO "$TARGET"
echo
echo "macOS package ready: $ROOT/$TARGET"
