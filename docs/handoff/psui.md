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
## RESUME HERE: NOW-38 (12-03 19:56; NOW-37 below still holds)
- QUEUED 70b4c328 (worktree psui, agent/psui, 10 commits; folds 54f6c8f9 which folded e204cd39's 6):
  - d66d6f69f7 FRAME-PROFILE-NAME: a scenario gap (11 ec123 + ft63-groups-overlap, -overlap-swap, -peek lacked the
    remembered `frame` profileSketch ISO/Rectangular tube). TICKETS row marked [x]; r66 verifies.
  - ad328346df qa's 4 Tag P2s [x]: a Tag consumes no sketch (ops studio.rs consumed_sketches); SketchPoint pickable in a
    whole-sketch field; a Warning naming only empty selections lights the edited row (related_features); CLEAR (a
    plain label) always sets keyboard_left (a mouse-down moved focus before the click, so a focus check failed).
  - 6a6823f07d PS-REGION-FIELD-PICKED-TINT [x]: Instance::region_tint (params.z bit 3); shaders.wgsl a =
    1-(1-a0)^(1/|n.v|), FRONT 0.2, BACK 0.3, back colour x0.7. Ours Top #9a9283 / live #9d9584, Bottom #8c8575 /
    #8b8271; GPU check folded into a_new_extrudes_picked_region_shows_through_its_gray_preview_in_iso_as_live (tol 8).
  - newest: live hover-tool-state-1203 cells (hover_matrix_tests sweep_paths_picked_line_shows_no_hover_as_live,
    extrudes_picked_ring_and_its_neighbours_show_no_hover_as_live, line_tool_drops_a_selected_model_edge_and_hovers_it_as_live;
    sketch_mode a_selected_line_through_a_tool_start_and_a_click_as_live). Fixes: a drawing tool clears
    ed.model_selection (scene set_tool); a hovered region's outline skips edges shared with a picked region (builder
    mark). Open: hts-sk-offset's click kept the selection, ui-parity sketch-offset's dropped it (left out of the test;
    the click may hit the preview copy). scene 325, the cells 14 green (t39).
- r66 IN FLIGHT (bkgluwot5 -> /root/psui-scratch/r66.log; binary BUILT 18:39 with the FRAME seed; waits for qa's vibex9
  slot, held by qa's uishards since 18:00): parts fpn (the 14 FRAME takes), ip117, fv51; out vibex9 ~/tmp/psui/r63-*.
  Then: the 14 must pass s3; mark ISOPARAM-FOCUS-AFTER-FACE, ISOCLINE-FOCUS-TITLE, RUNNER-ROW-SCROLL-INTO-VIEW [x] if
  matched; fv51 shows what is left of FILLET-VARIABLE-AND-CONIC (Width -> Radius focus "Measurement", Radius text
  "0.005*m", no undo after Enter).
- Composite owner (COMPOSITE-PART-ROW-AND-EDGE-OWNER): ~/tmp/psui/composite-owner-wip.patch, its test passes without
  the fix: find qa's real path first. Never queue it unproven. qa-mmcheck2 reruns the 20 measure takes once green.
- Scripts: /root/psui-scratch/t37-t39.sh (rb.sh crate tests; grep -v noshape-kernel before matching ^warning).

### NOW-38 additions
- FRAME-PROFILE-NAME, the tint, the hover-tool-state-1203 cells and the 4 Tag P2s are all DONE in queued 70b4c328
  (lead relay 19:4x asked for the cells: answered, done). Nothing more to code for them; wait for the land.
- r66 fpn part DONE 19:34: 11/14, 485/520 states; every ec123 passes s3. Left: ec123-perp s20 (live End cap ERROR
  INVALID_CAP_FACE_SELECTED_ERROR on faces of two tubes, ours OK) and ft63-groups-overlap / -overlap-swap s19 (live
  Frame trim ERROR FRAME_LENGTHWISE_TRIM on overlapping members, ours OK): core's evaluation (model-core
  regen/features/frames.rs, std endcap.fs / frameTrim.fs); asked the lead who takes them. r66 ip117 + fv51 parts still
  in flight (bkgluwot5 -> /root/psui-scratch/r66.log; vibex9 ~/tmp/psui/r63-ip117, r63-fv51): read `score` lines.
- RUNNER-ROW-SCROLL-SHELL (qa edb6384c0b, P2): sh124-block-top s14 dblclick {"feature": "Shell 1"} fails "is not
  shown" on green e806557a2 despite fce4b28c6b (crates/app/src/ui_script.rs wheels feature rows into view: finds the
  list clip via named("feature:") .find_map(clip_of), 12 wheels of 0.8 x its height down then up). NEXT: replay it
  alone after r66 (vibex9 ~/tmp/psui/list-sh.txt = sh124-block-top; `NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh bash -c
  "$(cat /root/psui-scratch/resp/r65.sh)" r65 10 sh`, run_in_background) and read its shard log for why the row isn't
  found (suspects: clip_of picks a clip that isn't the list's; the new row's name; wheel position off the list).
