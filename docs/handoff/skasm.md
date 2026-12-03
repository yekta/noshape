# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-03 01:05 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff) and land it alone as a docs-only commit (land.sh from that worktree). This copy waits
  for land35 to land (it carries older handoff commits); then rebase on origin/main, commit, land. The code worktree's
  copy of this file is stale: never commit it there.
- 12-03 02:11 RESUME HERE (newest; supersedes the 00:59 block below where they differ).
  - Queued: f8c716cf (measure-matrix harness + starts' "Sketch N edge through [x, y, z]"), carrying skasm-fill 9533b8b4
    and gusset c426d375. Watch: `git log --oneline origin/main -600 | grep "measure matrix harness"`. When on main: land
    skasm-mirror, then skasm-verro (steps in the 00:59 block; the worktree must be clean first).
  - Worktree skasm is on branch skasm-core5 (from origin/main), UNCOMMITTED: core's 5 rows from qa's 96-106 rerun (TICKETS
    rows 17-21) + the lead's 2 extra rows. Mac t81 was running (log /root/tmp/skasm/mac-t81.log: model --test all, custom,
    clippy model-core/custom/model). If green: commit code ("skasm: ..."), then TICKETS as its own commit, land after
    f8c716cf is on main.
    - BRIDGING-CURVE-VERTEX-TANGENT: fixed in crates/custom host query.rs adjacent(): a SketchVertex that ends an open
      curve is next to that curve. T1 features_b::a_bridging_curve_at_line_ends_matches_their_tangents (green on x8).
    - BOUNDARY-SURFACE-MATCH-TANGENT (also the lead's extra row 1): surfaces.rs boundary two-profile loft passes the row's
      uReference/vReference to solid_a::match_faces (now takes the chosen refs). T1
      features_b::boundary_surface_match_tangent_meets_its_faces: ours 1276.65 mm² vs live 1272.7712 (asserted within
      5 mm²; flat ruled = 1264.9). Curvature goes through the same path; batch 101 has no live numbers for it.
    - PROJECTED-CURVE-TARGETS: curves.rs project_curves: a curve missing the targets gives nothing; projected edges along
      the direction and duplicates dropped; Two sketches takes a feature-list sketch (Reference::Sketch). T1
      features_b::projected_curves_as_lives_pc104 (first case green on x8; the rest untested before t81).
    - LIVE-FAILS-OURS-OK: Frame trim: frames.rs cut_lengthwise = std's FRAME_LENGTHWISE_TRIM ("Trim produces start face
      adjacent to an end face."); T1 sheetmetal_frames::a_frame_trim_along_the_member_fails_as_std (green on x8).
      Draft dr99-pl-flip is psui's: live's "Opposite direction" click hits Switch face (alongPull), ours hits the angle's
      flip (feature_dialog.rs ~3055 mark_first); our geometry fails like live with alongPull off
      (T1 features_a::draft_parting_line_with_no_face_on_its_side_fails, green). Tell psui.
    - END-CAP-OFFSET-ERROR: NOT fixed (attempt reverted). 8020 1001 outer wire: OCCT offset_wire_2d Intersection fails at
      0.5-2 mm; Arc join works (2 mm: 753.4 mm², live 4072.051/5 = 814.4 mm², slots closed, 18 faces); offset_faces and
      offset_shape on the extruded cap give a null shape. Needs a sharp-join offset with loop removal (kernel/bool).
      Report to the lead as such.
    - Lead's extra row 2, cs105-normal-edge s32 (Constrained surface, Normal = an edge along x at a top corner): NOT
      fixed. kernel surfacing.rs fit_surface is a heightfield over the points' plane; thin_plate_grid errs "a point
      normal is parallel to the fitted surface". Live: OK, 1360.625 mm², box x -0.41..40.06, y -0.15..30.05,
      z -3.03..10.22. Needs a parametric fit with derivative constraints. Add a TICKETS row (core/skasm).
  - Measure P1: live's matrix files still not on main (live records until ~04:30); the T1 rules table starts from them.
- 12-03 00:59 RESUME HERE (newest). Read this block and the P1 block below it.
  - HARNESS DONE, branch skasm-measure (worktree skasm), commit "skasm: measure matrix harness…" (not landed; land it
    with the first rule fixes): crates/part-studio-ui/src/part_studio/measure_matrix_tests.rs (mod measure_matrix in
    sketch_ui_tests.rs), test the_measure_matrix_matches_lives_files. Reads starts.json "measure-matrix" + every
    docs/parity/measure-matrix-live-<kind>.json; Part Studio selections first, then each sketch's with it open; each
    selection from an empty selection; quick = state measure.readout (panel closed), panel = ui.measure_panel_state
    items (panel opened with "["). CHECKED (kinds enforced) and GAPS ("<kind>#<i>") consts start empty: a file is only
    reported until listed. Env: MEASURE_MATRIX_OUT=<dir> dumps measure-matrix-ours-<kind>.json; MEASURE_SEL filters.
    Also crates/ops ui_parity.rs: "Sketch 5 edge through [x,y,z]" (sketch_line_through) + T1
    a_starts_revolve_axis_is_its_sketchs_line_through_a_point (ops ui_parity:: 14/14 green).
  - LIVE'S FORMAT (adopted, live 12-03 00:4x): {"kind", "selections": [{"context": "part studio"|"sketch", "picks":
    [...], "quick": [...], "panel": [...]}]}; extra pick kinds "whole part" {"part": "Part 1"} and "sketch region"
    {"at", "sketch"}; planes Top/Front/Plane 1; "origin"; "Mate connector 1". Live's files land part by part (live
    tells me); draft start /root/live2-scratch/l24/mm/start-mm.json.
  - Test run: /root/tmp/skasm/x8-m2.sh on vibex8 (rb.sh), output vibex8 ~/tmp/skasm/m2p.txt, dump ~/tmp/skasm/mm-out/.
    UNCOMMITTED test inputs in worktree skasm (NEVER commit): tests/ui-parity/starts.json = main's + the draft start
    (restore: cp /root/tmp/skasm/starts-orig.json tests/ui-parity/starts.json, or git checkout it) and
    docs/parity/measure-matrix-live-sample.json (my guesses, delete before committing).
    x8-m1 findings (ours): whole part showed the previous selection's line (measure_last_line kept when
    selection_measurement is None for a Body: likely bug, check live's "whole part" file); mate connector + face, and a
    sketch region, read nothing; sketch-context panel was empty (fixed in the harness: x8-m2 checks it).
  - NEXT: when live's files land: run the harness with the dump, fix rules in model-core measure.rs (measure_with /
    measure_shapes / quick_line / row_type) row by row, list each fixed kind in CHECKED. Read live's files and sources
    with python/grep printing only the needed fields (lead 12-03: context grew too fast).
  - skasm-verro now has 2 commits: d3115dfe67 + "the read-only version test waits for each regeneration" (t77: the test
    failed in the full psui run under load, passed alone in t78). Mac t79 GREEN (dialogs:: 47/47, clippy psui clean).
  - LANDS (lead 12-03 01:0x): skasm-mirror (MIRROR-FEATURES-ORDER, t74 green) once skasm-fill 9533b8b4 is on main
    (`git log --oneline origin/main -600 | grep "three-point arc's centre"`; background watch b1e7jkj1g was on it):
    worktree skasm must first be clean: restore starts.json (git checkout tests/ui-parity/starts.json), move the
    sample file out (mv docs/parity/measure-matrix-live-sample.json /root/tmp/skasm/), then git switch skasm-mirror,
    rebase origin/main, TICKETS MIRROR-FEATURES-ORDER [x] own commit, fetch + touch -c, dup check, land.sh. Then
    skasm-verro: rebase on origin/main (after mirror lands), TICKETS VER-FEATURE-DIALOG-READ-ONLY [x] own commit,
    land.sh. Report each land (<=5 lines). Back to skasm-measure afterwards (re-copy the inputs to run the harness).
  - x8-m2 (harness rerun with panel rows read directly) was running on vibex8 at 01:0x: log /root/tmp/skasm/x8-m2.log.
