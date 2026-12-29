# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

## State 12-29 09:28

**1. The bundle for 0.4.123: agent/skasm-land6, 1fb26cf7f2** (46 commits, worktree skasm-next), QUEUED 12-29 09:22. Tested on ymini2 before (CLI, sketch, scene, part-studio-ui, clippy, 41 slot replays); ops and the model tests on an earlier base, the queue runs them again (lead agreed).
When it has landed:
- Tick its tickets, only those in the bundle and not in the stack (SKETCH-DIM-CURVE-OWN-POINT, SECOND-LENGTH-AFTER-ENTER, FS-DEFAULT-PLANES-ARE-SHEETS, TILE-ROW, CHAMFER-END*, SLOT-TILES, PLANES-KEY, TEXT-LETTER-HOVER-WHOLE: look each one up).
- One line to qa: slots saved askew move their sides on opening on purpose; judge paths by the file.
- Delete the skasm-land6 copies (agents/skasm-next) on both Macs and the worktree, after looking inside for what the stack needs. Trim worktree skasm-perp of the recordings (tests/, 2.1 GB).
- spark: one ticket with a new app for qa's 44 recordings, br3, br4, br6 and the spline pair.

**2. The stack: agent/skasm-after3** (worktree skasm-perp, 23 commits on 1fb26cf7f2, top 8c4e265a82). Running: unit skasm-st5 on ymini2, output /root/tmp/skasm/st5.txt, ends with STDONE: sketch, scene, all crates, 642 takes against the 05:59 run, clippy, then each fix taken out alone: every listed test must FAIL. The two top commits were first compiled there.
- Then rebase on main. core's offset chain (34f452e195) gives one conflict, crates/sketch/src/solver.rs near line 1906: keep core's `let Some(c) = self.constraint(cid).filter(|c| !c.holds_chain()) else { return opts };` and put the two `if let` blocks (closed_slot_options, slot_corner_options) after it. Run the sketch and part-studio-ui tests and the slot replays again on the result (lead's 02:01 rule).
- **The open slot path rule (147affa46e, second from top)** lands only when live2's slotbreak1, 3 and 5 t2 agree with t1. If the rest is green first: take it out, land the rest, then the rule alone (lead 09:24).
- Before land.sh: no `*.tmp.*` files and no `dbg.py.tmp` in the worktree. Run land.sh as a systemd unit (its cold clippy check takes over 10 min).

**3. Infento 1dc32b's parity again** (sd.tmp.sh, ymini, one ticket per Mac; ends with SDDONE), compared with /root/tmp/skasm/inf4/asm-infento-subs-1dc32b.*.diff.log.

**4. SKETCH-POINT-PLUMB-WITH-CORNER: no code before live2 says so (lead).** scene's `woken_point` most likely does the rule already when the pointer lit the corner; plumbcorner2 t1 and t2 match. First play plumbcorner5, 6 and 7 in the next Mac ticket. What differs is planeedge s18 (a corner no way comes near): asked live2 09:29.

**5. Waiting for live2:** slotbreak1/3/5 t2, closedstay t2, beadslot2 t2, slotwide2, slotpin2, tilerows t2, plumbcorner7 t2 and 8, dropfan (SKETCH-DROP-BESIDE-CIRCLE-TOP).

**6. Parked:** ses-arcprofile s170 and s185, a variable's width on an unsized closed path, SKETCH-UNSOLVABLE-LINE-STRETCHED, the sheet metal tickets. SHELL tickets are bool's. SKETCH-OFFSET-CURVES is core's.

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
