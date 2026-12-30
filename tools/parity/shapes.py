"""shapes.py: every body after EVERY feature of a document, in two builds, so that a feature that stays Ok but changes its shape shows.
Run it before landing a change that can alter geometry (a fillet, a Boolean, the volumes), for all the compatibility documents.

  shapes.py walk <noshape-cli> <doc.noshape> <out.json>      one document in one build (release CLI, nice 19)
  shapes.py diff <tag A> <dir A> <tag B> <dir B> [docs dir]  two folders of walks; A is the reference (the last release)
  shapes.py test                                             the planted faults: must find a shrunk body, a lost one and a missing walk

The bar goes down each Part Studio tab's list and the bodies are measured at every step. Once a tab's bodies take over 3 s to measure
(imported ones), only every 10th feature and the last are; NOSKIP=1 measures them all. Put those walks in <dir>-full: diff takes them
by itself when both sides have them. diff lists first the LOST solids (more than 10 % of the volume gone, even if the feature is Ok),
then each feature whose bodies differ (FIRST = the one that starts it). A document that wasn't walked in both builds, or whose feature
lists differ, is NOT MEASURED, never the same. A body that is the same but stands somewhere else is MOVED (its centre by more than 0.001 mm, or its
box by more than 1 % of its size); a walk made before 12-30 has no places, and the bar then says so. SHW: the folder for the copies (default: the temporary one); the document itself is
never opened. It doesn't time anything."""
import contextlib, glob, io, json, os, shutil, subprocess, sys, tempfile, time


class Cli:
    def __init__(self, binary):
        env = dict(os.environ, DISPLAY=''); env.pop('NOSHAPE_RESULT_STORE', None)
        self.p = subprocess.Popen([binary, 'mcp'], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, bufsize=1, env=env)
        self.i = 0
        self.rpc('initialize', {'protocolVersion': '2024-11-05', 'capabilities': {}, 'clientInfo': {'name': 'shapes', 'version': '1'}})
        self.send({'jsonrpc': '2.0', 'method': 'notifications/initialized'})
    def send(self, m): self.p.stdin.write(json.dumps(m) + '\n')
    def rpc(self, method, params):
        self.i += 1; self.send({'jsonrpc': '2.0', 'id': self.i, 'method': method, 'params': params})
        while True:
            line = self.p.stdout.readline()
            if not line: raise RuntimeError('the CLI ended')
            m = json.loads(line)
            if m.get('id') == self.i: return m
    def __call__(self, tool, args):
        m = self.rpc('tools/call', {'name': tool, 'arguments': args})
        if 'error' in m: raise RuntimeError(f"{tool}: {m['error']}")
        txt = ''.join(c.get('text', '') for c in m['result'].get('content', []))
        if m['result'].get('isError'): raise RuntimeError(f'{tool}: {txt[:500]}')
        return json.loads(txt) if txt.strip() else {}
    def end(self): self.p.kill(); self.p.wait()


def place(p):   # [centre, box min, box max] in mm, None where the CLI gives none
    b = p.get('bounding_box') or {}
    return [p.get('centroid'), b.get('min'), b.get('max')]


def walk(binary, doc, out):
    W = tempfile.mkdtemp(dir=os.environ.get('SHW')); cp = f'{W}/d.noshape'; t0 = time.time(); c = None
    try:
        for e in ('', '-wal', '-shm'):
            if os.path.exists(doc + e): shutil.copy(doc + e, cp + e); os.chmod(cp + e, 0o600)
        c = Cli(binary); c('document_open', {'path': cp}); r = {}
        for n in [t['name'] for t in c('document_info', {})['tabs'] if 'studio' in (k := str(t.get('type', t.get('kind', ''))).lower()) and 'part' in k]:
            F = c('feature_list', {'tab': n})['features']; steps = []; slow = False
            for i in range(1, len(F) + 1):
                if slow and not os.environ.get('NOSKIP') and i % 10 and i != len(F): steps.append(None); continue
                c('feature_rollback', {'tab': n, 'index': i})
                q = time.time(); P = c('query_parts', {'tab': n}); slow = slow or time.time() - q > 3
                steps.append([[k] + [p.get(x) for x in ('kind', 'faces', 'edges')] + [p.get('volume') or 0, p.get('surface_area') or p.get('area') or 0, place(p)]
                              for k in ('parts', 'surfaces', 'curves') for p in (P.get(k) or []) if isinstance(p, dict)])
            r[n] = {'features': [[f['name'], f.get('type'), f['status']] for f in F], 'steps': steps}
        with open(out + '.new', 'w') as f: json.dump({'tabs': r, 's': round(time.time() - t0, 1)}, f)
        os.replace(out + '.new', out)
    finally:
        if c: c.end()
        shutil.rmtree(W, ignore_errors=True)


