# live handoff (2026-12-25 12:45 UTC): RESUME HERE

There is one live agent now (thread name "live (live2)"). This file: what is done today and what comes next. How to run the lanes, the
rules in force and settled questions: docs/handoff/live2.md. Older text of this file: docs/handoff/archive/live.md.
Requests come in only by /root/lead-scratch/relay/live2-c153-0750.md (live/REQUESTS.md stays closed for live, lead 19:15).

## Order (lead, 12-25 ~11:15)
The second box-hold take is done (told psui 11:16). Go on with the relay file in its order, synthetic sketches only. At most 40 lines per command; waits in the background with the turn ended.
Tabs: delete only a tab my own void take created and named in its file. Kept in the REST scratch document: "live2 corners t1", "live2 corners t2" (never delete), "live2 L corner ...", "live2 uvflat ...", "live2 floor t1/t2", "live2 tilt try/t1 to t6", "live2 wide round t1/t2", "live2 blade t1/t2". In L4's document "start hole-plate Copy 1" (e20ed0eebb3f1ecaaa7a1625) and perhaps "Part 1 Drawing 1 (4)" are left: the drawing can't be told from the four that stay.
After a drag that may do nothing, never send Ctrl+Z blindly. A declined call: skip that one action, name it, carry on. Queue finished takes to land as they come.

