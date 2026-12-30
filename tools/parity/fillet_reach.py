#!/usr/bin/env python3
"""Did a fillet leave or take material its ball can't have made? (Fins behind a thin rib, 12-30: a closed, valid body whose
volume matched its mesh.) A concave round only fills what no free ball of its radius reaches, a convex one only takes what no
ball inside the body reaches: any new skin farther than that is SUSPECT.

  fillet_reach.py ribs <cli>                                          made-up ribs, three of them thin ones that once got fins (picks and compare run it first)
  fillet_reach.py meshes <mm> <before.stl> <after.stl>
  fillet_reach.py picks <new cli> <docs> <mm> <picks.txt> [lanes]     each line: <document> face|edge (x, y, z) alone|propagation
  fillet_reach.py compare <old cli> <new cli> <docs> <mm> [lanes]     every face and edge of each document's last Part Studio
                                                                     (at most 120 faces); checks the ones the new build changes

Prints a line for each checked pick and ends with REACH DONE; exit 1 with a SUSPECT or a pick not measured. An old fault counts
too: look whether the old build has it. Needs numpy and scipy. The documents are copied, never opened in place."""
import concurrent.futures as cf, glob, json, os, re, shutil, subprocess, sys, tempfile
import numpy as np
from scipy.spatial import cKDTree


def spread(T, h):
    """points of the triangles ~h apart, farther where that takes over 600,000, each one's triangle and h: by its longest side, a row on that
    too, and its height, or a long drum's thin triangles take gigabytes"""
    sides = np.linalg.norm(T[:, [1, 2, 0]] - T, axis=2)
    first = sides.argmax(1)
    T = T[np.arange(len(T))[:, None], (first[:, None] + [0, 1, 2]) % 3]
    length = sides.max(1)
    height = np.linalg.norm(np.cross(T[:, 1] - T[:, 0], T[:, 2] - T[:, 0]), axis=1) / np.maximum(length, 1e-12)
    steps = lambda x: 2 ** np.clip(np.ceil(np.log2(np.maximum(x / h, 1))), 0, 9).astype(int)
    while (steps(length) * (steps(height) + 1)).sum() > 600000 and h < length.max():
        h *= 1.4
    counts, points, owner = np.stack([steps(length), steps(height)], 1), [], []
    for n, m in np.unique(counts, axis=0):
        w = np.flatnonzero((counts == (n, m)).all(1))
        v, u = np.meshgrid(np.r_[0, (np.arange(m) + 0.5) / m], (np.arange(n) + 0.5) / n, indexing='ij')
        v, u = v.ravel(), (u * (1 - v)).ravel()
        points.append(np.einsum('kp,tkx->tpx', np.stack([1 - u - v, u, v]), T[w]).reshape(-1, 3))
        owner.append(np.repeat(w, len(u)))
    return np.concatenate(points), np.concatenate(owner), h


def to_triangle(P, a, b, c):
    """distance of each point to its triangle"""
    ab, ac = b - a, c - a
    dot = lambda x, y: (x * y).sum(1)
    d1, d2, d3, d4, d5, d6 = (dot(e, P - q) for q in (a, b, c) for e in (ab, ac))
    va, vb, vc = d3 * d6 - d5 * d4, d5 * d2 - d1 * d6, d1 * d4 - d3 * d2
    with np.errstate(all='ignore'):
        q = a + ab * (vb / (va + vb + vc))[:, None] + ac * (vc / (va + vb + vc))[:, None]
        for on, v in (((d1 <= 0) & (d2 <= 0), a), ((d3 >= 0) & (d4 <= d3), b), ((d6 >= 0) & (d5 <= d6), c),
                      ((vc <= 0) & (d1 >= 0) & (d3 <= 0), a + ab * (d1 / (d1 - d3))[:, None]),
                      ((vb <= 0) & (d2 >= 0) & (d6 <= 0), a + ac * (d2 / (d2 - d6))[:, None]),
                      ((va <= 0) & (d4 >= d3) & (d5 >= d6), b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)))[:, None])):
            q = np.where(on[:, None], v, q)
    return np.linalg.norm(P - q, axis=1)


