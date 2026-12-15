# gen.py <out dir>: the hm1215 hover x state x context seeds (live2 kit c242). The js step is live's read-only observer (hlog.js here; ours skips it).
# Landed seeds carry the steps live ran (copied from their recordings); this generator makes the current version.
import json, copy, sys
HL = {"do": "js", "file": '/root/live2-scratch/l24/c242/js/hlog.js'}
W = lambda ms: {"do": "wait", "until": "ms", "ms": ms}
PARK = {"px": [1560, 960]}
ENT = {  # name: (kind, target, scan point B for outline width)
    'face': ('face', [8, 22, 10], [0, 22, 10]),
    'fillet': ('face', [8, 0.586, 9.414], [8, 2, 10]),
    'edge': ('edge', [40, 20, 10], [40, 21, 10]),
    'rim': ('edge', [24, 18, 10], [20, 18, 10]),
    'vertex': ('vertex', [40, 30, 10], None),
    'region': ('world', [60, 10, 0], [70, 10, 0]),
}
OTHER = ('face', [30, 0, 3])
STATES = ['rest', 'hovered', 'selected', 'selected-hovered', 'hovered-other-selected']
def on(k, p): return {k: p}
setup = [
    {"do": "click", "on": {"tool": "Sketch"}}, {"do": "click", "on": {"face": [10, 22, 10]}}, W(1500),
    {"do": "key", "key": "c"}, W(500), {"do": "click", "on": {"sketch_point": [20, 18]}}, W(400),
    {"do": "click", "on": {"sketch_point": [24, 18]}}, W(400), {"do": "key", "key": "Escape"}, W(300),
    {"do": "key", "key": "Escape"}, W(300), {"do": "click", "on": {"button": "ok"}}, {"do": "wait", "until": "regenerated"}, W(1200),
    {"do": "click", "on": {"tool": "Extrude"}}, {"do": "wait", "until": "dialog"}, W(900),
    {"do": "click", "on": {"tab": "Solid"}}, {"do": "wait", "until": "regenerated"}, W(900),
    {"do": "click", "on": {"tab": "Remove"}}, {"do": "wait", "until": "regenerated"}, W(900),
    {"do": "click", "on": {"face": [20, 18, 10]}}, {"do": "wait", "until": "regenerated"}, W(800),
    {"do": "click", "on": {"dropdown": "Blind", "pick": "Through all"}}, {"do": "wait", "until": "regenerated"}, W(900),
    {"do": "click", "on": {"button": "ok"}}, {"do": "wait", "until": "regenerated"}, W(1500),
    {"do": "click", "on": {"tool": "Sketch"}}, {"do": "click", "on": {"plane": "Top"}}, W(1500),
    {"do": "click", "on": {"tool": "Corner rectangle"}}, W(700), {"do": "click", "on": {"sketch_point": [50, 0]}}, W(400),
    {"do": "click", "on": {"sketch_point": [70, 20]}}, W(400), {"do": "key", "key": "Escape"}, W(300), {"do": "key", "key": "Escape"}, W(300),
    {"do": "click", "on": {"button": "ok"}}, {"do": "wait", "until": "regenerated"}, W(1500),
    {"do": "key", "key": "shift+7"}, W(1500), {"do": "key", "key": "f"}, W(2000), {"do": "shot", "name": "scene"},
]
CTX = {
    'none': ([], []),
    'extrude': ([{"do": "click", "on": {"tool": "Extrude"}}, {"do": "wait", "until": "dialog"}, W(1200)], []),
    'fillet': ([{"do": "click", "on": {"tool": "Fillet"}}, {"do": "wait", "until": "dialog"}, W(1200)], []),
    'measure': ([], []),
}
def clear():
    return [{"do": "key", "key": "Escape"}, {"do": "key", "key": "Escape"}, {"do": "click", "on": {"empty": True}}, W(600)]
def cell(ctx, en, stt):
    k, T, B = ENT[en]; n = f'{ctx}-{en}-{stt}'
    st = clear() + copy.deepcopy(CTX[ctx][0])
    if ctx == 'measure': st = [{"do": "key", "key": "["}, W(800)] + clear() + [{"do": "key", "key": "["}, W(1500)]  # Measure keeps clicks: close it, clear, reopen
    if stt == 'selected-hovered': st = []  # keeps the 'selected' cell's selection (a click would toggle it; a vertex survives the clearing click)
    if stt == 'selected': st += [{"do": "click", "on": on(k, T)}, {"do": "wait", "until": "regenerated"}, W(900)]
    if stt == 'hovered-other-selected':
        if en == 'vertex' and ctx in ('none', 'measure'): st += [{"do": "click", "on": on(k, T)}, {"do": "wait", "until": "regenerated"}, W(900)]  # toggles the kept vertex off
        st += [{"do": "click", "on": on(*OTHER)}, {"do": "wait", "until": "regenerated"}, W(900)]
    st += [{"do": "hover", "on": PARK, "ms": 700}, dict(HL)]
    if 'hovered' in stt: st += [{"do": "hover", "on": on(k, T), "ms": 1200}, dict(HL)]
    else: st += [W(800)]
    st += [{"do": "shot", "name": n}]
    return st
PARTS = {'a': ['face', 'fillet', 'edge'], 'b': ['rim', 'vertex', 'region']}
def seed(ctx, take, part):
    st = copy.deepcopy(setup) + [dict(HL)]
    if ctx == 'measure': st += clear() + [{"do": "key", "key": "["}, W(1500)]
    for en in PARTS[part]:
        for s in STATES: st += cell(ctx, en, s)
    if ctx == 'measure': st += [{"do": "key", "key": "["}, W(1000)]
    st += clear()
    name = f'hm1215-{ctx}-{part}--t{take}'
    about = (f"psui hover x state x context matrix (lead 12-15 (aaa)), context {ctx}: block-fillet (front top edge R2) + a hole "
             "(top-face circle (20,18) r4, Extrude Remove Through all) + Sketch 3 on Top (rectangle (50,0)-(70,20)); Shift+7, f. "
             "Entities: top face (8,22,10), fillet face (8,0.586,9.414), edge (40,20,10), hole rim (24,18,10), vertex (40,30,10), "
             "sketch region (60,10,0); states rest / hovered / selected / selected+hovered / hovered with the front face (30,0,3) selected. "
             "Each cell: Escape x2, empty click" + (", the tool reopened" if ctx in ('extrude', 'fillet') else "") +
             "; pointer parked at (1560,960), then the target hovered (3-step move, 1.2 s); c242/js/hlog.js reads pointermove times and "
             "preselection/selection changes (page clock); full shot per cell (crops by script).")
    about += f" This seed: {', '.join(PARTS[part])}."
    return {"name": name, "about": about, "area": "feel", "source": "live2 12-15 (lead (aaa))", "start": "block-fillet", "steps": st}
if __name__ == '__main__':
    out = []; J = sys.argv[1].rstrip('/') + '/'
    for take in (1, 2):
        for ctx in CTX:
          for part in PARTS:
            d = seed(ctx, take, part); json.dump(d, open(J + f'{d["name"]}.json', 'w'), indent=1); out.append(d['name'])
    print('\n'.join(out))
