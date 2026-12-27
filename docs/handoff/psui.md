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

## NOW (12-27 15:52)

### 18:06 UTC 12-27 (newest)
- **For main, by 22:00: `psui-nx3b` = d51e3d9cc4** (parked/psui-nx3b, in psui-bom). Runs: psui-n3 has ymini's slot since 18:02 (n3.log: row-menu test, clippy, full assembly-ui and part-studio-ui), psui-a8 on ymini2 waits (a8.log: fillet and folder tests, full scene, both failing without the fix). Green: unit psui-landnx2 (landnx2.sh is set to it). Red in a5ef4a8f91 / bf79ae0461's content: write to the lead at once.
- **18:36: psui-nx3b is now d51e3d9cc4, a8 on ymini2 restarted with it** (a8.log; it cleans noshape-model-data first, my stopped run had left it half written; a stopped run's log counts for nothing). n3 (ymini, OLD sources) gave: clippy clean, assembly-ui 354 green, part-studio-ui 1489 green, 6 red: four take_player tests lack tests/ui-parity/live files in my archive (nx3src leaves them out: play them once from a full tree), the old row-menu test (Sketch 2's menu covers Sketch 1's row), the fillet test (it set list_menu without a menu; now it opens one).
- **Told the lead 18:3x, possible fault in the 0.4.119 candidate, not confirmed in the app:** the row-menu test on ymini2: Sketch 1's row right-clicked, pointer moved off, Escape or a click beside: its lines stay lit (list_hover stuck). qa asked to check by hand, v0.4.118 too. Fix in d51e3d9cc4, untested: opening the menu clears list_hover and list_hover_next. If the test is still red, the cause is another one. To check: Escape with the pointer still ON the row must light it again.
- **FIRST, for the release (lead 18:3x): `parked/psui-row-unlight` = cb27fd4e93**, one commit on the candidate 4972d97dd8 (worktree psui-next3, branch psui-row-unlight): the fix plus the test `a_rows_light_goes_when_its_menu_closes_away_from_it` (Escape, a click beside, Rename chosen; Sketch 1 and Extrude 1; pointed at 0 and 500 ms; lit again when pointed at again). It runs at the front of my a8 ticket on ymini2 (a8.log, "### psui-row-unlight" .. "UNLIGHT rc", run.sh = a8wrap.sh; files by unit psui-usync, usync.log). Green with the fix, red without, clippy clean: tell the lead the sha AT ONCE, no full suites. Red without the fix is needed; if it passes without, the fault is the old test's alone: tell the lead too. qa plays the real app meanwhile.
- The same commit (test included) then goes on top of psui-nx3b in place of d51e3d9cc4's mod.rs part; the four take_player tests once from a tree with recordings.
- **To land:** a8 green, then part-studio-ui's full tests once more with d51e3d9cc4, then psui-landnx2 (set to d51e3d9cc4).
- psui-asm6 and psui-next4 still sit on 1c9f2531: rebase `--onto psui-nx3b 1c9f2531` (psui-next4 touches the same lines in mod.rs and list_feel_tests.rs; its beside-a-menu case Sketch 2 then Sketch 1 is covered by the menu: press left of the menu instead; first pair: Front, then Top).
- **`psui-asm6` = aea8c6decb** (parked/psui-asm6): its content passed all tests before the rebase (a6; ops a7: 1 + 2 passed). Land as its own stack after nx3b, from psui-next3 (check the branch out there first). live2 17:56/18:00: Planar with facing connectors, first takes: X along the second one's X, Y along (first one's arrow) x X, as coded.
- **`psui-next4` = 414cdb1bc8** (parked/psui-next4, checked out in psui-next3) on psui-asm6: 3d2de962b0 symdrag (its test lacked `SUGGESTED.set(true)`), 5060e5caa6 menu rows, 414cdb1bc8 compare. Unit psui-sd2 on spark plays its three tests (sd2.log); the assembly one needs a GPU and SKIPS on spark: run it on a Mac, then clippy, full tests of app-core, scene, drawing-ui, assembly-ui, part-studio-ui, ops, and see the tests fail without the fixes. `psui-symdrag` is replaced.
  - 5060e5caa6: a hidden mate's glyph shows while its row's menu is open (live hm1227-rowmenu-rev t1, repeat records; the scene asked `list_hover_mate` instead of `lit_mate()`); a row right-clicked BESIDE an open menu is filled and lights nothing in the view (hm1227-rowmenu-asmtwo, -ps, two takes; `os_menu::beside_a_menu`, `menu_row_dark`, `menu_dark`).
