# psui (Part Studio UI): current state
Updated 2026-12-25 21:15 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktrees under /root/projects/noshape-wt: psui-undo (branch psui-tips), psui-uf3 (branch psui-loopm), psui-handoff (docs on psui-ho; psui-rapp = what rapp is built from). Commit as yekta (AGENTS.md), subject "psui: …".
- Hosts (DECISIONS 02:46 12-25): **ymini / ymini2** crate tests and clippy, at most ONE ticket of mine on each (`NOSHAPE_RB_HOST=ymini NOSHAPE_RB_ONLY=1`, one ticket with all steps, as fl9.sh); **spark**
  replays, pictures and the app builds they need (production machine: DECISIONS "spark" first), through ~/bin/slot, 5 apps, at most 40 min a ticket, scripts detached in ~/tmp/psui; **vibe2** only the land queue.
- Runs longer than a turn: `systemd-run --unit psui-<name>`, never a plain background task. land.sh of code as a unit too (precheck 90 to 750 s).
- The GPUI dialog matrix is `dialogs::the_dialogs_matrix_matches_live` (DIALOG_ROW=…).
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
  Run: `NOSHAPE_RB_HOST=spark tools/tiers/rb.sh bash -c "$(cat /root/psui-scratch/uip-some.sh)" uip-some <out> <names…>`
  (`~` in remote paths expands locally: pass /home/noshape/… paths on spark, /home/ngyekta/… on vibe2). Output buffered: the log fills at the end.
- `psui-shards.sh <out> <names file>`: the same in 3 shards, then one `--compare-only` score. The names file must be on
  the host (scp it first). psui-names.txt: the 1021 psui-area scenarios with live takes.
- Compare without rerunning: `python3 tools/ui-parity/run.py --compare-only --out <dir> <names…>` (through rb.sh).
- Runner env: NOSHAPE_UIP_LOGS=1 (app stderr), NOSHAPE_UI_SHOTS=<dir> (a screenshot per step), NOSHAPE_PERF=1,
  NOSHAPE_CACHE_DIR (fresh: cold runs).

## NOW (12-27 20:35, newest; where it differs from below, this wins)
- **21:31 (newest). Decided by the lead: live's selection box on a just-inserted part's first press after a mate's tick is live's fault, ours moves the
  part.** live2 is asked (relay) to add "live_defects" (from_step 30 / 31) to hm1227-asm-insdrop-thrice / -late before landing them; check it is there.
- **Lost commits, checked:** 480 psui subjects since 12-24 (all branches and reflogs): only the four of psui-replay were left out. They were held back
  on 12-26/27 "until the replays are clean"; the next stacks started from main without them. Everything else is on main, replaced, or in a waiting branch.
- **Coupled drags, a fault of ours, fixed on psui-dragpx = 693632cda3** (parked): solver.rs levenberg_marquardt turned a part about its origin; 70 mm off
  its axis the steps crept into the 100-step cap (screw 152 of 400 deg, rack 9.05 of 9.158 mm, gears 1 to 20 deg off). With a relation it now turns about its
  mates' connectors (anchor, apply_delta_about). New test a_related_drag_lands_as_live_...; NOT compiled yet: s1 part 1 runs it on ymini ("== related",
  "== without the mate's point (red wanted)"), d1 again. Model: /root/psui-scratch/da/lm3.py, lm4.py; live's angles: cyl.py, cyl2.py, g.py.
- **hm1226-cylhold, drag16-asm-cylindrical:** the pixel rule gives live's angles (0.001 and 0.006 deg off); held hovers in the runner count from the press
  (run.py held_pixels_as_live, own test green). **Still open:** drags past a slide limit (asm41-cylindrical, asm433-cyl-limits-*): live2 asked for second takes.
- **psui-m6 ended:** all green but ops' agent_api_reference_is_current: my source copy had no docs/AGENT_API.md (put into s1's copy). Run that one test
  with psui-blame's docs before cfgsel/blame land. **n4 part 2 on ymini2:** first two suites green, "== ps" running; part 3 to come. **ab5** tests rc 0, app building.
- **21:06: the lead's seven tickets are all coded in waiting branches** and marked so in TICKETS.md (265a1743a1): nx3b has FILLET-ROW,
  CONFIGURED-VARIABLE-ROW, EXPLODE-STEP-NAME, ASM-MENU-ROWS, INSERT-PENDING-ORDER; next4 has DRW-SYMBOL-DRAG; psui-spline the spline side.
- **ASM-DRAG-ANGLE found:** our drag rule is live's exactly; live only holds the part at whole pixels, half a pixel right and up of the pointer.
  With that five Revolute takes are exact to 0.001 degrees (/root/psui-scratch/da/fit.py). It is the replay's press, not the app:
  `live_part_px` in ui_script.rs. Not explained yet: asm41-cylindrical s35 (20 degrees), asm42-screw-typed s41 (112), asm42-rack-drag-slider-reverse
  (1.9), asm433-cyl-limits-* (3 to 7), hm1226-cylhold (4.9); Pin slot, Planar, Parallel limits are asm6's axes (replay with it).
