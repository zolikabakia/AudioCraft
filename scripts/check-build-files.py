#!/usr/bin/env python3
"""Check that this folder holds everything its build reads.

Every `path = "..."` dependency in the Cargo manifests, the vendored crates folder that
`.cargo/config.toml` points Cargo at, and every entry of `build-files.txt` (what a packaged copy
of the folder gets) must exist inside the folder. Prints what is missing or outside, and exits 1
when anything is.

    python scripts/check-build-files.py
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
problems = []


def inside(p: pathlib.Path) -> bool:
    try:
        p.resolve().relative_to(ROOT)
        return True
    except ValueError:
        return False


def check_manifest(manifest: pathlib.Path) -> None:
    text = manifest.read_text(encoding="utf-8")
    for m in re.finditer(r'path\s*=\s*"([^"]+)"', text):
        dep = (manifest.parent / m.group(1)).resolve()
        rel = manifest.relative_to(ROOT)
        if not inside(dep):
            problems.append(f"{rel}: {m.group(1)} is outside the folder")
        elif not (dep / "Cargo.toml").is_file():
            problems.append(f"{rel}: {m.group(1)} has no Cargo.toml")


check_manifest(ROOT / "Cargo.toml")
tools = ROOT / "tools"
for extra in tools.glob("*/Cargo.toml") if tools.is_dir() else []:
    check_manifest(extra)

# the vendored crates Cargo builds from offline
config = ROOT / ".cargo" / "config.toml"
if not config.is_file():
    problems.append(".cargo/config.toml is missing (Cargo would download the crates)")
else:
    for m in re.finditer(r'directory\s*=\s*"([^"]+)"', config.read_text(encoding="utf-8")):
        d = ROOT / m.group(1)
        if not inside(d) or not d.is_dir() or not any(d.iterdir()):
            problems.append(f".cargo/config.toml: {m.group(1)} is missing or empty")

# the vendored craft-libs workspace must be whole: its crates inherit from its Cargo.toml
ws = ROOT / "vendor" / "craft-libs" / "Cargo.toml"
if not ws.is_file():
    problems.append("vendor/craft-libs/Cargo.toml (the craft-libs workspace) is missing")

# what a packaged copy gets
listing = ROOT / "build-files.txt"
if listing.is_file():
    for line in listing.read_text(encoding="utf-8").splitlines():
        entry = line.strip()
        if not entry or entry.startswith("#") or entry.startswith("!") or "*" in entry:
            continue
        if not (ROOT / entry.rstrip("/")).exists():
            problems.append(f"build-files.txt: {entry} does not exist")

if problems:
    print("The folder does not hold everything its build reads:")
    for p in problems:
        print("  -", p)
    sys.exit(1)
print("OK: every path the build reads is inside", ROOT.name)
