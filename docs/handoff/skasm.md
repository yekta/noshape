# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

## FIRST (03:45 UTC, 12-28): the hem fix FAILED to land
78e0683c (agent/skasm-hem, three commits 80dff5724f, bf88d09769, 78e0683ce8) failed in the land queue at 03:38; log vibe2 `~/land/results/skasm-next.log`. Three tests:
1. part-studio-ui `sketch_ui_tests.rs:2221` and 2. `hover_matrix_tests.rs:2868`: a flange on a joint edge no longer draws the edge red (edges 1, red false). My fix changes that error or its edge: check what live shows there (recordings) BEFORE touching the tests.
3. model `regen.rs:298` `a_kept_regeneration_reopens_without_evaluating`: `again.from_store && again.evaluated.is_empty()` false. My change or a loaded host? Run it alone, several times.
The part-studio-ui crate wasn't in my own run before queuing: it must be, next time. Worktree skasm-next is on agent/skasm-fs with the uncommitted default planes; skasm-fs1 syncs it, so don't check it out elsewhere before fs1 has synced (patch copy /root/tmp/skasm/defaults.patch); fix the hem in skasm-perp or stop fs1 first.

**Sketch work in skasm-perp, uncommitted (agent/skasm-after), after ymini2's run skasm-whole2 (03:27, whole2.txt):** clippy green, 4 tests red, its takes play the OLD solver. All four answered in the sources since, nothing compiled yet:
- solver.rs `drag_weights`: a line dimensioned to what is dragged is `carried` (hm1223-feel-bracket s217 broke); an arc's end in a Symmetric counts as free; a mirror's axis stays (`axes`: live leaves it exactly at x 20.1017 in hm1224-ses-arcprofile s169). To judge with `a_mirrored_profiles_pulls_are_lives` and `an_arcs_end_on_a_sides_piece_stays_when_its_centre_is_carried_along`.
- ops parity.rs `angle_label`: the label goes in the sector the lines are in (`sector`), behind both ours measures the reflex; test `two_line_ends_made_concentric…` now asks for the lines' shared end, not a Coincident.
- **SKETCH-MIDDLE-BACK-EDGE, cause found, not a hidden edge:** a lone edge middle a tool took was measured on its copy in the sketch plane (hm1224-edgemid2 s487, -edgecoin s206, hm1226-edgetop s180: all on the sketch's plane). Fixed in part-studio-ui sketch.rs `sketch_measure_key` (`lone_point`), test `a_lone_model_point_a_tool_took_reads_where_it_is`. Left, not fitted: hm1226-edgetop s662 (Dimension's first click on a middle takes the whole edge; hm1226-edgeback s790 takes the middle).
- Next: a new ymini2 run (sketch, scene, parity::, clippy, takes, UI crate). Not by rb.sh while whole2 still plays: its rsync would delete whole2's takes in tests/ui-parity. sk1 on spark needs the new solver.rs, onshape_ux.rs, parity.rs, tests/parity.rs copied to ~/agents/skasm-perp/src first (from about 04:30).

Updated 2026-12-28 02:20 UTC. Read docs/DECISIONS.md first; history (all states until 12-27 22:46) is in docs/handoff/archive/skasm.md.

