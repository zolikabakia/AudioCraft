#!/usr/bin/env python3
"""Build the AudioCraft installer for Windows: dist/windows/AudioCraft-<version>-setup.exe.

    python scripts/build-windows-installer.py            (builds the release first)
    python scripts/build-windows-installer.py --no-build (uses target/release as it is)

The installer (installer/, a small Rust program) carries AudioCraft, its FFmpeg and the
licences, compressed. It installs for the current user into %LOCALAPPDATA%\\Programs\\AudioCraft
(no administrator rights), adds a Start menu entry and a desktop shortcut, and registers an
uninstaller under Settings > Apps. Everything builds offline from this folder.
"""
import os
import pathlib
import re
import shutil
import subprocess
import sys

APP = pathlib.Path(__file__).resolve().parent.parent
# where cargo puts the release: CARGO_TARGET_DIR when set, as the Linux and macOS scripts do
# (else an older audiocraft.exe in target/release was packed; REVIEW item 166)
TARGET = pathlib.Path(os.environ.get("CARGO_TARGET_DIR") or (APP / "target"))
if not TARGET.is_absolute():
    TARGET = APP / TARGET
REL = TARGET / "release"
# the bundled FFmpeg's hash, from vendor/ffmpeg/NOTICE.md
FFMPEG_SHA256 = "674099b77826e5619ad4d953d910e4ad0cc693eae4c881c1a5a7fe97917c0bb2"
PAYLOAD = APP / "target" / "installer-payload"
DIST = APP / "dist" / "windows"


def run(cmd, **kw):
    print("+", " ".join(str(c) for c in cmd), flush=True)
    subprocess.run(cmd, check=True, **kw)


def version() -> str:
    text = (APP / "Cargo.toml").read_text(encoding="utf-8")
    m = re.search(r'^version\s*=\s*"([^"]+)"', text, re.M)
    if not m:
        sys.exit("Cargo.toml has no version")
    return m.group(1)


def main():
    if sys.platform != "win32":
        sys.exit("The Windows installer is built on Windows.")
    ver = version()
    if "--no-build" not in sys.argv:
        run(["cargo", "build", "--release", "--offline", "--locked"], cwd=APP)
    exe = REL / "audiocraft.exe"
    if not exe.is_file():
        sys.exit(f"{exe} is missing: build the release first")

    # what gets installed, laid out as in the install folder
    if PAYLOAD.exists():
        shutil.rmtree(PAYLOAD)
    PAYLOAD.mkdir(parents=True)
    shutil.copy2(exe, PAYLOAD / "audiocraft.exe")
    ff = APP / "vendor" / "ffmpeg"
    if (ff / "bin" / "ffmpeg.exe").is_file():
        import hashlib
        got = hashlib.sha256((ff / "bin" / "ffmpeg.exe").read_bytes()).hexdigest()
        if got != FFMPEG_SHA256:
            sys.exit(f"vendor/ffmpeg/bin/ffmpeg.exe is not the build vendor/ffmpeg/NOTICE.md names (sha256 {got})")
        (PAYLOAD / "vendor" / "ffmpeg" / "bin").mkdir(parents=True)
        shutil.copy2(ff / "bin" / "ffmpeg.exe", PAYLOAD / "vendor" / "ffmpeg" / "bin" / "ffmpeg.exe")
        for f in ["LICENSE.txt", "COPYING.GPLv3.txt", "NOTICE.md"]:
            if (ff / f).is_file():
                shutil.copy2(ff / f, PAYLOAD / "vendor" / "ffmpeg" / f)
    else:
        print("note: vendor/ffmpeg/bin/ffmpeg.exe is not here; the installer goes without FFmpeg (video and MP3/AAC export need it)")
    for f in ["LICENSE", "README.md", "CHANGELOG.md"]:
        shutil.copy2(APP / f, PAYLOAD / f)
    # every crate's licence and the vendored notices (REVIEW item 168)
    run([sys.executable, str(APP / "scripts" / "third-party-licenses.py"), str(PAYLOAD / "THIRD-PARTY-LICENSES.txt")], cwd=APP)
    lic = PAYLOAD / "licenses"
    lic.mkdir()
    for f in (APP / "vendor").glob("*"):
        if f.is_file() and ("LICENSE" in f.name.upper() or "NOTICE" in f.name.upper() or "ATTRIBUTION" in f.name.upper()):
            shutil.copy2(f, lic / f.name)
    if (APP / "docs" / "COMMANDS.md").is_file():
        shutil.copy2(APP / "docs" / "COMMANDS.md", PAYLOAD / "COMMANDS.md")
    (PAYLOAD / "version.txt").write_text(ver, encoding="utf-8")

    env = dict(os.environ, AC_PAYLOAD=str(PAYLOAD))
    run(["cargo", "build", "--release", "--offline", "--locked", "--target-dir", str(APP / "target" / "installer")],
        cwd=APP / "installer", env=env)
    built = APP / "target" / "installer" / "release" / "audiocraft-setup.exe"
    DIST.mkdir(parents=True, exist_ok=True)
    out = DIST / f"AudioCraft-{ver}-setup.exe"
    shutil.copy2(built, out)
    size = out.stat().st_size / (1024 * 1024)
    print(f"\nWindows installer ready: {out} ({size:.1f} MB)")


if __name__ == "__main__":
    main()