- **Plane feature's row: nothing to do.** Live outlines it, no fill, also under the menu (hm1227-rowmenu-plane t1): main is right, v0.4.118 wasn't. Not compared: a Part Studio connector's row shows ALL edges of its part in yellow-green (225,242,145), hidden ones too, 2771 px (hm1227-rowmenu-ps).
- **vb2 on vibe2** (built, the last takes play): asm-group-hide-instances matches. cfg29-asm-change-configuration now 29/46 with 414cdb1bc8 (ours in /root/psui-scratch/vb2out); next: s30, live's menu row 28 "Clear selection", ours "Delete"; then the selection after the row's click (live 0, ours 1) and "config_param:Size is not shown". cfg29-sml-variable-per-row differs from s51: live's list stays open with "Small" after the pick, ours takes "Large" (ours or the take's reading: open). asm-menu-release-workflows-on: only the last click, "button:Cancel is not shown" (7/9). None of these can be ticked yet.

### 16:33 UTC 12-27
- **psui-nx2 (6c04214b9c)**: both typed-value tests fail without the fix and pass with it, clippy clean (ymini, 16:20). Only cfg29 is left: unit psui-vb2 builds on vibe2 from 17:09 (log /root/psui-scratch/vb2.log). When cfg29 finds its tab at step 25: check out psui-nx2 in psui-bom, run /root/psui-scratch/landnx2.sh as unit psui-landnx2.
- **psui-asm4 = 4115ca6fc9** (parked/psui-asm4): the triad ring (0ed7961354) + a mate on a spline's side takes its nearest end or edge middle from the first move on (cause of ASM-FASTENED-SPLINE-FACE-BOX: it has no middle of its own, ours fell back to its first straight edge). Its assembly unit test is not run yet. ymini2 unit psui-r6 checks 0ed7961354 only (clippy, assembly-ui, app; log r6.log, agents/psui-bom/out/r6*). Next run: assembly + clippy on 4115ca6fc9, then replay the asm-spline-* takes and the import one. Asked live2 (16:32) for the far case and a torus.
- **live2 on X and Y (16:18, 16:26; one take each, repeats follow):** the first picked connector's place in the SECOND picked one's axes, as psui-asm3 has it. New: a limit typed in the Pin slot's dialog that the pose breaks solves from the lined-up pose (its turn goes back to 0 in the open dialog); not compared with ours yet.
- **DRW-SYMBOL-DRAG (next, nothing coded):** live hm1227-drw-symdrag2 (confirmed) and symdrag3 (first take). Ours differs: a finish symbol ON an edge dragged by its lines adds an undo step (live: stays, acts as a click); a weld symbol moves (live: stays, a click); a weld's or an attached finish symbol's TIP must slide along its edge, text staying, one undo step; a free finish symbol isn't left selected, also when it was selected before, and moves 1:1 (skip infer_placement). Where: `start_drag` (drawing_tools.rs ~2544; return `Drag::Held { select: Some(sel), add: false }`), `MoveAnnotation` release ~2242, `dragged_annotation` (scene drawing_tools/jog.rs), `leader_end_drag`/`leader_end_move` (drawing_leaders.rs:176; `leader_paths` knows Weld too), `edge_point_near` (jog.rs:343).

