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
## NOW-10 (12-02 14:41, start here; NOW-9 below holds except LANDS/NEXT)

- P0 FIX-FORWARD (first): worktree psui-p0, branch agent/psui-p0 = c206a2e227 + 06376ec305 (the P0 waits) + 745d3a6e66
  (= f5887c9c, assembly waits) + 0117787a99 (a hover wait ends at once when no pick is asked for; assembly's move_to
  just settles). Why: the new waits sat out the 300 s guard where nothing is picked: Mac psui list 318 s (mt5) ->
  1639 s (mt8), 24 tests over 60 s (3 before); assembly lib 1976 s, 23 over 60 s. Mac timing run item11
  (/root/psui-scratch/item11-test.sh: clippy psui+asm, psui list -> ~/noshape-host/psui-mt11.txt, asm lib ->
  asm-mt11.txt, each with an "over 60 seconds" count; log resp/item11-test.log, task bxwdkiqp5) was waiting for the Mac
  slot (bool's perfeat-mac.sh, timeout 5400 from 13:34). When psui is back near 318 s: `cd psui-p0 &&
  NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` ALONE at once; tell the lead. Then apply 0117787a99's psui hunk to
  agent/psui too (its cherry-picked hover_back has the old wait).
- LAND QUEUE: the 11:31 batch timed out 14:01 and split: 45bff553 (acaa) tests alone in slot 2; 06376ec3 with skasm
  c1da87f0 in slot 1 (will likely time out ~16:31, then alone; the fix-forward above supersedes it, its failure is
  harmless). f5887c9c (assembly waits) queued. If 45bff553 fails on a timeout, requeue it with the fix.
- AREA GAP (sketch-used-select-submenu-line etc. s49 1867.077 vs 1873.003): click placement, not area math. Ours sat 1 px
  low (live maps a whole pixel to (x+0.5, y-0.5): the parked pointer commit 7014c2f4c3) and 0.5 px right: 562 takes
  (128 sketch ones) were recorded with a 1292 px graphics area (even) vs our 1673 (odd), so the view's centre sits a
  half pixel apart. Branch agent/psui-px (worktree psui-px) = agent/psui + pointer commit + run.py
  `recorded_canvas_width` -> NOSHAPE_UI_WINDOW_WIDTH=1918 for those takes (ui_script view_width reads it).
  A/B on 36 such takes (vibex9 ~/tmp/psui/r63-pxa / r63-pxb): A 15/36, 1800/2112; B 14/36, 1476/2112. B's sketch
  geometry equals live's to 4 decimals and the area reads 1867.076 (live .077), but 18 used takes then differ from s58:
  a Use click on the spline edge (49.4, 4.7, 10) takes a point at (47.46, 0.49) instead of the spline (probably our
  spline's shape vs live's: the open spline-derivatives row). Not landing until that and the 3 feel tests the pointer
  commit breaks (recalibrate with skasm) are fixed.
- Transform: 6f7c0bc662 on agent/psui: a white-space click ends Transform at its release, moved or not; a drag keeps
  it (scene 320 green on vibex9 10/10; the Mac log's one failure was a stale build of the set-aside WIP, line 11992).
- live's depth batches 88-95 on main (ae13ae71); 96 Transform + 97 Circular pattern next: replay them after the stack.
- NEXT: fix-forward land; agent/psui stack (rebase drops landed ones; read diff --stat; add 0117787a99's hunk); the
  Use-on-spline step (s58) on psui-px; depth 88-97 replays; open rows of NOW-9.

## NOW-9 (12-02 09:0x, start here; NOW-8 below holds except LANDS)

- P0 (lead): Windows MSVC flakes in GPU feel tests (v0.4.81 sketch_hover::the_pointer_lights_the_line_under_it...;
  main 06:43 feel::a_click_beside_an_edge_selects_what_is_lit): waits on hover_settled / 15 s wall caps. Fix in worktree
  /root/projects/noshape-wt/psui-p0 (branch agent/psui-p0 on main): 02a3125a38 (= b7a49defe5: Pointer::hover_back waits
  for the pick at the pointer's place) + 1f4b7d959a (one HUNG = 300 s in sketch_ui_tests.rs for every condition wait in
  the psui test modules; sketch_hover view-key test's fixed 1.5 s -> hover_back). Same commit cherry-picked on
  agent/psui. Mac run item8 (/root/psui-scratch/item8-test.sh, log resp/item8-test.log, ~/noshape-host/psui-mt8.txt:
  clippy + full psui list) was running at 09:0x. When green: land psui-p0 ALONE (land.sh there), then acaa3729b8 alone
  from psui-land (rebase), then agent/psui (read diff --stat; drop landed commits; exclude agent/psui-pointer).
  assembly-ui feel tests wait the same way (assembly_feel_tests.rs:1067 15 s, :186 hover_settled): asm's, told lead.
- LANDED: 2373651c (08:46).
- agent/psui also has a978aa4d09 fillet/chamfer refusal outlives Esc, cleared at undo (sk28-fillet-line-circle; Mac
  scene 319 + psui sketch 576 green). Transform-ends-at-empty-click SET ASIDE (/root/psui-scratch/transform-wip.diff):
  it broke scene a_transform_drag_that_moves_nothing_changes_nothing (live sk39 s67: a drag from inside keeps the tool);
  redo as click-only (decide at tool_up, no drag).
- REPLAYS r66 (agent/psui pre-rebase, no pointer): p1 27/42, 1267/1405; p2 35/46, 1669/1798 (outputs local
  resp/r66-p1/, vibex9 ~/tmp/psui/r63-p2). Open: sk28-offset-circle-typed-drag (live Enter = 5 mm, ignores hover 3 and
  typed "3"; ours 2.975), sk28-fillet-four-corners (selection swaps at corners 2/3: click rule?), sk28-offset-loop-*,
  sk36-split 9.726 vs 10, sketch-spline-escape derivatives, used22-upstream-follow-probe, sketch-used-* area 1867.077 vs
  1873.003 (real 0.3%), text23-off-face FACE vs SKETCH_ENTITY, sketch-transform-escape-no-change focus 3.9 vs -0.113.
  Next: replay agent/psui + pointer commit 7014c2f4c3 (sk28 rows) on vibex9. Helper: /root/psui-scratch/bin/steps.py
  <json> <from> <to> <dotted fields>.

## NOW-8 (12-02 06:3x, start here; NOW-7/NOW-6 below hold except where this says otherwise)

- NOW-7's (1)-(6) are COMMITTED on agent/psui (bb19b2f483 Add <item> + item numbering, 94c53fd0b9 part: -> feature:,
  d14a89248f Edge point, 9a9b5affe5 hidden spline handles, 6283d8fe06 chamfer direction; skasm agreed). Mac green before
  the rebase (clippy clean, non-GPU psui 639/639, app ui_script 5/5, sketch 47+213, scene 318). 06:3x: agent/psui
  rebased on main + fixup autosquashed (backup branch backup/psui-pre-rebase-1202): 31 commits, 28 files; Mac rerun
  item5-test.sh (log resp/item5-test.log, outputs ~/noshape-host/psui-*5.txt).
- POINTER (NOT landing; branch agent/psui-pointer 7014c2f4c3): live maps a clicked whole pixel to (x+0.5, y-0.5) on
  its canvas (246,76 1673x886): 1998 clicks / 438 takes, x+0.5 fits 373 x, y-0.5 fits 223 y, y+0.5 fits 0 (pxconv.py);
  sk28 corners exact (39.8231, 30.4054); live's lines at the projection within 0.3 px (linefit.py). Ours is (+0.5,+0.5).
  The branch adds sketch.rs pointer_pixel_point + skasm's latency_tests.rs:643 and sketch_ui_tests.rs:3016. It breaks
  3 psui feel tests on the Mac (psui-mt4.txt): point disc 9.0 px (wants 9.5-12.5), copied line's glyph row missing,
  sketchtools "trim / hover reach" row moved. Next: replay the branch (sk28, off-midpoint-1mm, part 3) then recalibrate
  those with skasm.
- REPLAY: vibex9 r66 (bg chain /root/psui-scratch/r66-chain.sh -> resp/r66.log; parts p1 42 / p2 46 takes from
  resp/list-p1.txt, list-p2.txt; outputs vibex9 ~/tmp/psui/r63-p1|p2) on agent/psui before the rebase (no pointer).
  The q2 rows listed in NOW are mostly fixed since (dp59-undo 600b8bd6bd, dp59-suppress 387896bdfb, fb55-fill
  1b6e332a56/86c87f5c63): take open rows from the next q2/part-3 rerun, not from NOW.
- LANDS: 2373651c running ALONE in the queue since 06:02 (split of 1). Then acaa3729b8 alone from psui-land (rebase,
  land.sh), then agent/psui (read diff --stat; exclude agent/psui-pointer).
- skasm took batch 45-49 rows PASTE-SKETCH-READOUT, TAB-DELETE-ACTIVE-NEXT, VER-TAB-NOT-IN-WORKSPACE,
  VER-MERGE-HISTORY-AND-VIEW-UNDO, VAR-FIELD-FOCUS-AFTER-CLOSE (lead 12-02): skip them.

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
