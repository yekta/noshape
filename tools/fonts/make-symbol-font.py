"""Makes the symbol font from the drawing's own stroke glyphs (`GLYPHS` in crates/model-data/src/drawing/font.rs): the
geometric tolerance, hole and note symbols the text fonts lack, and of the interface's own arrows and marks
(`INTERFACE` below), so dialogs and lists show them on a system without a symbol font.

    python3 tools/fonts/make-symbol-font.py crates/app/assets/fonts/NoshapeSymbols.ttf
"""

import math
import re
import sys
from pathlib import Path

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen

FAMILY = "Noshape Symbols"
TABLE = Path(__file__).resolve().parents[2] / "crates/model-data/src/drawing/font.rs"
# Font units per stroke unit (a digit is 10 of them tall, DM Sans' 700), the line's width and the space at each side.
SCALE, WIDTH, SIDE = 70, 80, 70
ROUND = 5
# The marks only the interface writes, never the sheet: lines as in `GLYPHS`, a part after "!" a filled outline.
INTERFACE = {
    "↳": "1,9 1,4 8,4; 5.5,6.5 8,4 5.5,1.5",
    "↵": "8,9 8,4 1,4; 3.5,6.5 1,4 3.5,1.5",
    "↹": "1,9.5 1,5.5; 1,7.5 9,7.5; 3,9.5 1,7.5 3,5.5; 9,4.5 9,.5; 1,2.5 9,2.5; 7,4.5 9,2.5 7,.5",
    "↺": "@4.5,4.5,4,4,135,-190; 1.67,9.8 1.67,7.33 4.14,7.33",
    "↻": "@4.5,4.5,4,4,45,370; 7.33,9.8 7.33,7.33 4.86,7.33",
    "⟳": "@4.5,4.5,4,4,45,370; 7.33,9.8 7.33,7.33 4.86,7.33",
    "⇅": "2,0 2,9; 0,7 2,9 4,7; 7,9 7,0; 5,2 7,0 9,2",
    "⟶": ".5,4.5 12,4.5; 9.5,7 12,4.5 9.5,2",
    "≡": "1,7 8,7; 1,4.5 8,4.5; 1,2 8,2",
    "☰": "1,8 9,8; 1,4.5 9,4.5; 1,1 9,1",
    "⋯": "@1,4.5,.3,.3,0,360; @4.5,4.5,.3,.3,0,360; @8,4.5,.3,.3,0,360",
    "⌄": "1.5,5 4,2.5 6.5,5",
    "⌊": "1,10 1,0 4,0",
    "⌋": "4,10 4,0 1,0",
    "⫰": "3,10 3,3.6; @3,2,1.6,1.6,0,360",
    "⊖": "@4.5,4.5,4,4,0,360; 2.5,4.5 6.5,4.5",
    "⊲": "8,8.5 1,4.5 8,.5 8,8.5",
    "ⓘ": "@4.5,4.5,4.3,4.3,0,360; 4.5,2.2 4.5,5; 4.5,6.9 4.51,6.9",
    "◍": "@4.5,4.5,4,4,0,360; 2.5,1.2 2.5,7.8; 4.5,.5 4.5,8.5; 6.5,1.2 6.5,7.8",
    "▨": ".5,.5 8.5,.5 8.5,8.5 .5,8.5 .5,.5; .5,4.5 4.5,8.5; .5,.5 8.5,8.5; 4.5,.5 8.5,4.5",
    "▫": "1,2.5 5,2.5 5,6.5 1,6.5 1,2.5",
    "◻": "1,1 8,1 8,8 1,8 1,1",
    "▲": "!.5,.5 8.5,.5 4.5,8",
    "▼": "!.5,8 8.5,8 4.5,.5",
    "▴": "!1,2.5 6,2.5 3.5,6.5",
    "▾": "!1,6.5 6,6.5 3.5,2.5",
    "▸": "!1,2 1,7 5,4.5",
    "◄": "!8.5,8.5 8.5,.5 .5,4.5",
    "◁": "8.5,8.5 8.5,.5 .5,4.5 8.5,8.5",
}


