# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-03 08:35 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- 12-03 08:35 RESUME HERE (newest; the only current block; older blocks are in the archive).
  - Moving thread (lead 08:3x): fresh thread pinned to Bbedward. Ids only from /root/lead-scratch/roster.md.
  - LAND STATE: the stack + core6 are ON MAIN (rebased: d750934028.. -> 78d1e3632f, f5f3c39394, 245b5307f7).
    core7 080e1173 (Cut list override with no Column; Isoparametric Select point) is QUEUED, not on main yet. On its
    land: tell psui (rc56 CompositeInfo member names, cl100/iso72 engine side are on main).
  - MEASURE MATRIX P1: commit 7347ec4eae on branch skasm-core7 (worktree /root/projects/noshape-wt/skasm, on top of
    core7), NOT LANDED YET. "Measure reads live's axis rows and quick line, opens in a sketch, arcs read Radius, the
    Origin measures nothing": measure.rs (quick_line = live's isDistanceMeasureInCircularContextType rule; cone/torus
    axes; sphere Center dist; Line+Center "Intersection angle"; round_row Radius/Diameter by length; Origin filtered),
    menus.rs (panel opens in a sketch via sketch_panel_measurement; Point/Center label + 3 rows; axis icon names
    svg-icon-{X,Y,Z}LinearLimitMin/Max, XYZ-Icons-Along{X,Y,Z}), sketch.rs (regions in sketch_measure_key, mixed
    fallback), features_a T1 an_arc_measures_its_radius_and_the_origin_measures_nothing, measure_feel "two circles"
    gap (retake asked in live/REQUESTS.md 07:59).
    - Count: 133/443 (vibex9 t98, ~/tmp/skasm/t98m.txt; JSONs ~/tmp/skasm/mm-ours, local copy /root/tmp/skasm/mm-ours).
    - Pre-land run x9-t99 (log /root/tmp/skasm/x9-t99.log, vibex9 ~/tmp/skasm/t99s.txt): model measure 5/5, psui
      measure 29/29 ok; psui sketch 856 ok, 4 FAILED: a_model_face_picked_in_a_sketch_lights_its_feature,
      a_text_right_clicked_inside_a_letter_has_edit_text, model_picks_in_a_sketch_read_as_outside_it (likely mine:
      sketch_measure_key / mixed fallback / panel in a sketch), sketch_hover::a_shown_circles_centre... (known Linux
      fail, psui's). DO NOT LAND 7347ec4eae until the first 3 pass (check them on origin/main first). Then
      `git fetch -q origin && git diff --name-only origin/main | xargs touch -c`, land.sh from worktree skasm.
  - NEXT RULE GROUP (classifier /root/tmp/skasm/mmcmp.py, now icon-aware on both sides; `python3 mmcmp.py "<class>" N`):
    443 = 133 match, 169 ours quick empty, 130 quick ok/panel differs, 7 quick names differ, 2 values, 2 order.
    - 98 of the 169: EVERY selection in context "sketch" (Sketch 10 open) reads ours quick [] and a STALE panel
      (s-arc#4 arc alone: panel "Min dist 87.115, X -65 Y 58..." for #4 and #9 alike; live Radius 12). So in the
      harness the sketch picks don't reach ed.selection, or the readout/panel cache key doesn't change. Start: run
      MEASURE_SEL="s-arc#4" with a temporary eprintln of ed.selection / model_selection / sketch_measure_key after
      select() in measure_matrix_tests.rs measure() (drop before commit); check Matrix::sketch_pick and that
      open_sketch's sketch == the pick's FeatureId (own()).
    - 29 mate connector pairs (part studio) + 6 in sketch; 18 whole part pairs; 12+6 origin pairs: ours empty. Live
      reads e.g. MC + arc -> Min/Max/Center dist; arc + whole part -> the arc's own rows (Radius, Center, Length).
    - Then the 130 panel-only diffs (Max dist sub-row sign: live (10,-10,-20) vs ours (-10,10,-20); ellipse rows).
  - Still open: END-CAP-OFFSET, cs105 parametric fit, sw93-scale-flip; Delete face 2 parked (IMPELLER-HALTER-F29-MITRE).
  - RUNNING: only x9-t99 (rb.sh on vibex9, bg in the old thread; it ends by itself). No units, no waiters, no crons.
  - Hosts: vibex9 for builds/matrix (49 GB free 07:xx); Mac slot ok; vibex8 held for qa timing: don't build there.
    Scripts: /root/tmp/skasm/x9-t98.sh (full: core lib, model, clippy, matrix with MEASURE_MATRIX_OUT, psui measure).
    Matrix test: part_studio::sketch::ui_tests::measure_matrix::the_measure_matrix_matches_lives_files (--exact,
    --nocapture); env MEASURE_MATRIX_OUT, MEASURE_SEL. Live files: copy to /root/tmp/skasm/mm-live.
- Mac script: /root/tmp/skasm/mac-t77.sh (T dir falls back to ~/tmp/skasm off the Mac). vibex8 crate tests:
  /root/tmp/skasm/x8-g1.sh pattern. Replays: uipr2.sh on vibex8 (r67 last).
- qa had filed no sketch rows from depth batches 98-111 by 00:00; the measure P1 comes first now.