class Skin:
    def __init__(self, T, h):
        points, self.owner, h = spread(T, h)
        self.T, self.apart = T, 1.12 * h
        self.tree = cKDTree(points)

    def distance(self, P, enough, most=np.inf, rough=False):
        """distance of each point to the skin, exact but where at most `enough` or over `most`: more triangles are looked at till no other
        can be nearer (the 24 nearest points lie all on a knurl's thin triangles, on none of the plate's they end in), or by the 16 nearest
        points alone where `rough`: never too small"""
        best, left = np.full(len(P), 1e9), np.arange(len(P))
        for near in (2, 16):
            near = min(near, len(self.owner))
            gap, at = self.tree.query(P[left], k=near, workers=2)
            gap, at = gap.reshape(len(left), -1), at.reshape(len(left), -1)
            for t in at.T:
                best[left] = np.fmin(best[left], to_triangle(P[left], *self.T[self.owner[t]].transpose(1, 0, 2)))
            left = left[(best[left] > enough) & (gap[:, -1] < np.fmin(best[left], most) + self.apart)]
        if rough:
            return best
        for i in left:
            T = self.T[np.unique(self.owner[self.tree.query_ball_point(P[i], min(best[i], most) + self.apart)])]
            best[i] = to_triangle(np.broadcast_to(P[i], (len(T), 3)), *T.transpose(1, 0, 2)).min(initial=best[i])
        return best

    def holds(self, P):
        """is the point inside the body? (the solid angle)"""
        out = np.zeros(len(P), bool)
        for i, p in enumerate(P):
            a, b, c = (self.T - p).transpose(1, 0, 2)
            la, lb, lc = (np.linalg.norm(x, axis=1) for x in (a, b, c))
            turn = np.arctan2((a * np.cross(b, c)).sum(1), la * lb * lc + (a * b).sum(1) * lc + (b * c).sum(1) * la + (c * a).sum(1) * lb)
            out[i] = abs(turn.sum()) > np.pi
        return out


