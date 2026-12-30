# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

## State 12-30 05:44

On main: the user's P0 (a sketch open while a variable changes), reference dimensions after reopening, an angle's label beside its corner, sizes typed beside a slot.

**Order from the lead:** second angle, slot path and offset label go to the queue as soon as each is green, by 13:00 UTC for 0.4.124; the rest is for 0.4.125. Queue when green without asking; ask only when something that is right on main would get worse. Runs on the Macs, one after the other (units skasm-NAME, logs /root/tmp/skasm/NAME.txt, each ends NAMEDONE):

| Branch (agent/skasm-…) | What | Check | Then |
|---|---|---|---|
| oppangle, 8e9be4caac | SKETCH-SECOND-ANGLE-DRIVES | ymini2: opp3 | lands alone, first; core's offset cases green |
| ofslabel, not committed | SKETCH-OFFSET-LABEL-LEAVES-GAP | ymini2: ofl2 | commit, queue |
| ofsradius, not committed, old base | radius of an offset chain's arc | ymini2: ofr | commit, rebase, replay sk-ofstwice, slotbreak1 to 3 |
| slotends, not committed, on arcsize | SKETCH-SLOT-ENDS-OVERLAP | ymini2: ends | after arcsize |
| dropmoved, not committed, on slotrule | SLOT-SIZED-ARC-DRAG-UNSOLVED: a dragged end isn't tied to a curve the drag brought along | ymini2: drm | after slotrule |
| arclevel, not committed | a line on from an arc's level end | ymini: arl | commit, replay arclevel, arcs, arcprofile, ofschain, hooksnap |
| slotrule, b5611c5cea | SKETCH-SLOT-FREE-PATH-MOVES, -CLOSED-PATH | ymini: sr5 (recheck; green on the older base) | queue |
| refusal, not committed | SKETCH-REFUSAL-MESSAGE-STAYS | ymini: ref | commit, queue |
| arcsize, d87e2becf4, on an older slotrule | sizes beside a sized arc and a free arc | ymini: acs | rebase after slotrule |
| rim, not committed | SKETCH-ARC-PROFILE-DRAG, the rim | ymini: rim | scene, part-studio-ui, replays of ses-arcprofile and arcrim |
| player, a9f5bad9eb, on slotrule | the take player plays the scripted drags (slotpin2, slotwide2) | ymini: ply | after slotrule |

Not compiled before their run: rim, slotends, player, dropmoved.

**Small worktrees:** tools/tiers/small-worktree.sh (commit e883e3c241 on agent/skasm-tickets) lands once a full part-studio-ui run in a small tree is green (sr5, ref or arl).

**Only on the lead's word:** agent/skasm-arm (SKETCH-DIM-CURVE-OWN-POINT, PLAYER-PLANE-UNDO), agent/skasm-desk, SKETCH-SECOND-LINE-VERTICAL-TWICE, SKETCH-UNSOLVABLE-LINE-STRETCHED.

**After the release:** a fresh Infento ticket and one for each difference left (Transform 15, Sketch 28 and 10's frame, Fillet 5 and 12, Draft 1, Extrudes 45, 50 to 52, 97), on vibe2.

**Known leftovers:** slotbreak3 s72, slotorder s198 and slotbreak2 t2 s170 (arcsize should fix them), slotbreak5 s246 and s260 (P3 SKETCH-SLOT-UPRIGHT-ARC-LINE-SHIFTS), slot steps at 11 and 12 mm (P3). sk-slotlevel (a free level path stays) agrees with the slot path rule by reading; sr5 replays it.

**Asked of live2:** slot picks swapped, a nearly closed path of lines, a hook ending at its own middle; second takes of arcscusp, closedstay, beadslot2, tilerows. cs-deviation: no code before the REST poles of 12-30.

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
