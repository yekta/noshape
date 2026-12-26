#!/usr/bin/env python3
"""Checks the height of everything that can be clicked in a UI script's screens (docs/DESIGN.md "Items come in five
sizes"), from the <step>.shapes files a debug build writes beside the screenshots of NOSHAPE_UI_SHOTS.

  tools/ui-parity/heights.py [--all] <file.shapes or folder>...

Prints each row, button and field that isn't 20, 28, 32, 40 or 48 pt high: how high, how wide, where the code makes it,
its id and a screen that shows it. Presses without a whole click (drag marks, fields' surroundings) and what is no item
of its own (NOT_ITEMS, small signs) are left out without --all; the last line says how many.
"""
import os
import re
import sys
from collections import defaultdict

STEPS = (20, 28, 32, 40, 48)
# Not items: a list's or a page's own surface, the 3D view, a sheet.
SURFACE = 120
# An eye, a chevron, a help sign, a swatch: smaller than a button both ways.
SIGN = 28
# What can be clicked but is no row, button or field, by its id.
NOT_ITEMS = [
    ("a field as high as the lines picked into it", r"(q|mate-q|sec|rep-q|cm-q|pat)-.*"),
    ("words that open something", r".*-(learn|ref|link|href|folder)|(ml|about|trash|sc)-(version|oss|details|customize)|bubble-link|readout-.*|measure-panel-value-.*|details-labels-toggle|.*-comment-history"),
    ("a tick box and its words, one line of text", r"(dp|dt|at|imp)-.*|meta-(nrm|bom|mass)"),
    ("words in a table's cell, edited by a double click", r"vcfg-(opt|in)-.*"),
    ("a picture with its name", r"(tm|recent-tile)-.*|cd-(noviews|suggested)"),
    ("one half or part of a joined row, inside its frame", r"sc-tab-.*|cd-std-.*|ins-src-.*|sel-(current|libraries|other)|kb-tab-.*"),
    ("a handle on a pane's edge", r"(asm-)?list-toggle"),
    ("a button of the tab bar, clicked over the bar's whole height", r"add-tab|tab-list"),
    ("the room below a list", r"feature-list-end"),
]


def no_item(h, w, name):
    """Why this is no row, button or field, or None."""
    if h < SIGN and w <= SIGN:
        return "a small sign"
    return next((why for why, ids in NOT_ITEMS if re.fullmatch(ids, name)), None)


def on_step(h):
    """Whether an item of this height stands on a step: itself, or a field's inside or a table's cell with the line around it."""
    return any(abs(h + line - s) < 0.3 for s in STEPS for line in (0, 1, 2))



def items(path):
    """(height, width, whole clicks, place in the code, id) of each item in view."""
    for line in open(path):
        if not line.startswith("i "):
            continue
        n = line.split()
        x, y, w, h, cx, cy, cw, ch = map(float, n[1:9])
        shown = min(x + w, cx + cw) - max(x, cx) > 1 and min(y + h, cy + ch) - max(y, cy) > 1
        if shown:
            at = next((i for i, part in enumerate(n) if ".rs:" in part), len(n))
            yield h, w, n[9] == "1", "".join(n[at : at + 1]) or "?", " ".join(n[at + 1 :])


def files(args):
    for a in args:
        if os.path.isdir(a):
            yield from sorted(os.path.join(d, f) for d, _, fs in os.walk(a) for f in fs if f.endswith(".shapes"))
        else:
            yield a


def main():
    args = sys.argv[1:]
    every = "--all" in args
    seen, off, right, screens, left_out = set(), defaultdict(set), 0, 0, defaultdict(int)
    for path in files([a for a in args if a != "--all"]):
        screens += 1
        for h, w, clicks, made, name in items(path):
            if h > SURFACE or not (clicks or every):
                continue
            # Rows of one list differ by a number at the end of their id.
            kind = (round(h, 1), made, re.sub(r"\d+", "#", re.sub(r"[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}", "#", name)))
            if kind not in seen:
                seen.add(kind)
                right += on_step(h)
                left_out[no_item(h, w, name)] += not on_step(h)
            if not on_step(h) and (every or not no_item(h, w, name)):
                off[kind].add((round(w), os.path.basename(path)))
    for (h, made, name), at in sorted(off.items(), key=lambda o: (o[0][1], o[0][0])):
        w, path = min(at, key=lambda a: a[1])
        print(f"{h:6g} high {w:5g} wide  {made}  {name}  {path} ({len(at)})")
    for why, n in sorted((why, n) for why, n in left_out.items() if why and n and not every):
        print(f"left out: {n:4} {why}")
    print(f"{screens} screens, {len(seen)} kinds of items: {right} on a step, {len(off)} not")
    return 1 if off else 0


if __name__ == "__main__":
    sys.exit(main())
