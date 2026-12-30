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

## NOW (12-30 08:40 UTC; older history: git log of this file)
- **On main since the 12-29 list:** psui-toolhelp 03263b59bd, the dimension on the Origin 0b38ffe98c (0.4.124). Properties… of a linked assembly and Replicate's message 6d6cb4fa.
- **Lead 12-30 08:38:** message the lead only for a decision, a blocker, pictures to check, or work that is finished and queued. Progress goes in here.
- **In the lead's order, each parked as parked/<branch>; a sha and one release line to the lead per landing:**
  0. **Landed 12-30:** the other tabs' Redo 6d33604176, the strip's edge 01ed7ad3b2, configuration ids b982a411f8, Use's edge middle 3c8cd0961b (08:29; sha to qa, replay hm1220-edgepick-use-iso on a green after it). The Origin beside a far round edge fd9e0f007c and the New-look check of the tests 363663dfc9 (09:39; qa runs orgpx.py on the Origin).
     **In the queue:** psui-ball 10ca5b114c (checked since 09:39); psui-squeeze b8f76ca85d (77578f3aa7 failed 09:39 on a conflict with newrun in ui-test-support, rebased, QUEUED 09:57; own tests after the rebase green on spark); psui-cfgrow 4532c80b98 (QUEUED 09:53; replfront2 t1 agrees, rowsecdet still to come).
  1. psui-squeeze 77578f3aa7 (branch psui-stretch; VIEW-SQUEEZED-UNTIL-NEXT-PICTURE; approved by the lead) and psui-ball 10ca5b114c (branch psui-small2r; a Ball put straight stays so, a drawing's first-view scale; sha to qa): **psui-ball QUEUED 08:37 as 10ca5b11** (with the break line fix), **psui-squeeze QUEUED 08:43 as 77578f3a**; both told to the lead.
  2. psui-cfgrow 4532c80b98 (Change configuration and Replace… on a row of the Sheets panel; a base view's own Replace… changes only that view and what hangs from it, a projected view's row offers none; op `drawing_replace` with `family`): all green on ymini 09:37 (drawing-ui 310, scene 771, ops 650, clippy clean, red without either scope), queued 09:53. Guesses until live2's takes: Front's own Replace… with Back at the same configuration (hm1230-drw-replfront2), section and detail rows offer none (hm1230-drw-rowsecdet); other than ours = fix and queue again. Later: the menu with several rows selected (live's seems to be Properties..., Delete). Next drawing-ui landing adds a check of the row order after a view's own Replace… and its Undo (live replfront2: the changed views last).
     psui-fsk9/src/docs/AGENT_API.md back. **To be queued by 13:00 UTC**, sha to the lead.
  3. psui-dragpanels 279b815fce (worktree psui-varuser, 14 commits on psui-stretch b8f76ca85d, parked): the drawing's, assembly's and Variable Studio's right panels draggable; the Configuration panel's bar stands in one line with the page's. ymini dp6b.sh waits for its slot and reads this tree then, out/dp6.log "DP6-DONE". Then pictures in both looks; lands after tonight's version. For the lead: no ruler check loosened; tests setting a wide panel: BOM 712, Configurations 400, variable table 712, bend click moved.
     open: the Variable Studio footer 3 px under its line in New, the Measure card's gap (both with design's `page_end()`).
  4. psui-bomrow 5a1fa4254c (ASM-BOM-TOP-ROW-CUT-NEW-LOOK): own tests passed on spark; full assembly-ui on ymini2, out/bm1.log "BM1-DONE" (after LE1); spark ~/tmp/psui/rowpics/rp.log "RP-DONE": live's hm1230-bomrow t1 played with pictures in both looks; then live2's second take for the width it wraps at, land after tonight's version.
  5. psui-measplace eb332a6d18 (Measure's place in an assembly, STATE-REPLICATE-COPIES, MEASURE-CARD-PANEL-GAP-NEW-LOOK: card, bar and strip end at one x in New; `page_end()` isn't needed): ymini2 mp4.sh waits its slot, out/mp4.log "MP4-DONE". Then land; qa replays rp517-copy-row-tip.
  6. psui-longedge a3063e7e4e (DIM-ORIGIN-ON-LONG-EDGE, DIM-POINT-ON-ORIGIN-UNLIT-AFTER-JUMP): LE1 10:08 own test red: `dimension_beside_the_origin_keeps_a_sketch_point_lying_on_it`, only its case (middle, "quick"): the click takes the point, the hover is None, with and without the fix. A printout run (ymini2 longdiag/ld1.sh, out/ld1.log "LD1-DONE") shows the state; then fix, le1.sh again, land on its own.
  7. psui-dockquit 6f91ba275b (.github only): the Dock's Quit in the release check, behind the others; tell qa of the input `dock_quit`.
  8. psui-fskeep 60dba99862 (worktree psui-next3): unit psui-v3 waits until vibe2 is idle with 16 GB free (fsk/v3.log "V3-DONE"); only after bool's OK.
  9. psui-var3 16892e972a (worktree psui-small, rebased and folded, parked): the variable tickets. Full run 08:34: part-studio-ui 1,625, store 50, ops 773, model-core 174 passed, clippy clean; 5 of the 25 own tests fail without the fixes. Rerun drawing_insert_image_and_cad and instance_drops_explode_reorder_mirror_strategy_and_image_menu (packaging/icons was missing on the Mac). Lands last; then qa plays hm1229-var-insketch and -cancel.
- MEASURE-DIALOG-OVER-OPEN-PANEL: ours hangs at the place an earlier drag had left in live's lane (279 / 13 px); live2 is asked (REQUESTS 12-30 05:46) for the place without a stored one. The Part Studio's rule is the bottom-right corner.
- Variables, live's rules (live2): a new row goes directly before the open feature, values at once, the dialog stays; a table row is two Undo steps, Create variable one; Undo in an open sketch goes by time over sketch steps
  and rows in one list, and stops at the state it was opened in; ✗ keeps the rows.
- Owed after desk: REST-POINTER-AFTER-LOAD with qa's restload2.py, empty cache, with and without the fix in turns (local machine, only when its load is low); replay hm1224-edgemid2.
- Test hosts: ymini agents/psui-fsk9, ymini2 agents/psui-m2 (one running, one waiting ticket each). Origin on Use stays out until its own take.
- Pin slot set anew moves a part 7.45 mm: hm1229-asm-pinslot-anew asked; if live differs, a P2 ticket. The Replicate error's tooltip waits for hm1229-asm-replicate-redtips.
  on a slow custom feature with a release build (also whether the 7 s quit limit fits).
- **Joint replay (spark, rdm/allp.log, "ALLP-DONE"; psui-all c9976f33ac, a trial merge, never landed):** right: planar, linear-pattern-drag, ballquarter, ballfixfirst, slidersign-facing, insert-esc2, use13-iso,
  dimframe-esc / -second. To play again with 600 s: cfg-mass4, asm-cfginst t1 + t2 (230 s was too short). ballreorientc clicks a pixel of live's dialog: play it with the button's name.
 Three long limit takes played 12:45, no step went from right to wrong (pinslot-limits4 t2: 23-106 mm before, 1 mm now). Then with ~/bin/slot: psui-bbgo (rdm/bb.log "BB-DONE": Ball and the long takes without
  the change), psui-tdgo, psui-a2 (rdm/a2.log "A2-DONE": 28 takes on psui-all2 = nx6 + usemid + linkused, never landed).
- spark: psui-bom and psui-all share one target; touch the sources (`find crates -type f -exec touch -c {} +`) before building one after the other.
- **Replays owed for what is on main:** hm1228-drw-massnone / -masssub, hm1227-drw-panelswap-keep, hm1227-asm-rigid-more, rp517-parts-pin, -copy-row-tip, -unsuppress.
  - Replays owed for tickets closed 12-29: hm1229-asm-ballreorientc, hm1229-asm-ballfixfirst, hm1225-drw-breakdrag (s27, s34).
- **What psui-fskeep holds (GOGGLES-MODEL-SPEED):** a Feature Studio commit runs only the custom features that use the changed code; mass properties kept; the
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
- **live2 10:5x, cfgasm5 t1 (CONFIRMED 13:08, built on psui-linkused e38964c73f; whether the other row's views are set too: three-value take from 12-30), the Sheets panel's configuration rows:** Change configuration… opens at that row's own value; when two rows end at one
  configuration they become one at once, the changed row's views last beneath it; one Undo brings both back, the undone group's row first. NOT proven: whether a row's change sets
  the other row's views too (a take with three values comes); don't build on either.
- **live2 10:38, first view of another document's part:** firstother t1 1:5 where first_part_view_scale gives 1:4; change nothing until the table of firstscale / firsttall.
- **live2 10:51 / 11:0x, linkedsub-rows, -rows2 t1 (one take each), ASM-LINKED-SUBASM-MENU-ROWS:** `Properties…` of a linked assembly is editable (grey: Name, Category, Not revision managed,
  Mass and Override); Apply, Save, Close; Save makes no Undo entry. The text isn't kept on the instance or in the assembly (a second copy of the assembly shows it); linked version or this
  document: REST read, 12-30 at the earliest. No code before that. `Create Drawing of Assembly 1…` + OK: tab "Assembly 1 Drawing 1" in THIS
  document, empty sheet, Insert view open on Assembly 1. By the code ours does the same, its view on the linked version; live2 still checks which version live's view gets. Then Where used.
