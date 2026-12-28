#!/usr/bin/env python3
"""The new look's flat icons (docs/DESIGN.md "Icons"): everything that stands for something 2D, in one tone.

    tools/icongen/flat.py [folder]      writes them to crates/app/assets/icons/flat, or to a folder

Lines are 2 wide with round ends, boxes' corners 2 round on the line, points 2.25 round, what doesn't touch stands at least
1.5 apart, all within 3 to 21 (round things 2 to 22). An icon is a list of pieces: lines `S`, filled shapes `F`.
"""
import math
import re
import sys
from pathlib import Path

ART = Path(__file__).resolve().parents[2] / "crates/app/assets/icons/flat"
GAP = 1.5
ICONS = {}


def n(v):
    s = f"{v:.3f}".rstrip("0").rstrip(".")
    return "0" if s in ("-0", "") else s


def S(d, tone="primary"):
    return [("s", d, tone)]


def F(d, tone="primary"):
    return [("f", d, tone)]


def dot(x, y, r=2.25):
    return F(f"M{n(x - r)} {n(y)}a{n(r)} {n(r)} 0 1 0 {n(2 * r)} 0a{n(r)} {n(r)} 0 1 0 {n(-2 * r)} 0Z")


def dots(*at, r=2.25):
    return [p for x, y in at for p in dot(x, y, r)]


def box(x0, y0, x1, y1, r=2):
    k = f"A{n(r)} {n(r)} 0 0 1 "
    return S(f"M{n(x0 + r)} {n(y0)}H{n(x1 - r)}{k}{n(x1)} {n(y0 + r)}V{n(y1 - r)}{k}{n(x1 - r)} {n(y1)}H{n(x0 + r)}{k}{n(x0)} {n(y1 - r)}V{n(y0 + r)}{k}{n(x0 + r)} {n(y0)}Z")


def ring(x, y, r):
    return S(f"M{n(x + r)} {n(y)}A{n(r)} {n(r)} 0 0 1 {n(x - r)} {n(y)}A{n(r)} {n(r)} 0 0 1 {n(x + r)} {n(y)}Z")


def at(c, r, deg):
    a = math.radians(deg)
    return (c[0] + r * math.cos(a), c[1] + r * math.sin(a))


def p(q):
    return f"{n(q[0])} {n(q[1])}"


def arc(c, r, a0, a1):
    return S(f"M{p(at(c, r, a0))}A{n(r)} {n(r)} 0 {int(abs(a1 - a0) > 180)} {int(a1 > a0)} {p(at(c, r, a1))}")


def head(tip, deg, leg=3.0, half=45):
    """An open arrowhead whose tip looks to `deg` (0 to the right, 90 down)."""
    a, b = at(tip, leg, deg + 180 - half), at(tip, leg, deg + 180 + half)
    return S(f"M{p(a)}L{p(tip)}L{p(b)}")


def arrow(a, b, leg=3.0, both=False):
    deg = math.degrees(math.atan2(b[1] - a[1], b[0] - a[0]))
    return S(f"M{p(a)}L{p(b)}") + head(b, deg, leg) + (head(a, deg + 180, leg) if both else [])


def arc_arrow(c, r, a0, a1, leg=3.0, both=False):
    """An arc from `a0` to `a1` with a head at `a1`; the head leans in with the arc."""
    way = 1 if a1 > a0 else -1
    lean = math.degrees(leg / r / 2)
    out = arc(c, r, a0, a1) + head(at(c, r, a1), a1 + way * (90 - lean), leg)
    return out + (head(at(c, r, a0), a0 - way * (90 - lean), leg) if both else [])


def dashes(c, r, *spans):
    return [q for a0, a1 in spans for q in arc(c, r, a0, a1)]


