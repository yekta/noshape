# live handoff (2026-12-25 01:22 UTC): RESUME HERE

There is one live agent now (thread name "live (live2)"). This file: what is done today and what comes next. How to run the lanes, the
rules in force and settled questions: docs/handoff/live2.md. Older text of this file: docs/handoff/archive/live.md.
Requests come in only by /root/lead-scratch/relay/live2-c153-0750.md (live/REQUESTS.md stays closed for live, lead 19:15).

## Order (lead, 12-24 ~23:04)
psui's request 5 and drawing drags, then skasm's open points, then the rest below. Core and bool have nothing open.
A declined call: skip that one action, name it in the next report, carry on. Never wait. Kept on purpose in the REST scratch document: the tabs "live2 corners t1", "live2 corners t2" (never delete them), "live2 L corner ..." and "live2 uvflat ...".

## Next (both lanes record by themselves; order in l24/c420/L2.q and L4.q; l24 = /root/live2-scratch/l24)
- **L4 (01:22):** drw-sectline t1 (running: a second run by mistake; the first full run is kept as t2), drw-sectline2 t1, drw-detail2 t1, drw-table2 t1, drw-sectiondrag t2, drw-detail2 t2, drw-table2 t2, ses-editlate5 t2, edgemid2 (two), thinmass t1, drw-sectline2 t2.
- **L2 (01:22):** rimend t1 (running, ~45 min), lowwide t1, lowlevel t2, rimup t2, rimend t2, rare-onto t1, rare-edit t2, rare-onto t2, rare-poly (two), rare-level t1, asm-dialoghover (two), rare-snap t1, lowwide t2.
- **psui, drawing drags** (readers `python3 c431/dsay.py TAKE`, `python3 c431/secl.py TAKE` = ink extents of the section line, the section and its label):
  - sectiondrag t1 and sectline's first run read and told. The line's ends move along the line; an end pulled into the part cuts the section off there. Sectline's letter, label and top cases are VOID in both runs (Ctrl+Z after the arrow, which makes no undo step, took the section away): sectline2 repeats them.
  - detail2 (a small detail in a clear spot) replaces detaildrag, table2 replaces tabledrag (told: a table follows when dragged by its top right corner; a detail's circle on the parent can't be dragged). Then delete the detaildrag t1, tabledrag t1 and drw-dimdrag t2 dumps by name.
  - When the second takes are in: compare, behaviours.md, land, tell psui.
- **psui, the triad (request 5): settled**, told, in behaviours.md ("The move triad after a drag"). One state differs between the takes: the first empty click after dragging the ball.
- **skasm:**
  - lowlevel t1 told (LEVEL-ACROSS-LOW, FILLET-GAP, DIM-EDGE-ON-PLANE), reader `python3 c431/low.py t2`.
  - lowwide (c431/lowwide.py) answers skasm's question of 01:15: is it the level line's half width that turns PERPENDICULAR into HORIZONTAL? Cells: y 22 with 8, 10, 11, 12, 14 mm to each side; y 20 with 10, 12; 10 and 12 across uprights ending 7 mm above the Origin's level; hover and jump.
  - rimup t1 told, rimend t1 to read: `python3 c431/rim.py TAKE`. In rimup 8 of the 14 upright cells come out tilted; t2 tells if the same ones do.
- **EDGE-MIDDLE (psui, P2):** hm1224-edgemid2 (c431/midd.py). **Thin strip (P3):** hm1224-thinmass t1 (Part 2's volume and box).
- **ses-editlate5** replaces editlate3 and 4 (the vertical constraint's icon lay over the value). **perppoint** case c only if skasm asks.
- Then new two-take recordings: balloons, mate connector and slider / pin slot / parallel limits under a drag, break lines.
- **Seeds:** "mods" is a STRING ('shift'); a list fails every click. "mod" is Ctrl here. In a take's jsonl the step number is the seed's index + 1. The first 3 point arc of a sketch
  may not draw: put a spare one first. The assembly canvas ends at y 961. In drawings a Ctrl+Z after a drag that made no undo step takes back the step before it: leave it out there, or nudge a view first.

## Queued to land
cc8d5c54 "live2: the move triad after a drag ..." (asm-triad3, 4, 5, two takes each); it carries "a dimension's value lights from 7.5 px off the curve below it" (dimreach). Once on main: `python3 c431/clean.py NAME--tN ...` removes a landed take's recording and shots.
Landed since 22:56: reach2-hole / -over, asm-ctrlbox2, drw-dimdrag2, ellclick.

## Done today (names hm1224-..., two takes each unless said; rules in /root/onshape-research/live/behaviours.md, last entries)
- **psui, told:** drw-viewdrag, drw-viewdrag2 (by an edge), asm-treedrag, asm-multidrag2 (both free), asm-multidrag4 (one fixed), drw-box, asm-box3 (Escape takes the box off, the release selects nothing), drw-leaderdrag2, asm-emptydrag2.
  asm-triaddrag, asm-dialogdrag. One take so far: drw-dimdrag, ses-editlate5 (clean).
- **skasm:** perplevel (its fit is open again, see perppoint), crosslevel, rare-drag, rare-level, rare-snap, ses-arcprofile, ses-slotplate2, ses-editlate2 (editlate4 replaces its last
  part), extdrag, axisreach, centreother, edgecoin, edgemidp, fixplane, lineorder-a to -g, perpside-a / -b, pointlinger2 to 6, rimtangent-edge / -fine, usedline, usedline2.
- **core, told:** FILLET-REFUSAL-THREAD (two takes, core/thread-fillet-1224/index.md: 1 mm fails in 0.5 s, 0.02 mm builds in 1.5 s; live's groove ends after 11 turns), RAIL-EDGE-FILLET-ALONE
  (one take). Offered core: the same thread with 0.8 mm pitch, to tell the helix from the sweep's end. **qa:** the P0 fillet shapes.
- **bool, told in the relay:** SHELL-WALLS-FILL-PART, SHELL-WALLS-TOUCH-LINE and walls that meet in a point (bool/shell-walls-fill-1224, -touch-1224). **core, told:** FILL-UV-STEP (core/fill-uv-step-1224, one take; u flips at 5 and 20 mm).
