#!/usr/bin/env python3
"""ground_lines.py <picture>…: dividers on the window's ground in pictures of the app in the new look (docs/DESIGN.md,
"No divider next to a card"): a thin grey line with ground on both sides, or between the ground and a card. Exits 1 if
it finds any. A drawing's own lines and the model's edges are darker or coloured and don't count."""
import sys
import tomllib
from multiprocessing import Pool
from pathlib import Path

import numpy as np
from PIL import Image

THEMES = Path(__file__).resolve().parents[2] / 'crates/theme/themes'
LEAST = 24


def colours(name):
    own = tomllib.loads((THEMES / f'{name}.toml').read_text())
    themes = [own] + ([tomllib.loads((THEMES / f"{own['extends']}.toml").read_text())] if 'extends' in own else [])

    def find(*path):
        for theme in themes:
            at = theme
            for key in path:
                at = at.get(key) if isinstance(at, dict) else None
            if at is not None:
                return at
        raise KeyError('.'.join(path))

    def value(v):
        while not v.startswith('#'):
            v = find(*v.split('.')) if v.startswith('surface.') else find('palette', *v.split('.'))
        return tuple(int(v[i:i + 2], 16) for i in (1, 3, 5))
    return value(find('surface', 'app')), value(find('surface', 'panel'))


def runs(mask):
    pad = np.zeros((mask.shape[0], mask.shape[1] + 2), bool)
    pad[:, 1:-1] = mask
    step = np.diff(pad.astype(np.int8), axis=1)
    (row, start), (_, end) = np.nonzero(step == 1), np.nonzero(step == -1)
    keep = end - start >= LEAST
    return zip(row[keep], start[keep], end[keep])


def lines(px, ground, card):
    """Rows that are a line: (what, y, from, to). A card's shadow on the ground counts as ground."""
    r, g, b = px[..., 0], px[..., 1], px[..., 2]
    off, off_b = g - ground[1], b - ground[2]
    near = (off <= 2) & (off >= -16) & (off_b <= 2) & (off_b >= -16) & (abs(off - off_b) <= 4)
    faint = (abs(off) <= 0x60) & (abs(r - g) <= 10) & (abs(g - b) <= 10)
    fill = (abs(g - card[1]) <= 1) & (abs(b - card[2]) <= 1)
    up, line, down = slice(None, -2), slice(1, -1), slice(2, None)
    apart = (abs(g[line] - g[up]) >= 4) & (abs(g[line] - g[down]) >= 4) & faint[line]
    found = [('on the ground', *l) for l in runs(apart & near[up] & near[down] & (abs(g[up] - g[down]) <= 3))]
    # Lighter than a dark card: a card's own shadow is darker, and in light shadow and line look alike.
    if card[1] < 0x80:
        rim = apart & (g[line] >= card[1] + 8)
        found += [('along a card', *l) for l in runs(rim & (near[up] & fill[down] | fill[up] & near[down]))]
    return [(what, int(y) + 1, int(a), int(z)) for what, y, a, z in found]


def check(path):
    px = np.asarray(Image.open(path).convert('RGB')).astype(np.int16)
    themes = {n: colours(n) for n in ('light', 'dark')}
    share = {n: (px[::4, ::4] == np.array(c[0])).all(2).mean() for n, c in themes.items()}
    name = max(share, key=share.get)
    if share[name] < 0.001:
        return [f'{path}: no ground of the new look in it']
    out = [f'{path}: line {what}, y {y}, x {a}-{z}' for what, y, a, z in lines(px, *themes[name])]
    turned = np.ascontiguousarray(px.transpose(1, 0, 2))
    return out + [f'{path}: line {what}, x {x}, y {a}-{z}' for what, x, a, z in lines(turned, *themes[name])]


if __name__ == '__main__':
    with Pool(4) as pool:
        found = [line for part in pool.imap(check, sys.argv[1:]) for line in part]
    print('\n'.join(found) or 'no line on the ground')
    sys.exit(bool(found))
