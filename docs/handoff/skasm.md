# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-03 15:41 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- 12-03 16:41 RESUME HERE (newest; the only current block; older blocks are in the archive).
  - Thread pinned to Bbedward. Ids only from /root/lead-scratch/roster.md.
  - QUEUED 5cd1de87 from worktree skasm (branch skasm-core7), 5 commits: measure canvas Origin, spline reach P0,
    circle 7 px + part midpoint P0s, the line/ellipse 7 px test, End cap Offset. It folds 8b8042a2/b0aa138a (8b8042a2
    conflicted with psui f7e29253 in measure_matrix_tests.rs: my tests now sit above the_measure_matrix_matches_lives_files,
    clean in both orders). The lead reports lands; on a failure, fix forward from worktree skasm.
    After the land: close TICKETS rows FEEL-SKETCH-SPLINE-PICK-REACH, FEEL-SKETCH-CIRCLE-REACH-7PX (qa widened it to
    the line and ellipse: covered, test clicks_7_px_off_a_sketch_line_and_ellipse_take_them_as_live),
    FEEL-SKETCH-OPEN-PART-POINT-PICK and END-CAP-OFFSET-ERROR (docs-only from this worktree).
    Sketch picks: OUTSIDE_SQUARE 5.5 (live's 5 px round the pointer's pixel); eval.rs screen_box_distance_to measures
    curves through a polyline. Tests use StandardView::Trimetric (qa/live takes' default camera, not Isometric).
    End cap: loop_offset.rs offset_outward (carriers moved, joined, bridged, outer_boundary, merged); `joined` ignores
    carrier meets farther than 100x the profile size (40-4093's slot wall and lip step are parallel but for rounding).
    Oracle 216/216 (dump test removed; old dump_all is in /root/tmp/skasm/loop_offset.rs.bak, checkdump.py with
    /root/tmp/skasm/venv/bin/python3). Last round t139 (Mac): model-core lib 149, sheetmetal_frames 10, clippy clean.
  - QUEUED 75c75c0e from worktree skasm-sw93 (2 commits, also on skasm's branch after 5cd1de87): sw93 Sweep fails
    as live: path running in the profile's plane where nearest it (solid_a.rs along_its_plane, SWEEP_SELF_INT) and an
    empty OCCT fuse of solids (eval.rs, non-manifold error, part kept; twisted sweep about the block's edge). T1s
    features_a a_sweep_along_the_profiles_own_plane_intersects_itself, a_twisted_sweep_about_the_parts_edge_is_non_manifold.
    sw93-scale-flip already matches (live INFO = list state ok). After the land: close SWEEP-FAILS-IN-LIVE.
  - QUEUED 0cf0bde5 from worktree skasm-cs105: kernel fit_surface parametric thin-plate (thin_plate_grid3 +
    C++ bspline_grid_face3) when a normal lies within ~84 deg of the fit plane; frame side by point winding when the
    normals don't decide. Ours bends less than live (area 1218 vs 1360.625; live dips to z -3.03): REQUESTS.md
    "skasm 12-03 14:41" asks live's evSurfaceDefinition. Prototype /root/skasm-scratch/cs105/proto.py (helper-point
    eps 0.2 gives 1373 but wrong box). Keep CONSTRAINED-SURFACE-NORMAL-EDGE open until the bend matches.
  - 12-03 16:3x: TAB-DRAG-DROPS-AFTER closed as the scenario's: r69 tab46 18/18 + doc-tab-drag-reorder 2/2; QUEUED
    4b4c6270 from this worktree (tab46 drags without "edge", row closed). Mac: app workspace_tests 21/21.
  - cs105 (lead 12-03 16:4x: ship live's energy now with PROVISIONAL constants if closer on all 3 takes and the model
    suite to-the-end is unchanged; refine when live's 5 takes land, REQUESTS "skasm 12-03 16:31"). Worktree skasm-cs105:
    commit 2929cc81be on 0cf0bde5 (queued): surfacing.rs energy_patch + bspline_basis + PROVISIONAL_ENERGY_FIT
    (1 Normal: μ 1.9355, |Su| 2.454, |Sv| 1.005; 2+: 1.4924, 2.051, 1.0072): 5x5 bicubic over the points' box
    + 0.1% diagonal, min ∫|Suu|²+μ|Suv|²+μ²|Svv|², points hard, Su/Sv = rotation-arc frame x/y times the sizes; used
    when a Normal is in-plane and points + 2·normals <= 12, else the old thin-plate path. Areas 1367.2 (live 1360.625,
    was 1218) and 1325.5 (live 1327.968). Kernel test fit_surface_turns_onto_a_normal_in_its_plane tightened (1%, box).
    Mac: kernel surfacing 14/14, features_c constrained ok. UNCOMMITTED fix: clippy collapsible_if -> let-chain at
    surfacing.rs:414 (`git commit --amend -a` it). Mac run /root/tmp/skasm/mac-cs105c.out (bg) also runs the suite doc
    c2-constrained-surface (the only parity doc with the feature; its Normals are empty so the path can't move it;
    baseline e7c0e9cb 4/5, first diff a WARNING). Then: re-run clippy -p noshape-kernel on the Mac, `rm .suite.sh`,
    land.sh from skasm-cs105 (folds 0cf0bde5), and a docs-only TICKETS note on CONSTRAINED-SURFACE-NORMAL-EDGE naming
    the constants provisional. Analysis + scripts: /root/skasm-scratch/cs105/ (NOTES.md, kkt3.py, ship.py).
  - NEXT (lead 16:4x): lowest sketch family in qa's latest suite (e7c0e9cb, my compare /root/tmp/skasm/uipcmp-e7c0.txt):
    sketch-used 0/18, all at step 49 (top face Area ours 1873.003 vs live 1867.077); then sketch-hover 1/12 (step 6
    point positions ~0.35-0.7 mm off). Both look like click pixel quantisation: our points land at other sub-pixel
    places (ours 40.0984/50.3699 vs live 39.9423/49.9753), so our camera framing after Sketch-on-Top differs from live's
    at sub-pixel level (spline maths are not it). r70 (vibex8, /root/tmp/skasm/r70.out, bg) replays sketch-used-click-line,
    -box-select-window, sketch-hover-over-a, -circle-states, -defined on worktree skasm: check whether they still differ
    today, then compare our sketch view's world-per-pixel and origin pixel with live's recording (feel first).
  - qa 12-03: measure check 17/20 on green 38113fd84; mmq-14 is the spline reach (in 5cd1de87, not landed then).
  - live a5fcab8a: EXTRUDED-CIRCLE-FRAME rows. Drop circle#14's allowance in measure_matrix_tests.rs when core lands it.
  - Mac rounds: /root/tmp/skasm/mac-t1NN.sh (t130 End cap round, t132 model suite); run
    `NOSHAPE_RB_HOST=mac tools/tiers/rb.sh bash -c "$(cat /root/tmp/skasm/mac-t1NN.sh)"`; touch -c edits first.
    vibex8 is fine for builds when no qa timing run holds it (checked 13:23); lead: don't queue behind own Mac run.
  - ASM-INSERT-DROP-ANCHOR-SPLINE-PART parked P3 (431fcebfb3: harness canvas width + live's Parasolid loose box, which
    neither OCCT box reproduces). Delete face 2 parked.
- Mac script: /root/tmp/skasm/mac-t77.sh (T dir falls back to ~/tmp/skasm off the Mac). vibex8 crate tests:
  /root/tmp/skasm/x8-g1.sh pattern. Replays: uipr2.sh on vibex8 (r67 last).
- qa had filed no sketch rows from depth batches 98-111 by 00:00; the measure P1 comes first now.