- **NEW psui-dragpx = fde7e902d9** (parked; checked out in psui-next3; on asm6): that, and the four commits of psui-replay that never reached main
  (Cylindrical part held at its centre's depth, edge reach over the background, two test/doc ones). NOT compiled yet. psui-d1 (d1.log) tests it
  on ymini after s1. Then an app of it for spark: play the drag takes of rp.lst (~/tmp/psui/rp on spark; 154 done, 61 match), then land after asm6.
- insert-drop: live's first press after the mate's tick is a box also after 9 s (confirmed); after Space it moves the part (one take). No change made.
- PS connector on a curved side: both of live2's cases have their second take; the ticket closes when psui-spline lands.
- **Queued:** psui-nx3b b4d2eb57 (20:27; the ink test passed on ymini in m6's first-ps) and psui-key e95918e5 (its full suite 1505 passed, red without
  each half of the fix). If one fails: fix in psui-bom (on psui-key), land again. After landing: release notes and tickets (summary, task 1 and 2).
- **psui-m6** (ymini, m6.log): part 1 green (cfgsel's, blame's tests, each red without its fix; clippy). Part 2 waits for the slot: "== spline",
  "== without tick (red wanted)", then assembly-ui, model-core, model; part 3 part-studio-ui, ops.
- **psui-cfgsel = e7d039c015, psui-blame = 7d3ab37909** (rebased on it, parked). NEW: the tick of Change configuration clears the selection with nothing
  changed too, Cancel keeps it (live2: confirmed, hm1227-asm-chgcfg-keep, cfg29 t2). m6's waiting source has it. No take is missing any more.
- **psui-spline = de02ebc37c** (parked): the case "front's top" is out of its test, it is a fillet fault of its own: ticket
  **FILLET-RUNS-ON-AT-A-CORNER (core)**: OCCT carries a fillet on to an edge up to 5.7 degrees off, live doesn't at 2.94 (local repro:
  /root/psui-scratch/ss/a.jsonl with `/root/green/noshape batch`, a second). live2: case 1 confirmed (two takes), case 3 first take, both as we do.
