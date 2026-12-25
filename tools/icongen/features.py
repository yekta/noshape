#!/usr/bin/env python3
"""The two-tone feature icons as solids in one view: the fillet icon's (docs/DESIGN.md "Icons").

    tools/icongen/features.py folder [name …]     writes <name>.svg there
    tools/icongen/features.py --check [name …]    gaps, thinnest dark part, bounds and areas of each
    tools/icongen/features.py --said [name …]     what each tool makes, one sentence each

A body's front faces us, its depth runs up and to the left. The dark piece is what the sentence names, the pale ones
are what was there before, and nothing else is in the picture. Needs shapely.
"""
import math
import sys
from pathlib import Path

from shapely import affinity
from shapely.geometry import LineString, Point, Polygon, box
from shapely.ops import unary_union

GAP = 1.0
DEPTH = 2.5
NEW, OLD, OLD_LINE = "primary", "secondary", "secondary-line"
ICONS = {}


def icon(name, said):
    def add(draw):
        ICONS[name] = (said, draw)
        return draw
    return add


def join(*shapes):
    return unary_union(shapes)


def move(g, x, y):
    return affinity.translate(g, x, y)


def turn(g, degrees, x=12, y=12):
    return affinity.rotate(g, degrees, origin=(x, y))


def flip(g, x=12):
    return affinity.scale(g, -1, 1, origin=(x, 12))


def grow(g, by):
    return g.buffer(by, quad_segs=24)


def smooth(g, out=1.1, into=0.4):
    """Its corners rounded: the outward ones by `out`, the inward ones by `into`."""
    return grow(grow(grow(grow(g, -out), out), into), -into)


def cut(g, *others, gap=GAP):
    """`g` with the others and the gap round them left out."""
    return g.difference(grow(join(*others), gap))


def shape(*points):
    return Polygon(points).buffer(0)


def rect(x0, y0, x1, y1, r=1.6):
    return grow(box(x0 + r, y0 + r, x1 - r, y1 - r), r)


def oval(x, y, rx, ry=None):
    return affinity.scale(Point(x, y).buffer(1, quad_segs=48), rx, ry or rx)


def line(points, w, cap="round"):
    return LineString(points).buffer(w / 2, cap_style=cap, quad_segs=24)


def arc(cx, cy, r, a0, a1, ry=None, n=60):
    at = [math.radians(a0 + (a1 - a0) * i / n) for i in range(n + 1)]
    return [(cx + r * math.cos(a), cy + (ry or r) * math.sin(a)) for a in at]


def arrow(x0, y0, x1, y1, w=2.1, head=3.0):
    back = math.atan2(y1 - y0, x1 - x0) + math.pi
    wing = lambda t: (x1 + head * math.sqrt(2) * math.cos(back + t), y1 + head * math.sqrt(2) * math.sin(back + t))
    return join(line([(x0, y0), (x1, y1)], w), line([wing(math.pi / 4), (x1, y1), wing(-math.pi / 4)], w))


def solid(front, dx=DEPTH, dy=None, r=1.1, into=0.4):
    """A body with this front, its depth up and to the left."""
    dy = dx if dy is None else dy
    steps = [move(front, -dx * i / 40, -dy * i / 40) for i in range(41)]
    return smooth(join(*steps).simplify(0.01), r, into)


def block():
    return solid(rect(5.5, 5.5, 21, 21, 2.2), r=1.2)


def cube(x, y, side=6.4):
    return solid(rect(x, y, x + side, y + side, 1.3), 1.6, r=0.9)


@icon("extrude", "The body pulled up out of the pale sketch, the arrow showing which way.")
def _():
    body = solid(rect(7.6, 5, 18.4, 16.4, 2.0), 2.0)
    base = solid(rect(5, 16.6, 21, 21, 1.4), 2.0, r=1.0)
    return [(OLD, cut(base, body)), (NEW, body.difference(arrow(12, 14, 12, 7.2)))]


