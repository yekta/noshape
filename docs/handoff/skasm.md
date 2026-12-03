# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-03 00:24 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff) and land it alone as a docs-only commit (land.sh from that worktree). This copy waits
  for land35 to land (it carries older handoff commits); then rebase on origin/main, commit, land. The code worktree's
  copy of this file is stale: never commit it there.
- 12-03 00:24 RESUME HERE (newest). Read this block only; older blocks are in the archive.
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