def near(x, y): return abs(x - y) <= 1e-6 * max(abs(x), abs(y), 1e-9)
def apart(a, b):   # how far the same body stands from its place in A, in mm (0 = there, or not known)
    if len(a) < 7 or len(b) < 7: return 0
    (c, lo, hi), (d, l2, h2) = a[6], b[6]; most = lambda p, q: max(abs(x - y) for x, y in zip(p, q))
    if c and d and most(c, d) > 1e-3: return most(c, d)
    if not (lo and hi and l2 and h2): return 0
    m = max(most(lo, l2), most(hi, h2)); return m if m > max(0.01, 0.01 * most(lo, hi)) else 0
def left(A, B):   # bodies of A without a partner in B, those of B without one in A, and the partners that stand elsewhere
    B = list(B); L = []; M = []
    for there in (True, False):   # first the ones in place, so that equal bodies pair rightly
        for a in A if there else rest:
            for j, b in enumerate(B):
                if a[:4] == b[:4] and near(a[4], b[4]) and near(a[5], b[5]) and (not there or not apart(a, b)):
                    if not there: M.append([a, b])
                    del B[j]; break
            else: L.append(a)
        if there: rest, L = L, []
    return L, B, M
def lost(A, B):   # solids of A that lost more than 10 % of their volume in B (largest with largest), or have no solid left
    v = lambda L: sorted((x[4] for x in L if x[1] == 'Solid'), reverse=True)
    a, b = v(A), v(B); b += [0.0] * (len(a) - len(b))
    return [(x, y) for x, y in zip(a, b) if y < 0.9 * x]
def load(da, db, d):   # both sides from the full walks (<dir>-full, every feature) where both exist, else both from the usual ones
    f = all(os.path.exists(f'{x}-full/{d}.json') for x in (da, db))
    return (json.load(open(f'{x}{"-full" if f else ""}/{d}.json'))['tabs'] for x in (da, db))
def diff(ta, da, tb, db, docs='-'):
    rows = []; losses = []
    nd = nf = nb = ns = np = 0; bad = []; chg = mv = 0
    for d in sorted({os.path.basename(p).rsplit('.', 1)[0] for p in (glob.glob(docs + '/*.noshape') if docs != '-' else glob.glob(da + '/*.json') + glob.glob(db + '/*.json'))}):
        try: a, b = load(da, db, d)
        except Exception as e: bad.append(f'{d} ({type(e).__name__})'); continue
        if {t: [f[0] for f in a[t]['features']] for t in a} != {t: [f[0] for f in b[t]['features']] for t in b}: bad.append(f'{d} (feature lists)'); continue
        nd += 1
        for t in a:
            prev = ([], [], [])
            for i, f in enumerate(a[t]['features']):
                nf += 1
                if a[t]['steps'][i] is None or b[t]['steps'][i] is None: ns += 1; continue
                nb += len(a[t]['steps'][i]); np += sum(len(x) > 6 for x in a[t]['steps'][i]) if any(len(x) > 6 for x in b[t]['steps'][i]) else 0; D = left(a[t]['steps'][i], b[t]['steps'][i])
                if D[:2] != prev[:2] and (D[0] or D[1]):
                    chg += 1; new = not (prev[0] or prev[1]); s = lambda L: [f'{x[1]} {x[2]}f {x[3]}e vol {x[4]:.9g} area {x[5]:.7g}' for x in L][:3]
                    rows.append(f'{d} › {t} › #{i} {f[0]} [{f[1]}] {f[2]}>{b[t]["features"][i][2]} {"FIRST" if new else "after another"}: {ta} {s(D[0])} | {tb} {s(D[1])}')
                    for x, y in lost(*D[:2]): losses.append(f'LOST {d} › {t} › #{i} {f[0]} [{f[1]}] {f[2]}>{b[t]["features"][i][2]}: a solid of {x:.9g} mm3 in {ta} is {y:.9g} in {tb}')
                if D[2] and D[2] != prev[2]:
                    mv += 1; x, y = max(D[2], key=lambda m: apart(*m))
                    rows.append(f'MOVED {d} › {t} › #{i} {f[0]} [{f[1]}] {f[2]}>{b[t]["features"][i][2]} {"after another" if prev[2] else "FIRST"}: {len(D[2])} bodies, by up to {apart(x, y):.4g} mm: vol {x[4]:.9g} at {x[6][0] or x[6][1:]} in {ta}, {y[6][0] or y[6][1:]} in {tb}')
                prev = D
    print('\n'.join(losses + rows))
    print(f'SHAPES {len(losses)} lost over 10 % of a solid; {"" if not bad and nd else "NOT MEASURED for " + str(len(bad)) + " (" + ", ".join(bad[:8]) + "); "}{chg} features differ, {mv} moved a body ({nd} documents, {nf} features, {ns} of them not looked at one by one (slow bodies, every 10th is), {nb} bodies compared, {np} of them by place too; {ta} against {tb})')


