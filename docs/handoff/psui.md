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

## RESUME HERE: NOW-60 (12-05 08:42)
FIRST (P0, lead 08:41): Windows CI on bcfccbca94 (has the stale-pick fix ed1d4f97ce) still fails the arc-reach test, now
"arc side 1 5.89 px at [502, 384]: ours [], live true" (nothing picked; before it was Plane(Top)). Log
/tmp/lead/win-bcf.log (local). Next: dispatch ci.yml on my branch (as before) running that test alone on Windows with
pick logging, to see what the GPU pick returns there.

In flight (worktree /root/projects/noshape-wt/psui, not landed):
- 838716e7a7 committed: fa113 s8, a face clicked with the face Appearance dialog open goes in/out of its faces
  (appearance_takes_picks after a viewport Click/BoxSelect) and Undo turns on (AppearanceEdit::undoable, initial_target).
  Test a_face_clicked_with_the_appearance_dialog_open_changes_its_faces passes, fails without the change.
- UNCOMMITTED crates/assembly/src/assembly/eval.rs mate_limits skips a crossed min > max pair (pl134/sl134-limits-
  inverted s22: live keeps the pose; ours moved -45 -> -50) + test crossed_limits_leave_the_part_where_it_was in
  assembly_ui_tests.rs. The test FAILS with it (08:43): Revolute min 30 Enter -> 30 deg, max 10 Enter -> 0 deg (the
  dropped limits send it home), live keeps the pose. Needs "crossed limits keep the last pose" instead (not skipping);
  rework before committing.
- UNCOMMITTED tools/ui-parity/run.py live_pointer_from: a key step's pointer.at is ignored when focus tag is "iframe"
  (drawings: the recorder's top-window mousemove never sees moves inside the iframe; dp142-tol-back-none s14 jumped to
  live's stale (830,33) navbar point and our palette closed on the >100 px check, backtrace r96: close_palette from
  DrawingEditor::on_mouse_move). 177 takes change start points (list /root/psui-scratch/list-iframe.txt; vibex9
  ~/tmp/psui/list-if0..2.txt). r97 (log /root/psui-scratch/r97.log, out ~/tmp/psui/r63-if0..2 on vibex9) replays them;
  compare per take with qa's last scores before committing.
- cf137 test verified: fails without the fix (focus "field").
- lf115-surface-normal s7: live nondeterministic (lfq-thin-one-t1 vs -t2, same action 3 min apart: Profiles vs none;
  sw93 Solid tab split too): no change; tell the lead.
- tg166-tag-reedit / -transform-rolled-back s1: live opens Tag as Form after earlier takes picked Form (carry-over).
  Asked live: REQUESTS TAG-TYPE-REMEMBERED (08:37).
- vibex8 disk hit 100% 07:50; I cleared my own incremental + 6 test binaries; told the lead.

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
Older: pl134/sl134 s22 pose, fa113 face-click toggle, tg166 s1 focus, lf115, cs105, cfg46.