## Next (both lanes record by themselves; order in l24/c420/L2.q and L4.q; l24 = /root/live2-scratch/l24)
- **L4 (12:45):** hm1225-holecall-plane t1 (running), lineunder t2, boxout-asm3 t2, draghold2 t2, boxout-ps t2, hm1224-edgemid2 t1, ses-editlate5 t2, edgemid2 t2, thinmass t1, hm1225-rare-edit t1, t2.
- **L2 (12:45):** hm1225-lineunder t1 (running), boxout-asm3 t1, asm-ball-limits t2, asm-parallel-limits2 t1, t2, asm-pinslot-limits2 t1, t2.
1. **psui 09:29, HOLE CALLOUT way up (P1, psui is waiting):** seeds from c433/holecall.py: hm1225-holecall-plane, -topface, -bottomface, -backface (t1, t2 each). Only plane t1 is queued. Read it first: do the Hole fields say Blind 5 mm (step with b569/js/pv.js), is the callout drawn? If good, queue the other three and all t2, L4 only. Shots iso, bottom, below, top, back, front, edge0, edge-up1/2, edge-dn1/2 (the turn past edge-on). Before each shot four model points are hovered (label = the face's origin corner, +x, +y or +z, the sketch point): their "at" gives the view's map, so take the text's patch back to the sketch plane and compare it by script with the readable one from Isometric in 8 turns/mirrors. Never open the shots.
2. **skasm 12:26, LINE-UNDER-LINE-VERTICAL (P2):** hm1225-lineunder t1, t2 (c433/lineunder.py, shots a to e): count the VERTICALs after each pair (a jumps, b walks and clicks at once, c rests 600 ms, d rests and moves 1 px, e only the start rested). state.sketch.constraints was empty in draghold's states: use c432/refs.py or the constraintRefs.
3. **psui 10:53, slow box outside a sketch:** Part Studio t1 told (as in a sketch; a box over nothing doesn't swallow the click), t2 queued. Assembly: boxout-asm and boxout-asm2 are void for the question (their boxes caught nothing new); boxout-asm3 (c433/boxout3.py) has boxes known to catch Part 2. Read with c432/boxt.py T1 T2.
4. **skasm, DRAG-HOLD-CLICK:** told 12:38: no rule, the click acts in 42 of 49 cells, the ignored ones change from take to take; advice: let it act. draghold2 t2: post only if it changes that. Open: why dragclick3 (12-23) dropped it in all nine cases. Not to land as a scenario (its result isn't steady). Readers c433/dhc.py, c433/dhw.py.
5. **Mate limits:** `python3 c433/mlim.py planar|ball|parallel|pinslot T1 T2`. planar t1: offsets stop at 0 and 10 mm (the second one downwards, 0 to -10), turn free; ball t1: tilt stops at 30 deg, turn free. planar t2 is recorded, not compared. parallel-limits and pinslot-limits (no "2") are void: they grabbed the fixed part / pressed above the canvas; not to land. Then behaviours.md, land the pairs, tell psui.
6. **psui, after that:** edgemid2 (EDGE-MIDDLE), thinmass t1 (Part 2's volume and box), ses-editlate5 t2.
7. **skasm, rare-edit** (c432/redit.py) repeats hm1224-rare-edit with a chamfer that starts; land it instead, then delete hm1224-rare-edit's outputs by exact name. Offered: distances under 7.4 px inside an ellipse.
8. **core 12:20, FILLET-FACE-FOOT-LOOP:** answered 12:41 (c433/blade.js, tabs "live2 blade t1", "live2 blade t2" kept). Offered: the words of case (b)'s error, a short UI take.
- bool, qa, design: nothing open. No request about hidden edges of a highlighted feature is in the relay file (read to line 3494, 12:45).
- **Then new two-take recordings:** balloons, mate connector drags, break lines in drawings.
- **Readers:** `c432/skcmp.py NAME` (two takes' sketch states), `c432/refs.py TAKE` (new geometry and constraints with their ids per step), `c432/boxt.py T1 T2` (click after a box or drag), `c432/pxcmp.py NAME [x0]`, `c422/fails.py TAKE`.
- **Seeds:** "mods" is a STRING ('shift'); a list fails every click. "mod" is Ctrl here. A take's step number is the seed's index + 1. A burst drag needs 12 or more moves about 19 ms apart. A hover with "ms": 0 waits 500 ms: use 1. The assembly canvas is y 96 to 961: check that a press lands inside it (rec "at"). c430/qed.py `front` adds a take that already runs a second time: look at both .q.now first.

## Queued to land
6dbdbffe (12:40): boxhand2, boxspeed, boxhold2, boxhold3, two takes each ("live2: which clicks a selection box swallows, ..."). Once the title is on main, from l24: `python3 c431/clean.py` with each hm1225-NAME--t1 and --t2.

## Done since 02:50 (two takes alike each, landed, in behaviours.md)
sqplumb, rimline, lowicons, lowlevel, rimend, drw-sectline2, edgemid-move, drw-sectiondrag, drw-detail3, asm-bomclose, rare-onto, rare-poly; core's LINE-EDGES-TILT (REST, core/line-edges-tilt-1225) and its round wider than the chamfer (REST, core/round-wider-chamfer-1225, two runs, closed; tabs "live2 wide round t1/t2").
Since 08:10: rare-level, asm-dialoghover, rare-snap, rare-onto2, drw-table3, poly-drag, spline-chord, spline-chord2 (on main, cleaned); poly-drag2, par3-picks / -drawn321 / -free, drw-table4 (on main, cleaned).

## Done today (names hm1224-..., two takes each unless said; rules in /root/onshape-research/live/behaviours.md, last entries)
- **psui, told:** drw-viewdrag, drw-viewdrag2 (by an edge), asm-treedrag, asm-multidrag2 (both free), asm-multidrag4 (one fixed), drw-box, asm-box3 (Escape takes the box off, the release selects nothing), drw-leaderdrag2, asm-emptydrag2.
  asm-triaddrag, asm-dialogdrag. One take so far: drw-dimdrag, ses-editlate5 (clean).
- **skasm:** perplevel (its fit is open again, see perppoint), crosslevel, rare-drag, rare-level, rare-snap, ses-arcprofile, ses-slotplate2, ses-editlate2 (editlate4 replaces its last
  part), extdrag, axisreach, centreother, edgecoin, edgemidp, fixplane, lineorder-a to -g, perpside-a / -b, pointlinger2 to 6, rimtangent-edge / -fine, usedline, usedline2.
- **core, told:** FILLET-REFUSAL-THREAD (two takes, core/thread-fillet-1224/index.md: 1 mm fails in 0.5 s, 0.02 mm builds in 1.5 s; live's groove ends after 11 turns), RAIL-EDGE-FILLET-ALONE
  (one take). Offered core: the same thread with 0.8 mm pitch, to tell the helix from the sweep's end. **qa:** the P0 fillet shapes.
- **bool, told in the relay:** SHELL-WALLS-FILL-PART, SHELL-WALLS-TOUCH-LINE and walls that meet in a point (bool/shell-walls-fill-1224, -touch-1224). **core, told:** FILL-UV-STEP (core/fill-uv-step-1224, one take; u flips at 5 and 20 mm).
