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

## STATE 11-30 16:49 (start here)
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
- r40 (vibex9, against 90807546+cell 6): asm40+asm26 20/36, 1004/1123 states (out ~/tmp/psui/r40a; log resp/r40.log);
  hist25 ticket queued behind it (r40h, R40-DONE). Fixes UNCOMMITTED (backup /root/psui-scratch/wip-a40.patch). Mac run
  #2 RUNNING since 18:4x (#1 failed to compile: limit_boxes name clash, renamed all_limit_boxes): resp/a40.sh
  (assembly-ui --lib, local log resp/a40.log, full ~/noshape-host/psui-a40.txt, A40-DONE). If green: commit
  "psui: …" + land.sh; then report to the lead. Batch 44 not on main at 18:30 (check git ls-tree for export-import-live-1130).
  (1) undo in a reopened mate: flip / reorient / a committed offset or limit value are Undo steps (PickState carries
      flip + applied texts; undo_pick takes the window; T1 a_flip_and_a_value_applied_are_undo_steps) - 4 takes.
  (2) a named connector picked: chip "Mate connector 1 of Part 1 <1>" (labeler), selection owner its name, its row
      selected + its instance related (mate_dialog_connectors), a row pick keeps the field focus - 5 asm40-mc takes.
  (3) Limits newly ticked on an edited mate: preview holds the DOF at 0 (clamped) at once - slider-drag-then-limits.
  OPEN: revolute drags (asm26-hinge-drag-to-min/max, -limits-edit, asm40-revolute-drag-then-limits, pin-revolute-drag):
  live turns far less than ours (5 deg vs 86 deg for [250,-80] px); a ray-plane model gives ours, not live's. Check
  what the runner's "face" grab coords are (local vs world) before modelling; maybe live's solver lags a one-move drag.
  asm26-broken-suppress s41: a dialog field "error" vs live "ok" (not looked at).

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

## STATE 11-30 02:56 (older)
- NO MAC until 2026-11-30 10:00 UTC: crate tests via NOSHAPE_RB_HOST=vibex9 rb.sh (scripts resp/ps2*.sh; grep -v
  "noshape-kernel@" before filtering).
