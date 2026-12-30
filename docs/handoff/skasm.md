# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

## State 12-30 23:20

On main for 0.4.125: the same value gives the same sketch every run; a slotted path's end (three tickets, last commit 58ac6a2b36).

**1. The offset stack** is on main, a0a798b1ce (33 commits, 23:12); its tickets are ticked. No recording is known to have got worse with it. (Corrected 23:20: the replay I had called main's was agent/skasm-planekept's, base 9b98649263 plus its five commits, which main never had.) Still wrong, cured only on planekept: planeedge2 t1/t2 s88 (029d30142f), linetwice t1 s45 (d4df1f1a90), feel-hook t1/t2 s240 (8a7153f14c, the app, SKETCH-DIM-CURVE-OWN-POINT), edgecoin t1/t2 s213 and edgemid2 t1/t2 s495 (8e2c7bd676, the player). ofstrim39 s63 is core's SKETCH-OFFSET-SPLINE-CORNER-RUNS-ON.
- To remove by exact name: the skasm-ppat worktree and its Mac copies; its target on ymini is the target of every check below, so that one last.

**2. Hole table rows** (HOLE-TABLE-ROWS-LOW): green, queued 22:37 as e665f19f (worktree skasm-holes). Once landed: tick it and DEPTH-2021-SKETCH-DRAWING.

**3. agent/skasm-line** = stack5 and thirteen commits (agent/skasm-line2 has one more, a point dragged past three close ones), to land as one: spline value, double-click, plumb with the rightmost, slot of lines cut to its outside, closed path's radii, caps that just touch, arc's end on the Origin's column, clockwise arc's width end, overlapping tiles, the outline's line on the Origin placed first (WILD-VALUES), a tile on a value, a negative offset of a counter-clockwise arc, the player's double-click.
- The slot cut's own test fails without the caps commit (the loop at 6 mm), so the two land together, in that order.
- Checks, each in its own worktree at the commit before the reordering (the same code at the end): arc rules green (arc4); ymini one after the other: skasm-wilda, -valt, -caps, -ofsn; ymini2: skasm-wildb green (all 880 takes: 548 of 880 as live to the end; the 485 was of 650 takes on agent/skasm-planekept, neither main nor the same list. On the 578 takes I could pair by name: 482 there, 477 here, the nine takes above lost and four gained. Against the offset stack at f9b2fd801e: nothing lost), then skasm-pts (the three points, every take with a drag). Logs /root/tmp/skasm/NAME.txt.
- Then: rebase, the sketch, scene and part-studio-ui tests and the slot takes on the result, land.sh. Clippy of scene, model-core and model hasn't run yet: land.sh's does.
- feel-flange s216 is not cured by the overlapping tiles: skasm-ofsn ends with a probe of the tiles under that click. SKETCH-SLOT-END-TILE-ORDER stays open until it's read.

**Live2's answers:** the hooks show no rule; Parallel on two lines is in SKETCH-PARALLEL-WHICH-TURNS (the click order doesn't matter; drawn first, flatter or lower isn't settled): no code before hm1230-sk-par3a, -par3b are read.

**Next stack, after skasm-line (the lead, 12-30):** agent/skasm-planekept's five commits, which hold agent/skasm-arm and agent/skasm-desk: 8e2c7bd676, 8a7153f14c, d4df1f1a90, b4e7ab1dae, 029d30142f. One replay of the sketch takes for all, against a build of real main, its commit written here. Before b4e7ab1dae lands: show that the player still fails a take whose double-click doesn't open the value; then tell qa that results before and after it don't compare for takes with that step. SKETCH-UNSOLVABLE-LINE-STRETCHED waits for live2's four cases, nothing coded.

