#!/usr/bin/env python3
"""Every surface that floats (menu, dropdown, tooltip, dialog, toast, card) in a UI script's screens, from the
<step>.shapes files a debug build writes beside the screenshots of NOSHAPE_UI_SHOTS: its rounding, the rounding of the
boxes at its edge and the room between them (docs/DESIGN.md "Rounding is a scale": outer = inner + room).

  tools/ui-parity/popups.py [--all] <file.shapes or folder>...

Prints those where the outer rounding isn't the inner one plus the room; with --all every kind of surface.
"""
import os
import sys
from collections import defaultdict

from heights import files
from shapes import full, inside, read

STEPS = {20: 4, 28: 6, 32: 8, 40: 12, 48: 16}

# A box further in than this doesn't run beside its surface's corner: it keeps its own step.
BESIDE = 8.1


def rows(path):
    """(height, width, x, y, how far inside its fill is drawn: across, down) of what can be clicked."""
    for line in open(path):
        if line.startswith("i "):
            n = line.split()
            x, y, w, h, dx, dy = map(float, n[1:5] + n[10:12])
            yield h, w, x, y, dx, dy


def surfaces(boxes, shadows, window):
    """The boxes that cast a shadow, each once."""
    seen = set()
    for x, y, w, h, blur, alpha, inset, *_ in shadows:
        if inset or alpha < 0.03 or w < 24 or h < 16 or w > window[0] * 0.97:
            continue
        near = [b for b in boxes if abs(b["x"] + b["w"] / 2 - x - w / 2) < 1 and abs(b["w"] - w) < 26 and abs(b["h"] - h) < 26 and abs(b["y"] - y) < 26 and b["fill"] > 0.5]
        if not near:
            continue
        b = min(near, key=lambda b: abs(b["w"] - w) + abs(b["h"] - h) + abs(b["y"] - y) / 4)
        key = (b["x"], b["y"], b["w"], b["h"])
        if key not in seen:
            seen.add(key)
            yield b


def own(outer, boxes, all_surfaces):
    """What is drawn on a surface: painted after it, and not on another one that lies above."""
    at = next(i for i, b in enumerate(boxes) if b is outer)
    above = [(i, o) for i, b in enumerate(boxes) for o in all_surfaces if b is o and i > at]
    return [b for j, b in enumerate(boxes) if j > at and not any(i <= j and inside(b, o) for i, o in above)]


def at_edge(outer, boxes, path):
    """The outermost items of a surface with a rounding: (room, rounding, where). An item nothing is painted for (a row
    the pointer isn't over) counts with its height's rounding."""
    held = [b for b in boxes if inside(b, outer) and b["w"] * b["h"] < outer["w"] * outer["h"] * 0.98 and max(b["r"]) > 0 and min(b["w"], b["h"]) >= 12 and not full(b)]
    for h, w, x, y, dx, dy in rows(path):
        step = next((r for size, r in STEPS.items() if abs(h - size) < 0.3), None)
        row = dict(x=x + dx, y=y + dy, w=w - 2 * dx, h=h - 2 * dy, r=[step] * 4)
        if step and w >= h and inside(row, outer) and not any(inside(row, b) or inside(b, row) for b in held):
            held.append(row)
    # Only the outermost: a badge in a row is the row's matter.
    held = [b for b in held if not any(o is not b and inside(b, o) and o["w"] * o["h"] > b["w"] * b["h"] for o in held)]
    for b in held:
        left, top = b["x"] - outer["x"], b["y"] - outer["y"]
        right, below = outer["w"] - left - b["w"], outer["h"] - top - b["h"]
        across, down = min(left, right), min(top, below)
        corner = max(across, down) < max(outer["r"]) + 0.1
        yield min(across, down), max(b["r"]), "corner" if corner else "side", f"{b['w']:g}x{b['h']:g} at {left:g},{top:g}"


def main():
    every = "--all" in sys.argv
    kinds, screens, sizes, wrong = defaultdict(set), 0, set(), set()
    for path in files([a for a in sys.argv[1:] if a != "--all"]):
        screens += 1
        boxes, shadows, window = read(path)
        every_one = list(surfaces(boxes, shadows, window))
        for s in every_one:
            size, where, outer = f"{s['w']:g}x{s['h']:g}", os.path.join(*path.split(os.sep)[-2:]), round(max(s["r"]), 1)
            sizes.add(size)
            edge = [e for e in at_edge(s, own(s, boxes, every_one), path) if e[0] <= BESIDE]
            if not edge:
                kinds[("nothing at its edge", outer, "-", "-", "")].add((size, where, ""))
            for room, inner, place, item in edge:
                off = abs(outer - inner - room) >= 0.6
                word = f"OFF in its {place}" if off else "ok"
                kinds[(word, outer, f"{inner:g}", f"{room:.3g}", f", wants {inner + room:.3g}" if off else "")].add((size, where, item))
                if off:
                    wrong.add(size)
    for (word, outer, inner, room, wants), at in sorted(kinds.items(), key=lambda k: (k[0][0] == "ok", k[0][0], k[0][1], k[0][2:])):
        if every or word.startswith("OFF"):
            some = "; ".join(f"{size} {where}{f' ({item})' if item and word != 'ok' else ''}" for size, where, item in sorted({a[0]: a for a in at}.values())[:3])
            print(f"outer {outer:g} inner {inner} room {room}: {word}{wants} [{len(at)}] {some}")
    print(f"{screens} screens, {len(sizes)} surfaces of their own size, {len(wrong)} with something off")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
