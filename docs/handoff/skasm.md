# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

**12-28 10:40, newest: spark's sk2 ticket reported (sk2.txt; states in /root/tmp/skasm/sk2new, traces in /root/tmp/skasm/trc). The mates come first still:** skasm-tan10
(vibe2) and skasm-asm1b (spark) had not started at 10:40; what to do with them is in the next section, unchanged. agent/skasm-mates merges with main cleanly.
End turns with "compact me" at 180k.
sk2: scene's whole lib 740 green, clippy green, no take worse than st1-run. The solver: 1 test red (`a_mirrored_profiles_pulls_are_lives`). UIFULL was at 681 tests, all ok, when last seen;
its ticket is cut at 10:47:52 (20 min cap), so the rest of the UI crate's tests (about 850) still has to run: UIFULL.log on spark says which ran.
Matching now: sk1216-inf-mid-origin, both slottiles2, arccentre5, offset-reach-fine and -n, par3g. Not ours to fix: sh419 s29 (the recording's pointer jumps), editlate s61 (the app matches it),
arccentre7 s229 (live's arc collapses to a point), planeedge2 s88 (the player has no graphics; the UI test with the GPU is green), offset-reach-start s20 (probably the player's half pixel: the
formula computed on live's pixels gives all of that take's clicks), dimown-radius s59 (the player's preview).
- **SKETCH-ARC-PROFILE-DRAG, 10eb0ca896 is wrong: don't land it as it is** (it is on agent/skasm-sk too: take it out of there, 136b2311d8 lies on it). It makes the rim pull 0.7 mm off, right without it
  (20 steps), and the bottom pull 8 to 11 mm off instead of 160. In the player at s170 nothing moves at all, with it or without: perhaps the press takes a tile, not traced. Switchable variants (NV bits)
  ran on spark (/root/tmp/skasm/trc/arc.log, sources /root/tmp/skasm/arcv.py): bit 32, a dragged curve's mirrored copy counts as dragged too, puts the rim right with 20 steps;
  bit 1, the axis not held, brings the bottom to within 5.4 mm at the arc's top end, its centre right. No variant passes whole. The second experiment waits in **skasm-arc2** on vibe2
  (arcv2.py; bit 128: the far end of an arc a dragged line touches stays, bit 256: copies only for a rim pull; ARC.log, lines NV, OFF, suite, PROBES). Tell the numbers with 20 steps.
- **SKETCH-CHAMFER-LINE-DRAG, cause found:** with Show constraints on, our press takes a constraint's tile, not the chamfer's line, so the tile is dragged (trc/p0.log line 717). The corner has five
  Coincidents in both apps; ours draws them in three rows (18: 2, 1: 2, 20: 1), and the lone tile of row 20 stands 7 to 27 px up-left of the corner, over the press 10 px left and 8 up of it.
  Live takes the line there, so its rows are divided otherwise; which way isn't known (live2's pictures of the take are gone). Ask live2 for the tiles' places round a chamfer's corner, Show constraints on.
  hm1226-chadrag, tiles off, drags right.
- **feel-hook s240** (SKETCH-DIM-CURVE-OWN-POINT) still differs in the player though the scene test is green: at s237 two entities are picked in both, then ours makes no dimension. Suspect, not checked:
  `sketch_reach_pick` (part-studio-ui sketch.rs) hands a held point over to `free_point_over_fixed`, which can swap the line's end for the arc's own at the same place.
  s325's Offset: one copied line runs the other way round and ours has one Coincident more; not looked into.
- **agent/skasm-after2** (fff4cc08be): agent/skasm-after's six commits not on main yet, on main of 10:29; merges cleanly with mates, sk and fs. Use it instead of skasm-after when whole4 is green.
- Filed: ASM-TANGENT-PICK-ROW (psui), landed 7e171d9740.
- Waiters (restart while the unit is active): tan10, asm1b, spl, arc2, joint, offr, whole4. joint and offr test commits that sk2's scene and clippy runs already cover in part.

**12-28 10:28: THE TANGENT WAS WRONG IN THE APP, corrected, not tested yet; don't land the mates before it is.** Spark's asm1 ticket (br2.txt, 10:03 to 10:23): the
spline takes match (ASM-FASTENED-SPLINE-SIDE is right: 9 of 11 whole; hm1227-asm-mc-spline-far s56 is the known focus kind), 200 assembly and 34 flip tests green, but
asm41-tangent, -raised and -tilted put the pin mirrored (z 3.28, live 26.72). Cause: OCCT keeps an extruded cylinder's axis against the extrusion (v from -h to 0), so
`cylinder_seam` took the near end; the solver tests had built the pin by hand with its axis up. Now the end away from the surface's origin is taken, and
`lay_tangent_pins` points the axis to it. Commit 92efe48d7c (agent/skasm-cs's tip), 5a5c9b4123 on **agent/skasm-mates** (its tip). Test with a real extruded pin:
`a_tangent_lays_an_extruded_pin_where_live_does` (ops mate_flip). The walls takes match but for the row.
Running: vibe2 **skasm-tan10** (tan10.txt, TAN10END; T10A/T10F/T10C.log) and spark **skasm-asm1b** (asm1b.txt, ASM1BEND: the Tangent takes, rare-drag, tie-perpthird, the
assembly UI's tests, clippy). Compare the takes with `/root/tmp/skasm/tancmp.py` (copy asm1out/*tangent*.json to tanout first; it pairs parts by name).
Both green and asm41-tangent's numbers as live: land agent/skasm-mates at once, alone, before 15:00 (v0.4.121), from another worktree than skasm-next.
If the Tangent still isn't right by about 13:00, land ASM-FASTENED-SPLINE-SIDE alone (its one commit efd78ebdbf on agent/skasm-mates).
**For a ticket (psui):** with a Tangent's dialog open, a face picked: live fills the row of the face's part ("Part 1 <1>" selected, asm41-tangent s5, all Tangent takes), ours doesn't.
Spark's sk2 ticket and agent/skasm-sk hold Offset's reach and the arc's centre; they don't hold the Tangent's correction (sk2 doesn't test mates).

**12-28 10:02:** the two mate P1s are green on vibe2 (skasm-tan9b: 200 assembly tests, 34 flip tests, clippy). They land from **agent/skasm-mates**
(merges with main cleanly) once spark's asm1 ticket is green too (br2.txt: takes, assembly-ui tests). Then tick both tickets, a line to qa.
**SKETCH-DIM-CURVE-OWN-POINT coded**, 6091ad5302 on agent/skasm-cs (its tip) and on agent/skasm-sk (b57302ce31): of joined points the first drawn is
picked, not the one a rounding error nearer; live's s237 is the line's end, not the arc's. In 11,172 recordings the first drawn wins 51 times; the 20
others look like curves or model vertices picked first (four of the recordings read). Tests `of_joined_points_the_first_drawn_is_picked`,
`an_arc_and_the_end_of_the_line_joined_to_it_take_a_dimension_of_0`; not compiled yet: vibe2's **skasm-joint** (joint.txt, JOINTEND; after skasm-spl
and skasm-arc2). Spark's sk2 ticket got the new tree at 09:47 (hashes checked) and plays hm1223-feel-hook t1 and t2.
**SKETCH-OFFSET-DISTANCE-FROM-CLICK coded** (9c2e2e32cc on agent/skasm-cs): Offset takes a curve in the Dimension tool's square, 5.76 px round the point
half a pixel right of the pointer's pixel and a quarter above; beyond it a second click makes the copy. All of live2's reach takes fit (lets go up to 5.66 px, copies from
5.96); sketch-offset-open-chain s12 is on the arrow (flips), not a pick. Test `offsets_second_click_lets_go_of_the_circle_in_a_square_round_the_pointer`: vibe2's
**skasm-offr** (offr.txt, OFFREND; logs OFR, OCL), after skasm-joint.
**An arc's centre let go on the Origin's level** (fe66947560, agent/skasm-cs's tip): the loose end lies on the ray from the level, not from the pointer (hm1227-arccentre5 and
7, were 0.13 to 0.37 mm off). Test `a_free_arcs_centre_dropped_on_the_origins_level_takes_its_end_along_from_there`: skasm-joint runs scene's whole lib now.
Spark's sk2 ticket has both (tree sent 10:05) and plays the offset and arccentre takes. Both are on agent/skasm-sk (4a4d81cbfd).
Mates: land them from another worktree than skasm-next while vibe2 still runs its jobs (their sources are synced from there).

**12-28 09:18:** lead: Tangent and ASM-FASTENED-SPLINE-SIDE land first, on their own. Two branches on main, made with
`/root/tmp/skasm/pickonto.sh BASE COMMIT...`: **agent/skasm-mates** (1836bc78bc, 782fe8cfca, 5ef98cd87d, 83e17b99fa; its files equal agent/skasm-cs's) and
**agent/skasm-sk** (the other 15, without the spline handle's test). Together they equal agent/skasm-cs merged with main. Mates land when skasm-tan9b
(assembly, ops mate tests, clippy) and spark's asm1 ticket (br2.txt: takes, assembly-ui tests) are green; skasm-sk after sk2.
The lead puts tan9b next in vibe2's slot; on spark asm1 is third, sk2 fifth. Both spark trees checked: they hold 83e17b99fa and 1836bc78bc.
asm1 also plays -walls, -walls3 and -tilted2 (t1). Clippy with tests is green on sketch and assembly; scene, ops and the UI crates: vibe2 skasm-next/CL2.log.

**12-28 09:11:** agent/skasm-cs is at 83e17b99fa: a pin already along the face (live2's -walls and -walls3 takes) slides straight
to it from the front; from behind it comes out in front, turned half about its own axis. Test `a_tangent_turns_an_upright_pin_that_changes_sides`;
flipped, it's taken the same way (changing sides = half a turn), which no take shows. Not run yet: vibe2's skasm-tan9b (still waiting for the build
slot) and spark's asm1 and sk2 tickets hold it. Half round pins: live2's take comes 12-29.

**12-28 08:38:** agent/skasm-cs at cd654bf6c7: the Origin takes a line's start 6 px off (SKETCH-ORIGIN-REACH-6PX,
`ORIGIN_SCREEN_REACH` 6.25 px; live's sketch point is the pointer's pixel centre, so old te152 numbers were half a pixel off).
Nothing on the branch has run yet. The waiting sk2 ticket holds this tip with skasm-fs, and traces sk1216-inf-mid-origin--t1
and sh419-construction-mode-draw (s29: one constraint more than live, cause unknown) beside the chamfer takes. skasm-arc was
cut off waiting for vibe2's build slot; skasm-arc2 runs it again after skasm-spl (arc2.txt). The app-only misses of this
morning all have closed tickets. The player's 50 differences without a ticket are read: only the two traced takes are open;
el466 (ruling), polygon count (live's 0.1 mm) and hm1220-sk3r-label2 (half a pixel, the player's) are no targets.

Updated 2026-12-28 08:28 UTC. Read docs/DECISIONS.md first; history (all states until 12-27 22:46) is in docs/handoff/archive/skasm.md.


## Coding order (lead, 12-28 ~08:16)
"Don't stand still while runs wait: there is coding left that needs no run." In order, one branch, tested together; a run that reports comes first; v0.4.120 is
published, so green work may land:
1. SKETCH-CENTRE-ON-CIRCLE-FOLDS: coded, 2b8ee30f6a on agent/skasm-cs, not tested yet (skasm-sk2 on spark tests it).
2. SKETCH-ARC-PROFILE-DRAG: now on agent/skasm-cs (10eb0ca896), not run yet there. Its test asks only the recorded kinds (fillets Equal and / or the axis Vertical);
   with neither, never recorded, 20 steps end 10 mm off: skasm-arc's ARC.log (CASE / PROBE / AT lines) says why, and spark's sk2 ticket traces it too.
3. TANGENT-TILE-ON-LINE, ARC-CENTRE-DRAG, MIDPOINT-SNAP-8PX: on main and in v0.4.120, nothing left to code; one app play each is in spark's asm1 ticket.
4. Coded 08:25: an arc with a Radius dragged by its rim (hm1224-dimown-radius s486, s510, s534, in no ticket of its own, part of TAKES-1225-SKETCH): the centre goes
   as before, each free end straight onto the moved circle (136b2311d8, test `a_dimensioned_arcs_free_ends_go_straight_onto_its_moved_circle`; not run yet).
   dimown-diameter and dimown4 match in the app (12-26; dimown4 but for a tooltip's reading).
5. SKETCH-SPLINE-HANDLE-BY-CLICK: test a618822c48 (agent/skasm-cs's tip), written to show the fault; cause not found by reading. Unit **skasm-spl** runs it on vibe2
   after skasm-tan9b (spl.txt, SPLEND, SPL.log). Drop or fix it before landing: red until the cause is fixed.
6. SKETCH-EDGE-BEHIND-EDGE: likely the cause of SKETCH-MIDDLE-BACK-EDGE (cf532edd5c on agent/skasm-after): play hm1224-edgecoin t1 in the app with it.
7. Next to look at: app-only misses with no ticket checked yet: sketch-hover-plane s49, sketch-hover-face s25, tr185-dim-line s61 (the player matches it),
   hm1226-lprof-lieneg and -lowrev s63 (5 mm, app at load 37 and 50 only). Then LINE-END-ONTO-ELLIPSE-SPOT (no rule), TEXT-FEATURE-REGION-KINDS (kind only).
   Not codable now: HORIZONTAL-MOVES-OTHER, POINT-PLUMB-WITH-CORNER, DROP-BESIDE-CIRCLE-TOP, EDITED-DIMENSION-DELETED, POINT-ONTO-CIRCLE-TOP,
   UNSOLVABLE-LINE-STRETCHED (live2), TEXT-LETTER-HOVER-WHOLE, TEXT-DELETE-COUNT, ASM-INSERT-DROP-ANCHOR-SPLINE-PART (no rule), Infento's rest (after whole4).
   Settled: ASM-BALL-LIMITS-FLIP is psui's and done; ev1213-sketch-line-from-circle-rim-upward is live's jumping; ea167-drag-rim s30 (0.3 mm on an elliptical arc)
   fits no simple rule from its one take.
**Spark's sk2 ticket** holds agent/skasm-cs with agent/skasm-fs as of 136b2311d8 (without the spline test) and plays 26 more drag takes for 2 and 4
(arcprofile, dimown-radius, sc183-fillet-drag-arc, mirror, slot, equal drags), all but arcprofile and dimown-radius matching in st1-run.txt. To send a newer
tree: `sk2up.sh TREE`.

## Now (12-28): the two mate P1s for v0.4.121

- **ASM-FASTENED-SPLINE-SIDE: coded** on agent/skasm-cs (its tip, one commit, not compiled yet). Cause: over a face's first
  move `choose` (crates/assembly/src/assembly/inference.rs) shows the face's own centre; a B-spline side has none, so ours
  took its first edge's middle (112 px off) where live takes the spline's bottom end 37 px off. Now a face whose first point
  is an edge's Midpoint takes a point in reach at once. Test in `a_connector_on_a_spline_side_takes_its_first_edge`. The
  first-edge rule itself is psui's (side.rs, on main, not in v0.4.120). To run: `cargo test -p noshape-assembly`, then the takes
  asm-spline-fastened-{flip-on,block-to}-spline-face-ok, asm-import-step-fastened-top-to-spline-face-ok,
  asm-spline-{revolute-pin-to,slider-block-on}-spline-face-ok, hm1227-asm-mc-spline-*, hm1227-ps-mc-*.
  MATE-FLIP-STARTS-CHECKED and ASM-FASTENED-SPLINE-FACE-BOX should go with it.
- **ASM-TANGENT-OTHER-PLACE: coded** on agent/skasm-cs (782fe8cfca reworked by the commit after it). Live's rule, from hm1228-asm-tangent-{picks,raised,tilted,
  tilted2} to 0.001 mm: a pin not along the face falls the short way (square to it, either way up: its axis goes to W x n), the end of its seam on the +axis side
  keeps its place over the face, it always ends behind the face, and turns half round its axis when the seam looks out of the face; the flip changes the side and
  that half turn. `lay_tangent_pins` (solver.rs), `cylinder_seam` and `tangent_lies_inside` (eval.rs), `Mate::starts_inside`; only a whole outer cylinder with no
  other mate on a fixed part. Along the face already: coded 12-28 (83e17b99fa). Holes, half round parts, other mates: as on main; asked of live2 (REQUESTS.md 12-28 07:52).
  Tests: `a_tangent_lays_a_pin_as_live`, mate_flip.rs. Running: skasm-tan9b on vibe2 (tan9b.txt: ASM, FLIP, CLIPPY; tan9.txt says nothing, its pipe cut the runs off);
  spark's waiting asm1 ticket has the new tree, live2's four takes and one play each of hm1223-feel-hook, hm1224-rare-drag, hm1226-tie-perpthird.
- **SKETCH-ARC-PROFILE-DRAG's trace** also runs on vibe2 (skasm-arc: arc.txt, ARC.log; PROBE lines), so sk2's ARC step isn't needed for it.
- Disk errand done 07:55 (/root/tmp/skasm 4.7 -> 2.2 GB; the merged trees come back with `git merge-tree --write-tree` and `git archive`).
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
**agent/skasm-arcdrag**: its arc commit is on agent/skasm-cs as 10eb0ca896.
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
- hm1227 arccentre5/7: coded, fe66947560.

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
