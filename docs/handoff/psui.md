# psui (Part Studio UI): current state
Updated 2026-11-30 07:55 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktree /root/projects/noshape-wt/psui, branch agent/psui. Commit as yekta (AGENTS.md), subject "psui: …".
- Crate tests (part-studio-ui, scene, assembly-ui) on the Mac's 6-job slot when free: `NOSHAPE_RB_HOST=mac tools/tiers/rb.sh …`.
- App builds and replays on vibex9 (lead 11-29 13:00; vibe2 is the land queue's alone): `NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh
  bash -c "$(cat script)"` until the rb-hosts change (psui* → vibex9) lands; replays through ~/bin/slot there, ≤3 apps, ≤90 min per
  ticket. The script exports OCCT_ROOT=/opt/occt CARGO_PROFILE_DEV_DEBUG=line-tables-only TMPDIR=$HOME/tmp/psui;
  `git diff --name-only origin/main | xargs -r touch -c` first. Scripts in /root/psui-scratch/run*.sh (b18/b19 scripts still name
  vibe2 paths: point them at vibex9). The GPUI dialog matrix is `dialogs::the_dialogs_matrix_matches_live` (DIALOG_ROW=…).
- Land only with `tools/tiers/land.sh` (`--status` for results). Start an rb.sh run, wait until it builds (its sync
  done), then land.sh: land.sh's rebase during an rb.sh sync breaks that build.
- Live: Chrome on :107, CDP 127.0.0.1:9333, helpers /root/live-pw; captures are asked of live2 in
  onshape-research/live/REQUESTS.md (dated `date -u`). Recorded behaviour: onshape-research/live/behaviours.md.
- Private documents: work on a mode-700 copy in ~/tmp, delete it after.
- GPUI tests: platform keys as "secondary-…"; marks (`ui_script::mark`) only record while a scenario runs, so tests
  find controls by `debug_selector`.
- psui owns docs/parity/interaction-feel.md (the feel matrices; all matched as of 11-15): keep it current.
- A new menu label needs its line in crates/ops/src/coverage.rs (`cargo test -p noshape-ops --test all coverage::`).

## Tools (/root/psui-scratch)

- `uip-some.sh <out> <names…>`: release build on the rb host, then the named ui-parity scenarios on one Xvfb (:392).
  Run: `NOSHAPE_RB_HOST=vibex7 tools/tiers/rb.sh bash -c "$(cat /root/psui-scratch/uip-some.sh)" uip-some <out> <names…>`
  (`~` in remote paths expands locally: pass /home/ngyekta/… paths). Output buffered: the log fills at the end.
- `psui-shards.sh <out> <names file>`: the same in 3 shards, then one `--compare-only` score. The names file must be on
  the host (scp it first). psui-names.txt: the 1021 psui-area scenarios with live takes.
- Compare without rerunning: `python3 tools/ui-parity/run.py --compare-only --out <dir> <names…>` (through rb.sh).
- Runner env: NOSHAPE_UIP_LOGS=1 (app stderr), NOSHAPE_UI_SHOTS=<dir> (a screenshot per step), NOSHAPE_PERF=1,
  NOSHAPE_CACHE_DIR (fresh: cold runs).

## STATE 11-30 21:11 (start here)
- 657fa3d2 (batch 40 fixes, 18:58) queued; the lead reports the result.
- r41a (asm41+asm42, 20:34): 3/29, 892/1379 states; diffs in /root/psui-scratch/r41a/*.json (ours) vs live.
  UNCOMMITTED, Mac test RUNNING (resp/r41t.sh, log resp/r41t.log, R41T-DONE), then commit + land:
  (1) an inserted instance on the pointer: identity only until the pointer moves over the graphics area, then where it
      follows (asm41-insert-drop-*, asm42-gear-*/rack-* s6/s17: 8 takes).
  (2) a Group holding two instances a mate joins: dialog title red (✓ on), its row red (open and made), the mate's REST
      status OK (asm41-hinge-then-group s16-17).
  (3) Screw relation dialog complete with its one mate (asm42-screw-* s17).
  (4) a new Tangent's picks relate no row (asm41-tangent s3).
  (5) an edited pattern's row selected + editing, its seed not related (asm42-linear-pattern-edit-later s28).
  (6) Replicate's generated mates keep the seed mate's name (model-data; asm42-replicate-dissolve s14: 3x "Revolute 1").
  (7) export zips and 3MF deflated (ops export.rs zip_files; live 2580 B zip).
  Not ours: asm41-over-edit-into-conflict s1 title "Fastened" = live's transient before the server names it.
  OPEN: asm41-ball s9 (Ball's Opposite direction re-seats the part flipped in live; ours leaves it: solver/preview);
  asm41-planar s29 (our project() puts face (70,10,0) of the lifted part above the viewport, live at canvas y 40:
  not the same camera: live's target (36.83,25.49,6.34), ours (40,20,10); world (20,20,40) projects 478 px above
  centre in both views, and live's grab (815,41) isn't that point: find how live's runner picks a face's point); small drags turning parts that live keeps square
  (asm41-parallel s24: a Parallel part dragged by its side turns 4.4 deg in ours, live keeps it square;
  asm42-linear-pattern-drag s29: the seed tilts ~3.4 deg in ours, live only translates); asm41-over-two-fastened s25 (2nd
  Fastened right face on front face: live rot [[0,0,1],[-1,0,0],[0,-1,0]] t (15,80,20), ours [[0,1,0],[-1,0,0],[0,0,1]]
  t (10,80,5): connector frame of a side face); revolute drag model (below).
  After compaction: read diffs with grep/sed ranges (<=60 lines), never whole replay JSON.
- r41h DONE 21:34: 15/26, 631/879. asm40 all match but pin-revolute-drag s14, revolute-drag-then-limits s14 (Revolute
  drag model), slider-drag-then-limits s24 (live z 30, ours 44.95). asm43: hide-show, isolate, measure match;
  incontext/incontext-update/sub-move had no doc-two-blocks (tree before the rebase: rerun); suppress s3 (fixed: a
  suppressed instance isn't listed); section s11 (fixed: "View normal to section plane" on a cap, cap_hover);
  explode-step/-edit s3: the rail click px (1895,485) didn't open our Exploded views (find what is at that px in ours);
  gear-ratio1 s17 the on-pointer insert (-11.57 vs 0: check whether r41h's build had fix (1)).
- QUEUED bbdcc25b 22:2x (7 commits): fixes 1-7 + asm40/43 (Limits ticked puts the part home: "No minimum" was counted
  as typed; suppressed instance not listed; View normal to section plane on a cap). Reported to the lead with the
  mesher question (decision needed: kernel tessellate_export fans/even segments, mine or core's).
- Export mesher (lead 22:1x: mine, tessellate_export only; display mesher untouched): kernel/cpp/mesh.cpp FanCapAlgo
  (a planar disk: fan about its centre) + EvenDiskRims pre-processor (a full circle bounding a disk rounded up to even;
  a hole's rim keeps 29, live 2994), only on `exact`. e2e a_pins_export_mesh_has_fan_caps_and_even_rims
  (132/244/588/732). Mac r49t green (kernel 628, ops), GCC 13 on vibex9 clean (22:32, dirs deleted). Committed with
  the zip_text e2e fix (bbdcc25b needs it) and LANDING 22:3x; bool told.
- r44 (batch 44 exp/imp/app/mea; vibex9 slot, log resp/r44.log, R44-DONE, out ~/tmp/psui/r44): report scores to lead.
- QUEUED 5f2706ac 22:34 (mesher + zip fix, carries bbdcc25b); lead told. r50 (asm43 rerun + asm40 slider limits +
  probe) starts itself after R44-DONE (log resp/r50.log, R50-DONE, out ~/tmp/psui/r50). The probe zz-rail-probe
  (UNTRACKED tests/ui-parity/zz-rail-probe.json + live/zz-rail-probe.json: never commit, delete after) hovers
  px (1895, 470..520) and records our tooltips: which rail button is at y 485 (live: Exploded views; page 1919x992).
  Our strip: 5 buttons, pitch 33, centred on the canvas with pb 33, so Exploded views is about y 485..519; live's
  covers 485 (hobbyist-1125: centre 495).
## RESUME HERE: NOW-36 (12-03 18:41)
Lead order 18:0x: (1) FRAME-PROFILE-NAME P1, (2) PS-REGION-FIELD-PICKED-TINT, (3) qa's 4 Tag P2s, (4) r66. Worktree psui
(agent/psui) was rebased on origin/main 18:0x; e204cd39 is still queued (its 6 commits are in the stack: requeue folds).
- FRAME-PROFILE-NAME: a scenario gap. 11 ec123 + ft63-groups-overlap, -overlap-swap, -peek lacked the remembered
  `"frame": {"": {"profileSketch": "frame-library:ISO/Rectangular tube"}}` that fr121/gu126 carry. COMMITTED d66d6f69f7
  (not queued). Verify: r66 run in flight (bkgluwot5 -> /root/psui-scratch/r66.log; vibex9 ~/tmp/psui/r63-fpn,
  r63-ip117, r63-fv51; list-fpn = the 14 takes; binary BUILT 18:39, waits for qa's slot). r66 = this run.
- UNCOMMITTED in worktree psui (test run t37 in flight: /root/psui-scratch/t37.sh -> t37.log, task b376s6hbr):
  - TAG-SKETCH-STAYS-SHOWN: ops studio.rs consumed_sketches (a Tag consumes no sketch); test studio::a_tags_sketch_stays_shown.
  - TAG-PROFILE-VERTEX-CLICK: behaviors.rs pick_kinds adds PickKind::SketchPoint in whole_sketch_field; test
    ps_audit a_tags_sketch_profile_toggles_its_sketch_off_on_a_corner_click.
  - TAG-EDITED-ROW-RELATED: related_features: a Warning whose faulty fields are all empty (only_missing_input) lights the
    edited row (only predictor across all live takes: tg110-form-*); test a_form_tags_origin_warning_lights_its_own_row.
  - TAG-FOCUS-AFTER-COLUMN-CLEAR: feature_dialog.rs CLEAR (clear-{path}, now with debug_selector) sets keyboard_left when
    a removed box had focus; test dialogs_feel clearing_a_columns_focused_box_leaves_no_field_focused (risk: a mouse-down
    may move focus before the click; check the test).
  - TICKETS: the 4 Tag rows and FRAME-PROFILE-NAME marked [x] (uncommitted).
  - TINT: Instance::region_tint (scene.rs field, renderer params.z bit 3), builder.rs overlay_regions 4th bool (planes
    false), shaders.wgsl mesh_shade end: a = 1-(1-a0)^(1/|n.v|), a0 REGION_TINT_FRONT 0.2 / BACK 0.3, back colour x0.7
    sRGB. FIRST GUESS, tune with the probe (zz_probe appended to hover_matrix_tests.rs: REMOVE before commit).
    Targets (live preview-shade-1129 r<=10 means): Top #9d9584, Bottom #8b8271, iso region test
    a_new_extrudes_picked_region_shows_through_its_gray_preview_in_iso_as_live (#a99775 +-12) must pass.
    Ours before (a=0.34 flat): Top #a29578, Bottom #9f9376, iso region #9b8c6d. Live rest region fill is #e3e6e8 from
    Top AND Bottom (not the cause); live darker-from-Bottom holds with the preview on either side (Opposite direction),
    so it's the tint's back side. Then: a GPU test from the probe (Top, Bottom), PICKED_REGION_ALPHA doc in palette.rs,
    TICKETS row 506, commit, requeue from worktree psui.

## NOW-35 (12-03 17:58)
- QUEUED e204cd39 (worktree psui, agent/psui; folds 79d5a80d, which folded 30180fbd63; 30180fbd / 2b412516 FAILED
  16:43 on a sketch_ui_tests.rs conflict, none of e204cd39's commits touch it, merge-tree clean): TICKETS dup fix; an
  edge over its face reaches 6.15 px; a shown sketch curve's midpoint 5 px square, no spline midpoint; sketch Measure
  chips; the stale 12:5x TICKETS section dropped; NEW 932df466: a shown sketch curve reaches 6.75 px from the pointer
  pixel's centre to its drawn polyline (GPU Line rule `line_exact`, builder edge_distance_fn has sketch curves, and
  sketch.rs shown_sketch_hover_id CURVE_REACH 7.5 -> 6.75 from the pixel centre: that CPU rule was what took the
  misses). Without the GPU part the arc's outside at 5.89 px is missed (t32). render 88, scene 334, part-studio-ui
  938 + 11 ignored all green (t33 + t34). FEEL-PS-SKETCH-CURVE-REACH-7PX [x]; fillet TICKETS duplicate dropped.
- On land: r66 = `NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh bash -c "$(cat /root/psui-scratch/resp/r65.sh)" r65 10
  ip117 fv51` (lists on vibex9 ~/tmp/psui/list-ip117.txt, list-fv51.txt; out ~/tmp/psui/r63-ip117, r63-fv51). Mark
  matched rows [x]: ISOPARAM-FOCUS-AFTER-FACE, ISOCLINE-FOCUS-TITLE, RUNNER-ROW-SCROLL-INTO-VIEW (all three fixed by
  fce4b28c6b on main, awaiting this rerun; FRAME-CHIP-EDGE-POINT already [x]: qa dd46848ee1's 4 psui rows are done).
- FILLET-VARIABLE-AND-CONIC next: its array-item diffs were fixed by a6521d98f3 (ADDED-ARRAY-ITEM-*); the r66 fv51 part
  shows what's left (Width -> Radius focus "Measurement", Radius text "0.005*m", no undo after Enter).
- HOVER x STATE AUDIT (lead 12-03 17:5x, done 18:03): every recorded cell (hover-matrix-1121/1123/1128/1129,
  hover-combined-1125, part-sel-hover-1128) has a passing cell test (hover_matrix_tests, all green in t33/t34); no feel
  mismatch open. Unrecorded states asked of live: REQUESTS "psui 12-03 18:0x" (a sketch entity picked into Sweep's
  Path / an Extrude region hovered; a selection hovered with Line / Offset / Trim / Mirror active; a model edge
  selected in a sketch with the Line tool) -> live/psui/hover-tool-state-1203/: test each cell when it lands.
- PS-REGION-FIELD-PICKED-TINT (P2, the one open hover x state look row): probe (/root/psui-scratch/
  zz_probe_preview_shade.rs, append to hover_matrix_tests.rs; t35.sh) vs live preview-shade-1129, r<=10 disc means:
  iso cap ours #888989 / live #898a8b; Front side #b1b1b1 / #b8b8b8; Top #a29578 / #9d9584 (tan R-B 42 vs 25); Bottom
  #9f9376 / #8b8271 (tan 41 vs 26, ours 20 lighter). Right / iso side not comparable (our matrix block is 20 tall,
  live's 10: the block shows behind). So: the picked region tint (PICKED_REGION #cd9d3c at 0.34) must halve face-on
  (live iso tan 52, face-on 25), and from Bottom the region seen through the coplanar preview cap reads darker in live.
- Composite owner (COMPOSITE-PART-ROW-AND-EDGE-OWNER): ~/tmp/psui/composite-owner-wip.patch, test passes without the
  fix: find qa's real path first. Never queue it unproven.
- qa-mmcheck2 reruns the 20 measure takes once the stack is green.
- Scripts: /root/psui-scratch/t29-t34.sh (rb.sh scripts); a long rb.sh run needs run_in_background with timeout
  7200000 (t33 was cut at 30 min).
