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

## RESUME HERE: NOW-90 (12-07 11:32)

QUEUED b5a4b66d (9 commits, see NOW-89 in git log of this file). UNCOMMITTED in worktree psui (test t131 on the Mac,
log /root/psui-scratch/resp/t131.log, sketch_ui_tests::): focus_emptied_plane no longer needs the plane query active,
it makes it active (user_focus_query): r108 pf showed ud365 s30 live active+focused, ours inactive (a click's pick leaves
no field active); test sets active_query None before the undos. If t131 green: commit "psui: Undo that empties a
sketch's plane makes its field active again (live ud365 s30)", land.sh (stacks on b5a4b66d).
r108 pf (vibex9, results copied to /root/psui-scratch/r108): sh419-edit-plane-front MATCHES. Open: (a) sh419-edit-plane-
top-face s11: in sketch mode with the plane field shown active a viewport click must pick a plane/planar face into the
field (live: Front plane via ray; ours sends the click to the sketch: selects the 40 mm line). Needs routing in
mod.rs ~3065 (before sketch_viewport_event) + ray test of visible datum planes/faces (section_field_pick style).
(b) ce438-sketch-plane-repick s26: live enters sketch mode on a sketch whose plane is gone (row error, circle shown);
ours refuses ("Select a sketch plane"): needs the sketch's last plane kept (model side?): ask core if model.
r108 still running: hs (B442), ms, df parts -> ~/tmp/psui/r63-<list>/ on vibex9, log resp/r108.log.
r109 (resp/r109.log, script resp/r67s.sh): B442 hs takes one at a time WITH shots: ~/tmp/psui/r67-hs/shots/<name>/<step>.png.
Count colours with live2's method: /root/live2-scratch/l24/b442/hb.py (box 1000,300-1400,640; hov r>=c0 g>=a0 b>=50,
sel r>=c0 80<=g<c0 b<40) vs live numbers in /root/live2-scratch/l24/b442/findings.txt. Code: scene sketch_mode.rs
~8630: `related = self.picked()` lights selected constraints' entities yellow at base (live: a selected glyph's line
unlit at base, hover orange only while the selected glyph is hovered); hover_roles filter skips selected non-dimension
glyphs (live: hovering a selected glyph lights its line hover orange; glyph stays amber); live: a selected dimension's
line hover orange in EVERY shot; a glyph hovered turns a selected line from amber to hover orange. Verify with shots
before changing. Also state rules: l / toolbar Dimension drop the selection, Trim keeps it until the first hover.

NEXT (lead order): 1) r103 rerun once b5a4b66d lands (r65 10 v438). 2) B442 P0 (above). 3) B452 Hole dialog side (live
7522be89, not on main at 11:32; list ~/tmp/psui/list-hole.txt on vibex9, 13 takes incl. sh455-*): size chains come from
std holetables.gen.fs (counts likely right); corner vertices not picked (only sketch points), Enter in a depth field
commits only (2nd Enter = OK; Hole and Extrude), Tab order (Sketch points, Merge scope, 5 dropdowns, Thread class, number
fields) vs Extrude's; modelling rows (Up to next / Merge scope on gapped plates) -> core. 4) B453 asm mate creation feel
(lead 12-07; live b5ae6151, 8 asm453 takes): pick reach vertex 0-6 px, edge to 9 px, then face; connector to the picked
entity's nearest inference point at any distance (POINT/MID_POINT/CENTER, face CENTROID); after OK a drag turns a
Revolute about its axis only (150 px = 63.3 deg), slides a Slider along it only (120 px = 9.65 mm), nothing for Fastened;
with the heads-up next mate open a drag neither moves nor picks. Mate-solver rows -> core in TICKETS. 5) qa run-2148
DRAG-FOCUS-224-232 P1 from r108 df. Then ARROW-DRAG-401-404, MENUS-399-416, UNITS-414-DOC-MENU, RUNNER-TARGETS-356-413.
6) msr391 from r108 ms (lm444: Section view... on cone side AND planar cap). 7) vw388/vw391 replay once ee950446 +
b5a4b66d land (runner path_px in b5a4b66d).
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
