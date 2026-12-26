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

## NOW (12-26 14:32)

**14:21-14:32 12-26 (lead's order of 14:23: the thin strip first, then the BOM table for the 05:00 cut if live2's recording is in and tests are green, else the next; c1 + a2 into ONE spark ticket).**
- **EXTRUDE-CLICK-THIN-REGION (P1): cause found, fixed in 252ebb3fc0, not run yet.** Live (webgl.f8aa…js, pickIteratively near 1986871): each pick pass reads what is DRAWN in the 11 px square, hides those hits and picks again; the hits are sorted by priority, then PASS, then (1+distance)(1-coverage). A strip 3.4 px wide is all under its two lines' 5 px bands, so it comes in pass 2 and the region around it, seen in pass 1, wins. It also explains why a region lights 6 px outside (nothing in pass 1). Ours took the line for its SMALLEST region (`region_for_curve`). Now `region_beside_curve` (sketch.rs, used in `shown_sketch_hover_id`): the region seen beside the curves' bands, else the one under the pointer, else the curve's.
- Test `a_strip_its_lines_cover_gives_the_region_around_it` (dialogs_feel_tests.rs; 3.4 and 12 px, on a block and alone). The two files are synced into ymini's waiting copy, so ticket 26093 (nxb) tests them; nxb red there = mend, sync, and stop/start psui-land6. The test hasn't been seen failing without the fix: run it once with `.or(picked)`'s line out (a second ssh in the same ticket).
- After land1: replay hm1224-thinmass t2, hm1218-thinreach-rb t1/t2 (s175), hm1218-thinreach t1/t2, b33-reg-*, session-1118 on spark; then tick the ticket and write its matrix row.
- The same rule for FACES (a step under ~5 px between two edges, a field that takes faces only) isn't in ours: edges a field refuses leave our pick pass (NO_PICK, mod.rs ~1975), so the thin face is taken where live should take its neighbour. Read from the code, not seen: asked of live2 (hm1226-strip-region, hm1226-strip-face, end of its relay file, 14:29). Code it only on its answer.
- NOT done yet: c1 (15 takes, c1.lst) and a2 (v6.lst 162) into one spark ticket. Drop from both lists what a later commit covers, stop the two waiting scripts (their own pids), start one with both lists, 5 apps, at most 40 min.
- psui-bom is on the new psui-land1, still nothing written. psui-land2 has to be rebased on it. Diameter/radius drags (hm1225-drw-raddrag2) are settled, t1 = t2 (live2 14:27).

**13:50-14:10 12-26 (lead's order of 13:50).** next3/next4 are on main (768970ab6d), both tickets ticked (0e8c123065), psui-uf3 removed here and on vibe2 (spark's copy stays until A2-DONE). Everything below about d5acda60, nx8 and land5 is done. ASM433-ANIMATE-TAKES is traced and coded (3f457dba71 in psui-land1).

