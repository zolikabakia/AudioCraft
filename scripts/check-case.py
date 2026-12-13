#!/usr/bin/env python3
"""Find file paths the build names in a different letter case than the file has.

Windows and macOS find `Icon.png` when the code says `icon.png`; Linux does not, so the build
fails there only. Checks `include_bytes!`, `include_str!` and `#[path]` in the app's sources and
the paths build.rs reads, against the real names on disk.

    python scripts/check-case.py
"""

import os
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
PAT = re.compile(r'(?:include_bytes!|include_str!)\(\s*(?:concat!\(\s*env!\("CARGO_MANIFEST_DIR"\)\s*,\s*)?"([^"]+)"')
PATH_ATTR = re.compile(r'#\[path\s*=\s*"([^"]+)"\]')
STR = re.compile(r'"((?:assets|icons|packaging|fonts|src|vendor|docs)/[^"]+)"')


def exact(p: pathlib.Path) -> bool:
    """Whether `p` exists with every part in exactly this case. The path is made absolute as
    written: `resolve()` returned the case on disk on Windows, so every path matched (REVIEW
    item 577)."""
    p = pathlib.Path(os.path.normpath(os.path.abspath(p)))
    parts = p.parts
    cur = pathlib.Path(parts[0])
    for part in parts[1:]:
        try:
            names = os.listdir(cur)
        except OSError:
            return False
        if part not in names:
            return False
        cur = cur / part
    return True


problems = []
for f in list((ROOT / "src").rglob("*.rs")) + [ROOT / "build.rs"]:
    text = f.read_text(encoding="utf-8", errors="replace")
    for m in PAT.finditer(text):
        raw = m.group(1)
        base = ROOT if "CARGO_MANIFEST_DIR" in m.group(0) else f.parent
        target = base / raw.lstrip("/")
        if target.exists() and not exact(target):
            problems.append(f"{f.relative_to(ROOT)}: {raw} differs in case from the file on disk")
        elif not target.exists():
            problems.append(f"{f.relative_to(ROOT)}: {raw} does not exist")
    for m in PATH_ATTR.finditer(text):
        target = f.parent / m.group(1)
        if not exact(target):
            problems.append(f"{f.relative_to(ROOT)}: #[path] {m.group(1)} not found in this case")
    if f.name == "build.rs":
        for m in STR.finditer(text):
            target = ROOT / m.group(1)
            if target.exists() and not exact(target):
                problems.append(f"build.rs: {m.group(1)} differs in case from the file on disk")

# every `mod x;` needs x.rs or x/mod.rs in lower case as written
for f in (ROOT / "src").rglob("*.rs"):
    text = f.read_text(encoding="utf-8", errors="replace")
    for m in re.finditer(r'^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z0-9_]+)\s*;', text, re.M):
        name = m.group(1)
        here = f.parent if f.name in ("main.rs", "lib.rs", "mod.rs") else f.parent / f.stem
        if not (exact(here / f"{name}.rs") or exact(here / name / "mod.rs")):
            prev = re.search(r'#\[path[^\]]*\]\s*$', text[: m.start()])
            if not prev:
                problems.append(f"{f.relative_to(ROOT)}: mod {name} has no {name}.rs in this case")

# every .rs file is named by some `mod` (or `#[path]`), so none sits unbuilt (REVIEW item 158)
named = set()
for f in (ROOT / "src").rglob("*.rs"):
    text = f.read_text(encoding="utf-8", errors="replace")
    here = f.parent if f.name in ("main.rs", "lib.rs", "mod.rs") else f.parent / f.stem
    for m in re.finditer(r'^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z0-9_]+)\s*;', text, re.M):
        named.add((here / f"{m.group(1)}.rs").resolve())
        named.add((here / m.group(1) / "mod.rs").resolve())
    for m in re.finditer(r'#\[path\s*=\s*"([^"]+)"\]', text):
        named.add((f.parent / m.group(1)).resolve())
for f in (ROOT / "src").rglob("*.rs"):
    if f.name in ("main.rs", "lib.rs") and f.parent == ROOT / "src":
        continue
    # a build folder left inside src (CACHEDIR.TAG marks one) holds generated code, not ours
    if any((d / "CACHEDIR.TAG").exists() for d in f.parents if ROOT / "src" in d.parents):
        continue
    if f.resolve() not in named:
        problems.append(f"{f.relative_to(ROOT)}: no `mod` names it, so it is never built")

if problems:
    print("Paths Linux would not find:")
    for p in problems:
        print("  -", p)
    sys.exit(1)
print("OK: every embedded path matches the file names' case")
