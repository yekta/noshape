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
  - Sketch family (lead 16:4x: lowest in qa's suite, feel first). r71a (14 sketch-hover/-used, worktree skasm, vibex8,
    ~/tmp/skasm/uip-r71a; local copies /root/tmp/skasm/ours-h*.json): 5/14, 636/841. r71b (16) was still running on
    vibex8 at 18:4x, out /root/tmp/skasm/r71b.out, its states in ~/tmp/skasm/uip-r71b: read its result lines next.
    Live states: tests/ui-parity/live/<name>.json. Request filed: live REQUESTS "skasm 12-03 17:30" (items 1-6).
    - defined s55 / face s55 / plane s55 (live places no dimension; ours does): every such live take had a Text in
      the sketch (~150 placements without a Text never failed). LEAD RULING: keep ours; once live's capture confirms
      the Text, mark the 3 rows with "live_defects" (tests/ui-parity/README.md; steps from 55, keys
      sketch.dimensions + focus). over-d 107 (dimension on a fully Fixed construction line, live: none) may be a real
      rule: match live's capture (refused, or driven/red).
    - over-d s38: FIXED, not landed. Worktree skasm-notsolved (off main, uncommitted): sketch.rs constraint path
      keeps "Sketch could not be solved." when a constraint is added and the sketch still fails (live: Fix keeps the
      bubble in all 5 takes); the test is an_open_sketchs_state_follows_its_constraints (a Fix on an end, then mod+Z).
      Mac run: /root/tmp/skasm/mac-ns.sh -> mac-ns.out (psui sketch_ui_tests + clippy). If it's green, commit and land.sh.
    - over-b s60: live clears the bubble on Q (also Delete, mod+Z) and does not raise it again on the next Fix (s65);
      ours keeps it while the sketch is unsolved. Rule unclear (does live raise it only when an edit newly fails?).
      over-b s74: live slides a Fixed construction line's start to make it 30 long in the over-defined sketch; ours
      leaves it where it was (ours solves nothing in an over-defined sketch?). Both are open.
    - construction-states s20: live's click on empty Top at (-40,-30) ADDS Front plane (lying behind Top there; sketch
      clicks are additive). Ours clears the selection: our own sketch plane is muted in the pick (behaviors.rs
      sync_pick_filter own_plane -> i32::MIN) but still covers what is behind it in the pick buffer. sk35 s57 at (5,-6)
      (Front also behind) picked nothing in live, so the rule is unclear: live request item 5. No code yet.
    - over-c s50: live doesn't hover or take a new rectangle's line at (-35,0) in an over-defined sketch with a Text;
      ours selects it. Request item 6.
    - over-a s54, text-states s35 (live .sketch.tool "Construction", ours null): recorder quirk (text23-hover-select
      selects a text with it unlit). Candidates for "reader_artefacts" on key sketch.tool, which would let the comparison
      continue past them.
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