**In hand: branch psui-bom (worktree psui-bom, on psui-land1, nothing written yet): the BOM table (from ASM-AUDIT-P2, 10580).** Read out of live's own code (class lr / cr in woolsthorpe.b364c340…js, near 11517409) and the help page working_with_the_bom_table:
- Row menu, flat, no separators, none on the top level row: another document's item "Open linked document", else a part "Switch to Part Studio", a subassembly "Switch to Assembly" (standard content: neither); then, Structured, first level only, not excluded: "Suppress from this BOM", or on a suppressed row "Unsuppress in this BOM"; then a closed subassembly "Expand Assembly", an open one "Collapse Assembly".
- Suppression: `BomSettings.suppressed: Vec<InstanceId>` (serde default, left out when empty); in `walk` (crates/assembly/src/assembly/bom.rs) mark what an instance pushed (`from = out.len()`), at every level by that assembly's own list; group key includes it; emit lists it with the excluded, Item "--*" (the global exclusion wins and keeps "--"); BomLine.excluded true for both plus a new `suppressed`; flatten and structure pass it down as `excluded`. The tooltip "Excluded from all BOMs" only without `suppressed`. History text "Suppress row from this BOM: <name>" / "Unsuppress row in this BOM: <name>".
- Op: assembly_bom_settings gets `suppress` / `unsuppress` (instances, `find_instance`), one step each in `bom_steps`; rows say `suppressed`; coverage.rs lists the new items; UPDATE_DOCS for AGENT_API.
- Hover: a row lights its parts in the graphics, as a list row does (new `ui.bom_hover: Vec<InstancePath>`, `Highlights.hover_paths` next to `hover_tops` in crates/scene asm_scene.rs 1274, `picks.at_path`; cleared when the pane closes); a SELECTED part lights its BOM row, a hovered one doesn't.
- "Open linked document" exists as a closure in assembly_behaviors.rs ~1555: make it a method, use it in both. CSV export only logs a failed write (assembly_bom.rs 150): show the message.
- Sort: a DOUBLE click on a header (setSortByColumn, stored, undoable; the Item column doesn't sort). Order, Item numbers and a second double click aren't known: asked of live2 (relay 14:0x, hm1226-asm-bomrows), with the click on the Item cell (row selection FIRST).
- Tests: model (suppressed in both types, inside a subassembly), op e2e, UI (menu of each row kind, hover, failed export). Touched crates: assembly, model-data, scene, ops, assembly-ui, drawing (it reads BomLine.excluded): all their full tests, one ticket on the shorter Mac queue; lands after psui-land1, queued by 23:00.
- Next from the same ticket: "some Mate values could not be applied" on Apply named position (no such message in ours). Then UNITS-PRESSURE-SEED (ui_script.rs accepts the other units for a start).
- live2's second takes run now: hm1225-drw-raddrag2 t2, then orddrag3, datumdrag, projnext.

Orders in force: lead 13:12 (tick and tidy once next3/next4 are in; then next6 and next7, both waiting on the Macs, and psui-cyl on spark after qa's mustA; all queued by 23:00 for the 05:00 cut of 12-27). ASM433-ANIMATE-TAKES is traced and coded. lead 12:33 (second look: tooltips under a menu, menus in both themes, snapping in every combined state; a fault = a test first, then the fix), lead 11:59 (then P2 rows of my area, oldest first). psui-next2 is on main (9474119c), next3 to next7 are not: psui-undo and psui-uf3 and their host copies are in use, not to be removed yet.

**Branches:**
- **psui-land1 252ebb3fc0** (with the thin strip fix) (worktree psui-undo, checked out, keep it clean): a plain note or a tolerance dragged isn't left selected (notesel3 t1 = t2); a part is dragged with the Mate connector dialog open (asm-mcdrag t1 = t2); and next7's four: no tooltip over an open menu, a new result keeps the snap point under a resting pointer, Apply limit position above Reset with the Animate dialog marked for the runner, the beta pill readable in dark; matrix rows. Lands by itself (psui-land6).
- **psui-land2 ee73b43261** = land1 + psui-cyl's one commit: a part dragged on any mate but Ball is held at its centre's depth. Lands once spark's 79 takes are clean; its tests run in nxc (as part of next6).
- psui-next3 to -next7 and psui-cyl are the old copies of these on an older main: delete when land1 and land2 are in. The tolerance pulled by its value cell while selected (live: nothing moves, unselected after) looks like live's fault: not copied.

**Second look, read:** menu colours are all theme tokens, contrast 4.2 or more on rows in both themes (/root/psui-scratch/menucon.py). Place, flip, submenus (a crossed row closes one, submenu-diag-1119) and Escape (menu and submenu together) are as recorded. Undo in a sketch keeps or drops the hover as live. Selected and hovered together: hover_matrix_tests has it for edges, faces, corners, connectors, sketch lines. Waiting for live2 (12:35 in the relay): menu keys, rows under an open menu; ours has no Home / End.

**Running, unit → log in /root/psui-scratch:**
- psui-nxb (ymini, nxb.log): psui-land1's assembly-ui, app-core, part-studio-ui, drawing-ui, start-ui, release-ui, clippy.
- psui-nxc (ymini2, nxc.log): next6 + next7: assembly-ui, drawing-ui, clippy, then the new tests without their fixes (after "== without the fixes" both must FAIL).
- **psui-land6** (land6.log): lands psui-land1 when nxb is green, nxc's two old runs failed and d5acda60 is on main. rc 2 = nxb red, 3 = the new tests passed without the fixes, 4 = psui-undo not clean on psui-land1. While it waits: write new code in a branch only if you check psui-land1 out again.
- (nx9 was red only by a compile error of mine in the vendored tooltip.rs, mended.)
- spark, all waiting in the slot queue: cy (cy.lst, 93 takes, "CY-DONE" in ~/tmp/psui/cy/cy.out, results ok/v-<take>; don't sync ~/agents/psui-undo/src there before), c1 ("C1-DONE"), a2 ("A2-DONE"), sf (the symbol font's picture).

**Next:**
2. CY-DONE: a take that differs is played with qa's main app too; clean = psui-land2 rebased on main, land for 05:00, tell skasm in the relay which takes of ASM-MATE-DRAG-433 match; tick drag16-asm-cylindrical and np135 in ASM-TAKES-1223.
3. From the same list tick with evidence if they match: DRW-ESC-ENDS-TOOL (five takes), DRW-RADIAL-INSIDE-TEXT-X (drw-dimension-foreshorten), FEEL-DRW-DIM-FRAME-LINE (four drw431 takes; the pick is coded, `frame_line_at`).
4. Look at sf's picture once (one crop), then tick GDT-SYMBOL-FONT (on main since 9bfb63e89f).
5. A2-DONE: psui-reach (edge reach, FLANGE-EDIT-HISTORY-ERROR) lands if nothing that matches now stops matching; rebase first.
6. PICKS-1223 (userflow6), DIALOG-FIELDS-1223, TAKES-1225-SELECT (pointpick): the takes my 1200 s limit stopped are played again alone: pointpick t1/t2, userflow6 t1/t2, boxhold3 t2. ASM-SELECT-OTHER-POPUP (TICKETS ~3121, asm is parked): check on main.

8. After psui-land1 lands: replay both asm433 animate takes (played past Play for the first time), asm-mcdrag and drw-notesel3; tick ASM433-ANIMATE-TAKES.

**Read to a cause, don't trace again:**
- qa's "x Close" (hm1225-levelpull s81): the runner's, not the app's: it cut the close button's text only off the last of two notices. Mended in 47fde21a (on main), with a rule for live's lost clicks on a plane (its s83, hm1226-tieend s93). The take's next difference is s367, LEVEL-TIED-END-SLIDES (skasm).
- hm1226-mcclick t1: how near a click picks a mate connector agrees with ours at all eight points (by calculation from our tested reach, 22 px across and 15 down).
- DRW-INSERT-VIEW-PLACED-VIEW-SELECTED: coded long ago (drawing_ui_state.rs ~439 and ~483); 14 takes read EDGE alone. cy.lst plays three of them; tick if they match. The same for ASM-SELECT-OTHER-POPUP (asm-face-menu-select-other, last line of cy.lst; the menu item is wired, tests in assembly_feel_tests.rs ~1311 and ~1369).
- hm1224-drw-viewdrag s34: one view is dragged in both; live's reader goes by the orange lines in a view's old box.
- hm1219-boxhist (n0, p7, n2 t2, pp*): live loses the click after a box of 2436 ms or more and takes it up to 2415 ms: our long press rule at its limit, the replay draws the box in 1.3 s.
- hm1219-patseed-d3 t2 s53: one take of three, ours agrees with t1 and t3.
- asm-insert-ok-pending (11-14): an old recording; hm1225-asm-insert-ok-pending t1/t2 take its place, played in c1.
- Edge rule (psui-edge): hm1225-edgemid-face shows live taking the midpoint after a jump, against hm1224-reach2-over s108; the branch may be deleted.
- dxf485, asm42-pattern-mated-seed: reasons in their rows.

**Waits for live2:** notesel3 t2 (and the two odd tolerance drags), rp517-chip-x's two short takes (which number a Replicate copy keeps; names are given in `Assembly::apply_generated`), mcdrag t2, second takes of datumdrag, orddrag3, raddrag2, projnext.

**Worktrees:** psui-uf3 (land5's), psui-undo (psui-next7), psui-handoff. Old copies on spark still to delete, by exact name: ~/agents/psui-spark, old apps in ~/tmp/psui.

**Release notes for psui-land1 (on main):** a balloon's leader end stays where it is dropped, on an edge or inside a face. An ordinate value pulled outwards takes its chain along and lines up by its middle. A selected cutting line keeps its colours under and off the pointer. A small box selection in a Part Studio leaves edges just beyond it. A box begun as a long press loses the next click only when the press was on a part's face or a shown plane. A triad's arrow pressed before it lights is dragged, not the part under it.

**For the next release:** a pulled ordinate value snaps level with its neighbour within 8 px. A note or balloon dragged by its text isn't left selected. A mate connector's row in the assembly list shows its note on hover. With psui-land1: a plain note or tolerance dragged isn't left selected; a part can be dragged with the Mate connector dialog open; no tooltip shows over an open menu, and the mate connector keeps its snap point when the model updates under a resting pointer. The mate menu lists Apply limit position above Reset.

**For tonight's release notes** (one line per change; all of these are on main):
- Tooltips: the first shows after 0.4 s of rest, the next at once, they go at once, and never two at a time.
- Drawings: a section line tied to a model edge no longer keeps the drawing computing without end, and its dragged end stays where it is let go.
- Sketch: with Dimension, Coincident or Midpoint an edge's middle is easier to take.
- A click right after a quick move of the pointer takes what lies under it, never what was lit before.
- Cancelling a sketch shows its message with Restore while the next one asks for a plane.
- Drawings: dragging a view leaves its detail view where it is; a detail circle is selected on its own; a section line's arrows select it; a section line that ends inside the part cuts only the strip it covers, and its end can be pulled past the other one.

**On main:** the loop, tooltips (48f234bf), psui-drw (f2ccdcfb, the drawing tickets; its vibe2 copy is deleted), psui-triad (15b994688e), psui-jump (2cb02885; its vibe2 copy is deleted, its ymini2 copy is in use, see 1). For the next report to the lead: the tooltips' frame time (0.27 ms median, p95 0.32 ms, 200 features, release).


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

**5. spark:** r1.lst has 176 takes: the flange session, capp/mapp pairs (old and new reach), Midpoint, the balloon drags (hm1225-drw-balloondrag, new), 11 triad menus, triad drags, boxes, the rest. It waits (ticket 17:27) behind qa's v0.4.115 plays and older tickets.

**Read and settled:** hm1223-edgemid2 s108 and edgemidp s73 have tests on main (ce4c324391), their plays are in r1; the thin strip (live's Part 2) matches (hm1218-thinreach-rb t1 in s-pd/ok); TAKE-ASM-TRIAD-FIELD's values and signs were mended on 12-24 and 12-25 (f16f930f11, 8cc1f951c8, ccb18bec37), only its replay is left; TAKE-DRW-HELD-POSITION is ticked.

**Then the list** (as of 16:59; HELD-POSITION is on main as c4dd356bb7, and edge reach mends FLANGE-EDIT-HISTORY-ERROR, so both of those need only their takes looked at):

Order from the lead (15:48): a failed land first; then the flange ticket, edge reach, the Midpoint replay with the triad menus, HELD-POSITION. spark is with the release until about 17:45. At most 40 lines a command, one ticket on each Mac, end the turn at 180k, report only a land or a failure.
- **On main:** the no-turn drag, the hole callout (a085c7cb8a, 9bb9e09d91), the cutting line's body (fbfd15c8d9).
- **On main too:** 4d57456a as c4dd356bb7, the click after a slow box in a Part Studio (closes TAKE-DRW-HELD-POSITION).
- **Edge reach** (branch psui-reach, checked out nowhere now, on f2f28d0694 or later; four commits, one is a `fixup!`: autosquash before landing). It mends FLANGE-EDIT-HISTORY-ERROR (ticked there): after the 70 live's hole is r 11.88, so the take's click is 6.8 px inside it along the diagonal; live's square
  reaches the rim, ours took an edge from the background in a 5 px circle. The test makes the same click. **Tested, green** (er1: part-studio-ui, app-core, render, assembly-ui, clippy); on main's code without the change the flange test fails at "the rim lights" (er0).
  It lands only after r1's and pd3's takes are judged: none that matches now may stop matching.
- **On main:** e9c56afe, an instance's row clicked with a mate dialog open selects nothing, and two Midpoint tests.
- **On spark, waiting by themselves:** r1.sh (r1.out: "RB-DONE", "R1-DONE"): builds rapp from main + slow box + edge reach (~/agents/psui-handoff/src: don't sync psui-handoff there before R1-DONE), then r1.lst, 163 takes in tickets of 40 min: the flange session; the 12 takes from s-pd/diff that aren't in diff18.txt, on
  capp (old reach) and mapp (new); edgemidp, edgemid, edgemid2; asm-triad2 to 5, triaddrag; boxhold, boxout, sectmid, holecall-*; the open tickets' takes (leaderdrag2, asm-box3, bs146-*, ASM-TAKES-1223); what q9 and q10 had. Results ~/tmp/psui/s-q5/<app>/<take>.txt. q9 and q10 were emptied for it. pd3 (625 left, 30 differing) goes on.
- **To judge from r1:** Midpoint (edgemidp s73, edgemid2 s108; perhaps mended by skasm's d9d680b61d and 30145f538d); where ours opens the triad's menu (live's opens upwards, its last row under the pointer and lit; os_menu.rs lights such a row); edgemid-face t1 s109 (EDGE in live, POINT in qa's candidate); triad3 t2 s54.
- **Asked of live2 (relay, 15:18):** is a note dragged by its text still orange after the release (TAKE-DRW-LEADER-SELECT s68)? Ours keeps it selected.
- **Then:** the oldest open P1/P2 of mine; spark clean-up: ~/agents/psui-spark by that name, uf lists (`rm ~/tmp/psui/sq.stop`, sq90.sh with uf5 uf10 uf6 uf9 uf8), tileblue; qa's v0.4.112 takes (vibe2 ~/agents/qa-parity/takes-rel112); UNITS-PRESSURE-SEED (live2); hole table (775e6e8874). When done, delete my apps (sapp,
  tixapp, tix4app, papp, capp, dapp, eapp, tapp, tappx, mapp, napp, bapp, rapp) and s-* on spark by name. qa's list of the candidate's misses: `cd /root/qa-scratch; python3 bin/first114.py`.
- **Settled, no change:** triad4 t2 s94 (live's one odd take); drw-box s15; assembly box then click; mate limits; hovers with a mate dialog open (dialoghover: as in the matrix); np135 s1 (pointer rounding); en60-edit-keep-tools s29 (read a moment before the dialog opens).
