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

## NOW (12-26 10:30)

**11:20 12-26 (wins over what stands below):**
- **Dragging mated parts, cause found and coded** (branch psui-cyl f0250f0517, on psui-next3; ASM-MATE-DRAG-433 of skasm too, told in the relay): live holds a dragged part where the pointer's ray crosses the screen-parallel plane through the part's centre, for every mate (ours: only a lone Revolute, else the surface hit; a Ball stays on the hit). live2's hm1226-cylhold / -cylholdup / drag16-asm-cyl80 and drag16-asm-cylindrical within 0.8 deg and 0.03 mm. Tests: `a_part_on_a_cylindrical_mate_is_held_at_its_centres_depth_in_the_view_plane` (assembly-ui), `a_cylindrical_drag_turns_to_its_reach_and_slides_the_rest` (assembly). Running: unit psui-cy1 (ymini2: assembly, assembly-ui, clippy; /root/psui-scratch/cy1.log) and spark ~/tmp/psui/cy (cyb.sh builds the app, then cy.sh plays the 84 takes of cy.lst; "CY-DONE" in cy.out; results ok/v-<take>). Check with /root/psui-scratch/ctrfit.py; the list came from draglist.py. **Land if nothing that matched before stops matching** (before: qa's main777cfec5, play the ones that differ with it too). After it: tick ASM-MATE-DRAG-433's Cylindrical takes with skasm, the drag part of ASM-TAKES-1223.
- **psui-edge is dropped, don't land it:** live2's hm1225-edgemid-face shows live taking the midpoint up to 4 px out after a jump, the opposite of hm1224-reach2-over s108 / selection-mechanics s60; test an_edges_midpoint_is_reached_by_way_of_its_edge fails with it. Only a jump of the pointer shows it, a hand never does. Say so in the take's row.
- **psui-next3:** nx6 waits as next on ymini (behind skasm-exact); psui-land3 lands it by itself until 12:20. It needs /root/projects/noshape-wt/psui-uf3 to stay on branch psui-next3, clean: write code in psui-undo (on psui-cyl) until then. nx5: scene, assembly-ui green; part-studio-ui's one failure was the edge rule's.
- rp517-chip-x: not coded, one take only; live2 asked (relay 11:06) which number a copy gets with only the y 40 hole picked. The names are given in Assembly::apply_generated (model-data assembly/mod.rs ~1561); a fix would keep the numbers in PatternSession.
- DRW-ESC-ENDS-TOOL (TICKETS ~3019) is a merge leftover of 480d4233ea: its five takes play at the end of cy.lst; tick it if they match.
- a2's two unread: hm1224-asm-ctrlbox2 t1 s43 (a click on the list's Mate connector 1 after 350 ms of hover: live shows the note "Mate connector 1 On entity Realign Move", ours none), hm1224-drw-viewdrag t1 s34 (Right dragged past its parent, held: ours 2 selected, live 1). Not traced yet: next after the lands, with patseed-d3 t2 s53.


**psui-next2 is in its check as e52ec1d0** (since 09:23; goes into the 17:00 cut). If the lead says it failed: fix forward from branch psui-next2, first task.

**psui-next3** (worktree psui-uf3, da0c27bda7) = only the two drawing fixes on next2: 16ef5fd7be the ordinate value's 8 px snap, da0c27bda7 a leadered text dragged stays unselected. nx5 (10:20) showed two red drawing-ui tests, both faults of the tests and mended: the snap test undid a pull that had changed nothing; `a_dragged_note_is_orange_with_its_leader` read "selected" into pictures taken with the pointer on the text (live hm1226-drw-notesel, -notesel2: not selected).
- psui-nx6 (nx6.log) tests drawing-ui and clippy on ymini after nx5 has ended. **Lands by itself:** psui-land3 (land3.log) waits for nx6's "END rc 0", no scene or assembly-ui panic in nx5.log, and next2 on main; gives up at 12:20 UTC, then it is for the next cut.
**psui-edge** (branch, 9b7d599466, still on the old two commits: rebase its last commit on next3): NOT for the 17:00 cut. Before it lands, replay every take that clicks or hovers near an edge's middle, before and after: list them (the rule acts only when the pointer jumps to 1.5-6 px from a middle), build its app on spark in the slot from ~/agents/psui-undo/src, play it against qa's main app. Its part-studio-ui tests: nx5.log (its "r 1" comes from drawing-ui; read the FAILED lines).

