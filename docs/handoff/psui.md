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
## NEXT (12-01 07:30, start here)
- QUEUED aef8e573 (3 commits: export batch 44, rail/Exit context/relation ✓/yup seed, dock_w). The 06:00 FAILED
  21eb952a was the older 6-commit stack (its batch 43/44 part = 7cebbad2): superseded; merge-tree of aef8e573 with every
  job queued ahead (skasm x3, core-ocf/iso/sp) is clean. Lead told 06:3x.
- UNCOMMITTED in worktree psui (commit as "psui: replays as live batches 49-54: ..." + land.sh once r56 is read):
  * mod.rs ERROR_BUBBLES (3 errors bubble: No intersections…, …isoclines…, Depth, tapped depth… inconsistent).
  * behaviors.rs: WIRE_BODY field picks edges, part_for_field takes WIRE_BODY (Trim curve's Curves); picked_features
    adds a FeaturePlane pick's row (Plane 1 row selected, de49-replaceface s34, import24 split/replace).
  * ui_script.rs: FeaturePlane/ConstructionPlane selection item FACE owner null; new feature's row red = title red
    (edit_title_red; live 11840/11841 states: editing row state == titleState; hole-tapped-5-inconsistent s8).
  * feature_dialog.rs title_red() (ui_state.rs uses it); mod.rs edit_title_red + drawn placeholder uses it.
  * feature_dialog/ui_state.rs: a focused tolerance (±) button reads its box's label (ch53 Tab: "Distance", button).
  * app-core ui.rs: PlacedTooltip.recorded; with_dialog_input_tooltip (quantity_field invalid tip) draws but isn't
    noted in state.tooltip (live recorder never reads it: hl52-errors s10/s24, ch53-errors s28, var45 s56).
  * appearance.rs tess select marked; assembly_ui_state.rs: relation picks = selection items, their rows selected +
    related, instances related, Mate features folder related (live 152/152 relation states; asm42 gear/rack/screw s42).
  * tools/ui-parity/run.py import_units_as_read (+ test_compare.py): drop our Import dialog Units where live's text
    has Units but its fields don't (import24-stl-* 11-29 recordings; behaviours G35b: STL always has Units).
  * seeds: de49-offset-thicken offsetSurface 2 mm; import24-step/stl-offset-surface 4 mm.
- Mac m57 assembly-ui 269 ok + ps check ok; m58 (resp/m58.log, M58-DONE): assembly-ui 269 ok, part-studio-ui RUNNING
  (predates the tol label + tooltip edits: run part-studio-ui + app-core check after).
- r55 (resp/r55.log): 2/21. r56 RUNNING (vibex9, resp/r56.sh, log resp/r56.log, remote ~/tmp/psui/r56a, R56-DONE; 23
  takes: asm42 relation set, de49-replaceface, import24 replace/split/stl-*, imp44-stl-inch, hole takes). Expect: gear
  set past s42, Plane 1 row, stl Units, hole s9.
- Left from r55: app44-appearance s17 focus: live's native-select pick (runner selectOption) keeps the hex input focused
  (live export/text/appearance selects all keep focus); ours drops it (os_ui select_field). Runner artefact: decide
  whether our runner's dropdown pick on an os_ui select restores prior focus. asm43-explode-step/-edit s9: drag from
  world (70,10,14) up 80 px while held: live z +6, ours 0 (part stays selected, no dialog); dock_w didn't fix it; our
  feel test an_explode_drag_opens_its_step_dialog passes: our triad arrow isn't under that point? Needs a shot.
  de49-offset-thicken s30: new part "Part 2" in live (Hole block renamed from Part 1), ours "Part 1": part-name counter
  (core?).
- core's batch 52-54 gaps (12-01 07:0x; core rp /root/core-scratch/rp/{hl52,ch53,mi54}-*.json; takes copied to
  /root/psui-scratch/b5254 since not on main): 1 Tab focus label: FIXED (uncommitted). 2 Fillet Radius "4 mm"
  remembered (batch 51 left 4 mm): when on main seed ch53-tangent-propagation (merge into its chamfer seed) and
  mi54-feature-fillet with fillet length radius "4 mm". 3 hl52/ch53 tooltip: FIXED (uncommitted). 4 mi54-face-mirror
  s21: re-edit, Mirror plane active holding Right plane, click plane Right: live empties it (toggle), ours keeps
  (selection item kind PLANE both clicks). Guess: the click hits the feature's own preview (mirrored face) and pick()
  returns at the made_by guard; live picks through to the plane. Verify with a shot before changing the hit test.
  5 mi54-preselect s3: Part 1 selected in the parts list, then shift-click Right plane in the feature list: live
  selection.count 5, ours 2 (not looked at).