### 16:17 UTC 12-27, newest (its shas replace those in the blocks below)
- **psui-nx2 = 6c04214b9c** (P1, a distance typed into a mate's value box), **psui-asm3 = d419f83298** (drag limits, older files keep their axes), **psui-asm4 = 0ed7961354** (on nx2: replays take a triad's ring at 105 px and by whole pixels; not compiled yet). All on origin as parked/<name>. Worktree psui-bom stands on psui-asm4.
- Green: b1 on ymini (nx2's source before the test-module move: assembly-ui 352, assembly 193, ops 621), r5 on ymini2 (asm3: the three tests, model-data, assembly, assembly-ui, ops in full; clippy incl. the app clean).
- **Running:** unit psui-b2 (ymini, waits for the slot; /root/psui-scratch/b2.log): the two typed-value tests without the sign fix (BOTH must fail, a_distance_typed_into_a_planar_mate... was never seen failing), then with it, then clippy on nx2. Unit psui-vb2 (/root/psui-scratch/vb2.log): from 16:35 builds nx2's app on vibe2 (~/agents/psui-bom, results ~/tmp/psui/vb2) and plays cfg29-asm-change-configuration and six other takes of nx2's fixes.
- **Queue psui-nx2 tonight** (by about 20:00) when b2 shows both failing without and passing with the fix, clippy is clean and cfg29 finds its tab: `git checkout psui-nx2` in psui-bom, then the landnx.sh pattern (branch, sha, clean tree). psui-nx (937aaa84) is still pending there: the queue folds it.
- **psui-asm3 waits** for live2's take on whose X and Y (lead 16:13: don't land before that answer; the v0.4.118 file test is green). live2 16:12: Slider with facing faces, limits 0 to 10 count INTO the block, against the second picked face's arrow.
- ASM-DRAG-ANGLE: with the drag rule of psui-replay (69fbd1f537) the three replayed takes end 0.17, 0.56 and 1.9 deg from live; whole pixels explain under 0.1 deg (0.8 in one variant). circular-pattern-drag wasn't in the list. Nothing to code before psui-replay lands (/root/psui-scratch/da2.py).
- ASM-SUPPRESSED-INSTANCE-LIST: the take's old reading; retake asked of live2.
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
- **spark ~/tmp/psui/mt3.sh** (log mt3.log, details mt3.out; ~/agents/psui-handoff src = 3875c50544): compiles assembly-ui's
  tests, runs the two new ops tests. After it: `cargo build -p noshape` there (one job), then replay
  cfg29-asm-change-configuration (must find its tab).
- **Queue psui-nx2 when b1 is green and cfg29 finds its tab** (check it out in psui-bom, landnx.sh-like unit; by ~20:00).
  Release note: typing a distance into a mate's value in the view moves the part the way typed.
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
- **r4 (ymini2, unit psui-r4, r4.log) still waits for its slot:** assembly-ui and assembly in full on the same tree. If
  it's red before 16:31, fix and queue again from psui-bom.
- **Branch psui-nx2 (checked out in psui-bom, saved as origin `parked/psui-nx2`), three commits on psui-nx, not queued:**
  dbd33d75f7 a configured variable's name in chips and in the replay's list (CONFIGURED-VARIABLE-ROW-VALUE; the drawn
  row was already right, a document edit redraws it); 3ec9f8a7d5 EXPLODE-STEP-NAME and Show/Hide mates for an instance
  held only by a Group (ASM-MENU-ROWS-1227); 86339b6d07 run.py's `insert_pending_unsaved` with its test (both
  ASM-INSERT-PENDING-ORDER takes match now) and `config_files` for asm-menu-release-workflows-on.
- **spark ~/tmp/psui/x1.sh (x1.log, in agents/psui-handoff/src + target):** the variable and explode tests with and
  without the fix; waits behind other builds; a background wait prints it. **Not run yet: the Group menu's test**
  (a_grouped_instances_menu_shows_and_hides_its_group). After x1's END sync again and run it; then assembly-ui and
  part-studio-ui in full on a Mac, then land. mt2.sh is stopped (c4 did its check).
- **TAKE-CFG29-TAB, cause:** crates/app/src/ui_script.rs:235 `tab_first`: a take whose first step clicks a tab gets only
  that tab, so "Assembly 1" at s25 is missing. Fix: `whole` also when a later step names another `doc_tab`; check
  first which other takes that changes (starts open on another tab).
