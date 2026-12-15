# an.py [--shots DIR] <recording.json>...: hover matrix cells -> rows (colour at the target, outline along a scan vs the rest cell, hover delay)
import json, sys, re, os
import numpy as np
from PIL import Image
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); from gen import ENT, OTHER
SH = None  # shots dir; None = the recording's own shot paths
def shotp(p): return os.path.join(SH, os.path.basename(p)) if SH else p
def ld(f):
    d = json.load(open(f)); return d['scenario'], d['steps']
def hexc(c): return '#%02x%02x%02x' % tuple(int(v) for v in c)
def cells(steps):
    buf = []; out = {}
    for x in steps:
        o = x.get('do') or {}
        if o.get('do') == 'shot' and re.match(r'\w+-\w+-', o.get('name', '')) and o['name'] != 'scene':
            out[o['name']] = (buf, x.get('shot')); buf = []
        else: buf.append(x)
    return out
def proj(steps):
    cam = None; pts = []; on_ = False
    for x in steps:
        if (x.get('do') or {}).get('name') == 'scene': on_ = True; continue
        if not on_: continue
        st = x.get('state') or {}
        if st.get('camera'): cam = cam or st['camera']
        o = x.get('do') or {}; on = o.get('on') or {}
        for k in ('face', 'edge', 'vertex', 'world'):
            if k in on and x.get('at'): pts.append((on[k], x['at']))
    D = np.array(cam['direction']); U = np.array(cam['up']); R = np.cross(D, U); R /= np.linalg.norm(R); m = cam['mmPerPixel']
    raw = lambda p: np.array([np.array(p) @ R / m, -(np.array(p) @ U) / m])
    offs = np.array([np.array(a) - raw(p) for p, a in pts]); off = np.median(offs, axis=0)
    err = np.abs(offs - off).max() if len(offs) else -1
    return (lambda p: raw(p) + off), err, m
def med(im, p):
    x, y = int(round(p[0])), int(round(p[1])); return np.median(im[y - 1:y + 2, x - 1:x + 2].reshape(-1, 3), axis=0)
def scan(ent, P, at=None):
    k, T, B = ENT[ent]; t = np.array(at, float) if at else P(T)
    if ent == 'vertex': return t, [t + np.array([v, 0]) for v in range(-10, 11)], 0
    b = P(B); d = b - t; L = np.linalg.norm(d); u = d / L
    if k == 'edge' and ent != 'rim': n = np.array([-u[1], u[0]]); return t, [t + v * n for v in range(-10, 11)], 0
    if ent == 'rim': return t, [t - v * u for v in range(-10, 11)], 0
    return t, [t + (L + v) * u for v in range(-10, 11)], L
def hdelay(buf):
    js = [x.get('js') for x in buf if 'hlog' in str((x.get('do') or {}).get('file', ''))]
    if len(js) < 2 or not isinstance(js[-1], dict): return None, None
    r = js[-1]; mv = r.get('mv') or []; ch = r.get('ch') or []
    if not mv: return None, r.get('cur')
    t0 = mv[-1][0]; base = (js[-2] or {}).get('cur', '|').split('|')[0] if isinstance(js[-2], dict) else ''
    for t, s in ch:
        if t >= t0 and s.split('|')[0] != base: return round(t - t0), r.get('cur')
    return None, r.get('cur')
def run(f):
    name, steps = ld(f); C = cells(steps); P, err, mpp = proj(steps); rows = []
    for cn, (buf, shot) in C.items():
        ctx, ent, stt = cn.split('-', 2)
        im = np.asarray(Image.open(shotp(shot)).convert('RGB')).astype(int)
        rest = C.get(f'{ctx}-{ent}-rest'); rim_ = np.asarray(Image.open(shotp(rest[1])).convert('RGB')).astype(int) if rest else im
        k_, T_, _ = ENT[ent]
        hv = [x for x in buf if (x.get('do') or {}).get('do') == 'hover' and 'px' not in (x['do'].get('on') or {})]
        ats = [x.get('at') for x in buf if (x.get('do') or {}).get('on') == {k_: T_} and x.get('at')]
        t, pts, L = scan(ent, P, ats[-1] if ats else None)
        ids = hv[-1].get('hover') if hv else None
        cT = med(im, t); cR = med(rim_, t)
        px1 = lambda a, p: a[int(round(p[1])), int(round(p[0]))]
        prof = [(px1(im, p), px1(rim_, p)) for p in pts]
        chg = [i for i, (a, b) in enumerate(prof) if np.abs(a - b).sum() > 30]
        if ENT[ent][0] in ('face', 'world'): chg = [i for i in chg if np.abs(prof[i][0] - cT).sum() > 30]
        oc = hexc(np.median([prof[i][0] for i in chg], axis=0)) if chg else '-'
        dly, cur = hdelay(buf)
        diff = (np.abs(im - rim_).sum(axis=2) > 30); npx = int(diff.sum())
        rows.append(dict(seed=name, ctx=ctx, ent=ent, state=stt, px=[int(round(v)) for v in t], ptr=hv[-1].get('at') if hv else None, at_T=hexc(cT), rest_T=hexc(cR),
                         dT=int(np.abs(cT - cR).sum()), outline=oc, width=len(chg), run=[chg[0] - 10, chg[-1] - 10] if chg else None,
                         delay_ms=dly, hover_ids=ids, sel=cur, changed_px=npx, shot=shot.split('/')[-1], shotpath=shotp(shot)))
    return rows, err, mpp
if __name__ == '__main__':
    allr = []; args = sys.argv[1:]
    if args[:1] == ['--shots']: SH = args[1]; args = args[2:]
    for f in args:
        r, err, mpp = run(f); allr += r; print(f.split('/')[-1], 'calib err px', round(float(err), 1), 'mpp', round(mpp, 4), file=sys.stderr)
        for r in allr: print(r['ctx'], r['ent'], r['state'], r['px'], r['at_T'], r['rest_T'], r['dT'], r['outline'], r['width'], r['run'], r['delay_ms'], r['hover_ids'], r['sel'], r['changed_px'])