def poly(*pts, r=0.8, tone="primary"):
    """A filled polygon with round corners."""
    d, m = "", len(pts)
    for i, b in enumerate(pts):
        a, c = pts[i - 1], pts[(i + 1) % m]
        u, v = ((a[0] - b[0], a[1] - b[1]), (c[0] - b[0], c[1] - b[1]))
        lu, lv = math.hypot(*u), math.hypot(*v)
        half = math.acos(max(-1, min(1, (u[0] * v[0] + u[1] * v[1]) / lu / lv))) / 2
        cut = min(r / math.tan(half), 0.45 * min(lu, lv))
        rr = cut * math.tan(half)
        s, e = (b[0] + u[0] / lu * cut, b[1] + u[1] / lu * cut), (b[0] + v[0] / lv * cut, b[1] + v[1] / lv * cut)
        turn = int(u[0] * v[1] - u[1] * v[0] < 0)
        d += f"{'L' if d else 'M'}{p(s)}A{n(rr)} {n(rr)} 0 0 {turn} {p(e)}"
    return F(d + "Z", tone)


def outline(*pts, r=2):
    """A closed line with round corners."""
    return [("s", i[1], i[2]) for i in poly(*pts, r=r)]


def line(*pts, r=2):
    """An open line with round corners."""
    d = f"M{p(pts[0])}"
    for a, b, c in zip(pts, pts[1:], pts[2:]):
        u, v = ((a[0] - b[0], a[1] - b[1]), (c[0] - b[0], c[1] - b[1]))
        lu, lv = math.hypot(*u), math.hypot(*v)
        cut = r / math.tan(math.acos((u[0] * v[0] + u[1] * v[1]) / lu / lv) / 2)
        s, e = (b[0] + u[0] / lu * cut, b[1] + u[1] / lu * cut), (b[0] + v[0] / lv * cut, b[1] + v[1] / lv * cut)
        d += f"L{p(s)}A{n(r)} {n(r)} 0 0 {int(u[0] * v[1] - u[1] * v[0] < 0)} {p(e)}"
    return S(d + f"L{p(pts[-1])}")


def block(x0, y0, x1, y1, r=0.8):
    return poly((x0, y0), (x1, y0), (x1, y1), (x0, y1), r=r)


def plus(x=17.5, y=17.5, a=2.5):
    return S(f"M{n(x - a)} {n(y)}H{n(x + a)}M{n(x)} {n(y - a)}V{n(y + a)}")


def cross(x=17.5, y=17.5, a=2.25):
    return S(f"M{n(x - a)} {n(y - a)}L{n(x + a)} {n(y + a)}M{n(x + a)} {n(y - a)}L{n(x - a)} {n(y + a)}")


def move(items, dx, dy):
    """Pieces written with absolute commands and circles, moved."""
    def shift(d):
        out, cmd, k = [], "", 0
        for t in re.findall(r"[A-Za-z]|-?\d*\.?\d+", d):
            if t.isalpha():
                cmd, k = t, 0
                out.append(t)
                continue
            v = float(t)
            if cmd in "MLCQ":
                v += dx if k % 2 == 0 else dy
            elif cmd == "H":
                v += dx
            elif cmd == "V":
                v += dy
            elif cmd == "A" and k % 7 >= 5:
                v += dx if k % 7 == 5 else dy
            k += 1
            out.append(n(v))
        return re.sub(r" ?([A-Za-z]) ?", r"\1", " ".join(out))
    return [(i[0], shift(i[1]), *i[2:]) for i in items]