## Orders in force (the lead, 12-28 00:06 and 00:24)
- For the 05:00 cut nothing more that touches the sketch solver or FeatureScript is queued. The hem, the dropped points and the pedal's chamfer are one branch and one Mac ticket.
- **No ymini until 17:40 UTC** (the user's). ymini2 (behind qa until 04:00) and spark, NOSHAPE_RB_ONLY=1. Builds on spark take turns through its build queue.
- qa plays the midpoint and arc takes on v0.4.120: tick from its results. Never wait for a go-ahead; reports only for a landing or a failure. Turns end at 180k.

## Landed
- 74f9093e, the two dialog fixes, as 713a6bcd00 and 333231d662 (after v0.4.120; tickets ticked).
- 0b624969 as 69eb6c3fe8, in v0.4.120. Tick only what qa's takes show: SKETCH-DROP-LEVEL-NEEDS-REST, -TANGENT-TILE-ON-LINE, -MIDDLE-BACK-EDGE, -MIDPOINT-SNAP-8PX,
  -POINT-ONTO-CIRCLE-TOP, -ARC-CENTRE-DRAG, -SPLIT-PERPENDICULAR-AGAIN, -TEXT-END-WIDTH, MEASURE-ARCS-MIN-MAX, CONSTRAINED-SURFACE-NORMAL-EDGE; play only what qa doesn't cover.

## agent/skasm-after, worktree skasm-perp: queued after the 05:00 cut, once everything is green
Committed: 5fa6a30dd3 a second length is driven (SKETCH-SECOND-LENGTH-AFTER-ENTER); f05c1c2f12 the trim's Coincident tile (SKETCH-TRIM-CLICK-BY-TILE); f1b4802c48 a dropped point rests 65 ms;
d866148486 the failed hem in red (ERR-SM-HEM-LONG, P0); 9b70f8fa8b addAuxiliaryEntities.
325b781a0c the sheet metal tests name live's volumes; 4d5e679c04 the pedal's Chamfer 3 (its tests and the 40 chamfer cells pass on spark). Live: Chamfer 3 24 faces, 66 edges,
87,057.04 mm3; Fillet 3 80/182, 86,652.962. Result to core (relay file) and the lead.
Not committed: SKETCH-ARC-PROFILE-DRAG (solver.rs `drag_weights`, test a_mirrored_profiles_pulls_are_lives in onshape_ux.rs): (a) an arc Equal to a dimensioned one counts as
dimensioned: the rim's drag is right in all 8 variants; (b) an arc's end lying on a line the drag doesn't take is held: for the bottom's drag, whose second pass starts from the half circle's
singular end and slides 10 mm a step. (b) is in skasm-sk1's run.

Not committed either (02:40): `carry_concentric` (crates/scene/src/sketch_mode.rs, two tests): a circle's or arc's centre made Coincident with another circle, arc or ellipse landed on that one's centre and the circle shrank to radius 0, even
when it already lay on the rim (ticket SKETCH-CENTRE-ON-CIRCLE-FOLDS; 1dc32b's Sketch 1). And in the translator a negative angle to a model edge (`live_line`, f0eedd's Sketch 7, -13 deg). Neither compiled yet; both are in spark's src for skasm-inf5.
Found by satis.py (/root/tmp/skasm, local CLI, 390 constraints that already hold: only this kind moved anything) and dimsat.py (499 dimensions typed at their own size: none moved).
Not committed either: the parity translator (crates/ops/src/parity.rs, tests/parity.rs), three of 1dc32b's sketches lost their constraints: a flipped distance (-5 mm) to a circle was measured
with its sign (centres for near sides); arcs one inside the other are measured from one's near to the other's far side (near_far); a Concentric of two points becomes their Coincident.
Only those three sketches of the corpus change their measure (/root/tmp/skasm/negd.py).

## Running (each has a systemd unit here and a waiter wt.sh UNIT FILE REGEX; spark's wait until 03:45, the lead)
  - Lead 02:55: land the hem fix as soon as skasm-whole is green, not after the cut. It stands alone (three commits) on **agent/skasm-hem** in worktree skasm-next, off main 03:00: land.sh from there as a unit, tick ERR-SM-HEM-LONG. The pedal waits for skasm-gap2's numbers and lands with agent/skasm-after.
- **skasm-whole** (ymini2, whole.txt, first in the queue behind qa): now the hem fix alone first, then the slow set, model and custom, clippy (at most 40 min, committed sources only). The solver,
  scene, takes and UI part is whole2-host.tmp.sh there and in the worktree: a second ticket once the solver change is in.
- **skasm-sk1** (spark's build queue): the solver's tests with (a) and (b); log ~/agents/skasm-perp/sk1.log there. Green: commit, copy the changed files to ymini2, start whole2.
- **skasm-gap2** (spark's build queue): the pedal's faces, edges and volume after Chamfer 3 and Fillet 3 (gap2.txt). spark's copy of the worktree holds probe sources
  (kernel_robustness.rs, cli/tests/zz_pedal.rs and its mod line): sync it before any other run there.
- **skasm-inf5** (spark, inf5.txt): the translator's tests, then Infento's three studios against live, logs inf4/asm-infento-subs-*.main.diff.log; read with chg.py (put `main` for `side`). Commit the
  - **skasm-lone** (spark, after inf5, lone.txt/.log): every stored sketch alone, each `LOST` line a possible bug. **skasm-fs1** (spark, after all others, fs1.txt): syncs skasm-perp's crates, then the default planes' test (FS-DEFAULT-PLANES-ARE-SHEETS, uncommitted: custom host query/ops/mod, model-core context `Defaults`, eval, display, measure, implicit, cplane, refgeom, sketch), model, custom, model-core, the slow set, clippy. Red: fix; green: its own commit.
  translator if its tests are green and no studio has more differences than before (334, 173, 144). All four sketches that lost their constraints (1dc32b three and Sketch 1, f0eedd Sketch 7) should keep them now: grep "taken back". whole2-host.tmp.sh (second ymini2 ticket) runs solver, scene, ops parity::, clippy, takes, UI.
- **skasm-br** (spark, br.txt): hm1218-bracket t1 and t2, hm1218-vperp2 t1, hm1224-dimown-radius t1 in v0.4.120's app: they judge SKETCH-LINE-FROM-EDGE-VERTICAL and TAKES-1225-SKETCH
  (qa plays dimown-diameter t2 and dimown-radius t2). vperp2 s109 in the take player is the player's, not ours.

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
