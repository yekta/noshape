#!/usr/bin/env python3
"""shadow_edges.py <light|dark|#rrggbb> <picture>...: finds shadows that end in a hard edge (docs/DESIGN.md, "A shadow is never cut").

A shadow fades out on the ground a level or so a pixel. Where a run of at least 40 px that gets lighter pixel by pixel jumps to
the bare ground at once, something covers or clips it. Prints the places and ends with 1 when there are any."""
import sys
import numpy as np
from PIL import Image

GROUND = {"light": (0xF3, 0xF3, 0xF4), "dark": (0x16, 0x16, 0x18)}
RUN, FAR = 40, 40


def least_jump(ground):
    """A whole shadow's own last step is 2 levels on a light ground and 1 on a dark one."""
    return 3 if ground[0] > 127 else 2


def cuts(shade, jump):
    """The cuts below a shadow: `shade` is how much darker than the ground each pixel is (0 on the ground, -1 for other colours)."""
    out = []
    above, below = shade[:-1], shade[1:]
    fades = np.zeros_like(above, bool)
    fades[6:] = (above[:-6] > above[6:]) & (above[6:] >= jump) & (above[:-6] <= FAR)
    hit = fades & (below == 0)
    for y in np.flatnonzero(hit.sum(1) >= RUN):
        edges = np.flatnonzero(np.diff(np.concatenate(([0], hit[y].view(np.int8), [0]))))
        for a, b in edges.reshape(-1, 2):
            if b - a >= RUN:
                out.append((int(y), int(a), int(b), int(np.median(above[y, a:b]))))
    return out


def check(pixels, ground):
    p = pixels[..., :3].astype(np.int16)
    d = np.array(ground, np.int16) - p
    grey = (d.max(2) - d.min(2) <= 2) & (d.min(2) >= 0)
    shade = np.where(grey, d.max(2), -1)
    h, w = shade.shape
    jump = least_jump(ground)
    out = [f"below, y {y + 1}, x {a} to {b}, {v} levels at once" for y, a, b, v in cuts(shade, jump)]
    out += [f"above, y {h - 1 - y}, x {a} to {b}, {v} levels at once" for y, a, b, v in cuts(shade[::-1], jump)]
    out += [f"right, x {y + 1}, y {a} to {b}, {v} levels at once" for y, a, b, v in cuts(shade.T, jump)]
    out += [f"left, x {w - 1 - y}, y {a} to {b}, {v} levels at once" for y, a, b, v in cuts(shade.T[::-1], jump)]
    return out


def main(args):
    ground = GROUND.get(args[0]) or tuple(int(args[0].lstrip("#")[i:i + 2], 16) for i in (0, 2, 4))
    bad = 0
    for path in args[1:]:
        found = check(np.asarray(Image.open(path).convert("RGB")), ground)
        bad += bool(found)
        for line in found[:8]:
            print(f"{path}: {line}")
    print(f"{len(args) - 1} pictures, {bad} with a cut shadow")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
