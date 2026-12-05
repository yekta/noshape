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

## RESUME HERE: NOW-66 (12-05 20:56)
QUEUED 23347e0e (worktree /root/projects/noshape-wt/psui-p0): Windows P0 (1) asm-ui scratch docs pid + scratch_n().
Windows CI 47553399415 (4190b61bc4, has e48508b3): clicks_in_3d_* PASSES; only crossed_limits failed (23347e0e fixes it).
Lead told. After it lands: check the next ci.yml Windows run; remove worktree psui-p0.
QUEUED 7a411988 (worktree psui; folds 2507afee text-letters drag + b90c99acd8): a feature on two sketches has
"Edit sketches" (submenu, one "Edit Sketch N…" per sketch; rows a guess) in its row menu, live bs146-suppress s16.
Test list_feel a_feature_on_two_sketches_has_edit_sketches; part-studio-ui 985 green. REQUESTS EDIT-SKETCHES-SUBMENU
(20:05) asks live for the submenu rows: adjust when answered.
UNCOMMITTED in worktree psui (on top of 7a411988's stack): text23-move-drag s22 real cause: the replay's press comes
before the GPU hover answers (PSUI_DBG: "down hover None hovered None p (20.18, 15.02)") -> Box drag. Fix in
crates/scene/src/sketch_mode.rs: Select press with hovered None -> `text_letters_under(data, p)` (point inside any
glyph contour of a text, counter included: even-odd per contour of t.layout().polylines(8) mapped by text_placement)
-> DragState::Text { letters: true }; else image_under / Box. Test a_press_on_a_texts_letters_before_its_hover_holds_it;
scene 346 green. RUNNING: part-studio-ui suite (vibex8, task b09nc8k54) and r65 10 tmd replay with the fix (vibex9,
list-tmd.txt = text23-move-drag; out ~/tmp/psui/r63-tmd/score.log). If both green: commit "psui: a press on a text's
letters before its hover arrives holds the text with the message, as live text23-move-drag", touch -c, land.sh.
(No-build replay helper: /root/psui-scratch/resp/r65run.sh <list>, ssh vibex9 "bash -s <list>" < it.)
Done elsewhere: bs146-u-v-one-each + bs146-reedit-escape fixed by core 925fbec04b (19:40).
bs146-presel s3: live EDGE owner null for a preselected sketch line, but pc61-preselect/ec67-preselect report
SKETCH_ENTITY with owner: recorder artefact, left.
Open, tx: text23-off-face s27 (one of 3 F pieces FACE in live; left), text23-dim-corner 10.044 vs 11.289,
tx186-new-italic/tx187 Italic memory (skasm's half). Scores at 18:4x: tx 35/42, bs 8/12 (now ~11/12 expected).
Next: TICKETS mark (SKETCH-TEXT-STYLE-MEMORY psui half fixed, tx186 passes) docs-only; q6a/q6b rerun; fa143-r-neg s5;
then more interaction-feel items (docs/parity/interaction-feel.md).
Incident 19:06: a stray rm removed local /dev/null; restored; never rm -rf a variable/device path.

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
