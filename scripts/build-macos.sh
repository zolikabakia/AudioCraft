#!/usr/bin/env bash
# Build AudioCraft for macOS: dist/macos/AudioCraft-<version>-macos-<arch>.dmg holding
# AudioCraft.app beside a shortcut to Applications. Runs only on a Mac (the linker, hdiutil and
# codesign exist only there). It builds for the Mac's own processor (Apple silicon: arm64,
# Intel: x86_64); .github/workflows/build-macos.yml runs it on both kinds of GitHub Mac.
#
#   bash scripts/build-macos.sh             builds the release first
#   bash scripts/build-macos.sh --no-build  packs the release that is already built
#
# Needs Rust 1.95 or newer and the Xcode command-line tools (xcode-select --install). The app is
# signed ad hoc (Apple silicon refuses unsigned programs); with no Developer ID it opens the
# first time with right-click > Open. FFmpeg is not bundled: install it (brew install ffmpeg)
# for the formats AudioCraft hands to FFmpeg.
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
    <key>CFBundleDocumentTypes</key>
    <array>
        <dict>
            <key>CFBundleTypeName</key><string>Audio file</string>
            <key>CFBundleTypeExtensions</key>
            <array><string>wav</string><string>flac</string><string>mp3</string><string>ogg</string><string>aif</string><string>aiff</string><string>m4a</string></array>
            <key>CFBundleTypeRole</key><string>Editor</string>
        </dict>
        <dict>
            <key>CFBundleTypeName</key><string>Multitrack session</string>
            <key>CFBundleTypeExtensions</key><array><string>sesx</string></array>
            <key>CFBundleTypeRole</key><string>Editor</string>
        </dict>
    </array>
</dict>
</plist>
PLIST

codesign --force --deep --sign "${SIGN_IDENTITY:--}" "$APP"

STAGE="$WORK/stage"
mkdir -p "$STAGE"
cp -R "$APP" "$STAGE/"
ln -s /Applications "$STAGE/Applications"
mkdir -p dist/macos
TARGET="dist/macos/AudioCraft-$VERSION-macos-$ARCH.dmg"
rm -f "$TARGET"
hdiutil create -volname "AudioCraft" -srcfolder "$STAGE" -ov -format UDZO "$TARGET"
echo
echo "macOS package ready: $ROOT/$TARGET"
