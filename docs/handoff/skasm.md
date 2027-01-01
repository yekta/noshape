# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

## State 01-01 12:01

**On main:** P1 DOC-MOVE-TABS-BREAK-REFERENCES (part 1), 9a2883c56c. Part 2 (agent/skasm-tabref) is in its check; the user's file is tried again once both are on main.

**In checks:**
1. P1 DOC-MOVE-TAB-ALONE-LOSES-REFERENCES (part 2): worktree skasm-tabref, fc32558fbe, three commits on part 1 (an external part's own sources; tabs moved alone and pasted; a studio's imports beside it). Rechecked first in tg2.txt (ymini; one test corrected). Due on main by 02:00 UTC 01-02, both parts go into the 04:57 release. Before it's reported done: the user's case on a main with both parts, `python3 -I /root/tmp/skasm/usercase/run.py <cli> both|studio|features`, each after closing and reopening. Then P2 DOC-MOVED-EARLIER-RELINK (agent/skasm-relink 9a79a131c3, on part 2, relink.txt): sets the links of tabs moved earlier, only where it is certainly the same tab; a tab moved alone isn't covered.
2. ASM-TANGENT-HALF-ROUND, pins tilted 150°: agent/skasm-tangent-tilt dccfe1ae02; second half of tg2.txt, then land. live2's three other tilted starts fit the rule and are tests now. Half round pins, and the ends of a Revolve or Sweep, stay open.
3. qa's slot tickets and five more: agent/skasm-slotpick a071da50ff, nine commits on 55f875d551, one per fix: a slot on a whole circle; curves picked in any order; an upright side typed shorter; slots made together on one width; a slot too narrow for its cap; a spline's point beside its copy; the Point tool beside a crossed edge; an angle's extension lines (SKETCH-ANGLE-UNDER-60-EXTENSION); the player's whole pixels. The sketch tests are green (481); sp3.txt (ymini, last) runs scene, player, 117 takes and each test without its fix. Then rebase, test again, land. SKETCH-SLOT-ARCS-NARROWED-MOVES-PATH stays open (within 1.1 mm of live).
4. P3 SKETCH-SLOT-SAVED-PLATE-LOST-6-TO-20 and SKETCH-UNSOLVABLE-LINE-STRETCHED: worktree skasm-plate, plate2.txt (ymini2). Once hm1229-sk-refusals is on main, the 11-08 take sketch-constraint-refusals goes.
5. The tile stack: worktree skasm-pair, 0d986459a3, five commits together; pairland.txt (ymini2, after plate2). It replaces 968e6fb290. 17 takes better than main, one worse: hm1223-feel-flange t1 s224 (live's own t2 and t3 go the other way and match now).
6. The take player: agent/skasm-rest 75c581653d. 38 of 49 takes compared, 11 better, none worse; the other 11 in more4.txt (vibe2). With its landing: tick SKETCH-FIRST-LINE-WAKES-EDGE-NEW-LOOK and SKETCH-LINE-PERPENDICULAR-AFTER-CHECKBOX (not ASM-INSERT-TWO-CLICKS-ONE-INSTANCE), tell the lead that New is free, qa that runs from before and after don't compare in Dark and Light, and the new sha (agent/qa-cutlist stacks on it), psui that it is in.
7. SKETCH-ARC-PROFILE-DRAG-LATER-STEPS s185: agent/skasm-rimarc 7a64e00216, rimr.txt (ymini, after 2), 114 takes against stackf and stackr.
8. SPEED-ASM-OPEN after these, see below.

Each lands at once when green, no bundling.

On main: the offset value's delete (e631b893b1), slotpx (9af7427027, 58a3a00284), skasm-loop (1c804d1603) with all of kept2, line2 (9e568b7aba), the slot cure (855771c87f), 1f3a983553 (tools only), textbox (18f35d7c34), SKETCH-LINE-ON-FROM-ARC-LEVEL. Left of the line tickets: SKETCH-LINE-FROM-TANGENT-ARC-END (P3, no rule found).

**Small worktrees:** `git sparse-checkout disable` before landing from one.

**agent/skasm-rest (P1, SKETCH-LINE-PERPENDICULAR-AFTER-CHECKBOX):** the player's fault, see the ticket: 44 of 44 right in Dark and Light with the mapped resting pixels.

**SPEED-ASM-OPEN, split with core (12-31):** core has the fillets and the inside-out check after each feature (agent core-ofil8 928560347e: regen/mod.rs near 721, rust_boolean.cpp, noshape_occt.hpp, ffi.rs, shape.rs; don't touch these). core's branches also change offset.cpp and features.cpp: whoever lands second runs the other's Move face and Offset tests after the rebase.
- A, agent/skasm-mface: the moved faces' own offset before OCCT's (`NOSHAPE_OFFSET_OCCT` = OCCT's way). Before landing: `a_moved_faces_records_are_all_generated` must fail without the conversion, names equal, P0 IMPELLER-MOVE-FACE-2-REF, c2-impeller-loft, c2-sm-hem-plus Transform 1; kernel_robustness, sheetmetal_std, qa_regressions, oracle_p1; tell bool.
- B, agent/skasm-remove: fillets removed once for both tries, and several bodies' ahead. `a_fillet_is_removed_once_for_both_tries` must fail without the memory. Expected: 404ddb Move face 2 35.9 to about 14 s, 57725f Move face 1 10.5 to about 5 s.

**base10 (12:22, skasm-runner's player on main):** ofsorigloop t1 s56, ofssplline t1 t2 s53 = the spline pair (agent/skasm-pair); slotvar t1 s142 = SKETCH-SLOT-CLOSED-WIDTH-VALUE-PLACE; slotbreak1 t2 s105 0.011 mm in x, not analysed.

**After these:** a fresh Infento ticket and one for each difference left (Transform 15, Sketch 28 and 10's frame, Fillet 5 and 12, Draft 1, Extrudes 45, 50 to 52, 97).

**The Macs' shared target folders keep stale builds** of `vendor/` too (px6's ui: "leave" missing, from gpui-base of 12-29): a script there compares the checksums of `crates` and `vendor` each run and touches what changed (libcheck.tmp.sh). A "without" check must take the rule out everywhere it stands, and be seen to fail.

Takes with a held move and a release, and scripted double-clicks, don't compare between a player before and after line2 and skasm-runner.

Logs: /root/tmp/skasm/NAME.txt, last line "RC n" (0 also when tests fail: read the results). Units skasm-NAME.

**Asked of live2:** a second take of hm1231-sk-ofsstile2, second takes of arcscusp, closedstay, beadslot2 and tilerows. SKETCH-UNSOLVABLE-LINE-STRETCHED's four cases came on 01-01 (live stretches nothing): the same four are a green scene test in agent/skasm-plate.

**spark:** one ticket with a new app for qa's 44 recordings, br3, br4, br6 and the spline pair.

**Parked:** a variable's width on an unsized closed path, SKETCH-HORIZONTAL-FOLDS-OUTLINE, the sheet metal tickets. SHELL tickets are bool's. SKETCH-OFFSET-CURVES is core's.

## Orders in force (the lead)
- One ticket per Mac; my builds run on the Macs; what is private only on vibe2 (one heavy run at a time there). Never wait in a loop for ymini2.
- While a ticket waits: the next open skasm ticket that needs no machine. A ticket for each difference before code; each fix's test must fail without the fix; one commit per fix.
- Reports only for a decision, a blocker, or finished and queued work, five lines at most. Claude Code compacts by itself (no context limit since 01-01).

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