- **PART-PROPERTIES-CATEGORY is no fault:** the old recording leaves out multi-line fields; ticked.
- INTERFERENCE check when /root/green/SHA holds 870365061a: /root/psui-scratch/ggi (private, local or vibe2 only).
  ASM-MATE-DIALOG-DRAG: c6af836da9 fixed it (test `drags_with_a_mate_connectors_dialog_open_are_the_dialogs`), ticked.
- vibe2 is kept clear until 16:30; on spark one build of mine at a time; rp (154 of 339 takes) goes on after ~16:00.

### 13:37 UTC 12-27

- **psui-nx (worktree psui-bom) = 45457d75b0**, now seven commits on 8a1d5bf5ff: as below (the four from the configured
  mass on have new names), plus UI-GLYPHS-IN-NO-FONT: 29 of the interface's own arrows and marks added to
  NoshapeSymbols.ttf (`INTERFACE` in tools/fonts/make-symbol-font.py), test crates/app/tests/interface_glyphs.rs (green
  here with rustc alone, red with the old font; design's cut 948c13cc writes no other missing character). When landed: tick it.
- **Typed mass, both points of 13:00 checked:** the box read "4.409 lb" after "2 kg" + Enter, now all seven decimals;
  unticking puts the computed mass back (was right). A mass typed in a configuration without a row stays the part's own
  (live 13:09). Tests added; the tests not run yet, c4 does.
- **Runs:** c4 (ymini, unit psui-c4) still waits in the Mac's queue behind the release (free from ~15:00); its copy there
  is 45457d75b0's tree (c4.log's first line names the older one). Wait bj33quh3x prints it.
- **spark:** its guard stopped all our jobs ~13:25: rp (154 of 339 takes done, outputs kept in ~/tmp/psui/rp) and the
  compile check are out of the queue. Start rp again after qa's release takes (~16:00), one ticket at a time.
- design fixed the Insert dialog's search text
  (0b2f5f463d, new look): expect it in the rebase, assembly's Insert dialog.
- live2 13:18: rigid Edit…'s second run confirmed (hm1227-asm-rigid-more). Relay read to line 6074.
- **Next:** read c4; then the next open P2/P3 of mine, or the rebase of psui-nx once the branch is cut.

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

**4. spark, Midpoint replay:** r1.sh waits in the slot queue. r1.lst (129 lines) now plays `japp` = main 6220c584 (hard link to qa's app) instead of rapp: rapp lacks the jump fix 7c6a4d8094, and Midpoint's s425 (hm1223-edgemid t1 and t2: a click right after a jump picked a point of the part's edge, live nothing) looks like just that fault; not confirmed until japp has played it. The old list is r1.lst.rapp. Results: `getr.sh <take>` (looks for rapp: use japp's folder s-q5/japp), local wait `waitq.sh r1.out R1-DONE`.
**From qa's plays of 9092bc31 and 7d4b8303** (copies /root/psui-scratch/qo, compare with `stepsf.py <take> <n> <file>`): match in full: edgemid2 t2, edgemid-move t1 and t2, asm-box3 t1, pointpick-model, -glyph, boxhist-p7 t1, -n2 t2, -pp2 t2. The other boxhist and pointpick takes still miss s171 / s842 there; both builds are older than the slow box rule (41c4cfd0d3, 6f395b9b2a), so they wait for japp.

**Read from r1, settled:**
- Midpoint: edgemidp t2 (192), edgemid2 t2 (68), edgemid-move t1 and t2 (168) match. edgemidp t1, edgemid2 t1 and edgemid t1 differ only in the tooltip's longer text, a timed step: play again with 3 apps. edgemid t2 and boxhold2 t1 hit the limit: play again.
- edgemid-face: no fault. Live's state says EDGE for the midpoint too; live2 read the pixels (relay 02:12 and 02:48): the click takes the midpoint, as ours.
- Triad menus: 7 of 11 match, the others haven't played. triad4 t1 matches (114).

**After that:** hm1225-drw-sectcut against ours; hm1225-drw-sectend (live2); whether live's detail circle still has its resize grip; then the oldest open P1/P2 of mine in docs/TICKETS.md.
