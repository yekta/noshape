# live handoff (2026-12-25 11:12 UTC): RESUME HERE

There is one live agent now (thread name "live (live2)"). This file: what is done today and what comes next. How to run the lanes, the
rules in force and settled questions: docs/handoff/live2.md. Older text of this file: docs/handoff/archive/live.md.
Requests come in only by /root/lead-scratch/relay/live2-c153-0750.md (live/REQUESTS.md stays closed for live, lead 19:15).

## Order (lead, 12-25 ~08:10)
Box speed against rest, polygon drags and skasm's spline question are done. Go on with the relay file in its order, synthetic sketches only. At most 40 lines per command; waits in the background with the turn ended.
Tabs: delete only a tab my own void take created and named in its file. Kept in the REST scratch document: "live2 corners t1", "live2 corners t2" (never delete), "live2 L corner ...", "live2 uvflat ...", "live2 floor t1/t2", "live2 tilt try/t1 to t6", "live2 wide round t1/t2". In L4's document "start hole-plate Copy 1" (e20ed0eebb3f1ecaaa7a1625) and perhaps "Part 1 Drawing 1 (4)" are left: the drawing can't be told from the four that stay.
After a drag that may do nothing, never send Ctrl+Z blindly. A declined call: skip that one action, name it, carry on. Queue finished takes to land as they come.