- **psui-s1** (s1.log) runs by itself after m6 if "== spline" is green: red without the first edge, clippy, full suites in 4 parts.
- **20:51:** psui-nx3b and psui-key are in the land queue. `psui-spline` 0e6249d6e1 (side.rs is now model-core's `regen/side.rs`; NOT compiled yet): a Part Studio's Mate connector on a curved side runs along the edge (live2 20:43, 20:45), and one at an edge's far end no longer lands at the near end; psui-s1 runs it after m6 with three red controls (edge, way, end).
- m6: spline side green (5 tests), "without tick" red as wanted; the suites run. n4 part 1 green; its "without cover" is red as the menu's 1 px border covers the row's press at the same x (test now counts it, ac70d1ae25); part 3 proves it: cover red with "under the open menu", left (59 px) green.
- **MENU-ROW-ASM-FOLDER** is in psui-nx3b, **MENU-ROW-MATE-MARK** in psui-next4 (n4 waits on ymini2 behind qa and skasm): tick after landing.
- TAKE-BREAK-LINE-INDEX: hover is on main (7e1dae64dc); replay hm1225-drw-breakdrag. PS-CONNECTOR-CURVED-SIDE-TURNS: coded on psui-spline 0e6249d6e1, see the top.
- skasm asks (relay 20:3x): if live places drw431-dim-frame-edge's dimension only at Escape, that is ours to fix; live2 takes it again.
- spark: ab5's build in the queue, rn4 after it. All after psui-key lands after the 05:00 release is cut.

## Before (12-27 20:08)
- **psui-key = 95e8a6ede9** (reworked, parked): its test showed a second bug: from the view straight onto a part's or default
  plane's row, the row stayed dark (the view's own "left" came after the row's enter). `hover_from_row` + `ui.row_hover`
  (behaviors.rs). Unit psui-k2 (ymini2, k2.log) tests it, psui-landkey2 (landkey2.log) lands it from psui-bom by itself. Slot not
  free by 21:15: send the lead the ticket's pid. k1 (ymini) still runs the old one's full suite: its one red is the known test.
- **Stack rebased on it, all parked:** asm6 864e2d0bb7, spline 66bf81bb14, next4 98bf9b35b0, cfgsel 8a3b1dce0f, blame 231c915bba.
  n4src and m6src hold the change. psui-n4 now starts after k2 (no longer after spark); psui-m6 after k1.
- **rn4 (spark):** its folder had no step files, now 119 takes with steps and starts (incl. ring-plate, and the takes that waited
  for psui-nx: cfg29, balloondrag, bomrows4, cfg-mass4, explode-missing, insert-esc, corner-cha …); 3 tickets, waits for ab5's app.
- **Interference:** done for psui (16890cadab); green misses both overlaps; the lead checks 0.4.118 against the candidate.
- **cfgsel:** live2's first repeat is void (empty assembly), the next runs; the old take: selected 1 until right after the tick, then 0.
- **psui-key's real run (k2, ymini2) started 20:11**; the old key's suite ended: 1504 passed, 1 failed, the known new test.
- **Lead 20:09:** leave vibe2 alone until bool's gate is through (about 21:00).
- **Matrix:** PS-REGION-FIELD-PICKED-TINT is fixed since 12-03: set the region cell "field picked" to "=" with blame's two.
- Assembly rows don't have psui-key's second bug (they light after a delay). Feature and instance rows and keys: asked, relay 19:33.

## Before that (12-27 15:52)

### 19:57 UTC 12-27 (newest)
- **Order (lead 19:52):** nx3b if its checks fail, then psui-key (queued by 22:00), psui-next4 with the control run on the origin's row menu, psui-cfgsel. After psui-key all is for the release after 05:00. Keep the compaction summary under 15,000 characters.
- **`psui-cfgsel`** lands only after live2 has repeated cfg29-asm-change-configuration (asked 19:53 in live2's relay, with "tick without a change" and Cancel).
- **NEW `psui-blame`** = 25d2e98482 on psui-cfgsel (parked/psui-blame, checked out in psui-next3): PLANE-PICKED-VERTEX-RED and its kin. A pick that doesn't fit stays orange, only its field turns red, for the 15 features whose std files pass regenError no entities (REDDENS_FIELDS_ONLY in regen/mod.rs; live errors-1123's viewport column, hover-matrix-1128). When it lands: matrix cell vertex / field picked to "=", the ticket too; origin likewise (not tested alone).
- **Unit psui-m6** (ymini, starts after psui-k1; m6.sh, m6run.sh, m6.log, source m6src): cfgsel's and blame's tests, each red without its fix ("without cfg", "without blame"), clippy, then full assembly-ui, model-core, model, part-studio-ui, ops in three tickets.
- **All standing orders, rules, host notes and code notes in full:** /root/psui-scratch/full-summary-1227-1950.md (local; read by line range, `grep -nE "^[0-9]\\. |^\\*\\*"` gives its index).
- **For main: `psui-nx3b`** (927c61d381, in psui-bom, don't edit): queued 19:39, in the land queue's checks. If it fails, fix it first.
- **`psui-key`** (25c3d8ba76, on it): unit psui-k1 is next on ymini (k1.log); unit psui-landkey lands it by itself if green (landkey.log). Must be queued by 22:00; not in 0.4.119.
- **`psui-asm6`** = 5ec1da0d12, **`psui-next4`** = 398ff891e5 on it (both parked). next4's three red spots are fixed in the code, NOT compiled or run yet: jog.rs import; b3_connector_hovered_shows_its_owners_hidden_edges (types); an_open_row_menu_keeps_what_its_row_lights presses the second row 40 px left of the first press, where the first menu can't cover it, and asserts that. That the menu covered the row before is likely, not proven: part 1's "without cover" (both presses at 60 px) must be red with "under the open menu". If it isn't, the origin's row is wrong in the app: look at live's takes first.
- **Unit psui-ab5** (spark, writes ab4.log): test targets of scene, part-studio-ui, assembly-ui, drawing-ui, line "TESTS rc", then the app, "END rc". **psui-n4** (n4w.sh, n4.log) takes ymini2's tickets only after "TESTS rc 0" ("END rc not compiled" otherwise). **psui-rn4w** (rn4.log, rn4ok/) plays 81 takes with the new app. The old tickets (old, red commit) are out.
- **`psui-cfgsel`** = 54ef0d8b23 on next4 (parked, checked out in psui-next3): "Clear selection" in a selected instance's row menu; a changed configuration clears the selection; the dialog's list boxes are named for the runner. Not compiled; run assembly-ui's tests (the_instance_and_top_row_menus_are_lives and the test around assembly_ui_tests.rs:5485) and play cfg29-asm-change-configuration. n4src holds next4 without it.
- **ASM-BALL-LIMITS-FLIP:** with nx2's app (vb2) hm1225-asm-ball-limits t1 matches live through s26 (Opposite direction, limits, ok); from s27 only the free twist of the drag differs, live's t1 and t2 differ there too (parked ruling). Tick when nx3b lands. asm41-ball likewise from s17.

### 16:33 UTC 12-27
- **Next: ASM-FASTENED-SPLINE-FACE-BOX is a real fault**, not a box: s15 clicks [52,15,10] on Part 1 (spline-fillet-asm); live's connector is at (40,30,0) with z (-0.768,0.64,0), 37 px from the pointer, and turns the Blend block there; ours takes one at (40,0,9) with z up, about 227 px from the pointer. Find which face and which inference point ours chose (inference.rs `choose`); ours' run is /root/psui-scratch/ad/spl.json. Compare asm-spline-fastened-block-to-spline-fillet-face-ok.
- Still to do there: replay the 13 takes with a triad ring (hm1224-asm-triaddrag, triad2-5, asm-triad-rotate-*) with an asm4 build.
- spark: mt3.sh stopped (ymini runs its tests).

### 15:52 UTC 12-27, newest (read before the 15:42 block)
- r5 on ymini2 (8cfc136577): the two nx2 tests, the v0.4.118 file test, model-data (138) and all of ops (622) passed; with the older file read as a new one its test failed as it must (a part moved 2.45 mm). assembly's test and assembly-ui didn't compile (two borrow errors); both fixed.
- psui-asm3 = a15424c51d (origin parked/psui-asm3). r5 started again 15:51 with it: the three tests, assembly, assembly-ui, clippy (with the app). It lands only after that and the replays of the mate drags.
- psui-nx2 (3875c50544, P1) still NOT queued: its two new tests are green (r5, on a commit that contains it). Missing: b1 on ymini (waits for the slot) and cfg29 finding its tab (app build on spark, or vibe2 from 16:35).
- spark mt3.sh still at its first step; r5 has already run its two tests, so only its assembly-ui compile is of use.
- ymini2 psui-undo/target/ui-bench deleted; ymini has none.
- Worktree psui-bom is on psui-asm3. Branch psui-asm4 (= psui-nx2, empty) is for the next assembly tickets.
- ASM-DRAG-UNDO-ON: no fault of ours found. Live's part didn't move at all in either take; ours moved, so Undo was off. In gear-ratio1 the same press at s64 moves the part and Undo is off. In live's takes with a held drag that moved a part Undo was off, but for a few known own cases (dialogs, triad centre, mate connector). Retake of insert-drop s29 asked of live2 (relay file, 15:52); close when it's in.
- ASM-TRIAD-RING-ANGLE: live's raw angle by my geometry is 17.55-17.58 deg from the press as recorded, 18.0 with both pointer places floored to whole pixels, and the snap rule (within 0.4 of a 5 deg step) turns 18.0 into 20. So the likely cause is a whole-pixel pointer in live; not proven. Two open points: a) ours' free angle in triad2 is 17.044, not explained; b) live's runner takes the ring 105.4 px from the centre along the axis (91 px ON SCREEN up z), our target is at 94 px (assembly_ui_state.rs:62, whose comment reads the 91 as the length along the axis). Next: put the target at 105.4, check that it still hits our ring, floor the pointer in the runner's drags, replay triaddrag, triad2-5. Scripts: /root/psui-scratch/rg5.py, rg6.py.

### 15:42 UTC 12-27 (goes with the 15:3x block below)
- P1 ASM-MATE-VALUE-WRONG-WAY is in TICKETS. psui-nx2 (3875c50544) is NOT queued: queue it when its two new tests and b1 (ymini) are green and cfg29 finds its tab. spark mt3 and b1 both still wait for a slot; still full at 16:35: run them on vibe2 (lead).
- psui-asm3 = 8cfc136577 (origin parked/psui-asm3), not compiled yet: ASM-DRAG-LIMITS + older files. `Mate.xy_on_second` (absent in a file = false = X/Y along the first's axes, as saved); `Assembly::upgrade_mate_axes` on load gives the second's axes, named positions converted, to every mate but a Pin slot and a Planar/Parallel with an X or Y limit: those keep the old axes until type or connectors change (`Mate::keep_axes_of`). A limit box can't be turned without moving parts, so limits aren't converted.
- Tests: `x_and_y_run_along_the_second_parts_axes_as_the_first_turns` (live's poses), `an_older_files_mates_leave_every_part_where_it_stood` (fixture made with the released v0.4.118 CLI by /root/psui-scratch/r118/mk.py).
- psui-r5 (unit; ymini2 ticket, r5.log, r5run.sh): both nx2 tests, the older file, assembly, model-data, assembly-ui, ops, clippy; its last test must FAIL. Lands only when green, after the replays of the mate drags.
- Then: the Slider label's sign when live2 has the take (asked 15:32).

### 15:33 UTC 12-27, newest (replaces the 15:22 and 15:02 blocks)

- r4 on ymini2 (b00d18b865): part-studio-ui 1493 passed, assembly 193 passed; assembly-ui's three test imports fixed since.
- **P1 found and fixed: a distance typed into a mate's value box went the opposite way** (5 mm in X gave -5 mm; proven with
  the released CLI on a Planar mate; angles were right). Commit 3875c50544 on **psui-nx2 (now six commits, tip 3875c50544**,
  parked/psui-nx2): `noshape_ops::assembly::solve_mate_value`, shared by the app's box and `assembly_mate_value`; tests
  `a_typed_mate_value_is_the_one_shown` (ops lib), `a_distance_typed_into_a_planar_mate_moves_the_part_that_way` (ops e2e).
- Unit **psui-b1** on ymini (b1.sh, b1run.sh, b1.log; waits for the slot, its source is now 3875c50544): assembly-ui, assembly,
  ops in full, clippy, then the new tests without their fixes: 4 + 2 must FAIL (b1-nofix, -nofix2, -nofix3). b1.log's first
  line still names ae3741cece.
- **Worktree psui-bom is on psui-asm3 = 973abd7a5c** (parked/psui-asm3): psui-nx2 + the runner's second move (940a2cc0fd) +
  **ASM-DRAG-LIMITS coded** (973abd7a5c): solver.rs `in_second` (mate_values, Pin slot's residual, fasten_at),
  ops `solver_values_for`. NOTHING of the last two is compiled or tested. Still to do on it:
  - unit tests from the takes: Planar / Parallel / Pin slot with the first part turned, X/Y stay in 0..10 along the second's
    axes; `fasten_at(mate_values)` keeps the pose; a typed angle leaves X and Y;
  - **saved named positions** (`NamedPosition.mate_values`, model-data assembly/mod.rs:590) were stored along the first's axes:
    convert old files on load (new xy = Rz(v0) * old xy; per entry, no mate type needed), with a new field name or a flag;
  - replays: planar-limits, parallel-limits2, pinslot-limits2/3, asm41-pin-slot, all mate drags;
  - the label (X/Y/Z) reads along the second connector as picked, the limits along the lined-up one: opposite signs in Y and Z
    for facing connectors. Not changed; asked live2.
- Asked live2 (relay file's end, 15:28 and 15:33): slot part first / nothing fixed / typed 5 mm in X; Slider label at its limits.
- Then ASM-DRAG-UNDO-ON, ASM-TRIAD-RING-ANGLE, ASM-SUPPRESSED-INSTANCE-LIST, ASM-DRAG-ANGLE, ASM-FASTENED-SPLINE-FACE-BOX
  (steps in docs/TICKETS.md; qa's runs of these takes in /root/psui-scratch/ad, pr.py prints transforms).
- ASM-REVOLUTE-OFFSET-FLIP = 940a2cc0fd (runner): replay asm-revolute-flip-offset-ok and the eleven takes that click the hole's
  wall at z 18. ASM-BALL-LIMITS-FLIP = ae3741cece (in psui-nx2); askew faces asked of live2.

### 14:53 UTC 12-27

- **psui-nx is queued: 937aaa844d** (seven commits, 14:49; checks start after the hold, 16:31). c4 on ymini is green:
  workspace check, clippy, units, model-data, scene, app-core, drawing-ui, part-studio-ui (1492), ops (620), AGENT_API
  the same, both callout tests fail without the fix. The mass tests on spark are green too. When it has landed: delete
  origin `parked/psui-nx`; tick ASM-INSERT-ROWS-AGAIN, CONFIGURED-MATERIAL-MASS (hm1227-cfg-mass4), UI-GLYPHS-IN-NO-FONT;
  rows for rigid "Edit...", BOM's Add column (hm1227-bom-mass), callout on the bare sheet (interaction-feel.md:2395,
  hm1227-drw-calloutbare); one plain line per change to the lead for the notes.
- **TAKE-CFG29-TAB, cause:** crates/app/src/ui_script.rs:235 `tab_first`: a take whose first step clicks a tab gets only
  that tab, so "Assembly 1" at s25 is missing. Fix: `whole` also when a later step names another `doc_tab`; check
  first which other takes that changes (starts open on another tab).
- **PART-PROPERTIES-CATEGORY is no fault:** the old recording leaves out multi-line fields; ticked.
- INTERFERENCE check when /root/green/SHA holds 870365061a: /root/psui-scratch/ggi (private, local or vibe2 only).
  ASM-MATE-DIALOG-DRAG: c6af836da9 fixed it (test `drags_with_a_mate_connectors_dialog_open_are_the_dialogs`), ticked.
- vibe2 is kept clear until 16:30; on spark one build of mine at a time; rp (154 of 339 takes) goes on after ~16:00.

### 13:37 UTC 12-27


### Older, still open (12:52 and before)

**rp on spark (from 08:47):** ~/tmp/psui/rp: rp.sh, rp.lst 339 takes, results ok/<take>, app from branch psui-replay = eb207c2581, source
~/agents/psui-uf3/src (don't sync there until RP-DONE). Local unit psui-rpwait writes "END …" to rpwait.log. A take that differs is played with
qa's newest main app (main1729fc2c) before it counts. Clean = the cylinder drag and the edge reach land (69fbd1f537, 3e82dd0087, 0c6cea409b,
eb207c2581). "CY-DONE" and "ONE-DONE" below mean RP-DONE; spark's ~/agents/psui-undo isn't needed any more.

**05:53 12-27:**
- **SECTION-HATCH-GOGGLES: cause found, look has the case (message 05:42).** It is the mesher: part b0's display mesh has 12 to 60 open
  sides at every quality (134 of 207 faces ours, 73 go to BRepMesh; B-spline faces 0 and 2 are 5 to 11 % off in area); part s48 has
  triangles of one torus face turned the wrong way (GAPS 3/3/44/25). look's new mesher (05:27) doesn't fix b0, and on s48 it brings
  new faults (torus face 3: 11606 gaps, 461 ms for 13). Inferred, not shown by a ray count: that these very faces make the red pixels.
  Outputs /root/psui-scratch/gg/prm (main) and pr (new). **When look sends a sha:** render the section again; then delete vibe2
  ~/tmp/psui/gg and /root/psui-scratch/gg by exact name (look copies from there, so not before). Put the cause in the ticket (no names).

**D. SECTION-HATCH-GOGGLES:** see 05:44 above.

**spark:** at 01:51 its load was 80 from the user's own builds (ssh took up to 10 s); I started nothing there. psui-opchk and -opchk2 stopped and their four waiting commands ended (the Mac compiled the same code).

**Next without a machine:** OP-MASS-FACE-SECTION's Part Studio side (query_mass_properties has no `faces`; the sums are in assembly/analysis.rs face_section_properties and part-studio-ui menus.rs face_area_moments), low: CLI only.
**Landed:** the small ones 0fecf9446d (21:40), the BOM c4a82547 (22:14, drawing and scene suites green too). Notes sent to the lead, qa told what of the BOM isn't settled with live. No BOM ticket is left but BOM-ITEM-CLICK-SORT (next cut).
**Cylinder drag: psui-land2 = c05272e4d7**, rebased on main 6c936c4ddd without conflicts, for the next cut once CY-DONE is clean. **psui-cut2 = cff17a6f00** (worktree psui-bom) = psui-thin3 + the cylinder drag, synced to spark's psui-undo/src: the cy ticket builds that one app and plays cy.lst, now 121 takes: 26 thin-face, region and BOM takes first, then the 95 (two tickets if one is too short). The lead set spark's tickets aside at 22:48 (~/.slot-aside-first): leave them, they keep their place.

**A plain click on a thin face (hm1226-strip-faceoff t1, one take, read):** with no dialog the face is taken at 20.5 px, from 10.3 px down an edge: the front one down to 4.08 px, the upper one at 3.05 px; the hover always names the same. Ticket PICK-THIN-FACE has both limits; the new test a_plain_click_on_a_thin_step_takes_its_edge (in commit 5) puts the pointer as far from the step's middle as live's.

**Asked of live2 (relay file's end, 16:5x):** hm1226-explode-reset (where an exploded view starts after its parts were moved; Reset starting position does nothing in ours) and hm1226-lock-deleted. Still open there: asm-bomrows, strip-face2, menukeys, menukeys-cam, menubehind.

**mustB's misses and live2's takes of today are all read;** what is left of them is skasm's. ASM-AUDIT-P2: custom property columns left alone on purpose (a company setting, hardly met by single users). Looked up again 19:22 for the lead's "mustB's own takes": nothing of mine is open there; the next thing is the thin faces' four red tests.

**Branches:** psui-land2 (above). psui-reach: the edge reach (9cde6d784d, 06ffb9d45d, 4b2ddb3644 only), rebase after ONE-DONE. The 15 old ones were deleted 12-26 20:49, each commit checked on main or in a branch above.

**Second look, read:** menu colours are all theme tokens, contrast 4.2 or more on rows in both themes (/root/psui-scratch/menucon.py). Place, flip, submenus (a crossed row closes one, submenu-diag-1119) and Escape (menu and submenu together) are as recorded. Undo in a sketch keeps or drops the hover as live. Selected and hovered together: hover_matrix_tests has it for edges, faces, corners, connectors, sketch lines. Waiting for live2 (12:35 in the relay): menu keys, rows under an open menu; ours has no Home / End.

**Running:** the units above; unit **psui-sparkwait** writes "CY-DONE" and "ONE-DONE" with the time into /root/psui-scratch/sparkwait.log, no waiter needs restarting. spark: cy (95 takes, results ~/tmp/psui/cy/ok/v-<take>; don't sync ~/agents/psui-undo/src there before), a2 (193 takes, one/ok, one/diff; no sync of ~/agents/psui-uf3/src before), sf (the symbol font's picture). Probably after midnight.

**The replays of psui-land1's takes** (hm1224-thinmass t2, hm1218-thinreach-rb t1/t2, hm1218-thinreach t1/t2, hm1226-strip-region, b33-reg-*, session-1118, hm1226-mfoff t1, hm1225-holecall-topface t1, both asm433 animate takes, asm-mcdrag, drw-notesel3) are still to be played, with qa's next main app.

**Next:**
1. The BOM and the small fixes as above. Then the next cut's check: read next2.log, mend what is red.
2. CY-DONE: a take that differs is played with qa's main app too; clean = psui-land2 rebased on main, land for 05:00, tell skasm in the relay which takes of ASM-MATE-DRAG-433 match; tick drag16-asm-cylindrical and np135 in ASM-TAKES-1223.
3. From the same list: FEEL-DRW-DIM-FRAME-LINE when the other four drw431 frame takes match (drw431-dim-edge-frame did on 12-24). DRW-ESC-ENDS-TOOL, DRW-RADIAL-INSIDE-TEXT-X and DRW-INSERT-VIEW-PLACED-VIEW-SELECTED are ticked from qa's run of 12-22 (/root/qa-scratch/suites/parity-1222/drwout).
4. sf's picture isn't made yet (its spark job has waited since the morning): look once (one crop), then tick GDT-SYMBOL-FONT (on main since 9bfb63e89f).
5. ONE-DONE: psui-reach (edge reach, FLANGE-EDIT-HISTORY-ERROR) lands if nothing that matches now stops matching; rebase first.
6. PICKS-1223 (userflow6), DIALOG-FIELDS-1223, TAKES-1225-SELECT (pointpick): the takes my 1200 s limit stopped are played again alone: pointpick t1/t2, userflow6 t1/t2, boxhold3 t2. ASM-SELECT-OTHER-POPUP (TICKETS ~3121, asm is parked): check on main.

**Read to a cause, don't trace again:**
- qa's "x Close" (hm1225-levelpull s81): the runner's, not the app's: it cut the close button's text only off the last of two notices. Mended in 47fde21a (on main), with a rule for live's lost clicks on a plane (its s83, hm1226-tieend s93). The take's next difference is s367, LEVEL-TIED-END-SLIDES (skasm).
- hm1226-mcclick t1: how near a click picks a mate connector agrees with ours at all eight points (by calculation from our tested reach, 22 px across and 15 down).
- ASM-SELECT-OTHER-POPUP: test written (9c45127a22), not run yet; tick when it is green and landed; its take is in cy.lst.
- hm1224-drw-viewdrag s34: one view is dragged in both; live's reader goes by the orange lines in a view's old box.
- hm1219-boxhist (n0, p7, n2 t2, pp*): live loses the click after a box of 2436 ms or more and takes it up to 2415 ms: our long press rule at its limit, the replay draws the box in 1.3 s.
- hm1219-patseed-d3 t2 s53: one take of three, ours agrees with t1 and t3.
- asm-insert-ok-pending (11-14): an old recording; hm1225-asm-insert-ok-pending t1/t2 take its place, played in qa's mustA.
- Edge rule (psui-edge): hm1225-edgemid-face shows live taking the midpoint after a jump, against hm1224-reach2-over s108; the branch may be deleted.
- dxf485, asm42-pattern-mated-seed: reasons in their rows.

**Waits for live2:** notesel3 t2 (and the two odd tolerance drags), rp517-chip-x's two short takes (which number a Replicate copy keeps; names are given in `Assembly::apply_generated`), mcdrag t2, second takes of datumdrag, orddrag3, raddrag2, projnext.

**1. Ring's angle: settled, no change.** The replay presses live's own pixel, 105.4 px from the centre our triad has; a live centre 1 to 4 px off the clicked pixel (2 px measured in triad5's shots) gives all of live's ring values (20, 25, 100, 55, 17.699, 15, 30) by our own rule. ringfit3.py. The wip test is dropped, TAKE-ASM-TRIAD-FIELD ticked.

**0. FIRST (12-26 00:47): the triad press, a fault on main from my jump fix 7c6a4d8094** (not in v0.4.115). A triad arrow pressed just as it lights, while its frame is picked again, lost the press and the part was dragged. It turns batches with assembly-ui's tests red by chance (`the_triads_x_arrow_drags_as_live`).
- Mend: QUEUED 01:20 as 4c6c9b74 (branch psui-press; worktree psui-undo now stands on psui-prelit, one commit on top: for a red, `git checkout psui-press` first); all four crates and 80 repeat rounds of the triad tests green on ymini2 (/root/psui-scratch/triads.sh runs them inside a held slot).
- When it is on main: send qa the sha (press a triad arrow the moment it lights: the arrow drags; the same glide as in qa's press.py, no worse than 2 or 3 of 8). Then stop unit psui-planb if it still waits, delete worktree and branch psui-planb and ymini ~/noshape-host/agents/psui-planb by exact name.
- If it goes red by its own fault: plan B is the revert (worktree psui-planb, 9c6a221f41; unit psui-planb waits on ymini, planb.log; land with /root/psui-scratch/land-planb.sh as a unit).
- Asked of live2 (relay 01:2x): what a press before the arrow lights does in live (0, 50, 150 ms, 10 times each; TRIAD-PRESS-BEFORE-LIT). Then match it; not for the 05:00 cut. Also asked: does the click lost after a held box in a Part Studio (6f395b9b2a) hang on the press being over a plane (hm1225-slowplane).
- **Built ahead of live's answer, don't land before it:** 1a1233e29d on branch psui-prelit (worktree psui-undo). Cause: with no pick back at the press, the assembly takes the part by a ray that knows no triad. Now the viewport picks at the press (`pick_press`, answered by `PressPick`) and the drag waits for it (`press_unsure`), only while a triad is open. Test `a_triad_arrow_pressed_before_it_lights_drags`; unit psui-prelit on ymini2, /root/psui-scratch/prelit.log ("... rc N", "END rc"): never compiled yet.
- qa tested the mend 4c6c9b74 in the app on spark (5f8c9be3): pressed 0 to 49 ms after the arrow lights 40 of 40 right, after the pointer arrives 36 of 40 (v0.4.115: 21 of 40). The 4 misses all glide in from OVER THE PART (3, 13, 23, 43 ms). psui-prelit's test comes from far off the part: add the same press after a move from over it.

**0b. A radius's or diameter's value dragged in a drawing** (live2 hm1225-drw-raddrag2 t1; t2 queued): ours put the leader's knee under the pointer, so the value jumped about 12 mm beside it; now it moves 1:1 (2185cd92e7 on psui-balloon in worktree psui-uf3: `radial_drop` in crates/scene/src/drawing_tools/jog.rs, test `a_radial_dimensions_value_moves_with_the_pointer`). Not compiled yet: it is in the copy that unit psui-balloon2 tests on ymini (balloon2.log). Lands with the balloon after t2 agrees. Left open until t2: a value inside the hole pressed (live took the hole's edge once), a radius pulled out of the hole. Release note: "A radius or diameter value follows the pointer when dragged."

**2. Balloon's tip and the ordinate chain: coded**, branch psui-balloon in worktree psui-uf3 (three commits on psui-drw: ba9dd28742, d0f76df1bb, the matrix rows):
- the balloon's leader end stays on an edge or inside a face (hm1225-drw-balloondrag; test `a_balloons_leader_end_stays_where_it_is_dropped`);
- an ordinate value pulled outwards takes its whole chain along, as live (hm1225-drw-orddrag t1; before, nothing moved; test `an_ordinate_value_pulled_out_takes_its_chain_along`).
Full tests of drawing-ui, scene, ops and clippy wait on ymini (unit psui-balloon, balloon.log, lines "... rc N"); both changes are in that copy (the second rsynced in while the ticket waited); neither test has run yet. Green, and orddrag's t2 agrees: land.sh as a unit from psui-uf3. Release notes: "A callout's arrow can be dropped anywhere on a view: on an edge or inside a face." and "Pulling one ordinate value moves the whole chain."
- Projected view doesn't go on from the view just placed (27facc534d, hm1225-drw-projnext t1; its files are in ymini's copy too).
- All of psui-balloon lands together when balloon2.log is green and the second takes (projnext, orddrag2, raddrag2) agree; without them only ba9dd28742 may go. For the release after tonight's: "A callout's arrow can be dropped anywhere on a view: on an edge or inside a face.", "Pulling one ordinate value moves the whole chain.", "A radius or diameter value follows the pointer when dragged.", "Projected view waits for you to click the view to go on from."

**3. Edge reach, which is the mend of FLANGE-EDIT-HISTORY-ERROR** (branch psui-reach in worktree psui-undo, b06ec54c28): the flange take goes from an error at s126 (135 of 158) with the old rule to a full match. 37 takes played by both rules: none worse, 5 better; of the 12 other takes with a differing pick 10 match in full with the new rule; left are hm1224-edgecoin--t1 and -edgemidp--t1 (old and new now near the front of r1.lst) and the 297 takes the pick comparison hasn't played (pd-sp.sh, waits in spark's slot; names in ~/tmp/psui/left.txt). Full tests of render (green), app-core, part-studio-ui, assembly-ui and clippy run on ymini2 (unit psui-reach, reach.log). Land when both are green. Release after tonight's.
