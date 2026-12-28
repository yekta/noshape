#!/usr/bin/env python3
"""The app's toolbars drawn with the new look's icons at their real size, and how far apart neighbours are.

    tools/icongen/toolbars.py folder

Writes toolbars-<light|dark>-<1x|2x>.png: each toolbar's buttons, then the menus of its split buttons. Prints the
pairs in one toolbar or menu that differ least at 20 px. Needs the `resvg` command and Pillow.
"""
import re
import subprocess
import sys
import tempfile
from itertools import combinations
from pathlib import Path

from PIL import Image, ImageChops, ImageStat

from sheet import REPO, THEMES, art

# Groups between separators; a button with a menu is written face+tool+tool.
TOOLBARS = {
    "Part Studio": """sketch | extrude revolve sweep loft thicken+enclose
        | fillet+face-blend chamfer draft+body-draft rib shell hole external-thread
        | linear-pattern+circular-pattern+curve-pattern mirror | boolean split transform+wrap+decal delete-part
        | modify-fillet delete-face move-face replace-face
        | plane offset-surface+boundary-surface+fill+move-boundary+ruled-surface+mutual-trim+constrained-surface
        helix+fit-spline+projected-curve+bridging-curve+composite-curve+intersection-curve+trim-curve+isocline+offset-curve+isoparametric+edit-curve+routing-curve
        mate-connector derived variable+query-variable composite-part tag | frame frame-trim gusset end-cap cut-list
        | sheet-metal+flange+hem+tab+sheet-metal-bend+jog+form+sheet-metal-loft+sheet-metal-make-joint+corner-relief+bend-relief+corner-break+sheet-metal-end+pcb-start+pcb-end""",
    "Sketch": """undo redo | extrude revolve | line+midpoint-line corner-rectangle+center-rectangle+aligned-rectangle
        circle+three-point-circle+ellipse three-point-arc+tangent-arc+center-point-arc+elliptical-arc+conic
        polygon-inscribed+polygon-circumscribed spline+bezier+fit-spline point-sketch text use+intersection-curve construction
        | sketch-fillet+sketch-chamfer trim+extend+split-sketch offset+slot sketch-mirror
        sketch-linear-pattern+sketch-circular-pattern+transform-sketch import+image | dimension
        | coincident concentric parallel tangent horizontal vertical perpendicular equal midpoint normal pierce symmetric fix curvature""",
    "Assembly": """undo redo | update-all-button | insert | mate-connector-assembly
        | fastened revolute slider planar cylindrical pin-slot ball parallel-mate | tangent-mate width-mate
        | group snap-mode show-mates replicate replace-part linear-pattern circular-pattern mirror
        | gear-relation rack-pinion screw-relation linear-relation | display-states create-partstudio-incontext""",
    "Drawing": """base-view projected-view auxiliary-view section-view drawing-aligned-section broken-out-section detail-view
        broken-view crop-view
        | linear-dim+chamfer-dim+driven-dimension+dim-point-to-point+dim-point-to-line+dim-line-to-line+angular-dim+dim-angular-3pt+arc-length-dim+radial-dim+diameter-dim+dim-foreshorten
        ordinate-dim hole-callout | datum gdt surface-finish weld-symbol drawing-edge-condition
        | note callout table drawing-bom revision-table drawing-cutlist-table drawing-hole-table drawing-custom-table
        | centerline centerline-edge centerline-circle3 centerline-circle2 centermark virtual-sharp
        | dwg-insert image format-painter inspection-item inspection-hide
        | drawing-line circle tangent-arc corner-rectangle spline+spline-point point-sketch hatch-region trim
        horizontal+vertical+coincident+perpendicular+parallel+tangent""",
}
ICON, CELL, CARET, GAP, WIDTH, TITLE = 24, 32, 12, 9, 1500, 24


def caret(x, y, color):
    return f'<path fill="none" stroke="{color}" stroke-width="1.25" stroke-linecap="round" d="M{x + 2.5} {y + 14.5}l3 3l3 -3"/>'


def page(theme, scale, tmp):
    c = THEMES[theme]
    quiet, line = c["roles"]["secondary"], "#e4e4e7" if theme == "light" else "#36363b"
    out, y = [], 8
    label = lambda x, y, t, size=11: f'<text x="{x}" y="{y}" font-family="Inter, DejaVu Sans, sans-serif" font-size="{size}" fill="{quiet}">{t}</text>'
    cell = lambda x, y, n: f'<g transform="translate({x + 6} {y + 6})">{art(n, c["roles"], ICON)}</g>'
    for title, text in TOOLBARS.items():
        out.append(label(10, y + 14, title))
        y += TITLE
        x, menus = 8, []
        for i, group in enumerate(text.split("|")):
            if i:
                out.append(f'<path stroke="{line}" d="M{x + GAP / 2:.1f} {y + 7}v18"/>')
                x += GAP
            for button in group.split():
                names = button.split("+")
                wide = CELL + (CARET if names[1:] else 0)
                if x + wide > WIDTH - 8:
                    x, y = 8, y + CELL + 4
                out.append(cell(x, y, names[0]))
                if names[1:]:
                    out.append(caret(x + CELL - 2, y, quiet))
                    menus.append(names)
                x += wide
        y += CELL + 6
        x = 8
        for names in menus:
            wide = CELL * len(names) + 14
            if x + wide > WIDTH - 8:
                x, y = 8, y + CELL + 6
            out.append(f'<rect x="{x}" y="{y}" width="{wide - 10}" height="{CELL}" rx="8" fill="none" stroke="{line}"/>')
            out.extend(cell(x + 2 + i * CELL, y, n) for i, n in enumerate(names))
            x += wide
        y += (CELL if menus else 0) + 16
    svg = tmp / "page.svg"
    svg.write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH * scale}" height="{y * scale}" viewBox="0 0 {WIDTH} {y}">'
        f'<rect width="{WIDTH}" height="{y}" fill="{c["bg"]}"/>{"".join(out)}</svg>'
    )
    return svg


def lookalikes(tmp):
    """Mean difference of two icons' pixels at 20 px, over the pixels either one inks."""
    shots = {}

    def shot(name):
        if name not in shots:
            (tmp / "one.svg").write_text(art(name, THEMES["light"]["roles"], ICON))
            subprocess.run(["resvg", "--background", "#ffffff", tmp / "one.svg", tmp / "one.png"], check=True)
            shots[name] = Image.open(tmp / "one.png").convert("L")
        return shots[name]

    found = {}
    for title, text in TOOLBARS.items():
        buttons = [b.split("+") for b in re.split(r"[\s|]+", text.strip())]
        for names in [[b[0] for b in buttons]] + [b for b in buttons if b[1:]]:
            for a, b in combinations(dict.fromkeys(names), 2):
                ink = ImageStat.Stat(ImageChops.invert(ImageChops.darker(shot(a), shot(b)))).sum[0]
                found[tuple(sorted((a, b)))] = (ImageStat.Stat(ImageChops.difference(shot(a), shot(b))).sum[0] / ink, title)
    return sorted((d, *pair, title) for pair, (d, title) in found.items())


def main():
    folder = Path(sys.argv[1])
    folder.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as t:
        for theme in THEMES:
            for scale in (1, 2):
                subprocess.run(["resvg", page(theme, scale, Path(t)), folder / f"toolbars-{theme}-{scale}x.png"], check=True)
        for d, a, b, title in lookalikes(Path(t))[:24]:
            print(f"{d:.2f}  {a} / {b}  ({title})")


if __name__ == "__main__":
    main()