## Next (both lanes record by themselves; order in l24/c420/L2.q and L4.q; l24 = /root/live2-scratch/l24)
- **L4 (11:12):** hm1225-boxhold3 t2 (running), drw-table4 t2, hm1224-edgemid2 t1, ses-editlate5 t2, edgemid2 t2, thinmass t1, hm1225-rare-edit t1, t2.
- **L2 (11:12):** hm1225-asm-parallel-limits t1 (running), asm-pinslot-limits t1, then planar, ball, parallel, pinslot t2.
- **Recorded, not read:** hm1225-asm-planar-limits t1, asm-ball-limits t1 (c432/asmlim.py: limits set, Part 2 dragged past them in five directions; read state.assembly's transforms at each NAME-held and NAME shot, the fields at "limits"). Look first whether the limits took and whether the drags grabbed the part. Known for revolute, slider, cylindrical: behaviours.md "Assembly motion".
- **NEW in the relay, no seed written yet (read the posts in full), in this order after boxhold3:**
  1. **skasm 10:42, DRAG-HOLD-CLICK (P1, two takes):** does the slow-start rule also swallow the click after a GEOMETRY drag? Line L selected, free line M's end dragged, click on empty 1 s later; cells (a) waits 250 to 600 ms, (b) 6 to 20 px after 0.5 s, (c) quick pull then held, (d) 6 px quick, (e) Escape twice or Ctrl+Z before the click. A fresh pair of lines per cell. Start from c432/boxhold2.py (burst drags).
  2. **psui 10:53 (short):** the same outside a sketch: Part Studio (block, a face selected) and assembly (a part selected), one slow box (6 px after 0.5 s, then 60) and one quick, then a click on empty.
  3. **psui 09:29, HOLE CALLOUT way up (P1, two takes):** block 40 x 20 x 10, Hole dialog open (Blind 5), sketch point on (a) the Top plane, (b) the top face, (c) the bottom face, (d) the back face; a shot in Isometric, Bottom and a tilted view from below; readable, upside down or mirrored, its up and reading direction, the knee's side. Hole seeds run on L4 only. Shots are measured by script, never opened.
- **psui, swallowed click after a slow box:** psui has built it (10:53) and lands it now that boxhold2 t2 agrees. Rule told and in behaviours.md (pointer still within about 10 px in x and y 0.5 s after the press: the next click is ignored). boxhold3 t1: exactly one click, 0.5 to 8 s later alike; compare t2 with `c432/boxt.py T1 T2`, then change "first take" in behaviours.md and post. The state after the 2nd and 3rd clicks is in state.selection of the steps behind each shot.
- **Waiting for psui's answer in the relay:** may boxhand2, boxspeed, boxhold2 and boxhold3 land? A replay needs the "burst" drag (/root/live2-scratch/uip/run.mjs line 512). hm1225-boxhold (first version) is half void: not to land; its lead- and flat- cells selected nothing, its diag- cells hold.
- **psui, hole table with five rows:** table4 t1 told (06:59); compare t2 (`c432/tabw.py TAKE`, `c431/dsay.py TAKE`, `c432/pxcmp.py NAME`), then behaviours.md, land both, tell psui.
- **psui, after that:** edgemid2 (EDGE-MIDDLE), thinmass t1 (Part 2's volume and box), ses-editlate5 t2.
- **skasm, rare-edit** (c432/redit.py) repeats hm1224-rare-edit with a chamfer that starts; land it instead, then delete hm1224-rare-edit's outputs by exact name. Offered: distances under 7.4 px inside an ellipse.
- Core, bool, qa, design: nothing open. The relay file is read to its end (line 3423, 11:12).
- **Then new two-take recordings:** balloons, mate connector drags, break lines in drawings.
- **Readers:** `c432/skcmp.py NAME` (two takes' sketch states), `c432/refs.py TAKE` (new geometry and constraints with their ids per step), `c432/polyt.py TAKE` (polygon drags), `c432/skw.py TAKE`, `c432/boxs.py` / `boxt.py`, `c432/pxcmp.py NAME [x0]`.
- **Seeds:** "mods" is a STRING ('shift'); a list fails every click. "mod" is Ctrl here. A take's step number is the seed's index + 1. A burst box needs 12 or more moves about 19 ms apart (12 moves in 60 ms selected nothing). An inscribed polygon's second click is a side's MIDDLE, a circumscribed one's a corner. To test directions, keep clicks more than 10 px from level and plumb of any end or middle the pointer passed. The assembly canvas ends at y 961.

## Queued to land
f02660e7 (11:00, two commits): hm1225-poly-drag2 and hm1225-par3-picks / -drawn321 / -free, two takes each. Once the titles are on main, from l24: `python3 c431/clean.py` with each NAME--t1 and --t2.

## Done since 02:50 (two takes alike each, landed, in behaviours.md)
sqplumb, rimline, lowicons, lowlevel, rimend, drw-sectline2, edgemid-move, drw-sectiondrag, drw-detail3, asm-bomclose, rare-onto, rare-poly; core's LINE-EDGES-TILT (REST, core/line-edges-tilt-1225) and its round wider than the chamfer (REST, core/round-wider-chamfer-1225, two runs, closed; tabs "live2 wide round t1/t2").
Since 08:10: rare-level, asm-dialoghover, rare-snap, rare-onto2, drw-table3, poly-drag, spline-chord, spline-chord2 (on main, cleaned); poly-drag2, par3-picks / -drawn321 / -free (queued).

## Done today (names hm1224-..., two takes each unless said; rules in /root/onshape-research/live/behaviours.md, last entries)
- **psui, told:** drw-viewdrag, drw-viewdrag2 (by an edge), asm-treedrag, asm-multidrag2 (both free), asm-multidrag4 (one fixed), drw-box, asm-box3 (Escape takes the box off, the release selects nothing), drw-leaderdrag2, asm-emptydrag2.
  asm-triaddrag, asm-dialogdrag. One take so far: drw-dimdrag, ses-editlate5 (clean).
- **skasm:** perplevel (its fit is open again, see perppoint), crosslevel, rare-drag, rare-level, rare-snap, ses-arcprofile, ses-slotplate2, ses-editlate2 (editlate4 replaces its last
  part), extdrag, axisreach, centreother, edgecoin, edgemidp, fixplane, lineorder-a to -g, perpside-a / -b, pointlinger2 to 6, rimtangent-edge / -fine, usedline, usedline2.
- **core, told:** FILLET-REFUSAL-THREAD (two takes, core/thread-fillet-1224/index.md: 1 mm fails in 0.5 s, 0.02 mm builds in 1.5 s; live's groove ends after 11 turns), RAIL-EDGE-FILLET-ALONE
  (one take). Offered core: the same thread with 0.8 mm pitch, to tell the helix from the sweep's end. **qa:** the P0 fillet shapes.
- **bool, told in the relay:** SHELL-WALLS-FILL-PART, SHELL-WALLS-TOUCH-LINE and walls that meet in a point (bool/shell-walls-fill-1224, -touch-1224). **core, told:** FILL-UV-STEP (core/fill-uv-step-1224, one take; u flips at 5 and 20 mm).
