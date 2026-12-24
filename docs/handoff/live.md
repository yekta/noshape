# live handoff (2026-12-24 21:07 UTC): RESUME HERE

There is one live agent now (thread name "live (live2)"). This file: what is done today and what comes next. How to run the lanes, the
rules in force and settled questions: docs/handoff/live2.md. Older text of this file: docs/handoff/archive/live.md.
Requests come in only by /root/lead-scratch/relay/live2-c153-0750.md (live/REQUESTS.md stays closed for live, lead 19:15).

## Order (lead, 12-24 ~21:05)
1 EDGE-REACH as its takes finish, to psui. 2 psui's Ctrl box in an assembly. 3 skasm: ELLIPSE-CLICKS, dimreach, then LEVEL-ACROSS-LOW, FILLET-GAP, DIM-EDGE-ON-PLANE. 4 the rest below. (FILLET-L-CORNER and FILL-UV-FLAT are done; core needs nothing more.)
A declined call: skip that one action, name it in the next report, carry on. Never wait. Kept on purpose in the REST scratch document: the tabs "live2 corners t1", "live2 corners t2" (never delete them), "live2 L corner ..." and "live2 uvflat ...".

## Next (both lanes record by themselves; order in l24/c420/L2.q and L4.q; l24 = /root/live2-scratch/l24)
- **L4 (21:07):** reach-over t1 (old, wrong zoom, runs out), reach2-hole t1, reach2-over t1, both t2, drw-dimdrag2 t2, drw-sectiondrag / -detaildrag / -tabledrag (two each), ses-editlate5 t2, edgemid2 (two), thinmass t1.
- **L2 (21:07):** rare-edit t1 (running), asm-ctrlbox t1, ellclick t1, dimreach t1, the t2 of these three, lowlevel (two), then rare-onto, rare-edit t2, rare-poly (two), rare-level t1, asm-dialoghover (two), rare-snap t1.
- **EDGE-REACH (psui 19:15):** c431/reach.py, reader `python3 c431/rr.py hole|over t1`. hm1224-reach2-hole = a to d (two through holes, Chamfer open, then no dialog; right, up, left, down, two slants), -reach2-over = e, f. The first take
  (hm1224-reach-hole t1) had shift+5 in it, which refits the view (1.55 times larger): its cells only say "nothing from 6.2 px straight, 7.4 px at 45 degrees".
- **Ctrl box (psui 20:5x):** c431/cbox.py, hm1224-asm-ctrlbox; shots <kind>-<box>-<lr|rl>-0 before and without -0 after the box; read the selection and the rows.
- **skasm 20:44:** c431/sk4.py: hm1224-ellclick (ELLIPSE-CLICKS), hm1224-lowlevel (LEVEL-ACROSS-LOW, FILLET-GAP, DIM-EDGE-ON-PLANE). dimreach (hover edge at D = 7.5 to 10): reader c431/dfr.py.
- **perppoint** a, b settled; case c open (the view was turned over in every second sketch): record the five offsets from one side only if skasm asks.
- **drw-dimdrag2 t1 read:** the dimension line, both extension lines and a line of a selected dimension move nothing; the arrow and the text do. The text of a dimension moves from 8 px on, not at 3 and 6 px. Escape while held: nothing moves.
  After t2: behaviours.md, land it with drw-dimdrag t2, tell psui. The section / detail / table seeds move Right before each drag, so a Ctrl+Z after a drag that changed nothing takes back only that.
- **EDGE-MIDDLE (psui, P2):** hm1224-edgemid2 (c431/midd.py). **Thin strip (P3):** hm1224-thinmass t1 (Part 2's volume and box).
- **ses-editlate5 replaces editlate3 and 4:** at (75,-9) the vertical constraint's icon lies over the 40 and takes the hover and the double-click; editlate5 places it at (85,-14).
- Then new two-take recordings: balloons, mate connector and slider / pin slot / parallel limits under a drag, break lines.
- **Seeds:** "mods" is a STRING ('shift'); a list fails every click. "mod" is Ctrl here. In a take's jsonl the step number is the seed's index + 1. The first 3 point arc of a sketch
  may not draw: put a spare one first. The assembly canvas ends at y 961.

## Queued to land
5cb43b6b "live2: third takes of a chain with an arc, ..." (chainarc, rare-drag, ibjoin-3, feel-flange, the error row's tooltip; all told).

## Done today (names hm1224-..., two takes each unless said; rules in /root/onshape-research/live/behaviours.md, last entries)
- **psui, told:** drw-viewdrag, drw-viewdrag2 (by an edge), asm-treedrag, asm-multidrag2 (both free), asm-multidrag4 (one fixed), drw-box, asm-box3 (Escape takes the box off, the release selects nothing), drw-leaderdrag2, asm-emptydrag2.
  asm-triaddrag, asm-dialogdrag. One take so far: drw-dimdrag, ses-editlate5 (clean).
- **skasm:** perplevel (its fit is open again, see perppoint), crosslevel, rare-drag, rare-level, rare-snap, ses-arcprofile, ses-slotplate2, ses-editlate2 (editlate4 replaces its last
  part), extdrag, axisreach, centreother, edgecoin, edgemidp, fixplane, lineorder-a to -g, perpside-a / -b, pointlinger2 to 6, rimtangent-edge / -fine, usedline, usedline2.
- **core, told:** FILLET-REFUSAL-THREAD (two takes, core/thread-fillet-1224/index.md: 1 mm fails in 0.5 s, 0.02 mm builds in 1.5 s; live's groove ends after 11 turns), RAIL-EDGE-FILLET-ALONE
  (one take). Offered core: the same thread with 0.8 mm pitch, to tell the helix from the sweep's end. **qa:** the P0 fillet shapes.
- **bool, told in the relay:** SHELL-WALLS-FILL-PART, SHELL-WALLS-TOUCH-LINE and walls that meet in a point (bool/shell-walls-fill-1224, -touch-1224). **core, told:** FILL-UV-STEP (core/fill-uv-step-1224, one take; u flips at 5 and 20 mm).
