#!/usr/bin/env python3
"""Write THIRD-PARTY-LICENSES.txt: every crate AudioCraft is built from, with its licence,
and the licence and notice texts each one ships, plus the vendored notices (SoundCraft,
Lucide, craft-libs). Every package copies it beside the program (REVIEW item 168).

    python scripts/third-party-licenses.py OUT.txt
    python scripts/third-party-licenses.py --check-only LOCKFILE LICENCES.txt

It reads `cargo metadata` (offline, from vendor/), so it needs nothing from the network. Both
fail ("not listed: ...") when a crate of the lock file is missing from the list; `--check-only`
only checks a list written before, against LOCKFILE.
"""
import hashlib
import json
import pathlib
import subprocess
import sys

APP = pathlib.Path(__file__).resolve().parent.parent

# licence and notice files a crate may ship
NAMES = ("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT", "AUTHORS", "UNLICENSE")
# the vendored notices that are not crates of their own
VENDOR_NOTICES = [
    "vendor/SOUNDCRAFT-NOTICE",
    "vendor/SOUNDCRAFT-ATTRIBUTION.md",
    "vendor/SOUNDCRAFT-LICENSE-APACHE",
    "vendor/SOUNDCRAFT-LICENSE-MIT",
    "vendor/LICENSE-lucide.txt",
    "vendor/craft-libs/NOTICE",
    "vendor/craft-libs/ATTRIBUTION.md",
]

# the standard texts, for crates that name a licence but ship no file of their own
MIT = """MIT License

Permission is hereby granted, free of charge, to any person obtaining a copy of this software
and associated documentation files (the "Software"), to deal in the Software without
restriction, including without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the
Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or
substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING
BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM,
DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
"""
APACHE_TEXT = "vendor/craft-libs/LICENSE-APACHE"


def licence_files(folder: pathlib.Path):
    out = []
    if not folder.is_dir():
        return out
    for f in sorted(folder.iterdir()):
        if f.is_file() and f.name.upper().startswith(NAMES):
            try:
                out.append((f.name, f.read_text(encoding="utf-8", errors="replace")))
            except OSError:
                pass
    return out


def unlisted(lock_text, listed):
    """The crates `lock_text` (a Cargo.lock) names that `listed` lacks (AudioCraft aside)."""
    locked = {l[len('name = "'):-1] for l in lock_text.splitlines() if l.startswith('name = "')}
    return sorted(locked - set(listed) - {"audiocraft"})


def check(lock_text, listed):
    """Exit with the crates not listed, if any (REVIEW item 168: the packages are built only
    when every crate is listed)."""
    missing = unlisted(lock_text, listed)
    if missing:
        sys.exit(f"not listed: {', '.join(missing)}")


def listed_in(text):
    """The crates a written list names: its "name version: licence" lines, before the notices."""
    head = text.split("\n\nVendored notices", 1)[0]
    return {l.split(" ", 1)[0] for l in head.splitlines() if ": " in l and len(l.split(" ", 2)) == 3}


def main():
    if len(sys.argv) == 4 and sys.argv[1] == "--check-only":
        lock, written = (pathlib.Path(a).read_text(encoding="utf-8") for a in sys.argv[2:])
        check(lock, listed_in(written))
        print("every locked crate is listed")
        return
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    out = pathlib.Path(sys.argv[1])
    meta = json.loads(
        subprocess.run(
            ["cargo", "metadata", "--offline", "--locked", "--format-version", "1"],
            cwd=APP, check=True, capture_output=True,
        ).stdout
    )
    root_id = (meta.get("resolve") or {}).get("root")
    packages = sorted(
        (p for p in meta["packages"] if p["id"] != root_id),
        key=lambda p: (p["name"].lower(), p["version"]),
    )
    # identical texts are printed once, with every crate that ships them
    texts = {}
    rows = []
    for p in packages:
        folder = pathlib.Path(p["manifest_path"]).parent
        lic = p.get("license") or (f"see {p['license_file']}" if p.get("license_file") else "not stated")
        keys = []
        for name, text in licence_files(folder):
            k = hashlib.sha256(text.strip().encode("utf-8")).hexdigest()[:12]
            texts.setdefault(k, (name, text, []))[2].append(f"{p['name']} {p['version']}")
            keys.append(k)
        rows.append((p["name"], p["version"], lic, keys))

    with open(out, "w", encoding="utf-8", newline="\n") as w:
        w.write("AudioCraft: third-party software\n")
        w.write("================================\n\n")
        w.write("AudioCraft is built from the crates below (Rust libraries, linked into the program).\n")
        w.write("Each line names the crate, its version and its licence; the full licence and notice\n")
        w.write("texts follow, each printed once with the crates that ship it.\n\n")
        for name, ver, lic, keys in rows:
            ref = f"  [texts: {', '.join(keys)}]" if keys else ""
            w.write(f"{name} {ver}: {lic}{ref}\n")
        w.write("\n\nVendored notices\n================\n")
        for rel in VENDOR_NOTICES:
            f = APP / rel
            if f.is_file():
                w.write(f"\n--- {rel} ---\n\n")
                w.write(f.read_text(encoding="utf-8", errors="replace").rstrip() + "\n")
        w.write("\n\nStandard licence texts\n======================\n")
        w.write("(for the crates above that name these licences without shipping a file of their own)\n")
        w.write("\n--- MIT ---\n\n" + MIT)
        apache = APP / APACHE_TEXT
        if apache.is_file():
            w.write("\n--- Apache-2.0 ---\n\n" + apache.read_text(encoding="utf-8", errors="replace").rstrip() + "\n")
        w.write("\n\nLicence and notice texts\n========================\n")
        for k, (name, text, who) in sorted(texts.items(), key=lambda t: t[1][2][0].lower()):
            w.write(f"\n--- [{k}] {name}, shipped by: {', '.join(who)} ---\n\n")
            w.write(text.rstrip() + "\n")
    check((APP / "Cargo.lock").read_text(encoding="utf-8"), [name for name, _, _, _ in rows])
    print(f"{len(rows)} crates, {len(texts)} licence texts -> {out}")


if __name__ == "__main__":
    main()
