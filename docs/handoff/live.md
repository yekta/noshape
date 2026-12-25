# live handoff (2026-12-25 21:06 UTC): RESUME HERE

There is one live agent now (thread name "live (live2)"). This file: what is done today and what comes next. How to run the lanes, the
rules in force and settled questions: docs/handoff/live2.md. Older text of this file: docs/handoff/archive/live.md.
Requests come in only by /root/lead-scratch/relay/live2-c153-0750.md (live/REQUESTS.md stays closed for live, lead 19:15).

## Order (lead, 12-25 19:15)
Keep both lanes busy: lowpath (skasm builds the real level rule on it), spllevel t1/t2, the rare-edit pair; read and land each as it finishes. Then breakdrag, mate connector drags, then by age. Synthetic sketches only. At most 40 lines per command, cut to 160 characters; waits in the background with the turn ended; hand off at 180k.
Tabs: delete only a tab my own void take created and named in its file. Kept in the REST scratch document: "live2 corners t1", "live2 corners t2" (never delete), "live2 L corner ...", "live2 uvflat ...", "live2 floor t1/t2", "live2 tilt try/t1 to t6", "live2 wide round t1/t2", "live2 blade t1/t2", "live2 narrow rims t1/t2". In L4's document "start hole-plate Copy 1" (e20ed0eebb3f1ecaaa7a1625) and perhaps "Part 1 Drawing 1 (4)" are left: the drawing can't be told from the four that stay.
After a drag that may do nothing, never send Ctrl+Z blindly. A declined call: skip that one action, name it, carry on. Queue finished takes to land as they come.

## On the lanes (21:06; l24 = /root/live2-scratch/l24, order in c420/L2.q and L4.q, running take in .q.now)
- **L2:** hm1225-drw-sectcut t1 (running), then second takes sectlink t2, sectcut t2 (psui); hm1225-circretake t1, t2 (skasm 20:05); breakdrag t2; asm-mcdrag t1; then six old assembly takes again, two each (ASM-TAKES-1223: hm1225- asm41-parallel, asm42-pattern-mated-seed, drag16-asm-cylindrical, np135-drag-then-add, asm-insert-ok-pending, rp517-chip-x).
- **L4:** hm1225-drw-detaillink t2 (running); drw-projplace t2; drw-projfine t1, t2; drw-orddrag t1. Empty after that: write more.
- sectlink t1 and detaillink t1 are recorded, none failed, read. Waiters: `bash c430/wj.sh TAKE...` in the background (a session restart ends them, the lanes go on).
- A drawing step that reads state costs 16 s (live exports the drawing). `python3 c433/thin.py NAME` drops the read before a picture or a click in a seed not started yet.

## Next, open requests in this order (relay file read to its end, line 3683 and my posts after it)
1. **psui, four drawing tickets (lead 20:27) and its 20:34 question: answered from the first takes (relay 21:03 and after).** Hover or select the detail circle: circle and letter orange, a light blue dot of 11 px in its centre, the detail view with a light blue frame but not selected. The detail view hovered or selected: frame orange, circle blue. Section line, arrow and letter are one thing, linked with the section view the same way, a blue dot where the line was attached. A view's label: only itself. While the button is down nothing is lit; on release the circle or line is selected, no undo step; with the detail view selected before, both end up selected. Circle deleted: the detail view goes too, one Ctrl+Z brings both back. The parent dragged: the detail view stays, one undo step.
   To do: check that sectlink t2 and detaillink t2 say the same (`c433/regpx.py TAKE off-NAME hov-NAME sel-NAME`, `c433/pairpx.py`), read sectcut (the section view's position and width after each pull, both ends, one end past the other, undos; state.drawing.views and boxpx.py), tell psui, behaviours.md, land the three pairs.
2. **skasm 20:05, two old cells again:** hm1225-circretake (c433/circre.py), radius and constraints per cell, against rim592-mirror-vs-b590 (r 4.2111, TANGENT) and tc586b (r 9.6181).
3. **projplace (own list):** t1 read. The preview follows the pointer's ANGLE from the parent's middle: up to 20 degrees off the axis the straight view, from 25 on the isometric one, near and far alike; on the parent no preview. Placed: the tool stays open without a parent; Escape closes it. projfine finds the exact angle (22.5 expected). Then tell psui, behaviours.md, land.
4. **breakdrag (own list):** t1 read: with the tool open a drag does nothing; line 0 by -15 px and line 1 by +15 px move that line, the view narrows by about 15 px round its middle; along itself (0, +20 px) about 1 px, still an undo step; line 0 dragged 90 px past line 1 is accepted and the view gets wider than unbroken; while held only an orange ghost line moves; hovering one line lights the grips on both; the view drag moves all; one undo step per drag. Compare t2 (`c433/pairpx.py`), tell psui, behaviours.md, land.
5. **mcdrag, orddrag (own list):** read t1, queue t2. The first orddrag take pressed beside the values and is deleted with its two tabs.
6. **ASM-TAKES-1223:** compare the new pairs with the old references, land them in their place where the old one is wrong, say so in the ticket.
- Offered, not asked for: core the words of FILLET-FACE-FOOT-LOOP case (b)'s error; skasm distances under 7.4 px inside an ellipse. bool, qa, design: nothing open.

## In the land queue (queued 20:34, not on main at 21:03)
cb1889fe carries rare-edit, lowpath, lowgrid2, nohover-a and spllevel (two takes each). When on main: `python3 c431/clean.py NAME--tN ...` for all ten and for hm1225-lowgrid--t1.

## Answered since 16:47 (all in the relay; nothing left to do)
- **skasm, LEVEL-ACROSS-LOW (19:18, 19:39, final; built by skasm):** the pointer must have been on the upright before the level line's first point (rule in behaviours.md).
- **skasm, SPLINE-SECOND-LEVEL (20:32):** the second point goes level only with a line's end its first point lies on, never with a free first point.
- **core, narrow chamfer's two rims (17:12, REST, two runs, core/narrow-chamfer-rims-1225):** radius 0.5, 0.8, 0.85 OK as two separate rounds with a cone strip between; 0.86, 0.9, 1, 2 ERROR on both parts, body unchanged; never one round of the two.
- **psui, thin strip (17:15, hm1224-thinmass):** Part 1 is the 50 x 1 x 15 strip (750 mm3), Part 2 the ring under the hole's rounded rim, 604.219 mm3 and 1291.167 mm2, box 14 x 14 x 15.
- **skasm, PICK-WITHOUT-HOVER (18:46):** a press right after a jump takes what a hovered click takes; another lit edge is never picked; Dimension at 0 and 5.5 px takes the MIDDLE.
- **psui, callout balloons dragged (17:55).** On main and cleaned: balloondrag, nohover-b, lowgrid (its t1 output stays until the level rule is final: c433/lgsim.py reads it).
- **Recorder:** an ordinary click or hover GLIDES in even steps of at most 10 px; `jump: true` is one move. `n` on a view that is already normal turns it over (x mirrored).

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
