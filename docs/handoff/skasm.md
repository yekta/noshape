# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-03 15:41 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- 12-03 15:41 RESUME HERE (newest; the only current block; older blocks are in the archive).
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
  - r68 done: 9/11, the 5 rows closed (a4ed072539). TAB-DRAG-DROPS-AFTER (filed there) is the scenario, not the app:
    live's newer runner ignores "edge" on a doc_tab and drops on the tab's centre (dragPx x 179; the old
    doc-tab-drag-reorder take dropped at x 85, the left edge, and live put it before). Our rule (left half before,
    right half after) fits both. Fix: tab46's two drags without "edge" (fixed copy /root/tmp/skasm/tab46-fixed.json; also
    copied UNCOMMITTED into worktree skasm's tests/ui-parity: `git checkout --` it there before any land.sh). r69
    (vibex8, /root/tmp/skasm/r69.out) replays tab46 + doc-tab-drag-reorder with it; if both match, land the json and
    close TAB-DRAG-DROPS-AFTER as the scenario's, docs-only from this worktree.
  - cs105 live answer: /root/onshape-research/live/skasm/cs-bspline-1203/ (csb-out.json). Live: bicubic 5x5 poles,
    knots [-a x4, 0, a x4], u = x, v = y over the points' box +0.05 mm, the face the whole patch; NOT exact
    interpolation ((0,0,10) misses by 0.085 mm), corner tangent Su (0,0,-2.46), Sv (0,1,-0.23); row2 = row1 turned
    half about x 20, z 10. Prototype /root/skasm-scratch/cs105/bsp.py (min thin-plate energy + Hermite tangent t):
    x/y poles close, z off; t 2.2 gives area 1350.6 (live 1360.625) but poles 6 mm off. Next idea: weighted
    least-squares (points + normals as penalties) instead of hard constraints, to get live's 0.085 mm miss.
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
