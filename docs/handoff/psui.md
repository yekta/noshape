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

## STATE 11-30 07:55 (start here)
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

## STATE 11-29 21:0x (older)
- QUEUED 77220d18 (63 commits): the hand-rebased re-land + ab71f76ac8 Section face pick (sec24 6/6, 39/39; Mac section
  15/15) + 2c9ca0bc90 batch 25 part 1: toolbar Undo/Redo in a feature dialog = the dialog's history (undo_redo_state, shared
  with ui_script's `undo`; undo_redo_actions buttons now marked button:Undo/Redo); rollback bar: drop_rollback (no roll with
  a dialog open), Esc while held ends the drag (ui.rollback_held + capture Cancel). T1s history_tests.rs (3) + 3 list matrix
  rows, Mac green. ab71f76a was being checked at 20:4x (77220d18 re-queues the same commits on top). Lead told.
- SKETCH-USED-BOX-SELECT: diffs only after ✓; skasm's 4d54a86d8a (main 19:15, after qa's green) fixes it; my copy dropped.
- Batch 25 rest: field mod+z, pick undo, tooltips, restore/switch forgetting undo (session.forget_undo / switch_branch) look
  right in code. hist25 replay RUNNING (vibex9, resp/h25arun.sh -> h25arun.log, prints H25A-DONE; out ~/tmp/psui/h25a on
  vibex9, run.log there has the diffs). Fix what it shows, T1 each, small lands. Panel timing (live 457/948 open, 418 close)
  is live latency: ours must be <= live (release build).
- NEXT: batch 26 (asm26-*, 21 takes, behaviours.md "Depth batch 26": Insert, Fastened inference, hinge/slider limits,
  Replicate/Group menus, free drag Esc, broken mate tooltips): replay as its own slot ticket, then fix.
- After the land: tick FLOW-REGION-UNDER-FACE-PICK fixed row, UIS-ASM-CONFIG-ROW-MARK, UIS-MEASURE-PANEL-VALUE-MARK,
  REVOLVE-AXIS-REFILL-ADVANCES, EXTRUDE-REMOVE-MISS-OK; tell qa to re-score flows 24/36 + wf 32 s42 (P0) and the section takes.

## STATE 11-29 14:5x (older)
- RE-LAND (P1): 10141891 / a6dfbde5 / 1ecf4bb9 FAILED 14:12 (rebase conflict with skasm's queued cad81cb6 in
  hover_matrix_tests.rs). Rebased the whole stack (54 commits) onto origin/queue/skasm-cad81cb6: skasm moved the
  dimension test into `dimension_line_cell(cx, m: &Matrix, line_at, place)` (+ sk_a_dimension_on_a_face_is_gold_as_on_a_plane);
  kept my 0.28 point, at_83 soft/full checks, `m` not `&m`, `z` not `0.`. Risk: soft>=8 && full==0 now also runs on
  skasm's face cell.
  Running: hover_matrix on the Mac (task bmfvehdc7, /root/psui-scratch/resp/ps206.sh -> ps206.log, filter
  `ui_tests::hover_matrix::`; `hover_matrix_tests::` matches nothing). Green -> land.sh (cad81cb6 on main or still queued:
  land.sh rebases on main). Red on the face cell -> loosen for it or measure its own point.
  Mac target: gpui-base was cleaned (a TaskStop mid-build left broken incremental objects: link error _anon...).
