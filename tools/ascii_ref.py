"""Print a coarse ASCII colour map of a screenshot so a text-only agent can see layout.

Usage: python tools/ascii_ref.py <image> [cols] [rows] [x0 y0 x1 y1]
Legend: . dark  ,: mid-dark  - mid  = light-grey  # near-white
        c cyan/teal b blue y yellow/orange r red g green p purple/magenta
"""
import sys
from PIL import Image


def classify(rgb):
    r, g, b = rgb
    mx, mn = max(rgb), min(rgb)
    v = (r + g + b) / 3
    sat = mx - mn
    if sat > 18:
        if b > r and b > g:
            return "p" if r > g + 15 else "b"
        if g > r and g > b:
            return "c" if b > r + 10 else "g"
        if r > g and g > b:
            return "y" if g > r * 0.55 else "r"
        if r > b and g > b:
            return "y"
        if r > g and b > g:
            return "p"
    if v < 20:
        return " "
    if v < 45:
        return "."
    if v < 70:
        return ","
    if v < 105:
        return ":"
    if v < 150:
        return "-"
    if v < 200:
        return "="
    return "#"


def main():
    path = sys.argv[1]
    cols = int(sys.argv[2]) if len(sys.argv) > 2 else 100
    rows = int(sys.argv[3]) if len(sys.argv) > 3 else 50
    box = None
    if len(sys.argv) > 7:
        box = tuple(int(x) for x in sys.argv[4:8])
    im = Image.open(path).convert("RGB")
    if box:
        im = im.crop(box)
    im = im.resize((cols, rows), Image.Resampling.BOX)
    px = im.load()
    print(f"# {path} {im.size} box={box}")
    for y in range(rows):
        print("".join(classify(px[x, y]) for x in range(cols)))


if __name__ == "__main__":
    main()
