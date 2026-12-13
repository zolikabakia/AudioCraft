"""Print AudioCraft's menu tree (menu bar, Effects/Favorites/Window menus, panel ≡ menus) as a
Markdown list, read from the source, plus the commands no menu reaches.
Usage: python tools/system_map.py > docs/MENU_TREE.md"""
import json, pathlib, re, subprocess

root = pathlib.Path(__file__).resolve().parent.parent
src = root / "src"

ITEM_RES = [
    (re.compile(r'menu_cmd_check\(ui, [^,]+, [^,]+, "([^"]+)", "([^"]+)"'), "cmd"),
    (re.compile(r'menu_cmd\(ui, [^,]+, "([^"]+)", "([^"]+)"'), "cmd"),
    (re.compile(r'\bmi\(ui, "([^"]+)", "([^"]*)"\)'), "mi"),
    (re.compile(r'(?:check_item|radio_item)\(ui, [^,]+, [^,]+, "([^"]+)"'), "mark"),
    (re.compile(r'check_toggle\(ui, &mut [^,]+, "([^"]+)"'), "mark"),
    (re.compile(r'req\(ui, "([^"]+)", "[^"]*", "([^"]+)"'), "cmd"),
    (re.compile(r'ui\.add_enabled\(false, egui::Button::new\("([^"]+)"\)'), "off"),
    (re.compile(r'(?:ui\.button|egui::Button::new)\("([^"]+)"\)'), "btn"),
]
TUPLE = re.compile(r'^\s*\("([^"]+)", "([a-z_]+\.[a-z_0-9.]+)"')
MENU = re.compile(r'(?:ui|row)\.menu_button\("([^"]+)"')
SUB = {"self.effects_menu(ui)": "→ Effects menu (below)", "self.favorites_menu(ui)": "→ Favorites menu (below)", "self.window_menu(ui)": "→ Window menu (below)", "self.markers_menu(ui": "→ the marker commands (Add, Next, Previous, Rename, Delete, Export, Import)", "self.effect_menu(ui": "→ the effect list (all built-in effects by category, VST3, CLAP)"}

try:
    cmds = {c["id"]: c for c in json.loads(subprocess.check_output([str(root / "../AudioCraft-build/alt/debug/audiocraft.exe"), "--list-commands"], text=True))}
except Exception:
    cmds = {}
reached = set()


def tree(path, start_pat, title):
    lines = (src / path).read_text(encoding="utf-8").split("\n")
    s = next(i for i, l in enumerate(lines) if re.search(start_pat, l))
    base = len(lines[s]) - len(lines[s].lstrip())
    out = [f"### {title}", ""]
    stack = []  # indents of open menus
    for l in lines[s + 1 :]:
        if l.strip() and len(l) - len(l.lstrip()) <= base and l.strip().startswith(("}", "pub fn", "fn ")):
            break
        ind = len(l) - len(l.lstrip())
        while stack and ind <= stack[-1]:
            stack.pop()
        depth = len(stack)
        pad = "  " * depth
        m = MENU.search(l)
        if m:
            out.append(f"{pad}- **{m.group(1)}** ▸")
            for k, v in SUB.items():
                if k in l:
                    out.append(f"{pad}  - {v}")
            if l.rstrip().endswith("{"):
                stack.append(ind)
            continue
        for k, v in SUB.items():
            if k in l:
                out.append(f"{pad}- {v}")
        t = TUPLE.match(l)
        if t and (not cmds or t.group(2) in cmds):
            reached.add(t.group(2))
            out.append(f"{pad}- {t.group(1)} `{t.group(2)}`")
            continue
        for rx, kind in ITEM_RES:
            for mm in rx.finditer(l):
                label = mm.group(1)
                if kind == "cmd":
                    reached.add(mm.group(2))
                    out.append(f"{pad}- {label} `{mm.group(2)}`")
                elif kind == "off":
                    out.append(f"{pad}- {label} *(shown greyed: not available)*")
                else:
                    out.append(f"{pad}- {label}")
            if any(rx.search(l) for rx, _ in ITEM_RES[:1]):
                break
    # drop exact duplicate consecutive lines (a line can match two patterns)
    dedup = [x for i, x in enumerate(out) if i == 0 or x != out[i - 1]]
    return "\n".join(dedup) + "\n"


parts = [
    "# AudioCraft menu tree",
    "",
    "Generated from the source by `tools/system_map.py` (labels and command ids as the menus show them).",
    "",
    tree("layout.rs", r"fn menu_bar\(", "Menu bar"),
    tree("menus.rs", r"pub fn effects_menu\(", "Effects menu"),
    tree("layout.rs", r"fn favorites_menu\(", "Favorites menu"),
    tree("dock.rs", r"pub fn window_menu\(", "Window menu"),
    tree("theme.rs", r"^fn panel_menu\(", "Panel ≡ menus (each panel's header)"),
]
if cmds:
    # a menu item that runs its action directly has no id in the tree: match it by its name
    def norm(s):
        return s.lower().replace("...", "").replace("**", "").replace(" ▸", "").strip()

    labels = set()
    for x in "\n".join(parts).split("\n"):
        if "- " in x:
            labels.add(norm(x.split("- ", 1)[1].split(" `")[0]))
    rest = [c for i, c in cmds.items() if i not in reached and norm(c["title"]) not in labels and not i.startswith(("effect.", "favorite."))]
    parts.append("### Commands reached without a menu entry (shortcut, Command Palette, panel buttons)\n")
    for c in rest:
        sc = f" ({c['shortcut']})" if c["shortcut"] else ""
        parts.append(f"- {c['title']}{sc} `{c['id']}`")
print("\n".join(parts))
