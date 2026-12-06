# psui (Part Studio UI): current state
Updated 2026-12-06 22:11 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## RESUME HERE: NOW-83 (12-06 22:11)
FIRST: lead 22:1x: the whole stack (46ff524a, 3aeed632, 37743234, 5d0cd0c6, 190a7ad5, 30d0321a, 7581edc3) FAILED 21:38
on a rebase conflict with skasm-qa 75b5f7d5 (queued earlier, crates/part-studio-ui). Rebase psui onto skasm-qa's branch
(or main once 75b5f7d5 lands: `git log origin/main | grep 75b5f7d5`), resolve, rerun part-studio-ui tests, requeue
(touch -c + land.sh). Commit the uncommitted work below first ("psui: …"), then rebase the whole stack.
UNCOMMITTED in worktree psui (all untested unless said):
- qa TICKETS 640b74e534 (run-2027): TRANSLUCENT-PICK-EDGE-395 = render Instance::pick_over + line_pick_over pipeline
  (depth always) + builder Translucent edges .pick_over(); GPU test translucent_picks_an_edge_behind_a_face PICKS the
  edge (t100) but hovered the midpoint at 0.4 along: moved to 0.25, rerun. TOAST-CLOSED-BY-CAMERA-MENU-395: not the
  click (test passed); the Restore toast timed out at 5 s, live keeps it ~30 s (shown 85 s, gone 113-117 s):
  mod.rs message timer `restore` -> 30 s; test a_canceled_new_sketch_says_so_and_restore_reopens_it advances 8 s.
  After landing, mark both TICKETS rows (docs/TICKETS.md lines ~29-32) fixed from psui-handoff.
- r99 (64dd775c67 build): q6a 24/24, q6b 21/23 (cf137-switch-dialog-open, fa143-r-neg timing), b407f 14/36 (12 = un414
  recorder gap). Fixes for the rest: Mass panel checkboxes marked (analysis_tools marked_check_as; runner
  crates/app/src/ui_script.rs `checkbox`+`index` -> "checkbox:X#i"), Override tick opens the mass box focused
  (mass_override_ticked reads as checkbox "Mass"), panel_check_focus also with show_mass; Face tab keeps the
  readout (menus.rs render_evaluation_tools), SketchRegion counts as a face, face moments in the normal's default frame
  (default_x = gp_Ax2 rule: front face Lxx 53333), non-coplanar titleState error; model-core measure.rs
  mass_properties leaves parts without density out of mass/COM/inertia when another has one (test
  mass_leaves_out_a_part_without_a_material); ms416 hidden sketch Ctrl+clicked -> "Show all sketches" (list_feel row +
  interaction-feel.md row); config picked with a dialog open refreshes configured params (config_panel.rs
  show_configured_in_dialog; test a_configuration_picked_with_a_dialog_open_shows_its_value); Escape keeps the
  Configurations list's keyboard; viewport click_at never overtakes a pending click pick (dc411-face-click-dbl).
RUNNING t101 on vibex8 (log /root/psui-scratch/resp/t101.log): model-core measure, app-core lib, psui mass_/list
matrix/config/dblclick tests, cargo check -p noshape. Then rerun the two qa tests + failures, then replay
(r65 10 b407f + cf137 list) on vibex8, rm debug targets after (< 20 GB).
Diff helpers: /root/psui-scratch/bin/alldiffs-h.py <ours dir> <names> (live takes from psui-handoff),
bin/lsteps.py <name> [from] [to] [ours dir]; r99 results copied to /root/psui-scratch/b407r2, q6br.
msr391-loft-noguides parked on LOFT-ANALYTIC-COAXIAL (core 065d51c9): UNPARK once it lands (TICKETS row + replay).
live's right-drag retakes (98459286c9, 8a60821334: 0.558 deg/px; vw388/vw391 150x60 px = 90.15 deg) queued: once on
main, replay vw388-previous-view, vw391-named-view, view-right-drag-* (ours: 3 turns per canvas diagonal,
navigation.rs rotation_per_px; 0.558 deg/px only at a 1935 px diagonal).
un414 (11 takes) = recorder gap (menu/panel not recorded), filed in live/REQUESTS.md 19:34; tt409 expand rule asked too.
Open, no rule from live: ud365 s30 (one take: undo emptying the Sketch plane focuses it), msr391-loft-noguides (Section
view on a loft of circles, not on a chamfer cone; planarity is not the rule), msp372 Max-dist ties, tg219-switch-purpose.
REQUESTS MSP372-CHIP-X-STEPS (15:04) for msp372 chip-x / close-x / order-swap / unit-swap.
Hosts: vibex8 target 9.6 GB 20:19, vibex9 7.6 GB (release only: keep it < 20 GB, rm release/incremental after replays);
replay scripts r65/r66 trap EXIT/TERM/HUP/INT (DECISIONS bb26bfe85b: stop what you start).
Older open: cl218-suppress-frame, vw391-named-view (REQUESTS 14:52), cell217-height s13, tg219-reedit-sketch-off s21,
ex220-arrow-nudge, wr212-presel s3, sv382-ctrl-toggle s15, text23-hover-select s33, text23-off-face,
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
Older: cs105, cfg46.
