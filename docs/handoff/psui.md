# psui (Part Studio UI): current state
Updated 2026-12-07 11:32 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktree /root/projects/noshape-wt/psui, branch agent/psui. Commit as yekta (AGENTS.md), subject "psui: …".
- Crate tests (part-studio-ui, scene, assembly-ui) on the Mac's 6-job slot when free: `NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh …`.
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

## RESUME HERE: NOW-91 (12-07 13:28)

LANDED b5a4b66d. QUEUED cc7ba7be (4): Trim keeps its starting selection until the pointer first comes over a curve
(hs442-presel-trim s38, scene test); runner plays live's timed `move` step as a hover (6 hs442 takes stopped on it);
Undo emptying a sketch's plane makes its field active (ud365 s30); plane-field click routing (first version).
UNCOMMITTED in worktree psui (r114 on vibex8 tests them, log resp/r114.log, list h452 = hole452-* + sh419-edit-plane-
top-face/-front + ud365-dialog-undo-redo-pick):
- mod.rs: with plane_field_shown (sketch.rs) the viewport's Click/ToolUp picks (pick buffer Plane|Face, else
  plane_on_ray = nearest shown plane square, factored out of before_plane_under) and ToolDown/ToolDrag/PointerMove are
  swallowed; Hover lights that target. r113 showed the Click-only version did nothing (sketch mode sends ToolDown/Up).
  Commit as "psui: ... (live sh419-edit-plane-top-face s11)" when sh419-top-face reads Front plane.
- hole452-* seeds: "remembered" hole METRIC/SIMPLE/iso Tapped,Straight tap,M5,0.80 mm (Coarse),Normal (+endStyleV2
  THROUGH for gap-blind-25 / gap-up-to-next) in 8 takes (NOT enter-depth: live's retake carries its own). Live's account
  was left on Tapped M5 (all older live Hole takes open at Ø 6.35). r113 with Fit None: titles matched, fit differed.
  Commit "psui: hole452 takes seeded with live's remembered Hole settings" after r114.
B452: live retakes fbf5556b/c9f923f4 (enter-depth: click depth {field:'',index:2}, mod+a, 7, Enter commits with dialog
open, 2nd Enter = OK, Hole and Extrude; tt444 hovers "tip_now": read at the real dwell). Rebase once they land and replay
h452. Hole preview: live ~1.4 s after the point click (dialog fills ~0.6 s): ours only no slower.
B442: r109 (resp/r109.log) 7/18: 6 hs442 takes stopped on `move` (fixed), presel-trim fixed; tt444 diffs were live's
timing (retaken), un414 = UNITS-414-DOC-MENU. r108 died at the background limit (nothing ran); r111 (vibex9, resp/
r111.log) replays hs + ms with the new binary, then r112 (r103 rerun, list v438 incl. vw388/vw391) starts by itself.
Colour rules still to verify with shots (r67s.sh, hb.py, findings.txt in live2-scratch/l24/b442): scene sketch_mode.rs
~8630 related = picked() lights a selected glyph's entities yellow at base (live: likely unlit; hover orange while the
selected glyph is hovered; a selected dimension's line hover orange always).
B453 (asm453 takes landed on main 12-07 ~12:30, 8 takes, start pin-block-apart): not replayed yet. Rules: pick reach
vertex 0-6 px, edge to 9 px, then face; connector = picked entity's nearest inference point at any distance (corner
POINT, edge MID_POINT, hole edge CENTER, face CENTROID); after OK a drag turns a Revolute about its axis only (150 px =
63.3 deg), slides a Slider only (120 px = 9.65 mm), moves nothing for Fastened; with the heads-up next mate open a drag
neither moves nor picks. Mate-solver rows -> core in TICKETS. Make list-asm on vibex9 and replay.
Open: ce438-sketch-plane-repick s26 (live enters sketch mode on a plane-less sketch; maybe core).
NEXT: commit+land after r114; r111 results (B442 fixes, msr391); B452 replay after retakes land; B453 replay; df part
(DRAG-FOCUS-224-232) as its own run; then ARROW-DRAG-401-404, MENUS-399-416, UNITS-414-DOC-MENU, RUNNER-TARGETS-356-413.
Gotchas: sketch UI tests' filter is part_studio::sketch::ui_tests:: (t131/t134 ran 0 tests); after a rebase touch -c the
files main changed (Mac compiled stale drawing views.rs, t134).
Mac rb.sh runs can wait >30 min for a slot behind skasm: always run_in_background with timeout 7200000.
Test filter gotcha: vendor/gpui-pre-macos deprecation warnings flood a "^warning|-->" grep on the Mac: use t115.sh's f().
Diff helpers: /root/psui-scratch/bin/alldiffs-h.py <ours dir> <names> (live takes from psui-handoff),
bin/lsteps.py <name> [from] [to] [ours dir]. Replays: rb.sh bash -c "$(cat /root/psui-scratch/resp/r65.sh)" r65 10 <list>
(list ~/tmp/psui/list-<list>.txt on the host; ~/tmp/psui/affected.txt must exist). Results to fetch:
scp 'vibex8:tmp/psui/r63-<list>/*.json' into a /root/psui-scratch dir.
Hosts: vibex8 psui target trimmed to 9.6 GB 00:5x (debug removed; it regrows to ~28 GB with tests: trim after each).
Open, no rule from live: msp372 Max-dist ties, tg219-switch-purpose.
REQUESTS MSP372-CHIP-X-STEPS (15:04) for msp372 chip-x / close-x / order-swap / unit-swap.
Hosts: vibex9 7.6 GB (release only: keep it < 20 GB, rm release/incremental after replays);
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
