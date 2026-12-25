# live handoff (2026-12-25 16:47 UTC): RESUME HERE

There is one live agent now (thread name "live (live2)"). This file: what is done today and what comes next. How to run the lanes, the
rules in force and settled questions: docs/handoff/live2.md. Older text of this file: docs/handoff/archive/live.md.
Requests come in only by /root/lead-scratch/relay/live2-c153-0750.md (live/REQUESTS.md stays closed for live, lead 19:15).

## Order (lead, 12-25 ~11:15)
Go on with the relay file in its order, synthetic sketches only. At most 40 lines per command; waits in the background with the turn ended.
Tabs: delete only a tab my own void take created and named in its file. Kept in the REST scratch document: "live2 corners t1", "live2 corners t2" (never delete), "live2 L corner ...", "live2 uvflat ...", "live2 floor t1/t2", "live2 tilt try/t1 to t6", "live2 wide round t1/t2", "live2 blade t1/t2". In L4's document "start hole-plate Copy 1" (e20ed0eebb3f1ecaaa7a1625) and perhaps "Part 1 Drawing 1 (4)" are left: the drawing can't be told from the four that stay.
After a drag that may do nothing, never send Ctrl+Z blindly. A declined call: skip that one action, name it, carry on. Queue finished takes to land as they come.

## On the lanes (16:44; l24 = /root/live2-scratch/l24, order in c420/L2.q and L4.q, running take in .q.now)
- **L4:** hm1225-nohover t1 (running), t2: skasm 13:22, what a pick takes when the pointer jumps and presses before anything lights.
  Then hm1225-rare-edit t1, t2: skasm, the sketch chamfer in an edited sketch. Requeued: the toolbar button is called "Sketch chamfer" after its first use, the seed's 2nd and 3rd chamfer step now say so. Keep it on L4.
- **L2:** hm1225-drw-breakdrag t1 (running, the last one: L2 is empty after it). My own list, no request: a break view's lines dragged (tool open; each line; along itself; across the other), then the view, then 6 undos with a shot each.
- **Recorded, not read:** hm1225-drw-balloondrag t1 (134 steps, none failed; own list: balloons dragged by number and arrow, along, off and onto another edge, level with a second one, view dragged, 6 undos) and hm1224-thinmass t1 (203 steps, none failed; psui). balloondrag and breakdrag are written by c433/drwballoon.py; no t2 is queued: read t1 first, then queue t2.

## Next, open requests in this order (relay file read to its end, line 3599, 16:44)
1. **skasm 16:29, LEVEL-ACROSS-LOW (hm1225-lowgrid, for the release after v0.4.114; NOT written yet, fits L2):** relay line 3586 has the grid. Constraint icons OFF all the time; uprights drawn DOWN, ending level with the Origin and away from it sideways; the level line 12 mm to each side, by a jump. Upright 80: 12, 15, 20, 25, 32 mm above the lower end; 40: 11, 12, 13, 14; 20: 5, 8, 11, 15; the 40 one zoomed in about twice: 5, 7, 10, 15; the 40 one at 15 mm with the level line 4 and 30 mm to each side. Per cell HORIZONTAL or PERPENDICULAR. Two takes, one line of result. Start from hm1225-lowicons (landed; l24/c432/lowwide2.py).
   Known, icons off: 40 mm upright 5.09 and 10.05 HORIZONTAL, 15.01, 22.17 and 30.15 PERPENDICULAR; 15 mm upright 5.09 HORIZONTAL. Open: a screen distance (36 to 54 px) or a share of the length (0.34 to 0.375).
2. **core 16:36, both rims of a narrow chamfer (NOT written yet; REST is enough):** (A) block 40 x 40 x 10, through hole radius 6, top rim chamfered 0.5 equal distance; (B) cylinder radius 6.5, 10 high, top rim chamfered 0.5. On each a fillet on the chamfer's FACE, alone, dialog defaults (tangent propagation, Allow edge overflow on): radius 0.5, 0.8, 0.9, 1, 2 mm. Per fillet: Ok or ERROR, volume before and after, new faces' types and areas, radii of the circles left on the top face and the cylinder. Question: does live refuse from about 0.854 mm or make one round of the two?
   Build on core/round-wider-chamfer-1225's script (guard in front, 600 to 700 ms pauses, one REST script at a time, say the number of calls in the relay first when over about 20, stop at the first 429 or 503). Synthetic, REST scratch document.
