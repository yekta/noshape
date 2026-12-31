# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

## State 12-31 02:24

On main for 0.4.125: the same value gives the same sketch every run; a slotted path's end (58ac6a2b36); the offset stack (a0a798b1ce); hole table rows (c81955d70b). Their tickets are ticked.

**1. agent/skasm-line2** (worktree skasm-arccol, 16 commits, tip 411e7be302), first to land for 0.4.126. Its replay of 627 takes: nothing worse. Three fixes from its checks are in the worktree, not committed: caps that just touch (caps_just_touching), a test's step taken out (offset_chains), a dropped point's level only with its own arc's other end. ymini skasm-tip2 runs all its tests with them, and each new test without its rule; the sketch tests also run here (skasm-fixloc). When green: fold them into 2f5e583a3c, 06cf66d8ce and 5182dc1918, replay the slot takes, rebase, land from a full tree.
- **Takes with a held move and a release, and scripted double-clicks, don't compare between a player before and after it:** tell qa when it lands.
- The four slot misses need no branch of their own: their code is in 7eccc2678c, already replayed with this stack, or on main. Only the caps fix (s105) is still being tested; if it fails it goes to its own branch and line2 lands without it. slotloopgap s49 matches to its end; slotloopsized s76 and slothooksized s76 are right with it (they then stop at s105, the caps fix above, and at s91, HOOK-NARROWED, no rule); slotlowfirst s77 is the two arcs' slot already on main and tested in both pick orders, but its takes stop earlier, at s60, which is kept2's.

**2. agent/skasm-turn** (worktree skasm-turn, 80ed850413): the two P1s, SKETCH-DISTANCE-SIGN-CHANGE-TURNS-OVER and SKETCH-WIDTH-CHANGE-TURNS-OVER. Its tests pass, and none of 120 values turns over in our copy of qa's sweep. On top of it Parallel by the lines' middles (067b6d1b61), its tests queued on ymini2 (skasm-turnpar). Then its replays, in parts of at most 40 minutes.

**3. agent/skasm-kept2** (worktree skasm-kept2): the player picks a plane, a Dimension's arc to a line's end, a line's end not woken (now also tested with arcs, slotlowfirst s60), a plane tied to a point, the player really double-clicks. Then rebase on line2, kept2.tmp.sh on a Mac, 1,015 takes against main's.

**4. agent/skasm-arctan** (worktree skasm-par, 843b22e708, one commit on main, needs none of the others): qa's arccentre2 t2 s47. A line on from a Centre point quarter's end is TANGENT at the arc's right and at its bottom drawn counter-clockwise; s143 stays level; 14 of 14 recorded cases fit. ymini2 skasm-arctan runs its tests, then 79 takes with and without it.
- Arcs held TANGENT at their other end have no rule: SKETCH-LINE-FROM-TANGENT-ARC-END.

**Worktree skasm-holes:** already gone, with its branch and its copies on ymini, ymini2, vibe2 and spark; vibex9 doesn't answer, so that one wasn't looked at.

**After the release:** a fresh Infento ticket and one for each difference left (Transform 15, Sketch 28 and 10's frame, Fillet 5 and 12, Draft 1, Extrudes 45, 50 to 52, 97), on vibe2.

**Asked of live2:** more shapes of a line, arc, line slot; second takes of arcscusp, closedstay, beadslot2, tilerows, and SKETCH-UNSOLVABLE-LINE-STRETCHED's four cases.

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
