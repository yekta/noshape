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

## NOW (12-31 15:20 UTC; older history: git log of this file)
- **On main today:** psui-dragundo 4a4f9b6b19 (then qa replays hm1228-sk-ofsdragsrc), psui-var4 bdfe7eda4e (replay hm1220-edgepick-use13-tilt), psui-edgerow 861cb4700f, psui-var3 0ef9b5fe7a (qa: hm1229-var-insketch,
  -cancel; replay hm1229-var-infield). All after 0.4.124's commit 88d3d1de71, so in 0.4.125.
- **Lead 12-30 08:38:** message the lead only for a decision, a blocker, pictures to check, or work that is finished and queued. Progress goes in here. At most 3 worktrees.
- **On main 12-31:** psui-oodland 5da6f578a1 (Change configuration… and `drawing_export` on an out-of-date drawing), for 0.4.126.
- **On main 12-31:** psui-bomroom ce8c2298 (11:53: wide tables of the right panels in New; the lead accepted its six pictures and New's 8 px) and psui-updclean 04571025 (12:06: UPDATE-DOWNLOADS-NEVER-REMOVED,
  UPDATE-WAITING-DOWNLOADED-AGAIN; qa may set `TIDY_FROM`). cw38 on ymini runs since 12:31, its update tests green, clippy and app tests to come.
- **Lead 12-31 11:45, in this order:** the invisible 1 px line with the ruler's look check, then Classic's narrow tables, then the stack.
  - **psui-ruler** queued 14:39 UTC as 3ed1cca4 (worktree psui-updclean): the 1 px line at the right panels' left, and the ruler's look check. "The panels at the right have the same room at both sides."
  - **psui-tablescroll** 162ab26f71 (on psui-ruler, worktree psui-cfgvar; parked): NARROW-TABLE-CELL-INTO-VIEW, `ui::WideTable` in both looks: Name stays, the rest scrolls, a selected cell comes into view as in live's three
    recordings. Its 15 small tests green on spark 12:49; then the must-fails for the Part Studio; cw40 and cw41 on ymini. "Tables wider than their panel at the right scroll sideways, with the name staying in place."
  - **psui-tablekeys** 72dc10f016 (on psui-tablescroll; parked, clippy green; cw40 green 17:01, tests also in cw41): TABLE-CELL-ARROWS-AND-TAB: `ui::CellKey`; Part Studio's variable and configuration tables, the assembly's Named positions. Its tests have not run yet and
    must be seen failing first. Open with live2: see the ticket.