@icon("revolve", "The round body a sketch makes when it turns about the pale axis.")
def _():
    body = smooth(join(oval(12, 8.4, 9, 2.9), box(3, 8.4, 21, 15.8), oval(12, 15.8, 9, 2.9)), 0.8)
    way = arc(12, 10.6, 6.2, 160, 30, ry=3.7)
    x, y = way[-1]
    way = join(line(way, 2), line([(x - 3.6, y - 0.7), (x, y), (x - 0.5, y + 3.7)], 2))
    return [(OLD_LINE, cut(line([(12, 3), (12, 21)], 2), body)), (NEW, body.difference(way))]


@icon("sweep", "The bent rod the pale round profile leaves as it runs along the pale path.")
def _():
    rod = line([(6.4, 17.4), (6.4, 15.4)] + arc(15.4, 15.4, 9, 180, 270) + [(16.2, 6.4)], 6.8, "flat")
    profile = oval(6.4, 17.4, 3.6)
    return [(OLD, profile), (NEW, smooth(cut(rod, profile), 0.5, 0)), (OLD_LINE, cut(line([(15, 6.4), (20, 6.4)], 2), rod))]


@icon("loft", "The skin and what it holds between two pale profiles, round above and square below.")
def _():
    top, base = oval(12, 5, 4.6, 2.0), solid(rect(4.6, 17.4, 21, 21, 1.4), 1.6, r=1.0)
    side = [(7.4 - 4 * (3 * t * t - 2 * t**3), 5 + 12.2 * t) for t in (i / 40 for i in range(41))]
    body = shape(*side, *[(24 - x, y) for x, y in reversed(side)]).difference(box(0, 0, 24, 5))
    body = smooth(cut(body, top), 0.8, 0.2)
    return [(OLD, join(cut(base, body), top)), (NEW, body)]


@icon("shell", "The thin wall left standing round the hollow, its top open.")
def _():
    t = 3.3
    wall = join(rect(5.5, 8, 21, 21, 2.4), box(5.5, 5.5, 21, 12))
    wall = smooth(wall.difference(join(rect(5.5 + t, 8, 21 - t, 21 - t, 1.2), box(5.5 + t, 0, 21 - t, 12))), 0.9, 0)
    return [(OLD, cut(solid(rect(5.5, 5.5, 21, 21, 1.4), r=1.2), wall)), (NEW, wall)]


@icon("hole", "The drilled hole itself, cut open: the wide bore, the drill and its tip.")
def _():
    x, wide, drill = 13.25, 5.0, 2.9
    hole = join(box(x - wide, 5.2, x + wide, 10.4), box(x - drill, 9, x + drill, 15.6), shape((x - drill, 15.55), (x + drill, 15.55), (x, 18.4)))
    hole = join(smooth(hole, 0.6, 0.5), oval(x, 5.6, wide, 1.75))
    return [(OLD, cut(block(), hole)), (NEW, hole)]


@icon("rib", "The thin web that holds the pale wall and the pale floor together.")
def _():
    t = 3.2
    corner = smooth(join(box(5.5, 5.5, 5.5 + t, 21), box(5.5, 21 - t, 21, 21)), 0.9, 0.2)
    web = smooth(shape((9.7, 3.9), (9.7, 16.8), (21.4, 16.8)), 0.8)
    return [(OLD, cut(solid(corner, r=0.9, into=0.2), web)), (NEW, web)]


@icon("thicken", "The thickness put under the pale sheet.")
def _():
    edge = lambda y: [(5.6 + 15.4 * i / 60, y + 1.9 * math.sin(i / 60 * 2 * math.pi)) for i in range(61)]
    slab = smooth(shape(*edge(12.6), *reversed(edge(19.0))), 1.2, 0.3)
    sheet = join(*[move(line(edge(12.6), 0.3), -3.2 * i / 60, -7.5 * i / 60) for i in range(61)]).buffer(0.05).simplify(0.02)
    return [(OLD, cut(smooth(sheet, 1.1, 0.3), slab)), (NEW, slab)]


@icon("linear-pattern", "The copies in rows and columns beside the pale one that was picked.")
def _():
    return [(OLD, cube(4.6, 4.6)), (NEW, join(cube(14.6, 4.6), cube(4.6, 14.6), cube(14.6, 14.6)))]


