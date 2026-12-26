#!/usr/bin/env python3
"""Checks the shapes of a UI script's screens (docs/DESIGN.md), written by a debug build as <step>.shapes beside the
screenshots of NOSHAPE_UI_SHOTS: corners off the scale, corners that don't run side by side with their box's, items
closer than 2 px, shadows cut off.

  tools/ui-parity/shapes.py <file.shapes>...
"""
import sys
from collections import Counter

STEPS = {2, 4, 6, 8, 12, 16}


def read(path):
    boxes, shadows, window = [], [], (0, 0)
    for line in open(path):
        kind, *n = line.split()
        if kind == "i":
            continue
        n = [float(v) for v in n]
        if kind == "w":
            if n[0] * n[1] > window[0] * window[1]:
                window = tuple(n)
        elif kind == "q":
            x, y, w, h = n[:4]
            fill, line_alpha = n[10], n[9] if n[8] > 0 else 0
            mx, my, mw, mh = n[11:15]
            if fill + line_alpha < 0.02 or w < 1 or h < 1 or x + w <= mx or y + h <= my or x >= mx + mw or y >= my + mh:
                continue
            boxes.append(dict(x=x, y=y, w=w, h=h, r=n[4:8], line=n[8], fill=fill))
        elif kind == "s" and n[6 - 1] >= 0:
            shadows.append(n)
    return boxes, shadows, window


def full(b):
    return max(b["r"]) >= min(b["w"], b["h"]) / 2 - 0.6


def about(b):
    return f"{b['w']:g}x{b['h']:g} at {b['x']:g},{b['y']:g}"


def inside(a, b):
    return a is not b and a["x"] >= b["x"] - 0.1 and a["y"] >= b["y"] - 0.1 and a["x"] + a["w"] <= b["x"] + b["w"] + 0.1 and a["y"] + a["h"] <= b["y"] + b["h"] + 0.1


def corners(b):
    """Each corner's rounding with its place: (radius, x, y, direction in x, direction in y)."""
    x, y, r, l = b["x"], b["y"], b["x"] + b["w"], b["y"] + b["h"]
    return zip(b["r"], [(x, y, 1, 1), (r, y, -1, 1), (r, l, -1, -1), (x, l, 1, -1)])


def check(path):
    boxes, shadows, (width, height) = read(path)
    found = Counter()
    for i, b in enumerate(boxes):
        around = [o for o in boxes[:i] if inside(b, o) and o["w"] * o["h"] > b["w"] * b["h"] and min(o["w"], o["h"]) > 1]
        box = min(around, key=lambda o: o["w"] * o["h"], default=None)
        for radius in {r for r in b["r"] if r > 0}:
            if radius not in STEPS and not full(b):
                held = [o for o in boxes[i + 1:] if inside(o, b) and any(abs(r + abs(o["x"] - b["x"]) - radius) < 0.6 for r in o["r"] if r > 0)]
                if not held:
                    found[f"corner {radius:g}: {about(b)}"] += 1
        if box is None or full(b) or full(box):
            continue
        for (inner, (x, y, dx, dy)), (outer, (ox, oy, _, _)) in zip(corners(b), corners(box)):
            across, down = (x - ox) * dx, (y - oy) * dy
            if outer > 0 and across < outer and down < outer and across + down > 0:
                wanted = max(outer - max(across, down), 0)
                if abs(across - down) > 1.1 and inner > 0:
                    found[f"uneven {across:g}/{down:g} in a corner: {about(b)} in {about(box)}"] += 1
                elif abs(inner - wanted) > 1.1 and wanted > 2:
                    found[f"corner {inner:g} instead of {wanted:g}: {about(b)} in {about(box)}"] += 1
    rows = [b for b in boxes if b["fill"] > 0.02 and any(b["r"]) and 18 <= b["h"] <= 48]
    for a in rows:
        for b in rows:
            if a is b or full(a):
                continue
            if abs(a["x"] - b["x"]) < 0.6 and abs(a["w"] - b["w"]) < 0.6 and 0 <= b["y"] - a["y"] - a["h"] < 1.9:
                found[f"gap {b['y'] - a['y'] - a['h']:g} below {about(a)}"] += 1
            if abs(a["y"] - b["y"]) < 0.6 and abs(a["h"] - b["h"]) < 0.6 and 0 <= b["x"] - a["x"] - a["w"] < 1.9 and a["r"][1] > 0 and b["r"][0] > 0:
                found[f"gap {b['x'] - a['x'] - a['w']:g} right of {about(a)}"] += 1
    for x, y, w, h, blur, alpha, inset, mx, my, mw, mh in shadows:
        if inset or alpha < 0.03 or blur == 0:
            continue
        cut = {"left": mx - x + blur if mx > 0.5 else 0, "top": my - y + blur if my > 0.5 else 0,
               "right": x + w + blur - mx - mw if mx + mw < width - 0.5 else 0, "below": y + h + blur - my - mh if my + mh < height - 0.5 else 0}
        sides = [f"{side} {by:g}" for side, by in cut.items() if by > 0.5]
        if sides and x + w > mx and y + h > my and x < mx + mw and y < my + mh:
            found[f"shadow cut {', '.join(sides)}: {w:g}x{h:g} at {x:g},{y:g} (blur {blur:g})"] += 1
    return found


if __name__ == "__main__":
    for path in sys.argv[1:]:
        found = check(path)
        print(f"{path}: {'ok' if not found else len(found)}")
        for what, times in found.most_common():
            print(f"  {what}{f' ({times} times)' if times > 1 else ''}")
