#!/usr/bin/env python3
"""Every line in a UI script's screens that reaches the edge of the card it is drawn on (docs/DESIGN.md "No divider next
to a card": a line stops short of the card's edge), from the <step>.shapes files a debug build writes beside the
screenshots of NOSHAPE_UI_SHOTS.

  tools/ui-parity/dividers.py <file.shapes or folder>...

A line is a filled strip up to 2 px thick, or one side of a box that has a line on that side but not on all four. Left
out: a line another card or a list's cut covers, a card's own outline, and a scroll bar.
"""
import os
import sys
from collections import defaultdict

from heights import files
from popups import own, surfaces
from shapes import read

THICK, LONG, NEAR = 2, 24, 1.6


def lines(path):
    """(x, y, w, h) of every line, cut to the view of its list, with the box it belongs to."""
    for row in open(path):
        if not row.startswith("q "):
            continue
        n = [float(v) for v in row.split()[1:]]
        x, y, w, h = n[:4]
        alpha, fill, mask = n[9], n[10], n[11:15]
        found = []
        if fill > 0.02 and min(w, h) <= THICK:
            found.append((x, y, w, h))
        sides = [n[8]] + n[15:18]
        if len(sides) == 4 and alpha > 0.02 and 0 in sides and max(sides) <= THICK:
            top, right, bottom, left = sides
            found += [(x, y, w, top)] * (top > 0) + [(x + w - right, y, right, h)] * (right > 0)
            found += [(x, y + h - bottom, w, bottom)] * (bottom > 0) + [(x, y, left, h)] * (left > 0)
        for a, b, c, d in found:
            r, u = min(a + c, mask[0] + mask[2]), min(b + d, mask[1] + mask[3])
            a, b = max(a, mask[0]), max(b, mask[1])
            if r - a > 0 and u - b > 0 and max(r - a, u - b) >= LONG:
                yield (a, b, r - a, u - b), (x, y, w, h)


def reaching(path):
    """(card, line, sides it reaches) of a screen."""
    boxes, shadows, window = read(path)
    cards = list(surfaces(boxes, shadows, (window[0] * 2, window[1])))
    drawn = [(card, own(card, boxes, cards)) for card in cards]
    for line, box in lines(path):
        x, y, w, h = line
        on = [c for c, items in drawn if any(abs(b["x"] - box[0]) < 0.01 and abs(b["y"] - box[1]) < 0.01 and abs(b["w"] - box[2]) < 0.01 and abs(b["h"] - box[3]) < 0.01 for b in items)]
        on = [c for c in on if c["x"] - 1 <= x and c["y"] - 1 <= y and x + w <= c["x"] + c["w"] + 1 and y + h <= c["y"] + c["h"] + 1]
        if not on:
            continue
        card = min(on, key=lambda c: c["w"] * c["h"])
        if w >= h:
            along = min(y - card["y"], card["y"] + card["h"] - y - h) < NEAR and w > card["w"] - 2 * NEAR
            ends = [name for name, room in (("left", x - card["x"]), ("right", card["x"] + card["w"] - x - w)) if room < NEAR]
        else:
            along = min(x - card["x"], card["x"] + card["w"] - x - w) < NEAR and h > card["h"] - 2 * NEAR
            ends = [name for name, room in (("top", y - card["y"]), ("bottom", card["y"] + card["h"] - y - h)) if room < NEAR]
        if ends and not along:
            yield card, line, "+".join(ends)


def main():
    found = defaultdict(list)
    for path in files(sys.argv[1:]):
        scene = "/".join(path.split(os.sep)[-3:]).removesuffix(".shapes")
        for card, (x, y, w, h), ends in reaching(path):
            across = "%g wide" % card["w"] if w >= h else "%g high" % card["h"]
            key = (across, "%g down" % (y - card["y"]) if w >= h else "%g in" % (x - card["x"]), ends)
            where = (scene, "%gx%g at %g,%g" % (card["w"], card["h"], x - card["x"], y - card["y"]))
            if where not in found[key]:
                found[key].append(where)
    cards = defaultdict(list)
    for (across, at, ends), where in found.items():
        cards[across, ends].append((at, where))
    for (across, ends), rows in sorted(cards.items(), key=lambda c: -sum(len(w) for _, w in c[1])):
        scenes = {w[0].rsplit("/", 1)[0] for _, where in rows for w in where}
        print("%-10s %-11s %2d places, %3d scenes: %s; %s %s" % (across, ends, len(rows), len(scenes), ", ".join(at for at, _ in rows[:4]), *rows[0][1][0]))
    print(len(cards), "kinds of card have a line that reaches their edge")


if __name__ == "__main__":
    main()