- After batch 50 (82d22d2875) is on main: seed cv50-bridging-spline-to-corner remembered bridgingCurve
  editControlPoints true (account memory; 11-14 bridging takes seed it), replay cv50-* (core's run: vibex9
  ~/tmp/core/rp; copies in /root/psui-scratch/b4950). core's other cv50 diffs (edit-curve s22, isoparametric /
  offset-curve Curves counts) are geometry. de49-moveface-rotate s42 toast = live's slow import (s7→s8 160 s): live-side.
- r53/r54 DONE: imp44-step match; A/B of live's fixed empty click: all 7 pairs equal (no regression); zz-ab-* and
  zz-*-probe files deleted. Remaining r53b diffs not after an empty click (sc17-insert-default-place-ok s6,
  sk37-linear-pattern-rect-then-dim s27, sketch-linear-pattern-typed-count s8, sketch-used-click-then-empty s40)
  and sk38-* (skasm's).
- exp44-stl-custom-typed retake (12dfddedd0) when on main: rerun; nested STL "Y up" vs our one shared y_up flag.
- OPEN asm (live data needed): REQUESTS psui 12-01 05:58 side-face-connector-x-1201 (asm41-over-two-fastened s25:
  normals + origin agree, twist differs; our planar-face X = world x projected, +y for ±x normals; live implies +z
  for Part 2's +x face if the front face's X is +x). Revolute drags: hinge-drag-anchor-1130 still open.
  asm41-planar s29: live pressed page (815,41) = toolbar row (dragPx are page coords: canvas offset (246,76)),
  nothing moved in either; ours errors "outside the graphics area" (states match). Real diff s37 + asm41-parallel
  s24 + asm42-linear-pattern-drag s29: small drags turn our part ~4 deg, live only translates (solver.rs
  solve_dragged_only: free rotation joins the drag's least-squares). asm41-ball s9 open. Batch 40: slider limits
  fixed (871e9a94).
- After compaction: read logs/code with sed ranges <=60 lines, never whole replay JSON.

## STATE 11-30 16:49 (older)
- CELL 6 committed and queued after 90807546 (hover under a reopened Extrude's preview as live: end cap lights only the
  arrow, a held region lights nothing, the reopened sketch's region lights as its face; PointerMove re-runs the pick under
  a preview). Mac run green 16:44 (hover_matrix, dialogs_feel, region, preview: 269/269); cell numbers TFn 402 (live 365),
  TFb 248 (249), PF 348 (308), CF 0, CW 0. Delete branch psui-wip-c6b.
- QUEUE: live batches 39+40 on main: replay batch 40 (asm40 mate offsets/flip/limits, connectors, mated drags) with the
  asm26/hist25 + mate rescore once 90807546 lands. Batch 41 (mate types, errors) queued at live; 42 (Gear, Rack, Screw
  relations, patterns, Replicate) follows.
  Batch 43 (assembly-everyday-live-1130.json, lands with 42 after 41): Hide/Show, Suppress, Isolate (no check mark,
  one Esc ends it), Measure 10/40/41.231 mm (Esc keeps the selection), Section view + its menu, Explode (triad drag
  Distance 6 mm, typed 30, edited 15), Move to new subassembly, Insert via the Assemblies tab, Edit in context (Part 2
  stays selected after Esc; Exit context stays in the Part Studio). Replay each batch once on main.
  Batch 44 (export-import-live-1130.json): Export dialog remembers the account's last format/version/units/Y up/
  individual files across documents; individual files on -> a tab's 3MF/STEP/Parasolid export is a zip, one file per
  part; STEP "Use latest version" = AP242; Import makes a Part Studio tab + a CAD Imports folder; appearance alpha 0..1.
  Check our dialog AND output files against the takes (bytes, triangles, bbox in the JSON).
## STATE 11-30 15:06 (older)
- P0 chain QUEUED 90807546 (14:58), rebased onto core's e7325f5d after 61373759 + ac73feb1 failed on its solver.rs
  conflict (skasm's batch 28 chamfer-leg return vs core's zero-length return: both kept). Carries the Windows fix,
  coverage, label/region fixes. Reported. After it lands: asm26/hist25 + mate rescore, batch 40 replay (0939b1b5 queued).

## STATE 11-30 14:05 (older)
- P0 chain QUEUED 61373759 at 14:02 (07148c87 + 4e92d9af + 9b28521d + the Hide instances coverage line; the 13:34 fail was
  that line). Reported to the lead. Rescore asm26/hist25 + mate takes once it is on main.
- fx8 (13:40): 861/862 green; an_edited_extrudes_region_shows_through_its_sides_as_live failed (the reopened sketch drawn,
  8 levels off live). Fixed: edit_sketches only feed picking (`sketches_pickable_now`), drawing unchanged. fx9 (resp/fx9.sh:
  hover_matrix, dialogs_feel, region, ops coverage + ui_parity) green 14:44; the label/region work committed and landed
  as its own chain (see the land line). Branch psui-wip-1350 can be deleted once it is on main.
- QUEUED NEXT (lead 11-30 14:1x, asm parked): replay live batch 40 (assembly-mates-live-1130.json, 15 asm40 takes; lands
  with 39 after 38) once on main, with the asm26 rescore. Live's rules: mate offsets move the part live in the open dialog
  and follow Opposite direction; limits added after an out-of-range drag snap the part to 0 at once; a connector clicked
  off centre goes to the face centre, on an edge to its midpoint with Z along the edge; a dragged Fastened/fixed part stays.

## STATE 11-30 12:56 (older)
- Test runs: fx4 (12:24) passed the label test, failed the crescent (reproduced) and hover cell 6. fx7 (12:34), after the
  edit_sketches fix: label + region tests pass, cell 6 still off (moved out, see NEXT). fx8 (started 12:4x, vibex9) = the
  pre-land check; read resp/fx8.log (FX8-DONE). Land: `git fetch -q origin && git diff --name-only origin/main | xargs -r
  touch -c && NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` (background, clean tree), then report to the lead (≤5 lines).
- IN FLIGHT (uncommitted; lead: ONE land with 4e92d9af + 9b28521d once green):
  - Label fix (bool b32 ext-add-scope-pick s73): reopened Extrude reads "Faces of Sketch N" when picked from its row (hidden
    Extrude param `groupedSketches`, mod.rs `keep_grouped_sketches`); test `a_reopened_extrude_reads_a_row_picked_sketch_as_its_faces`.
  - core b33 (1) rect-in-rect-unpick-inner: "Faces of" groups only the row's regions (`sketch_row_regions`, not inner), an
    inner region clicked adds "Face of" (live: ["Faces of Sketch 2", "Face of Sketch 2"]; the row picks the frame only).
    (2) face-circles-edit-pick-crescent: live SHOWS the hidden Sketch 2 while Extrude 2 is edited; ours kept it hidden, so the
    click took Extrude 1's face. Fix: `ui.edit_sketches` (a reopened feature's sketches) in `sketches_shown_for_now` and
    `nearest_region_hit(.., shown, ..)`. Test dialogs `extrude_region_clicks_add_a_holes_inside_and_unpick_a_reopened_crescent`.
  - ops ui_parity start: `"plane": "face through [x, y, z]"` sketches on a part face. ops coverage: "assembly:Hide instances"
    (my 55fb06e2's menu item) -> assembly_set_state (coverage:: passes).
  - Hover test hover_matrix `combined_hover_in_extrude_previews_as_live` = cells 3 + 5-sk-LN-facesel (interaction-feel "=").
  - resp/fx8.log: full part-studio-ui lib + ops coverage/ui_parity + model-data. Green -> commit, land ONE land.sh.
- CELL 6 WIP (branch psui-wip-c6b, 15:05; patch /root/psui-scratch/wip-c6b.patch): hover rules in apply_hover_pick /
  before_face_under(hover) / over_preview_end_cap: a held region lights nothing, an undrawn region gives way to its face,
  the preview's end cap lights nothing. With it TFn + TFb pass (TFb was None: the undrawn outer region had no pick id).
  Still off: PF 557 px (the pick goes through the see-through preview to the block top; over_preview_end_cap finds no
  CapEnd of the edited feature in self.display), CF 311 / CW 440 px. Debug showed the CF ray meets z=20 in Sq's OUTER
  region: check first whether the test's Remove (oppositeDirection: true) cuts a pocket at all, and our iso vs live's.
- NEXT (interaction-feel rows "Extrude (New)/(Remove) preview", ≠): cell 6 test in /root/psui-scratch/cell6.rs (paste back
  before the assert of combined_hover_in_extrude_previews_as_live). With the reopened feature's face sketch shown, ours hovers
  its regions but draws them heavier than a face (TFn 771 vs committed 397; TFb 560; live 365 / 249), and a picked region
  (Remove CF/CW) lights 727 / 874 px where live draws nothing new (0). PF (preview top): live lights only the depth arrow.
- QUEUED 07148c87 (my chain, with skasm's commits under it: 57 commits not on main). When it lands: rescore asm26/hist25
  (live retakes 8e14a959e6) + ~5 old-recorder mate takes + asm26-fastened-infer-face/-hole. If it fails: fix forward (Windows P0).
- Local 4e92d9af: T2 bench ops many_parts::big_studio_frame_and_pick_time. STEP hover fast on Metal (frame+pick 8.5 ms).
- REQUESTS 12:12: "Face of"/"Faces of" on Revolve, Thicken, regions (live).

## STATE 11-30 10:05 (older)
- QUEUED 40d9e368 (the P0 chain + batch 29 fixes; the 07:27 batch with bool went red 08:35 and was split). If it fails:
  fix forward at once (Windows P0).
- LANDING 853bbf91 + 2e1c179e: a configured variable's column reads "#width › Value" (config_group_name;
  cfg29-sml-variable-per-row s34, err29-config-var-deleted s34); "*" Select other `index` counts from 1 as live's runner
  (run.mjs rows[(index||1)-1]; ours was from 0: sel27-other-keeps-pick s13, -key-boss s10); UI timing `drawn` = when the
  frame with a new hover highlight (update_hover) or a click's result was shown (perf::HOVER_DRAWN / CLICK_DRAWN,
  perf::last_shown), medians column "drawn". part-studio-ui list module 9/9 (path part_studio::sketch::ui_tests::list::).
- Batch 29 replay 08:5x (binary with the 07:5x fixes): 11/21, 634/765. Left: the 2 above (fixed), asm tab name +
  4 timed dropdown picks (waiting on live, REQUESTS 03:45), sel27-other-twice-cycles s4 (.features.rows[1].related).
- Batch 30, round 1 (09:01, resp/b30t-0901.log): hover/select first frame 4-70 ms on cov2 and the STEP (live first
  220-1990 ms) but that is the first GPUI frame, not the highlight: rerun RUNNING with `drawn` (resp/b30t.log,
  B30T-DONE) and the cov2 list steps fixed (rows are only painted in view: scroll 100 notches to the end first; rollback
  to "B6" = live's 14 rows up; scroll1/spin upward over "Body draft edges"). Binary ~/tmp/psui/noshape-r29b (10:03).
  Then: compare with docs/parity/speed-live-1130.json, fix ≥100 ms and ≥2×, tell qa (ids from roster.md) + lead.
- A stray probe (b30-probe, my slot ticket from 09:00) may still run on vibex9 into ~/tmp/psui/b30p: ignore it.

## STATE 11-30 07:55 (older)
- QUEUED 9fe4f65b (06:12; the d25b5374 chain rebased on skasm's queued e5cc8634 after the 05:10 rebase conflict in
  sketch_ui_tests.rs, both test sets kept; carries skasm's 9 queued commits under mine; Windows P0 in it). part-studio-ui
  lib 857/857 on vibex9 after the rebase.
- LANDING (07:5x, resp/land303.log) bd02a74dc0 + 1306211142: run.py `select_other_rows_as_live` (a "*"+index row = live's
  row text there) and `select_other_as_set` on the panel's dialog.text; the 3 batch 29 Fillet takes carry remembered
  radius; ui_script wheel timed from its last notch (`interval_ms`); Variable table follows the dialog's applied value
  (history.last, not typed text: var29-variable-table-edit s33); gpui-base GlobalState::menu_holds_keyboard: a field
  keeps its selection while an os_menu holds the keyboard (cfg29-sml-variable-per-row s32, err29-config-var-deleted).
  T1s a_right_click_on_a_selected_value_keeps_its_selection, the_variable_table_follows_an_open_variable_dialog (+typed).
- Batch 29 replay 07:3x (binary 06:39, before those fixes): 9/21 incl. 4 sel27-other, 618/765. Waiting on live
  (REQUESTS 03:45): cfg29-asm-change-configuration (doc_tab "Assembly 1" vs ours "start config-blocks asm"; behaviours
  says config-blocks has "Assembly 1", older takes read "start config-blocks asm") and the timed config_param pick
  (live's dropdown still open two reads: cfg29-sml-depth-switch s41, -row-only-error s39, -suppress-breaks-fillet s24,
  -suppress-sml s19). Replay the rest after the land.
- RUNNING batch 30 timings: vibex9 resp/b30t.sh -> resp/b30t.log (B30T-DONE; queued in slot behind qa), scenarios
  /root/psui-scratch/b30sc (b30-cov2, b30-step; vibex9 ~/agents/psui-keep/b30/{cov2,step}.noshape; step = Combine to a
  single Part Studio "8bf0237f68d19914af3307ae", 148 parts as live), binary ~/tmp/psui/noshape-r29, 5 rounds, medians
  by tools/perf/ui-audit-medians.py. Compare with docs/parity/speed-live-1130.json; fix ≥100 ms and ≥2×; tell qa.

## EARLIER
- sketch-tool-insert-image s3: retake asked (REQUESTS "psui 11-27 15:42").
- frame-corner-coped-limit s5 and the other focus disagreements: retakes asked in REQUESTS "psui 11-27 06:2x".

## NEXT
- qa's diffs from live's option-combination batches as filed; interaction-feel rows to verify (archive 11-27).

## Agents

- skasm owns the hover matrix's sk/* cells (lead 11-22); psui the 3D / Part Studio cells.
- Agent ids: ONLY in /root/lead-scratch/roster.md (lead rule 11-19); read it before every message_agent, never copy ids
  into notes. Context cap 200k (user 11-19).
- P0 sketch-vertical-key: matches live on green f6f8069f, 10 of 10 states (qa 11-20).

## Open decisions

- None.