**After the release:** a fresh Infento ticket and one for each difference left (Transform 15, Sketch 28 and 10's frame, Fillet 5 and 12, Draft 1, Extrudes 45, 50 to 52, 97), on vibe2.

**Asked of live2:** the slot's end; quarter arcs' second takes (SKETCH-LINE-ON-FROM-ARC-LEVEL: the first show no rule); more shapes of a line, arc, line slot; second takes of arcscusp, closedstay, beadslot2, tilerows.

**spark:** one ticket with a new app for qa's 44 recordings, br3, br4, br6 and the spline pair.

**Parked:** a variable's width on an unsized closed path, SKETCH-HORIZONTAL-FOLDS-OUTLINE, the sheet metal tickets. SHELL tickets are bool's. SKETCH-OFFSET-CURVES is core's.

## Orders in force (the lead)
- One ticket per Mac; my builds run on the Macs; what is private only on vibe2 (one heavy run at a time there). Never wait in a loop for ymini2.
- While a ticket waits: the next open skasm ticket that needs no machine. A ticket for each difference before code; each fix's test must fail without the fix; one commit per fix.
- Reports only for a landing or a failure, five lines at most. Turns end at 170 to 180k with "compact me".

## Sorted, not tickets
- sk39-polygon-count-*: a polygon's count changed on its label moves live's centre by 0.131 mm (44 to 6) and 0.037 (44 to 8), the corner radius kept; ours keeps the centre. Rule not found, not fitted.
- om400-circle-on-line: live makes no circle with its centre on a line's midpoint (one take): its own failure. te150g-p2 s21: a line started 6 px from the Origin, level with it, is VERTICAL with it in live, HORIZONTAL here (one take).
- rim590, sk36, sketch-fully-defined and other old takes probably differ only in when the recorder read the state (a guess): br2 decides.

## Settled, don't go through it again
- ASM-MATE-DRAG-433, Cylindrical: psui's (psui-cyl). rev-* and slider-* are fine. ue470-depth-25 s153: psui's.
- asm-insert-spline-part-ok s4: a loose box round spline faces: leave it. MODELS-1222-SHEET-METAL: hem-jog and loft-basic left, both rare.
- FS-DEFAULT-PLANES-ARE-SHEETS, FS-CHANGED-FACE-OLD-QUERY: low value. ERR-SM-BEND-WORDS: parked with the split piece names.
- LOFT-WIRE-3-PROFILES-SHAPE = LOFT-MID-KNOT (core, parked): with live's knot our face is exact; the knot's rule is not known.
- hm1227 arccentre5/7: coded, fe66947560.

- **INFENTO-MORE-ERRORS, state 00:30** (scripts in /root/tmp/skasm/inf4: chg.py STUDIO prints where a part's difference changes, rgn.py STUDIO N a feature's queries; the rebuilt documents f0, i74 and
  i1d.noshape are there and in vibe2 ~/tmp/skasm/i74, r25.py N prints a feature's regions):
  - f0eedd: Loft 1 and 2, Fillet 3 and Fillet 2 are core's. Chamfer 2 is the version rule above: check in skasm-cv's run.
  - 74d3d6: L-joint's Fillet 2 is core's. Extrude 24, Extrude 32 and Fillet 10: judge after skasm-cv's run.
  - 1dc32b: 334 features differ (343 before b13's fix). The first of them is Extrude 10, the spline's side above, and much hangs on it: judge the rest after skasm-cw. Large wheel tyre's box differs from
    Boolean 2 on (live's is 2.8 mm larger round, volume and faces equal): most likely live's loose box, not looked at.

## Clean up (mine; look first, exact names)
- vibe2 ~/agents/skasm-pr/{clip700 (private), p57, slotui}; ~/agents/skasm-occt57 (ask bool first). ymini2 agents/skasm-dev. ymini ~/noshape-host/skasm-keep/dbg. Here /root/tmp/skasm, /root/keep/skasm-clip. Never /root/skasm-scratch/shellcorpus.
- Branches after the landings: agent/skasm-land4, -land4-bak, -land5, -land6-old, -land6-pre, -land6-pre2, -land6-main1229, -land6-0737, -land6-0830, -after3-0745, -after3-0907, -after3-pre, -closed2-pre, -closed2-wip, -dragbefore, -probe-level, -cs; agent/skasm-second once second2's commits are on main.

## How to run
- Crate tests: rb.sh from the worktree with NOSHAPE_RB_HOST=yminiX NOSHAPE_RB_ONLY=1. The tree is copied when rb.sh starts, not when its turn comes.
- Long runs: `systemd-run --unit=skasm-NAME --collect -E HOME=/root -E PATH="$PATH" -E NOSHAPE_RB_ONLY=1 -E NOSHAPE_RB_HOST=yminiX --working-directory=<worktree>`; logs also in ~/noshape-host/skasm-keep on the Mac.
- Takes: takes.tmp.sh and takes.tmp.lst in skasm-perp (642 takes, tools/ui-parity/play.py with the part-studio-ui test binary). /root/tmp/skasm/pc.py prints a take's clicks and constraints.
- Older notes: docs/handoff/archive/skasm.md.
