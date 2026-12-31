# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

## State 12-31 06:55

On main for 0.4.125: the same value gives the same sketch every run; a slotted path's end (58ac6a2b36); the offset stack (a0a798b1ce); hole table rows (c81955d70b). For 0.4.126: the line2 stack landed 05:26 (9e568b7aba), its tickets are ticked.

**0. Slot cure for main: queued as 0ae069d7** (agent/skasm-gapmain, worktree skasm-slotgap). Caps that can't cross are left whole, so the loop with fixed lengths takes 8 and 6 mm (live refuses 8: its failure, the lead 12-31) and keeps its inner wall; the U with a 12 mm gap is a full plate (the lead; live makes two loose arcs). Sketch tests 89 + 461 pass. The release has its own one, 8721e6e7f8 (agent/skasm-slotgap); its scene tests wait for spark (gapscene.txt): tell the lead and qa.
- **Takes with a held move and a release, and scripted double-clicks, don't compare between a player before and after line2.**

**1. SKETCH-LINE-PERPENDICULAR-AFTER-CHECKBOX: the replay runner, not the app.** agent/skasm-showcons (6c9f409cd7, small worktree): the runner starts our app with the box as live's take had it. Ten runs of the ticket's take wait for a quiet moment here (showcons.txt), then it lands.

**2. The stack for 0.4.126: agent/skasm-stack-1231** (full worktree skasm-arccol): arctan (arccentre2 s47), turn (the two P1s, Parallel by the lines' middles), five of kept2 (the player picks a plane, a Dimension's arc to a line's end, a line's end not woken, a plane tied to a point, real double-clicks), the slot cure, the runner's fix, origtie. Its sketch tests pass here (stackloc.txt: 462; among them the turn-over sweep, 1280 edits, none turned over). Sketch, scene, studio, clippy and 1103 takes (stack1) are queued on ymini2 (stack.txt, unit skasm-stack), then main's fourth part (base4.txt); takes with no result from main are judged against live. Not pushed yet: the loop test also checks where live cuts the caps (capsloc.txt).
- kept2 alone was green (05:33: sketch 89 + 458, scene 784, ui 1565, clippy); its first and third part of the takes: none worse than main. The second and fourth run with the stack.

**3. SKETCH-PLUMB-WITH-ORIGIN-TURNS-LINE** is in the stack too (agent/skasm-origtie alone). 140 takes: none worse than without it, par2, 2a, 2b, 3a, 3b and 8a now match live. Its test's limit was tighter than the recording's rounding: 0.4 um now; it passes only once the stack's check says so.

**4. Not committed yet, their tests run after stackloc (owed.txt):** SKETCH-SLOT-TOUCHING-CAPS-DRIFT (worktree skasm-loop), the offset rule in worktree skasm-twice.

**5. agent/skasm-opsplace** (worktree skasm-ops, one commit on main): OPS-SKETCH-EDIT-FROM-STORED-PLACE with its test; waits on ymini (opsplace.txt). The parity translator's documents still to run before it lands. For after 0.4.126.

Logs: /root/tmp/skasm/{showcons,stackloc,owed,capsloc,stack,base4,gapscene,opsplace}.txt, last line "RC n" (0 also when tests fail: read the results).

**After the release:** a fresh Infento ticket and one for each difference left (Transform 15, Sketch 28 and 10's frame, Fillet 5 and 12, Draft 1, Extrudes 45, 50 to 52, 97), on vibe2.

**Asked of live2:** the upright arc slot upside down (shape 9; a quarter turned, 8, stays, so there is no rule yet); second takes of arcscusp, closedstay, beadslot2, tilerows, and SKETCH-UNSOLVABLE-LINE-STRETCHED's four cases.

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