def test():
    solid = lambda v, n=6, x=0: ['parts', 'Solid', n, 12, v, v, [[x, 0, 0], [x - 5, -5, -5], [x + 5, 5, 5]]]
    doc = lambda *steps: {'tabs': {'Part Studio 1': {'features': [[f'F{i}', 'fillet', 'Ok'] for i in range(len(steps))], 'steps': list(steps)}}}
    good = doc([solid(1000.0)], [solid(1000.0), solid(500.0)], [solid(990.0, 7), solid(500.0)])
    cases = {'same': good, 'shrunk': doc([solid(1000.0)], [solid(1000.0), solid(500.0)], [solid(2.26, 7), solid(500.0)]),
             'gone': doc([solid(1000.0)], [solid(1000.0)], [solid(990.0, 7)]), 'other': doc([solid(1000.0)], [solid(1000.0), solid(500.0)], [solid(980.0, 7), solid(500.0)]), 'moved': doc([solid(1000.0)], [solid(1000.0, x=35), solid(500.0)], [solid(990.0, 7), solid(500.0)]),
             'swapped': doc([solid(1000.0)], [solid(500.0), solid(1000.0)], [solid(990.0, 7), solid(500.0)]),
             'old': doc([solid(1000.0)[:6]], [solid(1000.0)[:6], solid(500.0)[:6]], [solid(990.0, 7)[:6], solid(500.0)[:6]]), 'missing': None}
    with tempfile.TemporaryDirectory() as W:
        for s in 'ab': os.mkdir(f'{W}/{s}')
        for n, b in cases.items():
            with open(f'{W}/a/{n}.json', 'w') as f: json.dump(good, f)
            if b:
                with open(f'{W}/b/{n}.json', 'w') as f: json.dump(b, f)
        o = io.StringIO()
        with contextlib.redirect_stdout(o): diff('A', f'{W}/a', 'B', f'{W}/b')
    o = o.getvalue(); L = o.splitlines(); starts = lambda s: [x for x in L if x.startswith(s)]
    ok = (len(starts('LOST shrunk')) == 1 and len(starts('LOST gone')) == 1 and len(starts('LOST')) == 2 and L[0].startswith('LOST')
          and len(starts('other')) == 1 and not starts('same') and len(starts('MOVED')) == 1 and len(starts('MOVED moved')) == 1 and not starts('swapped') and not starts('old') and 'NOT MEASURED for 1 (missing' in L[-1])
    print(o + ('TEST OK' if ok else 'TEST FAILED')); return ok


if __name__ == '__main__':
    a = sys.argv[1:]
    if a[:1] == ['walk'] and len(a) == 4: walk(*a[1:])
    elif a[:1] == ['diff'] and len(a) in (5, 6): diff(*a[1:])
    elif a == ['test']: sys.exit(not test())
    else: sys.exit(__doc__)
