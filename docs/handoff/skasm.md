# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-03 07:32 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff) and land it alone as a docs-only commit (land.sh from that worktree). This copy waits
  for land35 to land (it carries older handoff commits); then rebase on origin/main, commit, land. The code worktree's
  copy of this file is stale: never commit it there.
- 12-03 07:32 RESUME HERE (newest; supersedes the blocks below).
  - Queued (each folds the one before, same worktree skasm): stack a90428a8 -> core6 86b10127 -> core7 080e1173 (16
    commits on 7b3b1e637d): fill, mirror, verro, gusset row, core5, core6 (Constrained surface deviation field,
    Transform Missing Edge point, Face blend too large, CompositeInfo member names), core7 (Cut list empty Column ->
    "Column cannot be blank." faulty "columnOverrides.<i>.column" via new FeatureError.faulty_items; Isoparametric
    Select point empty -> std text, Error when no position left). Mac green for stack + core6; core7 T1s + clippy ok.
    On land: tell psui (rc56 lookup switch; cl100/iso72 UI).
  - Delete face 2 speed: PARKED under IMPELLER-HALTER-F29-MITRE (b0476a445a): input differs (111 vs 65 faces).
  - psui P0 hover test sketch_hover::a_shown_circles_centre... fails on Linux (vibex8 log ~/tmp/skasm/hover-1.txt),
    passes on Mac; psui has it.
  - MEASURE MATRIX P1 (live files on main 06:46): run 1 = 19/443 strict (vibex9 ~/tmp/skasm/t93m.txt, ours JSONs
    ~/tmp/skasm/mm-ours). Local notes + classifier: /root/tmp/skasm/next.md, mmcmp.py (copy live files to
    /root/tmp/skasm/mm-live first). Classes: sketch context 110/110 ours empty (harness/app; debug print
    MEASURE_DEBUG in measure_matrix_tests.rs, run MEASURE_SEL="s-line#15"); 47 part-studio ours empty (mate
    connector / whole part pairs); panel layout (Point/Center one row vs live label + 3 AlongX/Y/Z rows; Min/Max dist
    sub-row icons X/Y/ZLinearLimitMin/Max: ours exports ""); measure.rs: revolved pairs lack Center axes dist /
    Parallel axes dist / Perp axes angle (+Max dist); plane + cone/cyl -> Perp axes angle; ellipse edge rows (Min
    radius, Ellipse center, Min rad pt, Max radius, Max rad pt, Length; our ellipse edge length 58.207 vs 58.131:
    not an exact ellipse?).
  - UNCOMMITTED in worktree skasm (branch skasm-core7, rebased on origin/main): measure.rs partial arc -> Radius,
    measure() drops Reference::Origin (Part Studio only; behaviours.md:977 "Vertex of Origin" Min dist conflicts:
    ask live), T1 features_a::an_arc_measures_its_radius_and_the_origin_measures_nothing (not run yet), harness
    MEASURE_DEBUG print (drop before commit). Next: run T1 + model all + psui measure_feel on vibex9, commit, land.
- 12-03 05:26 RESUME HERE (older).
  - Land queue 04:44: skasm-fill 9533b8b4 FAILED (rebase conflict, psui's db6dae47/d7aac46c); mirror 7968b058, verro
    ec950a11, core5 5ce1d153 superseded; f8c716cf (measure harness) LANDED 04:52. Lead: ONE land.sh with fill, gusset,
    core5, mirror, verro together, after a Mac test.
  - Worktree skasm, branch skasm-stack (from origin/main of ~05:00), DONE rebasing, clean, 14 commits: fill (4), mirror (2),
    verro (3) = old skasm-verro rebased; then the gusset TICKETS row; core5 code + TICKETS; one TICKETS fix commit.
    - ui_state.rs conflict: kept BOTH psui's script_item_name and my script_entry_field_name (resolved, committed).
    - Gusset: core landed the same fix (5658b091eb, with a test): my code commit 8b191fa5b0 DROPPED (main's frames.rs
      kept); only c426d375's TICKETS row cherry-picked, reworded "fixed core 5658b091eb, as skasm 12-02".
    - The rebase doubled two TICKETS rows (old open RIB-SELECT-ALL-FOCUS, old RULED-SURFACE-NO-CHANGE-MESSAGE): dropped in
      commit "TICKETS: rows the rebase doubled dropped".
  - Running at 05:2x: vibex8 t86 (log /root/tmp/skasm/x8-t86.log: part-studio-ui, custom, model --test all, clippy of
    the 4). NEXT: read it narrowly; Mac test of skasm-stack (model --test all, custom, part-studio-ui, clippy; script
    like /root/tmp/skasm/mac-t81.sh); if green: `git fetch -q origin && git diff --name-only origin/main | xargs touch -c`
    then tools/tiers/land.sh once from skasm-stack.
  - Branch skasm-core6 (on OLD core5, committed, NOT in the stack): lead's + psui's rows of 04:0x:
    Constrained surface deviation in the disabled maxDeviation field (computed, no warning: cs105-tol-small, cs105-limit,
    cs62-tolerance title states); Transform Line or points: an Implicit edge point -> ev.refused ("Missing Edge point",
    tr96-line); Face blend rolling ball past a planar wall -> FACE_BLEND_DIMENSION_TOO_LARGE on side1+side2 (fb90-r20,
    detail_a.rs ball_overruns_walls); CompositeInfo member_names + face/edge/vertex_members and
    BodyDisplay::composite_member_name (rc56-cp-then-fillet; tell psui when it lands so ui_script selection_kind_owner
    uses it). T1s: features_c constrained_surface_from_points_and_mesh, a_transform_line_from_an_edge_point_is_missing,
    features_a face_blend_adjacent_faces, qa_regressions open_composite_keeps_its_members: green on x8; Mac t84 green
    (before the composite part). After the stack lands: rebase core6 (drop the 2 old core5 commits), add a TICKETS commit
    (CONSTRAINED-SURFACE-DEVIATION title fixed; fb90-r20, tr96-line, rc56 notes), Mac test, land.
  - Title-state rows checked: fb90-r2-flip, fl91-two-loops, fl91-skew-add fixed by core's 03:50 lands (after psui's 03:22
    build); bs101-match-faces fixed in core5; cs105-normal-edge open (parametric fit; TICKETS row added in core5);
    sw93-scale-flip: live INFO with no message recorded, stays in SWEEP-FAILS-IN-LIVE. pc104-ts-sketch1 is in core5.
  - Open, reported: END-CAP-OFFSET-ERROR needs a kernel sharp-join face offset; cs105-normal-edge a parametric fit.
  - Measure P1: harness landed; live's matrix files not on main yet (watch docs/parity/measure-matrix-live-*.json).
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
