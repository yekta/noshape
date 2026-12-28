# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-28 06:58 UTC. Read docs/DECISIONS.md first; history (all states until 12-27 22:46) is in docs/handoff/archive/skasm.md.


## Now (12-28 07:16): the two mate P1s for v0.4.121

- **ASM-FASTENED-SPLINE-SIDE: coded** on agent/skasm-cs (its tip, one commit, not compiled yet). Cause: over a face's first
  move `choose` (crates/assembly/src/assembly/inference.rs) shows the face's own centre; a B-spline side has none, so ours
  took its first edge's middle (112 px off) where live takes the spline's bottom end 37 px off. Now a face whose first point
  is an edge's Midpoint takes a point in reach at once. Test in `a_connector_on_a_spline_side_takes_its_first_edge`. The
  first-edge rule itself is psui's (side.rs, on main, not in v0.4.120). To run: `cargo test -p noshape-assembly`, then the takes
  asm-spline-fastened-{flip-on,block-to}-spline-face-ok, asm-import-step-fastened-top-to-spline-face-ok,
  asm-spline-{revolute-pin-to,slider-block-on}-spline-face-ok, hm1227-asm-mc-spline-*, hm1227-ps-mc-*.
  MATE-FLIP-STARTS-CHECKED and ASM-FASTENED-SPLINE-FACE-BOX should go with it.
- **ASM-TANGENT-OTHER-PLACE: the whole rule is known (12-28 07:50), 782fe8cfca must be changed to it.** From live2's hm1228-asm-tangent-{picks,raised,
  tilted,tilted2} (raw: /root/live2-scratch/l24/rt/out, read with `python3 c434/tangrd.py NAME`; h2 and h180 were still being recorded), every number to 0.001 mm:
  - n = the plane's normal, a0 = the pin's axis, e = its seam direction (the kernel's Cylinder x_dir), P = centre + (half length) a0 + r e (the seam's end on
    the +axis side: 15 a0 + 5 e there). The place, height, picks, their order and points don't matter.
  - Pin not parallel to the plane: turn T takes a0 the shortest way into the plane; square to it: +90 degrees about W projected into the plane. P keeps its place
    in the plane (that is the slide). The pin then always lies INSIDE (behind the face), whatever its height at the start (raised 40 mm too).
  - Then a half turn S about the pin's own new axis (the centre stays) when (T e)·n is not below 0: tilted 20 and -25 about x (0) and turned 20 about z (+0.152)
    get it, the plain one (-0.195) doesn't. Flip: the other side of the face, and the half turn the other way round; centre else the same.
  - Pin already parallel: no turn, moves along n only; it stays on its side (one take, asm-tangent-mate-pin-side, outside at the +X wall). Inside starts are a guess:
    ask live2 for the pin on the block's -X and +Y walls.
  - To do: `tangent_starts_inside` true whenever the axis isn't parallel to the plane, else by the centre's side as now; `lay_square_tangents` -> all non-parallel
    full convex cylinders, with P's seam and end from the face (new field in TangentPair, filled in eval.rs `tangent_pair`), the distance set exactly so that the solve
    has nothing left to move; holes and part cylinders as on main; solver test on the numbers of picks, tilted, tilted2; ops test in mate_flip.rs still fits (parallel start).
  - spark's waiting ticket (asmtree) holds 782fe8cfca: copy the new crates/assembly there if it hasn't started (rsync -rlp --checksum), else run again.
- **Disk errand open (lead 07:50; local disk 82 %):** /root/tmp/skasm is 4.7 GB: delete by exact full name what no waiting run reads (looked at first: cli 768 MB, sk2 486 MB,
  rp, st1o, headsrc, hj, fs1tree, cstree, cs, bothtree, br2, pedl). Still read: sk2/{trace.py,out,tree}, sk2.sh, br2.sh, asm1*, whole4.sh, st1-run.txt, inf4, last.json. Drop
  worktrees whose work has landed (keep skasm-next, skasm-perp, skasm-handoff).
