# live handoff (2026-12-26 12:50 UTC): RESUME HERE

There is one live agent now (thread name "live (live2)"). This file: what is done today and what comes next. How to run the lanes, the
rules in force and settled questions: docs/handoff/live2.md. Older text of this file: docs/handoff/archive/live.md.
Requests come in only by /root/lead-scratch/relay/live2-c153-0750.md (live/REQUESTS.md too since the lead's 07:32; read it by grep, never whole).

## Order (lead, 12-26 08:46)
Next section. Now: second takes as they come, each posted to who waits for it; a free lane is filled at once. At most 40 lines cut at 160 characters per command, end the turn at 180k. Synthetic only.
Tabs: delete only a tab my own void take created and named in its file. Kept in the REST scratch document: "live2 corners t1", "live2 corners t2" (never delete), "live2 L corner ...", "live2 uvflat ...", "live2 floor t1/t2", "live2 tilt try/t1 to t6", "live2 wide round t1/t2", "live2 blade t1/t2", "live2 narrow rims t1/t2". In L4's document "start hole-plate Copy 1" (e20ed0eebb3f1ecaaa7a1625) and perhaps "Part 1 Drawing 1 (4)" are left: the drawing can't be told from the four that stay.
After a drag that may do nothing, never send Ctrl+Z blindly. A declined call: skip that one action, name it, carry on. Queue finished takes to land as they come.

## The lead's order of 12:16: L2 the two profiles on their side, then the second takes of all profiles (skasm builds on them for b12, due tonight 23:00); L4 core's second chamfer take (done), the pocket fillet, second takes of the chamfer block and core-segv (done), then psui's tolerance drag; then REQUESTS.md. End the turn at 180k; a running take is no reason to end it
- 1. SHELL-SETBACK-RIM and SHELL-WAVY-END-TIGHT answered to bool (two runs each; scripts c433/rimshell.js, wavy.js, reader rimrd.py; data live/bool/shell-setback-rim-1226, shell-wavy-end-1226).
- 2. core's three answered; Move face Rotate confirmed in the UI (09:08, final: OK only below 90 degrees either way). hm1226-pocket-fillets t1 (L4; c433/pocketui.py) looks at the two pocket fillets again. The four-edge corner: live refuses all, nothing to take.
- 3. REQUESTS.md: nothing open but the parked sheet-metal row 6572; the 51 rows never ticked were answered, now ticked.
- **REST: open again since 12:00 (12-26)**; at most one script every ~4 minutes, 650 ms between calls, stop at the first 429/503 and leave it until tomorrow. Nothing queued.
- REST tabs left in the scratch document: "live2 rim t1/t2", "live2 wavy t1/t2" (and one failed "live2 wavy t1"), "live2 stepcorner t2" (8b40d278b7b9a98caf746de5). New scripts on ps-head.js delete their own tab.

## On the lanes (12:50; l24 = /root/live2-scratch/l24, order in c420/L2.q and L4.q, running take in .q.now)
- **L2:** ptvert1 t2 (running), ptvert3 t1, then t2 of lprof mid21, lowrev, mir, neg, lieslow, lieshigh, lierev, liemir, lieneg, then ptvert t2, ptvert2 t2, par3g origin2, four, va..ve t1, six hm1226-re- t1 (old takes qa still sees differ; c433/rerec4.py), mcdrag t2, mcclick t2, np135 t1, the par3g t2s, the older list, ptvert3 t2.
- **L4:** notesel3 t2 (running), pocket-corner t1, projnext t2, hm1226-re-tx161-copy-paste and -tx199-font-pick t1, edgeback t2, edgetop t2, re-sketch-mirror-box-select, symdrag t1, linedrag t1, 13 re-takes, then t2 of orddrag2-4, raddrag2, datumdrag, pocket-corner t2.
- A `burst` drag needs `to` = the press target plus `dpx`; it doesn't know `rel_px` ("drag target not found"; that voided slowplane t1 once).
- New in the recorder (uip/run.mjs): burst drags take `glide: {from, n, step_ms, wait_ms}` (a timed way onto the press), `nopress`, `cast` (every frame kept in l24/cast).
- Waiters: `bash c430/wj.sh TAKE...` in the background (a session restart ends them, the lanes go on). A drawing step that reads state costs 16 s.
- Readers: `python3 c433/drwcmp.py NAME` (states of a pair, sketches and dialogs too), `c433/pairpx.py NAME` (their pictures), `c433/recmp.py OLDNAME` (hm1225-re-OLDNAME--t1 against the old recording on main), `c432/skcmp.py NAME` (a sketch pair), `c433/ebread.py tN` (reads hm1225-edgebox: change the name in it to edgebox2), c433/js/tiles.js (live's own list of constraint tiles, for a js step).
- **Starts with an assembly** (two-blocks, pin-block, config-blocks ...) open the ASSEMBLY unless the seed has `"studioOnly": true`. That voided three Tag takes.
- Two hovers less than 1 px apart don't count as new to live; without a tool Escape doesn't clear a selection, a click on empty does.

## In the land queue
Nothing queued; 22c61538's five commits are on main and cleaned. Committed on live2-cov, not queued yet: lprof low, mid19, high (t1 t2), chmerge-c t2; more lprof pairs go with it.

## Next, in this order (relay read to its end at 12:50; open requests: skasm 12:42, psui 12:35)
000. **FIRST: skasm 12:42 (relay line 4472, P1 for b12, due tonight 23:00): a tile's margin under a drawing tool.** Seed not written yet. One line (0,0)-(40,0), Show constraints off, L; walk over the line down to the place, rest 0.3 s and 2 s, read whether the tile is there and lit, click, second click 20 mm off, read, Escape, undo: on the tile, 2 and 4 px off its four edges; 4 px above it also with no tool, Circle, Corner rectangle. A level line's tiles sit 20 px below its middle, 20 px icons at 22 px pitch; tile boxes: js step c433/js/tiles.js, model seed c433/cornergly.py. Two takes, front of L2.
001. **skasm 12:10, the lone Point:** posted 12:23 and 12:28 (never a Vertical). NOT posted yet: hm1226-ptvert2 t1: none either with the Origin rested on first, planes shown, or a line's end. All those drags let go right after the last move (hold_ms is the release time, 60 ms was too early to rest). hm1226-ptvert3 t1 (0 to 1200 ms rest before the release, and a plain slow drag) decides whether the missing rest is the reason: say so to skasm. Reader c433/ptrd.py TAKE.
002. **psui 12:35 (relay line 4462): menus:** menukeys, menukeys-cam, menubehind, two short takes each, after skasm's. Seeds not written yet.
00. **Move face Offset (lead 09:17/09:25, core 09:09):** done, all posted (relay 10:03, table) and in behaviours.md: neighbours extend, a swallowed chamfer is gone, never small walls. hm1226-mfoff, -mfoff-cham, -mfslab (t1 each) queued to land 10:03 (028120bb6b), then clean.py. Left: faces and edges read directly by REST once it is open: c433/mfoffrest.js (V=plain, V=cham; about 14 calls each); core's part (core-segv-1226.x_t, qa: synthetic) needs its import too. Data for core-segv to live/core/moveface-slab-1226/.
00z. **core:** chamfer's first picked edge confirmed by t2 (posted). Pocket fillets: my UI takes pocket-fillets and pocket-order had picked the wrong edge (corrected 12:3x, dropped); REST stands: both at 15 mm OK 57841.9768 whatever the overflow box or order, 25 mm error. hm1226-pocket-corner t1 t2 (c433/pocketcor.py, L4) gives the UI's words; check b alone at 15 mm = 7041.4 mm3 first.
00y. **REST:** all posted (chamfer block, ids of the chamfer merges, pocket at 15 mm). core-segv part: imports empty over REST in three ways, closed. Nothing more is waiting for REST.
00a. **psui 09:28 / 09:37:** cylhold and cylholdup t1 posted (to the right: at once -6.344 degrees and 0.555 mm up, the same from 5 to 140 px; straight up: no turn, 0.0748 mm per px); second takes if psui builds on it. hm1226-asm42-seed58 t1 on L2 (reader c433/cylrd.py TAKE).
00c. c433/todelete.txt is empty again (the tab went at 12:13).
0. **The lost click:** done and landed but for dragcancel t2 (then land it and slowsel t1; holdclick's files go).
0c. **SKETCH-MIDDLE-BACK-EDGE (skasm; seeds c433/edgeback.py, edgetop.py, reader c433/ebackrd.py TAKE):** both t1 posted (near edge wins, hidden end points count, a disc's centre isn't offered); then both t2, append c433/beh-edgeback.md, land. **Note after its drag (psui 04:21):** note, balloon: not selected (posted 06:3x); geometric tolerance and a note without leader: c433/notesel2.py.
0e. **Text drags (psui 04:21):** notesel3 t1 posted (an unselected note or tolerance moves and stays unselected; a selected tolerance pulled by its symbol stays selected); two odd single cases need t2. Then land the notesel3 pair, clean notesel and notesel2.
0f. **skasm, L profile: settled, posted:** the LEFT one of two free uprights or level lines keeps its length (twelve profiles). A waiter compares the nine second takes; if they agree append c433/beh-lprof.md to behaviours.md, land the pairs (px2sk.py, put.py), write to skasm only if one differs.
0d. **Ordinate values (psui 23:57):** posted 05:24: 1:1, snaps level with the other value within 8 px (seed orddrag4, reader `c433/ordtx.py TAKE [away|undone]`); orddrag5 (half zoom): px of screen, posted 06:4x; beh-orddrag.md is ready. projnext, orddrag2 to 4, raddrag2: second takes, behaviours.md, land.
4. **slottiles2 t2 (skasm 21:55, answered from t1):** confirm the same tiles light, write the rule (relay 22:16) into behaviours.md, land the pair.
6. **sectend t1:** an end pulled 260 px out stopped 74 px outside the part: the limit; then t2, tell psui.
7. **The hm1225-re- takes:** recmp.py; where the new one agrees with the old, tell skasm "confirmed"; where not, queue --t2 and land the new pair.
8. **mcdrag (drafts c433/beh-mcdrag.md), mcclick, datumdrag, symdrag, linedrag:** read t1, queue t2. **ASM-TAKES-1223:** land the new pairs where the old one is wrong, say so in the ticket. centerdrag is dropped: its clicks fell in the dashes' gaps, and a centerline's grips are known (relay line 95).
9. **skasm:** named position lock settled and posted (nplock2, nplock3). Parallel: free lines: drawn first keeps; line 1 on the Origin: line 3 keeps (posted 11:28). L profile: low step goes with the top, high step stays (one take each).
- Offered, not asked for: core the words of FILLET-FACE-FOOT-LOOP case (b)'s error; skasm distances under 7.4 px inside an ellipse. bool, qa, design: nothing open.

## Answered since 21:50 (relay, behaviours.md; two takes alike each)
psui: section line and detail circle, section line's end pulled (both on main, cleaned), Projected view and its 22.5 degrees. skasm 20:05: the circle beside the slanted line's continuation is TANGENT (ours wrong), the rim 3 px above a level line isn't (ours right). core: Tag's words. Core's narrow-chamfer rims and psui's thin strip were answered at 17:12 and 17:15.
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

## Landing (older)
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
