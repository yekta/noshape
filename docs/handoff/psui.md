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

## RESUME HERE: NOW-65 (12-05 19:30)
Landed (all of the earlier queue): 34d235315d click pick retry, 2559034f03 + a278529e3f tx186 text outline menu,
75782c6ed5 bs146 sketch-line midpoint jump, 0b862cc83f run.py iframe pointer, the 2551d2ac stack.
QUEUED 23347e0e (worktree /root/projects/noshape-wt/psui-p0, lead's Windows P0 (1)): asm-ui test docs
`noshape-asm-ui-{name}-{pid}-{scratch_n()}` (crossed_limits_leave_the_part_where_it_was opened one path twice).
(2) clicks_in_3d_* "click the top again": the Click path e48508b3 retries; red runs 6b61d11509/6ffaf7cacf predate it.
Check the next Windows run (gh run list --workflow ci.yml) for both.
QUEUED 2507afee (worktree psui): text23-move-drag, DragState::Text gets `letters` (press out of 7 px of every box
line = on the letters: held still + TEXT_DRAG_HINT, move on release); the app passed the box line, so the hint never
showed. Test a_drag_from_a_texts_letters_holds_it_with_a_message (fails without: "held false").
BUT replay r65 tx (vibex9, 18:46, with 2507afee) still has text23-move-drag s22 message null: the runner presses ~20 ms
after its 3 moves (live 336 ms); find what the app's press takes there (stderr eprintln on ToolDown hovered/near,
NOSHAPE_UIP_LOGS=1, r65 10 on a one-take list), fix, replay.
Replay scores: tx 35/42 (tx186-edit-bold passes now); bs 8/12.
Open, tx: text23-off-face s27 (live 1 of 3 pieces of the F the block's edge splits is FACE, ours all SKETCH_ENTITY;
regions/parts match; one take can't tell which piece: left), text23-dim-corner 10.044 vs 11.289, area 46.430/46.429
(rounding), tx186-new-italic/tx187 Italic memory (skasm's half).
Open, bs: bs146-presel s3 live EDGE / ours SKETCH_ENTITY (after the jump fix: check the replay's step 3 hover/selection),
bs146-reedit-escape s19 hidden, bs146-suppress s16 "Edit sketches" vs "Edit Sketch 2…", bs146-u-v-one-each s12 state.
Then: TICKETS marks (SKETCH-TEXT-STYLE-MEMORY psui half fixed: tx186 passes), q6a/q6b rerun, fa143-r-neg s5.
Incident 19:06: a stray rm removed local /dev/null; restored (mknod c 1 3, 666); lead told.
Old worktree psui-p0 reused for 23347e0e: remove it after it lands.

QUEUED 2551d2ac (13 commits: + 9c80bee7a7 cf137-switch-dialog-open, the state reporter checks the config select's
focus before the dialog's active-field fallback; test a_configuration_pick_keeps_the_keyboard_with_a_dialog_open; worktree /root/projects/noshape-wt/psui): qa's six rows (TICKETS 48d1f00473): cell139
names/height/Ctrl+Z, dp142 fields + recorded text (main value only), fa143 key refusal, vi145 Insert VS unticked +
Undo held (undo_held in open()), Delete tabs modal overlay_closable(false), df144 reclick + checkbox tooltips,
cf137 Backspace opens a framed config cell empty / Unconfigure + Mass properties take the keyboard, ui_script: an
already-set checkbox step hovers the box (live's runner: df144 tooltip at exactly that step in 9/12 takes).
Suites: drawing-ui 218 + the tol test (it failed only for its missing selector, committed in 8f87cee993),
variable-studio-ui 16, app bin 59, part-studio-ui 974 at 06:45 + new tests. Lead told (07:31).
If it fails: fix forward from that worktree, land.sh again.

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
