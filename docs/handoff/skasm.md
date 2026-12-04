# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-04 06:12 UTC. Read docs/DECISIONS.md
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
    In flight (12-04 06:12 UTC), worktrees under /root/projects/noshape-wt/ (lead told of every QUEUED):
    - LANDED: aaa06b91 textmid (text middle-line Construction). Replay on main: text23-hover-select s24 selects (the
      textmid-build empty selection was flaky); its readout 46.429 vs live 46.430 mm2 (glyph outline area) left open.
    - QUEUED 604e25df skasm-glyphtgt: ui-script target {"constraint_glyph": "horizontal"} (glyph:<icon>:<cid> marks,
      README row). QUEUED bdd3cec0 skasm-handoff (4 commits: over-d s73 mark, 03:57 handoff, text-states s35-51 marks
      per live's 12-04 rerun (s35 selects nothing; 52/52 compare-only), skdim18 step 10 ours_on constraint_glyph).
      Requeue from skasm-handoff with these in the stack if they haven't landed.
    - Family ranking DONE (fam-c 34/37, fam-d 30/37 + sk28 partial): sketch-line 16/22, sk28 17/23 (11-30 numbers),
      sketch-key 20/22, sk38 12/13, sk39 13/14. Next: sketch-line, then sk28.
    - SKETCH-LINE MIDPOINT BUG (worktree skasm-linemid, uncommitted, = all 6 sketch-line fails: on-line-mid-i..v,
      started-on-line-off-midpoint-1mm): whole-pixel clicks draw the line (-19.8263,10.0508)-(20.1017,10.0508), its
      midpoint at x 0.1377, 0.50006 px (0.275365 mm/px) right of the Origin's vertical; the Origin-alignment x line
      crossing (OnCurve + VerticalWith ORIGIN) survived sketch_mode.rs's on_mid filter (`> world_per_px * 0.5`) and beat
      the midpoint: COINCIDENT + VERTICAL; live MIDPOINT (+ PERPENDICULAR / VERTICAL per the held-line rule), its line at
      x 0.1377. Fix in the worktree: the filter is `> self.world_per_px` (a crossing within a pixel is that point) +
      test a_midpoint_half_a_pixel_off_the_origins_vertical_stays_a_midpoint (starts at x 0, 0.07, -1). Running:
      vibex8 sketch_mode:: tests + clippy (log /root/tmp/skasm/t148.out), vibex9 replay of the 9 midpoint takes
      (linemid.log; incl. 3mm/12mm/from-midpoint as guards). Both green: commit, land from skasm-linemid.
      (Model probe: exact clicks already gave Midpoint at any zoom; sk31_an_alignment_crossing_beats_a_midpoint is 1 mm.)
    - sk28 replay of all 26 on main 06ce6c66 running on vibex8 (log /root/tmp/skasm/sk28.log, list sk28.list).
    - sketch-key-a s7 (3pt arc, iso view, third click (10,6)): ours snaps to the semicircle (ARC3_SEMICIRCLE_PX 7.9,
      screen gap ~7.4 px by the take's at px), live draws a free arc; reversed-sides (10,-6) ~7.8 px snapped. Asked
      live to rerun key-a 2-3x; mark it if it varies.
    - sketch-key-t-after-line: s10 live reads Length 19.962 for the Tangent tool's one pick, ours none
      (readout_entities uses picks only for Dimension; make it Dimension | Constraint(_), check
      sketch-constraint-refusals s50/s79 stay null). s11 click (30,10) keeps our pick, live drops it: likely our hover
      is the Front plane (ortho ray through (30,10,0) along (-0.433,0.75,-0.5) meets y=0 at (35.8,0,6.7)); in a
      constraint tool the plane becomes an external entity Tangent can't take, so tool_down returns before clearing the
      picks. Verify (plane half-size?) then: an unfitting model reference clears the picks like an empty click.
    Open:
    - over-d: replay once b3c6a535/bdd3cec0 is on main, then recheck s100 + 107.
    - Dims: sketch-dim-arc-angle replay once live's e64803af is on main.
    - over-b s74: live slides the Fixed construction line's start to 29.8 (solver on an unsolvable sketch). Open.
    - sketch-hover-defined: replay once live's 1399bad3 is on main; drop its live_defects.
    - After the lands: rerun r71a/b (/root/tmp/skasm/r71?.list).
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
