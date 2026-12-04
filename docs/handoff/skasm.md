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
    In flight (12-04 03:57 UTC), worktrees under /root/projects/noshape-wt/ (lead told of every QUEUED):
    - QUEUED, not yet landed: e03338fe circle-circle; 1788af3a qbubble; e3167a4f skasm-frames (Frame tangent run ->
      closed composite, arc-axis revolve; fr121 12/12); 951beada skasm-textmid (a text clicked within 9 px of its
      middle line shows Construction: SketchEditor.text_middle_click, set in the Select release on a text, read by
      construction_shown; test a_text_clicked_on_its_middle_line_shows_construction_a_stroke_doesnt; Mac 291/291 +
      clippy; lead: landed on Mac tests, replay after, fix forward if it fails); b3c6a535 over-d s73 reader artefact
      (in this skasm-handoff stack).
    - skasm-glyphtgt (uncommitted): glyph elements marked glyph:<icon>:<cid> (sketch.rs ~6122, ui_script::mark) +
      app ui_script target {"constraint_glyph": "horizontal"} (before "px"); local scenario edit of
      skdim18-delete-horizontal-glyph step 9 adds "constraint_glyph": "horizontal" next to live's px. Why: our view
      frames the sketch ~190 px left of live's (our line (1129,510)-(1229,541) window px vs live (1323,512)-(1417,540);
      shot /root/skasm-scratch/glyph/09.png, window at screen (242,90)), so live's px click hits nothing. Replay on
      vibex9 queued (log /root/tmp/skasm/glyphtgt.log), Mac clippy (mac-t146.out). If both pass: commit the code
      (land from skasm-glyphtgt), the scenario edit lands alone from skasm-handoff.
    - Replays (uipr2.sh; uipr3.sh = + NOSHAPE_UI_SHOTS, shots named by step so one scenario per run):
      vibex9 task: textmid (sketch-hover-text-states + text23-hover-select from skasm-textmid, log textmid.log) then
      famc (fam-c.list, log fam-c.log); vibex8: famd (fam-d.list, fam-d.log). vibex8's slot was jammed (qa compat
      00:32, t2 nightly 01:12): runs timed out after 2 h queued; lead 03:2x: use vibex9's slot too, tickets <= 90 min.
    - Family ranking (next sketch family by pass rate, lead 12-04): candidates sk28, sk38, sk39, sketch-key,
      sketch-line (97 takes, lists /root/tmp/skasm/fam-{a,b}.list; rest after part A: fam-c/fam-d). sk28 so far 17/23
      (752/826): fillet-four-corners s21 / offset-loop-drag s35 / offset-loop-typed s41 / transform-dimensioned s19
      selection count, offset-box-ui s25 focus, offset-circle-typed-drag s16 OFFSET vs our COINCIDENT. Already done:
      skdim18+sketch-dim (dims), sketch-hover/-used (r71), fr121.
    Open:
    - over-d: 11-28 s65 shift-click added the third pick, live today clears it (live rerun rt/out/hover-d-jfu{,2});
      s73 marked. Replay over-d once b3c6a535 is on main, then recheck s100 + 107.
    - text-states s35 / construction-btn-1203: live's text = 5 construction lines round the laid-out text (bottom,
      top, left, right, vertical mid-width "center"); the button follows the picked sub-entity. Live's HH click hit
      (38.13,4.27) in the gap between the H's, 0.02 mm from the centre line, yet cbx-top-pt's runner click 0.05 mm off
      selected nothing. Our 9 px rule may need tuning after the textmid replay.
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
