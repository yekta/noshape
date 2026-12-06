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

## RESUME HERE: NOW-73 (12-06 12:41)
QUEUED 0b0a372f (lead reports). LOCAL in worktree psui, NOT landed: f8853f1230 (qa run-2326 fixes): Tag row menu Expand/
Collapse after Show dependencies… (mod.rs is_tag); edited Tag row related only for a working first Form Tag (behaviors.rs
related_features: FORM, Part to add, no Error status, no earlier Form Tag on the part); Cut list row no Zoom/appearance
(cut_list); S toolbar over the lists (behaviors.rs shortcut_toolbar_key: window mouse vs viewport bounds), Shift+S with
the Material dialog open = S toolbar (NewSketch handler); previewed VS table title "" (variable_studio.rs ui_table);
TabsChanged regenerates when element_variables differ from ui.regen_vars (VS tab delete fails Extrude 1); Cell panel
Text height parse_cell_height (leading number, drawing units); drawing Delete with cell_sel does nothing.
Tests: part-studio batch PASSED (cut list menu, Tag unlit/lit, S toolbar, list matrix). Waiting: bkaijhxp7
(deleting_the_variable_studio_fails_the_feature_using_it + batch, vibex8), biuqidqe9 (drawing-ui delete_with_a_cell_selected,
a_cells_text_height, ctrl_z cell panel). Still to run: app `-p noshape --bin noshape -- a_pick_in_insert_variable_studio`
(the preview title check). Then land f8853f1230 (touch -c, land.sh), then rerun the 22 differing q2326 takes
(r65 10 q2326b; list from ~/tmp/psui/r63-q2326/score.log non-match lines).
q2326 replay: 12/34 before these fixes. Open from it: ex220-arrow-nudge (live 3.1 px drag moved Depth; manip-drag-1125 says
nothing through 4 px: REQUESTS ARROW-DRAG-THRESHOLD-RETAKE 12:38); cl218-suppress-frame (Frame row: live Update linked
document… + Open linked document after Dynamic suppression; our frame library has no document: decision for the lead,
not yet sent); wr212-presel s3 (live region at ~6.3 px from the square's line, ours the line: arc-reach-1203 took a line
6.62 px off over its region; needs exact pixel coords); cell217-height-1 s13 (table position after 1 in height: live
moves x -4.2 / y -18.6, ours y -11.2; live text "{\H1;}").
live's partial MENU-SELECT-SECTION-RULES answer: Section view… only on the loft side so far (not cone/torus/sweep/spline
faces); every sketch-line menu has Select ▸ and Select other…, fresh or used → check ours against es233 takes.
Open (older): sv382-ctrl-toggle s15 (conflicts with sketch-used-ctrl-multiselect s81; ask live), text23-hover-select s33
(selection 1 vs 5), text23-off-face (FACE kind), b373 ROW-MENU-APPEARANCE-MIXED P3, S-TOOLBAR-POINTER retake.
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
