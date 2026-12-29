# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

## State 12-29 21:20

**1. P0, the user's clip: a sketch open while a variable changes** (SKETCH-OPEN-VARIABLE-LEFT-BEHIND): agent/skasm-dimbehind, 28f127ce26, alone. Five of its seven tests fail without the fix; sketch, part-studio-ui (1591) and clippy green, no recorded take changed. In land.sh since 21:11 (unit skasm-land, /root/tmp/skasm/land.txt). On main: the sha and one release-note sentence to the lead, one line to qa; wanted by 02:30 UTC for the 04:57 release.

**2. An angle's label beside its corner** (SKETCH-ANGLE-LABEL-BESIDE-CORNER): agent/skasm-anglelabel, one commit, tests queued on ymini (unit skasm-lab, lab.txt, ends LABDONE). Lands alone, after the P0.

**3. agent/skasm-level** is on main (423e5ca99f).

**4. agent/skasm-arm** (worktree skasm-next, 2825a6f547): a dimension's click on a curve's own point (SKETCH-DIM-CURVE-OWN-POINT) and the take player's plane picked in the open Sketch dialog (PLAYER-PLANE-UNDO). Last check: unit skasm-fin on ymini2 (fin.txt, FINDONE). Green: rebase on main after the P0, test again, queue.

**5. agent/skasm-desk** (worktree skasm-desk, b7aaff7388 on arm): test not run yet (unit skasm-desk waits for skasm-fin; desk.txt). Lands after arm.

**6. Infento 1dc32b:** unit skasm-infento on ymini with arm's program (infento.txt, INFDONE). Judge what is left, a ticket for each difference before code.

**7. agent/skasm-slotrule** (4b712605a3, the open slot path rule) lands alone: slotbreak1 and 3 t2 agree with t1; slotbreak5 t2 to come.

**8. Next on the P0's subject:** two arcs meeting at a cusp (SKETCH-ARCS-AT-A-CUSP-REACH: compare with live), the angle's extension under 60 degrees, drag and box selection in the clip. psui's parked/psui-varsketch touches the same files: whoever is green first lands, the other rebases.

**9. Waiting:** live2: slotbreak5 t2, closedstay t2, beadslot2 t2, slotwide2, slotpin2, arcrim, overd4, tilerows t2, dropgrid, slotside, behindside, behinddrag; cs-deviation (no code before the REST poles of 12-30); qa: plumbcorner2 s102 on vibe2 (no trace before its result).

**10. spark:** one ticket with a new app for qa's 44 recordings, br3, br4, br6 and the spline pair.

**11. Parked:** ses-arcprofile s170 and s185, a variable's width on an unsized closed path, SKETCH-UNSOLVABLE-LINE-STRETCHED, SKETCH-HORIZONTAL-FOLDS-OUTLINE, the sheet metal tickets. SHELL tickets are bool's. SKETCH-OFFSET-CURVES is core's.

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