- 12-03 00:24 (P1 block, still valid; its STEP 1 is done above).
- P1 FROM THE USER (lead 12-03 00:0x), now my main task: MEASURE-MATRIX. The quick readout for two picks sometimes
  shows the wrong quantity (live a length, ours an angle). Make ours match live for every entity kind x kind, in the
  Part Studio and in a sketch, singles and some triples. Code: model-core regen/measure.rs (measure_with,
  measure_shapes, quick_line, row_type); the UI's 3+ sketch-curves "Length" total in part-studio-ui
  part_studio/menus.rs selection_readout (~l.1326); the in-sketch readout is scene sketch_mode.rs
  SketchEditor::selection_readout (~l.4795); sketch + model picks: part_studio/sketch.rs update_sketch_mixed_measure.
  psui's measure_feel_tests show the UI side. Tell psui if a fix touches the quick view's UI. Tests on the Mac.
  - LIVE'S FORMAT (live 12-03): start key "measure-matrix" in tests/ui-parity/starts.json (its feature list lands with
    part 1). Files docs/parity/measure-matrix-live-<kind>.json, one per entity row. Entity = {"kind", "at": [x,y,z] mm,
    + "sketch"/"plane"/"feature" where relevant}. Per selection: picks in order A, B(, C); quick readout rows
    [{name, value, units}] in order; then the Measure panel rows in order. Both pick orders for mixed pairs whose rows
    can flip (point/line/plane), A->B for the rest.
  - STEP 1 (next): dump harness crates/ops/tests/measure_matrix.rs (python3 tools/tiers/merge-tests.py . after adding).
    Plan: build_start(ctx, path, &starts["measure-matrix"]) (noshape_ops::ui_parity), ctx.open(path)?.regenerate(tab,
    None) -> RegenResult; resolve each pick by kind + "at": vertex/edge/face = nearest body vertex/edge/face within
    0.01 mm (k::make_vertex + k::distance; names body.vertices/edges/faces -> Reference::Vertex/Edge/Face); "plane" ->
    Reference::Plane(DatumPlane); origin; sketch entities = nearest in the sketch's SketchData (feature param
    "sketch", ParamValue::Sketch; Curve2::closest, to_local via display.sketches[].frame) -> Reference::SketchEntity.
    Part Studio context: measure_with(&ctx, &[], refs) + quick_line (and the UI's 3+ sketch-curves rule: move it into
    model measure.rs so harness and UI share it). Sketch context: noshape_scene::sketch_mode::SketchEditor::new(feature,
    frame), set .selection, selection_readout(data, units). An #[ignore = "T2: dump"] test writes ours beside live's
    rows (env var for the out path); the T1 then checks every recorded selection (names, order, values within the
    last shown digit).
  - STEP 2: fix the rules row by row (label, order, which quantities), one table-driven T1 over all live files.