def reach(before, after, r):
    """the new skin's points a ball of radius r clear of the old skin holds: (points, inside the old body?, new points looked at)"""
    corners = lambda T: [tuple(sorted(map(tuple, t))) for t in T.round(5).tolist()]
    kept = set(corners(before))
    fresh = after[[t not in kept for t in corners(after)]]
    if not len(fresh):
        return np.zeros((0, 3)), np.zeros(0, bool), 0
    whole, limit = Skin(before, r / 12), max(0.02, r * 0.01)
    P = np.concatenate([fresh.reshape(-1, 3), spread(fresh, r / 3)[0]])
    for rough, most in ((True, 6000), (False, 900)):
        d = whole.distance(P, limit, rough=rough)
        P, d = P[d > limit], d[d > limit]
        if not len(P):
            return P, np.zeros(0, bool), 0
        if len(P) > most:
            some = np.union1d(np.argsort(-d)[:most // 3], np.random.default_rng(1).choice(len(P), most - most // 3, replace=False))
            P, d = P[some], d[some]
    lo, hi = P.min(0) - 2.1 * r, P.max(0) + 2.1 * r
    old = before[((before.max(1) >= lo) & (before.min(1) <= hi)).all(1)]
    old = Skin(old, r / 12)
    k = np.arange(600) + 0.5
    tilt, turn = np.arccos(1 - 2 * k / 600), np.pi * (1 + 5 ** 0.5) * k
    ways = np.stack([np.cos(turn) * np.sin(tilt), np.sin(turn) * np.sin(tilt), np.cos(tilt)], 1)
    held = np.zeros(len(P), bool)
    # up to 0.88: past a right-angled edge's end a ball reaches 0.09 r into its round, which stops flat there
    for f in (0.5, 0.75, 0.88):
        left = np.flatnonzero(~held & (d >= (1 - f) * r - limit))
        centres = (P[left, None] + f * r * ways[None]).reshape(-1, 3)
        gap, _ = old.tree.query(centres, workers=2)
        held[left[np.unique(np.flatnonzero(gap >= r + old.apart) // 600)]] = True
        clear = np.flatnonzero((gap >= r * (1 - 1e-3)) & ~held[np.repeat(left, 600)])
        if len(clear):
            held[left[np.unique(clear[old.distance(centres[clear], r * (1 - 1e-3), r) >= r * (1 - 1e-3)] // 600)]] = True
    return P[held], whole.holds(P[held]), len(P)


def verdict(before, after, r):
    P, inside, looked = reach(before, after, r)
    if not len(P):
        return f'ok, {looked} points of new skin'
    boxes = [f'{name} {n.sum()} points, {P[n].min(0).round(2).tolist()} to {P[n].max(0).round(2).tolist()}' for name, n in (('added', ~inside), ('taken', inside)) if n.any()]
    return 'SUSPECT ' + '; '.join(boxes)


def read_stl(path):
    b = open(path, 'rb').read()
    n = int.from_bytes(b[80:84], 'little')
    if len(b) == 84 + 50 * n:
        return np.frombuffer(b[84:], np.dtype([('n', '<f4', 3), ('v', '<f4', (3, 3)), ('a', '<u2')]))['v'].astype(float)
    return np.array(re.findall(rb'vertex\s+(\S+)\s+(\S+)\s+(\S+)', b), float).reshape(-1, 3, 3)


class App:
    """one document's copy (a new one without `doc`) open in one CLI's MCP server"""

    def __init__(self, cli, doc, work):
        self.work, self.n = work, 0
        copy = os.path.join(work, 'd.noshape')
        for e in ('', '-wal'):
            if doc and os.path.exists(doc + e):
                shutil.copy(doc + e, copy + e)
                os.chmod(copy + e, 0o600)
        env = {k: v for k, v in os.environ.items() if k != 'NOSHAPE_RESULT_STORE'}
        self.p = subprocess.Popen([cli, 'mcp'], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, env=env)
        self.ask('initialize', {'protocolVersion': '2024-11-05', 'capabilities': {}, 'clientInfo': {'name': 'reach', 'version': '1'}})
        self.op('document_open', path=copy) if doc else self.op('document_create', path=copy, length_unit='mm')
        parts = lambda t: self.op('query_parts', tab=t).get('parts') or []
        tabs = [t['name'] for t in self.op('document_info')['tabs'] if t['kind'] == 'Part Studio']
        self.tab = tabs[0] if not doc else next((t for t in reversed(tabs) if (p := parts(t)) and sum(q['faces'] for q in p) <= 120), None)

    def ask(self, method, params):
        self.n += 1
        self.p.stdin.write(json.dumps({'jsonrpc': '2.0', 'id': self.n, 'method': method, 'params': params}) + '\n')
        self.p.stdin.flush()
        for line in self.p.stdout:
            if line.startswith('{') and (m := json.loads(line)).get('id') == self.n:
                if 'error' in m:
                    raise RuntimeError(m['error'].get('message'))
                return m['result']
        raise RuntimeError('the CLI ended')

    def op(self, name, **args):
        r = self.ask('tools/call', {'name': name, 'arguments': args})
        text = r['content'][0]['text'] if r.get('content') else '{}'
        if r.get('isError'):
            raise RuntimeError(text)
        return r.get('structuredContent') or json.loads(text)

    def places(self):
        """(face|edge, its middle) -> id, only where one alone has that middle"""
        out = {}
        for kind in ('face', 'edge'):
            q = self.op('query_entities', tab=self.tab, kind=kind + 's')
            for e in q.get('entities') or q.get(kind + 's') or []:
                m = e.get('midpoint') or e.get('centroid') or e.get('center')
                if m:
                    out.setdefault((kind, tuple(round(x, 4) + 0.0 for x in m)), []).append(e['id'])
        return {k: v[0] for k, v in out.items() if len(v) == 1}

    def bodies(self):
        sign = lambda p: (p['faces'], p['edges'], round(p.get('volume') or 0, 6))
        return {p['id']: sign(p) for p in self.op('query_parts', tab=self.tab).get('parts') or []}

    def mesh(self, ids):
        out, T = os.path.join(self.work, 'm.stl'), []
        for i in ids:
            self.op('export_parts', tab=self.tab, parts=[i], format='STL', file=out, units='Millimeter', resolution='Fine')
            T.append(read_stl(out))
            os.remove(out)
        return np.concatenate(T)

    def fillet(self, id, mm, propagation, then):
        """picks one entity; then(bodies) while the fillet stands (None where it's refused)"""
        try:
            self.op('feature_add', tab=self.tab, type='fillet', params={'entities': [id], 'radius': f'{mm} mm', 'tangentPropagation': propagation})
        except RuntimeError:
            pass
        last = self.op('feature_list', tab=self.tab)['features'][-1]
        try:
            return then(self.bodies() if last['status'] == 'Ok' else None)
        finally:
            self.op('feature_delete', tab=self.tab, feature=last['id'])

    def end(self):
        self.p.kill()
        self.p.wait()


def changed(a, b):
    """the parts of `a` that `b` doesn't have; of twins only as many as `b` lacks"""
    left, out = list(b.values()), []
    for i in sorted(a, key=lambda i: a[i] != b.get(i)):
        if a[i] in left:
            left.remove(a[i])
        else:
            out.append(i)
    return out


def say(name, key, text):
    print(name, key[0], '(%s)' % ', '.join('%g' % x for x in key[1]), 'propagation' if key[2] else 'alone', text, flush=True)
    return text.startswith('ok')


def check(app, name, keys, mm, judge=lambda text, grown: text):
    """judge(what the check says, by how much the volume grew) -> what is said of the pick"""
    places, start, meshes, good = app.places(), app.bodies(), {}, True
    for key in keys:
        if key[:2] not in places:
            good &= say(name, key, 'NOT MEASURED: no such pick')
            continue

        def measure(now):
            if now is None:
                return None
            new, old = changed(now, start), changed(start, now)
            return app.mesh(new) if new else None, old, sum(p[2] for p in now.values()) - sum(p[2] for p in start.values())

        try:
            got = app.fillet(places[key[:2]], mm, key[2], measure)
            if got is None or got[0] is None:
                good &= say(name, key, judge('ok, refused' if got is None else 'ok, nothing changed', 0))
                continue
            for i in got[1]:
                if i not in meshes:
                    meshes[i] = app.mesh([i])
            good &= say(name, key, judge(verdict(np.concatenate([meshes[i] for i in got[1]]), got[0], float(mm)), got[2]))
        except (RuntimeError, OSError, ValueError) as e:
            good = say(name, key, f'NOT MEASURED: {str(e)[:120]}')
    return good


NOTCH = 'FILLET-FOOT-ROUND-BEHIND-A-THIN-RIB'


def rib_judged(text, grown, right, known):
    """`known`: the wrong volume NOTCH is about; any other one, the right one too, makes the check fail until that mark is gone"""
    volumes = f'{grown:.2f} mm³, right {right:.2f}'
    if known is not None and text.startswith('SUSPECT taken') and abs(grown - known) < 0.1:
        return f'ok but for {NOTCH}: {volumes}; {text[8:]}'
    if text.startswith('ok') and abs(grown - right) < 0.1:
        return f'{text}, {volumes}' if known is None else f'SUSPECT cured ({volumes}): take the mark for {NOTCH} out of RIBS'
    return f'SUSPECT {volumes}; {text}'


def rib(cli, thick, back, right, known):
    """a 24 mm wide rib on a plate that ends `back` behind its front side, 3 mm on that side: the round must not come out behind it"""
    with tempfile.TemporaryDirectory() as work:
        app = App(cli, None, work)
        try:
            for a, b, high, how in (((-40, -40), (40, back), 10, 'NEW'), ((-12, 0), (12, thick), 30, 'ADD')):
                sketch = app.op('sketch_create', tab=app.tab, plane='plane:top')['sketch']
                app.op('sketch_draw', tab=app.tab, sketch=sketch, shapes=[{'tool': 'corner_rectangle', 'points': [a, b]}])
                region = app.op('sketch_get', tab=app.tab, sketch=sketch)['regions'][0]['id']
                app.op('feature_add', tab=app.tab, type='extrude', params={'entities': [region], 'depth': f'{high} mm', 'operationType': how, 'defaultScope': True})
            return check(app, f'rib-{thick:g}-{back:g}', [('face', (0.0, 0.0, 20.0), False)], 3, lambda text, grown: rib_judged(text, grown, right, known))
        finally:
            app.end()


# thick, back, the right volume and the known wrong one: 20 and 6 before 40 are live's; live refuses 5.5 mm and thinner, so 3.25 is the round cut
# off at the rib's back, and so is 6 on a plate that ends there
RIBS = ((20, 40, -53.24, None), (6, 40, -37.48, -82.76), (3.25, 40, -60.49, -82.76), (6, 6, -53.77, -82.76))


def ribs(cli):
    return all([rib(cli, *r) for r in RIBS])


def results(cli, doc, mm):
    with tempfile.TemporaryDirectory() as work:
        app = App(cli, doc, work)
        try:
            places = app.places() if app.tab else {}
            return {(*at, how): app.fillet(id, mm, how, lambda b: b and sorted(b.values())) for at, id in places.items() for how in (False, True)}
        finally:
            app.end()


def document(old, new, doc, mm, keys):
    name = os.path.basename(doc)[:-len('.noshape')]
    try:
        if keys is None:
            with cf.ThreadPoolExecutor(2) as both:
                a, b = both.map(lambda cli: results(cli, doc, mm), (old, new))
            keys = [k for k in b if b[k] and b[k] != a.get(k)]
            print(name, f'{len(b)} picks, {len(keys)} changed or new', flush=True)
        if not keys:
            return True
        with tempfile.TemporaryDirectory() as work:
            app = App(new, doc, work)
            try:
                return check(app, name, keys, mm)
            finally:
                app.end()
    except (RuntimeError, OSError) as e:
        print(name, 'NOT MEASURED:', str(e)[:120], flush=True)
        return False


def main(a):
    if a[:1] == ['meshes'] and len(a) == 4:
        text = verdict(read_stl(a[2]), read_stl(a[3]), float(a[1]))
        print(text)
        return text.startswith('ok')
    if a[:1] == ['ribs'] and len(a) == 2:
        return ribs(a[1])
    if a[:1] == ['picks'] and len(a) in (5, 6):
        old, (new, docs, mm), wanted = None, a[1:4], {}
        for line in open(a[4]):
            if m := re.match(r'(\S+) (face|edge) \((.*)\) (alone|propagation)', line):
                wanted.setdefault(m[1], []).append((m[2], tuple(round(float(x), 4) + 0.0 for x in m[3].split(',')), m[4] == 'propagation'))
        jobs, lanes = [(f'{docs}/{d}.noshape', k) for d, k in wanted.items()], a[5:]
    elif a[:1] == ['compare'] and len(a) in (5, 6):
        old, new, docs, mm = a[1:5]
        jobs, lanes = [(d, None) for d in sorted(glob.glob(f'{docs}/*.noshape'))], a[5:]
    else:
        sys.exit(__doc__)
    if not jobs:
        sys.exit('nothing to check')
    with cf.ThreadPoolExecutor(int(lanes[0]) if lanes else 4) as lanes:
        first = lanes.submit(ribs, new)
        good = all(list(lanes.map(lambda j: document(old, new, j[0], mm, j[1]), jobs))) & first.result()
    print('REACH DONE', 'ok' if good else 'with a SUSPECT or a pick not measured')
    return good


if __name__ == '__main__':
    sys.exit(0 if main(sys.argv[1:]) else 1)
