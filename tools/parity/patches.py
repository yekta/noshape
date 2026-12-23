"""patches.py: the area of every Boundary surface (or Fill, …) of all the documents in two builds, against live's where it is recorded.
Run it before landing a change to a surface patch: the documents' scores and their finished solids can stay inside their bands, and a
document saved by an older version holds other edges than the parity model of the same name (c2-surf-workshop-pipe's Bottom, 12-23:
720 -> 2,402 mm2 on the copy saved on 28 November, 612 -> 611 on the model).

  patches.py <noshape-cli A> <noshape-cli B> <parity models dir> <docs dir>... [types=boundarySurface,fill]
  patches.py test                                                planted areas: must find a worse one, a lost one and an unread document

A is what users have (the last release), B the change. Live's area of a patch is what its feature adds to the sheets' areas in the model of
the same name (live.jsonl). WORSE: farther from live than A by over 0.1 % of live's area (1 mm2 at least). CHANGED: no live figure, and
over 0.1 % (1 mm2) off A. STATUS: Ok, Info or Error in one build and not in the other. NOT MEASURED: a document one build couldn't read,
never the same as "no worse". Exit code 1 for any of these. The documents are never opened themselves, only copies."""
import concurrent.futures, glob, json, os, shutil, sys, tempfile
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from shapes import Cli

TYPES = ('boundarySurface',)


def band(area): return max(1.0, 1e-3 * abs(area))


def patches(binary, doc, types):
    """{(tab, place, name): (status, mm2 of the faces the feature made)}, or None if the document can't be read."""
    W = tempfile.mkdtemp(dir=os.environ.get('SHW')); cp = f'{W}/d.noshape'; c = None
    try:
        for e in ('', '-wal', '-shm'):
            if os.path.exists(doc + e): shutil.copy(doc + e, cp + e); os.chmod(cp + e, 0o600)
        c = Cli(binary); c('document_open', {'path': cp}); out = {}
        for t in c('document_info', {})['tabs']:
            kind = str(t.get('type', t.get('kind', ''))).lower()
            if not ('studio' in kind and 'part' in kind): continue
            fs = c('feature_list', {'tab': t['name']})['features']
            for i, f in enumerate(fs):
                if f.get('type') not in types or f.get('suppressed'): continue
                c('feature_rollback', {'tab': t['name'], 'index': i + 1})
                r = c('query_entities', {'tab': t['name'], 'kind': 'faces', 'created_by': f['id']})
                out[(t['name'], i, f['name'])] = (f['status'], sum(x.get('area') or 0 for x in r.get('faces', r.get('entities', []))))
        return out
    except Exception as e:
        print(f'  {os.path.basename(doc)} in {binary}: {str(e)[:150]}', flush=True)
    finally:
        if c: c.end()
        shutil.rmtree(W, ignore_errors=True)


def live_areas(models, doc):
    """{feature name: mm2 it adds to the sheets} of the model of the same name."""
    p = f'{models}/{os.path.basename(doc)[:-len(".noshape")]}/live.jsonl'
    if not os.path.exists(p): return {}
    out, before = {}, 0
    for r in map(json.loads, open(p)):
        total = sum(b.get('area') or 0 for b in r.get('parts') or [] if b.get('bodyType') == 'sheet') * 1e6
        if total > before: out[r['name']] = total - before
        before = total
    return out


def judge(a, b, live):
    """The rows of one document: (verdict, (tab, place, name), area in A, in B, live's or None)."""
    if a is None or b is None or a.keys() != b.keys(): return [('NOT MEASURED', '', 0, 0, None)]
    rows = []
    for q in a:
        (sa, x), (sb, y), l = a[q], b[q], live.get(q[2])
        if sa != sb: v = 'STATUS'
        elif l is not None: v = 'WORSE' if abs(y - l) > abs(x - l) + band(l) else 'ok'
        else: v = 'CHANGED' if abs(y - x) > band(x) else 'ok'
        rows.append((v, q, x, y, l))
    return rows


def test():
    q = ('Part Studio 1', 3, 'Bottom')
    one = lambda s, area: {q: (s, area)}
    cases = [(one('Info', 720), one('Info', 2402), {'Bottom': 618}, 'WORSE'), (one('Ok', 612), one('Ok', 611), {'Bottom': 612.8}, 'ok'),
             (one('Ok', 500), one('Ok', 502), {}, 'CHANGED'), (one('Ok', 500), one('Error', 0), {}, 'STATUS'), (one('Ok', 500), None, {}, 'NOT MEASURED'),
             (one('Ok', 500), {}, {}, 'NOT MEASURED')]
    for a, b, live, want in cases:
        got = judge(a, b, live)[0][0]
        assert got == want, (a, b, live, got, want)
    print('ok')


def main():
    if sys.argv[1:] == ['test']: return test()
    args = [a for a in sys.argv[1:] if not a.startswith('types=')]
    types = next((a[6:].split(',') for a in sys.argv[1:] if a.startswith('types=')), TYPES)
    a, b, models, dirs = args[0], args[1], args[2], args[3:]
    docs = [d for x in dirs for d in sorted(glob.glob(f'{x}/*.noshape'))]
    if not docs: sys.exit('NOT MEASURED: no documents')
    def one(d):
        return d, judge(patches(a, d, types), patches(b, d, types), live_areas(models, d))
    bad = seen = 0
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        for d, rows in pool.map(one, docs):
            for v, q, x, y, l in rows:
                seen += v != 'NOT MEASURED'; bad += v != 'ok'
                print(f'{v:12} {d} {q[1:] if q else ""}: {x:.2f} -> {y:.2f} mm2' + (f', live {l:.2f}' if l is not None else ''), flush=True)
    print(f'{seen} patches in {len(docs)} documents, {bad} to look at')
    sys.exit(1 if bad or not seen else 0)


if __name__ == '__main__': main()