# ---------- cutting lines open round a sign ----------
def runs(d):
    """A line's lines and arcs: [(at(t), written(t0, t1))] a stroke."""
    toks, out, cur, start, run, i, cmd = re.findall(r"[A-Za-z]|-?\d*\.?\d+", d), [], (0, 0), (0, 0), [], 0, ""

    def straight(a, b):
        f = lambda t: (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
        return (f, lambda t0, t1: f"L{p(f(t1))}", math.dist(a, b), False)

    def round_(a, b, r, large, sweep):
        h = math.dist(a, b) / 2
        r = max(r, h)
        k = math.sqrt(max(r * r - h * h, 0)) * (-1 if large == sweep else 1)
        ux, uy = (b[0] - a[0]) / (2 * h), (b[1] - a[1]) / (2 * h)
        c = ((a[0] + b[0]) / 2 - uy * k, (a[1] + b[1]) / 2 + ux * k)
        a0, a1 = math.atan2(a[1] - c[1], a[0] - c[0]), math.atan2(b[1] - c[1], b[0] - c[0])
        if sweep and a1 < a0:
            a1 += 2 * math.pi
        if not sweep and a1 > a0:
            a1 -= 2 * math.pi
        f = lambda t: (c[0] + r * math.cos(a0 + (a1 - a0) * t), c[1] + r * math.sin(a0 + (a1 - a0) * t))
        return (f, lambda t0, t1: f"A{n(r)} {n(r)} 0 {int(abs(a1 - a0) * (t1 - t0) > math.pi)} {sweep} {p(f(t1))}", abs(a1 - a0) * r, r <= 3)

    def num():
        nonlocal i
        i += 1
        return float(toks[i - 1])
    while i < len(toks):
        if toks[i].isalpha():
            cmd = toks[i]
            i += 1
        if cmd == "M":
            if run:
                out.append((run, False))
            cur = start = (num(), num())
            run, cmd = [], "L"
            continue
        if cmd == "Z":
            if math.dist(cur, start) > 1e-6:
                run.append(straight(cur, start))
            out.append((run, True))
            run, cur = [], start
            continue
        was = cur
        if cmd == "L":
            cur = (num(), num())
        elif cmd == "H":
            cur = (num(), cur[1])
        elif cmd == "V":
            cur = (cur[0], num())
        elif cmd == "A":
            r, _, _, large, sweep = num(), num(), num(), int(num()), int(num())
            cur = (num(), num())
            run.append(round_(was, cur, r, large, sweep))
            continue
        else:
            raise ValueError(cmd)
        if math.dist(was, cur) > 1e-6:
            run.append(straight(was, cur))
    if run:
        out.append((run, False))
    return out


def points(items):
    """Points on the pieces and how far their ink reaches from them."""
    out = []
    for i in items:
        for run, _ in runs(absolute(i[1])):
            for f, _, long, _ in run:
                m = max(2, int(long / 0.05))
                out += [(*f(k / m), 1.0 if i[0] == "s" else 0.0) for k in range(m + 1)]
    return out


def absolute(d):
    """Dots are written with relative arcs: made absolute."""
    def circle(m):
        x, y, r = (float(v) for v in m.groups())
        return f"M{n(x)} {n(y)}A{n(r)} {n(r)} 0 1 0 {n(x + 2 * r)} {n(y)}A{n(r)} {n(r)} 0 1 0 {n(x)} {n(y)}Z"
    return re.sub(r"M(\S+) (\S+?)a(\S+) \S+ 0 1 0 \S+ 0a\S+ \S+ 0 1 0 \S+ 0Z", circle, d)


def end(q):
    return q[2](q[1])


def straighten(part, k, tip, run, closed):
    """A cut line stops on a straight: no stub of less than 2 after a corner, and no cut corner."""
    if not closed and math.dist(tip(part[k]), run[0][0](0) if k == 0 else run[-1][0](1)) < 1e-6 and not part[k][5]:
        return
    while len(part) > 1 and (part[k][5] or part[k][4] * (part[k][1] - part[k][0]) < 2 and part[k + 1 if k == 0 else k - 1][5]):
        part.pop(k)


def clear(items, sign, gap=GAP, least=0.6):
    """`items` with their lines cut open so that they stay `gap` clear of `sign`, and `sign`."""
    from bisect import bisect
    near = sorted(points(sign))
    xs = [q[0] for q in near]

    def free(q):
        lo, hi = bisect(xs, q[0] - gap - 2.1), bisect(xs, q[0] + gap + 2.1)
        return all((q[0] - x) ** 2 + (q[1] - y) ** 2 >= (gap + 1 + w - 0.01) ** 2 for x, y, w in near[lo:hi])
    out = []
    for i in items:
        if i[0] != "s":
            out.append(i)
            continue
        d = ""
        for run, closed in runs(i[1]):
            kept = []
            for f, written, long, corner in run:
                m = max(8, int(long / 0.02))
                ok, k = [free(f(j / m)) for j in range(m + 1)], 0
                while k <= m:
                    if not ok[k]:
                        k += 1
                        continue
                    e = k
                    while e < m and ok[e + 1]:
                        e += 1
                    if e > k:
                        kept.append((k / m, e / m, f, written, long, corner))
                    k = e + 1
            parts = []
            for q in kept:
                if parts and q[0] == 0 and math.dist(end(parts[-1][-1]), q[2](0)) < 1e-6:
                    parts[-1].append(q)
                else:
                    parts.append([q])
            whole = closed and len(parts) == 1 and math.dist(parts[0][0][2](parts[0][0][0]), end(parts[0][-1])) < 1e-6
            if closed and len(parts) > 1 and math.dist(parts[0][0][2](parts[0][0][0]), end(parts[-1][-1])) < 1e-6:
                parts[-1] += parts.pop(0)
            for part in parts:
                if not whole:
                    straighten(part, 0, lambda q: q[2](q[0]), run, closed)
                    straighten(part, -1, end, run, closed)
                if sum(long * (t1 - t0) for t0, t1, _, _, long, _ in part) >= least:
                    t0, _, f = part[0][:3]
                    d += f"M{p(f(t0))}{''.join(q[3](q[0], q[1]) for q in part)}{'Z' if whole else ''}"
        if d:
            out.append(("s", d, i[2]))
    return out + sign


def toned(items, tone):
    return [(i[0], i[1], tone) for i in items]


def svg(items):
    out = []
    for tone in dict.fromkeys(i[2] for i in items if i[0] == "s"):
        lines = "".join(i[1] for i in items if i[0] == "s" and i[2] == tone)
        out.append(f'  <path fill="none" stroke="var(--{tone})" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" d="{lines}"/>')
    for tone in dict.fromkeys(i[2] for i in items if i[0] == "f"):
        out.append(f'  <path fill="var(--{tone})" fill-rule="evenodd" d="{"".join(i[1] for i in items if i[0] == "f" and i[2] == tone)}"/>')
    return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">\n' + "\n".join(out) + "\n</svg>\n"


def icon(names, *pieces):
    for name in names.split():
        assert name not in ICONS, name
        ICONS[name] = [q for piece in pieces for q in piece]


def retone(text):
    """A drawn icon made of lines and small shapes that needs no new drawing: one tone, and lines 2 wide."""
    text = re.sub(r"var\(--secondary(-line)?\)", "var(--primary)", text)
    if 'viewBox="0 0 24 24"' in text:
        text = re.sub(r'stroke-width="(?:1\.[5-9]\d*|2\.[1-9]\d*|3)"', 'stroke-width="2"', text)
    return text


if __name__ == "__main__":
    sys.path.insert(0, str(Path(__file__).parent))
    import flat
    import flat_art  # noqa: F401
    folder = Path(sys.argv[1]) if len(sys.argv) > 1 else ART
    folder.mkdir(parents=True, exist_ok=True)
    for name, items in flat.ICONS.items():
        (folder / f"{name}.svg").write_text(svg(items))
    for name in flat_art.RETONED:
        (folder / f"{name}.svg").write_text(retone((ART / f"{name}.svg").read_text()))
    print(len(flat.ICONS), "drawn,", len(flat_art.RETONED), "in one tone")
