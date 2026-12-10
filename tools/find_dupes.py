"""Report duplicated code in src/: functions with identical bodies (whitespace and names of the
function aside) and repeated runs of 8+ identical lines. Usage: python tools/find_dupes.py"""
import collections, hashlib, pathlib, re

src = pathlib.Path(__file__).resolve().parent.parent / "src"
fns = collections.defaultdict(list)
runs = collections.defaultdict(list)
for p in sorted(src.glob("*.rs")):
    lines = p.read_text(encoding="utf-8").split("\n")
    # functions: from `fn name(` to the closing brace at the same indent
    for i, l in enumerate(lines):
        m = re.match(r"^(\s*)(pub(\(crate\))? )?fn (\w+)", l)
        if not m:
            continue
        ind = m.group(1)
        for j in range(i + 1, min(i + 400, len(lines))):
            if lines[j] == ind + "}":
                body = "\n".join(x.strip() for x in lines[i + 1 : j] if x.strip() and not x.strip().startswith("//"))
                if body.count("\n") >= 4:
                    fns[hashlib.md5(body.encode()).hexdigest()].append(f"{p.name}:{i + 1} {m.group(4)}")
                break
    # runs of 8 identical (trimmed, non-trivial) lines
    norm = [x.strip() for x in lines]
    for i in range(len(norm) - 8):
        block = norm[i : i + 8]
        if sum(1 for x in block if len(x) > 3 and x not in ("}", "});", "{")) < 7:
            continue
        runs[hashlib.md5("\n".join(block).encode()).hexdigest()].append(f"{p.name}:{i + 1}")

print("== identical function bodies")
for k, v in fns.items():
    if len(v) > 1:
        print("  " + " | ".join(v))
print("== repeated 8-line blocks (first line of each copy)")
seen = set()
for k, v in runs.items():
    if len(v) > 1:
        key = tuple(x.split(":")[0] for x in v)
        print("  " + " | ".join(v))
