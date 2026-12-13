#!/usr/bin/env python3
"""Put two `audiocraft --bench OUT` runs side by side (for example Windows and Linux on one
computer) as a Markdown page.

    python scripts/compare-bench.py windows.tsv linux.tsv [--names Windows Linux] > docs/PERFORMANCE-WINDOWS-LINUX.md
"""
import sys


def read(path):
    machine, rows = "", {}
    order = []
    for line in open(path, encoding="utf-8"):
        line = line.rstrip("\n")
        if line.startswith("#"):
            machine = line[1:].strip()
            continue
        f = line.split("\t")
        if len(f) < 4:
            continue
        key = (f[0], f[1])
        rows[key] = float(f[2])
        order.append(key)
    return machine, rows, order


def main():
    args = [a for a in sys.argv[1:]]
    names = ["A", "B"]
    if "--names" in args:
        i = args.index("--names")
        names = args[i + 1:i + 3]
        # two names, neither an option (REVIEW item 588: one name ended in a traceback)
        if len(names) != 2 or any(n.startswith("--") for n in names):
            sys.exit("--names needs two names.\n" + __doc__)
        args = args[:i] + args[i + 3:]
    if len(args) != 2:
        sys.exit(__doc__)
    (ma, a, order), (mb, b, _) = read(args[0]), read(args[1])
    na, nb = names
    print(f"# AudioCraft speed: {na} and {nb}\n")
    print(f"- {na}: {ma}")
    print(f"- {nb}: {mb}\n")
    print(
        "Each effect plays 10 s of stereo at 48 kHz in 512-frame buffers; the offline jobs work on "
        "15 s of stereo. Best of three runs, release builds. Lower is faster. The ratio is "
        f"{nb}'s time divided by {na}'s: below 1 means {nb} is faster.\n"
    )
    print(f"| Job | Code | {na} (ms) | {nb} (ms) | {nb} / {na} |")
    print("|---|---|---:|---:|---:|")
    ratios = []
    for key in order:
        if key not in b:
            continue
        ta, tb = a[key], b[key]
        r = tb / ta if ta > 0 else float("nan")
        if ta > 1.0:
            ratios.append(r)
        print(f"| {key[0]} | {key[1]} | {ta:.1f} | {tb:.1f} | {r:.2f} |")
    if ratios:
        ratios.sort()
        med = ratios[len(ratios) // 2]
        tot_a = sum(a[k] for k in order if k in b)
        tot_b = sum(b[k] for k in order if k in b)
        print(f"\n**Overall:** the median ratio is {med:.2f}; all jobs together take {tot_a:.0f} ms on {na} and {tot_b:.0f} ms on {nb} ({tot_b / tot_a:.2f}).")


if __name__ == "__main__":
    main()
