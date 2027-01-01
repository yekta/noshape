# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

## State 01-01 19:10

**On main today:** the tabs moved together (9a2883c56c), a1a4e72221, f4f3bdc5ae, the saved plate and the unsolvable line (7b53e52d), a free arc pulled by its rim (ec3da0b1), 13 tickets (9d08d98076).

**In the land queue:** the sketch cure 3080010f10 (worktree skasm-relink, branch skasm-cureland) and the tick 5 mm case d5f9735d5c (skasm-pair, branch skasm-tick). Landed: the sha to qa, tick SKETCH-TICK-UNCHANGED-STORES-SHOWN-SHAPE and SKETCH-RECTANGLE-SIDE-LEFT-MOVES.

**Ready, not queued:**
1. agent/skasm-gear edc8e9319e (cf-spur-gear-1: a free line through a moving point keeps its far end). live2 measures at 20:45 or 00:20: keeps the end → queue at once; moves it → drop, tell the lead. Not in by about 23:00 → the release goes without.
2. agent/skasm-items on top of it: DECISIONS SKETCH-DIAGONAL-LEADS and SKETCH-BENT-SHEET-FOLLOWS, one commit each. Only after the 04:57 release is cut.

**In checks (logs /root/tmp/skasm/NAME.txt):**
1. P1 tab moved alone, part 2: agent/skasm-tabref 9a0225c3e5, guide.txt (ymini). Landed: tick DOC-MOVE-TAB-ALONE-LOSES-REFERENCES and ASM-EXTERNAL-PART-WITHOUT-ITS-SOURCES, run the user's case in all three ways (/root/tmp/skasm/usercase/run.py), tell the lead.
2. The tile stack: f4bc46de95 (worktree skasm-slotshift), stack.txt (ymini). Its first land (010bd98f) failed on two real tests, both cured. Closes SKETCH-OFFSET-SPLINE-PAIR-SHOWN, SKETCH-SLOT-END-TILE-ORDER; SKETCH-VALUE-DOUBLE-CLICK-DOESNT-OPEN once qa has counted.
3. qa's slot tickets and five more: agent/skasm-slotpick a071da50ff + a fixup of one test, sp6.txt (ymini); then takes and the player's replays old against new.
4. The take player: agent/skasm-rest 75c581653d, more4.txt (vibe2). With its landing: tick SKETCH-FIRST-LINE-WAKES-EDGE-NEW-LOOK and SKETCH-LINE-PERPENDICULAR-AFTER-CHECKBOX (not ASM-INSERT-TWO-CLICKS-ONE-INSTANCE), tell lead, qa (the new sha) and psui.
5. SPEED-ASM-OPEN B: skasm-remove, remove3.txt (ymini2).
6. P2 DOC-MOVED-EARLIER-RELINK: agent/skasm-relink, tested; rebase and land after part 2.
7. The slot's width rule and the free line end: agent/skasm-slotshift, WIP on slotpick; two commits, after slotpick.

**Next:** the narrow body (SKETCH cure's follow-up: live2's points 2, 2.3, 3 and narrow as tests), IMPORT-WHOLE-SKETCH-STORED-AS-REGIONS, the impeller's spline end (branch skasm-splineend), the tickets of section "skasm 01-01" in docs/TICKETS.md.

**Worktrees (the lead, 01-01): at most three here at a time**; six exist until their landings (pair, relink, remove, slotpick, slotshift, tickets): no new ones. Recordings: `git show origin/main:tests/ui-parity/live/NAME.json`. `git sparse-checkout disable` before landing.

**The sketch crate alone is built here** under the lead's limits (/root/tmp/skasm/neck/b.sh: 4 GB, -j2, nice 19); everything else on the Macs and vibe2.

**SPEED-ASM-OPEN, split with core (12-31):** core has the fillets and the inside-out check after each feature (agent core-ofil8 928560347e: regen/mod.rs near 721, rust_boolean.cpp, noshape_occt.hpp, ffi.rs, shape.rs; don't touch these). core's branches also change offset.cpp and features.cpp: whoever lands second runs the other's Move face and Offset tests after the rebase.
- A, agent/skasm-mface (224948dd45, no worktree now; what stands in its way: the ticket's 01-01 13:35 note; probe of the names and Transform 1: /root/tmp/skasm/mf3.sh, at the end of relink's ticket, result ymini ~/noshape-host/skasm-keep/mfab2/mf3.txt): the moved faces' own offset before OCCT's (`NOSHAPE_OFFSET_OCCT` = OCCT's way). Before landing: `a_moved_faces_records_are_all_generated` must fail without the conversion, names equal, P0 IMPELLER-MOVE-FACE-2-REF, c2-impeller-loft, c2-sm-hem-plus Transform 1; kernel_robustness, sheetmetal_std, qa_regressions, oracle_p1; tell bool.
- B, agent/skasm-remove: fillets removed once for both tries, and several bodies' ahead. `a_fillet_is_removed_once_for_both_tries` must fail without the memory. Expected: 404ddb Move face 2 35.9 to about 14 s, 57725f Move face 1 10.5 to about 5 s.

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