**spark:** a2 goes on (~/tmp/psui/a2; don't rsync --delete ~/agents/psui-uf3/src before "A2-DONE"): 92 of 162 played, 59 match. c1 (~/tmp/psui/c1/ok/<app>-<take>, "C1-DONE" in c1.out; m = main777cfec5, v = the reach app): cylinder drag cyl80 t1/t2 (live: turns 6.34°, slides 4.293 mm, two takes), insert esc/ok pending x4, np135, rp517, asm41-parallel, asm433-cyl-drag x2, edgebox2 t1/t2 with both apps.

**a2's differences read (33):**
- Not ours: dxf485 (live's reader calls the DXF's arc a circle), asm42-pattern-mated-seed (grabbed on the turning axis: chance; retake asked in the relay 09:2x), triad5 t1/t2 (ring's angle, settled), asm-insert-ok-pending (old recording), edgemid t2 s362 and edgemid2 s68 (our tooltip shows its description at once: own rule).
- Mended: Fillet box right-to-left (next2), selection-mechanics s60 and reach2-over t1 s108 (next3).
- The lost click after a slow drag, 12 before, and by their steps also defbox t1 s153, feel-states t2 s134, sktools2-spline t2 s163. **patseed-d3 t2 s53 is the other way round** (live took the click, ours lost it; t1 matches): look at it against `PressHold`.
- Stopped by my 1200 s limit, play again alone: pointpick t1/t2, userflow6 t1/t2, boxhold3 t2.
- Unread: hm1224-drw-viewdrag t1 s34 (a held view: ours 2 selected, live 1), hm1224-asm-ctrlbox2 t1 s43 (no tooltip over the list's Mate connector).

**Next:** 1. nx5's result, land next3. 2. c1's result, the unread two, patseed-d3. 3. After A2-DONE: branch psui-reach lands if nothing that matches now stops matching (rebase on next3). 4. rp517-chip-x s14: a Replicate copy keeps its preview number when another chip goes (live Part 2 <3>); the cylinder drag past its reach waits for live2 (relay 09:4x; numbers by /root/psui-scratch/revfit.py). DRW-SECTMID-CLICK is done, cause in its ticket (its change is on main: check and tick), TAKE-DRW-LEADER-SELECT (tick with next3), ASM-TAKES-1223 from c1, PICKS-1223, DIALOG-FIELDS-1223, TAKES-1225-SELECT; the symbol font looked at once in the v6 shots of drw-gtol-type-list.

**Worktrees:** psui-uf3 (psui-next3), psui-undo (detached, nx5's), psui-handoff. **Host copies:** ymini2 agents/psui-undo deleted 09:2x; ymini agents/psui-undo in use. The old clean-up list for spark (~/agents/psui-spark, psui-undo, old apps in ~/tmp/psui) is still to do, by exact name.

**Release notes for psui-land1 (on main):** a balloon's leader end stays where it is dropped, on an edge or inside a face. An ordinate value pulled outwards takes its chain along and lines up by its middle. A selected cutting line keeps its colours under and off the pointer. A small box selection in a Part Studio leaves edges just beyond it. A box begun as a long press loses the next click only when the press was on a part's face or a shown plane. A triad's arrow pressed before it lights is dragged, not the part under it.

**Waits for live2:** second takes of datumdrag, orddrag3, raddrag2, projnext; whether a note, balloon number or tolerance stays selected after its text is dragged. asm-prelit is final (96 of 96).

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