- Queued / in flight (12-03 00:2x):
  - skasm-fill 9533b8b4 QUEUED since 12-02 21:4x (not on main at 23:58); gusset c426d375 QUEUED on top (carries it):
    8b191fa5b0 aligned Gusset fails as std when the lines don't meet (GUSSET_ALIGNMENT_NO_INTERSECTION) + TICKETS row.
    gu78-aligned-flip 43/43 (r67); aligned-top waits on psui's s7 pick fix (psui told).
  - skasm-mirror (f6dafaa56b on 9533b8b48e) = MIRROR-FEATURES-ORDER, t74 green, r63 43/43: once 9533b8b4 is on main
    (`git log --oneline origin/main -600 | grep "three-point arc's centre"`), rebase on origin/main (keep psui's
    script_item_name beside my script_entry_field_name in ui_state.rs if they conflict), mark MIRROR-FEATURES-ORDER [x]
    in TICKETS as its own commit, touch -c, dup check, land.sh.
  - skasm-verro (d3115dfe67 on skasm-mirror) = VER-FEATURE-DIALOG-READ-ONLY: a feature opened in a version / history
    point is read-only (read_only flag set from session.viewing; Num/Bool disabled; no active query; no picks
    selected). r66 ver46-version-keep-editing-view 52/52. Mac t77 (psui lib + clippy) was running at 00:0x: log
    /root/tmp/skasm/mac-t77.log, Mac file ~/noshape-host/skasm-tmp/t77p.txt / t77c.txt. Land after skasm-mirror,
    then mark VER-FEATURE-DIALOG-READ-ONLY [x].
  - Code worktree /root/projects/noshape-wt/skasm is on skasm-verro (clean). Branch skasm-gusset is the queued one.
- Mac script: /root/tmp/skasm/mac-t77.sh (T dir falls back to ~/tmp/skasm off the Mac). vibex8 crate tests:
  /root/tmp/skasm/x8-g1.sh pattern. Replays: uipr2.sh on vibex8 (r67 last).
- qa had filed no sketch rows from depth batches 98-111 by 00:00; the measure P1 comes first now.
