#!/usr/bin/env python3
"""Did a fillet leave or take material its ball can't have made? (Fins behind a thin rib, 12-30: a closed, valid body whose
volume matched its mesh.) A concave round only fills what no free ball of its radius reaches, a convex one only takes what no
ball inside the body reaches: any new skin farther than that is SUSPECT. So is a stretch of a picked edge (of a picked face's edges) that is still
sharp in the new body, unless it starts at an end the pick's line names as a stop.

  fillet_reach.py ribs <cli>                                          made-up ribs, three of them thin ones that once got fins (picks and compare run it first)
  fillet_reach.py meshes <mm> <before.stl> <after.stl>
  fillet_reach.py picks <new cli> <docs> <mm> <picks.txt> [lanes]     each line: <document> face|edge (x, y, z) alone|propagation [stops (x, y, z)]...
  fillet_reach.py compare <old cli> <new cli> <docs> <mm> [lanes]     every face and edge of each document's last Part Studio
                                                                     (at most 120 faces); checks the ones the new build changes

Prints a line for each checked pick and ends with REACH DONE; exit 1 with a SUSPECT or a pick not measured. An old fault counts
too: look whether the old build has it. Needs numpy and scipy. The documents are copied, never opened in place."""
import concurrent.futures as cf, glob, json, os, re, shutil, subprocess, sys, tempfile
import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components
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


SHARP = 25.0


def joints(T):
    """the lines two triangles meet in: their ends (n, 2, 3), the angle there (180 where not just two meet) the two triangles, whether
    it is just two, and the ends' numbers"""
    places, ids = np.unique(T.reshape(-1, 3).round(4) + 0.0, axis=0, return_inverse=True)
    ids = ids.reshape(-1, 3)
    n = np.cross(T[:, 1] - T[:, 0], T[:, 2] - T[:, 0])
    size = np.linalg.norm(n, axis=1)
    real = np.flatnonzero((size > 1e-12) & (ids[:, 0] != ids[:, 1]) & (ids[:, 1] != ids[:, 2]) & (ids[:, 2] != ids[:, 0]))
    n = n / np.maximum(size, 1e-300)[:, None]
    lines = np.sort(np.concatenate([ids[real][:, [i, (i + 1) % 3]] for i in range(3)]), axis=1)
    owner = np.tile(real, 3)
    order = np.lexsort(lines.T[::-1])
    lines, owner = lines[order], owner[order]
    first = np.flatnonzero(np.r_[True, (lines[1:] != lines[:-1]).any(1)])
    many = np.diff(np.r_[first, len(lines)])
    a, b = owner[first], owner[np.minimum(first + 1, len(owner) - 1)]
    angle = np.degrees(np.arccos(np.clip((n[a] * n[b]).sum(1), -1, 1)))
    angle[many != 2] = 180
    return places[lines[first]], angle, np.stack([a, b], 1), many == 2, lines[first]


def rim(before, face):
    """the sharp lines round one face (as query_entities tells it), None where the mesh has no such face"""
    ends, angle, both, two, _ = joints(before)
    n = np.cross(before[:, 1] - before[:, 0], before[:, 2] - before[:, 0])
    size = np.linalg.norm(n, axis=1)
    on, flat = np.ones(len(before), bool), SHARP
    if face.get('surface') == 'plane' and face.get('normal'):
        way, flat = np.array(face['normal'], float), 0.1
        on = (np.abs((before - np.array(face['centroid'], float)) @ way) < 2e-3).all(1) & (n @ way > 0.99 * size)
    elif face.get('surface') == 'cylinder' and face.get('axis') and face.get('radius'):
        out, way = before - np.array(face['axis']['origin'], float), np.array(face['axis']['direction'], float)
        on = (np.abs(np.linalg.norm(np.cross(out, way), axis=2) - face['radius']) < 2e-3).all(1) & (np.abs(n @ way) < 0.05 * size)
    elif face.get('surface') == 'torus' and face.get('axis') and face.get('major_radius'):
        out, way = before - np.array(face['axis']['origin'], float), np.array(face['axis']['direction'], float)
        high = out @ way
        across = np.sqrt(np.maximum((out ** 2).sum(2) - high ** 2, 0)) - face['major_radius']
        on = (np.abs(np.hypot(across, high) - face['minor_radius']) < 2e-3).all(1)
    join = two & (angle < flat) & on[both].all(1)
    group = connected_components(coo_matrix((np.ones(join.sum()), both[join].T), shape=(len(before),) * 2), directed=False)[1]
    area = np.bincount(group, size / 2)
    middle = np.stack([np.bincount(group, size / 2 * before.mean(1)[:, i]) for i in range(3)], 1) / np.maximum(area, 1e-300)[:, None]
    wide = face['area'] ** 0.5
    off = np.maximum(np.abs(area / face['area'] - 1), np.linalg.norm(middle - np.array(face['centroid'], float), axis=1) / wide)
    if off.min() > 0.08:
        return None
    mine = group[both] == off.argmin()
    return ends[(angle >= SHARP) & (mine[:, 0] != mine[:, 1])]


