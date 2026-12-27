# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-27 23:56 UTC. Read docs/DECISIONS.md first; history (all states until 12-27 22:46) is in docs/handoff/archive/skasm.md.

## Orders in force (the lead, 12-27 evening)
- For the 05:00 cut nothing more that touches the sketch solver or FeatureScript is queued: collect it in the branch for after the cut.
- 0b624969 red: fix and queue it again only if that takes a few minutes, otherwise next release. New checks on vibe2 stop from about 00:15 to about 02:00 (bool's gate).
- One ticket per Mac, at most 40 minutes. Never wait for a go-ahead: take the next ticket. Reports only for a landing or a failure.

## In the land queue (don't switch or commit on either branch before it is through)
- **0b624969** midpoint and arcs, 15 commits, worktree skasm-perp, agent/skasm-all2; in checks since 22:59. Release notes for it are in the relay file. Once landed:
  - App replays: em2-mini, em2-rev (a JSON file: test with -e), hm1224-edgemid2, hm1223-feel-hook, sp154c-tangent-arcs, hm1224-ses-arcprofile, rare-drag, hm1227-sk-dimtile t1/t2;
    add cs105-normal-edge (CONSTRAINED-SURFACE-NORMAL-EDGE, fixed within 1% by 248c543656, never played since) and hm1226-text-end3 (s79, SKETCH-TEXT-END-WIDTH, c3bacb2ce5).
  - Tick only what its take shows: SKETCH-DROP-LEVEL-NEEDS-REST, -TANGENT-TILE-ON-LINE, -MIDDLE-BACK-EDGE, -MIDPOINT-SNAP-8PX, -POINT-ONTO-CIRCLE-TOP, -ARC-CENTRE-DRAG,
    -SPLIT-PERPENDICULAR-AGAIN (it was the take player's), MEASURE-ARCS-MIN-MAX. Sha to the lead, one line to qa.
- **74f9093e** the two dialog fixes, worktree skasm-next, agent/skasm-ui1, queued 23:16: Explode step dialog's click beside its fields (tick EXPLODE-TRIAD-DRAG), the drawing
  frame line's dimension (tick drw431-dim-frame-edge in DEPTH-0750-SKETCH-DRAWING). assembly-ui 356 and drawing-ui 271 passed.
- **Landed:** 98d497b4 as a98178ff3b (FS-SPLIT-CREATED-BY, ticked).

## Not committed, in skasm-perp (patch of all of it: /root/tmp/skasm/perp-errent.patch): separate commits after the cut
1. A second length on a line is made driven (SKETCH-SECOND-LENGTH-AFTER-ENTER; len2/second-length.patch).
2. The trim's Coincident tile stands in the cutting line's row (SKETCH-TRIM-CLICK-BY-TILE; tile2/trim-tile.patch).
3. The mirrored arc profile (SKETCH-ARC-PROFILE-DRAG): NOT solved. In the take ours refuses the drag, in my unit test (`mirrored_arc_closed_profile`) it moves: the test lacks the
   take's Verticals (axis, cutting line) and the Equal between its fillets. The further rounds in `solve_held` (MAX_DRAG_ROUNDS) and weighted damping (solver.damp.rs) change
   nothing, with or without: take the rounds out. Probe adding the constraints one by one: onshape_ux.take-probe.rs, solver.damp-probe.rs.
4. A dropped point is tied only after 65 ms of rest (`DropRest::TIME`; live2 ptvert5: 40 ms never, 60 and 70 sometimes, 80 always).
5. `setErrorEntities` and `transferSubfeatureErrorDisplay` did nothing in our FeatureScript host: a failed std or custom feature now shows those entities in red (the hem that
   couldn't be made: ERR-SM-HEM-LONG, P0). Files: custom host status.rs, mod.rs, native_args.rs, run.rs; tests custom_features.rs, sheetmetal_std.rs.
   Not known: whether live also shows them for a warning or an OK feature, and how a vertex looks. Asked live2 at 23:16 (relay skasm-1221-1253.md).

6. `addAuxiliaryEntities` did nothing either (Sheet metal loft's coloured highlights): drawn as addDebugEntities, only for the feature's own id.
7. To write (the lead 23:49, from core): Infento's pedal, Chamfer 3 (studio 1dc32b, V1472): edge e55a9640400e gets its two distances the wrong way round, the other is right; live
   24 faces, 66 edges, 87,057.04 mm3. Its two edges come from one sketch line and two ADD extrudes (39 and 40); guess: their walls are one face, so `left_face` (detail.rs) gives None
   where cap and side come from different features. Look: skasm-keep/pedver.py on ymini2. Then check it against live2's 40 cells (kernel_robustness.rs) and tell core in the relay
   file when core-keep/ped can go.

## Running (each has a systemd unit here and a waiter wt.sh UNIT FILE REGEX)
- **skasm-fse** (ymini, fse.txt, since 23:56; the first run didn't compile): items 5 and 6: their tests, the model and custom crates, the slow sheet metal and FeatureScript set, clippy.
- **skasm-damp** (ymini2, damp-run.txt): item 3's probe. **skasm-ped** (ymini2, ped.txt): item 7's look.
- Done: st1, items 1 to 4: 3,738 takes, 2 better and 0 worse than the queued stack, UI tests and clippy green, only the two mirrored tests of item 3 fail. sci2: in SPEED-ASM-OPEN.

## Waiting for live2
hm1227-offset-reach-start and -fine (SKETCH-OFFSET-DISTANCE-FROM-CLICK: a second click within about 7 to 9 px of the curve makes no copy; change nothing until read), another tool
chosen while a frame line's dimension is unfinished, SKETCH-UNSOLVABLE-LINE-STRETCHED's second take, the OK click in dr454's seeds, setErrorEntities.

## Settled, don't go through it again
- ASM-MATE-DRAG-433, Cylindrical: psui's (psui-cyl). rev-* and slider-* are fine. ue470-depth-25 s153: psui's.
- asm-insert-spline-part-ok s4: a loose box round spline faces: leave it. MODELS-1222-SHEET-METAL: hem-jog and loft-basic left, both rare.
- FS-DEFAULT-PLANES-ARE-SHEETS, FS-CHANGED-FACE-OLD-QUERY: low value. ERR-SM-BEND-WORDS: parked with the split piece names.
- hm1227 arccentre5/7: 0.13 to 0.37 mm left where the drop also catches the Origin's level.

- **INFENTO-MORE-ERRORS, state 00:30** (scripts in /root/tmp/skasm/inf4: chg.py STUDIO prints where a part's difference changes, rgn.py STUDIO N a feature's queries; the rebuilt documents f0, i74 and
  i1d.noshape are there and in vibe2 ~/tmp/skasm/i74, r25.py N prints a feature's regions):
  - f0eedd: Loft 1 and 2, Fillet 3 and Fillet 2 are core's. Chamfer 2 is the version rule above: check in skasm-cv's run.
  - 74d3d6: L-joint's Fillet 2 is core's. Extrude 24, Extrude 32 and Fillet 10: judge after skasm-cv's run.
  - 1dc32b: 334 features differ (343 before b13's fix). The first of them is Extrude 10, the spline's side above, and much hangs on it: judge the rest after skasm-cw. Large wheel tyre's box differs from
    Boolean 2 on (live's is 2.8 mm larger round, volume and faces equal): most likely live's loose box, not looked at.

## Next
1. The replays and ticks above; then the commits of the after-the-cut stack, queued once the 05:00 cut is made.
2. Then the next open ticket of docs/TICKETS.md marked (skasm), P1 first, daily work first.
3. Infento's speed: the 37 s of CPU by feature type on a quiet Mac, take only the largest part, time it once in the app.

## Clean up (mine; look first, exact names)
- ymini2 skasm-keep: pmain and sa9 (until st1 is compared), ui8, arcc, arcc-out, diag1.txt, probe1.txt, diag2.txt, st1; agents/skasm-perp's target once its branch lands.
- ymini skasm-keep: sa8, drw431, fse; {pk,inf,sci,endl,mqw} are SPEED-ASM-OPEN's; agents/skasm-next once its branch lands.

## How to run

- Crate tests: rb.sh from the worktree with NOSHAPE_RB_HOST=<host> NOSHAPE_RB_ONLY=1 (without ONLY it falls back to vibe2). One waiting ticket per Mac.
- Takes: vibe2 ~/tmp/skasm/p9.sh PROGRAM SRC LIST OUT PARTS, nice 19, 8 at once, 4 while a land check runs. Lists: /root/tmp/skasm/b12f/y25.lst (2,003), y26.lst (667).
  Here: rsync the results to /root/tmp/skasm/<dir>, bash cmpv.sh <dir>, python3 cv.py OLD NEW (baselines v9, v24n, e9 = main + edgecoin).
- The player needs NOSHAPE_PART=i/n (0-based). Older notes: docs/handoff/archive/skasm.md.
