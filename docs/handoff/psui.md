# psui (Part Studio UI): current state
Updated 2026-12-11 16:26 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktree /root/projects/noshape-wt/psui, branch agent/psui. Commit as yekta (AGENTS.md), subject "psui: …".
- Crate tests (part-studio-ui, scene, assembly-ui) on the Mac's 6-job slot when free: `NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh …`.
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

## P0 REQUEUED 12-11 19:46: 454451a7 (worktree psui-p0: 61ec5cd6 + ef93efb23c), Windows CI 48813482623 assembly-ui
feel_tests::combined_hover_while_editing_an_exploded_view "the triad at the click takes the hover". 61ec5cd6 failed the land
queue (part-studio feel a_box_whose_first_move_ends_on_a_plane_waits_a_move): a scene instance-count change dropped
pick_cache, and a plane lit/unlit changes the count, so a press after leaving a plane had no press_empty and boxed at once.
ef93efb23c: no count check; `Viewport::redraw_pick()` (pick buffer redrawn, cache dropped, hover read at the next move, not at
rest), called by the assembly's refresh_scene when its manipulator frame (ui.manip_drawn) appears/moves/goes. Also
test_view (quick presses) for the 4 assembly test windows and the test waits for triad then manip_hover. vibex9 Linux:
part-studio feel 54/54, assembly-ui 291/291. Check Windows CI after it lands; then remove worktree psui-p0 by exact name.

## UPDATE 12-14 09:00
- On main since 01:16: tooltip live text (af9e343cd0), Material Variable Esc (b27b2388ab), click2 (44518bdfa6), Fillet/Chamfer 2 mm seed pins (fbf4157675), in-dialog menus (060e5b248a), Section view (9a81b402b1).
- Queued: vertex/edge+face part rows on one part 7d425e0e (qa EV1213-VERTEX-MENU-WITH-FACE-SELECTED); edited-mate flip icon 03d8af70.
- Replays (vibex9): r6 25/25 (items 11-14), r7 25/29 (4 Hole = remembered pin), r8 asm 18/20 (flip fixed; drag s20 retake queued at live2).
- Running: r5b (r5part01 + 4 Hole seeds) from worktree psui-r6, out ~/tmp/psui/r5b on vibex9. psui-r6 has UNCOMMITTED seed pins: 4 Hole (pin_hole.py, incl. showTappedDepth) + 4 ev1214-ps-fillet Fillet 2 mm (pin_remembered.py); psui-pin2 has the Hole pins (needs showTappedDepth, already added). Commit pins from psui-pin2 once r5b confirms.
- Next: r9 (/root/psui-scratch/r9ps.txt, 34 seeds, take files from live2 queue branches), r10 keys (r10keys.txt, 15); relay /root/lead-scratch/relay/live2-c153-0750.md.

## UPDATE 12-14 01:16
- Relay /root/lead-scratch/relay/psui-1214-0032.md: items 1-10 done (below); NEW items 11-13 (Boolean part hover incl. inactive-field picks, row-selected face hover off, nothing hovers under an open menu) still to do.
- QUEUED: de492aee (psui-empty: a mixed selection clears on an empty click), a3e4a5c9 (psui-secname: vertex Section view test, rebased), 6444152a (psui-rmenu: in-dialog Copy sketch entities, picked edge keeps part rows under Fillet's preview + Align only when it's the only pick, Esc closes menu+dialog, click-away keeps dialog). Landed: bapp, bsh, empty#1, ctx.
- Replay r5 (vibex9, worktree psui-r5 = main + all of the above + the tip diff + live2 0c4773f94e seeds): seeds in /root/psui-scratch/r5part00/01, logs r5p0.log/r5p1.log; read with grep -hE ": (step|differs|match)|^score|no recording". Item 5 (preselection into dialogs): check its 23 seeds there.
- Tooltip (psui-tip, UNCOMMITTED; diff in /root/psui-scratch/tip.diff): PlacedTooltip `live` re-reads a row tip's text each frame. Likely cause: a tip built before the drag shows again after the drop. Tests (incl. the real-drag a_row_dragged_above_its_input_drops_its_old_tip) pass without the fix too; r5 tells whether the fix changes the replay.
- l2r0 (vibe2, psui-l2) still running; hovr0/x9r2 timed out in slot queues (r5 covers the hover seeds; x9 second ticket still to rerun).

## UPDATE 12-14 00:32

FIRST: read /root/lead-scratch/relay/psui-1214-0032.md (live2's answers to my 4 retakes + preselection-into-dialog findings) and check the guesses below against it.

Queued (each test fails without its fix): 1ee3e427 Boolean row Add appearance only on Subtract; 258f3b86 Boolean merged-preview shift-click toggles its own part; 84de6f5d empty click keeps vertex/midpoint (guess: in a mixed selection the vertex stays: retake 1); a8a51f52 dialog menus' Clear selection with picks; 95e56c38 edge/vertex Section view… through the selected face, selection used up (guess: vertex too: retake 2); f8a0cd31 (psui-rmenu, stacked on a8a51f52's commit) region under preview opens the region's menu with live's rows, picked-target menus in dialogs get Clear selection (retakes 3/4: check Fillet/Boolean target rows, and region/line rows with no other sketch).

