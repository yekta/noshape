# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-03 15:41 UTC. Read docs/DECISIONS.md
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
    In flight (19:56 UTC), each in its own worktree under /root/projects/noshape-wt/:
    - skasm-notsolved: QUEUED 686b135c (over-d s38: a Fix in an over-defined sketch keeps "Sketch could not be
      solved."; test an_open_sketchs_state_follows_its_constraints). Lead told.
    - skasm-qbubble: COMMITTED 283a0c1c, NOT queued. Stacked on 86b749f4 (a cherry-pick of 686b135c). Land it only
      after 686b135c is on main (git log origin/main | grep "a Fix in an over-defined"); the rebase then drops the
      copy. What it does: Q clears the bubble, and it stays away while the sketch's constraint count is unchanged
      (behaviors.rs ui.not_solved_closed_at; update_conflicts in sketch.rs). Live over-b s59 and over-d s92: 2 of 2
      takes clear it on Q although the sketch stays over-defined; the next dimension brings it back (over-b s70). The
      test is the Q steps in an_open_sketchs_state_follows_its_constraints. vibex8 run green (8 filtered tests),
      clippy clean.
    - skasm-planebehind: UNCOMMITTED; Mac run in progress (whole psui lib + scene lib + clippy). Watcher task
      bzgn04fyz; results in the Mac's ~/noshape-host/skasm-tmp/pb.txt, pbs.txt, pbclip.txt
      (`ssh mac`; script /root/tmp/skasm/mac-pb.sh). What it does: SceneOptions.sketch_plane
      (scene builder.rs) makes the open sketch's own plane fill pick_through, so picks reach what is behind it. It is
      set and cleared beside opts.editing_sketch in sketch.rs. Live: construction-states s20, over-d s96 and every
      hover at (-40,-30) in over-b and over-d light or take the Front plane (JCC) through Top. sk35 is no
      counterexample: it presses n (view normal) first. New test: sketch_hover_feel_tests
      the_plane_behind_the_sketchs_own_plane_lights_and_takes_a_click. Lead: it must keep
      a_click_on_the_right_planes_outline_picks_it_for_the_dimension (live sketch-fully-defined s12: the click at
      (38,10) selects line JFN and the Right plane JEC). If that test fails, fix it toward the live take.
      If green: commit "skasm: picks go through the open sketch's own plane to what is behind it, as live" and land.sh.
    - skasm-pointselect: UNCOMMITTED; vibex8 run in progress (task btp7m3tk7 -> /root/tmp/skasm/ps.out; script
      mac-ps.sh, menu tests + clippy). What it does: Select ▸ shows the related rows only when the selection contains a
      curve (sketch.rs Select submenu, curves_selected). This is r71b's only diff: in sketch-used-select-submenu-arc
      s83, live's "used arc" is the arc's midpoint used as a point, so Select ▸ shows 1 row (live answer
      live/skasm/used-arc-select-1203). Ours takes the same used point. Test a_points_select_submenu_has_only_create_selection
      (sketch_ui_tests). If green: commit and land.sh.
    Open:
    - defined/face/plane s55 (live places no dimension; every such take has a Text): LEAD RULING keep ours. Once live
      answers REQUESTS 17:30, mark the 3 rows with "live_defects" (steps from 55, keys sketch.dimensions + focus).
      over-d 107 (a dimension on a fully Fixed construction line): match live's capture.
    - over-d s100: live shows "A constraint must involve som…" (Fix with 3 picks incl. the Front plane); ours shows
      nothing. Check after planebehind lands (the plane pick changes that step).
    - over-b s74: live slides a Fixed construction line's start to make it 30 long in the over-defined sketch; ours
      doesn't move it (the solver). Open.
    - over-c s50: live doesn't take a new rectangle line in an over-defined sketch holding a Text; REQUESTS 17:30
      item 6. Item 5 (plane behind) is now answered by the takes above.
    - over-a s54, text-states s35 (live sketch.tool "Construction", ours null): recorder quirk; candidates for
      "reader_artefacts" on key sketch.tool.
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
