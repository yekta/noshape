"""feature_times.py: each feature's own time (feature_list's regen_ms) in two builds, over all the documents, slowest document first.
Run it before landing a change that touches fillets, Booleans or volumes, and for every cut: A is the last release's CLI.

  feature_times.py <noshape-cli A> <noshape-cli B> <docs dir> [<k>/<n>] [hits.json]   part k of n (0-based), for n runs side by side
  feature_times.py test                                                                planted times: must find a slow feature, a lost one, a new error

A feature over the limit once (15 % and 70 ms) is timed three more times in each build, in turns, on the same machine; only what is still
over 20 % and 0.1 s slower in the medians is SLOW, the rest reads "near". STATUS: a feature Ok in one build and failed in the other. NOT
MEASURED: a document that one build couldn't open, or whose features differ; never the same as "no slower". Exit code 1 for any of these but
"near". Two parts side by side at most, on an otherwise quiet machine; both binaries release builds. The documents are never opened
themselves, only copies. <docs dir>/slowest.json ({"a.noshape": ms}, hits.json's "ms") sets the order, else the largest file goes first."""
import json, os, shutil, statistics, sys, tempfile
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from shapes import Cli

SHARE, SECONDS = 1.2, 100      # the limit: over 20 % and over 0.1 s
AGAIN = (1.15, 70)             # over this once: timed again


def times(binary, doc):
    """{(tab, place, name, type): (ms, status)} of one regeneration, or None if the document can't be read."""
    W = tempfile.mkdtemp(dir=os.environ.get('SHW')); cp = f'{W}/d.noshape'; c = None
    try:
        for e in ('', '-wal', '-shm'):
            if os.path.exists(doc + e): shutil.copy(doc + e, cp + e); os.chmod(cp + e, 0o600)
        c = Cli(binary); c('document_open', {'path': cp}); out = {}
        for t in c('document_info', {})['tabs']:
            kind = str(t.get('type', t.get('kind', ''))).lower()
            if 'studio' in kind and 'part' in kind:
                for i, f in enumerate(c('feature_list', {'tab': t['name']})['features']):
                    out[(t['name'], i, f['name'], f.get('type'))] = (f.get('regen_ms') or 0, f['status'])
        return out
    except Exception as e:
        print(f'  {os.path.basename(doc)} in {binary}: {str(e)[:150]}', flush=True)
    finally:
        if c: c.end()
        shutil.rmtree(W, ignore_errors=True)


def over(a, b, limit): return b > limit[0] * a and b - a > limit[1]


def compare(name, run, flip):
    """One document: run(0) times it in A, run(1) in B. The rows found, and both sums in ms."""
    two = {}
    for side in ((1, 0) if flip else (0, 1)): two[side] = run(side)
    a, b = two[0], two[1]
    if a is None or b is None: return [('NOT MEASURED', name, 'a build could not read it')], (0, 0), 0
    if a.keys() != b.keys(): return [('NOT MEASURED', name, f'{len(a.keys() ^ b.keys())} features only in one build')], (0, 0), 0
    rows = [('STATUS', name, q, a[q][1], b[q][1]) for q in a if a[q][1] != b[q][1]]
    seen = {q: ([a[q][0]], [b[q][0]]) for q in a if over(a[q][0], b[q][0], AGAIN)}
    for r in range(3 if seen else 0):
        for side in ((0, 1) if r % 2 else (1, 0)):
            t = run(side) or {}
            for q in seen:
                if q in t: seen[q][side].append(t[q][0])
    for q, (x, y) in seen.items():
        slow = min(len(x), len(y)) < 4 or over(statistics.median(x), statistics.median(y), (SHARE, SECONDS))
        rows.append(('SLOW' if slow else 'near', name, q, [round(v) for v in x], [round(v) for v in y]))
    return rows, tuple(sum(v[0] for v in s.values()) for s in (a, b)), len(a)


def main(A, B, docs, part='0/1', out=None):
    for x in (A, B):
        if not os.access(x, os.X_OK): sys.exit(f'{x} is not a program')
    k, n = map(int, part.split('/')); size = lambda f: os.path.getsize(os.path.join(docs, f))
    order = f'{docs}/slowest.json'      # {document: ms}, from an earlier run: slowest first; else the largest
    known = json.load(open(order)) if os.path.exists(order) else {}
    names = sorted((f for f in os.listdir(docs) if f.endswith('.noshape')), key=lambda f: (-known.get(f, float('inf')), -size(f)))[k::n]
    if not names: sys.exit(f'no documents in {docs}')
    found, total, features, took = [], [0, 0], 0, {}
    for j, f in enumerate(names):
        rows, (a, b), m = compare(f[:-8], lambda side: times((A, B)[side], os.path.join(docs, f)), j % 2)
        for r in rows: print(*r, flush=True)
        found += rows; total[0] += a; total[1] += b; features += m; took[f] = round(a)
    bad = [r for r in found if r[0] != 'near']
    if out: json.dump({'found': found, 'ms': took}, open(out, 'w'))
    print(f'DONE {part}: {len(names)} documents, {features} features, {sum(r[0] == "SLOW" for r in bad)} slower, {sum(r[0] == "STATUS" for r in bad)} status changes, '
          f'{sum(r[0] == "NOT MEASURED" for r in bad)} not measured; {total[0] / 1e3:.1f} s in A, {total[1] / 1e3:.1f} s in B')
    return 1 if bad else 0


def test():
    def doc(*runs):     # each run: {feature: (ms, status)}; the last one repeats
        left = [list(r) for r in runs]
        return lambda side: (lambda t: t if t is None else {('Part Studio 1', i, n, 'fillet'): v for i, (n, v) in enumerate(t.items())})(left[side].pop(0) if len(left[side]) > 1 else left[side][0])
    ok = lambda ms: (ms, 'Ok'); kinds = lambda run: [r[0] for r in compare('d', run, 0)[0]]
    want = [('slow each time', doc([{'F': ok(200)}], [{'F': ok(900)}]), ['SLOW']), ('slow once', doc([{'F': ok(200)}], [{'F': ok(900)}, {'F': ok(205)}]), ['near']),
            ('fails now', doc([{'F': ok(200)}], [{'F': (200, 'Error')}]), ['STATUS']), ('a feature lost', doc([{'F': ok(1), 'G': ok(1)}], [{'F': ok(1)}]), ['NOT MEASURED']),
            ('not readable', doc([{'F': ok(1)}], [None]), ['NOT MEASURED']), ('the same', doc([{'F': ok(200)}], [{'F': ok(210)}]), []),
            ('gone in the repeats', doc([{'F': ok(200)}], [{'F': ok(900)}, None]), ['SLOW']), ('0.05 s more', doc([{'F': ok(10)}], [{'F': ok(60)}]), [])]
    bad = [(n, w, kinds(run)) for n, run, w in want if (g := kinds(run)) != w and print(n, 'wanted', w, 'got', g) is None]
    print('the check works' if not bad else f'{len(bad)} of {len(want)} planted cases missed'); return 1 if bad else 0


if __name__ == '__main__':
    if sys.argv[1:] == ['test']: sys.exit(test())
    if len(sys.argv) < 4: sys.exit(__doc__)
    sys.exit(main(*sys.argv[1:]))