- **The stack lands as THREE jobs (lead 12-31 15:13), in stack order, each one branch with its commits; the list below only holds the details:**
  1. **Tables and lists**, branch psui-listfocus b6534fd1a1: tablescroll (Classic's last columns, NARROW-TABLE-CELL-INTO-VIEW), tablekeys, varrename, varmark, oodtable, oodoption, sortref, listfocus. Goes when cw41 (ymini; cw40 green 17:01 UTC: assembly-ui 410 run or ignored, ui 85, variable-studio-ui 27) and cw42c (ymini2, green 16:13 UTC: Part Studio 1686 run or ignored, ops) are
     green and spark's ood/again.log is read. If only a later piece is held up, psui-tablescroll (or psui-tablekeys) goes ahead alone: nothing below it depends on the others.
  2. **Drawings, appearances, Replicate, own standard content**, branch psui-ownarea 76220c8be3: redface, emptyok, chooserpics2, viewcentre, tworows, heldtop, partnums, onestudio, facenumbers, parstart, cutold, bomexcl, setlib, replacetab, ownarea. Goes when
     dr6's replays are read; the pictures of My standard content go to the lead first.
  3. **Keys and Use**, branch psui-tagform 02a7b99e4f: keysround, stdedit, linkedkeys, usearea, cfgbox, stdonshape, tagform. Goes when krl (spark), cw43, cw43b and cw44 (ymini2) are green. If all is green at once, 2 and 3 go as one job.
  Not in the stack: psui-fskeep, psui-dockquit, psui-play2n.
- **cw42b (15:15, ymini2):** green; three deliberate breaks passed. Use's area before face: new test `use_on_the_lit_own_area_without_a_move_takes_the_face_there`. Use's edge behind a side face: the test now checks that the side's plane really is crossed well
  before the edge. Change configuration with nothing changed: an up-to-date drawing always records the state it was made from, so only the out-of-date tests can fail; cw43b breaks it against those. All three breaks run again in lkk.sh and cw43b.
- **Checks paused** since 15:13 until qa's crash app is built (lead); what was queued goes on.
- psui-cutold 879f4e9f68 (on psui-parstart, worktree psui-cfgvar; parked): a cut list's other configuration on an out-of-date drawing; cw34 green 11:11 (its test red without the fix; drawing-ui 336 passed; ops 125 + 655, the 3 reds only miss tests/ui-parity/files in the sparse copy). "A cut list whose configuration is changed on an out-of-date drawing shows the lengths of the last update." Live agrees (hm1231-drw-ood-cutlist3 t1, 09:21: Small 61 to Large before Update 65, Undo 61, Redo 65, opened again 65, Update 85). After cw34 on ymini2: cw35 (model-data, assembly, scene, app-core, assembly-ui), cw36 (part-studio-ui, app, clippy), the stack's tip in full.
- psui-bomexcl 4d0edff889 (on psui-cutold, worktree psui-cfgvar; parked): a part excluded from all BOMs or suppressed from this one no longer counts in the BOM's top row Mass (live hm1231-asm-bomexcl, -bomexcl2); its test, seen failing first, runs in cw35. "The BOM's top row no longer counts the mass of parts left out of the BOM."
- **psui-setlib** b64d64525d (parked; clippy green over the app and 13 crates 12:33): SETLIB-STANDARD-CONTENT (live hm1231-asm-mystd to mystd5, and the refused update): Set library > My standard content, op `documents_standard_library`, Insert's Custom tab.
  Now as live's mystd5: Insert waits for Generate preview, puts one instance at the Origin and selects it, the dialog starts again at the first content; "Edit standard content instance…" with Update. cw42 (ymini2, sent by itself after CW36-DONE) runs its test, four must-fails, assembly-ui and ops. Its standard content test was wrong (fixed in this sha): cw42 shows it red, cw42b proves it with its must-fails.
- **psui-replacetab** d05ba13498 (on psui-setlib; parked): DRW-REPLACE-OPENS-ON-PART-STUDIOS, TAKE-DRAWING-SCRIPT-CLICKS, and the replay reads a part's configured properties and the Mass override as live; runs in cw42b. "Replace… of a drawing view opens on the Part Studios."
- **psui-ownarea** 76220c8be3 (on psui-replacetab, worktree psui-varuser): SKETCH-USE-OWN-AREA (P2), test and two must-fails in cw42b; replay hm1220-edgepick-use13-tilt after it. Open question to live2 in REQUESTS 12-31. "Use no longer takes the sketch's own area in place of the model's edge under the pointer."
- **psui-keysround** 27674535e8 (on psui-ownarea): TABLE-CELL-KEYS-AS-LIVE; tests + seven must-fails (ksk.sh) run on spark at the tip (krl.sh: ksk, then lkk; log ~/agents/psui-varuser/src/krl.log, ends KRL-DONE).
- **psui-stdedit** 32118cc570 (on psui-keysround): own standard content is edited as live (Update shows, tick keeps, Escape takes back); docs/AGENT_API.md to be regenerated (lkk.sh does it on spark, copy it back); tests in cw43, cw43b (ymini2, after cw42c).
- **psui-linkedkeys** 2d23139a57 (on psui-stdedit): a Checkbox's configuration table and another document's variables take the keys; 84d4e501d2: a click on an assembly's configuration row only selects it. Tests in lkk.sh, cw43.
- **psui-sheetnames** a26e081a44 (on psui-tagform; clippy green 16:46, cw45.sh waits for cw44): sheet sizes stay English in every language, four menu texts as live (hm1231-drw-look-deja); live’s ISO sheet read, the same (-dejaiso).
- **psui-tagform** 02a7b99e4f (on psui-stdonshape; clippy green 16:21 UTC on eaeda0e3ca, and with the ✕ test on top (hm1231-asm-stdupd2 t2: ours right); no test yet; the tip also mends c46c393752's test, red on cw43 at 16:56: the dialog was opened with no keyboard on the assembly, now from the row's menu; its tip also reopens ASM-BALL-PULLED-UP: the direction of the lean is a real difference, no rule found, P3; cw44.sh on ymini2 after cw43b): Tag's empty fields red as live (TAG-FORM-BOTH-PARTS-RED). Goes with landing 3 if green in time.
- **psui-stdonshape** c46c393752 (clippy green 16:18 UTC with the checkbox table's Space and Enter, hm1231-ps-cfgkeys4, folded into psui-linkedkeys; cw43: its own test red by its set-up, mended on psui-tagform, so the two land together; cw44 repeats the must-fails): Edit standard content on Onshape's own components: Update applies and stays, the tick keeps it, Escape (its menu open too) takes it back (hm1231-asm-stdupd2); test onshapes_standard_content_is_updated_kept_and_taken_back, four must-fails in cw43.sh. The linked table's Tab leaves its last cell (hm1231-ps-varother3; folded into psui-linkedkeys).
- **psui-cfgbox** 6f04ac48b1 (one commit on psui-usearea; not run yet): an assembly's Checkbox configurations as live2's hm1231-asm-cfgkeys5; test the_cells_of_an_assemblys_checkbox_table and five acb must-fails in lkk.sh. Asked live2: Enter on the first Value cell, Space on the last.
- **psui-usearea** e2723c4f59 (on psui-linkedkeys; 15:00 UTC the whole stack moved onto 3ed1cca4, the player's run.py/test_compare.py conflict settled; the Mac runs use the old shas, same code): Use neither lights nor takes the sketch's own area (live2 hm1231-use-ownused, -owndrawn). Tests and two must-fails in lkk.sh. Asked live2 14:54: a rectangle drawn on a part's face.
  Open with live2: hole edges picked for Insert (nothing written for them until mystd9, a part with a mate connector), mystd7, mystd8 (no library; several documents, Length and Text). Owed: pictures light, dark, Classic (spark ood). "Insert's Standard content offers your own library."
- **Next, one stack, each parked as parked/<branch>; a sha and one release line to the lead per landing. In this order:**
  1. Landed 12-31 for 0.4.126: psui-dragpanels (main af815fd163), psui-tableundo (main 69c544ad). Lead told, both pictures owed: spark panelpics/ppw.log ("PPW-DONE"), panelpics/picsw/{light,dark}, narrow BOM; its ticket goes first in ~/lead/order1231.txt, below rec.sh.
  2. **psui-drwrows** landed 12-31 as 150dcbb071 (lead told). Its tickets are ticked. The rest of the stack (27 commits) stands on psui-bomroom dac31c9d25 since 11:16; its Mac runs use the same code. If bomroom's sha changes in landing: `git rebase --onto origin/main dac31c9d25 psui-setlib --update-refs`.
     the drawing tickets of qa's 12-30 list. Tell design: `ui::config_value_field` and `ui::put_back` are gone, their tests kept.
     Release lines: "An assembly's Configurations box keeps its height, scrolls and can be dragged taller; its number fields step with the arrow keys and the wheel." / "Insert view in a drawing opens with the drawing's own part
     already chosen." + "The Sheets panel lists a section or detail right after the view it comes from." + "After changing a drawing view's configuration, no view stays selected." + "Choosing another tool while Edit hatch is open on
     a section keeps the hatch's change." + "Adding a configuration variable or checkbox in an assembly opens its dialog with the cursor in Name." + "Insert view's list opens with every Part Studio folded."
  3. **psui-varrename** 2245b47f93 (cw13 green): VAR-RENAMED-UNDER-DRAFT; to be compared with live2's take first. "Renaming a variable while a sketch or feature is open also renames it there."
  4. **psui-varmark** fc718e1439 (cw18b green, 1664 of 1664): "A variable's row in the feature list is marked only while the pointer is over the variable in the table."
  6. **psui-oodtable** b6fdd9f57e: "Changing a custom table's configuration in an out-of-date drawing shows that configuration as it was at the last update, until Update."
  7. **psui-oodoption** a4dc37d113: "Change configuration in an out-of-date drawing lists the options as they were at the last update." cw22 (05:45): three tests red, all the tests' own fault or a late list, fixed, run again in cw23. An option added alone puts the drawing out of date too (live hm1231-drw-ood-cfgonly t1): new tests in both, not run yet.
  8. **psui-sortref** 0e30518e8a (replays: a take may click the Sheets panel's rows; chgcfg-large's start): "Sort by reference in a drawing's Sheets panel lists the references in the same order as Sort by sheet, with numbered sheets."
  9. **psui-listfocus** b6534fd1a1: "A value picked in a drawing's Change configuration keeps the keyboard in its list." + "Tab from the last field of a configuration variable's dialog no longer jumps to a field behind it."
     Also the replayer's Insert dialog: its fields, Tab and Generate by name (hm1228-asm-insert-cfgvar).
  10. **psui-redface** 52530d41aa (psui-stacktop is the same commit: the hole callout landed on its own; live2's hm1231-appred3 is in its test, run by cw25 after cw23; the commit before its last is UI-AUDIT-ROLLBACK-DRAG-MISSES: the speed audit's bar drags hit the bar, played by spark drw5/aud.sh at the end of dr6): APPEARANCE-OVER-COLOURED-FACE, from live2's four takes: "A coloured face picked together with others offers its own appearance too, and a new appearance starts
     from its colour." The new one's row, the red one's and one Undo have a test too (hm1231-appred2). live's Edit row opens the face's own appearance, as ours. Two faces with different appearances aren't recorded: ours offers Add alone.
  11. **psui-emptyok** ff3e6abe8b (on psui-stacktop, worktree psui-cfgvar; parked): DRW-CHANGE-CONFIG-EMPTY-OK-UNDO, live hm1231-drw-cfgsame, -cfgsame2: every ✓ is an Undo step, view, custom table, cut list, app and ops. cw27: its must-fails for table and ops passed without the fix (an up-to-date drawing differs anyway, by the state it was made from); both out-of-date tests and the ops test now take the same configuration twice, seen failing in cw30. Lands only after that. Release line: "✓ in a drawing's Change configuration is an Undo step even when nothing was changed."
  12. **psui-chooserpics2** 0309aa0e74 (on psui-emptyok, worktree psui-cfgvar; parked): DRW-CHOOSER-CONFIG-PICTURES, live hm1228-drw-choosercfg3 t1 = t2; replaces psui-chooserpics. In cw27 too. Release line: "A drawing's chooser shows pictures of the configuration picked in it."
  13. **psui-viewcentre** ab69d018c0 (on psui-chooserpics2, worktree psui-cfgvar; parked, not compiled yet): DRW-CONFIG-VIEW-CENTRE, live hm1231-drw-cen-fresh, -old, -reopen. Release line: "A Part Studio view stays centred where it was when its configuration changes for the first time." Not recorded: a view moved by hand before the change, one placed after another view's.
  14. **psui-tworows** d7998459c4 (on psui-viewcentre, worktree psui-cfgvar; parked, not compiled yet, runs in cw27): APPEARANCE-TWO-COLOURED-FACES, live hm1231-appred4. Edit rows in the order the appearances were made (appred5); a feature picked too: hm1231-appred6. Release line: "Two picked faces with different appearances offer to edit each of them."
     12-31 08:15: hm1231-appred6 (one take) read and coded in the same commit: a feature picked with the two faces gives the same rows, "Edit selection appearance…" each, then Add. Still to do: see that part of the test fail without its fix (cw30: `.into_iter().take(1)` on the rows); cw27 runs it green.
  15. **psui-heldtop** 8dc1ad1f27 (on psui-tworows, worktree psui-cfgvar; parked, not compiled on this stack, runs in cw27; psui-heldlook is replaced by it): DRW-HELD-DATUM-LOOK, DRW-EDGE-UNDER-POINTER-TAKES. Owed: a spark replay of hm1228-drw-heldlook t1, t2 (the angle's look too). Release line: "A datum stays highlighted while you drag it, and shows the edge it stands on under the pointer."
     **cw23** (07:14, ymini2) green for 6 to 10: each test fails without its fix; drawing-ui in full 328 passed, 2 ignored; Variable Studio 23 passed, 1 ignored; app ui_script 12; clippy 0. 11 to 13 run in cw27 (not started).
     spark drw5/dr6.log ("DR6-DONE"), after ppw: the same tree's build, `cargo check --tests` of four crates, 22 takes (takes6) and 12 (takes7: insert-cfgvar, chgcfg-large, appred, appred2, varmark, choosercfg).
  16. **psui-partnums** cd3d278e0e (on psui-heldtop, worktree psui-cfgvar; parked, green): ASM-REPLICATE-PART-NUMBERS. Lands only after live2's second takes of hm1228-rp517-partstwo and -partsx. "Replicate numbers the copies on each picked part together, and a part taken out keeps its numbers."
     12-31 07:58: dr6 now builds psui-partnums itself (src2 replaced before it started) and plays takes8 too (10 takes); the ood-drawing takes wait for their start document (REQUESTS 07:58). live2's partstwo t2 = t1; partsx t2 = t1 (08:00): its condition is met. On ymini, tests of psui-drwrows on the new main: cw28 (UI crates, clippy), cw29 (ops, app); green → land from worktree psui-varuser. Batch as planned: hm1228-drw-heldlook t1 t2, hm1231-fblend-side3 t1 (Side 2 "Face of Extrude 1", title red at 2 mm), hm1231-appred4 t1, -appred5 t1, hm1231-drw-cen-fresh, -old, -reopen. + hm1228-rp517-partstwo, -partsx (t1, then t2).
  17. **psui-onestudio** d7f996697e (on psui-partnums, parked; parked): DRW-CHOOSER-ONE-STUDIO-FOLDED. Its must-fail is red as wanted (cw34, 11:11); lands soon after psui-drwrows, which folds the only studio on a second opening. dr6 builds psui-partnums, so the cut list takes are replayed after it. "A drawing's list of parts opens with its Part Studio unfolded when there is only one."
  18. **psui-facenumbers** 861893199d (on psui-onestudio, parked; worktree psui-cfgvar): ASM-REPLICATE-FACE-NUMBERS (P3), now also "Match faces in features" (live hm1231-asm-replfeatflat-two, -x t1 = t2; replface-two, -x t1 = t2; -replface-far: the pick order). Live holds nothing any more; lands when green. Edge part runs in cw27, the feature part with must-fails, assembly and clippy in cw30 (ymini2, after cw27). "Replicate numbers the copies on each picked face or feature together, and one taken out keeps its numbers." cw30 (ymini2): green; the must-fail for features passed because the panel remembers earlier previews, so the test now also turns the order at once; again in cw35. Replays wait for the starts repl-edge / repl-axis (REQUESTS 10:31).
  - **callfont** LANDED f61ec3c46b (08:18, lead told). DRW-CALLOUT-FONT-AND-ARROW ticked 09:15 after reading spark's pictures at 200 %; ⌴ ⌵ ↧ stay thin: live's weight unknown. The narrow panel's pictures went to the lead 09:16.
     Pictures: spark hcs/hcs2.log ("HCS2-DONE"), after dr6.
  - ASM-PARALLEL-LIMIT-BESIDE-POINTER: the way back is fixed on `psui-parstart` c38eae01db (on top of facenumbers; cw30 10:27: 17 passed, four must-fail runs failed as wanted): a slide that stays inside the limits keeps the turn, else live solves from the drag's start pose (hm1231-asm-parway2 t1, t2; hm1228-asm-draglim-parallel, 126 of 129 poses within 5 mm). Release line: "A part dragged past the limits of a Parallel mate and back is where it started again." Left open: the turn at s126, s127 (about 10°) and parallel-limits2 s64, s73, s82. ASM-PANEL-SPLITTER-BESIDE-GUTTER is in 1.
  - Waiting for live2: DRAWING-SHEET-SIZE-PORTRAIT-ENGLISH (German words).
  - Every open ticket of mine that can be coded without a new take is coded (12-31 06:48).
  - psui-dockquit 6f91ba275b (.github only): the Dock's Quit in the release check; tell qa of the input `dock_quit`.
  - psui-fskeep 60dba99862: V3's run without the speed-ups ended 23:43 with SIGTERM after 527 s, most likely by vibe2's earlyoom (worked out from the numbers; its log is not readable for us). By default it ends the process it scores worst when less than 10 % of the memory (3 GB of 30, no swap) is
     free; 6.6 GB were free right after our process of 4.3 GB was gone, so 2.2 GB before; the land queue and other builds had started after our wait for 16 GB. If so, no fault of the CLI. (The stop at 11:16 left no such numbers; the same cause fits it.) To be run again
     when vibe2 has nothing else for 20 minutes per step: after qa's release checks and look's and bool's gates (then also gog2 "before 1"). Lands only after bool's OK.
- **Lead's list of 12-31 ~01:10:** ASM-CONFIG-BOX-GROWS is coded in psui-cfgvar (80 px, scrolls, splitter, the same box in both studios); ARROW-REDO-AFTER-EARLY-UNDO done in 0.4.123, DRW-OUT-OF-DATE-OTHER-TAB done, HOVER-TEST-EARLY-ANSWER done:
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
- hm1231-drw-roworder3 t1 (12-31 09:00): two configurations of one part have a row each, the later inserted on top, a new part on top at once, both sorts; ours is the same by reading. hm1231-appred7 t1: the Edit rows' order by the appearances' making, as ours. hm1231-drw-ood-cutlist2 t1 never reached its drawing: asked again (REQUESTS 09:0x). hm1230-drw-firsta4 t1 s337: the recording's own fault (live's A4 page ran past the window's bottom, so the player's click fell at y 208, not 150); x and scale are ours.
- ASM-INSERT-ESC-REDO: hm1228-asm-insert-redo t2 = t1, as landed; parked/psui-p3s deleted. Nothing coded waits for a second take any more.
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
