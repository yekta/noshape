# table.py [--shots DIR] [--skip SKIP.json] <out dir> <recording.json>...: hover matrix rows -> <out dir>/index.md + crops/
# SKIP.json: {"<recording's 'recorded'>": ["<entity>" | "<entity>/<state>", ...]} cells to leave out (superseded takes).
import json, os, sys
from PIL import Image
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import an
args = sys.argv[1:]; BAD = {}
while args[0].startswith('--'):
    if args[0] == '--shots': an.SH = args[1]
    if args[0] == '--skip': BAD = json.load(open(args[1]))
    args = args[2:]
D = args[0].rstrip('/') + '/'; os.makedirs(D + 'crops', exist_ok=True); rows = []
for f in args[1:]:
    r, err, mpp = an.run(f); rec = json.load(open(f))['recorded']; take = os.path.basename(f)[:-5][-1]
    for x in r:
        if x['ent'] in BAD.get(rec, ()) or x['ent'] + '/' + x['state'] in BAD.get(rec, ()): continue
        x['take'] = take; rows.append(x)
        cx, cy = x['px']
        Image.open(x['shotpath']).convert('RGB').crop((cx - 40, cy - 40, cx + 40, cy + 40)).resize((160, 160), Image.NEAREST).save(
            D + f"crops/{x['ctx']}-{x['ent']}-{x['state']}-t{take}.png")
ST = ['rest', 'hovered', 'selected', 'selected-hovered', 'hovered-other-selected']; CO = ['none', 'extrude', 'fillet', 'measure']; EO = list(an.ENT)
rows.sort(key=lambda x: (CO.index(x['ctx']), EO.index(x['ent']), ST.index(x['state']), x['take']))
L = ["# Part Studio hover × state × context matrix", "",
     "Scene (seeds hm1215-<context>-<a|b>--t<take>): block-fillet (40×30×10, front top edge R2) + a Ø8 through hole at (20,18) + Sketch 3 on Top (rectangle (50,0)-(70,20)); Shift+7, f (0.290 mm/px). Kit: tools/ui-parity/hover_matrix.",
     "Pointer parked at (1560,960), then moved onto the target in 3 steps and held 1.2 s. target px = where the target's world point projects (the click/hover position); pointer = the hover's pixel.",
     "at target = 3×3 median colour there, rest = the same pixel in the rest cell. outline = pixels on a scan through the target's boundary (face/region: target to its edge B ±10 px; edge: ±10 px across; rim: radial ±10 px; vertex: ±10 px horizontal) that differ from the rest cell (for faces also from the face's own fill); width = their count (px).",
     "delay = first preselection change after the last pointermove (page clock, ms); preselect|select = ids after the hover; changed px = pixels anywhere on screen that differ from the rest cell (panels included).", "",
     "| context | entity | state | take | target px | pointer | at target | rest | outline | width px | delay ms | preselect\\|select | changed px | crop |",
     "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
for x in rows:
    sel = (x['sel'] or '-').replace('|', '\\|'); c = f"crops/{x['ctx']}-{x['ent']}-{x['state']}-t{x['take']}.png"
    L.append(f"| {x['ctx']} | {x['ent']} | {x['state']} | t{x['take']} | {x['px']} | {x['ptr'] or '-'} | {x['at_T']} | {x['rest_T']} | {x['outline']} | {x['width']} | "
             f"{x['delay_ms'] if x['delay_ms'] is not None else '-'} | {sel} | {x['changed_px']} | {c} |")
open(D + 'index.md', 'w').write('\n'.join(L) + '\n'); print(len(rows), 'rows ->', D + 'index.md')
