#!/usr/bin/env python3
"""Contact sheet of the two-tone icons (docs/DESIGN.md "Icons"), to judge them at real size.

    tools/icongen/sheet.py out.png [name ...]

Each icon at 16, 20 and 24 points, then selected and disabled, light and dark: out.png at 2x, out-1x.png at 1x with
its pixels enlarged three times. Needs the `resvg` command and Pillow.
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ICONS = Path(__file__).resolve().parents[2] / "crates/app/assets/icons/flat"
# Kept equal to ICON_ROLES in crates/app-core/src/icon_roles.rs.
THEMES = {
    "light": {"bg": "#ffffff", "primary": "#1d1e22", "secondary": "#8f929a", "selected": ("#e8eef8", "#1f4287", "#6a8bc8")},
    "dark": {"bg": "#232326", "primary": "#ececee", "secondary": "#72747c", "selected": ("#25304d", "#b9cdf8", "#6985c6")},
}
CELLS = ((16, "idle"), (20, "idle"), (24, "idle"), (20, "selected"), (20, "disabled"))
ROW, COLUMN, LABEL = 32, 190, 160


def art(name, primary, secondary):
    body = re.sub(r"</?svg[^>]*>", "", (ICONS / f"{name}.svg").read_text())
    return body.replace("var(--primary)", primary).replace("var(--secondary)", secondary)


def column(names, theme, scale, tmp):
    c = THEMES[theme]
    out = []
    for i, name in enumerate(names):
        x, y = 8, i * ROW
        for size, state in CELLS:
            primary, secondary = c["primary"], c["secondary"]
            if state == "selected":
                back, primary, secondary = c["selected"]
                out.append(f'<rect x="{x - 4}" y="{y + 2}" width="28" height="28" rx="6" fill="{back}"/>')
            fade = ' opacity=".38"' if state == "disabled" else ""
            place = f"translate({x} {y + (ROW - size) // 2}) scale({size / 24})"
            out.append(f'<g{fade} transform="{place}">{art(name, primary, secondary)}</g>')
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
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    out = Path(sys.argv[1])
    names = sys.argv[2:] or sorted(p.stem for p in ICONS.glob("*.svg"))
    with tempfile.TemporaryDirectory() as tmp:
        sheet(names, 2, 1, Path(tmp)).save(out)
        sheet(names, 1, 3, Path(tmp)).save(out.with_name(f"{out.stem}-1x.png"))


main()
