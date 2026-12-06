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

## RESUME HERE: NOW-76 (12-06 15:55)
QUEUED 190a7ad5 (4 commits; lead reports): run-2326 fixes + Frame linked-doc rows (lead ruling); B391 fixes (sketch-line
Select rows, Tag keeps Part to add, VS rename title / Edit reference drilled, cell height Enter); Fillet failing on one
edge sets faulty ["entities"] (detail.rs fillet; test features_c a_too_big_fillet_on_one_edge_blames_its_field); Measure
treats Reference::Implicit (edge point) as a connector: reads vertex -> point (measure.rs measure_picks + test); state
dump: suppressed before rolled-back (fl364-rolled-suppress); app ui_script.rs: key step before any pointer step moves the
pointer to live_from() (ks374-idle-letters); 12 B391 scenarios seeded with "remembered" (seed.py).
LOCAL in worktree psui, UNCOMMITTED, untested (test on vibex9, then commit + land):
- mod.rs row menu: faces selected in graphics -> "Add appearance to {n+1} selections…" (cm375-row-face-sel s5).
- mod.rs multi-select menu: Hide other / all sketches also when the studio has other sketches (other_sketches; live
  fl364-row-ctrl-two s3; mod-click-toggle / rclick-other-selected have one sketch only).
- ui_script.rs unlabelled_input_focused: folder_renaming input counts (fl364-folder-rename s11).
- feature_dialog.rs query_field_error(id, refs): field_error or a blamed entry under Error; used by the query render
  (error/tip) and ui_state "state" (msr391-torus s3).
REPLAY r63-q1108v (vibex8, r65 10 q1108v; list = run-1108 49 takes + 14 verify): 45/63. Open from it:
- vi145-vs-chain s24: Insert Variable Studio drilled into VS2 lists its own vars (depth, width) THEN those it inherits
  from its insert of VS1 (count, height); ours own only. variable_insert.rs ~158 (drilled listing). Doing next.
- msp372 chip-x, -chip-x-second, -close-x, -order-swap s8, -unit-swap s8: scenarios lack the × / unit steps (out of band):
  REQUESTS MSP372-CHIP-X-STEPS 15:04. msp372-type-swap/-pick-then-open/-reclick-drop: Max dist ties between symmetric
  corner pairs (live picks the (0,0)-(40,30) diagonal, ours the other); no rule derivable, left open.
- tg219-switch-purpose s14: live lights Extrude 1 (Part 1 in re-activated Part to add); ours not (behaviors.rs
  related_features tag_pick rule from tg166-form-part). Needs "picked in this activation" tracking; open.
- fl364-folder-drag-out s11: live lists the main menu while Expand ▸ hovered (elsewhere live lists the submenu): artefact.
- asm371-chip-x-repick s8, ud365-undo-in-sketch-after-ok-feature s30 (focus field/none), er391-rollback-above s20
  (tooltip "Fillet 1" ours null): not looked at yet.
- ks374, hs373, fl364-rolled-suppress, er391 x6, vi214/cell217/msr391-sketch-line verify takes: match now.
REPLAY r63-b391 (14:47) 34/60 + b391s seeded 4/12 (rest fixed by the Fillet change). Open from B391: msr391-loft-noguides
(live: Section view… on a loft side between flat profiles; behaviours "Face menus (psui MENU-SELECT-SECTION-RULES)"
54146: not on chamfer cone, fillet torus, sweep side, extruded spline face; implement: Section view by planarity);
cl218-suppress-frame differs by the ruled disabled rows; vw391-named-view (REQUESTS 14:52); cell217-height-1/-mm s13;
tg219-reedit-sketch-off s21, ex220-arrow-nudge, wr212-presel s3.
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