def strokes(definition):
    for part in definition.split(";"):
        points = []
        for token in part.strip().lstrip("!").split():
            v = [float(x) for x in token.lstrip("@").split(",")]
            if not token.startswith("@"):
                points.append((v[0], v[1]))
                continue
            cx, cy, rx, ry, a, b = v
            n = max(2, math.ceil(abs(b - a) / 15))
            turns = [math.radians(a + (b - a) * i / n) for i in range(n + 1)]
            points += [(cx + rx * math.cos(t), cy + ry * math.sin(t)) for t in turns]
        yield points


def capsule(pen, p, q):
    """The line from p to q with round ends, clockwise."""
    turn = math.atan2(q[1] - p[1], q[0] - p[0])
    ring = []
    for end, start in ((q, turn + math.pi / 2), (p, turn - math.pi / 2)):
        for i in range(ROUND + 1):
            a = start - math.pi * i / ROUND
            ring.append((round(end[0] + WIDTH / 2 * math.cos(a)), round(end[1] + WIDTH / 2 * math.sin(a))))
    ring = [p for i, p in enumerate(ring) if p != ring[i - 1]]
    pen.moveTo(ring[0])
    for point in ring[1:]:
        pen.lineTo(point)
    pen.closePath()


def fill(pen, ring):
    """The outline filled, clockwise as `capsule`."""
    area = sum(p[0] * q[1] - q[0] * p[1] for p, q in zip(ring, ring[1:] + ring[:1]))
    ring = [(round(x), round(y)) for x, y in (ring if area < 0 else ring[::-1])]
    pen.moveTo(ring[0])
    for point in ring[1:]:
        pen.lineTo(point)
    pen.closePath()


def main(out):
    body = TABLE.read_text(encoding="utf-8").split("const GLYPHS", 1)[1].split("\n];", 1)[0]
    table = {c: d for c, _, d in re.findall(r"\('(\\?.)', ([\d.]+), \"([^\"]*)\"\)", body) if ord(c[-1]) > 0xFF}
    table = {**INTERFACE, **table}
    outlines, metrics, names = {}, {}, {}
    empty = TTGlyphPen(None).glyph()
    outlines[".notdef"], metrics[".notdef"] = empty, (500, 0)
    for char, definition in sorted(table.items()):
        lines = list(strokes(definition))
        xs = [x for line in lines for x, _ in line]
        shift = SIDE + WIDTH / 2 - min(xs) * SCALE
        pen = TTGlyphPen(None)
        for line, part in zip(lines, definition.split(";")):
            at = [(x * SCALE + shift, y * SCALE) for x, y in line]
            if part.strip().startswith("!"):
                fill(pen, at)
            for p, q in zip(at, at[1:]):
                if math.dist(p, q) > 1e-6:
                    capsule(pen, p, q)
        name = f"uni{ord(char):04X}"
        names[ord(char)] = name
        outlines[name] = pen.glyph()
        metrics[name] = (round((max(xs) - min(xs)) * SCALE) + WIDTH + 2 * SIDE, SIDE)
    font = FontBuilder(1000, isTTF=True)
    font.setupGlyphOrder(list(outlines))
    font.setupCharacterMap(names)
    font.setupGlyf(outlines)
    font.setupHorizontalMetrics(metrics)
    font.setupHorizontalHeader(ascent=992, descent=-310)
    font.setupNameTable({"familyName": FAMILY, "styleName": "Regular", "uniqueFontIdentifier": FAMILY, "fullName": FAMILY, "psName": "NoshapeSymbols-Regular", "version": "Version 1.0"})
    font.setupOS2(sTypoAscender=992, sTypoDescender=-310, usWinAscent=992, usWinDescent=310, sCapHeight=700, sxHeight=500)
    font.setupPost()
    font.font["head"].created = font.font["head"].modified = 0
    font.font.recalcTimestamp = False
    font.save(out)
    print(len(names), "symbols,", Path(out).stat().st_size, "bytes")


if __name__ == "__main__":
    main(sys.argv[1])
