# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-03 23:11 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- 12-03 17:27 RESUME HERE (newest; the only current block; older blocks are in the archive).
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
  - 12-03 16:3x: TAB-DRAG-DROPS-AFTER closed as the scenario's: r69 tab46 18/18 + doc-tab-drag-reorder 2/2; QUEUED
    4b4c6270 from this worktree (tab46 drags without "edge", row closed). Mac: app workspace_tests 21/21.
  - cs105 QUEUED 7897e1a1 from skasm-cs105 (folds 0cf0bde5): surfacing.rs energy_patch: 5x5 bicubic over the points'
    box, min ∫|Suu|²+μ|Suv|²+μ²|Svv|² (live's energy, exact on all 8 takes), points hard, Su/Sv at the Normal's point;
    μ and the turned tangent's size are PROVISIONAL power laws of the aspect along the Normal (provisional_energy_fit),
    fitted to live/skasm/cs-bspline-1203 + cs-bspline-vary-1203: area vs live row1 −0.20%, both −0.20%, sq +0.66%,
    wide +1.01%, yedge −2.19%. Mac kernel tests + clippy green; c2-constrained-surface unchanged (4/5, no Normals).
    TICKETS note eaf05a36b2. Open: live's μ rule (it isn't any integral ratio of the final surface), its knot
    refinement toward the Normal (yedge 7x4, sq 5x6), the z5 take (tilted points, untested). Scripts
    /root/skasm-scratch/cs105/ (ana5.py identifies μ/tangents per take, sim.py/rule.py replay our rule). After the land:
    keep CONSTRAINED-SURFACE-NORMAL-EDGE open (provisional).
  - Sketch family (lead 16:4x: lowest in qa's suite, feel first). r71a (14 sketch-hover/-used): 5/14, 636/841;
    r71b (16 sketch-used): 15/16, 1451/1454. Local copies of ours: /root/tmp/skasm/ours-h*.json; r71b states on vibex8
    ~/tmp/skasm/uip-r71b. Live states: tests/ui-parity/live/<name>.json. Our recorder records no hover: compare live's
    "hover" by hand.
    In flight (12-04 00:34 UTC), worktrees under /root/projects/noshape-wt/ (lead told of every QUEUED):
    - QUEUED, not yet landed: fdfcc798 planebehind; 7890deba neg; aacd2b54 live_defects; e03338fe circle-circle
      reader_artefacts; 1788af3a qbubble; 685e5d7d + next (skasm-handoff: 14 ec123/ft63 seeds remembering
      "Rectangular tube", glyph seed show_constraints, over-a s54 reader_artefacts sketch.tool); e3167a4f skasm-frames
      (0118ba21 + f7928eb0: Frame tangent run -> CLOSED composite of unnamed segment bodies via
      refgeom::make_composite; sweepable fails only PAST the centre of curvature and an arc whose profile just
      reaches its axis is revolved (OCCT pipe gave volume 0); tests a_tangent_run_of_a_blocks_top_loop_is_a_closed_
      composite + "arc r10" case (2261.9467 mm³, 3 cyl + 6 planes); Mac 36/36 incl. T2, clippy clean; replay rfr4:
      fr121 family 12/12, 234/234). rframe3: ec123-perp + both ft63-groups-overlap match.
    - Dims family: part 1 35/37, part 2 35/37. Left: skdim18-delete-horizontal-glyph s13 (glyph row 20.5 px off the
      midpoint vs live ~17; needs a shot of ours), sketch-dim-arc-angle (live re-recorded it, QUEUED e64803af: p3
      (10,4), arc centre (9.92,-9.69) r 13.87, d picks at (5,3.11) select then deselect, no dimension): replay it
      when e64803af is on main. Lead 12-04: next after fr121 is dims part 2, then the next sketch family.
    Open:
    - over-d s100 + 107: live refuses the 3-pick Fix ("A constraint must involve something from the sketch", 8 FIX),
      ours adds 3 FIX; 107 (Dimension on the line: live no edit box, ours "Sketch could not be solved" + box) follows
      from it. Recheck once fdfcc798 planebehind is on main.
    - over-b s74: live slides the Fixed construction line's start to 29.8 so it measures 30 in the over-defined
      sketch; ours keeps 39.8 (solver on an unsolvable sketch). Open.
    - text-states s35: live/skasm/construction-btn-1203: after clicking inside the first "HH" (about (38.1,4.8)) the
      Construction button really is pressed (is-active), but text23-hover-select s24 (click mid "NOSHAPE") isn't.
      REQUESTS 12-03 23:5x asks live for both texts' isConstruction + button class. Ours shows nothing for a text.
    - sketch-hover-defined re-recorded by live (QUEUED 1399bad3: d pick (5,-10), placement (5,-16)); -face/-plane not
      (Text box opens no dialog in live today). Replay -defined when 1399bad3 is on main; drop its live_defects.
    - After all of these land: rerun r71a/b (vibex8, /root/skasm-scratch/bin/uipr2.sh, lists /root/tmp/skasm/r71?.list).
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