3. **skasm 13:22, PICK-WITHOUT-HOVER:** when nohover t1 is done `python3 c433/nhr.py hm1225-nohover--t1` (written, not tried on a take yet): per cell where the point went (MIDDLE, END, EDGE), new constraint, real rest, what was lit at the press. Cells co|dim-SPOT-a|b|c|d: a jump and press at once, b 50 ms rest, c hover first, d another edge lit before. Confirm a surprise by pixels too.
4. **psui, thin strip (hm1224-thinmass t1):** what are Part 2's volume and box (Mass properties) after the cut that by our geometry leaves one part? Request at relay line 2766.
5. **skasm, rare-edit:** when both takes are in, land that pair, then delete the outputs of hm1224-rare-edit--t1 and --t2 by exact name.
6. balloondrag and breakdrag: read t1, queue t2, behaviours.md, land. After that mate connector drags.
- Offered, not asked for: core the words of FILLET-FACE-FOOT-LOOP case (b)'s error; skasm distances under 7.4 px inside an ellipse. bool, qa, design: nothing open.

## Answered since 14:28
- psui: the hole callout (all six pairs alike in every pixel, 15:20: its rule can land), the cutting line (14:53; the old note had END and MIDDLE swapped, corrected), a slow box in a Part Studio, the pin slot's 0 end, EDGE-MIDDLE (16:15: about 9 px, less to the right and below).
- skasm, DRAG-HOLD-CLICK: draghold2 t2 again drops clicks in other cells than t1, so "let the click act" stands; not posted, not to land. Outputs of hm1225-draghold and -draghold2 can go by exact name.
- **Readers:** `c432/skcmp.py NAME` (two takes' sketch states), `c432/refs.py TAKE` (new geometry and constraints with their ids per step), `c432/boxt.py T1 T2` (click after a box or drag), `c432/pxcmp.py NAME [x0]`, `c422/fails.py TAKE`.
- **Seeds:** "mods" is a STRING ('shift'); a list fails every click. "mod" is Ctrl here. A take's step number is the seed's index + 1. A burst drag needs 12 or more moves about 19 ms apart. A hover with "ms": 0 waits 500 ms: use 1. The assembly canvas is y 96 to 961: check that a press lands inside it (rec "at"). c430/qed.py `front` adds a take that already runs a second time: look at both .q.now first.
- New readers: `c433/pairpx.py NAME...` (shots of t1 and t2 that differ, without toolbar, list and tab bar), `c433/nhr.py TAKE`, `c433/secpx.py TAKE`.

## Landing
Nothing is queued. On main and cleaned: the assembly boxes and mate limits, the callout pairs, sectmid, pinslot-limits3, boxout-ps, edgemid2, ses-editlate5.
Not to land: hm1225-boxout-asm3 t1 (void, a face was selected first); delete its output by exact name.

## Done since 02:50 (two takes alike each, landed, in behaviours.md)
sqplumb, rimline, lowicons, lowlevel, rimend, drw-sectline2, edgemid-move, drw-sectiondrag, drw-detail3, asm-bomclose, rare-onto, rare-poly; core's LINE-EDGES-TILT (REST, core/line-edges-tilt-1225) and its round wider than the chamfer (REST, core/round-wider-chamfer-1225, two runs, closed; tabs "live2 wide round t1/t2").
Since 08:10: rare-level, asm-dialoghover, rare-snap, rare-onto2, drw-table3, poly-drag, spline-chord, spline-chord2 (on main, cleaned); poly-drag2, par3-picks / -drawn321 / -free, drw-table4 (on main, cleaned). boxhand2, boxspeed, boxhold2, boxhold3, lineunder (on main, cleaned).

## Done today (names hm1224-..., two takes each unless said; rules in /root/onshape-research/live/behaviours.md, last entries)
- **psui, told:** drw-viewdrag, drw-viewdrag2 (by an edge), asm-treedrag, asm-multidrag2 (both free), asm-multidrag4 (one fixed), drw-box, asm-box3 (Escape takes the box off, the release selects nothing), drw-leaderdrag2, asm-emptydrag2.
  asm-triaddrag, asm-dialogdrag. One take so far: drw-dimdrag.
- **skasm:** perplevel (its fit is open again, see perppoint), crosslevel, rare-drag, rare-level, rare-snap, ses-arcprofile, ses-slotplate2, ses-editlate2 (editlate4 replaces its last
  part), extdrag, axisreach, centreother, edgecoin, edgemidp, fixplane, lineorder-a to -g, perpside-a / -b, pointlinger2 to 6, rimtangent-edge / -fine, usedline, usedline2.
- **core, told:** FILLET-REFUSAL-THREAD (two takes, core/thread-fillet-1224/index.md: 1 mm fails in 0.5 s, 0.02 mm builds in 1.5 s; live's groove ends after 11 turns), RAIL-EDGE-FILLET-ALONE
  (one take). Offered core: the same thread with 0.8 mm pitch, to tell the helix from the sweep's end. **qa:** the P0 fillet shapes.
- **bool, told in the relay:** SHELL-WALLS-FILL-PART, SHELL-WALLS-TOUCH-LINE and walls that meet in a point (bool/shell-walls-fill-1224, -touch-1224). **core, told:** FILL-UV-STEP (core/fill-uv-step-1224, one take; u flips at 5 and 20 mm).
