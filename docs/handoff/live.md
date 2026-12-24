# live handoff (2026-12-24 22:56 UTC): RESUME HERE

There is one live agent now (thread name "live (live2)"). This file: what is done today and what comes next. How to run the lanes, the
rules in force and settled questions: docs/handoff/live2.md. Older text of this file: docs/handoff/archive/live.md.
Requests come in only by /root/lead-scratch/relay/live2-c153-0750.md (live/REQUESTS.md stays closed for live, lead 19:15).

## Order (lead, 12-24 ~21:05)
1 EDGE-REACH (done). 2 psui's Ctrl box (t2 left), then its request 5. 3 skasm: ELLIPSE-CLICKS, dimreach, then LEVEL-ACROSS-LOW, FILLET-GAP, DIM-EDGE-ON-PLANE. 4 the rest below. (FILLET-L-CORNER and FILL-UV-FLAT are done; core needs nothing more.)
A declined call: skip that one action, name it in the next report, carry on. Never wait. Kept on purpose in the REST scratch document: the tabs "live2 corners t1", "live2 corners t2" (never delete them), "live2 L corner ..." and "live2 uvflat ...".

## Next (both lanes record by themselves; order in l24/c420/L2.q and L4.q; l24 = /root/live2-scratch/l24)
- **L4 (22:56):** drw-dimdrag2 t2 (running), then drw-sectiondrag / -detaildrag / -tabledrag (two each), ses-editlate5 t2, edgemid2 (two), thinmass t1.
- **L2 (22:56):** asm-ctrlbox2 t2 (running), asm-triad4 t1, ellclick t2, dimreach t2, lowlevel t1, asm-triad3 t2, asm-triad4 t2, lowlevel t2, then rare-onto, rare-edit t2, rare-poly (two), rare-level t1, asm-dialoghover (two), rare-snap t1.
- **EDGE-REACH settled, a to f** (hm1224-reach2-hole, -reach2-over, two takes alike in all 93 cells; behaviours.md; psui told and has it in code). An edge: 10 x 10 px square round the pointer (5 px straight yes, 6 no), the same over the background and over
  another part's face (e). A corner (f): 6 px straight, square too, wins over its edges, the same over both. Hover = click. Nothing left to record.
- **Ctrl box (psui request 4):** c431/cbox.py, reader `python3 c431/cbr.py t1`. The seed is hm1224-asm-ctrlbox2: the first one (-ctrlbox t1, not to land) had Part 2 pulled into Part 1's hole by the Parallel mate; the new one drags it clear after the mate. t1 read, psui told
  and has coded it: a Ctrl box takes off a part only when it goes round that part (selected by row or by box); edge, mate and connector stay; an empty click doesn't clear a selected connector, Space does. When t2 is done: compare, behaviours.md, land both.
- **Triad after a drag (psui request 5, relay 21:0x and 21:2x):** c431/triad3.py, reader `python3 c431/tri.py TAKE`. hm1224-asm-triad3 = points 1 to 4 (t1 read, told in the relay), -triad4 = 5 to 8 (t1 next; for 5 read from the pixels which way the arrows point,
  for 7 check that the plane square was really caught: z must stay). Still to write: the ring dragged back (point 2; the ring moves with the turned part: ring-y target dpx (-5, 43) after a (30, 40) drag, (-22, -55) after (-30, -40)).
- **skasm 20:44:** c431/sk4.py. hm1224-ellclick t1 read and told (reader c431/ell.py): ends and Points are taken, midpoints and the inside of a line are not. hm1224-lowlevel = LEVEL-ACROSS-LOW, FILLET-GAP, DIM-EDGE-ON-PLANE, not recorded yet.
- **dimreach t1 recorded, NOT told yet:** c431/dfr.py prints it. Own curve at D 7.5, 8, 9, 10 (and diameter 8, 10): the picture changes down to the curve; another curve at D 7.5 to 10: only the value's box changes. Check against dimown's D = 7 which of the two lights, then tell skasm.
- **perppoint** a, b settled; case c open (the view was turned over in every second sketch): record the five offsets from one side only if skasm asks.
- **drw-dimdrag2 t1 read:** the dimension line, both extension lines and a line of a selected dimension move nothing; the arrow and the text do. The text of a dimension moves from 8 px on, not at 3 and 6 px. Escape while held: nothing moves.
  After t2: behaviours.md, land it with drw-dimdrag t2, tell psui. The section / detail / table seeds move Right before each drag, so a Ctrl+Z after a drag that changed nothing takes back only that.
- **EDGE-MIDDLE (psui, P2):** hm1224-edgemid2 (c431/midd.py). **Thin strip (P3):** hm1224-thinmass t1 (Part 2's volume and box).
- **ses-editlate5 replaces editlate3 and 4:** at (75,-9) the vertical constraint's icon lies over the 40 and takes the hover and the double-click; editlate5 places it at (85,-14).
- Then new two-take recordings: balloons, mate connector and slider / pin slot / parallel limits under a drag, break lines.
- **Seeds:** "mods" is a STRING ('shift'); a list fails every click. "mod" is Ctrl here. In a take's jsonl the step number is the seed's index + 1. The first 3 point arc of a sketch
  may not draw: put a spare one first. The assembly canvas ends at y 961.

## Queued to land
06f09f2e "live2: how far off an edge or a corner a pick still takes it (two takes alike)" (reach2-hole, reach2-over). Once on main: `python3 c431/clean.py NAME--tN ...` removes a landed take's recording and shots.

## Done today (names hm1224-..., two takes each unless said; rules in /root/onshape-research/live/behaviours.md, last entries)
- **psui, told:** drw-viewdrag, drw-viewdrag2 (by an edge), asm-treedrag, asm-multidrag2 (both free), asm-multidrag4 (one fixed), drw-box, asm-box3 (Escape takes the box off, the release selects nothing), drw-leaderdrag2, asm-emptydrag2.
  asm-triaddrag, asm-dialogdrag. One take so far: drw-dimdrag, ses-editlate5 (clean).
- **skasm:** perplevel (its fit is open again, see perppoint), crosslevel, rare-drag, rare-level, rare-snap, ses-arcprofile, ses-slotplate2, ses-editlate2 (editlate4 replaces its last
  part), extdrag, axisreach, centreother, edgecoin, edgemidp, fixplane, lineorder-a to -g, perpside-a / -b, pointlinger2 to 6, rimtangent-edge / -fine, usedline, usedline2.
- **core, told:** FILLET-REFUSAL-THREAD (two takes, core/thread-fillet-1224/index.md: 1 mm fails in 0.5 s, 0.02 mm builds in 1.5 s; live's groove ends after 11 turns), RAIL-EDGE-FILLET-ALONE
  (one take). Offered core: the same thread with 0.8 mm pitch, to tell the helix from the sweep's end. **qa:** the P0 fillet shapes.
- **bool, told in the relay:** SHELL-WALLS-FILL-PART, SHELL-WALLS-TOUCH-LINE and walls that meet in a point (bool/shell-walls-fill-1224, -touch-1224). **core, told:** FILL-UV-STEP (core/fill-uv-step-1224, one take; u flips at 5 and 20 mm).
