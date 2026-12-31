# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

## State 12-31 19:19

**Landing for 0.4.127** (the lead 19:09: 0.4.126 is on its own branch, land now; queue each as soon as it's green; only from worktrees on main):
1. P1 SKETCH-OFFSET-VALUE-DELETED-MOVES-CURVES: 6481fab1 in vibe2's queue. When it lands: tick, one line to qa.
2. The stack in worktree skasm-closedv (six commits on main: closed slot's width, two level-line ones, the free upright, the small rounding's radius, sketch ops from the shown place). Its check goes on ymini ahead of Move face: ~/noshape-host/skasm-keep/stack.txt, "STACKTESTS", then 1106 takes "STACKDONE" (compare with round1.txt on ymini2 and closedv1.txt there). 76cdd264ff is on main already (18f35d7c34).
3. P1 SKETCH-VARIABLE-CHANGE-FOLDS-FREE-PART: worktree skasm-freepart, one commit on top of that stack (constructive.rs `flung`). Its check goes on ymini2 ahead of the tile stack's: skasm-keep/fold.txt: qa's 30 groups twice ("GROUPSDONE": none folded, no difference), "FOLDTESTS", takes "FOLDDONE". Green: remove `*.tmp*`, push, land from skasm-freepart (it holds the stack), tick, tell qa.
4. The tile stack: agent/skasm-pair (464e86f858 and uncommitted fixes: a double-click on a tile leaves it unselected, as live), all commits together, it replaces 968e6fb290 on main. pairq.txt ("PAIRQDONE") is the quick check, then the full one.
5. SKETCH-OFFSET-VALUE-GOES-WITH-ITS-CURVE (81b24978f9 and more, not committed), -NEW-VALUE-ON-ITS-LINE and -TRIMMED-SPLINE-AND-ARC in skasm-ofsdel; traces run here (dbgloc.sh, dbgloc.txt).
6. agent/skasm-rest is psui's now (12-31 20:55): it reads rest2's plays on vibe2, lands the branch and ticks both tickets.
7. Move face A: mface2.txt ("MFACE2DONE", after the stack on ymini) names the first Move face that differs in b58244, 9cbb0e, 2d82a0 and fed22d.

On main: slotpx (9af7427027, 58a3a00284), skasm-loop (1c804d1603) with all of kept2, line2 (9e568b7aba), the slot cure (855771c87f), 1f3a983553 (tools only), textbox (18f35d7c34).

**In vibe2's queue:** 6481fab1 (item 1). sign is on main (92654456da), ticked, its worktree and Mac copy removed.

**Small worktrees:** `git sparse-checkout disable` before landing from one.

**SKETCH-FIRST-LINE-WAKES-EDGE-NEW-LOOK (P1):** the player's fault, the same as the checkbox P1: see the ticket. agent/skasm-rest fixes both; New as the default waits for it. Plays: /root/tmp/skasm/edge (six.sh, the six starts and the whole recording, with and without the mapping).

**After those on ymini2:** follow (follow.txt: SKETCH-LINE-PARALLEL-TO-A-FOLLOWING-LINE, SKETCH-DROP-LEVEL-STOOD-NEAR; its first commit copies slotpx, rebase it away), rest2 (green), pair (pair3.txt, four commits, the spline's tile and: SKETCH-OFFSET-SPLINE-PAIR-SHOWN, SKETCH-SLOT-END-TILE-ORDER and SKETCH-LINE-FROM-EDGE-VERTICAL; play hm1218-bracket, -vperp, -vperp2, us172-line-snap, us201-mirror-the-used too, /root/tmp/skasm/fev/play.sh here; then replay ofsorigloop and ofssplline t1 t2, and hm1223-feel-flange t1 in the app, Classic).
**After those on ymini:** remove (remove.txt), closedv (closedv.txt, agent/skasm-closedv, SKETCH-SLOT-CLOSED-WIDTH-VARIABLE: a half circle with a Vertical between its ends; 103 slot takes without (closedv0) and with (closedv1), none may be worse, slotvar t1 must match past s176).
**Last on ymini2:** agent/skasm-filletr (two commits: SKETCH-FREE-UPRIGHT-COMES-ALONG 51609b3a55 and SKETCH-ROUNDING-RADIUS-UNSOLVED on top, 2ba5bd74f7: the line sized to the fixed corner now stays, the other turns, as hm1231-sk-roundsmall2; all sketch tests green), round1.txt ("ROUNDDONE"): 1084 takes with (takes/round1) and without (takes/round0), none may be worse, and the public hanger's sketch snap-v2 ("new" and "old" lines). Its sketch tests and clippy also run here (roundall.txt, load under 14, target /root/target-skasm-upright). Part-studio-ui's full tests are still to run. Lands after 0.4.126; both commits together, agent/skasm-upright is then done.

**agent/skasm-rest (P1, SKETCH-LINE-PERPENDICULAR-AFTER-CHECKBOX):** the player's fault, see the ticket: 44 of 44 right in Dark and Light with the mapped resting pixels. Left: 15 of 22 comparison takes on vibe2 (`~/bin/slot bash ~/agents/skasm-keep/showq/rest/more2.sh`), once bool's ~/tmp/bool/g1225/trim/hold-cs is gone and no gate waits; none may be worse. Then land, tick, tell the lead and qa (Dark and Light runs from before and after don't compare).

**SPEED-ASM-OPEN, split with core (12-31):** core has the fillets and the inside-out check after each feature (agent core-ofil8 928560347e: regen/mod.rs near 721, rust_boolean.cpp, noshape_occt.hpp, ffi.rs, shape.rs; don't touch these). core's branches also change offset.cpp and features.cpp: whoever lands second runs the other's Move face and Offset tests after the rebase.
- A, agent/skasm-mface: the moved faces' own offset before OCCT's (`NOSHAPE_OFFSET_OCCT` = OCCT's way). Before landing: `a_moved_faces_records_are_all_generated` must fail without the conversion, names equal, P0 IMPELLER-MOVE-FACE-2-REF, c2-impeller-loft, c2-sm-hem-plus Transform 1; kernel_robustness, sheetmetal_std, qa_regressions, oracle_p1; tell bool.
- B, agent/skasm-remove: fillets removed once for both tries, and several bodies' ahead. `a_fillet_is_removed_once_for_both_tries` must fail without the memory. Expected: 404ddb Move face 2 35.9 to about 14 s, 57725f Move face 1 10.5 to about 5 s.

**base10 (12:22, skasm-runner's player on main):** ofsorigloop t1 s56, ofssplline t1 t2 s53 = the spline pair (agent/skasm-pair); slotvar t1 s142 = SKETCH-SLOT-CLOSED-WIDTH-VALUE-PLACE; slotbreak1 t2 s105 0.011 mm in x, not analysed.

**After the release:** agent/skasm-opsplace (ops ef0b733392, OPS-SKETCH-EDIT-FROM-STORED-PLACE; ops3.txt green); a fresh Infento ticket and one for each difference left (Transform 15, Sketch 28 and 10's frame, Fillet 5 and 12, Draft 1, Extrudes 45, 50 to 52, 97).

**The Macs' shared target folders keep stale builds** of `vendor/` too (px6's ui: "leave" missing, from gpui-base of 12-29): a script there compares the checksums of `crates` and `vendor` each run and touches what changed (libcheck.tmp.sh). A "without" check must take the rule out everywhere it stands, and be seen to fail.

Takes with a held move and a release, and scripted double-clicks, don't compare between a player before and after line2 and skasm-runner.

Logs: /root/tmp/skasm/NAME.txt, last line "RC n" (0 also when tests fail: read the results). Units skasm-NAME.

**Asked of live2:** a second take of hm1231-sk-ofsstile2, second takes of arcscusp, closedstay, beadslot2, tilerows, and SKETCH-UNSOLVABLE-LINE-STRETCHED's four cases.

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
- One spot each, no rule: slotends4 s21, slotmix s230 and slotstays s63 (a third click 0.5 px off the half circle gives no Midpoint in live; the mirrored pixels beside the same chords do, 40 others too), sk-diarefuse s105 (another item picked 7.7 px beside a circle's centre), spline-chord s278, tc586 s77, te151-split-arc-plain s21, tilerows t2 s271 (0.04 mm), tie-perpon s53 (which line turns), ofsb-farlast t1 s46.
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
