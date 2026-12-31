#!/usr/bin/env python3
"""Check that this folder holds everything its build reads.

Every `path = "..."` dependency in the Cargo manifests, the vendored crates folder that
`.cargo/config.toml` points Cargo at, and every entry of `build-files.txt` (what a packaged copy
of the folder gets) must exist inside the folder. Prints what is missing or outside, and exits 1
when anything is.

    python scripts/check-build-files.py
"""

import fnmatch
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
problems = []
excluded = []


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


def patches(manifest: pathlib.Path) -> dict:
    """The entries of a manifest's [patch.crates-io]: crate name to its path or git revision."""
    section = manifest.read_text(encoding="utf-8").partition("\n[patch.crates-io]\n")[2]
    section = re.split(r"\n\[", section)[0]
    return {m.group(1): m.group(2) for m in re.finditer(r'^([\w-]+)\s*=\s*\{.*?(?:path|rev)\s*=\s*"([^"]+)"', section, re.M)}


# Cargo ignores a dependency's [patch.crates-io], so AudioCraft's own has to name craft-libs' forks
# at the same revisions, and those of its patched copies that AudioCraft's build contains (1.8.0)
if ws.is_file():
    ours, theirs = patches(ROOT / "Cargo.toml"), patches(ws)
    lock = (ROOT / "Cargo.lock").read_text(encoding="utf-8")
    for name, source in theirs.items():
        copy = ws.parent / source / "Cargo.toml"
        if copy.is_file():
            version = re.search(r'^version = "([^"]+)"', copy.read_text(encoding="utf-8"), re.M).group(1)
            wanted = f"vendor/craft-libs/{source}"
            if f'name = "{name}"\nversion = "{version}"\n' in lock and ours.get(name) != wanted:
                problems.append(f'Cargo.toml: [patch.crates-io] needs {name} = {{ path = "{wanted}" }}, as craft-libs has')
        elif name in ours and ours[name] != source:
            problems.append(f"Cargo.toml: [patch.crates-io] has {name} at {ours[name]}, craft-libs at {source}")

# what a packaged copy gets
listing = ROOT / "build-files.txt"
listed = []
if listing.is_file():
    for line in listing.read_text(encoding="utf-8").splitlines():
        entry = line.strip()
        if entry.startswith("!"):
            excluded.append(entry[1:].strip().rstrip("/"))
            continue
        if not entry or entry.startswith("#"):
            continue
        listed.append(entry)
        if "*" in entry:
            continue
        if not (ROOT / entry.rstrip("/")).exists():
            problems.append(f"build-files.txt: {entry} does not exist")
else:
    problems.append("build-files.txt is missing")


def covers(pattern: str, rel: str) -> bool:
    """Whether a build-files.txt entry (a path, a folder or a `*` pattern) takes in `rel`."""
    if "*" in pattern:
        return fnmatch.fnmatch(rel, pattern) or fnmatch.fnmatch(rel, pattern + "/*")
    return rel == pattern or rel.startswith(pattern + "/")


def is_listed(rel: str) -> bool:
    """Whether the packaged copy gets all of `rel` (a file or folder, relative to the root): an
    entry takes it in and no `!` exclusion leaves it out. The whole path counts: `tests/fixtures/`
    listed does not take in `tests/midi` (REVIEW item 582)."""
    rel = rel.strip("/")
    if any(covers(x, rel) for x in excluded):
        return False
    for entry in listed:
        e = entry.rstrip("/")
        if covers(e, rel):
            return True
        # a folder read whose every part is listed: `tests` when only `tests/golden/*.json` and
        # `tests/fixtures/` are under it counts when each existing child is listed
        base = e.split("*")[0].rstrip("/")
        # (an entry whose base is the folder itself counts too: `tests/golden/*.json` lists
        # `tests/golden`; ISSUES #718)
        if (base == rel or base.startswith(rel + "/")) and (ROOT / rel).is_dir():
            return all(is_listed(f"{rel}/{c.name}") for c in (ROOT / rel).iterdir())
    return False


def clean(path: str) -> str:
    """A path as written in code or a script, without a trailing dot or slash."""
    return path.rstrip("./")


# and the other way: what the build, the tests and the scripts read must be in the list
needed = {"Cargo.toml", "Cargo.lock", "build.rs", ".cargo/config.toml", "src", "vendor"}
for f in [ROOT / "build.rs"] + list((ROOT / "src").rglob("*.rs")):
    text = f.read_text(encoding="utf-8", errors="replace")
    # paths from the manifest folder: join("tests").join("golden"), join("packaging/linux")
    for m in re.finditer(r'env!\("CARGO_MANIFEST_DIR"\)\)?\s*\.join\("([^"]+)"\)((?:\s*\.join\("[^"]+"\))*)', text):
        parts = [m.group(1)] + re.findall(r'\.join\("([^"]+)"\)', m.group(2))
        needed.add(clean("/".join(parts)))
    for m in re.finditer(r'"(vendor/[^"]+)"', text):
        needed.add(clean(m.group(1)))
    # any join of a project folder: root.join("tools/appimage/AppRun") (ISSUES #717)
    for m in re.finditer(r'\.join\("((?:tools|installer|packaging|docs|tests)/[^"]+)"\)', text):
        needed.add(clean(m.group(1)))
# the shell and Python build scripts (REVIEW item 444: the .py ones were never looked at)
for script in sorted((ROOT / "scripts").glob("*.sh")) + sorted((ROOT / "scripts").glob("*.py")):
    if script.name == pathlib.Path(__file__).name:
        continue
    text = script.read_text(encoding="utf-8", errors="replace")
    for m in re.finditer(r'\b((?:packaging|docs|vendor|tests|tools|installer)/[\w./-]+)', text):
        needed.add(clean(m.group(1)))
    # paths built from parts after the project folder: APP / "docs" / "COMMANDS.md" and
    # os.path.join(APP, "docs", "COMMANDS.md") (ISSUES #717: only whole "a/b" paths were seen)
    for m in re.finditer(r'\b(?:APP|ROOT|HERE|PROJECT)\s*((?:/\s*"[^"]+"\s*)+)', text):
        needed.add(clean("/".join(re.findall(r'"([^"]+)"', m.group(1)))))
    for m in re.finditer(r'os\.path\.join\(\s*(?:APP|ROOT|HERE|PROJECT)\s*((?:,\s*"[^"]+"\s*)+)\)', text):
        needed.add(clean("/".join(re.findall(r'"([^"]+)"', m.group(1)))))
for rel in sorted(needed):
    # build output (a script's --target-dir) and folders outside the project are no source
    if rel.startswith("..") or rel == "target" or rel.startswith("target/"):
        continue
    if (ROOT / rel).exists() and not is_listed(rel):
        problems.append(f"build-files.txt does not list {rel}, which the build, a test or a script reads")

if problems:
    print("The folder does not hold everything its build reads:")
    for p in problems:
        print("  -", p)
    sys.exit(1)
print("OK: every path the build reads is inside", ROOT.name)
