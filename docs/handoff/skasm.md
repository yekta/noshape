# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

## State 12-30 15:10

On main, in 0.4.124: the rectangle in the wrong place (396ca767be), the short dimensions' arrowheads (be14bdd407).

**The same value gives the same sketch every run** (agent/skasm-order, cf630c97, queued alone 15:03 for 0.4.125). Once it is on main: ask qa to repeat the 22 of 152 value sets that changed from run to run with a build that has it; what still changes is my next case. Tick SKETCH-ANSWER-CHANGES-BETWEEN-RUNS, remove ymini skasm-keep/ordspeed.

**A slot's end thrown to the opposite side, before the offset stack's smaller parts (lead 15:03):** agent/skasm-slotend (worktree skasm-order, on main, lands alone). Two causes:
1. SKETCH-SLOT-END-GRABS-SIDE: the hover takes the point whose disc lies on top, not the nearest. Fixed in sketch_hover_pick, with a test.
2. A slot's corner dragged across its arc's circle takes the arc's end to the opposite side (slot_drag.rs only knew the path's end and the cap's centre). Drafted, with a test (slot_chains.rs, a_slots_corner_dragged...).
Live's six drags don't tell which point it takes: its end goes straight towards the pointer whichever it is. Asked of live2 (REQUESTS.md 15:04): clicks at three zooms, and drags of a side's end. Checks: unit skasm-stk7b on ymini2 runs grab2.tmp.sh (the two units' scripts are swapped: output in /root/tmp/skasm/stk7b.txt).

**The offset stack, for 0.4.125:** agent/skasm-stack3 (worktree skasm-ppat), e5f7cd29f4, 29 commits on agent/skasm-order. Checks: skasm-stk7a on ymini (tests, clippy, ten tests without their fix; /root/tmp/skasm/stk7a.txt), the 838 takes on ymini2 (unit skasm-grab2, output /root/tmp/skasm/grab2.txt), then stk7c.tmp.sh (part-studio-ui). Compare with tk5/worse.py stk7 stk6 (515 matched). With graphics 298 of 307 were the same, 4 better, the 2 worse are the slot's end above.
- Known exceptions among the takes: feel-hook s240, edgecoin s213, edgemid2 s495, planeedge2 s88, linetwice s45, ofstrim39 s63.
- Land, tick with tick3.py, then remove ymini2 agents/skasm-next, -arclevel, -ppat by exact name.

**Only on the lead's word:** agent/skasm-arm (SKETCH-DIM-CURVE-OWN-POINT, PLAYER-PLANE-UNDO), agent/skasm-desk, agent/skasm-planekept, SKETCH-SECOND-LINE-VERTICAL-TWICE, SKETCH-UNSOLVABLE-LINE-STRETCHED.

**After the release:** a fresh Infento ticket and one for each difference left (Transform 15, Sketch 28 and 10's frame, Fillet 5 and 12, Draft 1, Extrudes 45, 50 to 52, 97), on vibe2.

**Asked of live2:** the slot's end; quarter arcs' second takes (SKETCH-LINE-ON-FROM-ARC-LEVEL: the first show no rule); more shapes of a line, arc, line slot; second takes of arcscusp, closedstay, beadslot2, tilerows.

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