- EXPORT-APPLY-RULES-DEFAULT (P2, qa 1695419fc8): FIXED in 8ad611460f (in the stack): the row's ui_state label is
  "Apply export rules to contents View export rules" (live's); live's account remembered it off (first time is on, ours
  too), so the take's remembered has "Apply export rules to contents": false and run.py remembered_export maps it and
  "Export unique parts as individual files". Tick the row once the stack is rebased on main (qa's row isn't in it yet).
- SECTION-VIEW-EDGE-PICK-PLANE (P2): open. The message half needs nothing: live's prompt is a toast gone ~6.5 s after
  the Section view click in all 25 takes (MSG at 6.3/6.5 s, gone at 6.8+, pick or not); run.py already masks ours
  (TOAST_MS from step 0's t; pick-edge step 1 is 4421 ms later). Left: Top vs Front at the edge click [1145,506]
  (live hover JHK = top). Hypothesis: live hit-tests at the exact CSS point, ours samples the pick pixel's centre
  (+0.5 px, below the edge line -> Front). Check our pick-buffer sampling vs the projected edge before changing.
- cached_rows regression (P1, after the re-land): the features Slice is never re-rendered after the first regen
  (ade notify reaches Slice 18 = features, but no re-render until the edit; true at dc401 too, test passed only
  because nothing redrew). d2150's edit triggers 3 renders with planes 123 -> row keys change. Debug patch:
  /root/psui-scratch/resp/dbg2.patch (mod.rs, sketch_ui_tests.rs, cached_slice.rs, vendor gpui-pre app.rs/window.rs
  NOTIFY/INVALIDATE prints, enable with NOSHAPE_DBG_NOTIFY=1, script ps202.sh). Suspect App::notify's live_invalidators
  (tracked_entities) empty for the slice -> no window invalidation. Revert all debug before committing.
- feat19 replay (b2rj5ag7i, seed19run.log): built 14:05, waiting for a vibex9 slot.
- qa: ERR-MISSING-SELECTION verified (no action).

## STATE 11-29 13:1x (older)
- Queue: 4398be3b QUEUED 13:1x (47 commits, carrying 99fd3cf9 and 4dc1cd14): region tint iso fix; qa P1 marks config_row /
  measure_value; dimension lines 1.25 px SMOOTH (P0 FEEL-DIM-SELECTED-REF-LINE-YELLOW partly: next an sRGB-space alpha for SMOOTH
  lines, our linear blend leaves too many full px); a chip's × no longer disarms the refill advance (live feat19-followup-1129; the
  graphics toggle-off and the assembly mate dialog keep rule 6); a Remove that misses commits on ✓; ASM-STANDARD-CONTENT-DEFAULT-ITEM
  ticked. After it lands: tick UIS-ASM-CONFIG-ROW-MARK, UIS-MEASURE-PANEL-VALUE-MARK, REVOLVE-AXIS-REFILL-ADVANCES,
  EXTRUDE-REMOVE-MISS-OK; tell qa (flows 24, 36, 32 s42).
- ps186: full part-studio-ui lib 823/824 on my branch, only cached_rows_stack_in_a_long_list (106 of 120): the lead's check at PLAIN
  main still to do (after the queue).
- NEXT P1 FEAT-STICKY-FILLET-CHAMFER (no infra yet; prefs.rs has InsertMemory/StdMemory as models): a FeatureMemory in
  noshape_ops::prefs (per account), written on a new or edited feature's ✓ (not Esc), applied when a new dialog opens: fillet radius
  (the value, not the expression), chamfer distance (angle untouched), draft angle, hole standard + size; not extrude/revolve/shell.
  The batch 19 replay then needs the remembered value as part of each take's start (live: the previous take's).
