# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

## State 12-31 06:10

On main for 0.4.125: the same value gives the same sketch every run; a slotted path's end (58ac6a2b36); the offset stack (a0a798b1ce); hole table rows (c81955d70b). For 0.4.126: the line2 stack landed 05:26 (9e568b7aba), its tickets are ticked.

**0. agent/skasm-slotgap** (8721e6e7f8 on v0.4.125, for the release only; main has line2's own rule): a chain of lines keeps its inner wall where the gap is narrower than the slot. The overlap rule of ad31e0fbc9 stays for two tangent arcs. Same shapes and constraints as 0.4.124 on 5973 of 6000 chains by chance, the other 27 are tangent two-arc chains. The scene tests wait for spark (gapscene.txt).
- To check on main: the lead's rule for a slot is the outside plus every hole that is really left (the loop has one, the U with a 12 mm gap has none: a full plate; live's two loose arcs there are its failure). In live's two-arc recordings the middle is filled.
- **Takes with a held move and a release, and scripted double-clicks, don't compare between a player before and after line2.**

**2. agent/skasm-arctan** (worktree skasm-par, c28e8f9797, one commit on main, needs none of the others): qa's arccentre2 t2 s47. All tests pass; 79 takes: six more match than on main (arccentre, 2 and 4, both takes), none worse. Clippy's 4 errors in
the new test are fixed; clippy and the sketch tests are green again (12-31 03:43). Lands after line2, so that line2's checks stay valid.
- No rule, nothing coded (tickets say what is ruled out and which take would settle it): SKETCH-LINE-FROM-TANGENT-ARC-END with SKETCH-LINE-ON-FROM-ARC-LEVEL, LINE-END-ONTO-ELLIPSE-SPOT.

**3. agent/skasm-turn** (worktree skasm-turn, 9ff053533d, on line2): the two P1s, SKETCH-DISTANCE-SIGN-CHANGE-TURNS-OVER and SKETCH-WIDTH-CHANGE-TURNS-OVER, and Parallel by the lines' middles. Tests pass, 0 of 120 values turn over in our copy of qa's sweep. Still to compare with line2's new takes (tip9). Whole check green on ymini2 (12-31 03:3x: sketch 89 + 458, scene 782 + 12): 665 takes, 253 match, none worse than line2's; hm1226-tie-paron and hm1230-sk-threeptsm, both takes, now agree with live to the end.

**4. agent/skasm-kept2** (worktree skasm-kept2, c99430204f, on turn): the player picks a plane, a Dimension's arc to a line's end, a line's end not woken (its arc test is not committed yet: fold it into 232d62ab69 once run), a plane tied to a point, the player really double-clicks. Waits on ymini behind tip2: skasm-kept2chk; on ymini2 behind turn3: 1,015 takes in three parts, each with main's program too (rep1 to base3; results kept2n1-3 and mainc5-1-3).

**5. agent/skasm-origtie** (worktree skasm-origtie, one commit on turn): SKETCH-PLUMB-WITH-ORIGIN-TURNS-LINE. Its check (skasm-orig, log orig.txt: scene tests with and without the rule, clippy, 140 takes against turn's) waits on ymini2 behind base3.

**6. agent/skasm-opsplace** (worktree skasm-ops, one commit on main): OPS-SKETCH-EDIT-FROM-STORED-PLACE with its test, not run yet; waits on ymini behind kept2chk (skasm-ops). The parity translator's documents still to run before it lands. For after 0.4.126.

Logs: /root/tmp/skasm/{tip2,turn3,kept2chk,rep1..base3,opsplace}.txt, last line "RC n" (0 also when tests fail: read the results).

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
