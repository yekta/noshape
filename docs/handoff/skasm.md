# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

## State 12-31 09:50

On main: skasm-loop (1c804d1603, 09:11), all of kept2 with it (nothing of kept2 is left to land), line2 (9e568b7aba), the slot cure (855771c87f). For 0.4.126.

**Turn-overs:** 0 of 160 rectangles over 1,760 places (0.4.125: 82 of 160). The sweep: vibe2 ~/agents/skasm-keep/trsweep/trsweep.py (two distances to the origin and a width by variables, drawn 4 ways, on every side; width, sign, both signs and back changed). About a minute per build: `LD_LIBRARY_PATH=/opt/occt/lib NS=$PWD/cli-new python3 trsweep.py $PWD/b`.

Takes with a held move and a release, and scripted double-clicks, don't compare between a player before and after line2.

**1. SKETCH-LINE-PERPENDICULAR-AFTER-CHECKBOX:** never seen here at 1920x1080; qa's plays were at 2200x1200. showq.sh plays it on vibe2 as qa did, with the old runner and the fixed one. showcons3.txt does the same here once the load is under 14. Ticked only if the old runner misses and the fixed one doesn't.

**2. agent/skasm-opsplace** (worktree skasm-ops): OPS-SKETCH-EDIT-FROM-STORED-PLACE and SKETCH-EXPRESSION-TEXT-BOX-JUMPS; ops3.txt on ymini. The first waits for the parity translator's documents and for after 0.4.126; the second is a fault of the app too and can go on its own.

**3. Two small fixes, each in its own worktree, not committed yet:** agent/skasm-sign (a distance typed negative shows its minus; sign.txt on ymini after ops3, takes "sign1") and agent/skasm-slotpx (the pick at a slotted path's end measured from the pixel's middle; a line crossed by a tool's first move wakes nothing unless the pointer stood on it; slotpx.txt on ymini2, takes "px1"). Commit when green, rebase, land.

**4. Takes of older fixes on main's app** (base7.txt, load under 14): slotvar t1, wildq t1 t2, ofsorigloop t1, ofssplline t1 t2. They match: tick SKETCH-SLOT-CLOSED-WIDTH-VARIABLE, SKETCH-WILD-VALUES-UNSOLVED, SKETCH-OFFSET-VALUE-ON-SPLINE-PICKED-FIRST (all three fixes are on main).

**4b. agent/skasm-runner** (worktree skasm-runner, 509d1a1afb): run.py opens a value live's own script double-clicked (some 320 steps of the slot and Offset takes; until now ours left it shut and the take stopped there, slotvar t1 s142). base10.txt plays five of them in main's app; if they get past those steps, land it.

**4c. The lead's list while machines are busy:** 1 (tool start), 2 (arc level), 5's first (two clicks) are done; 3 (restarted line) is in agent/skasm-slotpx; 4 SPEED-ASM-OPEN: split sent to core, Move face is mine, feat.txt on ymini has the times; ASM-MATE-DRAG-433 waits for base9.txt.

**5. Scene tests on spark** (gapscene.txt): waiting behind design's job; the lead and qa want to hear.

Logs: /root/tmp/skasm/NAME.txt, last line "RC n" (0 also when tests fail: read the results). Units skasm-NAME.

**After the release:** a fresh Infento ticket and one for each difference left (Transform 15, Sketch 28 and 10's frame, Fillet 5 and 12, Draft 1, Extrudes 45, 50 to 52, 97), on vibe2.

**Asked of live2:** second takes of arcscusp, closedstay, beadslot2, tilerows, and SKETCH-UNSOLVABLE-LINE-STRETCHED's four cases.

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

- 12-31, from the stack's 1103 takes. THREE-LINES-PARALLEL (parked): hm1226-par3g-*, hm1225-par3-free, -picks; in par3g vc2, vd, ve VERTICAL on two ends or on an end and the Origin says the same.
- Live's own, its takes differ or it failed: ibjoin-3 t3 s163, sktools-fillet s286 to s292 (a second arc on the first), chainarc t3, feel-tilted s97, dim-behindvar t2 s51, behinddrag t1 s149 to s153. Recorder too early: arcrim s34.
- One take only, no rule: slotends4 s21 and slotstays s63 (an arc 0.5 px off a half circle), sk-diarefuse s105 (another item picked 7.7 px beside a circle's centre), spline-chord s278, tc586 s77, te151-split-arc-plain s21, tilerows t2 s271 (0.04 mm), tie-perpon s53 (which line turns), ofsb-farlast t1 s46.
- No difference: chmerge-c s29, bk471-* s30 (only the note on ties differs, the states match). lineorder-g s59: 0.04 mm, DRAG-HUNDREDTHS.
- Live's own: slowcreep (its two takes disagree on whether the point stays selected after a slow drag), slotdrag s124 (it slotted one of the two arcs clicked; its retake slotdrag2 matches ours).
- arcsgap2 s189: ours' arc ends 2 px off the click's direction, one take, cause unknown. planeedge s18: SKETCH-POINT-PLUMB-WITH-CORNER. arcsgap s299: SKETCH-ARC-END-LEVEL-WITH-POINT-UNDER-IT.
- Not analysed: slotends s70, slotends2 s53 (recordings not in live/). The ofs* ones are core's.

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
