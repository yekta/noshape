# psui (Part Studio UI): current state
Updated 2026-12-10 10:36 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## RESUME HERE 12-10 11:05 (Yekta thread; read narrowly; hand off at 180k)
- NEXT (12-10 11:05): (1) once 94aeb84c is on main (a watcher waits for "view cube hover map retaken"), land.sh from
  worktree psui: held 65a817e5, 055adb9e, a55027e3, 12cdd6b2 (rt402 mark), 9056e440 (hole17 tap clearance re-derived + 2.92
  seed), a176c42d (rp517 copy chip name), b68fd52b (cs62 held vertex under preview toggles out), 59e29e58 (en60 s29 live
  latency mark), 55c26d5b (Split pieces keep an import's name), ce292421 (import24 Keep tools seeds). All tested on ymini2.
  (2) lead decisions 11:0x: dr99-pl-two = mark as live failure (live_defects), but first check our two-sided parting-line draft
  gives a valid solid (checker clean, sane volume), else send to core. pi193 = a hover-dwell tooltip is real: if ours shows no
  feature-row tooltip after live's delay (live: "Front" ~5 s after the row click, pi193-int-delete-undo s37-39), match text and
  delay (ask live2 if not in behaviours.md); if ours does and only replay timing differs, mark it. text23-box-select = send to
  skasm with live's answer (live/skasm/text-box-select-1130: the 4 selected are the text box lines, live's measure null; ours
  "Length 150.029"). (3) still open: import24-stl (std Extrude editing logic doesn't pick Add through a mesh part; facetting
  evCollision's mesh shapes found the clash but op stayed NEW: next look at std booleanHeuristics' filters), sel27 row order
  (live2 REQUESTS 10:50), rc215-clear / ahc68-bnd-v (red title one state early: app run), ahc68-loft-below (px click),
  ec499-circle-elevate-30 (not looked at). (4) the re-replays. Reports <= 5 lines. Lead 11:0x: read replay outputs with
  grep/tail/short scripts only (context grew 17k to 328k in 40 min).
- CRATE TESTS ON THE MACS ONLY: `NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh bash -c "$(cat s.sh)"` (scripts in /root/psui-scratch:
  t-stack.sh whole lib, t-few/t-gpu/t-reach/t-asm/t-sec.sh named tests). vibex9 = app builds + replays only. `git diff --name-only
  | xargs -r touch -c` before each run.
- QUEUED 94aeb84c (worktree psui, folds 4172cbc9: seeds, vt469 Tab, arrow arming, var_complete, run.py toast, msr400 noise,
  sphere Diameter, vs418 Esc, feat19 s17; + interaction-feel retakes: plane-edge reach test pinned to live 6 / 7.2, '#' list frame
  test, view cube map row). Lead said 4172cbc9 was being checked at 10:0x.
- HELD LOCALLY on top (land.sh from worktree psui once 94aeb84c lands, never earlier: a requeue restarts its check):
  65a817e5 asm silhouette edge reach test (5 px, no hold); 055adb9e Section view: a plane's list row takes the keyboard off
  its field (section-view-front s2) + app ui_script: a {"plane"} target clicks the graphics when live's recorded click lies in
  the viewport (plane-menu-new-sketch-top, -hide-other-planes, -size-to-part-studio, plane-graphics-rclick-menu,
  select-top-plane); a55027e3 remembered seeds for 41 takes (bo539/545/552 keepTools, os509 offsets, ks374 5 mm,
  fillet-overflow 5 mm, feat19-fillet-zero-ok 10.1397 mm; script /root/psui-scratch/seed-remembered.py).
- Failing list used: qa's 12-09 run (vibex9 ~/qa-uip/1209-2026-cd00d441, 745 takes) copied to /root/psui-scratch/q1209 and
  scored against today's takes: 660/745, list in /root/psui-scratch/q1209-score.log (cmp helper: cmp.py <take> <steps> <keys> <dir>).
  Already fixed by the stack: rh439 (seed), feat19-timings (seed), appearance undo (passes since 12-09). Not psui: sk*/cd*/cc*/
  pg*/tr171/ea167 (skasm), asm*/drag16/np135 (asm rows), drw*/dr454/cell217 (drawing).
- WAITING ON LIVE2: (a) face/edge under an edge or vertex click in faces-only fields (hd579, REQUESTS 09:03); (b) rotate rate
  (pref434 s32, 09:52); (c) note ruler handle montage (10:12, interaction-feel drw-tools-1119 row); (d) Max dist tie-break
  probe (10:30: msp372-* and chk21-measure-angle: top+front gives -40,-30,-10, top+right +40,+30,-10; the current faces rule in
  measure.rs max_row picks +40 for the first); (e) Properties "Description" missing in the 11-26/27 takes
  (material-properties-shows, mistake-properties-name-blank-save, asm-menu-properties; 10:31 re-record request).
- OPEN, not yet diagnosed: rc215-clear s8 (titleState error one step late after the 2nd vertex: maybe the runner reads before
  the preview regen; ui_busy has no flag for it?), ahc68-bnd-v s6 / ahc68-loft-below s16, dr99-pl-two s25, mistake-extrude-
  remove-flipped-out s12, rt402-target-120 (120.003), rp517-repick-removes, text23-box-select, en60-edit-keep-tools,
  sel27-other-rclick-overlap, import24-*, pi193 tooltip "Front", cs62-reclick, ec499-circle-elevate-30, hole17-metric-tapped.
- Re-replay lists ready on vibex9 (~/agents/psui-keep/list-*.txt): fails1, seed558 (dir ~/agents/psui-keep/seed558), rv565 (18),
  repin (the 7 re-pinned takes + dr443-note-enter-two-lines). Run once the stack lands:
  `systemd-run --unit psui-rerun-<hhmm> -E HOME=/root -E PATH=$PATH /bin/bash /root/psui-scratch/replay-unit-psui.sh rerun2
  fails1@main seed558@/home/ngyekta/agents/psui-keep/seed558 rv565@main repin@main` (log /root/psui-scratch/replay-rerun2.log).
  The 07:51 rerun unit was stopped (old build).
- pendA (12-10 09:52): hd579-extrude-nofield s21 = replay timing; hd579-*-measure = the face-under-edge rule (live2 (a));
  pref434 s32 = live2 (b); dc574/dc577 wait on skasm's walk flips.
- Later: rv565 multi-dialog seeds; B561 waits on live; B558 vertex reach waits on live2's sweep.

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

