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

## NOW (12-29 17:55 UTC; older history: git log of this file)
- **Landed 08:07: Redo** (083ed4393c, ARROW-REDO-AFTER-EARLY-UNDO; the ticket stays open until qa has played it). Still to do for it: measure the window
  on a slow custom feature with a release build (also whether the 7 s quit limit fits).
- **Test queue on ymini (~/noshape-host/agents/psui-next4/rdm, logs in out/, the lead's order, never restart):** um11, bst3, dk1, dk2 done and green (but the held Origin fix's Use test); dk3: the outline test lacked gpui_kit::init + register_for_tests (fixed), its "all" still counts; left: lum (18650: lu2, lu4, lu3), bst4 (37086), dk4 (51935: outline red/own, clippy, whole part-studio-ui crate; then psui-desk cae0a29de9 lands).
- **Landed today:** psui-nx5 213c0cf93c; psui-parlim c9f5f05c48 (drag limits, Ball, Parallel, Pin slot). ASM-PATTERN-COPY-DRAG-TURNS done (44 of 44).
- **Land order, each sha and its release note to the lead:**
  1. **psui-nx6: landed 34e47150c4, 16:06** (section line stop, quit, Windows helper, out-of-date drawing, Insert Redo, resting pointer, Ball Reorient); its tickets are marked. Owed: restload2.py for qa: empty cache, with and without the fix in turns; the ballreorientc takes.
  2. **psui-usemid: LANDED a0d07eb943, 12-29 17:11** (USE-EDGE-MIDDLE-9PX-BELOW ticked). Worktree, branch and the copies on vibe2 and ymini deleted 17:18. Left: the eight edgepick takes in A2/A3 on spark; a miss opens the ticket again.
  2b. **psui-dimorigin 4231c1d4a2: HELD** (parked, never run in this form; DIM-ORIGIN-TAKES-ARC-MIDDLE, all of live's counts in the ticket). It switches at 5 px between the Origin
      and the edge's middle, and live's zoomed 2 mm corner (4.3 px) gives the middle, so that is no rule of live's. The Origin at 2-4 mm was only seen in the view as the sketch opens;
      slowly across a 3 mm edge the middle lights there too. live2 18:33: that view had been turned one wheel step out (about 6 %) before the circle was drawn, so "zoomed at all" is not the switch. Queued there: origincmp (4 against 8 mm), slowclick, originmoved (never touched / moved / turned), originsharp, originside (in and back). live2 18:41: zoomed out and back, the 2 mm corner gives the edge's END 4 of 4, so "never the end" does NOT land alone either.
      CANDIDATE (live2 18:44, five views): the answer goes by how far the Origin falls below the pointer's whole pixel (0.56, 0.97 the Origin; 0.09, 0.29 never); originmoved tests it on nine pixels. Our two tests put the pointer exactly on the Origin: use whole pixels.
      LEAD'S LIMIT: live2 ends its current takes, then stops. Clear rule: build, sha to the lead. No rule: Origin wins over a middle OR end up to 6 px away, in every view; land without asking AFTER the 04:57 release (30 Dec), name in the ticket the takes it differs from and why, sha to the lead (DECISIONS). No desk time before live2's takes are in.
      A new rule goes to the lead first, checked against the takes of edge ends and middles. Release note: "In a sketch, a dimension clicked on the Origin goes to the Origin, not to the
      middle of a small round edge beside it."
  3. **LANDED 18:41, ticked, copies deleted:** Ball + Undo baeb875c03, Replicate error 9ba72063ef (its tooltip text waits for live2's hm1229-asm-replicate-redtips). The Pin slot set anew moves a part 7.45 mm onto the slot: hm1229-asm-pinslot-anew asked of live2; if live differs, a P2 ticket.
  4. **psui-linkused 0b087b25bb: QUEUED 18:45**, lead told; LU5 green (clippy 0, drawing-ui 303, assembly-ui 391, 0 failed). `Properties…` waits for live2 12-30.
  5. **psui-dockquit ff9038e4ce** (parked; QUIT-LOSES-LATE-ARROW-VALUE): the Mac's Dock Quit / log out waits for an arrow's late value; dq.sh on ymini after lu5 (out/dq.log "DQ-DONE"). Green: tick the row, rebase, land.
  6. **Lead's order, 18:4x:** ASM-PRESS-AT-OUTLINE-EDGE, ASM-PARALLEL-LIMIT-BESIDE-POINTER (DONE 19:11: compared with both takes, set to P3, nothing to build; scripts in /root/psui-scratch/par2), REST-POINTER-AFTER-LOAD, ACCEPT-BEFORE-EDITING-LOGIC (1, 3 and 4 are on psui-desk, dk5). One running and one waiting ticket on ymini.
  7. **psui-dimtool 2ebaab89b2** (parked; SKETCH-TOOL-CLICK-KEEPS-FIELD-FOCUS): a press on the dimmed sketch toolbar takes the keyboard from the Sketch plane field; test written, never run. Joins the next ymini2 ticket after dk5 and late7: `--lib picking_the_sketch_plane_is_an_undo_step`, once without the fix, then clippy.
      17:5x: the outline press (ASM-PRESS-AT-OUTLINE-EDGE) mended once more: the lit part follows the pointer along one edge (HoverMoved). dk5.sh on ymini2 after the timing run (out/dk5.log, "DK5-DONE"); green = land. Then ASM-PARALLEL-LIMIT-BESIDE-POINTER (the lead's order).
  5. **psui-desk 00ba2b314d** (7 commits on main; same code as the copy dkm tests; parked; never compiled): ✓ right after a pick gives the feature a moment's wait gives; a press beside a part's outline takes the part drawn there (ASM-PRESS-AT-OUTLINE-EDGE, live2 hm1229-asm-pressedge t1; dk3.sh); a drawing's resting pointer lights after a slow load. dk1.sh, dk2.sh, then the
     whole crate; land after nx6 (live2 hm1229-extrude-ok-fast2 t1, 14:3x: Enter 0.23 s after the ✓ shows stores Add / Part 1 as after 2.7 s, Remove stays Remove: the same as ours is meant to be; the dialog took 3.6 s to show there, so Add may have been set by then). ASM-PRESS-AT-OUTLINE-EDGE comes here once live2's hm1229-asm-pressedge is in.
- **Joint replay (spark, rdm/allp.log, "ALLP-DONE"; psui-all c9976f33ac, a trial merge, never landed):** right: planar, linear-pattern-drag, ballquarter, ballfixfirst, slidersign-facing, insert-esc2, use13-iso,
  dimframe-esc / -second. To play again with 600 s: cfg-mass4, asm-cfginst t1 + t2 (230 s was too short). ballreorientc clicks a pixel of live's dialog: play it with the button's name.
 Three long limit takes played 12:45, no step went from right to wrong (pinslot-limits4 t2: 23-106 mm before, 1 mm now). Then with ~/bin/slot: psui-bbgo (rdm/bb.log "BB-DONE": Ball and the long takes without
  the change), psui-tdgo, psui-a2 (rdm/a2.log "A2-DONE": 28 takes on psui-all2 = nx6 + usemid + linkused, never landed).
- spark: psui-bom and psui-all share one target; touch the sources (`find crates -type f -exec touch -c {} +`) before building one after the other.
- **ASM-LINKED-SUBASM-MENU-ROWS:** Where used… and a drawing view's Open linked document / View properties (live draw3) on psui-linkused 74faa523fc (not compiled yet; after LU-DONE and LU2-DONE copy AGENT_API.md, land); `Properties…` waits for live2's REST reading (12-30).
- **Replays owed for what is on main:** hm1228-drw-massnone / -masssub, hm1227-drw-panelswap-keep, hm1227-asm-rigid-more, rp517-parts-pin, -copy-row-tip, -unsuppress.
- **psui-fskeep (12-29 19:17: rebased on main as 36ca4d9cde, parked; the C++ is the same as bool read; worktree psui-next3, stays on that branch; 0.4.123; GOGGLES-MODEL-SPEED):** a Feature Studio commit runs only the changed custom features; mass and the
- **psui-desk is at 689cb7ef17** (19:14): an Undo pressed while an unchanged ✓'s logic still runs takes the step before (it did nothing); its Mac run DK5 began 19:16 with that in it. Owed: the new test once without the fix.
  - Replays owed for tickets closed 12-29: hm1229-asm-ballreorientc, hm1229-asm-ballfixfirst, hm1225-drw-breakdrag (s27, s34).
  inside-out check once a body; new: faces' volume shares kept between cuts (thrown away when a face's surface, edges, curves or ranges change), a quick inside-out answer that
  judges its own error, Tag's two red fields. **It lands only after bool's review and the V3 proof** (it changes `solid_inside_out`).
  - bool's review of b9c452682e (21:20) asked for changes, made in b2358cf7d9 (parked): dead faces leave the mesh cache and the kept volume shares together (they held each other's); the quick answer
    refuses a face without edges, skips internal faces, needs its half-point sum above zero. Found on the way: the full check read a body with an edgeless ball backwards (OCCT skips a shell without edges).
    Mac: tag/run6.log 803 passed, the edgeless ball's test is fixed since (tag/run7.log, "TAG7-DONE"). Next: V3's result, then the new sha and the result to bool; land only after bool's OK.
  - Proof and times: fsk/v3.sh (fsk/v3.log, "V3-DONE"), stopped 12-29 05:54 before it began, since it builds on vibe2 (lead: nothing built there before the cut); start it as unit psui-v3 only after asking the lead: before / after x3, profiled, results kept, then every
    feature's volume in the goggles and the parity models with the speed-ups off against on, each kept or quick answer checked in full (fsk/proof/).
  - To report to the lead: median before / after, both memory peaks, the ten slowest features. The slow Booleans are GOGGLES-BOOLEANS-SLOW (bool).
  - Private copies: /root/tmp/psui/gog here, ~/tmp/psui/gog on vibe2 (v3.sh deletes that one). Nothing more runs on the lead's machine. Delete both when done.
- **Coded, tested, parked, each waits for live2's second take:** psui-heldlook (-drw-heldlook t2) on psui-chooserpics
  (-drw-choosercfg3 repeat); psui-p3s (-asm-insert-redo repeat).
- **On main today:** VIEW-UNDER-BAR (966a428c), entry (956de9be), asmlook, lk2, notecust, hatchorder, frameline, winplace (its ticket stays open until qa has seen the first update from 0.4.122).
- **Rulings:** a new Gear moves with the first drag (live's dead first drag is its fault; note live2's typed "1" take in live_defects). INSERT-RESULTS-AS-LIST-DEAD
  and ASM-INSERT-CONFIG-NUMBER-FIXED are look's. Older files' Pin slots and X/Y-limited mates keep their old axes until type or connectors change.
- **spark, set aside by the lead:** psui-al, psui-app, psui-ht, psui-entry (en/run.log), 335992 (25 takes, "PLAY-DONE"), psui-nv ("NV-DONE": replay a miss once, then
  file and fix). After the 25 takes: tick per take, land psui-play2n c08d02e05c, tell qa.
- **Also open at live2:** hm1228-asm-linkedsub-rows, -draw, -used; DRW-OUT-OF-DATE-OTHER-TAB; drw-inversion2; paneledit4 t2, panelsketch / panelrect t2; appsel3 t2;
  fblend-side2; rp517-*; hm1229-drw-twops; whether Replace… clears a version picked before.
- **Replays still owed:** hm1225-drw-breakdrag (s27, s34), hm1226-asm42-seed58, boxhist -n0 -n1 -pp1 -pp2, pointpick, tk3's, hm1221-userflow3 (s109 too), hm1227-cfg-mass4 s8;
  SPLIT-SKETCH-PICKS-WRONG-SKETCH and FILLET-BOX-TAKES-TWO close after replays. The other open psui tickets are coded.
- **How to run:** tests on ymini (one ticket, at most 40 min, target psui-undo), pictures and takes on spark through ~/bin/slot, nothing new on vibe2.
  Worktrees psui-bom, psui-next3 (code), psui-handoff (docs).
- **ACCEPT-BEFORE-EDITING-LOGIC (P2):** live2 asked at 22:21 (relay file). If live waits for the logic, `accept_edit`'s guard takes `std_edit_task` in as well.
- **live2 10:5x, cfgasm5 t1 (CONFIRMED 13:08, built on psui-linkused e38964c73f; whether the other row's views are set too: three-value take from 12-30), the Sheets panel's configuration rows:** Change configuration… opens at that row's own value; when two rows end at one
  configuration they become one at once, the changed row's views last beneath it; one Undo brings both back, the undone group's row first. NOT proven: whether a row's change sets
  the other row's views too (a take with three values comes); don't build on either.
- **live2 10:38, first view of another document's part:** firstother t1 1:5 where first_part_view_scale gives 1:4; change nothing until the table of firstscale / firsttall.
- **live2 10:51 / 11:0x, linkedsub-rows, -rows2 t1 (one take each), ASM-LINKED-SUBASM-MENU-ROWS:** `Properties…` of a linked assembly is editable (grey: Name, Category, Not revision managed,
  Mass and Override); Apply, Save, Close; Save makes no Undo entry. The text isn't kept on the instance or in the assembly (a second copy of the assembly shows it); linked version or this
  document: REST read, 12-30 at the earliest. No code before that. `Create Drawing of Assembly 1…` + OK: tab "Assembly 1 Drawing 1" in THIS
  document, empty sheet, Insert view open on Assembly 1. By the code ours does the same, its view on the linked version; live2 still checks which version live's view gets. Then Where used.
