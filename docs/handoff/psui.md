# psui (Part Studio UI): current state
Updated 2026-12-09 12:44 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## RESUME HERE 12-10 03:1x (Yekta thread; read narrowly; hand off at 180k)
- CRATE TESTS ON THE MACS ONLY (lead): `NOSHAPE_RB_HOST=ymini2` (or ymini) tools/tiers/rb.sh bash -c "$(cat s.sh)";
  vibex9 = app builds + replays only. Before each run `git diff --name-only | xargs touch -c` (rb.sh keeps mtimes).
- QUEUED a1abc044 (worktree psui, branch psui-dg; folds f174340d + 3bc37a56): B574/B577 double-click, rows 76/77/111/763,
  row 38 (shown sketch point in the vertex square), Measure closes on a feature dialog, plus:
  f3c05e0eee tarc581: sketch_mode `in_pixel_square` / `pick_pixel_centre` / `in_point_square` (pixel centre within 8 px
  per axis; the viewport pointer when it maps onto p, else the click's pixel point unshifted (+0.5, -0.5)); sketch.rs
  in_sketch_reach + `sketch_reach_pick` (also drawing tools' hover) via `Sketch::pick_on_screen_in`; Tangent arc start
  `tangent_arc_start` from the UNSNAPPED press (`press_at`): a curve end in the square, else the nearest curve within
  CURVE_REACH_PX 7.8 -> its nearer end; held snaps on sketch points ignored. Rows 116 + 2021 "=". Test
  sketch_hover a_lines_end_lights_and_starts_a_tangent_arc_in_its_8_px_square; old test
  a_click_on_a_line_past_its_ends_reach_takes_the_line now on a level line. a835450f04 ks585: S toolbar also with a
  feature dialog open, one Escape closes toolbar + dialog (mod.rs Cancel), clamped inside the view (behaviors.rs);
  test ps_audit s_opens_the_shortcut_toolbar_in_fillet_and_one_escape_closes_both. Green on ymini2 (scene 409, sketch
  53, part-studio 1047). Fail -> fix forward.
- live2 batch 587 (live/psui/pick-square-1210/, psui 12-10 top3): slanted line / circle centre / arc end agree with the
  square; Tangent arc from an arc's lit curve starts at its end (ours: nearer end).
- NEXT (P0 feel): Line tool per 587 p1a/p1b.json (summarise with python: walks[dir][out|in][k] = lit ids, clicks[dir k]
  = pre-lit + line p0/d0E mm, 4.076 px/mm, E page (1228.62, 519.06)). Live's "E lit" in the Line tool = E in the current
  INFERENCE: a fresh jump to +x 8 lights IB (not E), +y 8 nothing; k 7 lit and the click lands ON E; k 8-10 land off E
  at the pixel centre, aligned (y = 0 / x = E.x). Walking out from E (woken) E stays lit to 12 on +x / +y (its H / V
  alignment), the +x+y diagonal lets go at 8 (7.88, 7.56 px). Mid-shape (p1b) the same. Ours: Line-tool hover goes
  through sketch_hover_id (GPU pick held to in_sketch_reach = the 16 px square, so a fresh +x 8 lights E: 1 px too far,
  as the old 10 px circle did). Likely fix: with a drawing tool other than Tangent arc's start, a sketch POINT lights
  only while the inference uses it (snap or alignment with the woken point), not by the pick square.
  IN PROGRESS (UNCOMMITTED in worktree psui, on a835450f04): sketch.rs `points_light_in_square()` (no drawing tool, or
  Tangent arc before its start) gates the square in `sketch_reach_pick`; in `sketch_hover_id` (before "Nothing of the
  sketch under the GPU's pick") a drawing tool's point = the one `ed.inference` takes (CoincidentPoint / HorizontalWith /
  VerticalWith), else a GPU-picked own point gives way (`pick_at_pointer_without`). New GPU test sketch_hover
  a_line_tools_point_lights_only_while_its_snap_or_alignment_takes_it (log /root/psui-scratch/t-l587b.log) FAILS: (a)
  walking out on +x / +y E lit to 8 only, not 9-12 (our H / V with E doesn't hold or light past 8: check the inference
  at k 9-12, HorizontalWith(E) present? woken?); (b) diagonal 8 still lit; (c) fresh jumps to +x 8 / +y 8 light E (live:
  not; likely our inference aligns with E there: live aligns only with WOKEN points, and leaving to E+(60,60) may unwake;
  check `self.woken`); (d) the clicks made no line ("started the line None"): the test's click flow (first click, move,
  second click) didn't create a line: debug that first. The other 34 sketch_hover + sketchtools tests pass with it.
  If it can't be finished, `git diff > ~/agents/psui-keep/l587.diff` and drop it; a1abc044 doesn't depend on it.
- THEN: once core's 695951d9 (loft cone) lands, replay es233-loft3-face s38 on vibex9 to close MENUS-399-416 (Section
  view offered there; lead 12-09 23:3x).
- After lands: replay vt469-value-commit-keys, B557, pref434, vs418/dg393, ad401/ad404, dc574 + dc577, hd579-* (live2's
  takes); remembered seeds for B558 and hole452 takes; tick FIELD-ESCAPE-REVERTS-INVALID, CONSTRAINED-SURFACE-PRESELECT;
  REQUESTS "Hole depth not remembered" -> resolved by B569.

- QUEUED 244fc957 (9 commits, folds 783abd71): pref434, ARROW-DRAG-401-404, asm371, vt469 (eval_num_in names a wrong-kind
  value "Cannot use 0 deg (angle) as length." via format_quantity_exact + ° -> " deg"; Variable cell blur), 61 take seeds
  "remembered" (per take from live's first-open field, ~/tmp/psui/seed.py), TICKETS. Tests green (t-vt469b, t-rem logs).
  Fail -> fix forward from worktree psui (branch psui-dg).
- B561 (lead, after vt469): live2 field-defaults-1209: last ✓ value kept per user on the server, any doc, reload, errored
  Draft too; restored 5/5/3 at 13:55. Ours: app-core feature_settings.json from std's REMEMBER_PREVIOUS_VALUE hints;
  tests only_radius_and_measurement_carry… (Fillet), a_chamfer_opens_with_the_last_committed_distance,
  a_draft_opens_with_the_last_committed_angle_even_an_errored_one (in 244fc957). REQUESTS "psui 12-09 13:57" asks live
  which other dialogs carry (Extrude, Revolve, Shell, Thicken, patterns, Hole, Move face, Rib, Helix…): match its answer.
- REPLAYS (units from psui-handoff = origin/main; logs /root/psui-scratch/replay-<tag>.log, REPLAY-DONE at the end):
  - done: fp548, hos, dep1: only diffs the 12 mm/1 mm/6 deg defaults (now seeded) + the 2 vt469 (fixed above).
  - running: p0 (sel, ex538, b545), dep (dep2, dragf, msa), b558 (15 takes of live fab38179 staged in vibex9
    ~/tmp/psui/b558x, list-b558: 7 ms558 arc picks + 8 retaken presel takes). fab38179 not on main yet.
  - menus: unit psui-replay-menus-1444 (replay-unit-psui.sh, worktree psui): list-menus (es233-loft3-face, msr400-sphere-revolve,
    rh439 x2, vt469 x2), log replay-menus.log.
- B558: GPU test feel_tests a_small_arc_picks_its_midpoint_or_end_until_zoomed_in (UNCOMMITTED in worktree psui; live's
  camera + mm/px, our pointer at live's clicks): all match but 252 deg (ours vertex, live midpoint). Live's vertex at
  1107.66 px: pointer px 1101 misses, 1102 takes it = ~6 px across (a 1 px point in the ±5 square); ours ~8 (builder.rs
  vertex PointSprite size 6 + PICK_RADIUS 5) = interaction-feel "7 across / 9 diag". Lead 15:4x: wait for live2's sweep
  (REQUESTS "model vertex pick reach, sub-pixel"), change once on it; then commit the test.
- MENUS-399-416: es233 s38: live's Section view… on fillet cylinders, both lofts (loft3 is a guided, bulging loft: not a
  cone), none on spline extrude / Chamfer cone / sweep / torus / spline revolve / sphere; REQUESTS asks live the surface
  types. msr400 s45: our sphere isn't planar (frame_of_ref = face_plane), so ours' New sketch… comes from another target
  under the click: read the menus replay.
- FIELD-ESCAPE-REVERTS-INVALID (rh439): fixed 12-07 (93a8325b); tick after the menus replay.
- AFTER LANDS, replay: B557 (628cdf74 not on main yet, list-b557.txt), pref434 x11, vs418/dg393, ad401/ad404 x4.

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