- **Side and turn as first coded (782fe8cfca)** (agent/skasm-cs 782fe8cfca, not compiled: `Mate::starts_inside`, `tangent_starts_inside`, `lay_square_tangents`; only for a part free against a fixed one with no other mate): replaced by the rule above. asm41-tangent, pin Ø10 x 30 upright at (60, 0), its centre at z 15; block top z 20.
  (1) Side: live keeps the side of the plane the pin's centre starts on (axis at z 15, in the block; the flip gives 25). Beside
  the block's +X wall it starts outside and stays outside (asm-tangent-mate-pin-side, x 25). Ours always takes the outside
  (`tangent_residuals`, sgn by flip_primary alone). Plan: for a new Tangent of a plane with a cylinder (or sphere) set
  flip_primary when the centre starts behind the plane, in one function in crates/ops/src/assembly.rs beside
  `default_flip_primary`, used by assembly_view.rs ~3750 and ops/assembly.rs ~922; the flip icon is live's unflipped one there
  (`flip_icon_on` in assembly_mate_dialog.rs: against the starting side). ops test mate_flip.rs
  `a_tangent_mate_lays_a_pin_on_the_face_unless_flipped` starts its pin with the axis at z 0, under the top at z 10: its
  "by default z 15" comes from asm-cov-tangent, whose start isn't known; it changes unless live2 says otherwise.
  (2) Turn: a pin square to the plane falls 90 degrees about `HALF_TURN_W`'s part in the plane, normalised:
  (0.98075, 0.19528, 0), live's to 6 digits. Same constant as the exact half-turns. Put it in the solver beside
  `orient_axial_mates`, for a pair with one part free and no other mates on it.
  (3) Slide: the pin's centre also goes 14.02358 mm back along its new axis (-14.02358 * (0.195284, -0.980747, 0)); rule open. The
  whole motion is one 90 degree turn about a line at 7.01179 mm behind the pin's axis, z 22.01179. Same slide when flipped.
  Ours turns about the assembly's origin and throws the pin 78 mm off. Until known: turn about the pin's centre.
  Asked live2 (REQUESTS.md 12-28 07:20, cases a to i).
- Next after these: SKETCH-CENTRE-ON-CIRCLE-FOLDS and SKETCH-ARC-PROFILE-DRAG (both coded, waiting for skasm-sk2), the chamfer drag's
  trace first as soon as sk2 ends. sk2's tree has neither of the mate commits.
