"""Text-only comparison of two screenshots: sizes, colour histograms and edge profiles.

Usage: python tools/compare.py A.png B.png [columns]
"""
import sys
from PIL import Image


def load(path):
    im = Image.open(path).convert("RGB")
    return im


def hx(rgb):
    return "#%02x%02x%02x" % rgb


def profile(im, label, cols=24):
    w, h = im.size
    small = im.resize((cols, 24), Image.Resampling.BOX)
    px = small.load()
    print(f"{label}: {w}x{h}")
    for y in range(24):
        print("".join(f"{hx(px[x, y])} " for x in range(cols)))
    print()


def edges(im, label):
    w, h = im.size
    px = im.load()
    # average brightness by row / column, report strongest transitions
    rows = [sum(sum(px[x, y]) for x in range(0, w, max(1, w // 200))) / (3 * len(range(0, w, max(1, w // 200)))) for y in range(h)]
    cols = [sum(sum(px[x, y]) for y in range(0, h, max(1, h // 200))) / (3 * len(range(0, h, max(1, h // 200)))) for x in range(w)]
    def jumps(vals, n):
        out = []
        for i in range(1, len(vals)):
            d = vals[i] - vals[i - 1]
            if abs(d) > 8:
                out.append((i, round(d, 1)))
        out.sort(key=lambda p: -abs(p[1]))
        return out[:n]
    print(f"{label} strongest row edges:", jumps(rows, 12))
    print(f"{label} strongest col edges:", jumps(cols, 12))


a = load(sys.argv[1])
b = load(sys.argv[2])
profile(a, "A " + sys.argv[1])
profile(b, "B " + sys.argv[2])
edges(a, "A")
edges(b, "B")
