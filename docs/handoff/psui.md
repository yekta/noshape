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

## RESUME HERE: NOW-92 (12-07 15:3x)

QUEUED be208d7c (3): f36fd4a5b2 B442 colours (scene sketch_mode.rs overlay ~8630: related = lit_picks; the glyph under
the pointer, selected or not, and every selected dimension light their entities PREHIGHLIGHT #FFC685, over a selection
too; a selected glyph off the pointer lights nothing; tests a_selected_glyph_lights_its_line_only_under_the_pointer +
a_selected_dimension_hovered_lights_its_line_orange updated; measured from live shots /root/live-scratch/uipshots/
hs442-*.png with /root/psui-scratch/b442/cols.py); d6bc8f1456 hole452 seeds (+ length:Millimeter holeDiameterV3 5.5,
tapDrillDiameterV3 4.2, holeDepthV3 12, tappedDepthV3 2.92 mm, tapClearance 11.35; gap-through-all-ok opens UP_TO_NEXT,
gap-blind-25 / gap-up-to-next THROUGH); 840e142dcb Sketch plane field: mod.rs routing (ToolUp picks, plane_on_ray
fallback) + feature_dialog add_picks: a filled sketchPlane lets the field go (active_query None) after any pick.
t138 (Mac): 956/957, the one failure is core's a_mate_connector_pick_is_two_undo_steps ("first redo", macOS only;
lead told). cc7ba7be and earlier LANDED.
B442: r111 hs 14/18 = all 14 hs442 takes match state; tt444 x2 wait for live retake c9f923f4 (tip_now), un414 x2 =
UNITS-414-DOC-MENU. Colours: still to confirm with our own shots (r67s.sh hs442-sel-glyph-hover/-sel-dim-hover/
-multi-sel-hover, then cols.py on both).
msr391 (r111 ms 6/8): cone fields[2] live "Equal distance" ours "Distance and angle", torus fields[4] 5 vs 8 mm. qa
dropped my er387/er391/msr391 seeds (stale after live's clean retakes, queued 14:2x): replay after that lands.
B452: r114: titles OK after seeds; diffs were fields 8/9/15/16 (now seeded) and sh419-top-face s11 active (fixed).
RUNNING r116 (vibex9, resp/r116.log, list h452) with all of it. hole452-enter-depth / -extrude-enter-depth: live
retake c9f923f4 not on main yet; when it lands, its remembered says "endStyle": rename to endStyleV2 and add the
length seeds above. Our Enter in a number field already commits, 2nd Enter = OK.
B453 NEXT: RUNNING r115 (vibex9, resp/r115.log): r65 10 asm v438 (list-asm = 8 asm453 takes; then the r103 rerun
v438 incl. vw388/vw391). r112 never ran (30-min background limit killed it with its remote). Rules: pick reach vertex
0-6 px, edge to 9 px, then face; connector = nearest inference point (corner POINT, edge MID_POINT, hole edge CENTER,
face CENTROID); after OK a drag turns a Revolute only about its axis (150 px = 63.3 deg), slides a Slider (120 px =
9.65 mm), Fastened moves nothing; with the heads-up next mate open a drag neither moves nor picks. Mate-solver rows ->
core in TICKETS.
qa run-0750 (TICKETS 66d5153338) my sections: ASM-MEASURE-436 (P1), ASM-INSERT-AND-ROWS-418, VIEW-PREFS-434, tooltip/
menu part of CASCADE-438, FOCUS-393-419 (dg393 live none / ours field), VARIABLES-418. Repro suites/uipdepq-1204/run-0750.
NEXT: r116 + r115 results; B453 fixes; colour shots check; then DRAG-FOCUS-224-232, ARROW-DRAG-401-404, MENUS-399-416,
UNITS-414-DOC-MENU, RUNNER-TARGETS-356-413, the qa sections above.
Open: ce438-sketch-plane-repick s26 (maybe core).
ALWAYS run_in_background with timeout 7200000 (r108/r112/r115/t137 all died at the 30-min default).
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
