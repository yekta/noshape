#!/usr/bin/env python3
"""Moves sizes typed into the screens to the theme's steps, where Classic stays the same to the pixel.

    python3 tools/typed-looks.py [files…]      without files: every screen crate

Run it on your own change when crates/app/tests/style_guard.rs refuses it, or after a rebase that took your side of a
conflict. It rewrites room (gap, padding, margin), small distances from an edge, pictures of parts and tabs, heights
that are one of the five sizes, the narrow columns of ticks and arrows, text sizes and lines, font weights, 1 px lines, shadows, round shapes, square corners and the colours
a role of the theme has in every shipped theme; what needs an eye (heights, rounding, other colours, opacities)
it leaves."""
import glob, os, re, sys

CRATES = ["app-core", "app", "part-studio-ui", "assembly-ui", "drawing-ui", "variable-studio-ui", "feature-studio-ui",
          "history-ui", "release-ui", "start-ui", "preferences-ui"]
PX = r"\((?:gpui_kit::|gpui::)?px\((-?\d[\d.]*)\)\)"
ROOM = re.compile(r"\.(gap|gap_x|gap_y|p|px|py|pl|pr|pt|pb|m|mx|my|ml|mr|mt|mb)" + PX)
PLACE = re.compile(r"\.(top|left|right|bottom)" + PX)
PICTURE = re.compile(r"\.w\((?:gpui_kit::)?px\((70|240)\.0?\)\)\.h\((?:gpui_kit::)?px\((40|136)\.0?\)\)")
TALL = re.compile(r"\.h" + PX)
STEPS = {20: "xs", 28: "sm", 32: "md", 40: "lg", 48: "xl"}
SPACER = re.compile(r"(?<![\w:])div\(\)\.(w|h)" + PX + r"(\.flex_none\(\)|\.flex_shrink_0\(\))?(?=\)|,|;|$)")
WIDE = re.compile(r"\.w" + PX)
SLOTS = {20: "sm", 24: "md", 28: "lg"}
TEXT = re.compile(r"\.text_size" + PX)
LINE = re.compile(r"\.line_height" + PX)
NUM = r"(-?[\d.]+)"
SHADOW = re.compile(r"vec!\[(?:gpui_kit::|gpui::)?BoxShadow \{ color: (?:gpui_kit::)?hsla\(0\.?, 0\.?, 0\.?, " + NUM + r"\), offset: point\(px\(0\.?\), px\(" + NUM
                    + r"\)\), blur_radius: px\(" + NUM + r"\), spread_radius: px\(0\.?\), inset: false \}\]")
KIT_SHADOWS = {".shadow_sm()": "small", ".shadow_md()": "menu", ".shadow_lg()": "large"}
HAIRLINE = re.compile(r"\.(w|h)\((?:gpui_kit::)?px\(1\.0?\)\)")
SQUARE = re.compile(r"\.rounded(_[a-z]+)?\((?:gpui_kit::)?px\(0\.?0?\)\)")
WEIGHT = re.compile(r"(?:(?:gpui_kit|gpui)::)?\bFontWeight::(NORMAL|MEDIUM|SEMIBOLD|BOLD)\b")
WEIGHTS = {"NORMAL": "regular", "MEDIUM": "medium", "SEMIBOLD": "semibold", "BOLD": "bold"}
COLOUR = re.compile(r"(?:\.(\w+)\()?(?<![\w.:])(?:gpui_kit::)?rgb\(0x([0-9a-f]{6})\)")
COLOURS = {"ffffff": "surface_panel", "eaeaea": "surface_band", "eeeeee": "surface_well", "f5f5f5": "surface_quiet",
           "333333": "text_primary", "666666": "text_secondary", "555555": "text_label", "999999": "text_hint",
           "888888": "text_quiet", "d7d7d7": "border_subtle", "aaaaaa": "border_control", "cccccc": "border_field",
           "dddddd": "border_divider", "d3d7d9": "border_frame", "1651b0": "accent_fill", "def1fb": "accent_soft",
           "b2ddf6": "accent_outline", "009400": "success_fill", "fff8e6": "warning_soft", "bd3039": "danger_fill",
           "f9ebec": "danger_soft"}
# a text's colour isn't a surface's or an outline's, even where they are the same today
OTHER = {"bg": ("text",), "border_color": ("text", "surface"), "text_color": ("surface", "border")}
# one role, whatever it paints
ANYWHERE = {"094174": "text_action", "aa252d": "text_invalid", "777777": "text_mark", "cfdbe5": "surface_switched",
            "e8f1fb": "surface_picking", "dee2e6": "border_rule", "d0dbe5": "border_pane", "90cef1": "border_related",
            "fab601": "border_editing"}
BOXES = {"999999": "border_strong"}
# what lies on paper stays as it is in every theme
PAPER = ("drawing_view.rs", "print_setup.rs", "view_look.rs")


def room(m):
    return m[0] if float(m[2]) == 0 else f".{m[1]}(noshape_ui::spaced({m[2]}))"


