# psui (Part Studio UI): current state
Updated 2026-12-05 19:30 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## RESUME HERE: NOW-78 (12-06 17:11)
QUEUED 37743234 (folds 5d0cd0c6 + 190a7ad5; lead reports): run-2326/B391/run-1108 fixes + 223e0a4200 run.py stops its
app on TERM/INT/HUP/exit (test_app_stop.py). er387-sketch-ref-gone is core's (f3865696 / 90192df2): don't touch eval.rs.
REPLAY r63-q1449 DONE (7/33, 407/586; jsons copied to /root/psui-scratch/q1449/; vibex8 release/incremental removed,
target 9.6 GB). UNCOMMITTED in worktree psui (run-1449 fixes, not landed):
- app ui_script.rs opens_on_tab: a first-step RIGHT-click on a doc tab doesn't open on it (exp377-asm-tab).
- app workspace.rs: Feature Studio tab menu "Where used…" after Properties… (open_where_used; tab378-menus-types);
  move_into(folder) puts the tab last (model-data Document::move_to_end_of_order, also ops ops/document.rs move to
  folder; tab378-move-into-folder-undo; test folder_tests a_tab_moved_into_a_folder_goes_last_in_it); tab rename Enter
  on an empty name keeps the field + DocEvent::Error "Tab name cannot be empty." (workspace_tests
  enter_on_an_empty_tab_name_keeps_the_field).
- tests/ui-parity/live/tab378-move-drag-undo.json: "edge" removed from the s3 drag (as skasm did for tab46, TICKETS 451).
- part-studio-ui: ZOOM_WINDOW_PROMPT pub(super), exempt from the 5 s info timeout (vw388-zoom-window; sketch_ui_tests
  zoom_window_prompt_stays_while_armed); Escape closing the material panel also closes the S mini toolbar
  (pl383-material-search s15; NO TEST YET: add one beside ps_audit_feel_tests ~1091, open_material_panel + Cancel).
- app-core os_menu.rs CtrlPressClosedMenu + viewport.rs: a Ctrl+click beside an open menu only closes it on the model
  unless tool_captures_left (sketch keeps opening there); feel_tests a_click_beside_an_open_context_menu_only_closes_it
  updated (sv382-ctrl-toggle s15).
Tests bm1sl5bcn (vibex9: model-data folder test, zoom prompt, app tab rename) were running at 17:11; then run
part-studio-ui a_click_beside_an_open_context_menu + app-core lib, clippy, commit "psui: …", land.sh.
Live artefacts filed in live/REQUESTS.md (psui 12-06 16:57): two-blocks template planes hidden (sec384-front-menu,
sec386-row-pick), sec386-arrow-click/-drag contradictions, fs-tab menus rerecord (Where used), ver381 lost steps +
version-props modal-cancel, vw388/vw391 right-drag 43°. Also no-change: sec386-add-plane (click on the cut line z=10),
ver381-delete-branch (live server latency).
Still to look at from q1449: pl383-rename-dblclick, exp377-format-rows (s3 fields[0] live "Angular deviation (deg)"),
imp377-parasolid (tab name "uip-block" vs "Assembly 1"), exp377-sketch-dxf (message "… has been imported. Open
document"), asm371-chip-x-repick (s8 ok disabled), vi145-vs-chain (s24 tables[1].rows[0] height vs depth),
er387-rollback-above (s1 fields[4] 2 mm vs 5 mm). Helper: python3 /root/psui-scratch/steps.py <take> <n>.
Open, no rule from live: ud365 s30 (one take: undo emptying the Sketch plane focuses it), msr391-loft-noguides (Section
view on a loft of circles, not on a chamfer cone; planarity is not the rule), msp372 Max-dist ties, tg219-switch-purpose.
REQUESTS MSP372-CHIP-X-STEPS (15:04) for msp372 chip-x / close-x / order-swap / unit-swap.
Hosts: vibex8 target cleaned 16:20 (9.6 GB, release only: keep it < 20 GB, rm release/incremental after replays);
replay scripts r65/r66 trap EXIT/TERM/HUP/INT (DECISIONS bb26bfe85b: stop what you start).
Older open: cl218-suppress-frame, vw391-named-view (REQUESTS 14:52), cell217-height s13, tg219-reedit-sketch-off s21,
ex220-arrow-nudge, wr212-presel s3, sv382-ctrl-toggle s15, text23-hover-select s33, text23-off-face, q6a/q6b rerun,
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
Then: rerun q6a + q6b (r65 10 q6a / q6b on vibex9) after the land; r95 q6b was 6/23, 527/577 before these fixes.
Older: cs105, cfg46.
