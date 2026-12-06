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

## RESUME HERE: NOW-72 (12-06 11:56)
QUEUED 0b0a372f (4 commits; folds 7db7415b): vi214 Insert pick gives Undo back (variable_insert set_ref, UPDATING);
dimension palette Esc commits (close_palette(cx), no accept arg), Deviation/Limits not in the ui reading; Cell panel Font
"field:Font"; Tag row Hide (hideable "tag"); Form Tag takes no preselection; a Tag's sketches stay hidden while edited
(edit_uses: tag first); runner: studioOnly opens the Part Studio (app ui_script opens_on_tab), eye-part falls back to the
feature row eye, tg166 seed tagPurpose FORM, run.py select_unread for a panel's native select, shown_digit_readouts mm2.
Reported to the lead. Matrix 144/144, drawing-ui 221 ok, app insert tests ok.
RUNNING vibex8: bsczza0s2 = r65 10 q2326 (qa run-2326 rows TAG-216-219, VARIABLE-STUDIO-UNDO-214, DRAWING-217-213,
PICKS-AND-MENUS-212-220; 34 takes; list ~/tmp/psui/list-q2326.txt; out ~/tmp/psui/r63-q2326/score.log). Built before the
edit_uses/eye fixes: rerun those takes after. Then fix what differs (cell217 height/delete-key, wr212-presel, ex220-arrow-
nudge, cl218 menus, tg216/219 related rows, vi214-tab-delete-confirm s22 Extrude 1 error right after the VS tab delete).
Open: sv382-ctrl-toggle s15 (Ctrl+click on a face with the menu open: live closes only; but feel test
a_click_beside_an_open_context_menu_only_closes_it = live sketch-used-ctrl-multiselect s81 opens a new menu: conflict,
change reverted; ask live). pl383-material-search (Material open + typed "Steel": live s toolbar only, ours Shift+S
sketch), pl383-rename-dblclick (typed "Base": live s toolbar, ours none), text23-hover-select s33 (selection 1 vs 5),
sd385-glyph-parallel (artefact). REQUESTS MENU-SELECT-SECTION-RULES (es233 Section view on loft face, line Select ▸).
text23-off-face (FACE kind). b373 35/37 (ROW-MENU-APPEARANCE-MIXED P3, S-TOOLBAR-POINTER retake). Untracked dov357/es233
live/ copies (18) in worktree psui: not on main, harmless.
Next: q6a/q6b rerun, fa143-r-neg s5, core's "cap-face sketch origin is live picking Mate connector 1".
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
