# live handoff (2026-12-24 16:15 UTC): RESUME HERE

There is one live agent now (thread name "live (live2)"). This file: what is done today and what comes next. How to run the lanes, the
rules in force and settled questions: docs/handoff/live2.md. Older text of this file: docs/handoff/archive/live.md.
Requests come in by /root/lead-scratch/relay/live2-c153-0750.md and /root/onshape-research/live/REQUESTS.md (read to bool 15:05, core 15:27, both answered).

## FIRST: SHELL-WALLS-TOUCH-LINE (lead 12-24 ~16:12, for tonight's gate, answer by 20:00 UTC)
Synthetic, by REST, inwards, one Part Studio, two takes. shell-walls-fill-1224 says walls that just touch are Ok and leave the part as it is, but core's cube of 11-02 (40 mm, top opened,
exactly 20 mm) is an error. The lead's guess: touching along a sheet is Ok, along a line or a point is an error. For each: Ok or error, volume, faces.
Top opened: (1) cube 40 at 20; (2) box 40 x 40 x 60 at 20; (3) box 40 x 30 x 60 at 15; (4) cylinder d40 x 60 at 20. (5) Control: plate 60 x 40 x 3 opened at the FRONT, 1.5.
- How: copy l24/c431/walls.js (its sketches, extrudes, `at(point)` face picks, `rd()` for volume and faces), other parts, OUT = live/bool/shell-walls-touch-1224/. Run from l24:
  `TAKE=t1 timeout 118 bash c410/run.sh $PWD/c431/<name>.js`, then t2 (about 20 calls each, 650 ms apart; 401 = `bash c431/up.sh 2`). One REST script at a time. Delete the studios after:
  c431/delwalls.js with their names. Words, if wanted: c431/between.sh 4 + c431/wallshover.mjs (between two takes, before the delete).
- Tell bool and the lead in the relay; correct the rule in shell-walls-fill-1224/index.md ("walls that exactly touch: OK") if the guess holds.
- Known (sheets only): front 1.49 OK hollow, 1.5 OK unchanged, 1.51 error; top 2.99 OK hollow, 3 OK unchanged; cup (wall 2.25) 1.125 OK unchanged, 2 error.
  All errors: "<Feature> did not regenerate properly: Could not shell part with selections."

## Order after that (lead, 12-24 12:5x)
1. psui's drags and boxes, second takes. 2. DIM-DRAG-KINDS, own curve / other curve first. After each pair tell who asked.

## Next (both lanes record by themselves; order in l24/c420/L2.q and L4.q; l24 = /root/live2-scratch/l24)
- **L4 (16:13):** hm1224-asm-emptydrag2 t2 (running; t1 in, not read), -ses-editlate4 t1, second takes of asm-triaddrag, asm-dialogdrag, drw-dimdrag, then drw-sectiondrag / -detaildrag /
  -tabledrag (two each), drw-dimdrag t1, ses-editlate4 t2.
- **L2 (16:13):** hm1224-dimown4 t1 (running), -dimown-radius t2, -dimown-diameter t2, -crossway and -perppoint t1 + t2, rare-edit, rare-onto, rare-poly, asm-dialoghover (two each), dimown4 t2.
  dimkinds0 t1 (the layout) is in, not read.
- **asm-emptydrag2 (psui waits for it, to leave its code alone until then):** a drag from EMPTY canvas with a part selected. Known: a fixed part's face or row selected: no box, plain or
  Shift, the selection stays, a small mark on the part while held; Ctrl shows the box, the release changes nothing. The free part selected as a ROW moves with the pointer (asm-emptydrag t1; its
  clicks on Part 2's face missed, so its free-face, shift, ctrl, esc and both cases are plain boxes: don't land asm-emptydrag). Then finish the last line of behaviours.md's
  "Selection boxes in an assembly", land, tell psui.
- **dimown (skasm 12:17; not told yet):** radius t1 and diameter t1 read alike: curve 5, 5.5, 6 px below the pointer: the curve moves; 7 px: the VALUE moves, although the hover lights the
  curve; own or other curve makes no difference. Diameter own 4 px: the circle moved, but that case has no value. OTHER curve at 4 px: the value is lit and moves, in both kinds, always in
  the cell at px (1550, 285): may be the cell. Own 4 px is void in both t1 (the pick lay under the sketch dialog, x < 475). hm1224-dimown4 (c431/dk2.py) repeats 3, 4, 4.5, 5 px in other cells and
  settles it; radius t2 has own4 again as own4b. Read with c431/dchk.py (layout from the 'drawn' shot, first) and c431/down.py. Known against it: feel-bracket s230 (R5, own arc 5.5 px: the value moved).
- **ses-editlate4 replaces editlate3** (deleted): there the 40 mm label had moved about 9 mm after the first change, so the double-click missed; editlate4 changes the 40 first.
- **After dimkinds0 (layout):** write DIM-DRAG-KINDS (a), (b), (c), (g), then (d) to (f), then (h)'s straight line (skasm 12:04 to 12:15).
- **skasm 12:32, 13:15:** crossway = CROSS-DRAWN-WAY; perppoint = PERP-PLUMB-NO-ORIGIN with its three questions (cases a, b, c in the shots' names). c431/ses3.py.
- Then new two-take recordings: balloons, mate connector and slider / pin slot / parallel limits under a drag, break lines.
- **Seeds:** "mods" is a STRING ('shift'); a list fails every click. "mod" is Ctrl here. In a take's jsonl the step number is the seed's index + 1. The first 3 point arc of a sketch
  may not draw: put a spare one first. The assembly canvas ends at y 961.

## Queued to land (vibe2; look for the title on main)
- "live2: a note's leader dragged by its middle, tip and note end (two takes alike)" (84cb91a1).

## Done today (names hm1224-..., two takes each unless said; rules in /root/onshape-research/live/behaviours.md, last entries)
- **psui, told:** drw-viewdrag, drw-viewdrag2 (by an edge), asm-treedrag, asm-multidrag2 (both free), asm-multidrag4 (one fixed), drw-box, asm-box3 (Escape takes the box off, the release selects nothing), drw-leaderdrag2.
  One take so far: asm-dialogdrag, asm-triaddrag, drw-dimdrag.
- **skasm:** perplevel (its fit is open again, see perppoint), crosslevel, rare-drag, rare-level, rare-snap, ses-arcprofile, ses-slotplate2, ses-editlate2 (editlate4 replaces its last
  part), extdrag, axisreach, centreother, edgecoin, edgemidp, fixplane, lineorder-a to -g, perpside-a / -b, pointlinger2 to 6, rimtangent-edge / -fine, usedline, usedline2.
- **core, told:** FILLET-REFUSAL-THREAD (two takes, core/thread-fillet-1224/index.md: 1 mm fails in 0.5 s, 0.02 mm builds in 1.5 s; live's groove ends after 11 turns), RAIL-EDGE-FILLET-ALONE
  (one take). Offered core: the same thread with 0.8 mm pitch, to tell the helix from the sweep's end. **qa:** the P0 fillet shapes.
- **bool, told in the relay:** SHELL-WALLS-FILL-PART (bool/shell-walls-fill-1224). **core, told:** FILL-UV-STEP (core/fill-uv-step-1224, one take; u flips at 5 and 20 mm).
