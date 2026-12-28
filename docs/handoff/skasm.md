# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-28 00:33 UTC. Read docs/DECISIONS.md first; history (all states until 12-27 22:46) is in docs/handoff/archive/skasm.md.

## Orders in force (the lead, 12-28 00:06 and 00:24)
- For the 05:00 cut nothing more that touches the sketch solver or FeatureScript is queued. The hem, the dropped points and the pedal's chamfer are one branch and one Mac ticket.
- spark takes builds again for 12 minutes from about 01:15, then after qa (03:20). Both Macs are qa's until 04:00. vibe2 starts no new checks until bool's gate is through (well before 01:30).
- qa plays the midpoint and arc takes on v0.4.120: tick from its results. Never wait for a go-ahead; reports only for a landing or a failure. Turns end at 180k.

## In the land queue
- **74f9093e** the two dialog fixes, worktree skasm-next, agent/skasm-ui1 (don't switch the branch before it is through), for the next release. Then tick EXPLODE-TRIAD-DRAG and
  drw431-dim-frame-edge in DEPTH-0750-SKETCH-DRAWING; sha to the lead, one line to qa. Red: first job.
- **Landed:** 0b624969 as 69eb6c3fe8, in v0.4.120. Tick only what qa's takes show: SKETCH-DROP-LEVEL-NEEDS-REST, -TANGENT-TILE-ON-LINE, -MIDDLE-BACK-EDGE, -MIDPOINT-SNAP-8PX,
  -POINT-ONTO-CIRCLE-TOP, -ARC-CENTRE-DRAG, -SPLIT-PERPENDICULAR-AGAIN, -TEXT-END-WIDTH, MEASURE-ARCS-MIN-MAX, CONSTRAINED-SURFACE-NORMAL-EDGE; play only what qa doesn't cover.

## agent/skasm-after, worktree skasm-perp: queued after the 05:00 cut, once everything is green
Committed: 5fa6a30dd3 a second length is driven (SKETCH-SECOND-LENGTH-AFTER-ENTER); f05c1c2f12 the trim's Coincident tile (SKETCH-TRIM-CLICK-BY-TILE); f1b4802c48 a dropped point rests 65 ms;
d866148486 the failed hem in red (ERR-SM-HEM-LONG, P0); 9b70f8fa8b addAuxiliaryEntities.
Not committed (patch of an older state: /root/tmp/skasm/perp-0010.patch):
1. The pedal's Chamfer 3: `left_face` (detail.rs) reads a wall two extrudes share as either's; test an_older_chamfer_reads_its_edge_on_a_wall_two_extrudes_share. One commit once the test
   and the 40 chamfer cells pass. Live: 24 faces, 66 edges, 87,057.04 mm3; Fillet 3 80/182, 86,652.962. Result to core (relay file) and the lead.
2. SKETCH-ARC-PROFILE-DRAG: an arc Equal to a dimensioned one counts as dimensioned in `drag_weights` (solver.rs), untested. In the solver test the rim's drag is right with every
   constraint of the take; the bottom's throws the top 100 mm off with Equal fillets and 200 mm with a Vertical mirror axis. The take player's refused rim drag is not explained.

## Running (each has a systemd unit here and a waiter wt.sh UNIT FILE REGEX)
- **skasm-spk2** (spark, first in the build queue the lead set aside): the chamfer tests and, in the same build, both drag probes (zz_chamfer_probe, they fail on purpose to be
  printed); read ~/agents/skasm-perp/p2.log there. **skasm-gap2** (spark, starts when that queue is given back): a debug CLI, then ped.py and pedver.py (gap2.txt).
  spark's copy of the worktree holds probe sources (solver.rs, kernel_robustness.rs, cli/tests/zz_pedal.rs): sync it before any other run there.
- **skasm-whole** (ymini2, whole.txt, behind qa): model, custom, sketch and scene tests, the slow set, clippy, 3,738 takes, UI crate; its three changed files updated 00:27. Update them
  again if the solver changes before it starts.

## Waiting for live2
hm1227-offset-reach-start and -fine (SKETCH-OFFSET-DISTANCE-FROM-CLICK: a second click within about 7 to 9 px of the curve makes no copy; change nothing until read), another tool
chosen while a frame line's dimension is unfinished, SKETCH-UNSOLVABLE-LINE-STRETCHED's second take, the OK click in dr454's seeds, setErrorEntities.

## Settled, don't go through it again
- ASM-MATE-DRAG-433, Cylindrical: psui's (psui-cyl). rev-* and slider-* are fine. ue470-depth-25 s153: psui's.
- asm-insert-spline-part-ok s4: a loose box round spline faces: leave it. MODELS-1222-SHEET-METAL: hem-jog and loft-basic left, both rare.
- FS-DEFAULT-PLANES-ARE-SHEETS, FS-CHANGED-FACE-OLD-QUERY: low value. ERR-SM-BEND-WORDS: parked with the split piece names.
- LOFT-WIRE-3-PROFILES-SHAPE = LOFT-MID-KNOT (core, parked): with live's knot our face is exact; the knot's rule is not known.
- hm1227 arccentre5/7: 0.13 to 0.37 mm left where the drop also catches the Origin's level.

- **INFENTO-MORE-ERRORS, state 00:30** (scripts in /root/tmp/skasm/inf4: chg.py STUDIO prints where a part's difference changes, rgn.py STUDIO N a feature's queries; the rebuilt documents f0, i74 and
  i1d.noshape are there and in vibe2 ~/tmp/skasm/i74, r25.py N prints a feature's regions):
  - f0eedd: Loft 1 and 2, Fillet 3 and Fillet 2 are core's. Chamfer 2 is the version rule above: check in skasm-cv's run.
  - 74d3d6: L-joint's Fillet 2 is core's. Extrude 24, Extrude 32 and Fillet 10: judge after skasm-cv's run.
  - 1dc32b: 334 features differ (343 before b13's fix). The first of them is Extrude 10, the spline's side above, and much hangs on it: judge the rest after skasm-cw. Large wheel tyre's box differs from
    Boolean 2 on (live's is 2.8 mm larger round, volume and faces equal): most likely live's loose box, not looked at.

## Next
1. The runs above, their commits, the queue after the cut, the ticks.
2. Then the next open ticket of docs/TICKETS.md marked (skasm), P1 first, daily work first.

## Clean up (mine; look first, exact names)
- ymini2 skasm-keep: pmain and sa9 (until st1 is compared), ui8, arcc, arcc-out, diag1.txt, probe1.txt, diag2.txt, st1; agents/skasm-perp's target once its branch lands.
- ymini skasm-keep: sa8, drw431, fse; {pk,inf,sci,endl,mqw} are SPEED-ASM-OPEN's; agents/skasm-next once its branch lands.

## How to run

- Crate tests: rb.sh from the worktree with NOSHAPE_RB_HOST=<host> NOSHAPE_RB_ONLY=1 (without ONLY it falls back to vibe2). One waiting ticket per Mac.
- Takes: vibe2 ~/tmp/skasm/p9.sh PROGRAM SRC LIST OUT PARTS, nice 19, 8 at once, 4 while a land check runs. Lists: /root/tmp/skasm/b12f/y25.lst (2,003), y26.lst (667).
  Here: rsync the results to /root/tmp/skasm/<dir>, bash cmpv.sh <dir>, python3 cv.py OLD NEW (baselines v9, v24n, e9 = main + edgecoin).
- The player needs NOSHAPE_PART=i/n (0-based). Older notes: docs/handoff/archive/skasm.md.