@icon("circular-pattern", "The copies round the pale axis, the pale one at the top the picked one.")
def _():
    at = [math.radians(a) for a in range(-90, 270, 60)]
    first, *copies = [oval(12 + 7 * math.cos(a), 12 + 7 * math.sin(a), 3) for a in at]
    return [(OLD, first), (NEW, join(*copies)), (OLD_LINE, oval(12, 12, 1.5))]


@icon("curve-pattern", "The copies along the pale curve, away from the pale one that was picked.")
def _():
    first, *copies = [turn(rect(x - 2.7, y - 2.7, x + 2.7, y + 2.7, 1.2), a, x, y) for x, y, a in ((5.7, 18.3, 0), (9.39, 9.39, 45), (18.3, 5.7, 0))]
    curve = line(arc(18.3, 18.3, 12.6, 180, 270), 2.2, "flat")
    return [(OLD, first), (NEW, join(*copies)), (OLD_LINE, cut(curve, first, *copies))]


@icon("boolean", "Where the two pale bodies meet, which joins, cuts or keeps them.")
def _():
    a, b = solid(rect(4.8, 4.8, 15.6, 15.6, 1.8), 1.8), oval(14.7, 14.7, 6.3)
    both = a.intersection(b)
    return [(OLD, join(cut(a, both), cut(b, both))), (NEW, smooth(both, 0.7))]


@icon("split", "The cut that goes right through the pale body.")
def _():
    blade = line([(16.4, 3.2), (8.2, 20.8)], 2.2)
    return [(OLD, smooth(cut(block(), blade), 0.6, 0)), (NEW, blade)]


@icon("mirror", "The copy on the other side of the pale mirror line.")
def _():
    half = smooth(join(box(5.8, 3, 10.1, 21), box(3, 12.4, 10.1, 21)), 1.2, 0.5)
    return [(OLD, half), (NEW, flip(half)), (OLD_LINE, line([(12, 3), (12, 21)], 1.8))]


def path(g):
    out = ""
    for part in getattr(g, "geoms", [g]):
        if part.geom_type != "Polygon" or part.area < 0.05:
            continue
        for ring in [part.exterior, *part.interiors]:
            points = [f"{x:.2f} {y:.2f}" for x, y in ring.simplify(0.01).coords[:-1]]
            out += "M" + "L".join(points) + "Z"
    return out


def svg(layers):
    body = "".join(f'  <path fill="var(--{role})" fill-rule="evenodd" d="{path(g)}"/>\n' for role, g in layers)
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">\n{body}</svg>\n'


def check(name, layers):
    pieces = [(role, g) for role, g in layers if not g.is_empty]
    gaps = [a.distance(b) for i, (ra, a) in enumerate(pieces) for rb, b in pieces[i + 1:] if ra != rb]
    dark = join(*[g for role, g in pieces if role == NEW])
    pale = join(*[g for role, g in pieces if role != NEW])
    thin = max(w / 20 for w in range(1, 160) if dark.difference(grow(grow(dark, -w / 40), w / 40 + 0.02)).area < 0.25 + 0.1 * dark.area)
    b = join(dark, pale).bounds
    bad = [f"gap {g:.2f}" for g in gaps if g < GAP - 0.06 or GAP + 0.06 < g < 2] + ([f"thin {thin:.1f}"] if thin < 1.9 else [])
    bad += ["out of its box"] if b[0] < 1.9 or b[1] < 1.9 or b[2] > 22.1 or b[3] > 22.1 else []
    room = " ".join(f"{v:4.1f}" for v in (b[0], b[1], 24 - b[2], 24 - b[3]))
    print(f"{name:20s} dark {dark.area:4.0f} pale {pale.area:4.0f}  thinnest {thin:3.1f}  room l t r b {room}  {', '.join(bad)}")


def main(args):
    names = args[1:] or list(ICONS)
    for name in names:
        said, draw = ICONS[name]
        if args[0] == "--said":
            print(f"{name}: {said}")
        elif args[0] == "--check":
            check(name, draw())
        else:
            Path(args[0], f"{name}.svg").write_text(svg(draw()))


if __name__ == "__main__":
    main(sys.argv[1:])
