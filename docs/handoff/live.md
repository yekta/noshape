# live handoff (2026-12-24 16:20 UTC): RESUME HERE

There is one live agent now (thread name "live (live2)"). This file: what is done today and what comes next. How to run the lanes, the
rules in force and settled questions: docs/handoff/live2.md. Older text of this file: docs/handoff/archive/live.md.
Requests come in by /root/lead-scratch/relay/live2-c153-0750.md and /root/onshape-research/live/REQUESTS.md (read to bool 15:05, core 15:27, both answered).

## Order (lead, 12-24 16:1x)
DIM-DRAG-KINDS, then CROSS-DRAWN-WAY and PERP-PLUMB-NO-ORIGIN (skasm waits for all three), then what psui still asks in REQUESTS, then core's synthetic requests. Synthetic only. Tell who asked after each pair.
Shell walls that touch are settled (bool and the lead told; bool/shell-walls-touch-1224): along a sheet OK and unchanged; along a line or in one point an error.

## Next (both lanes record by themselves; order in l24/c420/L2.q and L4.q; l24 = /root/live2-scratch/l24)
- **L4 (16:20):** hm1224-asm-triaddrag t2 (running), ses-editlate5 t1, second takes of asm-dialogdrag, drw-dimdrag, then drw-sectiondrag / -detaildrag /
  -tabledrag (two each), drw-dimdrag t1, ses-editlate5 t2.
- **L2 (16:20):** hm1224-dimown4 t1 (running), -dimown-radius t2, -dimown-diameter t2, -crossway and -perppoint t1 + t2, rare-edit, rare-onto, rare-poly, asm-dialoghover (two each), dimown4 t2.
  dimkinds0 t1 (the layout) is in: all 8 dimensions placed, no failed step.
- **dimown (skasm 12:17; not told yet):** radius t1 and diameter t1 read alike: curve 5, 5.5, 6 px below the pointer: the curve moves; 7 px: the VALUE moves, although the hover lights the
  curve; own or other curve makes no difference. Diameter own 4 px: the circle moved, but that case has no value. OTHER curve at 4 px: the value is lit and moves, in both kinds, always in
  the cell at px (1550, 285): may be the cell. Own 4 px is void in both t1 (the pick lay under the sketch dialog, x < 475). hm1224-dimown4 (c431/dk2.py) repeats 3, 4, 4.5, 5 px in other cells and
  settles it; radius t2 has own4 again as own4b. Read with c431/dchk.py (layout from the 'drawn' shot, first) and c431/down.py. Known against it: feel-bracket s230 (R5, own arc 5.5 px: the value moved).
- **ses-editlate5 replaces editlate3 and 4:** at (75,-9) the vertical constraint's icon lies over the 40 and takes the hover and the double-click; editlate5 places it at (85,-14).
- **After dimkinds0 (layout):** write DIM-DRAG-KINDS (a), (b), (c), (g), then (d) to (f), then (h)'s straight line (skasm 12:04 to 12:15).
- **skasm 12:32, 13:15:** crossway = CROSS-DRAWN-WAY; perppoint = PERP-PLUMB-NO-ORIGIN with its three questions (cases a, b, c in the shots' names). c431/ses3.py.
- Then new two-take recordings: balloons, mate connector and slider / pin slot / parallel limits under a drag, break lines.
- **Seeds:** "mods" is a STRING ('shift'); a list fails every click. "mod" is Ctrl here. In a take's jsonl the step number is the seed's index + 1. The first 3 point arc of a sketch
  may not draw: put a spare one first. The assembly canvas ends at y 961.

## Queued to land (vibe2; look for the title on main)
- "live2: a note's leader dragged by its middle, tip and note end (two takes alike)" and "live2: a drag from empty canvas moves the selected free part (two takes alike)" (38175a23, both in one).

## Done today (names hm1224-..., two takes each unless said; rules in /root/onshape-research/live/behaviours.md, last entries)
- **psui, told:** drw-viewdrag, drw-viewdrag2 (by an edge), asm-treedrag, asm-multidrag2 (both free), asm-multidrag4 (one fixed), drw-box, asm-box3 (Escape takes the box off, the release selects nothing), drw-leaderdrag2, asm-emptydrag2.
  One take so far: asm-dialogdrag, asm-triaddrag, drw-dimdrag.
- **skasm:** perplevel (its fit is open again, see perppoint), crosslevel, rare-drag, rare-level, rare-snap, ses-arcprofile, ses-slotplate2, ses-editlate2 (editlate4 replaces its last
  part), extdrag, axisreach, centreother, edgecoin, edgemidp, fixplane, lineorder-a to -g, perpside-a / -b, pointlinger2 to 6, rimtangent-edge / -fine, usedline, usedline2.
- **core, told:** FILLET-REFUSAL-THREAD (two takes, core/thread-fillet-1224/index.md: 1 mm fails in 0.5 s, 0.02 mm builds in 1.5 s; live's groove ends after 11 turns), RAIL-EDGE-FILLET-ALONE
  (one take). Offered core: the same thread with 0.8 mm pitch, to tell the helix from the sweep's end. **qa:** the P0 fillet shapes.
- **bool, told in the relay:** SHELL-WALLS-FILL-PART, SHELL-WALLS-TOUCH-LINE and walls that meet in a point (bool/shell-walls-fill-1224, -touch-1224). **core, told:** FILL-UV-STEP (core/fill-uv-step-1224, one take; u flips at 5 and 20 mm).
