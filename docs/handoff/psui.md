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
## NOW-7 (12-02 05:4x, start here; NOW-6 below holds except NEXT)

- CONTEXT RULE (lead): read takes, replay outputs and logs only through python/jq/grep printing the few fields needed;
  never cat/Read a whole file.
- UNCOMMITTED on agent/psui (worktree psui), all untested until the Mac runs pass:
  (1) feature_dialog.rs: array "Add <item>" button marked `button:Add <item>` (ec67-override s9, fv51-variable-point-on-edge);
  (2) array item value boxes named by draw order after same-label top-level fields above the array: `item_boxes`
      (render-cleared), ui_state `script_item_name` + `#[cfg(test)] item_box_names` (fv51 Radius#1/#2); test
      dialogs_feel_tests `variable_fillet_radii_go_by_their_order`;
  (3) app ui_script.rs: a `part:X` target goes to `feature:X` when that row is shown (live runner: first list label,
      feature list first; rc56-cp-open-select s17 selects the Composite part 1 FEATURE);
  (4) part_studio/mod.rs: Implicit edge midpoint chip "Edge point" (was "Midpoint of edge"; live 5 takes, behaviours 49500);
  (5) scene builder.rs: sketch points with handle/tip take no picks outside editing (cv50-bridging s5: ours picked a
      hidden spline handle "Vertex of Sketch 3", live the spline); test `a_splines_hidden_handles_take_no_picks`;
  (6) sketch tools.rs chamfer: the line runs from the line ending at the corner to the one starting there; both
      ending/starting -> the old clockwise rule (sk28 live (39.8,25.4)->(34.8,30.4); sk37 corner rectangle unchanged);
      sketch/tests/onshape_ux.rs chamfer_corner test now expects (8,0)->(10,3). skasm wrote the old rule: tell them.
- MAC: run 1 (bo1zwoadp, script /root/psui-scratch/item-test.sh, log resp/item-test.log; covers (1)-(2) only) was waiting
  for the slot at 05:40. Then run /root/psui-scratch/item2-test.sh (clippy app+sketch+scene+psui, focused psui incl.
  chamfer, app ui_script::, sketch, scene lib; outputs ~/noshape-host/psui-*2.txt). Then commit (1)-(2), (3), (4), (5),
  (6) separately and add to the stack.
- psui-tools: 3bbb1146c0 cv50-bridging-spline-to-corner remembered editControlPoints true (live opens it ticked).
- FILED 6d5084915c TICKETS CLOSED-COMPOSITE-MEMBER-FILLET (core, rc56-cp-then-fillet); its heading says 05:5x, real 05:21.
- OPEN: cv50 End error: ours "Select a vertex or edge at the ending position…" vs live "Select a single edge or face for
  tangency matching." (std bridgingCurve.fs path: our Implicit edge point isn't a vertex there): recheck after a rerun.
  Click-rule 1 px: under the rounded rule (takes since 11-26 14:05 click live's `at`), our sketch lands at live's pixel
  y+1 (sk28 corners 40.0984/29.9285 vs live 39.8231/30.4054; off-midpoint-1mm misses live's Midpoint snap). Live's
  graphics top-left is (246, 76), centre y 519 (fits sk28's `at`s); camera px conventions match (render camera.rs). Find
  whether our sketch-mode canvas sits 1 px off (e.g. the sketch toolbar), or where the sketch tool reads the pointer.
- NEXT after the commits: rerun on vibex9 ec67-override, fv51-variable-*, rc56-cp-*, cv50-bridging-spline-to-corner,
  sk28-chamfer-corner-typed-drag, sk37-chamfer-*, sketch-line-started-on-line-off-midpoint-1mm.

## NOW-6 (12-02 05:1x, start here; NOW-5 below holds except LAND ORDER's time)

- NEW on agent/psui (after acd7e33a35; Mac green 05:09: clippy clean, non-GPU psui 639/639 + 9 ignored, 20 routing /
  matrix tests): a589bed1ec unlabelled dialog boxes numbered in the order drawn (FeatureDialog.unlabelled_boxes, per
  render), a number beside a checkbox included: script names "field:#n" (rc68-target-length: Target length #0;
  rc68-offset: point X before Y/Z; test routing_curves_unlabelled_boxes_go_by_their_order); f4062ff707 a value above
  the first list takes the keyboard (focus_first_field `break`; rc68-polyline Bend radius on re-edit) + ui_state lists
  the Orthogonal path's Previous/Next (only previousPoint/nextPoint skipped; rc68-orthogonal).
- NEXT: ec67-override s9: "button:Add point override is not shown" after Edit control points (Edit curve on the
  edge (10,-35,0)): read the schema in model-data features curve.rs (editCurve) vs std editCurve.fs. Then from NOW:
  fv51-variable-* Add point on edge / Radius#N, rc56-cp-*, cv50-bridging s3, sk28-chamfer-corner-typed-drag and
  sketch-line-started-on-line-off-midpoint click-rule regressions.
- LANDS: 13e21896b3 (b9fc67f493 ahc68) on main. The split batch's first half (live bdf8b91d + core-bnd) landed 04:52;
  2373651c + core-tag half is next in the queue (lead). After it: acaa3729b8 alone from psui-land; then the agent/psui
  stack (squash fixup e007fcb02f; drop already-landed commits; read diff --stat).
- live batches 78-87 (5dbc2b7f, queued 04:53): wr83/cp84/rb85/th86/cc87 takes, docs/parity/<tool>-live-1202.json; qa
  usually reruns depth batches.

## NOW-5 (12-02 04:45, start here; NOW-4 below holds except its OPEN and MAC lines)

- NEW on agent/psui: acd7e33a35 Tab after a whole unit ("1 mm", list open on mm) closes the list and moves on
  (VarCompletion::changes; feature_dialog DialogTab capture); fields matrix row "Tab after a whole unit moves on", the
  dialogs row "Tab with the unit list open" now expects tol:radius (cs62-tolerance). Mac 04:43: clippy clean, psui lib all
  non-GPU tests green (564 + 237, 9 ignored; hover_matrix GPU not rerun), app-core var_complete green.
- FILED: TICKETS CONSTRAINED-SURFACE-DEVIATION (core), landed 7f08980ac7 (cs62-tolerance s19-21).
- LAND ORDER: 2373651c not on main at 04:43; then acaa3729b8 alone from psui-land; then the agent/psui stack (squash
  fixup e007fcb02f; read diff --stat).

## NOW-4 (12-02 03:53, start here; NOW-3 below holds except its MAC line)

- MAC: all green. all-test 03:45 (psui 302/302, drop-tip no-hold FAILs as it should); mesh-test 03:50 (model mesh 16/16,
  psui cells/menus 21/21, mesh test FAILs without facets, app ui_script:: 5/5); reclick-test 03:52 (clippy clean, 26/26).
  fill2-test (86c87f5c63; resp/fill2-test.log) running at 03:53: tail it.
- NEW on agent/psui (not landed, after NOW-3's four): 600b8bd6bd take keys Control+/Meta+ = ctrl/cmd (crates/app
  ui_script keystroke_for; dp59-undo); 387896bdfb Delete part row menu has no Zoom to selection (dp59-suppress s8);
  3ffc6f9821 Delete part's deleted parts drawn at alpha 0.27 (ui.deleted_ghost, display_for_scene_inner) and picked
  (body_of falls back to preview_before) so a re-click takes one out (dp59-reclick-deselect); b915c7a482 a driven
  array's preselection counts as an edit, enables OK (cs62-preselect); 1b6e332a56 ui_state: a driven array whose entry
  has a query reads as a query of entry titles (fb55-fill-tangent); 86c87f5c63 a second Fill entry's Tangency leaves the
  first's empty Adjacent faces active (fb55-fill-curvature s13).
- OPEN q2: cs62-tolerance s17: Tab after typing "1 mm" keeps focus in Tolerance (our DialogTab capture accepts the open
  unit completion and stays, "live 152"); live moves to Optimize. Read when the list is open on a full unit in live.
  cs62-tolerance s20 Maximum deviation 0 mm + red vs live 0.248 mm: core (Constrained surface deviation).
- LAND ORDER: 2373651c still not on main at 03:53 (its batch split 2+2, requeued); then acaa3729b8 alone; then the
  agent/psui stack (squash fixup e007fcb02f).

## NOW-3 (12-02 03:28, start here; NOW-2 below still holds)

- NEW on agent/psui (not landed, after the five of NOW-2): 15cfb2a6d4 touch probe tests a mesh part's facets
  (eval.rs `touching`; import24-stl-boolean-union s31 Add); ab26ab66aa configured length/angle cell autofill
  (config_panel `with_cell_completion` shared with pvar cells; ui_script detail for "cp-" keys; cfg45 s17);
  73e0f819e5 Configure suppression with >=2 inputs = submenu of inputs (cfg45 s32-34); 9fef0e8af4 sketch_picks_exist
  builds text glyph outlines (text23-pin-wrap-split s39: Wrap of text hides its sketch).
- psui-tools (on e4e2d3a8, unlanded): dece943462 ch53 remembered Fillet 4 mm (full match by alldiff); 495586582e
  import24-step-edit-after + import24-stl-delete-face remembered Delete face VOID; 4a85e15b66 comparer: long parts list
  compared up to live's drawn rows (feat20-linear-count-typed full match; test_compare.py PASS). Land after e4e2d3a8
  shows on main (rebase, land.sh).
- LAND ORDER unchanged: 2373651c still not on main at 03:25; then acaa3729b8 alone; then the five + these four psui
  commits (squash the fixup e007fcb02f) once Mac green.
- Read, not ours/not fixed: sk35-tangent-arc-drag-end (live VERTICAL at the arc end above its woken start; our
  own_start filter in scene sketch_mode.rs infer() drops it; conflicts with 11-13 rule, ambiguous), sk37/sketch-hover-
  over-b (1 px click offsets = click rule), view-right-drag-on-face (live rotation varies 57-69 deg/100px: noise),
  circular-pattern-face-boss-ok + mistake-sweep-thin-edge-trim-ends (core: face pattern / sweep trim ends), text23-box-
  select (live ids unknown). Helper: psui-scratch/alldiff.py <repo> <take> <ours.json> [n] lists each differing step.

## NOW-2 (12-02 02:56, start here; NOW 02:4x below still holds)

- QUEUED e4e2d3a8 (worktree psui-tools, tools only): the comparer compares a face of a sketch the take made by kind
  (live's reader names it "Sketch"): maker-extrude-offset-ring matches; sketch-used-select-submenu-line 67->74 (s49
  area 1867.077 vs 1873.003 next). test_compare.py passes.
- On agent/psui, five part-3 fixes (not landed):
  a88f6d142f preselect: a field takes the entities, else their parts, in field order (feat20-linear-preselect);
  715e99b3c9 Mass properties' Face tab ✓ only when it cleared the parts it opened with (chk21-mass-face);
  fl47 commit: a dropped feature row holds its tooltip till the pointer leaves (row_tip_held in drop_features);
  540d9c380c + fixup! (crate::actions::MeasureTool path): a graphics click takes the keyboard off Measure's field
  (ui.measure_keyboard_left; chk21-measure-inch); 55b0c29036 Unsuppress keeps the selected geometry (used22-break-open).
- MAC: 02:51 run green for the first three (54 passed, clippy clean). All-in run (resp/all-test.log, script
  psui-scratch/all-test.sh: clippy; measure suppress hover_matrix presel feedback; then the dropped-row test with the
  hold sed-removed, which must FAIL, file restored by cp -p) was running at 02:56: read it first.
- LAND ORDER: after 2373651c is on main: (1) acaa3729b8 alone from psui-land; (2) the five fixes (squash the fixup)
  from psui-land after (1) queues. a88f6d142f touches preselect() like 52329f49b5, so never before 2373651c.
- Not fixed, read: hole17-metric-tab-types (tapped depth after Metric, Hole's std logic); sc17-category-nuts (Insert
  panel's standard form has no replay fields, extra "Head slot"); text23-box-select (2 ids for one text);
  sketch-transform-escape-no-change (sketch Linear pattern drag text 3.9 vs -0.113 mm).

## NOW (12-02 02:4x, start here; NEXT 12-01 22:57 below is older)

- LANDS: 2373651c (b5a2ce2756 dp59 on Part Studio, 20f66c33c7 wgpu poll lock, cs62 80-char cut, mt64 k-th flip,
  Constrained surface preselect) QUEUED 23:41, NOT on main at 02:37 (lead reports lands; never poll --status).
  acaa3729b8 (std buttons marked "button:<text>": rc68 Process; tests routing_process_titles_the_curve_length,
  routing_target_length_starts_at_the_curve_length) lands ALONE after 2373651c is on main: worktree psui-land already
  holds it cherry-picked on main (6aa0afccaa); rebase it and land.sh there.
- Mac checks passed 23:29 (clippy app/render/psui clean; psui 48/48; render ok; asm feel x3 59/59). Mac clippy filter:
  grep "--> crates|^error|Finished" (vendored gpui-pre-macos deprecations swamp head -30).
- PART 3 (new click rule) 82/116, 2905/3278 states; resp/r63-3-score.log. Missing json: sketch-used-click-line,
  text23-emboss, used22-hover-failed. A/B of its 34 non-matches on the old rule (resp/ab-3.log): 1/34 match =
  sketch-line-started-on-line-off-midpoint-1mm (old only: a click-rule regression to read). sk28-chamfer-corner-typed-drag
  failed s20 again in q2 (35.10 vs 39.82): a real click-rule regression, not a flake. Parts 5-9 still to run.
- Q2 done 02:31: 21/58, resp/r63-q2.log + resp/r63-q2/. Process now clicks (rc68-curve-input 18/19, s14 focus Edges vs
  live none). Open from q2 (read with stepdiff.py): rc68-target-length/-short s14 field text "0 mm" vs 91.69259 (vertex
  picks; offset points give the right length in the test), rc68-orthogonal Previous/Confirm, rc68-polyline/poly-override
  Bend radius rows, rc68-offset, ec67-override "Add point override" not shown, fv51-variable-* "Add point on edge" /
  Radius#N not shown, rc56-cp-* composite part, cs62-preselect ok disabled, cs62-tolerance focus, cs62-deviation,
  cv50-bridging s3, dp59-undo unknown key "Control+z", dp59-suppress menu row, dp59-reclick-deselect, fb55-fill-* kind
  enum vs query, ahc68-* (b9fc67f493 queued earlier, not seen on main), fr58-lock-faces (live slow), ft63 "Rectangular
  tube" (live leftover: needs a retake).
- CUT-LIST-SELECT-ALL-FOCUS: cl69-reedit-pick NOT RUN in q2 ("no scenario file": agent/psui predates it): rebase agent/psui on main (drop the 5 queued + acaa once landed) before the next replay. Other q2 takes may be missing too: grep "no scenario file" resp/r63-q2/score.log.
- psui-q2-chain unit (systemd, local) is done; the lead wants slot tickets held by a living ssh (unit or bg task).