def along(before, edge, bend=SHARP):
    """the sharp lines of one edge (as query_entities tells it), None where the mesh has no such edge"""
    ends, angle, _, _, names = joints(before)
    first, last, middle = (np.array(edge[k], float) for k in ('start', 'end', 'midpoint'))
    lines, corners = np.flatnonzero(angle >= bend), {}
    for i in lines:
        for e in names[i]:
            corners.setdefault(e, []).append(i)
    for seed in (i for i in lines if np.linalg.norm(ends[i] - first, axis=1).min() < 2e-3):
        side = np.linalg.norm(ends[seed] - first, axis=1).argmax()
        here, at, found, i = ends[seed][side], names[seed][side], [seed], seed
        while np.linalg.norm(here - last) > 2e-3:
            way = 2 * here - ends[i].sum(0)
            on = [(way @ (ends[j].sum(0) - 2 * here) / np.linalg.norm(way) / np.linalg.norm(ends[j][1] - ends[j][0]), j) for j in corners[at] if j != i]
            if not on or max(on)[1] in found:
                break
            i = max(on)[1]
            found.append(i)
            side = int(names[i][0] == at)
            here, at = ends[i][side], names[i][side]
        path = ends[found]
        if edge.get('curve') == 'circle':
            on = (np.abs(np.linalg.norm(path - np.array(edge['center'], float), axis=2) - edge['radius']) < 2e-3).all()
        else:  # a closed curve's midpoint is its centre
            on = edge.get('closed') or (np.linalg.norm(path.mean(1) - middle, axis=1) - np.linalg.norm(path[:, 1] - path[:, 0], axis=1) / 2).min() < 1e-3 + 0.06 * edge['length']
        # the mesh's lines cut a curved edge a little short
        if on and abs(np.linalg.norm(path[:, 1] - path[:, 0], axis=1).sum() - edge['length']) < 0.03 * edge['length']:
            return path[angle[found] >= SHARP]
    if bend == SHARP:  # an edge that is sharp on a part of its way only
        return along(before, edge, SHARP / 3)
    smooth = ends[angle < SHARP]
    smooth = smooth[np.linalg.norm(smooth - first, axis=2).min(1) < 2e-3]
    way = smooth[:, 1] - smooth[:, 0]
    if edge.get('curve') == 'line':
        on = np.linalg.norm(np.cross(way, last - first), axis=1) < 0.01 * np.linalg.norm(way, axis=1) * edge['length']
    elif edge.get('curve') == 'circle':
        out = smooth - np.array(edge['center'], float)
        on = (np.abs(np.linalg.norm(out, axis=2) - edge['radius']) < 2e-3).all(1) & (np.abs(out @ np.array(edge['axis'], float)) < 2e-3).all(1)
    else:
        on = np.zeros(len(smooth), bool)
    return ends[:0] if on.any() else None


def left_sharp(picked, after, r, stops=()):
    """the points of the picked lines where the new body still has a sharp line along them, and the length these stand for; a stretch from one of
    the ends in `stops` doesn't count"""
    ends, angle, *_ = joints(after)
    ends = ends[angle >= SHARP]
    way, size = picked[:, 1] - picked[:, 0], np.linalg.norm(picked[:, 1] - picked[:, 0], axis=1)
    many = np.ceil(size / (r / 10)).astype(int)
    line = np.repeat(np.arange(len(picked)), many)
    step = np.concatenate([(np.arange(m) + 0.5) / m for m in many]) if len(many) else np.zeros(0)
    P = picked[line, 0] + step[:, None] * way[line]
    a, u = ends[:, 0], ends[:, 1] - ends[:, 0]
    long = np.linalg.norm(u, axis=1)
    sharp = np.zeros(len(P), bool)
    for i, p in enumerate(P):
        t = np.clip(((p - a) * u).sum(1) / long ** 2, 0, 1)
        near = np.linalg.norm(a + t[:, None] * u - p, axis=1) < 0.015 * r
        # a line that only crosses the picked one doesn't count
        sharp[i] = (np.abs(u[near] @ way[line[i]]) > 0.9 * long[near] * size[line[i]]).any()
    P, share = P[sharp], (size / np.maximum(many, 1))[line][sharp]
    if not len(P):
        return P, 0
    # less than r / 7 in one place is where another line of the new body ends beside the picked one
    group = connected_components(cKDTree(P).sparse_distance_matrix(cKDTree(P), r / 7), directed=False)[1]
    real = np.bincount(group, share) > r / 7
    for stop in stops:
        real[group[np.linalg.norm(P - np.array(stop, float), axis=1) < r / 5]] = False
    real = real[group]
    return P[real], share[real].sum()


def edges_judged(text, before, after, r, picked, stops=()):
    """`text`, the ball's verdict, and that of the picked edge or face: no stretch of a picked edge may stay sharp"""
    lines = (rim if 'area' in picked else along)(before, picked)
    if lines is None:
        return f'NOT MEASURED: no picked edge found in the mesh; {text}'
    P, long = left_sharp(lines, after, r, stops)
    if not len(P):
        return text
    return f'SUSPECT {long:.2f} mm of the picked edges still sharp, {P.min(0).round(2).tolist()} to {P.max(0).round(2).tolist()}; {text}'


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
        out, self.told = {}, {}
        for kind in ('face', 'edge'):
            q = self.op('query_entities', tab=self.tab, kind=kind + 's')
            for e in q.get('entities') or q.get(kind + 's') or []:
                m = e.get('midpoint') or e.get('centroid') or e.get('center')
                if m:
                    self.told[e['id']] = e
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
            old = np.concatenate([meshes[i] for i in got[1]])
            text = edges_judged(verdict(old, got[0], float(mm)), old, got[0], float(mm), app.told[places[key[:2]]], key[3:])
            good &= say(name, key, judge(text, got[2]))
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
            if m := re.match(r'(\S+) (face|edge) \(([^)]*)\) (alone|propagation)((?: stops \([^)]*\))*)', line):
                at = lambda text: tuple(round(float(x), 4) + 0.0 for x in text.split(','))
                wanted.setdefault(m[1], []).append((m[2], at(m[3]), m[4] == 'propagation', *map(at, re.findall(r'\(([^)]*)\)', m[5]))))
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
