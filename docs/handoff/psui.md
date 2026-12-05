# psui (Part Studio UI): current state
Updated 2026-12-05 00:42 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## RESUME HERE: NOW-57 (12-05 06:26)

02e0fdb6 (Windows stale-pick P0 + 4-commit stack) LANDED 05:59. Worktree /root/projects/noshape-wt/psui (branch on
origin/main + 02e0fdb6), qa's six rows (TICKETS 48d1f00473):

Committed, not landed (5): 18a05c9d86 cell panel names + Ctrl+Z (cell139), dada913910 dim palette fields + main-value
text (dp142), 05ab409bad Appearance colour boxes refuse keys (fa143), 8106761e8d Insert Variable Studio opens unticked
(vi145-vs-insert-twice; DialogState.held), 95a7855408 Delete face reclick on the healed corner (df144-pick-twice s11;
preview_hides now takes a Reference + position, before_held_face_under; test a_deleted_fillet_face_clicked_again).

Uncommitted (commit per row after fx25):
- drawing_view.rs Undo gate now `cell_panel_sel().is_some()` (was Panel::Cell: wrong state, r94 still unbolded);
  cell_panel_sel pub(crate); test ctrl_z_with_a_cells_panel_open_changes_nothing updated. -> amend into cell139 commit.
- drawing_cell_panel.rs: Text height Enter applies + reformats "0.2000", bad value ("0","abc","-1") puts the cell's
  back (cell_panel_height_text). cell139-height-*.
- drawing_ui_state.rs: a dimension's recorded text drops its above/prefix/suffix/below words (dp142-prefix-blur;
  live drw-dimension-prefix-suffix reads "1.575" too); test a_dimensions_own_texts_are_not_in_its_reading.
- drawing_palette.rs: debug_selector dp-tol-tip + test the_tolerance_button_opens_its_list_after_a_tolerance_entered
  REPRODUCES dp142-tol-back-none s14 (ours: click on "Tolerance: Symmetrical" after .01+Enter closes the palette;
  same click coords as the first open). Cause not found yet; see if the test fails, then debug.
- feature_dialog.rs: dialog checkboxes show their label as tooltip, ROW_TIP_DELAY (live answered tip296: every
  checkbox, 60-85 ms, label and box). Test ps_audit_feel_tests a_dialog_checkbox_shows_its_label_as_a_tooltip.
  DELETE-FACE-FILLET-TOOLTIP: also check df144 states after Type > Heal (live: up with no pointer move).

Runs in flight (results on hosts if the session died; local task ids are lost):
- fx24 (vibex8): clippy part-studio-ui + full part-studio-ui lib -> vibex8 ~/tmp/psui/fx24d.txt, fx24.txt.
  Synced BEFORE the tooltip edit? No: synced 06:10 with tooltip + test included. Earlier fx24 run was killed.
  Earlier: drawing-ui 217 ok, variable-studio-ui 16 ok, clippy clean (05:43).
- fx25 (vibex9, should have been vibex8): clippy drawing-ui + palette/ctrl_z/own_texts/cell tests -> vibex9
  ~/tmp/psui/fx25c.txt, fx25.txt.
- r95 (vibex9): q6b replay -> ~/tmp/psui/r63-q6b/score.log. r94 q6a (05:59): 17/24, the diffs above.
Then: commit, rerun q6a (r65 10 q6a), fx full libs, land.sh. Not done: cf137 focus rows (need q6b), sp147-presel,
fa143-r-neg s5 (live focus none right after the menu click, field after 1.5 s: timing, low).
Older: pl134/sl134 s22 pose, fa113 face-click toggle, tg166 s1 focus, lf115, cs105, cfg46.