- Local scripts: /root/tmp/skasm/asmt.py TAKE… (each part's places per step in live), run from a worktree root.

## FIRST: the chamfer drag, from the waiting spark ticket's trace
The hem fix landed (batch 1228-055553), ticked. Lead 06:4x: while the chamfer ticket waits, the five sketch tickets; their state is in TICKETS.md (three are on main and match in the take player, to be played in the app once:
hm1223-feel-hook, hm1224-rare-drag, hm1226-tie-perpthird). The centre on a circle's rim (07b7347c95) is now on agent/skasm-cs too: drop it, the trim (f05c1c2f12) and the hem's commits when agent/skasm-after is rebased.

## Orders in force (the lead)
- **No ymini until 17:40 UTC** (the user's). ymini2: one ticket at a time, each under 40 min, five agents share it. NOSHAPE_RB_ONLY=1.
- spark is back since 04:26; qa's recordings may go first there; my runs only through the slot.
- Right after the hem: SKETCH-CENTRE-ON-CIRCLE-FOLDS and Infento's constraints as one landing. On ymini2 my run (whole4) comes after design, core, look and psui (lead 04:45); meanwhile, one ticket for all: the back edge's middle
  and the pedal's chamfer (both in agent/skasm-after), the mirrored arc (agent/skasm-arcdrag), the constrained surface (agent/skasm-cs). Never wait for a go-ahead; reports only for a landing or a failure. Turns end at 180k.

## Landed
- 74f9093e, the two dialog fixes, as 713a6bcd00 and 333231d662 (after v0.4.120; tickets ticked).
- 0b624969 as 69eb6c3fe8, in v0.4.120. Tick only what qa's takes show: SKETCH-DROP-LEVEL-NEEDS-REST, -TANGENT-TILE-ON-LINE, -MIDPOINT-SNAP-8PX,
  -POINT-ONTO-CIRCLE-TOP, -ARC-CENTRE-DRAG, -SPLIT-PERPENDICULAR-AGAIN, -TEXT-END-WIDTH, MEASURE-ARCS-MIN-MAX, CONSTRAINED-SURFACE-NORMAL-EDGE; play only what qa doesn't cover.

## agent/skasm-after (worktree skasm-perp): the landing after the hem, all committed
A second length is driven; the trim's Coincident tile; the four hem commits (drop them once landed); the pedal's Chamfer 3 (b2a2dde369); a circle's centre on another circle (07b7347c95);
an edge's middle a tool took read in the model (39b69dcc7f: SKETCH-MIDDLE-BACK-EDGE, no hidden edge; probably SKETCH-EDGE-BEHIND-EDGE too; left, not fitted: hm1226-edgetop s662 against edgeback s790);
the translator: negative angles to a model edge (6b317bbce1), two points' Concentric and nested arcs (544e64f0a1); the nightly check of stored sketches (a0a718dedd).
**Judged by skasm-whole4** (ymini2, starts by itself after whole3; whole4.txt): 3745 sketch takes (whole4-run.txt against st1-run.txt, no take worse), then Infento's 1dc32b, 74d3d6, f0eedd against live
(inf4/asm-infento-subs-*.main.diff.log, read with chgm.py; good: no more than 334, 173, 144 differences and no "taken back"). The pedal's faces come from skasm-gap2.
**agent/skasm-arcdrag** (left out): SKETCH-ARC-PROFILE-DRAG, 773f15a1cb. The recorded case is right; the test's variant without Equal and without Vertical goes 10 mm off in 20 steps (path-dependent: the weights are the same). Its trace comes from spark (arccs.txt, arcprobe-spark.log) or from whole4's end (arcprobe.log).
**agent/skasm-cs** (from main, 9961590c46, not compiled yet; arccs.txt): a constrained surface lies along its points' longest side, 5 tolerances wider all round, as live's areas and boxes show (three corners 1207.41 mm2, ours about 1290). The shown deviation itself waits for live2 (REQUESTS 04:55, cs-bspline-bent-1228): live's smoothing can't be told from what we have. Tip b85133a7ad, clean. Since then also 14f98d48bb (the measure, replaces c7dc2de0df), b85133a7ad (the chamfer drag's scene test, green) and d49837a649 (a dimension edited by double-click isn't left selected, SKETCH-EDITED-DIMENSION-DELETED): NOT in skasm-both's tree, its UI test `a_dimension_edited_by_double_click_outlives_a_line_deleted_next` still has to run.

## Waiting for spark (slot tickets, 20 min each at most)
- **skasm-sk2, its content changed 06:55** (it hadn't started; sk2up.sh TREE does it): agent/skasm-cs's tip 2b8ee30f6a with agent/skasm-fs (merged tree df8d812646). New since 06:37: Offset of a clockwise arc (70ec25376a, take hm1223-feel-hook), the centre on a circle's rim. Added to the list below: the plane's reach (hm1227-sk-planeedge2),
  the trim by a tile (f05c1c2f12 taken over from agent/skasm-after), the takes sketch-split-at-crossing, sk550-trim-b-top, hm1224-ses-editlate/2/5, a SOLVER step; the interface's tests run beside scene's, the solver's and clippy.
  To do after it: the chamfer drag from its trace, then the model crate and the slow sheet metal and FeatureScript tests, then both branches land. Horizontal's shift waits for live2 (REQUESTS 12-28).
- **skasm-sk2** (sk2.txt, gap/sk2-host.sh, sk2.sh; queued on spark 05:58 behind skasm-both, at most 20 minutes; waiter bs2bigqxc, ends SK2UNITEND): the tip of agent/skasm-cs with agent/skasm-fs (merged tree 91c960ffc3). In order: UIBUILD, the player on hm1225-rare-edit--t1 and hm1226-chadrag--t1 with a trace (`SKT down / step / entity / constraint / stepped` lines in sk2/out/part*.log), UIFULL (all UI tests, among them the edited dimension's), SCENEFULL, CLIPPY (scene, UI, kernel, model-core, custom).
  **The chamfer drag, where it stands:** the solver's test and the sketch editor's test (same three points, no H or V, 5 mm) are both green, hm1226-chadrag is green in the app, rare-edit s115 fails in the app and the player with nothing moved. So the difference is in what the take did before (three L's, the second chamfer picked by its two lines, a third left unmade with "4" typed) or in what the window hands the press. Compare the two takes' first `SKT down` (hovered, label, glyph, tool, sel) and `SKT stepped` (held, with): held true = `held_in_place`; no step at all = a label or tile took the press; constraints: `chamfered_lines_end_loose` or `chamfer_corner_of` says no.
  Left to run before cs and fs land: the model crate whole, the slow sheet metal and FeatureScript tests (gap/fs1-host.sh).
- **skasm-both** (both.txt, both-host.sh; on spark since 05:53, waiter b07sofd4l): agent/skasm-cs with agent/skasm-fs (merged tree 200942fe8f). So far (05:58): the scene's 38 named tests green but `a_plane_picked_edge_on_reads_no_measure` (Max dist came back by an early return: fixed in 14f98d48bb, not run), CSKERNEL 27 and MODELONE 2 green. Still running then: TEXTEND done,
  (scene: the chamfer drag of rare-edit s115, text end, level points, a plane measured with an arc), CSKERNEL, MODELONE, UNDO, ARC (the mirrored arc's trace, arcprobe-spark.log), FS1ALL. NOT in it, needed before landing: clippy on the
  touched crates, the model crate's full and slow sheet metal / FeatureScript tests (gap/fs1-host.sh), the UI crate's full tests.
- **skasm-br2's ticket now runs the two mate fixes first** (07:30): agents/skasm-perp/asm1-host.sh on spark (tests, the app, 18 takes in asm1/names, clippy; steps ASMFIRST, ASMALL, FLIP, ASMAPP, ASMUI, ASMCLIPPY; out asm1out), its output in br2.txt. The 80 sketch takes below are then queued again with keep/skasm/br2/br2-real.sh.
- **skasm-br2** (br2.txt; the lead set it aside at 05:3x): 80 sketch takes that no app run covers, each cut just past its first difference, in v0.4.120's app. It says which of the headless differences are real.
- Not started again: lone (stored sketches alone), br (hm1218-bracket, vperp2, dimown-radius in the app).
- **gap2 is done and judges nothing**: the stored inf.noshape's Chamfer 3 has no `asVersion`, and the fix (b2a2dde369) only acts below V2211. 25 faces, 87,303.827 mm3 there, as before. whole4 builds Infento
  anew with the translator and judges it (live 24 faces, 66 edges, 87,057.04; Fillet 3 80 / 182, 86,652.962).

## Sorted, not tickets
- sk39-polygon-count-*: a polygon's count changed on its label moves live's centre by 0.131 mm (44 to 6) and 0.037 (44 to 8), the corner radius kept; ours keeps the centre. Rule not found, not fitted.
- om400-circle-on-line: live makes no circle with its centre on a line's midpoint (one take): its own failure. te150g-p2 s21: a line started 6 px from the Origin, level with it, is VERTICAL with it in live, HORIZONTAL here (one take).
- rim590, sk36, sketch-fully-defined and other old takes probably differ only in when the recorder read the state (a guess): br2 decides.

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
