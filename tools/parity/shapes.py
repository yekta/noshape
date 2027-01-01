"""shapes.py: every body after EVERY feature of a document, in two builds, so that a feature that stays Ok but changes its shape shows.
Run it before landing a change that can alter geometry (a fillet, a Boolean, the volumes), for all the compatibility documents.

  shapes.py walk <noshape-cli> <doc.noshape> <out.json>      one document in one build (release CLI, nice 19)
  shapes.py diff <tag A> <dir A> <tag B> <dir B> [docs dir]  two folders of walks; A is the reference (the last release)
  shapes.py test                                             the planted faults: must find a shrunk body, a lost one and a missing walk

The bar goes down each Part Studio tab's list and the bodies are measured at every step. Once a tab's bodies take over 3 s to measure
(imported ones), only every 10th feature and the last are; NOSKIP=1 measures them all. Put those walks in <dir>-full: diff takes them
by itself when both sides have them. diff lists first the LOST solids (more than 10 % of the volume gone, even if the feature is Ok),
then each feature whose bodies differ (FIRST = the one that starts it). A document that wasn't walked in both builds, or whose feature
lists differ, is NOT MEASURED, never the same. SHW: the folder for the copies (default: the temporary one); the document itself is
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
                steps.append([[k] + [p.get(x) for x in ('kind', 'faces', 'edges')] + [p.get('volume') or 0, p.get('surface_area') or p.get('area') or 0]
                              for k in ('parts', 'surfaces', 'curves') for p in (P.get(k) or []) if isinstance(p, dict)])
            r[n] = {'features': [[f['name'], f.get('type'), f['status']] for f in F], 'steps': steps}
        with open(out + '.new', 'w') as f: json.dump({'tabs': r, 's': round(time.time() - t0, 1)}, f)
        os.replace(out + '.new', out)
    finally:
        if c: c.end()
        shutil.rmtree(W, ignore_errors=True)


def near(x, y): return abs(x - y) <= 1e-6 * max(abs(x), abs(y), 1e-9)
def left(A, B):   # bodies of A without a partner in B
    B = list(B); L = []
    for a in A:
        for j, b in enumerate(B):
            if a[:4] == b[:4] and near(a[4], b[4]) and near(a[5], b[5]): del B[j]; break
        else: L.append(a)
    return L, B
def lost(A, B):   # solids of A that lost more than 10 % of their volume in B (largest with largest), or have no solid left
    v = lambda L: sorted((x[4] for x in L if x[1] == 'Solid'), reverse=True)
    a, b = v(A), v(B); b += [0.0] * (len(a) - len(b))
    return [(x, y) for x, y in zip(a, b) if y < 0.9 * x]
def load(da, db, d):   # both sides from the full walks (<dir>-full, every feature) where both exist, else both from the usual ones
    f = all(os.path.exists(f'{x}-full/{d}.json') for x in (da, db))
    return (json.load(open(f'{x}{"-full" if f else ""}/{d}.json'))['tabs'] for x in (da, db))
def diff(ta, da, tb, db, docs='-'):
    rows = []; losses = []
    nd = nf = nb = ns = 0; bad = []; chg = 0
    for d in sorted({os.path.basename(p).rsplit('.', 1)[0] for p in (glob.glob(docs + '/*.noshape') if docs != '-' else glob.glob(da + '/*.json') + glob.glob(db + '/*.json'))}):
        try: a, b = load(da, db, d)
        except Exception as e: bad.append(f'{d} ({type(e).__name__})'); continue
        if {t: [f[0] for f in a[t]['features']] for t in a} != {t: [f[0] for f in b[t]['features']] for t in b}: bad.append(f'{d} (feature lists)'); continue
        nd += 1
        for t in a:
            prev = ([], [])
            for i, f in enumerate(a[t]['features']):
                nf += 1
                if a[t]['steps'][i] is None or b[t]['steps'][i] is None: ns += 1; continue
                nb += len(a[t]['steps'][i]); D = left(a[t]['steps'][i], b[t]['steps'][i])
                if D != prev and (D[0] or D[1]):
                    chg += 1; new = not (prev[0] or prev[1]); s = lambda L: [f'{x[1]} {x[2]}f {x[3]}e vol {x[4]:.9g} area {x[5]:.7g}' for x in L][:3]
                    rows.append(f'{d} › {t} › #{i} {f[0]} [{f[1]}] {f[2]}>{b[t]["features"][i][2]} {"FIRST" if new else "after another"}: {ta} {s(D[0])} | {tb} {s(D[1])}')
                    for x, y in lost(*D): losses.append(f'LOST {d} › {t} › #{i} {f[0]} [{f[1]}] {f[2]}>{b[t]["features"][i][2]}: a solid of {x:.9g} mm3 in {ta} is {y:.9g} in {tb}')
                prev = D
    print('\n'.join(losses + rows))
    print(f'SHAPES {len(losses)} lost over 10 % of a solid; {"" if not bad and nd else "NOT MEASURED for " + str(len(bad)) + " (" + ", ".join(bad[:8]) + "); "}{chg} features differ ({nd} documents, {nf} features, {ns} of them not looked at one by one (slow bodies, every 10th is), {nb} bodies compared; {ta} against {tb})')
    return not bad and nd > 0


def test():
    solid = lambda v, n=6: ['parts', 'Solid', n, 12, v, v]
    doc = lambda *steps: {'tabs': {'Part Studio 1': {'features': [[f'F{i}', 'fillet', 'Ok'] for i in range(len(steps))], 'steps': list(steps)}}}
    good = doc([solid(1000.0)], [solid(1000.0), solid(500.0)], [solid(990.0, 7), solid(500.0)])
    cases = {'same': good, 'shrunk': doc([solid(1000.0)], [solid(1000.0), solid(500.0)], [solid(2.26, 7), solid(500.0)]),
             'gone': doc([solid(1000.0)], [solid(1000.0)], [solid(990.0, 7)]), 'other': doc([solid(1000.0)], [solid(1000.0), solid(500.0)], [solid(980.0, 7), solid(500.0)]), 'missing': None}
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
          and len(starts('other')) == 1 and not starts('same') and 'NOT MEASURED for 1 (missing' in L[-1])
    print(o + ('TEST OK' if ok else 'TEST FAILED')); return ok


if __name__ == '__main__':
    a = sys.argv[1:]
    if a[:1] == ['walk'] and len(a) == 4: walk(*a[1:])
    elif a[:1] == ['diff'] and len(a) in (5, 6): sys.exit(not diff(*a[1:]))
    elif a == ['test']: sys.exit(not test())
    else: sys.exit(__doc__)
