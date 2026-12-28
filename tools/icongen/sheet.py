#!/usr/bin/env python3
"""Contact sheet of the new look's icons (docs/DESIGN.md "Icons"), to judge them at real size.

    tools/icongen/sheet.py [--from folder] out.png [name ...]

Each icon at 16, 20 and 24 points, then selected and disabled, light and dark: out.png at 2x, out-1x.png at 1x with
its pixels enlarged three times. Needs the `resvg` command and Pillow.
"""
import re
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

REPO = Path(__file__).resolve().parents[2]
ICONS = REPO / "crates/app/assets/icons/flat"


def tones(name):
    """The `[icon]` colours of a theme file, its palette names and other tokens looked up."""
    themes = REPO / "crates/theme/themes"
    light, own = (tomllib.loads((themes / f"{n}.toml").read_text()) for n in ("light", name))

    def find(tokens, key):
        for part in key.split("."):
            tokens = tokens.get(part) if isinstance(tokens, dict) else None
        return tokens

    def colour(value):
        while not value.startswith("#"):
            hit = find(own, value) or find(light, value) or find(own.get("palette", {}), value) or find(light.get("palette", {}), value)
            value = hit if hit else {"white": "#ffffff", "black": "#000000"}[value]
        return value

    return {role: colour(value) for role, value in {**light["icon"], **own.get("icon", {})}.items()}


THEMES = {
    "light": {"bg": "#ffffff", "roles": tones("light"), "selected": ("#e8eef8", "#1f4287", "#6a8bc8")},
    "dark": {"bg": "#232326", "roles": tones("dark"), "selected": ("#25304d", "#b9cdf8", "#6985c6")},
}
CELLS = ((16, "idle"), (20, "idle"), (24, "idle"), (20, "selected"), (20, "disabled"))
ROW, COLUMN, LABEL = 32, 190, 160


def art(name, roles, size):
    svg = (ICONS / f"{name}.svg").read_text()
    body = re.sub(r"<svg[^>]*>", lambda m: re.sub(r' (width|height)="[^"]*"', "", m[0]), svg, count=1)
    body = body.replace("<svg", f'<svg width="{size}" height="{size}"', 1)
    return re.sub(r"var\(--([a-z-]+)\)", lambda m: roles[m[1]], body)


def column(names, theme, scale, tmp):
    c = THEMES[theme]
    out = []
    for i, name in enumerate(names):
        x, y = 8, i * ROW
        for size, state in CELLS:
            roles = c["roles"]
            if state == "selected":
                back, ink, faint = c["selected"]
                roles = {n: faint if n == "secondary" else ink for n in roles}
                out.append(f'<rect x="{x - 4}" y="{y + 2}" width="28" height="28" rx="6" fill="{back}"/>')
            fade = ' opacity=".38"' if state == "disabled" else ""
            out.append(f'<g{fade} transform="translate({x} {y + (ROW - size) // 2})">{art(name, roles, size)}</g>')
            x += size + 14
    height = ROW * len(names)
    (tmp / "sheet.svg").write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{COLUMN * scale}" height="{height * scale}" viewBox="0 0 {COLUMN} {height}">'
        f'<rect width="{COLUMN}" height="{height}" fill="{c["bg"]}"/>{"".join(out)}</svg>'
    )
    subprocess.run(["resvg", tmp / "sheet.svg", tmp / "sheet.png"], check=True)
    return Image.open(tmp / "sheet.png").convert("RGB")


def sheet(names, scale, zoom, tmp):
    half = (len(names) + 1) // 2
    width, row = COLUMN * scale * zoom, ROW * scale * zoom
    block = LABEL + 2 * width
    image = Image.new("RGB", (2 * block, half * row + 20), "#ffffff")
    draw = ImageDraw.Draw(image)
    font = ImageFont.load_default(13)
    for b, part in enumerate((names[:half], names[half:])):
        if not part:
            continue
        for i, name in enumerate(part):
            draw.text((b * block + 4, 20 + i * row + row // 2 - 8), name, font=font, fill="#333333")
        for t, theme in enumerate(THEMES):
            left = b * block + LABEL + t * width
            draw.text((left + 4, 2), f"{theme} {scale}x: 16, 20, 24, selected, disabled", font=font, fill="#333333")
            cells = column(part, theme, scale, tmp)
            image.paste(cells.resize((cells.width * zoom, cells.height * zoom), Image.Resampling.NEAREST), (left, 20))
    return image


def main():
    global ICONS
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    if sys.argv[1] == "--from":
        ICONS = Path(sys.argv[2])
        del sys.argv[1:3]
    out = Path(sys.argv[1])
    names = sys.argv[2:] or sorted(p.stem for p in ICONS.glob("*.svg"))
    with tempfile.TemporaryDirectory() as tmp:
        sheet(names, 2, 1, Path(tmp)).save(out)
        sheet(names, 1, 3, Path(tmp)).save(out.with_name(f"{out.stem}-1x.png"))


if __name__ == "__main__":
    main()
