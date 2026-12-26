#!/usr/bin/env python3
"""Checks the height of everything that can be clicked in a UI script's screens (docs/DESIGN.md "Items come in five
sizes"), from the <step>.shapes files a debug build writes beside the screenshots of NOSHAPE_UI_SHOTS.

  tools/ui-parity/heights.py [--all] <file.shapes or folder>...

Prints each item that isn't 20, 28, 32, 40 or 48 pt high: how high, how wide, where the code makes it, its id and a
screen that shows it. Presses without a whole click (drag marks, fields' surroundings) are left out without --all.
"""
import os
import re
import sys
from collections import defaultdict

STEPS = (20, 28, 32, 40, 48)
# Not items: a list's or a page's own surface, the 3D view, a sheet.
SURFACE = 120


def items(path):
    """(height, width, whole clicks, place in the code, id) of each item in view."""
    for line in open(path):
        if not line.startswith("i "):
            continue
        n = line.split()
        x, y, w, h, cx, cy, cw, ch = map(float, n[1:9])
        shown = min(x + w, cx + cw) - max(x, cx) > 1 and min(y + h, cy + ch) - max(y, cy) > 1
        if shown:
            yield h, w, n[9] == "1", n[12] if len(n) > 12 else "?", n[13] if len(n) > 13 else ""


def files(args):
    for a in args:
        if os.path.isdir(a):
            yield from sorted(os.path.join(d, f) for d, _, fs in os.walk(a) for f in fs if f.endswith(".shapes"))
        else:
            yield a


def main():
    args = sys.argv[1:]
    every = "--all" in args
    seen, off, right, screens = set(), defaultdict(set), 0, 0
    for path in files([a for a in args if a != "--all"]):
        screens += 1
        for h, w, clicks, made, name in items(path):
            if h > SURFACE or not (clicks or every):
                continue
            # Rows of one list differ by a number at the end of their id.
            kind = (round(h, 1), made, re.sub(r"\d+", "#", name))
            if kind not in seen:
                seen.add(kind)
                right += any(abs(h - s) < 0.3 for s in STEPS)
            if all(abs(h - s) >= 0.3 for s in STEPS):
                off[kind].add((round(w), os.path.basename(path)))
    for (h, made, name), at in sorted(off.items(), key=lambda o: (o[0][1], o[0][0])):
        w, path = min(at, key=lambda a: a[1])
        print(f"{h:6g} high {w:5g} wide  {made}  {name}  {path} ({len(at)})")
    print(f"{screens} screens, {len(seen)} kinds of items: {right} on a step, {len(off)} not")
    return 1 if off else 0


if __name__ == "__main__":
    sys.exit(main())
