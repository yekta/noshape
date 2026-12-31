# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

## State 12-31 11:50

On main, for 0.4.126: skasm-loop (1c804d1603) with all of kept2, line2 (9e568b7aba), the slot cure (855771c87f).

**The slot cure's 59 tests that didn't run on the Mac:** scene tests outside `sketch_mode`, left out by my name filter; none is a GPU or recording test. All 786 scene tests passed since (slotpx2.txt).

**Turn-overs:** 0 of 160 rectangles over 1,760 places (0.4.125: 82 of 160). The sweep: vibe2 ~/agents/skasm-keep/trsweep/trsweep.py.

**For 0.4.126 when green and queued by 15:00 UTC, else the next release** (the cut doesn't wait):
1. agent/skasm-sign (SKETCH-DISTANCE-SHOWN-SIGN): sign.txt on ymini, takes "sign1".
2. agent/skasm-slotpx, two commits (SKETCH-SLOT-WIDTH-READOUT-SHORT; SKETCH-LINE-PARALLEL-TO-ONE-UNDER-A-VALUE): slotpx2.txt green (scene, ui, takes px1: 85 of 132 match, none worse, better: slotbreak5 t1 t2, ofsd3all t1, ofsorder t1 t2, slotloopsized t1 t2), rebased, its ui test repaired; slotpx4.txt on ymini2 (takes px5) is what is left. Then rebase, sketch and ui tests again, land. slotpx4 (rebased): the ui test fails without the fix, clippy clean, px5 none worse; slotpx5.txt repeats only the scene and ui totals.
3. agent/skasm-textbox (SKETCH-EXPRESSION-TEXT-BOX-JUMPS): textbox.txt on ymini after sign.

**agent/skasm-rest (P1, SKETCH-LINE-PERPENDICULAR-AFTER-CHECKBOX):** the player's fault, see the ticket. rest.txt on ymini2; rest/log.txt (vibe2, ~/agents/skasm-keep/showq/rest) plays 22 takes in Dark with the old and the new resting pixels, none may be worse. Then land, tell the lead and qa: Dark and Light plays from before don't compare with later ones. 12-31: rebased, rest2.txt on ymini2 checks it again; the 15 plays left on vibe2 (more2.sh, log2.txt) wait until bool's gate file ~/tmp/bool/g1225/trim/hold-cs is gone.

**SPEED-ASM-OPEN, Move face: agent/skasm-mface**, see the ticket. mface.txt on ymini after textbox: kernel tests, the scissor lift's studios both ways (`NOSHAPE_OFFSET_OCCT` = OCCT's way), model tests. Before landing: `a_moved_faces_records_are_all_generated` must fail without the records' rule; P0 IMPELLER-MOVE-FACE-2-REF, c2-impeller-loft, c2-sm-hem-plus Transform 1. Core has the fillets. Then agent/skasm-remove (remove.txt, same Mac): fillet removals kept for Move face's second try and run at once for several bodies; 3 tests.
**SPEED-ASM-OPEN, split with core (12-31):** core has the fillets and the inside-out check after each feature (agent core-ofil8 928560347e: regen/mod.rs near 721, rust_boolean.cpp, noshape_occt.hpp, ffi.rs, shape.rs; don't touch these). core's branches also change offset.cpp and features.cpp: whoever lands second runs the other's Move face and Offset tests after the rebase.

**After agent/skasm-rest on ymini2:** agent/skasm-pair (SKETCH-OFFSET-SPLINE-PAIR-SHOWN, pair.txt; then replay ofsorigloop and ofssplline t1 t2), then agent/skasm-follow (SKETCH-LINE-PARALLEL-TO-A-FOLLOWING-LINE, follow.txt; its first commit is a copy of skasm-slotpx's scene change: rebase it away once that is on main). On top of skasm-follow: SKETCH-DROP-LEVEL-STOOD-NEAR (`DropRest`), checked by the same follow.txt.

**After the release:** agent/skasm-opsplace (ops ef0b733392, OPS-SKETCH-EDIT-FROM-STORED-PLACE; ops3.txt green); a fresh Infento ticket and one for each difference left (Transform 15, Sketch 28 and 10's frame, Fillet 5 and 12, Draft 1, Extrudes 45, 50 to 52, 97), on vibe2.

**Plays on this machine, load under 14:** base7 (wildq t2, ofsorigloop t1, ofssplline t1 t2), base8 (behinddrag), base9 (ASM-MATE-DRAG-433, ASM-INSERT-TWO-CLICKS-ONE-INSTANCE), base10 (agent/skasm-runner 509d1a1afb: run.py opens a value live's own script double-clicked; it lands when its five takes play on). Matching ones tick SKETCH-SLOT-CLOSED-WIDTH-VARIABLE and SKETCH-OFFSET-VALUE-ON-SPLINE-PICKED-FIRST. wildq s129 (both takes): a new length on the base line moves the free upright with the corner in live (0.28 mm), ours keeps it. Not SKETCH-WILD-VALUES-UNSOLVED's fix (only the base has a new size there, so its rule isn't reached). New or changed, or with or without sizes of its own: asked of live2 (REQUESTS 12-31 10:36). base9: nine of nine match; ASM-MATE-DRAG-433 ticked.

Takes with a held move and a release, and scripted double-clicks, don't compare between a player before and after line2.

Logs: /root/tmp/skasm/NAME.txt, last line "RC n" (0 also when tests fail: read the results). Units skasm-NAME.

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
