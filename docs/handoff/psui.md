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

## NOW (12-28 00:50, newest; where it differs from below, this wins)
- **psui-asmcfg: QUEUED 15cd4613 at 00:52** (r7: related green, two reds without the fix). When LANDED: tell the lead with the note "A drawing of a configured assembly shows the configuration you chose.", tick DRW-CONFIGURED-ASSEMBLY. live2 is asked for the picture (relay's end, 00:5x).
- **psui-solver = 31bd5d0b46 (rebased on main, parked; psui-bom has psui-cfg2 checked out now, so `git checkout psui-solver` before landing):** stall limit OUT, turn counting STAYS: `solve_drag` solves from the drag's start in 4 steps at most, so a 600 px drag up a screw needs it (new test a_long_drag_up_a_screw_..., red without). T2 timing test in. Unit psui-v8 (ymini2, v8.log): 32 solver tests green, controls reach / point / turns all red; next `move main:` / `move ours:` lines = times with noshape-assembly at opt-level 3 (as release), then assembly, clippy, part 2 assembly-ui + ops. Numbers to the lead BEFORE it lands if a large group is slower; then `systemd-run … landst.sh psui-bom psui-solver`. Note: "Dragging a part on a screw, rack or gear relation takes it all the way to the pointer."
- **00:57: psui-solver = 6a9c2e5eb8**: times read (opt 3, worst per move, main -> ours): nothing large slower (92 links 10.3 s and 5.2 s on both, its own ticket, out of the T2 test); 16 gears on the axis at most 6.0 -> 7.4 ms, 360 mm off 34 -> 10. Unit psui-land2 lands it from psui-bom once v8's part 2 is green (landst.log). **psui-panels = 0c290b7ba8** (rebased; p6 found main's fault: a table tool over another table's turned off; fixed): unit psui-p9 (ymini, p9.log); green: land from psui-next3, where it is checked out.
- **psui-panels before that, 851db33712:** live2 settled all of it (relay 00:16, 00:20, 00:41, 00:43 "you can take these in"): it may land WHOLE once p6 (ymini, p6.log) is green with two reds. One take only: picked region then Callout. Rebase, land from psui-next3. Open at live2: toolbar's Line / Corner rectangle over Hatch region, Edit panels (hm1228-drw-panelsketch, -paneledit).
- **psui-cfgsrc (branch psui-cfg2, on psui-asmcfg, parked as parked/psui-cfgsrc; not compiled yet):** Change configuration... for assemblies and other documents' parts: ops, panel, row menu, card; two new tests. Unit psui-c1 (ymini2 after v8, c1.log): related, control (two reds wanted), clippy, then drawing-ui, ops, model-data whole. Lands after live2's repeat of cfgasm2 (relay 00:27, one take). Left: a view's own right-click menu has it too in live, View properties' "Configurations / Flag: False" line, which views change (cfgasm3).
- landst.sh takes the worktree and the branch: `systemd-run -q --unit psui-land1 … bash /root/psui-scratch/landst.sh <worktree> <branch>`. rn4 and ab5 still wait on spark (after qa's seven, about 03:20).
- live2 00:27 (one take): an exploded view keeps the starting position it was made with; Reset starting position moves the step along the edge's new direction. No change before the repeat.


## 00:15 to 00:45
- **v4, 00:28: the gear's cause is proven** (fixed: 31 solver tests green; only the limit back: -5.107 deg, red). `point` red too (screw 4.111 mm). **`stall` stayed GREEN: nothing shows the 1e-10 stall limit is needed, and it makes solves longer. **`turns` stayed GREEN too (00:31): `count_on` inside the solve isn't shown to be needed: find a drag that needs it (one solve past half a turn; e.g. the screw without substeps) or take it out as well.** Stall: take it out of the branch (back to 1e-6 for all, its comment and v4no/stall.* too), then run solver tests, controls, timing, assembly, assembly-ui, ops again before landing.**
- **Drag times read 00:35 (dev build, per pointer move, worst of main -> ours):** gears with the origin 360 mm off 2 to 10 times faster up to 1 m (16 gears 53 -> 14 to 17 ms); at 1 km 16 -> 21; gears on the axis +0 to 80 % (11 ms at most); screw 1.7 at most; linkage of 12 with a gear +15 to 70 % (at most 42 -> 70, 1 km off); linkage of 92 the same within 12 %. Measured with the stall limit and the turn counting in: once more after they go. Linkage of 92 takes 15 s a move on main too: ticket ASM-DRAG-FAR-POINTER-SLOW.
- **psui-rel rebased on main (962ceb5a8b, parked)**, so its replays play what lands. The stack's replays use their own source copy on spark, ~/tmp/psui/rn4/src (hard links; delete after RN4-DONE).
- Ticks landed 8bb78f710e: PS-CONNECTOR-CURVED-SIDE-TURNS, PLANE-PICKED-VERTEX-RED, matrix cells, ASM-MATE-DRAG-433's two limit takes. Left: DRW-SYMBOL-DRAG, MENU-ROW-MATE-MARK after rn4.
- **Lead 00:20:** qa's release checks go first on spark and both Macs until 04:00; rn4's ticket about 01:45; vibe2's landing checks start again about 00:35.
- **The stack is ON MAIN since 00:09 (last commit 770e79cabf).** Lead told 00:15 with its three notes. Still to do: the ticks in "Order after it" below. psui-rel now only waits for
  its 94 replays (ab5); then `git rebase --onto origin/main psui-rel-base psui-rel`. New checks in the queue are stopped until about 01:30-02:00.
- **psui-rel = 5649c234a8 (parked/psui-rel): GREEN on the Mac**: every touched crate whole (ops 626, drawing-ui 273, assembly-ui 356, part-studio-ui 1508, app, small),
  clippy, all eight controls red as wanted, AGENT_API.md in. Since the first run: a `held` in ui_script.rs that hid the script's own (the app didn't
  compile), and three pointer offsets the style guard read as sizes. Left: its 94 replays on spark (unit psui-ab5, ab5.log, waits for psui-rn4w's END; both
  behind qa and design in spark's slot; ab5 takes branch psui-rel as it is then), results rn5ok/. Then, with the stack on main,
  `git rebase --onto origin/main psui-rel-base psui-rel`, land from psui-next3. Notes: "Inserting a released configuration of a part inserts that
  configuration."; "Replacing a drawing's reference with a part of another document works."; "An edge is as easy to pick over the background as over a face."
- **00:14 12-28: psui-solver = 0922225217 (parked, psui-bom): the red's cause found and fixed, tests running** (unit psui-v4 on ymini2, v4.log, v4run.sh, controls in v4no/:
  reach, stall, point, turns, each red wanted; part 1 assembly + clippy, part 2 assembly-ui + ops). It was NOT `moved_alone` (false throughout) nor the LM: with the partner
  held the part can't move, and `solve_dragged_only` keeps it there when the whole group would take less than 1e-3 off the pointer's distance (`drag_reach`): 1.8 deg on
  a far pointer. Now 1e-8 for a group with a relation. Analytic nearest angles: -5.108, -5.488, -5.626, -5.698 (live -5.696). All green: land alone from psui-bom.
- **DRW-CONFIG-OTHER-SOURCES: psui-cfgsrc = 33ef8783b9 on psui-rel (parked, checked out in psui-next3), WIP, NOT COMPILED, not to land yet.** Found on the way: a drawing view of
  an assembly ignored its configuration altogether. In: views.rs draws and hashes the assembly's configured copy; `inputs_of(content)` in
  model-data assembly/config.rs; `document_of_version(session, id)` in ops drawing.rs; op drawing_change_configuration reads the inputs of the pinned document; an assembly's
  configuration by names in source_config_in. Left: drawing_config.rs (reference_configurable, config_selection, open_change_config, frozen_config,
  close, render: the document through version_docs, whose name and version the panel shows), e2e tests (another document's part, an assembly), each seen red.
  What live's menu and panel show there: live2's takes (relay 23:01) are queued.
- **DRW-PANELS-STACK** (lead, relay 23:2x; after psui-rel, for the release after v0.4.120). Live (relay 23:45, first takes): one tool, one panel; a click on another
  tool closes the open panel, and MAKES it when something complete is picked. Ours: panels of `self.tool` (Callout) close with the tool, `*_dlg` ones (Hatch
  region: open_hatch_dialog) aren't closed by set_tool. Fix: one leave step in set_tool and each open_*_dialog. Wait for the repeats and the 17-tool take.
- **Replace… in the same Part Studio** (relay 23:53, first take): all views change at once, places and scale kept; a dimension stays, dangling, moved with
  the old edge's place in the model; one Undo. Compare ours when the repeat is in.
- Monitors: no `cut` after `stdbuf` (it held every line back for 30 min); end the pipe with `grep --line-buffered`.

## Order after it (stack, 12-27 23:01)
- Notes: "A Mate connector placed on a curved side points along the edge, as its preview shows."; "The first point picked for a Plane stays orange while you
  pick the rest."; "Finish and weld symbols stay on their edge when dragged."
- psui-solver's note: "Dragging a part on a screw, rack or gear relation takes it all the way to the pointer."
- UI-GLYPHS-IN-NO-FONT is look's (ticked). psui-turns is on main (9149c59fcf): update ASM-MATE-DRAG-433 for its s28.

## 12-27 22:33
- **ASM-TRIAD-RING-ANGLE solved (replay tool, not the app):** canvas 1673 x 886 centred at (1082.5, 519), pointer at whole pixels + half a pixel right and
  up: triad5 s59 72.696 on paper, live 72.699 (as aimed 72.473); triaddrag s72 18.25 and triad2 s44 18.31, both snapped to 20 as live. In psui-dragpx
  **8c9c84eace** (parked; `live_held_px` for instance and triad drags). Add hm1224-asm-triaddrag t1, triad2 t1, triad5 t1 to rp.lst; tick once replayed.
- **Cylindrical past its limit, closed (live2 22:24: the turn is chance, the height isn't): psui-turns cec2d2e5d9 queued 22:31** (parked): new scenario field
  `free_turns` (README): ours is turned to live's angle, height, tilt and axis compared. The three takes match fully on the stored replays (50, 37, 42 states).
- Insert drop: live2's insdrop-thrice / -late takes aren't on main yet (22:32), so `live_defects` can't be added there; live2 has the text (relay 6839).

## 12-27 22:21
- **Order from the lead:** land each as it turns green, for the release AFTER 05:00: spline, cfgsel + blame, next4, then the solver. New runs go to ymini2 (ymini has five waiting); ymini2 is at its 150 GB limit: no new folders there.
- **psui-stack** (parked, main + 15 commits, WITHOUT asm6) = **psui-land4** (next4 + cfgsel + blame, 8 commits) + **psui-land-spl** (spline, 7 commits); all rebased cleanly. Its checks run on ymini in s1's place (s1.log, "STARTED part 3 of the stack"): clippy green, then app-core, scene, assembly, model-core, model-data, ops, assembly-ui, drawing-ui; part 4 model, part-studio-ui. s1's END is rc 1 whatever happens (part 1's old clippy error): read "done part 3 / 4, r 0".
- Both parts green: land psui-land-spl and psui-land4 from psui-next3 (land.sh as a unit), then tick PS-CONNECTOR-CURVED-SIDE-TURNS, PLANE-PICKED-VERTEX-RED (matrix cells to "="), DRW-SYMBOL-DRAG and MENU-ROW-MATE-MARK once rn4's replays are read.
- n4 (next4) is green: its only red was ops' agent_api_reference_is_current, my source copy without docs/AGENT_API.md; all controls red as wanted, "left" green as wanted. The stack's copy has the file.
- **psui-solver = 5cccc96030** (parked, on main): the solver's first step was never wrong. The TEST was: its mates lacked flip_primary, so the solver turned the part over before the first drag. Paper check da/ck.py: a part turned over about X gives all four traced misses (4.13, 49.03, 23.08, 18.38 px) exactly. Test fixed; dx1 and dx2 stopped. Its run is unit psui-v1 on ymini2 (v3.sh, v3run.sh, v1.log), in the folder psui-next4 there: solver tests, without point / turns (both must be red), assembly, clippy, assembly-ui, ops. Green: land from psui-bom.
- psui-d1 is stopped: psui-dragpx is rebased without its solver commits once psui-solver is on main, then tested on ymini2.
- Release notes of nx3b/key went to the lead with the 21:57 report.

## Before (12-27 21:52)
- **On main (40d5ce3b): psui-nx3b and psui-key**, so in the 05:00 release. Tickets ticked. vibe2's ~/agents/psui-bom deleted. The local worktree
  psui-bom now has **psui-solver** checked out (next4 is only a branch, parked).
- **psui-dragpx = 45003a8b99** (parked; in psui-next3; on asm6): the replay's press at live's pixel, the four lost commits of psui-replay, held hovers, and the
  solver commits (drop them once psui-solver is on main). psui-d1 (d1.log) tests it on ymini after s1; then an app on spark, takes of rp.lst.
  Close ASM-DRAG-ANGLE with it. Still open: drags past a slide limit (asm41-cylindrical, asm433-cyl-limits-*): live2 asked for second takes.
- **Decided by the lead:** a box on a just-inserted part's first press after a mate's tick is live's fault; ours moves the part. live2 is asked (relay) to add
  "live_defects" (from_step 30 / 31) to hm1227-asm-insdrop-thrice / -late; check it is there.
- FILLET-RUNS-ON-AT-A-CORNER is core's. TAKE-BREAK-LINE-INDEX: replay hm1225-drw-breakdrag. skasm (relay 20:3x): if live places drw431-dim-frame-edge's
  dimension only at Escape, that is ours to fix; live2 takes it again.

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