Open:
- Tooltip (psui-tip, uncommitted: app-core ui.rs PlacedTooltip `live` text re-read each render for with_lazy_side_tooltip + test a_shown_row_tip_follows_its_feature). Replay tipr0 (vibe2): ev1212-fl-reorder-above-input-tooltip-dwell-stay s6 live "Extrude 2 did not regenerate properly: …" / ours "Extrude 2" from s0 on. BOTH my tests pass WITHOUT the fix (not reproduced): find what notes "Extrude 2" after a real drag (not drop_features directly) before landing; verify by replaying tipr0 with the fix.
- l3r0: 4/5; ev1213-extrude-face-picked-tab-twice: live's first Tab goes to a browser corner button: proposed skip (tell the lead).
- x9r1 12/12 397/397. Running: hovr0 (vibex9, psui-hov worktree holds live2's 11 unlanded hover/empty-click seeds copied in), x9r2 (vibe2, psui-x9b), l2r0 (vibe2, psui-l2, 7100 s timeout).
- Lead 12-14: no builds on vibe2 except uip9 replays via ~/bin/slot when vibex9's queue >=2.
- Mac rb.sh: rustc ICE/incremental-dir vanishing twice on fresh builds: just rerun.
- Worktrees to remove by exact name once landed: psui-bapp psui-bsh psui-ctx psui-empty psui-secname psui-rmenu (+ older psui-click psui-vtx2 psui-flaky psui-click2 psui-zoom).

## UPDATE 12-13 23:20

Four fixes in their own worktrees, each with a test (scripts /root/psui-scratch/ps<name>.sh, logs ps<name>.log; the first
runs' "with the fix" lines were lost to a grep of ^warning, so rerun the with-fix half, then land each with land.sh):
- psui-bapp (on 6847938285): Boolean row "Add appearance to feature…" only for SUBTRACTION (qa EV1212-BOOLEAN-ROW-APPEARANCE-ITEM;
  live: union/intersect none, subtract has it). Test only_a_subtract_boolean_row_offers_an_appearance; rerun bv7jfu33a.
- psui-ctx: menus count a dialog's active-field picks for Clear selection (live: 10/10 non-sketch dialog menus), and Clear
  selection empties that field (clear_selection_from_menu). Test a_dialogs_picks_offer_clear_selection; run b1zyn6q5d.
- psui-bsh: part_for_field prefers the body in preview_before (Union preview merges Part 2 into Part 1's id; Shift-click
  on the cylinder toggled Part 1). Test a_click_on_a_merged_preview_face_toggles_its_own_part FAILS without the fix
  ([[P2],[]]); with-fix run b5s3zkc0k.
- psui-rmenu: ContextMenu target uses preview_region_under (Extrude: Ctrl-click on a picked region gives the region's
  menu). Test a_menu_under_the_preview_is_the_regions; run bhvvfoe57.
- psui-secname (uncommitted, no test yet): edge/vertex menu's Section view… with a planar face selected sections through
  that face (live2 639ffcbf: top face selected → "Section plane 1 (Top)", front → "(Front)"; nothing or only the edge
  selected → no Section view…, ours already). Seeds ev1213-*-rclick-*-section-view-name, ev1213-*-menu-no-section-view.
  Test to write next to a_section_pick_on_an_edge_takes_the_face_above_it (sketch_ui_tests.rs).
Tooltip (qa ev1212-fl-reorder-above-input-tooltip-dwell-stay s6): the feedback test passes, so it misses the replay path;
replay tipr0 on vibe2 (byi134zx7, ~/tmp/psui/tipr0) to read our per-step tooltip.
x9r1 (vibex9 ~/tmp/psui/x9r1/run.log) still running remotely; its second ticket (tail -n +13 of /root/psui-scratch/x9all.txt)
never started. l2r0 (vibe2), l3r0 (vibex9) running.
New from live2 via lead (c116-c120, queued 639ffcbf), to check against ours: in Extrude/Boolean/Fillet/Chamfer a picked
face/part/edge shows no hover, vertices don't hover; no tool: a click at an edge's middle selects its MIDPOINT (POINT of
EDGE), elsewhere the EDGE; an empty click clears a face or edge but NOT a vertex or midpoint (survive 2 empty clicks); a
selected vertex shows no hover; vertex/midpoint hover is an 11 px mark.
qa: EV1212-CONSUMED-TOOL-ROW-MENU is fixed by queued 68479382 (tell qa via the lead). Old worktrees to remove by exact
name: psui-click, psui-vtx2, psui-flaky, psui-click2/psui-zoom once landed.

## UPDATE 12-13 22:47
- Queued: dd4fb3fe (Depth-caret race: a press on an unfocused select-all field selects on the press; test fails without),
  68479382 (consumed New extrude/revolve/sweep/loft row: no Zoom to selection, live2 c115; 5 ev1213 fillet/chamfer seeds
  pin remembered 2 mm). Sent skasm ev1213-sketch-rect-side-selected-drag-corner (selected side follows a corner drag only
  perpendicular in live; ours drags its points fully: scene sketch_mode selection_dragged_along).
- vibe2 v2r02: 19/25, rest = remembered values (pinned) + the skasm drag. vibex9 x9r0 8/12, open (psui):
  - ev1213-bool-union-cylinder-mod-click-picked-part2 s67 and ev1213-extrude-region-picked-mod-click-it s31: Ctrl-click
    menu in a dialog lacks "Clear selection" (menus.rs has_selection reads self.selection only, not the dialog's picks);
    in Extrude live's menu is the picked sketch REGION's (Hide, Hide other sketches, Hide all sketches, Curve/surface
    analysis…, Clear selection, Select, Select other…, Zoom…), ours the face's (Isolate…, Make transparent…).
  - ev1213-bool-union-cylinder-shift-click-picked-part2 s67: Shift-click on Part 2's top (20,15,20) with both picked:
    live removes Part 2 (items [Part 1]), ours removes Part 1 (items [Part 2]). Not found yet (no shift path in the
    viewport Click handler, mod.rs ~3245-3386).
  - cm375-edge-face-sel-4 s8: top face selected, right-click front-top edge, Section view…: live "Section plane 1 (Top)",
    ours "Section plane 1" (menus.rs ~733: an edge has no frame → section_part). Either the selection's planar face or the
    face above the edge (as the Section planes field's edge pick, sketch_ui_tests a_section_pick_on_an_edge…) gives Top;
    ask live2 for the edge menu with nothing selected before choosing.
- Running: x9r1 (vibex9, 12 seeds), l2r0 (vibe2, live2 c110-c113 16 seeds from worktree psui-l2 = main + seeds +
  click patch), l3r0 (vibex9, c114/c115 5 seeds from psui-l3 = psui-zoom + seeds + click patch), pstip (Mac):
  repro test a_dropped_extrude_above_its_sketch_shows_its_error in worktree psui-tip for qa's
  ev1212-fl-reorder-above-input-tooltip-dwell-stay s6 (live error tooltip, ours "Extrude 2").
- live2 c114 (to check in l3r0): no focused field + typing 15 does nothing, Enter confirms 25 mm; Depth abc + Enter:
  dialog stays, field + title error, OK off, abc selected, Esc reverts, 2nd Esc cancels; Tab after a pick leaves the
  dialog (a bottom-right button), 2nd Tab nothing focused. c113: Enter confirms Extrude/Boolean; empty click and Delete
  keep an Extrude pick.
- Worktrees: psui-click (old, replays done → remove), psui-click2 / psui-zoom (queued), psui-l2, psui-l3, psui-tip.

## UPDATE 12-13 21:41

- Depth-caret race (P0 feel), worktree psui-click (branch psui-click, from main, uncommitted): vendor/gpui-base input state.rs `press` now selects all on a left single press of an unfocused select-on-focus field (not only at the next frame's on_focus; under load the field read [0,0] meanwhile); `FeatureDialog::field_state` pub(crate); test fields_feel_tests a_press_on_an_unfocused_field_selects_all_at_once passes (Mac). RUNNING: /root/psui-scratch/psclick2.log = full part-studio-ui + app-core with the fix, then the test with the fix reverted (must FAIL). If green: commit + land from psui-click.
- RUNNING replays: vibe2 ticket v2r02 (25 seeds, from psui-click, log /root/psui-scratch/v2r02.log); vibex9 x9r0/x9r1 (24 seeds: live2 Boolean shift/ctrl/side-face, Extrude ctrl/rim, cm375 retakes, chamfer re-check, 2 race seeds; from psui-mat; logs /root/psui-scratch/x9r*.log). v2r00/01 done (diffs: chamfer pinned, edge menu fixed on main, the race).
- Queued lands: e001e4c8 (undo flake), 5f165cfd (Select other vertices), bc84d914 (Material Variable tab + chamfer pins), da63654e.
- NEW live2 L4 c110 (queued 0edf1516), combined states, to check/port: a second face click adds (no modifier); face selected + hover the Extrude 1 row lights its geometry (~3.9k px), hover the Part 1 row changes the whole window (~39k px); with a row or part selected, hovering a face changes only that row while edges still hover; a shift-added edge looks the same hovered or not; Escape kept every selection (c111 checks whether that is keyboard focus). Replay those seeds once 0edf1516 lands.

## UPDATE 12-13 21:03

- LANDING: c4e18166b8 (queued e001e4c8): open_undo_fins flake (lead P1). Cause: the whole results' key reads the process's latest compiled document (DocumentScripts::from_document), which other tests of the binary set; the tests pass a fixed provider now, and the typed one compiles a document before undoing (fails every run without the fix, Mac).
- LANDING: b6ed99961b (queued 5f165cfd): Select other lists vertices within the pick distance (qa EV1212-SELECT-OTHER-VERTEX-ROW). Open: the corner faces' order among the Top/Right planes (ev1212-view-menu-select-other-escape s4) and the vertex-click order (vertex-menu-dialog-rows s19) differ from live; tests compare the rows as sets.
- LANDING (psui-mat, precheck running): Material › Variable tab + its autofill above the field (qa EV1212-MATERIAL-VARIABLE-TAB, live2 ev1213-material-variable-tab-*), and the 11 ev1213-chamfer seeds pin remembered width 2 mm.
- Queued earlier: da63654e (several-parts gating of the face+edge menu).
- vibe2 replay v2r00/01 (out ~/tmp/psui/v2r0X on vibe2): chamfer 5 vs 2 mm (pinned, above); OPEN P0-feel: a click on Depth sometimes leaves the caret [0,0] instead of all selected [0,5] (ev1213-extrude-depth-focused-hover-regions s31 vs -click-outer-region s31: identical steps, different outcome; 6 bool/extrude seeds) — a race under load (vibe2 ~100); suspect focus→blur(set_selection 0,0)→refocus without select-all, or on_focus timing (vendor/gpui-base input state.rs on_focus/press). Repro not done.
- Next replay list: /root/psui-scratch/next-mine.txt (22: Boolean shift/ctrl/side-face, Extrude ctrl/rim, cm375 retakes, chamfer re-check) from psui-mat after its land; the material seeds use js steps (not replayable).

## UPDATE 12-13 19:43

Landed: 72a1aa421c vertex menu Hide other/all parts (qa EV1212-VERTEX-MENU-HIDE-ROWS); 1550557f62 cleared Depth put
back reruns the preview (not pink), a folded group stays folded on re-tick (fillet edge overflow), 3 Boolean seeds
(b32-bool-union-keep, import24-step/stl-boolean-union) drop the stale Keep tools pin; d21da47de9 face-and-edge menu
keeps Curve/surface analysis/Delete Part/material rows. QUEUED da63654e (worktree psui-tip2, branch psui-edge2): those
part rows only with several parts (live2 cm375-edge-face-sel retake 12-13: the one-part block has none; queued
588f0d2e). Add comment is cloud-only (run.py CLOUD_ONLY skips it).

Replays: vibex9 queue >=2 deep -> vibe2 ~/bin/slot (DECISIONS a30e443a71). RUNNING (task from psui-v2, branch psui-rep
at cbdaff7efc): 75 seeds in 3 tickets, lists /root/psui-scratch/v2part0{0,1,2}, logs /root/psui-scratch/v2r0{0,1,2}.log,
out vibe2 ~/tmp/psui/v2r0{0,1,2}. Read with grep -E ": (step|differs|match)|^score". Seeds = live2 ev1213 selection,
hover, chip, region, menu seeds (list in all2.txt). Earlier rep2 diffs are all fixed (above).

Not yet replayed (landed after cbdaff7efc, notes in /root/psui-scratch/selglobs.txt): dfa656df68 Boolean chip0 x then
re-click appends at END, chip click + Delete no-op, Intersect chip hovers; dd2a178bab / a059d07bdf Boolean tab switches
(each tab keeps its fields; Subtract->Intersect drops Targets); cac37bac66 (queued 8d099bff) Boolean shift-click on a
picked part unpicks / re-adds, click on any other face of a picked part unpicks the part, Ctrl-click opens the dialog
view menu (Confirm Boolean 1, Cancel, Curve/surface analysis…, Isolate…, Make transparent…, Clear selection, Select,
Select other…, Zoom to fit, Zoom to selection, View normal to); check how the seed maps Ctrl (secondary on Mac).

Next: collect v2r0*, fix diffs (P0 feel first), replay the not-yet seeds, report to the lead (<=5 lines). Worktrees:
psui-tip2 (edge2 queued), psui-v2 (replay running), psui-fp (free), psui-handoff.

## UPDATE 12-13 14:56
- LANDED since 10:50: undo stack (stored text retyped = no step incl. the cached-value case; change put back = a step), the
  fillet-full-round pin (3 mm), renamed-feature owner (Feature::first_name / owner_name, set by Feature::rename), rollback bar
  after a drag (ops::studio::reorder(ps, order, moving, below_bar): the bar stays among the unmoved rows), KT3-STL
  (evCollision reads a mesh part as its facets; std booleanStepEditLogic decides the Extrude default, not auto_operation),
  4 Fillet/Chamfer edit seeds pinned to live's remembered 2 mm.
- QUEUED: row tooltips 1c121efc (hidden part "(Hidden)", rolled-back row = name alone, a drop at the very top shows no
  tooltip: the dropped row holds it), cleared field e5fcc60f (Tab on an emptied field puts the pre-typing value back, no undo
  step). Worktrees left: psui-tip2 (tooltips), psui-v2 (cleared fix, rebased on main): remove each by exact name once landed.
- RUNNING at handoff: replay of 9 on vibex9 (task output /root/psui-scratch/rep2.log, out ~/tmp/psui/rep2; names
  /root/psui-scratch/rep2names.txt): the 4 pinned Fillet/Chamfer seeds, extrude-edit-depth-cleared-then-escape, import24-stl,
  fl-rename-sketch-then-delete-it, both fl-rollback-then-drag. Read it with grep -E ": (step|differs|match)|^score". Then
  replay the 3 tooltip seeds (ev1212-part-hover-hidden-part-row-tooltip, ev1212-fl-hover-fillet-error-row-after-reorder-tooltip,
  ev1212-fl-hover-rolled-back-row-tooltip) once 1c121efc lands.
- Replay of live2 L4 72-77 undo seeds on main before these: 23/29 (names /root/psui-scratch/undo72names.txt); all diffs fixed
  above. Reported to the lead 14:5x.
- NEXT (lead 14:56, after the queue): live2 L4 c85 seeds ev1213-flush-pin-top-* (land 0cb1d3a1). A pin's top flush beside
  the block's top in a Part Studio: a plain click ADDS (pin top then block top = 2, the same picture as shift-click);
  shift-click on a selected face removes it; Escape keeps the selection; a double-click on the pin top leaves nothing
  selected; a click on the pin top reports one item (owner Extrude 2, name Part 1). Replay them on main, fix what differs.
- Ops e2e tests live in `--test all` (no e2e target); ops' own unit tests (studio.rs) call reorder too: build ops lib tests
  before landing a signature change (the rollback land failed clippy once on that).

## UPDATE 12-13 10:50
- Landed: 9054e3434f (renamed part's owner), 2c7ee2fa74 (drop tooltip). QUEUED 5cd8f985: circle radius click never on its own
  centre, suppressed sketch → no Edit Sketch…/Show dimensions in the row menu, full round failure blames all 3 fields (FIL3).
- Worktree psui-v2 (branch psui-v2, on top of 5cd8f985): dd191cf550 undo rule + UNCOMMITTED feature_dialog.rs follow-up
  (typed_over keeps the stored ParamValue and put_back restores it when the typed text equals it, so a cached evaluation
  isn't a change) + UNCOMMITTED features_a.rs test an_extrude_of_a_circle_through_the_ui_parity_stl_box_touches_it.
  Mac run of both: /root/psui-scratch/psstl.sh → psstl.log. If green: commit, touch -c, land from psui-v2.
- Undo rule (live2 seeds 610d0bda/d75018982a/75481ada78/79b9e2308b/8c3e81eb, handoff 8031e18003 L4 72-77):
  ✓ unchanged or Escape: no step. Any setting changed and put back before ✓: a step (mod.rs accept_edit `touched` =
  dialog history non-empty → Undo::EvenUnchanged). Typed text: stored text retyped exactly = no step ("2 mm" over "2 mm"),
  "2" over "2 mm" = a step (feature_dialog typed_over / stored_retyped on Blur and Enter). Check the L4 72-77 seeds too
  (Revolve, Plane, Fillet, Chamfer, Keep tools, Centered, Equal spacing, mirror plane, Second end, Draft, Full revolve).
- Replay with fixes (psui-ev, vibex9 ~/tmp/psui/fix, names in /root/psui-scratch/fixnames.txt): 24/27, all queued fixes
  match live; diffs: distance-retyped-with-unit s34 (fixed by the uncommitted follow-up), fillet-full-round s10
  (remembered Radius 3 mm, pinned in psui-ev's seed copy: commit it docs-only), import24-stl s31 (KT3-STL: still New).
- KT3-STL: cause not found; the Mac test above with the real file says whether the regen touch probe or the UI path fails.
- Report to the lead/qa after the next replay: EV1212-POCKET-SKETCH-AUTOHIDE, EV1212-DELETE-PART-RENAMED-OWNER, the two
  tooltip rows, EV1212-SUPPRESSED-SKETCH-ROW-MENU all match live with the fixes (replay above).

## UPDATE 12-13 07:22
- Landed: b63221c68a (was 5306304f: circle centre snap, drop-target tooltip hold, renamed owner, Edit-sketch row). QUEUED b67b52f9 (psui-sw: asm mate-preview hover d4b/d4e test = live, the last open interaction-feel cell; feel doc stale "open"/duplicate rows dropped; LATE-RELEASE-LONG-PRESS ticked). Land psui-seeds (worktree psui-seeds, log /root/psui-scratch/land-seeds.log): 508a9904 pins remembered Fillet 1 mm / Chamfer 1 mm / Plane Point normal (LINE_POINT) in 4 ev1212 seeds; 6ff862a2 live_defects from_step: plate-with-hole s13, revolve-groove s7 (DECISIONS 59d6f80b61: live's iso no-circle and zero-height rect are shortcomings; skasm's zero-size click rule stays).
- Interaction feel: every row in interaction-feel.md is = now. Nothing open.
- Part d1 (12) on vibex9 5/12, 674/753 (now explained: 4 pins, 2 live defects, fillet-pocket-rim = face artefact). RUNNING: post-land replay (8: pocket x2, part-rename, 4 fl-reorder tooltip seeds, fl47) from psui-v2 -> vibex9 ~/tmp/psui/post-land (local /root/psui-scratch/post-land.log; 1st build killed at load 41, requeued); d2 (11, batches 25-26) from psui-ev -> vibe2 slot ~/tmp/psui/ev-d2 (/root/psui-scratch/ev-d2.log).
- NEXT: score post-land; report qa outcomes (POCKET-SKETCH-AUTOHIDE, DELETE-PART-RENAMED-OWNER, tooltip seeds) via lead; score d2; rerun the 4 pinned seeds once 508a9904 lands. Remove worktrees psui-seeds (after land), psui-v2/psui-ev (after the replays) by exact name.
- Open: feat19 15 mm chamfer (core); boss 5 mm chamfer Ok ours / error live (core, lead has it).

## UPDATE 12-13 05:16
- Hosts: Mac pause over (04:45); builds and crate tests on NOSHAPE_RB_HOST=ymini2 again. Replays on vibex9; when its slot queue is ≥2 deep, on vibe2 via ~/bin/slot (≤3 apps, ~/tmp/psui, gates first, staged binary deleted; DECISIONS a30e443a71).
- Landed: 8fc10e3c7f (chamfer blame), 4b3c7ef827 (Section 2nd face plane, Items focus), 5e5e52bd74 (Section arrow focus: sec386-arrow-drag/click 2/2). Queued 5306304fd8 (psui-sw): circle radius click ignores its own centre snap (qa EV1212-POCKET-SKETCH-AUTOHIDE root cause: r 0 at 0.275 mm/px), drop-target row tooltip hold (live2 c0eedca9 ev1212-fl-reorder-*-tooltip-*), renamed part's owner as made (qa EV1212-DELETE-PART-RENAMED-OWNER), no Edit-sketch row for a sketch below its feature.
- After it lands: replay ev1212-bool-union-then-pocket-across-seam-undo-redo, ev1212-chamfer-pocket-in-boss-rim-undo-redo, ev1212-part-rename-then-delete-undo-redo, the 4 live2 ev1212-fl-reorder-*-tooltip-* seeds and fl47-reorder-above-input; report the qa outcomes via the lead.
- Done: arrays 25/25; reorder 27 scenarios (A 12/16, B 13/13); Section part A 10/12, part B 10/11 (both fixed).
- Open: feat19 15 mm chamfer live builds (core); boss 5 mm chamfer Ok in ours, error in live; part d (ev-d + batches 24-26). Worktrees psui-v2 and psui-ev to remove by exact name when idle.

## UPDATE 12-12 21:55
- Host routing (user via lead): crate tests, GPUI tests, clippy and non-replay builds on NOSHAPE_RB_HOST=ymini2 via rb.sh (6-job slot, nice 19, shared with skasm); app builds for Xvfb replays stay on vibex9.
- Queued 43d84a26 (psui-sw, 2 commits): chamfer "Distance of chamfer on face too large." blames only picks one of whose own faces is narrower than the chamfer (model `too_wide_for_own_face`, UI skips failing_alone for that message; live2 fp1212-chamfer-blame-*); Section: 2nd face of one feature = 2nd plane, Items field click takes focus.
- Section replay: part A 10/12 (both diffs fixed above); part B running (sec-b.log). Next: 25 array scenarios (psui-scratch/arr-names.txt, 2 tickets: arr-a, arr-b).
- Open: live builds feat19 15 mm chamfer on a 10 mm block (core); boss 5 mm chamfer Ok in ours, error in live; then part d (ev-d + batches 24-26).

## UPDATE 12-12 18:47
- LANDED 9647ac2c39 (ev-c2 rescore fixes) and 2644679d4a (fillet-full-round s10: live2 fp1212 probe showed live keeps
  Distance Radius / Conic Radius / Width apart and remembers all three on ✓, not Rho; ours already does (radius,
  nonCircularRadius, width); seed radius 3 mm; test a_fillet_remembers_each_modes_size_but_not_rho).
- ev-c3 (17 replayed at 43d0f15b80): 11/17, 1102/1175. QUEUED b70ad2fa (1 commit): a lookup level picked again as it
  is skips set_lookup (✓ stays off; hole-countersink/drilled s10; test a_hole_type_picked_again_leaves_ok_off); a click
  on the grayed DXF Units unticks Use workspace units (overlay fx-units-off; exp377 s14; test
  a_click_on_the_grayed_dxf_units_unticks_workspace_units); bool-subtract-reversed-roles seed dropped (retaken 97850e9a15).
- OPEN: fillet-then-chamfer-adjacent s102: Chamfer 5 mm on (40,15,10) next to Fillet r3 fails in both; live's Entities
  field stays ok, ours red (chamfer() blames its edges on "Failed to chamfer selections."). Needs live's message
  (asked the lead for a live2 probe) before changing the blame.
- NEXT: Section replays (20 retakes 583df3ef + 3 from a64923e6), then part d. psui-ev worktree free again.

## UPDATE 12-12 17:2x
- QUEUED 43d0f15b (psui-sw, 2 commits; folds 444b5ddd): Sweep both-red + 194 patched states + rp45 seeds, and the ev-c2
  rescore fixes (ev-c2: 3/10, 448/522): DXF File name click_places_caret (exp377 s7, test
  a_click_in_the_dxf_file_name_places_the_caret); os_ui::select_field ignores a click whose press closed an open list
  (os_menu::click_closed_menu; exp377 s11; test a_click_on_another_dxf_select_with_a_list_open_only_closes_it); Hole
  table levels marked field:<level> (Hole type, hole-countersink/drilled s10); seeds chamfer-two-distances width 2 mm,
  tx199 Bold/Italic dropped (live2 retook it with a reset).
- PARKED (lead 12-12 17:1x): fillet-full-round s10 (live Conic radius 5 mm, then Distance 3 mm on switching Control; one
  param in ours). live2 is probing per-Control fillet values (switch, ✓, reopen) and reports to psui; act on that.
- RUNNING: replay of 17 (rp45 9 + sweeps 2 + part c 6) from psui-ev (detached at 43d0f15b80) -> vibex9 ~/tmp/psui/ev-c3,
  local /root/psui-scratch/ev-c3.log. Then Section replays (20 + 3), then part d.

## UPDATE 12-12 16:32
- LANDED: part c e24017af8d (a8320ae1), Section view Intersection 15962bf26b (3b866a32).
- QUEUED 444b5ddd (worktree psui-sw, branch psui-sw): Sweep Solid with neither profiles nor path blames both (solid_a.rs
  sweep(), model test an_empty_solid_sweep_marks_both_fields, GPUI a_new_sweep_reads_both_empty_fields_red); 194 older
  states in 56 takes patched ("patched" note; script /root/psui-scratch/swpatch.py); Lock direction's 2 states and Thin
  unchanged. Plus rp45 seeds (lead, skasm batches 26-27): fillet-then-chamfer (fillet 2, chamfer 3 mm), chamfer-then-fillet
  (fillet 3), shell-then-fillet-outer-edge + shell-after-fillet (fillet 2), chamfer-three-edges-corner (chamfer 1),
  plane-point-normal (LINE_ANGLE), plane-line-angle (LINE_POINT), bool-subtract-reversed-roles (keepTools true).
  "dropdown:Measurement is not shown" (chamfer-then-fillet s4, fillet-three-edges s7) = skasm's build predated
  e24017af8d's dropdown->field fallback.
- NEXT: score ev-c2 (still in vibex9's slot queue); after 444b5ddd lands rerun the 9 rp45 seeds + sweep-circle-along-line;
  then Section replays (20 + 3), then part d.

## UPDATE 12-12 14:40
- Part c DONE 6/20 (vibex9 ~/tmp/psui/ev-c/run.log). Fixes in worktree psui-ev, branch psui-evc (uncommitted while Mac tests
  run, script /root/psui-scratch/psevc.sh, out psevc.out):
  - remembered seeds: chamfer-two-distances, fillet-conic, fillet-full-round, fillet-two-edges, sweep-face-along-edge,
    extrude-thin (extrude THIN still to add if missing);
  - app ui_script.rs: `dropdown:<label>` falls back to `field:<label>` (hole-countersink / drilled-through-all s10);
  - os_menu.rs: a native list shows at most 20 rows (NATIVE_ROWS), scrolled to show the checked row last;
    os_ui::select_field_rows, Text Font rows 26 px (tx199 s21); test the_font_list_shows_twenty_rows_down_to_the_current_font;
  - Export DXF: modal focused at open, field:<label> marks, tests in history_tests.rs (Esc on Version list keeps modal).
- Routed via lead: loft-rect-to-circle s32 + sketch-copy-paste-new-sketch s23 to skasm; Sweep Solid both-empty-red probe to live2.
- QUEUED a8320ae1 (psui-evc, 1 commit; Mac full part-studio-ui 1171 + app-core 129 ok). Rerun of the 10 fixed seeds
  running on vibex9 ~/tmp/psui/ev-c2 (local log /root/psui-scratch/ev-c2.log).
- qa EV1211-TEXT-DELETE-COUNT = skasm's TEXT-DELETE-COUNT: asked qa to re-own it to skasm.
- live2: 43 Boolean takes had Keep tools remembered ON (verdicts /root/live2-scratch/l24/kt39/verdicts.json): Keep tools /
  part-count diffs on them are artefacts until retaken. Sweep red-fields probe running (live2).
- NEXT FIRST (lead 12-12 ~15:2x, live2 Sweep probe, 5 cases): a new Sweep, Solid tab, nothing picked: BOTH required
  fields are errors at open, after the Solid click and on reopening after Esc (Faces and sketch regions = active grey box
  with red glyphs; Sweep path = 1 px red outline). Live changed between 12-11 01:18 and 12-12 04:33 (same window as
  Section view). Fix: model-core solid_a.rs sweep(): with profiles and path both empty (non-THIN) blame both
  (err_at(&["profiles","path"], ...)); check the Thin case stays wallShape-only (live 12-12 sweep-face-along-edge: path ok).
  Then patch the 196 older Faces-OK states (Sweep Solid/Surface, both fields empty) with a provenance note, as with the
  12-11 empty-query change; GPUI/model test. Shots /root/live2-scratch/l24/ev/shots/sw1212-sweep-open-*.png (pixels by
  script). Fixes ev1212-sweep-circle-along-line s34.
- Then: score ev-c2, then Section replays (20 + 3), then part d.

## UPDATE 12-12 14:15

- **Section view:** QUEUED 3b866a32. It folds aeeb1e2c, which a restart had cut short.
  - The Intersection graphics are built in the Part Studio: in scene builder `section_intersection`, cut parts' instances are `mask_only` (cap mask only, not drawn, not picked).
  - `section_selected` is None in Intersection.
  - The tab state is `ui.section_intersection`: kept after ✓ and on reopening; Cancel restores it.
  - The assembly's Intersection tab is still dialog only.
  - live draws the z10 fill at the z20 top face (unexplained); ours is drawn at the real cut.
- **Section retakes:** the three old Include-tab seeds were retaken by live2 (a64923e6).
- **ev1212 part c:** still running on vibex9 (remote pid 3919971, ~/tmp/psui/ev-c/run.log). Local wait task writes /root/psui-scratch/ev-c-result.txt.
- **Next, after scoring part c:** the Export DXF dialog. From the lead 14:20, per qa's fields-exp377-face-dxf-3 and a live2 probe.
  - (a) At open, live focuses the dialog itself (no text field); ours focuses the File name input.
  - (b) Live's field labels resolve for File name, Format, Options, Units and Version, and the File name label includes the link text "View export rules". From s7 our driver finds none of them ("not shown").
  - (c) With focus on the Version select, Escape leaves live's dialog open; ours closes it.
  - Fix all three, with GPUI tests. The code is in part-studio-ui flat_export.rs `open_cad_export`. My a0731652 test asserts File name is focused at open, so change it to match (a).
- **Then:** replay the 20 Section retakes plus the 3 from a64923e6 once 583df3ef, a64923e6 and 3b866a32 are on main. Then part d.

## UPDATE 12-12 13:53

- **Landing:** psui-evb QUEUED a0731652 (DXF checkbox focus fix, Hole and tx199 seeds).
- **Landing:** Section view dialog QUEUED aeeb1e2c. Built in worktree psui-facts, branch psui-sec.
  - Standard | Intersection tabs.
  - Exclude | Include as an unlabelled select, with the tooltip "Selection type". The select is `section_dialog::selection_select`, using `OsSelect::set_on_pick` and `pick_item`.
  - The focus after a pick is the select (field, label null, text "").
  - It is in the Part Studio and the assembly. 18 section GPUI tests pass.
- **Not done:** the Intersection graphics. I asked live2 for a Front/iso probe (cut face vs outline; do the halves vanish; does the plane stay; does the tab stick after ✓).
- **Old seeds that still click the removed Include tab:** section-view-include-tab, section-view-include-tab-part, fields-section-view-include-tab-3. Told the lead.
- **Replay:** ev1212 part c (13 seeds) plus 7 part b reruns run from psui-ev to vibex9 `~/tmp/psui/ev-c` (local log /root/psui-scratch/ev-c.log, task bxtnxpydj). It was waiting on the slot at 13:50.
- **Next:**
  1. Score part c.
  2. Replay the 20 Section retakes (live2 583df3ef) once 583df3ef and aeeb1e2c are on main.
  3. Then part d.
- **Cleanup:** remove psui-facts after aeeb1e2c lands.

## RESUME HERE 12-12 13:10 (Yekta thread; compacted at 221k: read narrowly)
- QUEUED (worktree psui-ev, branch psui-evb, 3 commits): a click on an Export as DXF/DWG checkbox takes the keyboard
  from File name (flat_export.rs body_focus + GPUI test a_dxf_export_checkbox_click_takes_the_keyboard_from_the_file_name,
  Mac ok); "remembered" Hole seeds for ev1212 hole-counterbore / hole-simple / hole-countersink / hole-drilled-through-all
  and Text Bold/Italic (sketchText) for tx199-font-pick. If land.sh failed: rebase by hand, re-run.
- Earlier queue (psui-facts): af0ef714, f440693c: check they landed; then recheck the 11 seeded + extrude-edit-undo-in-
  dialog, rerun fl-rename-escape-undo alone with NOSHAPE_UIP_LOGS=1; remove psui-facts by exact name.
- ev1212 part b DONE 36/43 (vibex9 ~/tmp/psui/ev-b/run.log). skasm landed the circle-centre and Copy sketch + Ctrl+V
  fixes on main first (d5e2881fd3): skasm owns the ev1211/ev1212 sketch seeds, don't fix those. Hole/tx199 seeded;
  exp377 fixed (above). Rerun those 5 with part c.
- NEXT: part c (ev-c.txt, 13) + the 5 part b reruns on vibex9 (uip9.sh from psui-ev), then part d (ev-d.txt + batches
  24 bac26e42, 25 47d7c4da, 26 2850be91b2). un559 x4 + dc570-sketch + ex538 (16) retaken by live2 (8cec43f9, da89dfb9):
  replay once on main; un559-next-above-small/-add/-offset now commit Extrude 3 ok in live (core checks evaluator;
  no psui test encodes the old error, lead told). Face-sketch artefact list is EMPTY.
- SECTION VIEW CHANGED IN LIVE (live2 confirmed 12-12; build it, app-core/src/section_dialog.rs shared with
  assembly-ui assembly_behaviors.rs:6117, part-studio-ui part_studio/section.rs): tabs Standard | Intersection (no
  tooltips); fields Section planes, an unlabelled enum dropdown "Exclude" (default) | "Include", tooltip "Selection
  type", then Items to exclude/include. Intersection tab: same fields; view (iso, Front plane): the parts' shaded faces
  vanish, only thin dark lines remain (the section's intersection outline), in a shifted area; back to Standard is
  pixel-identical. Tips: "Section planes", "Items to exclude", "Select default plane" (side button), x "Delete Section
  plane 1 (Front)"; help button. Evidence /root/live2-scratch/l24/sv1212/dlg1.json, dlg2.json and fresh
  /root/live2-scratch/l24/rt/out/sec384-open-face.json. live2 is retaking 20 Section seeds: replay after.
- qa (12-12): bs146-presel s3 waits on a live probe at our click point (EDGE vs SKETCH_ENTITY by click point).

## (older) 12-12 09:55 (Yekta thread; compacted at 211k: read narrowly)
- Worktree psui-facts (Mac target warm; stack folds by its name). QUEUED af0ef714 (Plane midpoint = Edge point GPU
  test) and f440693c (2 commits: Ctrl+Z on a dialog button steps the dialog, only Focus::Box swallows it + fields row
  "Tab, then Ctrl+Z"; 11 ev1212 scenarios get "remembered" seeds fillet 3/4 mm, chamfer 2 mm, extrude THIN). Mac
  part-studio-ui 1166/1166. LANDED before: 32224ffb, b5e0ce4f, 38eb10f9. Remove psui-facts once both land.
- ev1212 replays (worktree psui-ev, detached at origin/main 509ab6610d; script /root/psui-scratch/uip9.sh now prints
  build errors; notes /root/psui-scratch/ev1212-queue.md):
  - part a DONE 28/44 (vibex9 ~/tmp/psui/ev-a/run.log). Routed: bool-subtract-targets-then-intersect (model-core
    basic.rs boolean() resolves hidden Targets for INTERSECTION; live: "Need at least two parts") to core via lead.
    fl-rename-escape-undo: ours no recording, no panic: rerun alone with NOSHAPE_UIP_LOGS=1. After f440693c lands
    recheck the 11 seeded + extrude-edit-undo-in-dialog.
  - part b (ev-b.txt, 43): first try failed compiling noshape-ops on loaded vibex9 (main green); RETRY running (local
    task, log /root/psui-scratch/ev-b.log; results vibex9 ~/tmp/psui/ev-b/run.log even if the local timeout fires).
  - part c (ev-c.txt, 13) next, then part d (ev-d.txt: batches 22-23; add 24 bac26e42, 25 47d7c4da, 26 2850be91b2
    seeds once on main).
- FACE-SKETCH RECORDER ARTEFACTS (live2 handoff, 42c55b9078): live's recorder put face-sketch clicks at z 0 until
  08:52; 34 tilted-view seeds are artefacts until retaken (ev1212 first; live2 marks each retake in docs/handoff/
  live2.md). ev1212 list: /root/psui-scratch/face-artefacts-ev1212.txt (13; part a 2: extrude-new-part,
  extrude-remove-through-all; c 1; d 2); also ex538 (13), fields-ex538 (3), un559 (4), dc570-sketch, batch 27's
  extrude-add-two-bosses. Ignore their diffs; replay each once retaken.
- Live facts checked, ours matches: Full revolve checkbox, Keep tools sticky, Mirror "Part mirror", row-picked sketch =
  1 entry, union apart = ok + no-geometry-change info, Shell 2.5 mm.

## (older) 12-12 05:2x
- LANDED 0631cee1 (UI test scratch dirs); 056399b4 landed as 2e5487218e (7 takes patched: empty active Sketch plane ->
  error; scorer skips the tooltip on "no click" steps).
- QUEUED 32224ffb (worktree psui-rt2, branch psui-csa, 3 commits): planar-face Curve/surface analysis… (menus.rs face
  menu `!mixed || axial`; live2 PLANAR-ANALYSIS 12-12; 164 Part Studio takes patched with a provenance note, 14
  assembly takes NOT, unconfirmed there: /root/psui-scratch/asm-patched.txt); folder Collapse/Expand scorer rule (live
  opens no submenu, FOLDER-SUBMENU); ui_script {"checkbox":"Bold|Italic"} -> ours' "button:Bold|Italic". Mac
  part-studio-ui 1163 green. Remove worktree psui-rt2 (and vibe2 ~/agents/psui-rt2) once landed.
- Sticky dialogs (ruling 7c20a9ab62): already in place via app-core feature_settings + REMEMBER_PREVIOUS_VALUE, ✓-only
  (Extrude bodyType, Chamfer type, Fillet Control/radius/width, Hole units/style/standard/size). Fillet type
  (Edge/Full round) not remembered: no live fact; reported to the lead.
- ev1212 replays (worktree psui-ev, detached origin/main): parts a (44) + b (43) waiting in vibex9's slot queue (task
  logs /root/psui-scratch/ev-a.log, ev-b.log; outputs vibex9 ~/tmp/psui/ev-a, ev-b); part c (ev-c.txt, 12 seeds of
  live2 batches 14-16) next, after updating psui-ev to main; ev1212-extrude-thin not on main yet. Names, commits, live
  facts: /root/psui-scratch/ev1212-queue.md. Fix what differs, report per land.
- bs146-presel s3 OPEN: midpoint of Sketch 2's line reads EDGE owner null in live; waits on a live probe via the lead.

## RESUME HERE 12-11 16:55 (Yekta thread; read narrowly; hand off at 180k)
QUEUED (lead reports results): cfae9e7d = psui-press LATE-RELEASE-LONG-PRESS requeued as is (the urdf e2e that failed
4203f19a passes alone on the Mac: shared export-options state, not ours); 2a7b52d4 (worktree psui, 3 commits): hd569 (a Real
field shows 3 decimals unfocused, every digit focused), msa436 mate-connector-face/-vertex s12 (select_entity keeps a
selected connector row), Measure midpoint look (ui.midpoint_band), and msa436-circle-edges s3 (a press before the pointer's
pick: raycast_reach takes an edge within 6 px (5 over background), unhidden, as the pick buffer; test
a_holes_rim_clicked_picks_its_edge; assembly-ui 292/292 on the Mac). Remove worktree psui-dbg by exact name.
REPLAY DONE 12-11 20:16 (log /root/psui-scratch/replay-uipr.log, rows grep "^[a-z0-9-]*: step"): 24/81 now match, 57 differ.
QUEUED e5eed6d8 (worktree psui-mid, c968333f84): dc574 s21/s30 (a hovered edge midpoint, Reference::Implicit Midpoint,
double-clicked = two clicks, dblclick_related cleared; was the vertex arm) and ed465 s12 (the second press after a curve of the
face-dblclick's sketch takes that curve again, not the edge under it). Mac: --lib double/dblclick 16/16.
Not ours to fix: dc570-block / dc570-plate (live's end shot 160 s / 49 s after the last step, after unscripted clicks: tell
qa/live2 to retake). Open, mine: cv50-bridging-spline-to-corner s10 (live VERTEX in End at edge (40,15,0), ours the midpoint
POINT), der46 s11 / ce438-fillet-edge-repick s26 (related), folder-menu-unpack s4, focus rows (loft-add-remove-intersect-tabs,
rp517, sel27-fillet-field-select-menu, sk28, boundary-surface-new-edit-reedit, chk21-isolate*, cn195, ap467), sec386 s11,
used22 s23 (measure), bs146 s3, maker-face-select-tangent s6, tf399 s34, bo128-* tooltip ("Keep tools" vs part name).
Core-side (values/errors, not psui): cs105/cs62/cc87/ec67/ec499/ec116/hole*/chk21-mass/bo545/ch53/chamfer/circular.
INCOMING (lead 12-11 ~20:50): live since Onshape's 12-11 ~18:00 runtime reports an ACTIVE EMPTY required query field as
state "error" (Sketch plane, Boolean Tools, Shell Faces to remove, Split, some inactive Targets); ours "ok". live2 captures
the look in live/psui/empty-query-1211.md; lead forwards. Visible -> match in dialogs + state report; DOM-only -> decide with qa.
NEXT: the rows the replay still shows; then replay hd569-restore, msa436-mate-connector-face/-vertex, msa436-circle-edges and
dc574 once 2a7b52d4 / cfae9e7d land (dc574 (d) count 0: likely a late release on the loaded host).
Queued replays: unit psui-post1 (hd569 + dc574/hd579 x4 + msa436 + hs543-dblclick-edge, from main), log
/root/psui-scratch/replay-post1.log; ue470 rerun now that fa4246b0 is in. Routing "Table" width: equal by code (reported).
msa436 left: edge-edge-parallel s3: our click at live's pixel (1291,720) on Part 2's edge (60,10,10) selects nothing
(live JKt): needs a run with a pick log.
Field labels: all state; replay fields-*@main once the seeds land.
REPLAYS: dep1 (unit psui-dfm-replay2) waits for the vibex9 slot; tick DEPTH-0625-VARIABLE-DIALOG-OK / -TABLE-CELLS.
Open: skasm owns the sketch-hover takes (walk f5ec7353); core owns rv565-set-block s25 (MERGED-FACE-HISTORY row).
Not in the P0: fields_feel_tests.rs:252 and latency_tests.rs:180 send raw right presses (now covered by quick_presses).

## RESUME HERE 12-09 12:30 (Yekta thread; land.sh --status once; fix forward from worktree psui, branch psui-dg)
- QUEUED (one result, worktree psui): 626d2248 (B549/B552 tests) + 02a0e8e0 (vs418: a Length cell's unitless expression
  gets "(expr) mm"; an expression's result in the document's unit) + c200e82a (B555/B556 tests: Up to face offset
  25 mm back toward the start, 3 ok / 8 red; Merge scope chip click activates the field, its x empties it) + d4b5ea58
  (pref434 takes seed config_files mouse-controls.json; TICKETS VIEW-PREFS-434 note). Lead told of 61aa3e67.
  Test note: FeatureDialog::set_value on a Num field applies one change late in GPUI tests (shown_feature keeps the
  input's text); type into the field (focus_field_selected + keys) instead.
- dg393 had landed (24585843). asm418 landed (bb093789, d7034285). Worktree psui-cam can go (by exact name).
- REPLAYS as LOCAL systemd units psui-replay-{p0,fp,dep}-1030 (logs /root/psui-scratch/replay-*.log, end "REPLAY-DONE"),
  all still waiting on vibex9's slot (qa holds it). p0 = hos, sel, ex538, b545; fp = fp548; dep = dep1, dep2, dragf, msa.
  On results: fix diffs (P0), docs/parity/interaction-feel.md, the '?' cell (:1080); tick DEPTH-0625-VARIABLE-DIALOG-OK/
  -CONFIG-TIPS/-VARIABLE-TABLE-CELLS (dep1), DEPTH-2021-PSUI, DEPTH-0157-HOLE/-PSUI (dep2), DRAG-FOCUS-224-232 (dragf),
  ASM-MEASURE-436 (msa); dep3 re-replay -> DEPTH-0252-OUTPUT.
- B557 (live2 628cdf74, not on main at 12:2x): list ~/agents/psui-keep/list-b557.txt on vibex9 (10 takes). Once it is on
  main and 61aa3e67 lands: `git -C ../psui-handoff checkout -B psui-handoff origin/main`, then
  systemd-run --unit psui-replay-b557-HHMM -E HOME=/root -E PATH=$PATH /root/psui-scratch/replay-unit.sh b557 b557@main
  Also replay p2-left (vs418 x3, dg393 x3) and pref434 x8 then, to tick VARIABLES-418, FOCUS-393-419, VIEW-PREFS-434.
- IN WORKTREE psui (uncommitted, on d4b5ea58): asm371 fix in assembly_view.rs (eval input ~1046: while the dialog's mate
  is incomplete, instances keep result.solved.placements that differ from opened_at) + test
  a_chip_x_leaves_the_mates_preview_pose (assembly_ui_tests.rs ~285). Test FAILS at its first assert (304: "the preview
  moves a part"): run_until_parked + draw doesn't bring the preview eval in this setup; find how other tests wait for
  a mate preview (or check v.ui_state(cx) transforms), then verify the fix, commit, land.sh. Run:
  tools/tiers/rb.sh cargo test -p noshape-assembly-ui --lib -- chip_x a_complete_new_mate undoing_a_fastened
- 61aa3e67 = the queued stack's job id (626d2248 + 02a0e8e0 + c200e82a); d4b5ea58 (pref434 seeds) queued on top, one result.
- pref434 state: seeds landed with d4b5ea58 (constrained-default, preset-acad/-creo/-nx/-sw, reverse-wheel now get our
  mouse-controls.json; bindings already as live). Open: -onshape-constrained-alt s8 (0.35° short per 100 px Alt drag),
  -perspective-reload/-orient-normal-reload need a ui_script "reload" step. Replay all 11 after d4b5ea58 lands.
- NEXT feel tickets:
  1. asm371-chip-x-repick s8 (fix in the tree, above): live keeps the pin at its preview pose (-60) after x empties one Mate connectors chip of a
     new Fastened; ours goes back to 0. assembly_view.rs ~1000 (eval with the dialog's mate: to_mate None -> the asm's
     stored placements) and assembly_ui_state.rs ~321 (a Fastened shows opened_at until ✓). Check which index differs
     first (live lists Part 2 <1> first), GPUI test, fix.
  2. pref434: -onshape-constrained-alt s8 (Alt+right-drag 100 px: live 52.46°, ours 52.11°; vertical live 51.90°);
     -perspective-reload/-orient-normal-reload need a "reload" ui_script step (reopen at the document's view,
     perspective off, orient-normal kept) and the takes' reload wait turned into it.
  3. cd458/cd463 (skasm's sketch rows) and dr463-balloon (DRW454-BALLOON) are not psui's.

## RESUME HERE (12-08 21:55, Yekta thread): QUEUED 612d1529 + 25a01d59 + 5ad4063a; replays p3/p4 on vibex9

- Queued (fix forward from the SAME worktree if one fails):
  - 612d1529 (worktree psui-upd, lead P1, lands alone): update check reads the newest tag from github.com's
    releases/latest 302 before the API (test the_latest_tag_comes_from_the_release_pages_redirect_not_the_limited_api).
    Remove worktree psui-upd once landed.
  - 25a01d59 (worktree psui, branch psui-tips): # list shows an angle variable "30 deg" (vs418-angle s22).
  - 5ad4063a (worktree psui-var): Variable table cells; tick DEPTH-0625-VARIABLE-DIALOG-OK after it lands.
- IN WORKTREE psui, on top of 25a01d59, to commit + land once the Mac run (/root/psui-scratch/mac-t3.log) is green:
  - mod.rs on_viewport_event: an empty box restores the focus it found (cp227 x6, lp226-type-then-drag, mc232-drag-x/-z);
    test fields_feel_tests an_empty_box_leaves_a_number_field_focused.
  - mod.rs start_feature: a new sketch with no plane is dropped quietly when another feature starts (tm460-dialog-open
    s37); test a_feature_started_from_a_planeless_new_sketch_drops_it.
  - mod.rs start_feature: a closed sketch's selected curves open Extrude on Surface (sh419-construction-region s27);
    test extrude_with_a_closed_sketchs_curve_selected_opens_as_a_surface.
  - docs/TICKETS.md: DEPTH-0404 + DEPTH-0157 ticked; notes on DRAG-FOCUS, FOCUS-393-419; new TM460-PLANELESS-SKETCH.
  - app-core var_complete.rs + variable_studio.rs: a Number cell lists every type's units (ALL_UNITS,
    `compute_number_cell`), inner words also at an upper-case letter before a lower-case one (GPa), rows ordered
    upper-cased (live vs477-value-units; REQUESTS 21:21 answer in live/psui/value-units-1208). Test
    a_number_cell_lists_every_units_type_in_lives_order passed on vibex9 (7/7 var_complete).
  - The planeless-sketch test moved into dialogs_feel_tests a_planeless_sketch_ignores_esc_and_its_extrude_button
    (the sketch_ui_tests one asserted before the sketch opened). Mac runs: mac-t3.log (old tree), mac-t4.log (current:
    planeless, extrude_with_a_closed, empty_box). mac-t3 (21:5x): extrude_with_a_closed + empty_box ok; planeless failed
    2/1 sketches: a plane-less sketch has no editor (self.sketch None), so start_feature now keys on the open edit being
    a new "sketch" with sketchPlane empty. mac-t5.log = the run with that fix: commit when green (ignore mac-t4), then
    land.sh. The Mac test build's "1 warning" is the linker's __eh_frame note.
  - NOT in that commit: assembly_flyout.rs `.tooltip_after_press()` + assembly_view.rs group rows `instance:<name>`
    (asm418): need a GPUI test (history_feel_tests.rs:110 pattern) and the p4 replay; commit separately.
- Replay results (d120, tree 25a01d59; our records /root/psui-scratch/{dragf,b459x,p2}):
  - dragf 17/34 (see TICKETS DRAG-FOCUS note). b459x: 34/57 ran (the task hit 2 h), 29/34 match; differ: asm371-chip-x-repick,
    cd458-fillet-arc-end-drag, cd463 x2, dr463-balloon-second-pick. 23 takes never ran (ms463, sp463, tm460, ut460...).
  - p2 10/27: hole452 x5 differ at s1 (live's remembered hole settings), vs418 x4 (angle fixed by 25a01d59; the others
    open), dg393 x3 = NEXT (a press on a feature dialog's header/empty body: live focus none, ours the active query
    field via capture_any_mouse_down keyboard_left=false in feature_dialog.rs ~5326; and an input keeps focus there),
    ed465-dblclick-graphics s12, tm446-tab-menu-empty-then-view s8, vf465 x2.
  - p3 9/27 (notes in TICKETS ARROW-DRAG, MENUS, UNITS-414: un414 is a live recording artefact).
  - p4 0/14, built 20:59 BEFORE the asm418 edits (so not a test of them): group-row-menu s14 "instance:Group 1 is
    not shown", two-rows-menu / hide-two-then-show-all s7-9 tooltip null, insert x 60/47.07 (3 takes), pref434 x8
    camera direction after a preference change/reload (VIEW-PREFS-434). Rerun p4 after the asm418 commit.
- Left open: ad401-3px-fast16 (live's 3 px takes disagree), dr359-drag-face (live REQUESTS 12-08 21:37: Draft's angle
  arc), lf360-tab-switch (live's Thin-tab focus varies), tf399-x-drag-4.
- d120.sh = debug-build replays; `~/bin/slot --list` WAITS for a slot. Records: `steps[i]["do"]`, `steps[i]["state"]`;
  score "step N" = steps[N-1].

## B459 3D feel (live 4b6d38ac, lead 17:4x): queue, ranked by how far ours is off (check each first)

1. Esc with the mouse button still held on Extrude's/Fillet's arrow cancels the whole dialog at once.
2. During the arrow drag Depth/Radius is focused with its text selected.
3. The depth arrow doesn't snap to faces.
4. Fillet hover on a tangent chain lights only the hovered edge; a click on another chain member adds a 2nd entry.
5. Boolean: hover lights alike in Tools and Targets; a part already in the active field doesn't light; a Parts-list
   row click adds the part to Tools; a row hover lights the part in 3D.

B460 (live fb982582, 18 takes; lead: rank with B459 by how far ours is off, check each first):
6. Fillet re-pick: a 2nd click on a picked edge removes it, a 3rd adds it back.
7. Timing: a face click starting a sketch doesn't turn the view; n turns it ~0.45 s eased; ✓ doesn't turn back.
8. Regeneration spinner at the bottom centre only after ~1 s, no text.
9. A list-row click lights the part in 3D in the same frame.
10. Up to face/part/vertex: hover lights the candidate (whole part for Up to part, vertices only for Up to vertex);
    the preview is unchanged until the click; after the pick the focus jumps to Merge scope.

B463 (live 3d29a1d0, 22 takes, lead 20:0x; rank with B459/B460): 11. Boolean: picked parts outlined orange; Subtract
ghosts the consumed tool, Intersect both, Keep tools none; Union + Keep tools = Parts (3); no overlap: Subtract/Union
blue INFO bubbles, Intersect deletes both silently, nothing red. 12. Merge scope: Extrude from a part's face opens
with that part as scope; clicks toggle; scope parts yellow-green while active; empty scope = dark red tool preview;
a missing scope part = red chip "Part of Extrude 1" (BOOLEAN_NEED_ONE_SOLID). 13. Split turns Keep tools on; Trim
to face boundaries fails SPLIT_FAILED. Takes in ~/tmp/psui/uip459 too (list b463).

B459/B460/B463 takes in ~/tmp/psui/uip459 on vibex9 (lists b459, b463); B464+B465 on main (list b465). Ranking replay r120
(resp/r120.sh, cold release build in psui, 21:5x) -> resp/r120.log. Rank items from it.

r118 (v459 with the queued stack, 19:42): 14/22; sh419 x2, pl230 drag-up/escape/then-type/undo, hole452 match. Open:
- msp372 x4 Max dist tie sign (40,-30,-10 vs live 40,30,-10): two faces take the greatest (dz,dy,dx) (measure.rs
  max_row `faces`); msp372 close-x/unit-swap: Measure's × keeps the selection (menus.rs close, panel only);
  pl230-drag-from-face: a straight-up drag is a window box (viewport.rs `p.x < press.x`, was <=). QUEUED 738eb2e9
  (20:2x, stacked on 49a6960a; tests measures_close_keeps_the_selection, a_straight_up_drag_takes_nothing).
- pl230-drag-through s12: live's drag from the arrow's base (same px as drag-up) DOWN doesn't engage at all (focus
  none, 25 mm); ours drags to 15.1. Guess: live hit-tests where the drag starts moving, not at the press. Unproven.
- asm453-hud-commit-then-drag s13: with the HUD-opened empty Revolute 2, live's 150 px drag turns the pin 63.3°
  about Revolute 1 (as with no dialog), Escape puts it back; behaviours.md's note says the opposite, the data wins.
  Ours: no drag with a mate dialog (update_capture `free` needs mate none). A ToolUp without a drag must stay the
  mate click; the drag is undone on the dialog's cancel.

QUEUED 49a6960a (18:2x): manipulator focus + Origin rule + HUD marks (ac6b9f98dd), sh419 s11 plane_let_go + pl230
cPlane arrow at the face's uv middle (9a065304e4). Mac lib runs green (part-studio-ui 1028, assembly-ui 279).
qa tickets answered: RUNNER-MOVE-STEP-442 (on main, 0ee6fb0370), DEPTH-1429 enter-depth (fixed after their green),
tm446 (live start artefact, sent to live), TOOLTIP-444-HOVER-BACK (stale: live retook tt444 in a482c87606, short tip).

