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

## NOW (12-31 05:05 UTC; older history: git log of this file)
- **On main today:** psui-dragundo 4a4f9b6b19 (then qa replays hm1228-sk-ofsdragsrc), psui-var4 bdfe7eda4e (replay hm1220-edgepick-use13-tilt), psui-edgerow 861cb4700f, psui-var3 0ef9b5fe7a (qa: hm1229-var-insketch,
  -cancel; replay hm1229-var-infield). All after 0.4.124's commit 88d3d1de71, so in 0.4.125.
- **Lead 12-30 08:38:** message the lead only for a decision, a blocker, pictures to check, or work that is finished and queued. Progress goes in here. At most 3 worktrees.
- **Next, each parked as parked/<branch>; a sha and one release line to the lead per landing:**
  1. **psui-dragpanels** 238a99552a (worktree psui-varuser), on main of 04:15 (12-31), for 0.4.126: the right panels of drawings, assemblies and Variable Studios can be dragged; the narrow window; ASM-BOM-TOP;
     DIM-POINT-ON-ORIGIN-UNLIT-AFTER-JUMP; in a narrow Configurations panel tabs and buttons cut their names (both studios, a case each at 240 px).
     Green on ymini / ymini2: variable-studio-ui, app-core, drawing-ui; assembly-ui in full (cw12) but the test under 2. dp27 (tree before the last change): the ruler found the add button touching the "?" and the panel's edge at 240 px in both studios, and Exploded views' and Named positions' buttons
     4 px lower than the "?"; fixed in 6a77e9d945. dp29 on ymini: green, clippy clean, and red without the fixes. The pictures at 200 % (12-31 04:12) are right (edges at 1201, 805, 1611 px in Classic, New and a Variable Studio) but for one thing: the link under the empty Configurations panel's words stood at the panel's edge once it wrapped. Fixed with a test (169c34a447); dp30 on ymini2 ("DP30-DONE"): green, and red without the fix: LAND without asking.
     dp30 (04:44) found the last picture fault's cause in our gpui copy: the underline of centred text that wraps began at the box's left edge from the second line on; fixed in vendor/gpui-pre line.rs (d798847930). dp31 on ymini2
     (05:04) red: the last line's underline still ended by the first line's start; fixed too (238a99552a). dp32 on ymini2 (out/dp32.log, "DP32-DONE"): the variable studio whole, both studios' boxes, clippy, red without each. Green → land.
     Tell the lead then: the ruler has "Configure assembly features" beside the Part Studio's button, and allows a cut name less than one letter more room per side (a check loosened, with its own test).
  2. **psui-cfgvar** 33e6a01b3d, then **psui-drwrows** 504724760c (worktree psui-cfgvar), stacked on 1: both queue after the 05:00 cut, once 1 is in. Each with a test and its ticket ticked:
     ASM-CONFIG-BOX-GROWS; ASM-VARIABLE-INPUT-NO-DIALOG; VAR-RELATED-MARK-UNTIL-CLICK; DRW-PANEL-LEFT-HATCH-WELD; the drawing tickets of qa's 12-30 list; the assembly state's `configurations` and `variables`;
     Insert view's chooser opens with every studio closed (live hm1230-drw-firsta4).
     Green in full: app-core 162, ops 651 + 126, drawing-ui 322, assembly-ui 403 of 404 (cw12), part-studio-ui 1655 of 1660 (cw10, older tree). The reds: the assembly dialog's Esc test had no key bindings (the test's fault,
     fixed); the panel's buttons at 240 px (a real fault, fixed in 1); four take_player tests whose recordings weren't on the Mac. cw14 and cw15 (03:01, tree of 3): all green, assembly-ui in full, clippy clean.
     Twelve of live's recordings on spark: drw/dr4.log ("DR4-DONE") waits behind qa's build.
     Tell design at the landing: `ui::config_value_field` and `ui::put_back` are gone, their tests kept.
  3. **psui-varrename** bb6efe6596 (worktree psui-cfgvar), stacked on 2: VAR-RENAMED-UNDER-DRAFT. The open sketch or dialog, its fields and all its Undo steps take a variable's new name (the table's, a Variable Studio's, and
     the rename undone or redone); also the variable's own dialog. No step of its own. cw13: its four tests pass and fail without the fix, model-data and clippy clean, part-studio-ui 1659 of 1664 (the same five reds as in 2).
     Live with an open draft isn't recorded: compared with live2's take when it is there. Release line: "Renaming a variable while a sketch or feature is open also renames it there."
     **psui-oodconfig** 9d03e2a770 (same worktree), stacked on it, two commits: DRW-OUT-OF-DATE-CHANGE-CONFIGURATION (live's takes agree, a second change before the Update too: the other configuration as at the last Update; app and op) and
     DRW-EXPORT-OP-OUT-OF-DATE (`drawing_export` writes what the sheet shows). cw17 (03:46): both tests red without the fixes, green with them; drawing-ui 325 of 325 ran or ignored, ops 653 + 126 passed; drawing and model-data green in cw16. Clippy again at the landing.
     Release line: "Changing a view's configuration in an out-of-date drawing shows that configuration as it was at the last update, until Update."
     **psui-varmark** 61c19c3153 (same worktree), stacked on it: a variable's row in the feature list is marked only while the pointer is over its row of the table (live2's two takes). cw18b on ymini: its tests, again without the fix, part-studio-ui in full, clippy. (04:38: its tests pass, two are red without it; the rest runs)
     Release line: "A variable's row in the feature list is marked only while the pointer is over the variable in the table."
     New: DRW-CONFIG-VIEW-CENTRE, asked of live2; not to be built before its answer.
     spark drw5/dr5.log ("DR5-DONE"): that tree's build and ten takes, TAKE-CONFIGURED-PROPERTIES-NAMES' four among them.
     **psui-tableundo** 4dff4ac0bf (on main alone): DRW-CUSTOM-TABLE-EMPTY-AFTER-UNDO, a fault on main found by the next one's test: a drawing's custom table stayed empty after Undo of its deletion or of another
     configuration, until the drawing was opened again. Release line: "Undoing the deletion or the configuration change of a drawing's custom table brings its cells back."
     **psui-oodtable** bfe14e9e59 (worktree psui-handoff), on psui-varmark, with that fix under it: DRW-OUT-OF-DATE-TABLE-CONFIGURATION, a custom table's own Change configuration… as at the last Update (live2's
     hm1231-drw-ood-cfgtable t1; a second take is coming, live2 writes only if it differs), app and op. cw20 (04:22): both tests red without the fix; ops 654 + 126 passed; the app's red at its Undo step = the fault above.
     cw21 on ymini (out/cw21.log, "CW21-DONE"): both branches' tests, the undo one without its fix too, drawing-ui in full, clippy.
     Release line: "Changing a custom table's configuration in an out-of-date drawing shows that configuration as it was at the last update, until Update."
     **psui-oodoption** a9969f757e (worktree psui-handoff), on psui-oodtable: DRW-OUT-OF-DATE-NEW-OPTION: Change configuration… in an out-of-date drawing lists the last Update's options (live2's hm1231-drw-ood-cfgnew, one take; the list
     after Update comes with the second), app and ops, views and custom tables. cw22 on ymini2 (out/cw22.log, "CW22-DONE").
     Release line: "Change configuration in an out-of-date drawing lists the options as they were at the last update."
     **psui-sortref** dca5fbe684 (worktree psui-handoff), on psui-oodoption: Sort by reference lists the references as Sort by sheet does, with numbered sheet rows, a row per configuration (live2's hm1228-drw-roworder t2). Test script cw23 ready
     (ymini2, src dir `pan`, so after DP32-DONE). Release line: "Sort by reference in a drawing's Sheets panel lists the references in the same order as Sort by sheet, with numbered sheets."
     **NEW-DEFAULT-HOLE-CALLOUT-STACK** read 12-31 (light and dark alike), ticked in **psui-callfont** ba1d86ba8a (worktree psui-cfgvar, on main alone): the pictures showed DRW-CALLOUT-FONT-AND-ARROW, a line with a ⌀ in thin strokes and the arrowhead off the leader;
     both as live's DXF (q-callout/callout-40-175.dxf) now, on screen, in PDF, SVG and exploded files. cw24 on ymini (out/cw24.log, "CW24-DONE"; its sender waits for cw18b). The ops e2e run follows. ⌴ ⌵ ↧ stay thin: live's weight unknown.
     Release lines: "Hole callouts, notes and tables with a Ø are drawn in one font." + "A hole callout's arrowhead lies along its leader."
     **psui-oodland** 0f6193bd9c: psui-oodconfig's two commits alone on main (lead 12-31: land now, not behind the panels); in its check since 04:28. After it lands: rebase the stack, psui-oodconfig falls out.
  4. psui-dockquit 6f91ba275b (.github only): the Dock's Quit in the release check; tell qa of the input `dock_quit`.
  5. psui-fskeep 60dba99862: V3's run without the speed-ups ended 23:43 with SIGTERM after 527 s, most likely by vibe2's earlyoom (worked out from the numbers; its log is not readable for us). By default it ends the process it scores worst when less than 10 % of the memory (3 GB of 30, no swap) is
     free; 6.6 GB were free right after our process of 4.3 GB was gone, so 2.2 GB before; the land queue and other builds had started after our wait for 16 GB. If so, no fault of the CLI. (The stop at 11:16 left no such numbers; the same cause fits it.) To be run again
     when vibe2 has nothing else for 20 minutes per step: after qa's release checks and look's and bool's gates (then also gog2 "before 1"). Lands only after bool's OK.
- **Lead's list of 12-31 ~01:10:** ASM-CONFIG-BOX-GROWS is coded in 2 (80 px, scrolls, splitter, the same box in both studios); ARROW-REDO-AFTER-EARLY-UNDO done in 0.4.123, DRW-OUT-OF-DATE-OTHER-TAB done, HOVER-TEST-EARLY-ANSWER done:
  ticked. VAR-RENAMED-UNDER-DRAFT coded in 3. All four of the ~01:49 list are done or coded; what is still open waits for a machine or a take. Replace… and Change configuration… on an out-of-date drawing: both answered by live2 with two takes each; Replace… was right, Change configuration… is fixed in psui-oodconfig. Not recorded: a second Change configuration… before the Update; an option added after the last Update, the same menu on a cut list or custom table. The other open ones wait for a replay on spark, a take of live2 or a landing of 1, 2 or 4.
- Several landings go one after the other with land-chain.sh.
- **Replayed on spark (a4):** mistake-asm-fastened-same-instance and mistake-asm-spline-mate-same-part match: ASM-NEW-MATE-TOOLTIP closed. hm1230-measps t1: no fault. hm1226-lock-deleted: no fault; the locked subassembly
  didn't move because the click before (`sketch_point`, live's pixel 1300,800, Part 1's face) misses in ours, and live moves what is selected with a drag from empty space, as ours does. a2 and a3 (12 takes) still wait there.
- Worktrees: psui-varuser, -cfgvar, -handoff. The others are branches (parked/<branch>).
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
- **Also open at live2:** hm1228-asm-linkedsub-rows, -draw, -used; hm1231-drw-ood-othertab; drw-inversion2;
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
