# psui (Part Studio UI): current state
Updated 2026-12-08 21:20 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## RESUME HERE 12-09 07:58 (Yekta thread; land.sh --status once; fix forward from the SAME worktree)
- a46a0e57 (worktree psui-cam, free camera P0): tick TICKETS API-FREE-CAMERA on land, remove worktree psui-cam.
  FOLLOW-UP after skasm's 10f37099 lands: add ("view_direction", ""), ("up", "") after ("view", "") on core_tools.rs's
  render_image line.
- QUEUED (worktree psui) 009a4eb1, carries 4a6d066b (= 296b49f7 vt469/vf465-bad-expr/hole452 seeds + 9e663ed2 asm
  menus): 009a4eb1 = vf465-autocomplete s35 (accept_completion points Esc at the committed text: set_escape_text) +
  ed465-dblclick-graphics s12 (mod.rs Click: a pick of a sketch hidden since its frame is re-picked without it).
- QUEUED (worktree psui-handoff) eca7c295: TICKETS P2 DRW-INSERT-VIEW-DOC-PICKER (lead: parked) + tm446 "excluded"
  from step 8.
- UNCOMMITTED in worktree psui (tests running when compacted: dialogs_feel_tests:: then appearance; rerun
  `cargo test -p noshape-part-studio-ui --lib -- dialogs_feel_tests:: a_features_appearance_opens_as_live`, commit,
  land.sh -> refolds 009a4eb1):
  - tools/ui-parity/run.py normalize_live Properties: no longer drops live's Description, Override+Mass kept (ours
    emits both now). pp467 x5 re-scored locally: 3 match + the 2 below.
  - pp467-escape-unsaved s9: app-core properties_dialog.rs text inputs revert_on_escape(false) (Esc keeps "Lid" and
    the caret); dialogs_feel_tests row "Properties / Enter and Esc do nothing" extended.
  - pp467-where-shows s34-44: reader_artefacts selection.items (live's reader keeps the old part name) -> matches.
  - ap467-feature-then-fillet s26/27: os_select.rs: no match = no list (note_list None), DialogTab/DialogTabPrev
    capture closes the open list (actions run before key listeners), search_text() read by feature_dialog ui_state
    focus. New row "keys / a dropdown's text matching nothing, then Tab".
  - ap467-feature-edit s23: appearance.rs edit_appearance Faces target moves Reference::Feature into
    selected_features (row selected, not related). Test: a_features_appearance_opens_as_live extended.
- DEPTH rows: dep1 (vd469 x8, cf469 x2 match; vt469 x4 fixed in 4a6d066b) -> after the land re-replay dep1, tick
  DEPTH-0625-VARIABLE-DIALOG-OK, -CONFIG-TIPS, -VARIABLE-TABLE-CELLS. dep2: sec456/tm460/fl464/gd457 match, hole452 x8
  seeds + ed465 + vf465 x2 fixed -> re-replay dep2, tick DEPTH-2021-PSUI, DEPTH-0157-HOLE/-PSUI. dep3 (vibex9 07:17):
  23/30, ex467 x16 match; the 7 diffs fixed above -> re-replay dep3, tick DEPTH-0252-OUTPUT. DEPTH-0404 done.
- Replays (vibex9 only: vibex8 unreachable since ~05:20; lists in vibex9 ~/agents/psui-keep: dep1, dep3, dragf, msa):
  `cd worktree; NOSHAPE_RB_HOST=vibex9 timeout 7000 tools/tiers/rb.sh bash ~ngyekta/agents/psui-keep/d120.sh
  dep1@main ...` (run_in_background, timeout 7200000). vibex9's slot is busy with qa (2 h waits): split lists.
  Queue: dragf (DRAG-FOCUS-224-232 tick; timed out 07:3x unrun), msa (ASM-MEASURE-436 P1), dep1/dep2/dep3 after lands.
  No list-dep2 on vibex9 yet (copy names from /root/psui-scratch/list-dep2.txt).
- LIVE BATCHES (lead 12-09, P0 interaction feel): B540 hover-on-selection (docs/parity/hover-on-selection-depth-live-
  1209.json, 12 takes), B538 extrude dialog (Enter in Depth doesn't commit; Depth 0 / Thin / Up to own face commit in
  error), B543 select clicks (docs/parity/select-clicks-depth-live-1209.json: plain clicks add, click on selected
  toggles off, Shift = plain, Ctrl+click on Linux = context menu, no select (check it's Onshape's handler, not Chrome's,
  keep per-OS keys), Esc keeps the selection (ours already), empty click clears, double click nets nothing,
  right-click on another face: "2 parts" menu without adding), B545 (lead named it; see its commit). None on main at
  07:58; a waiter (local loop on psui-handoff origin/main for the B540 json) dies with the session: re-check with
  `git log origin/main --oneline | grep -E "batch 54[0-9]"`. On land: make a list of their takes, replay on vibex9,
  fix the diffs, update docs/parity/interaction-feel.md; B540 should settle the matrix's '?' cell
  (interaction-feel.md:1080, mate preview, the part under it).
- NEXT after the above: leftover interaction-feel tickets.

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

## RESUME HERE: NOW-93 (12-07 16:27)

QUEUED 49c05fa1 (4): the 3 of be208d7c (f36fd4a5b2 B442 colours, d6bc8f1456 hole452 seeds, 840e142dcb Sketch plane
field routing) + Measure marks (app-core ui::menu_text_item marks select rows "menu:<name>"; both Measure panels mark
"button:x:measure:<i>", "button:close:measure", "dropdown:<shown>"; ui_script control_name: {"button":"x","panel":p,
"chip":n} -> button:x:<p>:<n>, {"button":b,"panel":p} -> button:<b>:<p>). msp372 retakes (live c7d7a01b, queued): replay
when on main.
UNCOMMITTED in psui worktree (test, then land):
- mod.rs kind_matches: the Origin is no sketch point (Hole locations refuse it; live hole452-box-corner-vertex-ok s8)
  + test default_row_tests::the_origin_is_no_sketch_point.
- mod.rs on_viewport_event: a press on a manipulator handle keeps the focus (on_manip); a plain click (ToolUp with
  manip_drag + arrow_press still Some) blurs at the release (walk6-4c row in dialogs_feel_tests); manipulators.rs
  std_arc_event sets/clears arrow_press. Fixes DRAG-FOCUS (r117: all 9 takes lost focus at "release"; live keeps the
  prior focus; only Plane's arrow focuses Offset distance). Run dialogs_feel_tests + manip feel tests before landing.
- assembly_view.rs: mate HUD ✓ / Solve marked by tooltip (asm453-hud-commit-then-drag s10 "not shown").
- sketch_ui_tests: a_plane_picked_into_the_shown_sketch_plane_field_lets_it_go (sh419 s11 still active=true in r116
  although add_picks sets active_query None; find what re-activates it). Mac run of it in flight.
r116 (h452) 6/14: box-corner (fixed above); sh419 s11 (above); 5 takes (gap-blind-25/through-all/up-to-next s7,
chain-inch/metric s10) differ only at a shot step where live's focus jumps to an unlabelled input with a 14-47 s ti
gap: a live artefact -> tell lead/live, don't chase.
r117 (df list: ch224/cp227/lp226/mc232/pl230 drags) 0/9, all focus at release (fix above). pl230-drag-up: our drag
doesn't grab the cPlane arrow at all (offset stays 25, live 34.9): param_arrow base = frame_of_ref(face).origin, check
it is the face centre (live grabs at [20,15,35]).
r115 asm453 6/8: hud-commit (marked above); revolute-drag-after-ok s13 transform 0.4399 vs live 0.4486 (drag angle
~2 % short). list-v438 on vibex9 holds the asm453 names: rebuild it from the r103 list.
B442: all 14 hs442 match; colours still to confirm with our own shots (r67s.sh + cols.py). tt444 waits live c9f923f4.
msr391: qa's seed drop landed (52b02c6a73): replay ms list.
hole452-enter-depth / -extrude-enter-depth: when live c9f923f4 lands, "endStyle" -> endStyleV2 + the length seeds.
B453 rules (for fixes): pick reach vertex 0-6 px, edge to 9 px, then face; connector = nearest inference point; after
OK a drag turns a Revolute only about its axis (150 px = 63.3 deg), slides a Slider (120 px = 9.65 mm), Fastened moves
nothing; with the heads-up next mate open a drag neither moves nor picks. Mate-solver rows -> core in TICKETS.
qa run-0750 (TICKETS 66d5153338) my sections: ASM-MEASURE-436 (P1), ASM-INSERT-AND-ROWS-418, VIEW-PREFS-434, tooltip/
menu part of CASCADE-438, FOCUS-393-419 (dg393 live none / ours field), VARIABLES-418. Repro suites/uipdepq-1204/run-0750.
NEXT: land the uncommitted set; replay df + asm + h452 + msp372; pl230 arrow; revolute drag; then ARROW-DRAG-401-404,
MENUS-399-416, UNITS-414-DOC-MENU, RUNNER-TARGETS-356-413, the qa sections above.
Open: ce438-sketch-plane-repick s26 (maybe core).
ALWAYS run_in_background with timeout 7200000 (r108/r112/r115/t137 all died at the 30-min default).
Gotchas: sketch UI tests' filter is part_studio::sketch::ui_tests:: (t131/t134 ran 0 tests); after a rebase touch -c the
files main changed (Mac compiled stale drawing views.rs, t134).
Mac rb.sh runs can wait >30 min for a slot behind skasm: always run_in_background with timeout 7200000.
Test filter gotcha: vendor/gpui-pre-macos deprecation warnings flood a "^warning|-->" grep on the Mac: use t115.sh's f().
Diff helpers: /root/psui-scratch/bin/alldiffs-h.py <ours dir> <names> (live takes from psui-handoff),
bin/lsteps.py <name> [from] [to] [ours dir]. Replays: rb.sh bash -c "$(cat /root/psui-scratch/resp/r65.sh)" r65 10 <list>
(list ~/tmp/psui/list-<list>.txt on the host; ~/tmp/psui/affected.txt must exist). Results to fetch:
scp 'vibex8:tmp/psui/r63-<list>/*.json' into a /root/psui-scratch dir.
Hosts: vibex8 psui target trimmed to 9.6 GB 00:5x (debug removed; it regrows to ~28 GB with tests: trim after each).
Open, no rule from live: msp372 Max-dist ties, tg219-switch-purpose.
REQUESTS MSP372-CHIP-X-STEPS (15:04) for msp372 chip-x / close-x / order-swap / unit-swap.
Hosts: vibex9 7.6 GB (release only: keep it < 20 GB, rm release/incremental after replays);
replay scripts r65/r66 trap EXIT/TERM/HUP/INT (DECISIONS bb26bfe85b: stop what you start).
Older open: cl218-suppress-frame, vw391-named-view (REQUESTS 14:52), cell217-height s13, tg219-reedit-sketch-off s21,
ex220-arrow-nudge, wr212-presel s3, sv382-ctrl-toggle s15, text23-hover-select s33, text23-off-face,
fa143-r-neg s5, cs105, cfg46.
Open:
- (cause found, see NOW-60 run.py) dp142-tol-back-none s14 (P2 row DRW-DIM-PALETTE-FIELDS): ours closes the palette on clicking "Tolerance:
  Symmetrical" (996,603) after field click (809,693), mod+a, .01, Enter; live opens its list. The unit test
  the_tolerance_button_opens_its_list_after_a_tolerance_entered PASSES (it focuses tol_a in code, no real click
  into the field, no pointer path), so it doesn't reproduce. Ruled out: the palette's `at` is pinned; touched is
  set by the field click; os_dropdown_menu doesn't close palettes; commit_palette doesn't. Callers of
  close_palette: drawing_tools.rs 67 (tool chosen), 330 (Esc), ~1598 (pointer move > PALETTE_REACH_PX from at),
  ~2334 (sheet click), launcher.rs 155 (launcher_palette_left), palette.rs halo mouse_down (!touched), dropdown
  first-Escape. r96 (vibex9, ~/tmp/psui/r63-tb/, list-tb.txt) replays just this take with a backtrace eprintln in
  close_palette ("PSUI_DBG", patch /root/psui-scratch/tolback-debug.patch, NOT in the worktree now: the binary
  built 07:03 has it). Read: grep -A30 PSUI_DBG ~/tmp/psui/r63-tb/dp142-tol-back-none.json.stderr on vibex9.
  If r96 died: git apply the patch (palette.rs eprintln line only), r65 10 tb, then remove it.
- df144-escape/-undo s3: live artefact (only those two takes, recorded together 12:43, open with "Leave open";
  10 others Heal): told the lead, no change.
- fa143-r-neg s5 (live focus none right after the menu click, field 1.5 s later): timing, low.
Older: cs105, cfg46.