def place(m):
    own = float(m[2])
    if abs(own) == 1:
        return f".{m[1]}({'-' if own < 0 else ''}noshape_ui::hairline())"
    return f".{m[1]}(noshape_ui::spaced({m[2]}))" if 0 < abs(own) <= 24 else m[0]


def picture(m):
    of = {("70", "40"): "", ("240", "136"): "large_"}.get((m[1], m[2]))
    return m[0] if of is None else f".w(noshape_ui::length::picture_{of}width()).h(noshape_ui::length::picture_{of}height())"


def tall(m):
    """A height that is one of the five sizes; a picture's isn't one, whatever its number."""
    around = m.string[max(0, m.start() - 90):m.start()] + m.string[m.end():m.end() + 60]
    step = None if re.search(r"img\(|svg\(|canvas|object_fit|icon\(|w\(px\((66|74|80)", around) else STEPS.get(float(m[1]))
    return f".h(noshape_ui::{step}({m[1]}))" if step else m[0]


def wide(m):
    around = m.string[max(0, m.start() - 60):m.start()] + m.string[m.end():m.end() + 40]
    slot = None if re.search(r"img\(|svg\(|canvas|object_fit", around) else SLOTS.get(float(m[1]))
    return f".w(noshape_ui::length::slot_{slot}())" if slot else m[0]


def spacer(m):
    return f"div().{m[1]}(noshape_ui::spaced({m[2]})){m[3] or ''}" if 1 < float(m[2]) <= 24 else m[0]


def text(m):
    own = float(m[1])
    return f".text_size(noshape_ui::text_step({m[1]}))" if 10 <= own < 17 or own == 18 else m[0]


def shadow(m):
    alpha, y, blur = m.groups()
    kind = "control" if float(blur) <= 4 else "dialog" if float(blur) > 12 or (y, blur) == ("5.", "10.") else "popup"
    return f"noshape_ui::{kind}_shadow({y}, {blur}, {alpha})"


def colour(m):
    role = ANYWHERE.get(m[2]) or (BOXES.get(m[2]) if m[1] in ("bg", "border_color") else None)
    if role is None:
        role = COLOURS.get(m[2])
        if role is None or role.split("_")[0] in OTHER.get(m[1], ()):
            return m[0]
    return (f".{m[1]}(" if m[1] else "") + f"noshape_ui::role::{role}()"


def line(code, paper):
    code = code if paper else COLOUR.sub(colour, code)
    code = ROOM.sub(room, code)
    code = code if paper else PLACE.sub(place, code)
    code = PICTURE.sub(picture, code)
    code = code if paper else WIDE.sub(wide, TALL.sub(tall, SPACER.sub(spacer, code)))
    code = TEXT.sub(text, code)
    code = LINE.sub(lambda m: f".line_height(noshape_ui::text_line({m[1]}))", code)
    code = SHADOW.sub(shadow, code)
    for kit, kind in KIT_SHADOWS.items():
        code = code.replace(kit, f".shadow(noshape_ui::{kind}_shadow())")
    code = code if paper else HAIRLINE.sub(r".\1(noshape_ui::hairline())", code)
    code = SQUARE.sub(lambda m: f".rounded{m[1] or ''}(gpui_kit::px(0.))" if m[1] else ".rounded_none()", code)
    code = code.replace(".rounded_full()", ".rounded(noshape_ui::round())")
    code = re.sub(r'\.font_family\("(Inconsolata|monospace|Roboto Mono)"\)', r'.font_family(noshape_ui::mono("\1"))', code)
    return WEIGHT.sub(lambda m: f"noshape_ui::{WEIGHTS[m[1]]}()", code)


def used_up(text, name):
    """Takes `name` out of the file's imports when nothing uses it any more."""
    if len(re.findall(rf"\b{name}\b", text)) != 1:
        return text
    text = re.sub(rf"^use [\w:]+::{name};\n", "", text, flags=re.M)
    return re.sub(rf"(?<=[{{ ]){name}, |, {name}(?=\}})", "", text)


def rewrite(path):
    old = open(path, encoding="utf-8").read()
    out, skip = [], None
    lines = old.split("\n")
    for at, l in enumerate(lines):
        if skip is not None:
            skip = None if l.rstrip() == skip else skip
        elif l.strip() == "#[cfg(test)]" and at + 1 < len(lines) and lines[at + 1].rstrip().endswith("{"):
            skip = lines[at][: len(l) - len(l.lstrip())] + "}"
        elif not re.match(r"\s*(//|const |pub const |static )", l):
            l = line(l, path.endswith(PAPER))
        out.append(l)
    new = "\n".join(out)
    for name in ("FontWeight", "BoxShadow", "hsla", "point", "px", "rgb"):
        new = used_up(new, name) if name in old else new
    if new != old:
        open(path, "w", encoding="utf-8").write(new)
    return new != old


def main():
    os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
    files = sys.argv[1:] or [f for c in CRATES for f in sorted(glob.glob(f"crates/{c}/src/**/*.rs", recursive=True))]
    files = [f for f in files if not f.endswith("tests.rs") and "/tests/" not in f and not f.endswith("view_look.rs")]
    print(f"{sum(rewrite(f) for f in files)} of {len(files)} files changed")


main()
