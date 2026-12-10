"""Builds the old-vs-new comparison sheets in compare/ from screenshots.

old = before the move to the craft-ui library (classic egui widgets and fonts)
new = this build (craft-ui runtime, fonts and dialogs)

Run from app/:  python tools/make_compare.py
"""
from PIL import Image, ImageDraw, ImageFont

OLD_FILE = "../compare/newfile-fixed.png"      # classic New Audio File (labels fixed), before step 7
OLD_MAIN = "../compare/shot-final.png"         # classic main window, Multitrack demo, before step 7
OLD_SESSION = "compare/old-new-session.png"    # classic New Multitrack Session, taken this turn before moving it
NEW_FILE = "compare/new-new-file.png"
NEW_SESSION = "compare/new-new-session.png"
NEW_MAIN = "compare/new-main-multitrack.png"

BG = (245, 245, 245)
INK = (20, 20, 20)


def font(size):
    for name in ["segoeui.ttf", "arial.ttf", "DejaVuSans.ttf"]:
        try:
            return ImageFont.truetype(name, size)
        except OSError:
            pass
    return ImageFont.load_default()


def sheet(rows, out, title, cell_w):
    """rows: list of (row label, old image, new image), all cropped to the same size per row."""
    head = font(30)
    sub = font(22)
    pad = 20
    top = 70
    width = pad * 3 + cell_w * 2
    heights = [max(o.height, n.height) for _, o, n in rows]
    height = top + sum(h + 50 + pad for h in heights) + pad
    img = Image.new("RGB", (width, height), BG)
    d = ImageDraw.Draw(img)
    d.text((pad, 18), title, fill=INK, font=head)
    y = top
    for (label, old, new), h in zip(rows, heights):
        d.text((pad, y + 8), label + "  -  OLD (classic egui)", fill=(160, 40, 40), font=sub)
        d.text((pad * 2 + cell_w, y + 8), label + "  -  NEW (craft-ui library)", fill=(30, 110, 50), font=sub)
        y += 44
        img.paste(old, (pad, y))
        img.paste(new, (pad * 2 + cell_w, y))
        y += h + pad
    img.save(out)
    print(out, img.size)


def crop(path, box):
    return Image.open(path).convert("RGB").crop(box)


# the dialogs: the same window area around the centred dialog
box = (520, 320, 1280, 780)
rows = [
    ("New Audio File", crop(OLD_FILE, box), crop(NEW_FILE, box)),
    ("New Multitrack Session", crop(OLD_SESSION, box), crop(NEW_SESSION, box)),
]
sheet(rows, "compare/dialogs-old-vs-new.png", "AudioCraft dialogs: before and after the craft-ui move", box[2] - box[0])

# the whole window (half size) and a close-up of the header's right side (fonts, menu icons)
full_old = Image.open(OLD_MAIN).convert("RGB")
full_new = Image.open(NEW_MAIN).convert("RGB")
half = (full_old.width // 2, full_old.height // 2)
hdr = (900, 0, 1800, 160)
rows = [
    ("Whole window", full_old.resize(half, Image.LANCZOS), full_new.resize(half, Image.LANCZOS)),
    ("Header close-up", full_old.crop(hdr), full_new.crop(hdr)),
]
sheet(rows, "compare/main-old-vs-new.png", "AudioCraft main window (Multitrack): before and after", half[0])
