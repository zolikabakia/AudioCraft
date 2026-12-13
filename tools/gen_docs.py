"""Regenerate docs/COMMANDS.md from the app's --list-commands JSON."""

import json
import pathlib
import subprocess

raw = subprocess.check_output(
    ["cargo", "run", "--quiet", "--target-dir", "../AudioCraft-build/alt", "--", "--list-commands"],
    stderr=subprocess.DEVNULL,
    text=True,
)
rows = json.loads(raw)
path = pathlib.Path("docs/COMMANDS.md")
text = path.read_text(encoding="utf-8")
lines = text.splitlines()
start = next(i for i, line in enumerate(lines) if line.startswith("| ID |"))
newline = "\r\n" if "\r\n" in text else "\n"


def cell(value: object) -> str:
    return str(value).replace("|", "\\|").replace("\r", " ").replace("\n", " ")


out = lines[:start]
out += ["| ID | Title | Shortcut | What it does |", "|---|---|---|---|"]
for row in rows:
    out.append(
        f"| `{cell(row['id'])}` | {cell(row['title'])} | {cell(row['shortcut'])} | {cell(row['doc'])} |"
    )
path.write_text(newline.join(out) + newline, encoding="utf-8", newline="")
print(f"wrote {len(rows)} commands")
