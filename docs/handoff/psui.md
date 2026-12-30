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

## NOW (12-30 15:16 UTC; older history: git log of this file)
- **On main since the 12-29 list:** psui-toolhelp 03263b59bd, the dimension on the Origin 0b38ffe98c, the other tabs' Redo 6d33604176, the strip's edge 01ed7ad3b2, configuration ids b982a411f8, Use's edge middle
  3c8cd0961b, the Origin beside a far round edge fd9e0f007c, the squeezed view 2bdbb3fa, Measure's place e37e1601da (88d3d1de71 is 0.4.124's commit; it holds all of these).
- **Lead 12-30 08:38:** message the lead only for a decision, a blocker, pictures to check, or work that is finished and queued. Progress goes in here.
- **Lead 12-30 13:48: 0.4.124 is picked; psui-var4 may be queued now, psui-var3 once store, model-core and ops are green.** At most 3 worktrees.
- **For 0.4.125, each parked as parked/<branch>; a sha and one release line to the lead per landing:**
  1. psui-var4 fbcf1d6b (USE-EDGE-REACH-BELOW-LOW-FACE): in the land queue since 14:14 (told the lead). Then replay hm1220-edgepick-use13-tilt.
  2. psui-edgerow a3884f6e (DIM-ORIGIN-ON-LONG-EDGE, DRW-SHEETS-SEVERAL-ROWS): in the land queue since 14:14.
  3. psui-var3 c8720ed6 (on psui-var4): five variable tickets in one commit; part-studio-ui, store, model-core, ops green; in the land queue since 14:22. Then tell qa (hm1229-var-insketch, -cancel).
  4. psui-varuser ee8edfabcc (DIM-POINT-ON-ORIGIN-UNLIT-AFTER-JUMP; right panels of drawings, assemblies and Variable Studios draggable; PANEL-SHARE-IN-A-NARROW-WINDOW; the edge taken 3 px outside too; psui-bomrow's ASM-BOM-TOP-ROW-CUT-NEW-LOOK
     is in it, whose wrap width waits for hm1230-bomrow take 2): on ymini (psui-fsk9/out) app-core, variable-studio-ui, drawing-ui green; assembly-ui green but Measure-beside-the-BOM, whose test dragged inside the panel (fixed, runs in cv4);
     part-studio-ui in dp13.log; dp14.log: both edge tests without and with the change ("DP14-DONE"). Pictures: assembly and Variable Studio right; Part Studio and drawing once more, dragged from the edge itself (spark panelpics/ppb.log, picsb/).
     After a rebase look for doubled ticket rows.
  5. psui-dragundo 06227256 (SKETCH-DRAG-UNDO-FALLS-SHORT-UNDER-LOAD): whole crate green (1,643), in the land queue since 14:14. Then qa replays hm1228-sk-ofsdragsrc.
     Several landings go one after the other with land-chain.sh (vibe2's memory guard stopped two clippy checks at once).
  6. psui-cfgvar 46229c142b on varuser (ASM-CONFIG-VARIABLE-NOT-TYPED, ASM-CONFIG-BOX-NO-SPLITTER): the assembly's Configurations box has the Part Studio's field (app-core config_field.rs) and both boxes are config_box.rs, 80 px at rest
     (live2 14:57: one height for both). Tests on ymini2 (psui-m2/out): cv3.log part-studio-ui in five parts, then cv4.log clippy, the new tests without and with their code, units, ops, app-core, assembly-ui. Not recorded in live: see the ticket.
  7. psui-dockquit 6f91ba275b (.github only): the Dock's Quit in the release check; tell qa of the input `dock_quit`.
  8. psui-fskeep 60dba99862: units psui-v3 (fsk/v3.log "V3-DONE") and psui-after-again (fsk/after-again.log "AFTER-DONE") wait for vibe2's slot. Lands only after bool's OK, and not before the run that ended without an
     answer at 11:16 is explained.
- Worktrees: psui-var3, -var4, -dragundo, -edgerow (all queued), -varuser, -cfgvar, -handoff. The others are branches (parked/<branch>).
- VAR-UNDO-AFTER-CANCEL-STEPS: needs two more takes from live2: one and three table edits undone before ✗.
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
  A crate whole goes in parts (shards.sh), so the Macs' memory guard leaves it alone.
- **live2 10:5x, cfgasm5 t1 (CONFIRMED 13:08, built on psui-linkused e38964c73f; whether the other row's views are set too: three-value take from 12-30), the Sheets panel's configuration rows:** Change configuration… opens at that row's own value; when two rows end at one
  configuration they become one at once, the changed row's views last beneath it; one Undo brings both back, the undone group's row first. NOT proven: whether a row's change sets
  the other row's views too (a take with three values comes); don't build on either.
- **live2 10:38, first view of another document's part:** firstother t1 1:5 where first_part_view_scale gives 1:4; change nothing until the table of firstscale / firsttall.
- **live2 10:51 / 11:0x, linkedsub-rows, -rows2 t1 (one take each), ASM-LINKED-SUBASM-MENU-ROWS:** `Properties…` of a linked assembly is editable (grey: Name, Category, Not revision managed,
  Mass and Override); Apply, Save, Close; Save makes no Undo entry. The text isn't kept on the instance or in the assembly (a second copy of the assembly shows it); linked version or this
  document: REST read, 12-30 at the earliest. No code before that. `Create Drawing of Assembly 1…` + OK: tab "Assembly 1 Drawing 1" in THIS
  document, empty sheet, Insert view open on Assembly 1. By the code ours does the same, its view on the linked version; live2 still checks which version live's view gets. Then Where used.