- QUEUED 5bfcdd19 (carries d25b5374): hist25 part 2, batch 26, asm26 rows. Not on main at 02:5x.
  WHEN d25b5374 LANDS (lead 02:4x): replay ~5 old-recorder mate takes (recorded before live's page-read switch) to
  confirm their REST transforms still match, plus asm26-fastened-infer-face / -hole (should pass with it). skasm dropped
  its overlapping change for mine.
- QUEUED 9c4f6b0d (03:00, resp/land271.log; was f4a6a1c85d): batch 27 fixes. Esc cancels a held box
  (Viewport::cancel_box + Part Studio capture Cancel); a double-clicked face lights its feature+sketch only when the
  feature has a source sketch (fillet face: nothing); ui_script: a menu row whose live step was timed (liveTiming, no
  moves: run.py live_jumps -> NOSHAPE_UI_LIVE_JUMP) is reached in one move (3 moves crossed the main menu and closed
  Select ▸); "mods": "ctrl" now sets control; run.py select_submenu_unread (live's 11-29 recorder reads Select ▸ open as
  its menu with Select highlighted); live_pointer_from uses liveTiming.at; the 6 sel27 Fillet scenarios carry
  remembered fillet radius 4 mm. T1s esc_while_a_box_is_held_cancels_it, a_fillet_face_double_clicked_lights_no_row
  (+ test_compare.py rules). Not yet replayed: rebuild + replay sel27 (resp/s27r.sh; s27 baseline 11/31, 211/394).
- QUEUED 380b9922 (lead 03:0x decision): Select other lists compare as a set with live's first row first (run.py
  select_other_as_set; live's order varies at one pixel: other-key-boss vs other-twice-cycles). Left after it (s27):
  other-keeps-pick first row (ours Edge of Extrude 1 at the edge pixel, live Face of Extrude 1: a depth tie), and
  other-rclick-overlap set (live 11 rows: +2 Edge of Extrude 2, a 3rd Face of Extrude 2; ours 8). Look after the re-replay.
- QUEUED 23d18c01 (04:0x, resp/land291.log): batch 29 fixes + carries the P0 675c7963 (one result for all).
- NOW (lead 05:0x): batch 30 UI speed, ours vs live docs/parity/speed-live-1130.json (on live's 86b1e2f087; copy in
  /root/psui-scratch/so/speed-live-1130.json). Ours: release build on vibex9, run.py timing mode (NOSHAPE_UI_TIMING=1
  NOSHAPE_PERF=1, step `timing`: dispatch/frame/cpu/idle; tools/perf/ui-audit.sh shows the use). Actions: hover/select
  face+edge on cov2 (face (10,-90,10), edge (10,-100,10) mm) and the STEP (face (0.70,-0.40,1.6), edge (31.45,-0.40,1.6));
  feature-list wheel 1 and 15 notches (STEP: over the Parts list, expanded by default; target part:<name>); Loft
  'Loft normal direction match tangent' dblclick open + Escape; rollback_to drags (above 'Body draft edges', then back
  to the end). Bar: >=100 ms and >=2x live -> fix in psui's area; then tell qa what was measured.
  RUNNING resp/b30a.sh -> resp/b30a.log (B30A-DONE): release noshape + noshape-cli, docs in vibex9
  ~/agents/psui-keep/b30 (cov2.noshape copied from a parity run's tmp; step.noshape via CLI import_files), dumps
  cov2's feature names and the import's tabs. Then write scenarios (start_file absolute) in scratch, run via ~/bin/slot.
  UNCOMMITTED: crates/app/src/ui_script.rs wheel step timed from its last notch (touch -c before the next rb.sh).
- sel27 re-replay DONE 05:0x on the pre-3320d5e6 binary: 21/31, 318/394 (was 11/31, 211/394). Left: clear-in-dialog,
  fillet-field-box, fillet-field-select-menu (focus.kind field vs none), ctrl-click-menu (rows[0] Edit Extrude 1… vs Show
  all), fillet-field-chained-click (items 2 vs 1), fillet-preselect-chain (Edge of Fillet 1), the 4 other-* takes:
  their diffs are on .dialog.text, which run.py's select_other_as_set doesn't reorder: apply it to the select-other
  panel's dialog.text too, then replay the 4 on a fresh build.
- QUEUED 3320d5e6 (04:55, resp/land301.log; carries 23d18c01): Select other reach 8 -> 11 px (live rclick-overlap:
  edges 10.1 px in, 11.9 px out, Euclidean); an edge in front of the nearest face sits at its depth and its unhit planar
  face where the ray crosses that face's plane (keeps-pick: a face first); an edge behind still leads (face-menu).
  Sims: /root/psui-scratch/so/*.py (live camera from the take's state.camera). T1s select_other_by_a_near_edge_lists_a_
  face_first, select_other_reaches_edges_ten_px_away. NEXT: replay the 4 sel27-other-* takes on a fresh build.
- RUNNING sel27 re-replay (04:1x): vibex9 build + replay, resp/s27run.sh -> resp/s27run2.log (S27-DONE), out vibex9
  ~/tmp/psui/s27; baseline 11/31, 211/394. Then Select other keeps-pick / rclick-overlap (see QUEUED 380b9922 note).
- (in 23d18c01) 675c7963 (lead P0 03:1x): Windows CI nav matrix "a triangle click turns as its arrow key": the view cube timed
  a click's hold on the wall clock (490 ms); now the executor's clock (view_cube.rs). Carries 9c4f6b0d + 380b9922.
- Batch 29 replay (03:2x, binary 00:14; vibex9 ~/tmp/psui/s29, scenarios copied from live's uncommitted f1cd3fd9): 6/17,
  562/700. Fixed (in 23d18c01): Variable table follows the open dialog's draft (var29-variable-table-edit s34;
  variable_table::with_draft, PartStudioView::variable_rows); the panel's shown row reads as typed (5 cfg29 takes s7).
  Left: 3 fillet takes need "remembered" radius (cfg29-suppress-breaks-fillet 4 mm, err29-var-fillet-too-big and
  var29-expr-depth-fillet-edit 2 mm) once f1cd3fd9 is on main; cfg29-asm-change-configuration (our start names the
  assembly TAB "start config-blocks asm", live clicks "Assembly 1") and cfg29-suppress-sml (timed pick leaves live's
  dropdown open two reads): both asked in live REQUESTS 03:45. Replay cfg29 again after f1cd3fd9 lands.
- AFTER live's f1cd3fd9 lands: rescore asm26 (3 hinge drags) and hist25 (7 UI-picked starts).
- OPEN hist25 branch-edit-merge s41 (✗ under the merge notice): rerun with NOSHAPE_UI_SHOTS.

## STATE 11-30 02:0x (older)
- NO MAC until 2026-11-30 10:00 UTC: crate tests via NOSHAPE_RB_HOST=vibex9 rb.sh (scripts resp/ps22*.sh; grep -v
  "noshape-kernel@" before filtering, C++ warnings fill the log).
- QUEUED 5bfcdd19 (7 commits, carries d25b5374): hist25 part 2, batch 26 (Group menu, preview read as drawn via run.py
  transforms_as_read by recorder version, Insert opens with Undo off), and asm26 rows: an instance whose part is gone
  reads "error" in the state (node.error), pattern rows tooltip their name (or "has error"), a limited mate's tooltip lists
  "Limits" without values; run.py drops live's trailing "Simulation connection" from tooltips (DECISIONS 11-16). T1s
  a_pattern_rows_tooltip_is_its_name_a_limited_mates_leaves_out_the_values, an_instance_whose_part_is_gone_reads_in_error.
  Lead told. asm26 expected 18/21; the 3 hinge drags and 7 hist25 takes wait on live's retakes (queued by live after
  batch 29): rescore asm26/hist25 when they land.
- RUNNING: batch 27 replay (sel27-*, 31 takes) on vibex9: resp/s27r.sh -> resp/s27r.log (S27-DONE), out ~/tmp/psui/s27,
  binary ~/agents/psui/target/release/noshape (00:14 build). The first try waited 2 h on the slot queue and timed out.
  NEXT: fix its diffs (behaviours "Depth batch 27": double-click selects nothing, Select ▸ chains/loops, Select other,
  box select window/crossing counts, Shift = click, Ctrl-click = context menu, Fillet field entries), T1 each, small lands.
- OPEN hist25 branch-edit-merge s41 (✗ under the merge notice): rerun with NOSHAPE_UI_SHOTS.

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
