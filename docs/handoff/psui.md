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

## RESUME HERE: NOW-75 (12-06 14:56)
QUEUED 30d0321a (lead reports): qa run-2326 fixes + lead ruling (library Frame row: Update linked document… off, Open
linked document off for built-in / opens a user frames-library document; mod.rs library_link; OsMenu::enabled for tests).
LOCAL in worktree psui, UNCOMMITTED, tests not yet run (do next, vibex9 when free; bxqmrm67v = the menu batch below):
- menus.rs sketch curve/region menu: Hide other/all sketches only with another sketch (other_sketches); a line has
  Select ▸ + Select other… (select_menu) (live msr391-sketch-line-fresh s17/-used s7); sketch_ui_tests
  a_sketch_lines_menu_and_its_midpoints updated. Run: a_sketch_lines_menu_and_its_midpoints a_sketch_lines_lit_midpoint
  sk_a_lines_menu_hides_other_sketches nav_feel menu.
- feature_dialog.rs focus_new_empty_field: keep a field that took over from a hidden active one (took_over_hidden; live
  tg219-switch-purpose s14); test ps_audit a_tag_back_on_form_has_part_to_add_active. Also run the dialog focus tests
  (filter "focus", "tag").
- variable_studio.rs ui_table: a table being renamed dumps its box text (vi214-table-rename s18).
- variable_insert.rs open_update: drilled into the edited studio (vi214-edit-reference s15: live lists only it + its
  variables; verify the back row/titleState by replay).
- drawing_cell_panel.rs: Enter in Text height focuses the sheet (cell217-height-expr s16); test drawing_ui_tests
  enter_in_a_cells_text_height_gives_the_keyboard_back_to_the_sheet.
Then commit, land, report.
REPLAY r63-b391 (vibex8, 14:47): 34/60. Staged takes: vibex8 ~/tmp/psui/scen391 (live's B391/B392 + 22 q2326), script
/root/psui-scratch/resp/r66.sh (r65 + --scenarios scen391), `r66 10 <list>`; diffs tool ~/tmp/psui/diffs.py. 12 takes
whose first diff was live's remembered values (Fillet radius, Chamfer type, Delete face Leave open) re-seeded with
"remembered" (seed.py) and re-running: task bnul7h804 → ~/tmp/psui/r63-b391s/score.log (list-b391s). Read it next.
dm392 (dimension edit) all matched. Open from it: msr391-loft-noguides (live Section view… on the conical loft side, also
Curve/surface analysis; wait for live's full MENU-SELECT-SECTION-RULES after its B395); cl218-suppress-frame now differs
only by the two disabled rows (the lead's ruling, live has them on); vw391-named-view s14 (live drag 43° vs 0.57°/px:
REQUESTS VW391-NAMED-VIEW-DRAG-RETAKE 14:52); cell217-height-1/-mm s13 (table position after a height change);
tg219-reedit-sketch-off s21 parked (one take, chip click); ex220-arrow-nudge, wr212-presel s3 as before.
NEXT after the replay: qa run-1108 rows (TICKETS 8c67b316ed): MEASURE-PANEL-372 (msp372 x8: X/Y/Z delta signs, chip x,
pick names), MENUS-364-375 (cm375 x3, fl364 x4), FOCUS-AND-KEYS-365-374 (ks374-idle-letters opens the S toolbar, focus,
hs373 selection); VARIABLE-STUDIO-UNDO-214 gains vi145 x7.
Older open: sv382-ctrl-toggle s15, text23-hover-select s33, text23-off-face, ROW-MENU-APPEARANCE-MIXED P3, S-TOOLBAR-POINTER
retake; q6a/q6b rerun, fa143-r-neg s5, core's cap-face sketch origin.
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