- Region tint Top/Bottom still off (ours (162,146,113)/(156,141,111) vs live #9d9483/#8b8271): waits on REQUESTS 08:1x preview-shade-1129.
- Then: batch 19/20 rows as qa's replays score them (qa queued both on vibex9); live 09:4x answers in live/psui/feat19-followup-1129.

## STATE 11-29 10:5x (older)
- Land: 55eb9e97 (the 08:1x stack) CHECKING in the queue since 10:37. Everything after it rebased on main 10:4x and queued with
  land.sh 10:5x (carries 55eb9e97): handoffs, b19 tickets, 45188a1aba arrow + Revolve face handle, 1b2f1a9b6b Insert copy, ticket notes.
- Done 10:xx: (1) FEEL-CORNER-BREAK-VERTEX-PICK arrow: manipulators drawn SMOOTH, idle core 2.0 px, shaft +0.5 px; T1
  an_idle_arrows_shaft_is_antialiased_as_live; field_edge_spline_picked's warm count skips px on the white-#ffa90a blend line (the
  arrow's AA edge). (2) Revolve face angle handle at face_anchor (T1 a_revolved_faces_angle_handle_sits_at_the_faces_middle, y −10 right).
  (3) ASM-INSERT-PART-ROW-PENDING-LISTED: ui_state lists a second copy from the row click (the at-✓ rule came from REST takes).
  Mac ps182 full part-studio-ui: 820/822; ps183/184 targeted all pass, clippy clean.
- Mac-only (?) failure: sketch_ui_tests cached_rows_stack_in_a_long_list "106 of 120" (twice, ps182/ps183); my diff doesn't touch
  the row cache. If the queue fails on it, dig (feature_row_key: slot / planes-by-feature counts during Plane 120's preview).
- Batch 19 (takes from live 6c496cf9c1, not on main): 27/48. Kit /root/psui-scratch/b19run.sh, out b19/, viewer b19steps.py. Rows
  "psui 11-29 09:4x": MANIP-DRAG-FOCUS half fixed (Extrude remove = a crossing box ours fills with 3 faces, live none: open);
  REVOLVE-CONTAINED-ADD-NOTE = core's NO_GEOMETRY_CHANGE for an Add inside (oracle E9) vs live none for a face's own revolve:
  live asked; RELATED-ROWS-MERGED-FACE needs core's display to carry a merged face's other parents; FEAT-STICKY, EXTRUDE-REMOVE-MISS-OK,
  REVOLVE-AXIS-REFILL-ADVANCES wait on live (REQUESTS 09:4x).
- Live asked: 08:1x (preview shade, region tint), 09:4x (sticky, Remove ✓, advance), 10:0x (retake asm-insert-config-large-ok /
  place-twice-ok; Standard content default item for qa's ASM-STANDARD-CONTENT-DEFAULT-ITEM; contained Add messages).
- LEAD 11-29 10:5x orders, in turn: (1) the region tint ✗ (PS-REGION-FIELD-PICKED-TINT: our Extrude preview's per-view shading vs
  live's; live/psui/region-tint-1129/index.md; preview-shade-1129 asked in 08:1x); (2) live's answers to REQUESTS 08:1x / 09:4x / 10:0x
  as they come; (3) the b19 replay once it's on main. Also: once the queue is through (4dc1cd14 QUEUED 10:42), run
  cached_rows_stack_in_a_long_list once on the Mac at plain origin/main; main's macOS CI passed it at 04a67bf262, so if the Mac host
  fails it too, make it deterministic (fixed window size and text metrics), P2, not a land blocker.

## STATE 11-29 08:1x (older)
- Land: land.sh 08:1x QUEUED 55eb9e97 (log /root/psui-scratch/resp/land177.log) the whole stack: mass button 41708df123 + clippy
  463f5e941b, TICKETS dedupes, runner rules 60994d1e1c + 8f8e339e34, b18 tickets 26321aab0e, hover-matrix-1129 1601c74668,
  autocomplete 71bfcb8a0d, Configure toast 703f1e780c. The queue on vibe2 was hours deep (my 1ecf4bb9 / a6dfbde5 /
  10141891 / 60994d1e jobs still pending at 08:00). The lead reports lands; never poll.
- Hover matrix (docs/parity/part-studio-hover-matrix.md): 111 =, 3 ✗, 0 L of 114. Mac ps175: 289 hover_matrix + plane
  tests pass. Fixes: rolled back (rollback_index < features.len(), no dialog) a SketchRegion doesn't preselect
  (behaviors.rs rehover; the click uses the GPU pick, still selects); PLANE_PICKED_FILL #fad082 @0.4 (palette.rs; overlay
  blends in sRGB, not linear: fits feel/mirror (247,232,202) and 1129's #f0e3c6 over #e9eff4). Test
  rolled_region_hovered_lights_nothing_and_its_click_selects uses its own start (Sketch 3 circle r12 at (-30,-20), spot
  (-24,-20), Sketch 4 after the bar) because SK_CENTRE is the circle's centre POINT, not its region.
- PS-REGION-FIELD-PICKED-TINT still ✗ (numbers in TICKETS; ps173/ps174): live centre #ae9b79 iso / #9f9685 Top /
  #88806f Bottom, no centre dot; ours iso centre (112,131,141), interior #969178..#a8a891; Top #8d8466 + grey dot
  (154,154,155); Bottom #94886a + dot (153,153,153); our rim #ffa90a 234 / 306 / 306 px (live 264 / 216 / 208). No
  single tint fits Top and Bottom: our Extrude preview's shading by view differs from live's, so the preview look comes
  first (maybe ask live for the preview with nothing picked). Test set aside: /root/psui-scratch/region_field_picked_tints.rs.
- Configure toast (qa CONFIG-PARAM-ADDED-TOAST, TICKETS 2664e6d9c8 on main): fixed 703f1e780c (ui.configure_note:
  stays after ✓, cleared on cancel); tick the row after the land rebase (the row isn't in my tree yet).
- Autocomplete (var_complete.rs): after a number, first-letter functions only for the default unit (mm/deg) or an
  unmatched word ("1abc" → abs(); "3 cm" → cm only (skdim18-typed-unit-cm/-ft/-angle-rad).
- Batch 18 (/root/psui-scratch/b18, all 39 + mass copied; run.log score 23/39 on main's runner): 13/24 compared differ-free with
  the runner rules. Filed (TICKETS "psui 11-29 06:5x"): skasm SKETCH-FIRST-RADIUS-SCALES, -FIRST-CIRCLES-DISTANCE-SCALES,
  -FIRST-ORIGIN-DISTANCE-PIVOT, SKETCH-DRAG-FREE-CORNER-WIDTH-ONLY, SKETCH-ANGLE-REFLEX-BEHIND-VERTEX; runner P3 for
  typed-variable-expr (drawn size carried into scaled geometry). Open: delete-horizontal-glyph isn't replayable (live
  ticked Show constraints in live-only steps; ours never shows the glyph): ask live for a replayable toggle or drop it;
  matrix-circle-circle s19: live's box shows 25.05823 (centre distance) while its value is 32.768 (far rims): qa's
  circle-rims follow-ups (live 7aa37d32a0) cover it; dblclick-click-away and point-line-order wait on live REQUESTS
  "psui 11-29 06:3x" (not answered at 08:00).
- NEXT: tick CONFIG-PARAM-ADDED-TOAST; batch 19 replay (feat19-*, 48 takes, behaviours "Depth batch 19") via uip-some.sh on
  vibe2; live's click-away answer → fix; region tint after the preview look.

## STATE 11-29 06:4x (older)
- Queued (land.sh 06:3x, after a clippy fix 463f5e941b): mass button/dialog 41708df123, TICKETS dedupe, ASM-MASS-PROPERTIES-BUTTON
  ticked (replay mass-properties-asm-two-instances 5/5 match), runner angle rule 60994d1e1c. Unqueued: 8f8e339e34 (runner:
  clicked radius 2 px, Diameter readout 4 px, angle whole on one side). The lead reports lands; never poll.
- UNCOMMITTED, untested: hover_matrix_tests.rs: live hover-matrix-1129 cells (transparent SPLINE_EDGE / CYL_SILHOUETTE in both
  transparent tests; rolled_silhouette_*; b3_cell_with(rolled) + b3_rolled_alike! origin/connector/plane/region;
  rolled_region_hovered_lights_nothing; field_plane_hovered / field_plane_picked (#f0e3c6)); region_field_picked_tints (live
  region-tint-1129: centre #ae9b79 iso / #9f9685 Top / #88806f Bottom, rim #ffa90a). Mac run ps172 (bszd9vsnm, log
  resp/ps172.log; module path is hover_matrix::, not hover_matrix_tests::). Fix what fails (failures = our look ≠ live:
  fix the look, not the test), then update docs/parity/part-studio-hover-matrix.md (8 L → =, region ✗ if fixed) and land.
  PS-REGION-FIELD-PICKED-TINT (TICKETS 82): our picked region fill PICKED_REGION #cd9d3c @0.34 (scene builder.rs ~1550);
  live = rim + the preview through it, no amber tint; on Part 1's bottom flat #758289.
- Batch 18 replay running on vibe2 (bildfj3v9, out vibe2:~/tmp/psui/b18, run.log; copy json to /root/psui-scratch/b18 and
  recompare with `python3 tools/ui-parity/run.py --compare-only --out /root/psui-scratch/b18 <names>`; step viewer
  /root/psui-scratch/b18steps.py <name> lo hi key.path,...). 22/39 done at 06:40. Triage so far:
  - match (with runner rules): mass, angle-previews, angle-text-drag-quadrant, delete-dimension-frees, delete-line-takes-dims,
    diagonal-text-drag-switch, diameter-text-drag-around, line-diag-previews, matrix-circle-alone, matrix-line-diag,
    matrix-point-line-order.
  - skasm tickets TO FILE (solver): (1) first dimension = RADIUS scales the whole sketch (arc-and-circle-kinds: ×1.2105 about the
    origin; ours returns early on radius and on a non-point external, the X axis); (2) first dimension = horizontal distance
    between circles scales all, radii too, about the geometry's box centre incl. radii (circle-circle-previews); (3)
    drag-defined-vs-free: dragging the free corner of a width-only rectangle (30,20)->(40,30) moves nothing in ours (live
    height 30.15); (4) matrix-angle: placed behind the vertex live 315° (reflex), ours 44.8 (sector_angle in scene
    sketch_mode.rs ~9618 gives ≤180; needs reflex Angle values in the solver).
  - waiting on live REQUESTS "psui 11-29 06:3x" (click away from a dimension box: applied or kept; Esc after): dblclick-click-away
    (live commits 45 on a click that selects the Front plane), point-line-order step 36 (live's one Esc ends the tool).
  - open: delete-horizontal-glyph (px click (1361,543) misses our glyph: rerun with shots and find ours); matrix-circle-circle
    (live's box shows 25.05823 centre distance while the dimension is 32.768: likely a live defect → ask the lead).
- Then batch 19 (feat19-*, 48 takes, behaviours "Depth batch 19") is psui's.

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
