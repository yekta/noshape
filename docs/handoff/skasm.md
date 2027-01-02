# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

## State 01-02 07:55 UTC

**The newer solver (b6ba1f6ef5) is on main and goes out with the 16:57 release** (the lead's decision 01-02). The way back, c8b5368a2b (skasm-oldsolver), is kept until 0.4.129 is published. Table of the documents that change: /root/skasm-scratch/solver-69d17ea937.md. Four stay open until live has answered: wave-washer-2 and lora-enclosure-ribs-3 (compare the sizes with live, then the feature that fails goes to core with a small example), extension-spring-2 and -3's Plane 1 (if live keeps the plane when its face is split in two: P1).

**First, in the land queue before 12:30 UTC:** the user's box bugs 8 and B10, agent/skasm-boxsk (worktree skasm-pair: a line of 0 mm keeps its direction; a rectangle on a moved corner; an offset spline's copy; tests). 518 sketch tests passed. Waits for the comparison with main over the 943 changed and 261 saved sizes (spark, unit skasm-boxcmp, p0/boxcmp.txt; then p0/o943/cmp943.py nend.jsonl nboxa.jsonl, and the -saved pair). Only documents with a line of 0 mm or a perpendicular rectangle on a moved corner may change; every other one is explained first.

**Then, one land each:**
1. B8, 8da6e70b4e (branch skasm-box, worktree skasm-remove): ids of what is drawn on a face. Its test passes without the cure: b8dbg.txt (ymini2) says which size loses names; change the test. Also settle kernel_robustness::a_round_past_a_low_wall… there. B9 (a sized line that flips) waits for live's O1 to O7, B11 is fine.
2. The next release's solver, agent/skasm-all e36621f2a1 (slotpick, slotshift, skasm-next: hook, quad diagonal, bent sheet, offset arcs, plate, free line end, rail, sides that swap): the same comparison first; apart from genesis-5, -8 and hooks of that kind nothing may move. 30 of 801 live recordings settle elsewhere.
3. qa's slot tickets agent/skasm-slotpick da91b1c318 (pick.txt, ymini), then skasm-slotshift-split 99ae592154.
4. IMPORT-WHOLE-SKETCH-STORED-AS-REGIONS (branch skasm-wholesketch fa13f650a1, ret.txt on ymini2): a list of every affected document before and after at three sizes for the lead; tell qa before a file is swapped. After it SKETCH-PICKED-WHOLE-MISSES-LATER-REGIONS (branch skasm-pickwhole 812cf042f2, pw.txt).
5. DOC-MOVED-EARLIER-RELINK (P2), agent/skasm-relink e77928d4b5 (rel2.txt, ymini).
6. SPEED-ASM-OPEN A, agent/skasm-mface 24a69a8f9e: the exact offset before OCCT's, and the names beside fillets a Move face makes again (mf5.txt, ymini). Tell bool.
7. The tile stack, skasm-stack-fixed 8aff477734.
8. The take player, agent/skasm-rest 75c581653d: two takes left on vibe2 (hm1225-spllevel, hm1218-vperp2). Then tick SKETCH-FIRST-LINE-WAKES-EDGE-NEW-LOOK and SKETCH-LINE-PERPENDICULAR-AFTER-CHECKBOX, tell qa the sha (agent/qa-cutlist stacks on it), psui and the lead.

**Waiting for live (REQUESTS.md):** U10 to U16, O1 to O7, K to N, L, Y, Z, T4b.

**Worktrees:** at most three here at a time; six exist until their landings (pair, relink, remove, slotpick, slotshift, tickets): no new ones.

**The sketch crate alone is built here** (/root/tmp/skasm/neck/b.sh: 4 GB, -j2, nice 19, two test threads; stop under 8 GB free). Everything else on the Macs, spark and vibe2.

**Logs:** /root/tmp/skasm/NAME.txt, last line "RC n" (0 also when tests fail: read the results). Units skasm-NAME.

**Parked:** a variable's width on an unsized closed path, SKETCH-HORIZONTAL-FOLDS-OUTLINE, the sheet metal tickets. SHELL tickets are bool's.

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
