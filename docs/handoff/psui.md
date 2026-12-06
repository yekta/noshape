# psui (Part Studio UI): current state
Updated 2026-12-06 19:41 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## RESUME HERE: NOW-80 (12-06 19:41)
QUEUED 3aeed632 (run-1449 fixes + 37743234 stack; lead reports). msr391-loft-noguides parked on LOFT-ANALYTIC-COAXIAL
(core, queued 065d51c9): UNPARK once it lands (TICKETS row + replay msr391-loft-noguides).
RUNNING: r97 = q6a+q6b replay on vibex9 (log /root/psui-scratch/resp/r97.log, output ~/tmp/psui/r63-q6a|q6b on vibex9;
was waiting for the slot behind qa). Tests b7q4715u3 on vibex8 (part-studio-ui: a_graphics_click_takes_the_keyboard_off,
the_chrome_matrix_matches_live, mass_face_tab_accepts): started before the later edits; rerun all touched tests.
B407-B416 replay r98 (vibex8) DONE: 66/102. Takes copied UNTRACKED into worktree psui (list /root/psui-scratch/b407.txt,
results /root/psui-scratch/b407r/, diffs: python3 /root/psui-scratch/bin/alldiffs.py /root/psui-scratch/b407r <names>).
DELETE those 204 untracked files (b407.txt names, tests/ui-parity/ and live/) before land.sh: live's commit brings them.
UNCOMMITTED in worktree psui (untested):
- material_panel.rs: closed Material picker's text marked "button:Select box activate" (mp410/mp413/un414-mass, 10 takes).
- Mass focus: behaviors.rs UiState mass_keyboard_left + mass_graphics_selection; mod.rs on_viewport_event sets
  keyboard_left on press, graphics_selection after Click/BoxSelect; menus.rs tab click + open_mass reset them;
  ui_script.rs focus rules use them. Test measure_feel_tests a_graphics_click_takes_the_keyboard_off_mass_properties.
- app-core ui.rs: RichTooltip records the description only when expanded; TipFirstShown global (expand from first
  show, leaving doesn't reset), start_tip_clock on the tool caret hover (part_studio mod.rs tool_button_group).
  chrome_feel_tests row "tooltip / expansion counts from the first show" (tt409-short-hover, tb408-hover-caret).
- mod.rs selection_feature_menu: "Show all sketches" only with another hidden sketch (ms416-related-sketches); hide
  items need shown sketches, other sketches, or a selected folder row (cp415-feature-menu-two); menu.on_delete_key ->
  on_delete(DeleteSelection) (ms416-delete-key-two, -with-dependents). os_menu.rs: on_delete field + on_delete_key +
  on_key_down delete/backspace.
- Row on_click: a Ctrl+click that closed a menu does nothing (ctrl_press_closed_menu; ms416-ctrl-toggle s12).
- Face double-click: second click only deselects (dc411-face-click-dbl); sketch_ui_tests
  a_face_double_clicked_shows_its_features_sketch asserts selection 0 after the second double-click.
- Paste follow REMOVED (scene sketch_mode.rs paste_follow/move_paste, its test; part_studio sketch.rs absorb +
  paste_sketch_entities(follow)): live cp415-paste-twice + behaviours 17810/24647/41304: a paste stays put.
- scene test a_line_pasted_into_another_sketch_keeps_its_horizontal (cp415-dim-line-to-sketch2 s49: ours loses the
  Horizontal on a paste into Sketch 2; cause not found; if the test passes the loss is in the app path).
Next: tests (scene --lib paste/copy tests, app-core --lib, part-studio-ui touched tests + list_feel/chrome matrices +
coverage if menus change), replay the 36 failing B407 takes (lists b407a/b407b on host, r65 on vibex8), commit "psui:
B407-B416 …", delete the untracked takes, land. Then tt409/411-dialog-field: a feature field's tooltip "Depth: 25 mm"
50 ms after the pointer arrives (behaviours 54266; feature_dialog.rs field render ~3640): new.
un414 (11 takes) = recorder gap (menu/panel not recorded), filed in live/REQUESTS.md 19:34; tt409 expand rule asked too.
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
