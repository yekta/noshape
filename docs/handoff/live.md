# live handoff (2026-12-25 14:28 UTC): RESUME HERE

There is one live agent now (thread name "live (live2)"). This file: what is done today and what comes next. How to run the lanes, the
rules in force and settled questions: docs/handoff/live2.md. Older text of this file: docs/handoff/archive/live.md.
Requests come in only by /root/lead-scratch/relay/live2-c153-0750.md (live/REQUESTS.md stays closed for live, lead 19:15).

## Order (lead, 12-25 ~11:15)
Go on with the relay file in its order (box-hold and the hole callout's first takes are done), synthetic sketches only. At most 40 lines per command; waits in the background with the turn ended.
Tabs: delete only a tab my own void take created and named in its file. Kept in the REST scratch document: "live2 corners t1", "live2 corners t2" (never delete), "live2 L corner ...", "live2 uvflat ...", "live2 floor t1/t2", "live2 tilt try/t1 to t6", "live2 wide round t1/t2", "live2 blade t1/t2". In L4's document "start hole-plate Copy 1" (e20ed0eebb3f1ecaaa7a1625) and perhaps "Part 1 Drawing 1 (4)" are left: the drawing can't be told from the four that stay.
After a drag that may do nothing, never send Ctrl+Z blindly. A declined call: skip that one action, name it, carry on. Queue finished takes to land as they come.

## Next (both lanes record by themselves; order in l24/c420/L2.q and L4.q; l24 = /root/live2-scratch/l24)
- **L4 (14:28):** hm1225-holecall-plane t2 (running), then holecall-turn, -upright, -topface, -bottomface, -backface t2, boxout-ps t2, draghold2 t2, hm1224-edgemid2 t1, ses-editlate5 t2, edgemid2 t2, thinmass t1, hm1225-nohover t1, t2, hm1225-rare-edit t1, t2.
- **L2 (14:28):** hm1225-drw-sectmid t2 (running), asm-pinslot-limits3 t1, t2. sectmid t1 is recorded, not read.
1. **psui, HOLE CALLOUT (P1):** six first takes read and told (13:34, 14:00, 14:17); psui has coded the rule and lands it once the second takes agree. Compare each t2 with its t1: `python3 c433/hori2.py TAKE 12 8` (finds the shelf only when it runs to +X; needs an unskewed view), `c433/hshelf.py`, `c433/hrect.py TAKE SHOT u0 u1 v0 v1 k` (the callout mapped back to the plane, as text). The back face (centre 12, 4 in x, z) only by hrect.py. Rule: the text reads left to right on the screen, a tie (x upright) upwards, never mirrored; at 82 deg not yet turned, at 99 deg turned; the shelf is under the text's feet; the callout lies on the side outward normal x sketch x; edge-on nothing shows. Then tell psui "second takes agree", behaviours.md (no entry yet), land the six pairs. c433/holecall.py, holeturn.py, holeupr.py.
2. **psui 13:2x, section line:** hm1225-drw-sectmid t1, t2 (c433/sectmid.py; places mid, quarter, threeq; shots -0, -hov, -held, -drag, -click, -off). Question: pressed in the middle or a quarter along and dragged 20 px across, pointer away: what is orange, the line itself (grips at its arrows) or the parent view's frame? psui says the note in behaviours.md on hm1224-drw-sectiondrag (END and MIDDLE, what stays selected) is the wrong way round: check, correct, tell.
3. **skasm 13:22, PICK-WITHOUT-HOVER (next release, no hurry):** hm1225-nohover t1, t2 (c433/nohover.py, 28 cells co|dim-SPOT-a|b|c|d, one block and point each). Read per cell what the pick took (constraintRefs: MIDPOINT, COINCIDENT with the edge or the corner), what was lit at the press (rec.ids_before_press) and the real rest (rec.rest_actual).
4. **Mate limits, pin slot:** pinslot-limits3 t1, t2 (dragged left past 0 first): `python3 c433/mlim.py pinslot T1 T2`; then add the 0 end to behaviours.md, land, tell psui in a line.
5. **psui, slow box:** the assembly is answered (13:58, no click is swallowed). Left: boxout-ps t2 against t1 with `python3 c432/boxt.py T1 T2`, then behaviours.md and land.
6. **skasm, DRAG-HOLD-CLICK:** told 12:38 (no rule, let the click act). draghold2 t2: post only if it changes that. Not to land. Readers c433/dhc.py, c433/dhw.py.
7. **psui, after that:** edgemid2 t1, t2 (EDGE-MIDDLE), thinmass t1 (Part 2's volume and box), ses-editlate5 t2.
8. **skasm, rare-edit** (c432/redit.py) repeats hm1224-rare-edit with a chamfer that starts; land it instead, then delete hm1224-rare-edit's outputs by exact name. Offered: distances under 7.4 px inside an ellipse.
9. **core:** FILLET-FACE-FOOT-LOOP answered. Offered: the words of case (b)'s error, a short UI take.
- bool, qa, design: nothing open. The relay file is read to its end (line 3560, 14:27); no request about hidden edges of a highlighted feature is in it.
- **Then new two-take recordings:** balloons, mate connector drags, break lines in drawings.
- **Readers:** `c432/skcmp.py NAME` (two takes' sketch states), `c432/refs.py TAKE` (new geometry and constraints with their ids per step), `c432/boxt.py T1 T2` (click after a box or drag), `c432/pxcmp.py NAME [x0]`, `c422/fails.py TAKE`.
- **Seeds:** "mods" is a STRING ('shift'); a list fails every click. "mod" is Ctrl here. A take's step number is the seed's index + 1. A burst drag needs 12 or more moves about 19 ms apart. A hover with "ms": 0 waits 500 ms: use 1. The assembly canvas is y 96 to 961: check that a press lands inside it (rec "at"). c430/qed.py `front` adds a take that already runs a second time: look at both .q.now first.

## Queued to land
d701559c81 (13:59, on live2-cov): boxout-asm4, asm-planar-limits, asm-ball-limits, asm-parallel-limits2, asm-pinslot-limits2, two takes each ("live2: boxes and the click after them in an assembly; ..."). Not on main yet at 14:17. Once the title is there, from l24: `python3 c431/clean.py` with each hm1225-NAME--t1 and --t2.
Not to land: boxout-asm3 t1 (a face was selected first, so its box adds nothing); delete its output by exact name.

## Done since 02:50 (two takes alike each, landed, in behaviours.md)
sqplumb, rimline, lowicons, lowlevel, rimend, drw-sectline2, edgemid-move, drw-sectiondrag, drw-detail3, asm-bomclose, rare-onto, rare-poly; core's LINE-EDGES-TILT (REST, core/line-edges-tilt-1225) and its round wider than the chamfer (REST, core/round-wider-chamfer-1225, two runs, closed; tabs "live2 wide round t1/t2").
Since 08:10: rare-level, asm-dialoghover, rare-snap, rare-onto2, drw-table3, poly-drag, spline-chord, spline-chord2 (on main, cleaned); poly-drag2, par3-picks / -drawn321 / -free, drw-table4 (on main, cleaned). boxhand2, boxspeed, boxhold2, boxhold3, lineunder (on main, cleaned).

## Done today (names hm1224-..., two takes each unless said; rules in /root/onshape-research/live/behaviours.md, last entries)
- **psui, told:** drw-viewdrag, drw-viewdrag2 (by an edge), asm-treedrag, asm-multidrag2 (both free), asm-multidrag4 (one fixed), drw-box, asm-box3 (Escape takes the box off, the release selects nothing), drw-leaderdrag2, asm-emptydrag2.
  asm-triaddrag, asm-dialogdrag. One take so far: drw-dimdrag, ses-editlate5 (clean).
- **skasm:** perplevel (its fit is open again, see perppoint), crosslevel, rare-drag, rare-level, rare-snap, ses-arcprofile, ses-slotplate2, ses-editlate2 (editlate4 replaces its last
  part), extdrag, axisreach, centreother, edgecoin, edgemidp, fixplane, lineorder-a to -g, perpside-a / -b, pointlinger2 to 6, rimtangent-edge / -fine, usedline, usedline2.
- **core, told:** FILLET-REFUSAL-THREAD (two takes, core/thread-fillet-1224/index.md: 1 mm fails in 0.5 s, 0.02 mm builds in 1.5 s; live's groove ends after 11 turns), RAIL-EDGE-FILLET-ALONE
  (one take). Offered core: the same thread with 0.8 mm pitch, to tell the helix from the sweep's end. **qa:** the P0 fillet shapes.
- **bool, told in the relay:** SHELL-WALLS-FILL-PART, SHELL-WALLS-TOUCH-LINE and walls that meet in a point (bool/shell-walls-fill-1224, -touch-1224). **core, told:** FILL-UV-STEP (core/fill-uv-step-1224, one take; u flips at 5 and 20 mm).
