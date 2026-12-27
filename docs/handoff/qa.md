# QA handoff (agent qa; current state only, updated 2026-12-27 19:22)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (2026-12-27 14:10 UTC)

**State 19:22 UTC 12-27 (newest; wins over the blocks below): the candidate is 4a5f765cbc** (release/v0.4.119, CI 52155650131 since 18:54, nothing red) = 4972d97dd8 + cb27fd4e93 (row light) + the drawing's card. **Every check asked for is done and right; nothing speaks against GO. Not sent yet, HOLD still in TICKETS. Send by 20:10, without again3 if it isn't through (lead).** The lead's drawing test set: 271 of 271 on the Mac.
- **Done on 4a5f765cbc** (vibe2 ~/agents/qa-parity/cw119): rows with a real pointer (xt9 against xt2), drawing's card (xt11), toolbar, dialogs and lists, 26 steps (xt13; xt12 was the same run under too much load, don't use it), row-menu set 23 takes (mrow-main4a5f765c-1), Classic replays ver-filter-types, vs-cfg-value-unconfigure, drw-ref-update-linked-document, drw-sheet-ref-change-config (outn-x2, outn-x3): 0 differ; drawing loop (compat/4a5f765c-drawloop.txt) ok. Release takes 174 played, 0 worse twice (`bash bin/tk.sh`).
- Differences that are right, as live: nothing lights behind an open menu, Space closes it, a click beside it only closes it (the reference's row stays selected). One slip in looks, P3 design: the Release name field's border #aaa, was #ccc (1ae85a5b55).
- **Still playing on vibe2, the only open evidence:** edgetop t1 (cw119/long1/main4a5f765c-hm1226-edgetop.log, unit qa-long-4413) and dimown-radius t1 (long1/main4a5f765c-hm1224-dimown-radius.log, qa-long-4414), end by 19:46; asm-insert-rows-again3 t1 on both versions (4a5f765cbc: long2/main4a5f765c.log since 19:19:30; v0.4.118: long3/fa3c322697.log since 19:22:28, unit qa-long3-fa3c322697, because psui's test file opened in the long2 run: that one doesn't count; its extra last step, a 600 s wait, only raises the app's own limit). The first again3 plays (long1) stopped at that limit, 715 s, after step 50 in both: no difference. A miss counts only after a repeat against v0.4.118. Release take edgetop t2 (rel119v, playing since 18:57) may have had psui's file opened at about 19:02: play it again before a miss counts. Apps started by hand beside replays need their own USER.
- **To send the verdict:** read those logs; add them to compat/verdict-0.4.119.md (the rest is in it) with a GO line; fresh origin/main checkout, `python3 /root/qa-scratch/bin/tk119.py` (tried on a copy: ticks MENU-ROW-UNLIT, removes HOLD, files 3 P3 for the menus and the border, 2 ticked P1, 5 old take misses), commit "qa: …", land; then agent_status + message to the lead: played per group, nothing worse, not measured by name.
- **Groups played at 19:14:** 1: 17 of 18, 2: 41 of 55, 3: 53 of 63, 4: 16 of 19, 5: 11 of 69 (50 actions not played); tk.sh counts them.
- **Not checked for this release:** Classic dark (spark's cwpart.sh now names 4a5f765cbc; the app must be built there first: `bin/sparkapp.sh 4a5f765cbc main4a5f765c`, spark is free about 20:15; its light tickets end at once by themselves), question dialogs and Import at rounding 12, the timed check of all user documents, install and update from 0.4.117 and 0.4.118 (once the files exist).
- **Method, every release:** takes through run.py set NOSHAPE_UI_SCRIPT, which switches off three caches in part_studio/mod.rs (toolbar :5010, feature rows :6041, part rows :6174): one pass with a real pointer belongs in every check: vibe2 `bash ~/keep/qa/xt/xtrun.sh <new folder> <rows|draw|toolslow> <rows|draw> <app>:<display>…`, then xtcmp.py. toolslow has the longer waits: use it, not tools.
- compat/cut-pin, cut-first, stack-sha = 4a5f765cbc's full sha (old ones in *.4972); compat/cut-defer is gone.

**State 17:31 UTC 12-27 (wins over the 16:57 block): the candidate is 4972d97dd8** (4972d97dd898c91767d2aa8e4c67c1a72403a1ff, CI 52144037226, ends about 18:50) = bafa522759 + a5ef4a8f91 (hidden sketch thick) + bf79ae0461 (a part's outline goes out under its menu, as live). No further change is planned. compat/cut-pin, cut-first and stack-sha hold it; its app is vibe2 `~/keep/qa/apps/main4972d97d`. **The lead wants GO or HOLD by 18:45**, the takes per group, and HOLD out of TICKETS before the tag (cut-release.sh refuses while it's there).
- **The right-click fix passes** (light and dark, against v0.4.118). On 4972d97dd8: Part 1, Sketch 1 hidden and shown, Fillet 1, Extrude 1, Top, Origin; drawing loop ok. On bafa522759 (same assembly code): Plane 1's row, the Part Studio folder and mate connector, the assembly's Part 2, Origin, mate connector, Revolute 1, pattern, top row, Explode 1; V1 unlit as live. Second menus with one already open: not played; live fills the second row and lights nothing in the view (live2, one take).
- **Small new differences, allowed, P3 psui for 05:00:** MENU-ROW-ASM-FOLDER, MENU-ROW-MATE-MARK, MENU-ROW-PLANE-FILL (live2 reads the last two: hm1227-rowmenu-rev, -plane; and a fillet's row for FILLET-ROW-HALF-OUTLINE).
- **The bar for today (lead 17:30):** only a highlight while a menu is open and nothing acts differently: file it and go on. HOLD only for a wrong result, a click that does something else, a crash, lost data or something clearly slower.
- **Order now:** 1) unplayed actions of groups 1 to 4: no result yet for edgetop, strip-faceoff, dimown-radius (all queued on vibe2, dimown-radius--t2 also on spark); asm-insert-rows-again3--t2 timed out under load, its line was taken out of results.txt so the next ticket plays it again. menukeys-tools2--t1 compares nothing: its first step misses in both versions. 2) window takes: `cw119/mrow-mainbafa5227-3` (alert "window takes done"), read with `mrow-diff.py`; the 16 menu takes: vibe2 `takes-bafa5227-menu/out/results.txt`. 3) the step row: `cw119/mrow-main4972d97d-7` (unit qa-mrow6, clicks by position; first check that the menu opened, in v0.4.118 too). 4) the verdict: update compat/verdict-0.4.119.md, then `python3 /root/qa-scratch/bin/tk119.py` (ticks MENU-ROW-UNLIT, takes HOLD out, files the three P3), land, GO to the lead.
- **Counts:** `bin/tk.sh`, then `bin/unplayed.py`; 17:25: 164 of 256 played, 0 worse twice. An UNMEASURED line counts as played there: take it out by hand. **Reading the row pictures:** vibe2 `cd ~/agents/qa-parity/cw119; PYTHONPATH=$HOME/keep/qa/pylib python3 mrow-read.py|mrow-diff.py $PWD/<folder>`; grey rows only show in mrow-diff.py or by pixel.
- **Running:** qa-rel119v2 (vibe2 slot), qa-rel119w (2 lanes), qa-fix119 (window takes, menu takes), qa-mrow6, qa-sp119b (spark: my light 1 to 3, takes, dark 1 to 3). vibe2's load is 85 to 105 with the land queue; lanes start no take above 75. The lead watches qa-alerts and wakes me.
- **Clean up later:** vibe2 cw119/stale, mrow-*, apps mainbafa5227, main62216280, takes-9a3f2d5a-rel119v/results.bak1725, ~/tmp/qa/{qa-r*.py,qa-c.py,rows.png,qa-front.py}; here bin/{fix6221,fix4972,tk119}.sh/.py. Keep bin/mrow-diff.py and compat/mrow.

**State 16:57 UTC 12-27 (newer than the lines below): v0.4.119 is on HOLD for MENU-ROW-UNLIT (P1, psui; row in TICKETS "Release blockers").** New candidate **115fa7fe2a** (CI 52141081347 since 16:55) = 9a3f2d5a75 + psui's fix + a release note. It differs from **bafa522759** in one test file only, so **the build of bafa522759 counts for my checks: don't build again**. compat/cut-pin, cut-first and stack-sha hold bafa522759. What was played on 9a3f2d5a75 still counts. The lead expects to tag about 19:00, once CI and my check of the fix are green.
- **The fault:** in 9a3f2d5a75 a right-clicked row and what it lights in the view go dark as the menu opens; v0.4.118 and live keep both. Rows: default planes, Origin, parts, assembly instances, Origin and mates; a hidden sketch loses its lines. **Right as they are:** a version's row (V1) is unlit in live too; Fillet 1's menu must outline the whole rounded face, as live and 9a3f2d5a75 do (v0.4.118 only its left end); the row's eye goes while the menu is open; no other row lights under an open menu; after Escape all dark. BOM, variable table and Documents rows need no fix.
- **Running by itself on vibe2:** qa-appbafa builds app `mainbafa5227` (log compat/app-v2-mainbafa5227.log). Then **qa-fix119** (bin/fix119.sh bafa5227) plays three rounds with bin/mrow.sh, light and dark, against v0.4.118: `-1` (ps, asm, ver), `-2` (mc, asm2, ps2 plane, ps3 folder, asm3 pattern and top row, asm4 exploded view and step, asm5 folder), `-3` (the two window takes and four more), and beside them 16 menu takes (compat/menu119.ord, result compat/v2-menu119.txt). It writes "fix119 ... done" to /tmp/lead/qa-alerts.
- **Read it:** on vibe2 `cd ~/agents/qa-parity/cw119/mrow-mainbafa5227-1; PYTHONPATH=$HOME/keep/qa/pylib python3 ../mrow-read.py $PWD | grep light | grep -v " wait "` (also -2, -3). Columns: lit pixels in the list and orange ones in the view, v0.4.118 then candidate. At each `rclick` step the candidate must be lit like v0.4.118 (Fillet 1's view: about 388, not 21); at `hover` of another row no more than the menu's own row; at `Escape` 0. The list's count doesn't work in dark: compare those pictures. My takes: compat/mrow/*.json; no exploded view, pattern or folder row has been read on any build yet, so check first that those steps hit their row.
- **On 9a3f2d5a75** (mrow-main9a3f2d5a): it catches the fault in Part Studio and assemblies. V1 wasn't played there (wrong start document, corrected since).
- **Then tell the lead** whether the fix passes, and tick MENU-ROW-UNLIT and its HOLD line in TICKETS.
- **Takes at 16:53: 152 of 256 played, 0 worse** (109 match, 42 same or better, 1 once at load 39 and matched on repeat). State: `bash bin/tk.sh`, then `python3 bin/unplayed.py`. No recording played yet: asm-insert-rows-again3 | thinreach-rb, boxhist-n1, edgetop, strip-faceoff, menukeys-tools2 | dimown-radius, tie-perpon | mfoff-cham | 50 in group 5. Then second recordings of groups 1 to 4, then group 5.
- **Takes running:** vibe2 qa-rel119v (slot ticket to about 17:07) and qa-rel119w (2 apps beside); **qa-rel119v2** queues the next slot ticket for the rest when qa-rel119v ends. Spark: qa-sp119b has two more tickets for rel119s and alerts on WORSE-TWICE. A miss counts only once repeated on a calmer host.
- **Classic's whole window:** six tickets on spark (~/agents/qa-parity/cw119s, cwpart.sh light|dark 1..3, both versions played there; logs light1.log ... dark3.log), `light` placed next by the lead, `dark` behind the takes. qa-cw119b is stopped: don't start it, spark does it. From part l1 on vibe2 at 14:14: two real differences, both MENU-ROW-UNLIT; doc-help-menu-system-check and ver-compare-no-differences are clock and system text. Every picture with a right-clicked row differs on 9a3f2d5a75 for that cause.
- **After that, in this order:** question dialogs and Import at rounding 12; the timed check of all user documents (compat/cut-defer goes 17:05); install and update from 0.4.117 and 0.4.118 once the release files exist.
- **After the release, for the lead:** a list of hover and menu states that only pictures show. The replays compare focus, dialog, list, selection, features, parts, message and tooltip (KEYS in tools/ui-parity/run.py) and later sketch, assembly, camera and so on; a row's hover light, what is lit in the view and the pointer's shape are in none of them.
- **No waiter is armed** (the last call to start one was declined at 16:56): check /tmp/lead/qa-alerts on waking. `bash /root/qa-scratch/bin/wait5.sh <active units>`.
- Filed today: MENU-ROW-UNLIT, FILLET-ROW-HALF-OUTLINE (P2, 05:00). To file: sketch-split-at-crossing s11 misses again (SKETCH-SPLIT-PERPENDICULAR is ticked); lprof-lieneg t1 s63, text-end3 t1 s79, trim-b-top s37, moveface-arrow-endon2 s28 (the take).
- Clean up after the release, by full path: vibe2 ~/agents/qa-parity/cw119 (with mrow-*, mb, bom1, mrsrc), ~/agents/qa-parity/takes-bafa5227-menu; spark ~/agents/qa-parity/cw119s; bin/{fix119,sp119b}.sh. Keep bin/mrow.sh, bin/mrow-read.py and compat/mrow.

**The 17:00 cut (v0.4.119) against v0.4.118 (fa3c322697). Verdict to the lead by 16:30, GO or NO GO, naming 9a3f2d5a75 and what wasn't checked.**
- Release branch release/v0.4.119, final: **9a3f2d5a75** (CI run 52117966481). In the crates it differs from the tested **5aeafcf4bf** only in assembly-ui (three layout lines, a test) and the version; checked. compat/cut-pin, cut-first and stack-sha hold it.
- skasm's fix for renaming a split's first piece is NOT in: the notes' "Known faults" line about it stays. RELEASE_NOTES.md was the lead's draft word for word at 13:52 (the lead added a line on the time limit since).

**Done, all good** (paths under /root/qa-scratch)
- 253 saved documents 5aeafcf4bf: 0 Ok to Error, 0 ids, six colours as the documents' scripts set them; fold document Ok, nine split documents as accepted. The 19 that looked slower, in turns on ymini2: 0 slower (slow19/sum.txt).
- Goggles model on ymini: 176 of 176 Ok, 92 parts, 190 s against 241 s (first pair, enough for the verdict). v0.4.118 is also 176 Ok there with the same 92 parts: its errors on vibe2 are its time limit. The 3 mm fillet on core's goggles body: Error 9.7 s before, now Ok 65,913.09 mm3, valid, 2.2 s (gogm/fil.out).
- Fillet sample: 192 picks 0 differ; motor-mount-jack 10 of 10 not slower, closed; two goggles files level. Core's replay of 4,900 picks: none lost to the new code; crash957-after-del-sk4 (-4.9918, 0.5, 10.5842) Ok to Error is the known chance failure; 5 not measured, core plays them again.
- **Allowed by the lead:** c2-valve-config fillet on the face (-0.1422, 47.1775, 4.1817), Error in both, 0.92 to 2.33 s at 3 mm (since 9d29cdd10a; FILLET-FAILS-SLOWER-VALVE, fix due for 05:00). More picks like it that fail in both, up to about 3 s in all: note, no hold. A pick that worked and now fails, or a working pick over the bar: tell the lead at once.
- Insert check on 9a3f2d5a75: New light and dark show the placeholder and the typed text, the list filters, rows don't touch; Classic light and dark as v0.4.118 but for wrapped menu rows and the configuration in an instance's tooltip (e98adf6563, intended). Drawing loop check ok.
- 128 assembly and dialog takes on 0088dfd7fd: 126 played, 103 match, 0 worse, the rest as v0.4.118 (14 causes in TICKETS, f294363063).
- Shell picks c8b5b4e1: 0 worse of 1,664. Naming split pieces works.

**Running** (each writes "qa cut" lines to /tmp/lead/qa-alerts; re-arm `bash /root/qa-scratch/bin/wait5.sh <active units>` in the background on waking; none is armed now)
- qa-v2extra3: live's 23 Insert takes on the release app, vibe2 -> ins119/live.txt (15 played at 14:07, none worse). qa-ins119c: then cf137-cell-expression and cfg29-sml-variable-per-row -> ins119/two.txt.
- qa-priv119: private documents on 5aeafcf4bf against v0.4.118, vibe2's slot -> compat/twin-split-5aeafcf4-priv.txt.
- **qa-rel119v: 130 release takes on 9a3f2d5a75, vibe2** (compat/rel119v.ord: new119, then psui119) -> compat/v2-9a3f2d5a-rel119v.txt. **qa-sprel: spark**, tick119's rest on main5b68e16c, then compat/rel119.ord (p17, 111) on 5aeafcf4bf, no ticket after 15:45 -> compat/sp-5b68e16c-tick119.txt, sp-5aeafcf4-rel119.txt. spark's load is over 40, so its lanes stop: replay a miss from spark once on vibe2 or a Mac before it counts. If spark doesn't get through, give the rest to vibe2.
- qa-cw119 (light 1 in the slot, dark 1 and 2 beside it) and qa-cw119b (light 2, light 3, dark 3 after the takes): Classic's whole window -> compat/cw119-*.log. May end after 16:30. Expected differences: "Expected in Classic" in scores-1212.txt, wrapped menu rows, the instance tooltip.
- qa-gogm: second pair of the goggles model, then deletes the private copy on ymini (check: ~/noshape-host/agents/qa-cut/gogm gone). qa-occt: 3 mm rounds part 1, ymini 1798374537.89551 -> compat/round118-1-c8b5b4e1.txt. qa-shells2: 33 Shells in turns, ymini -> shells2/shells.sum.
- Reminders in qa-alerts: 14:43 (tell the lead at 14:45 which takes are left), 15:00.

**The verdict still needs:** the release takes on both machines (name every one not played or not measured), the private documents, the three-system tests (the lead sends the result), CI, the notes' lines read against the results (/root/lead-scratch/notes/v0.4.119.md). To name as not checked if so: rest of Classic's window, 3 mm rounds, slower Shells, question dialogs and Import at 12, install and update from 0.4.117 and 0.4.118 (after the release is built).
- Before 15:45: the timer qa-cut-1545 starts a check of cut-pin that may build on vibe2 from nothing (its target folder was deleted at 14:09 for the disk, 19 GB); clis/5aeafcf4 is the same CLI but for the version. Decide whether it should run.

**All timings: each version starts first equally often** (the first start is slower).

**Tickets:** tick FS-FOLD-AFTER-SPLIT-FAILS when 832eaaff87 is on main.

**05:00 cut:** look's ee388f11 (finer sketch curves): look times letting go of a dragged corner on a Mac from 15:15; check its result, within 20 % or 0.1 s. Core's FILLET-FAILS-SLOWER-VALVE.

**After the release:** qa-v2-beside again after 17:00 (bin/v2run.sh); Move face hang: the local script gave up at 13:35, ymini ticket 1798364550.45352 is still aside, fetch its result by hand; SPEED-ASM-OPEN timing on the Mac; delete vibe2 ~/agents/qa-bisect's target after the last CLI build; private copies here in gogtime/docs and core7/docs.

**What stops a release:** live and the last release agree on a take and the candidate doesn't, twice in a row. Use bin/uip2b.sh (uip2.sh counts "live defect" lines as unmeasured).

**After that**
1. The rest of mustA, new118, mustB and ue470 (126 takes), 40 minutes per ticket.
2. walkpriv again on vibe2 (`~/bin/slot bash ~/tmp/qa/walkpriv/run.sh`, ticket number to the lead): the candidate's five private documents.
3. Classic dark on the whole window: vibe2 classicwide/hostv4.py with THEMES=dark, SCREEN=2480x1200 (2900x1500 for the Documents pages).
4. Boundary surfaces (bin/patchwalk.sh); c2-housing-draft Shell in turns when ymini is quiet; part 4 of the picks (101); the 17 skipped Shell picks on v0.4.117, one at a time under 5 GB.
6. Every cut: bin/okerr-all.py, picks-all.py, matrix-all.py and the 3 mm rounds (bin/round113m.zsh, round1m.zsh) against several releases back.

**Keep until core says so:** the 3 mm rounds, ymini2 agents/qa-cut/round113, vibe2 ~/tmp/qa/round113 (copy in ~/keep/qa/round113). Ticket FILLET-LOST-SINCE-113 (P1, core): 8 rounds, all refused in 0.4.117 too.

**Open for the next cut (design):** NEW-LOOK-DARK-DIMENSION-BUTTON, NEW-LOOK-TALL-DIALOG-OVER-TABS, NEW-LOOK-CAMERA-MENU-CUT (P2; replay view-cube-iso picture 2 when it lands), NEW-LOOK-TWO-DEAD-GAPS, LOOK-SWITCH-ROW-HOVER-STAYS (P3).

**The Macs:** at most 2 lanes for Shell picks, each program stops itself at 5 GB; a pick stopped that way is not tried, never an error. /root/qa-scratch/mac2 holds the second Mac's name (`ymini2`). One ticket per Mac, 40 minutes at most.

**v0.4.117 is out since 17:03 and checked, all three systems fine** (all paths under /root/qa-scratch): the release's own checks and restarts green; fresh install, updates from v0.4.115 and v0.4.116, sketch and extrude in the installed app, saved and reopened: 9 of 9, films in compat/rel-0.4.117-evidence/films; Windows updates to it 139 of 139 (compat/win117-updates.txt); no feature Ok before and in error now, 195 documents; tooltips 432 to 483 ms; Fillet menu's corners parallel (rel117/fillet-0.4.117-light-200-crop.png). On waking: `date -u`, `tail -n +3417 /tmp/lead/qa-alerts | cut -c1-250`, keep one `bash bin/wait5.sh` waiting.

**The new look against Classic, how to read it**
Read what differs, play it again in Classic (look classic2) before it counts: load moves tooltips and drags. Then cut text, cut icons, menus leaving the window by picture. Heights: design's heights.py results, not measured again. Behaviour goes to psui, toolbars, dialogs and menus to design, pages, cube and sketch to look; the list to the lead when the pass is through. At 19:20 all 44 compared in light: 33 the same, one fault, NEW-LOOK-RAIL-MOVES-UNDER-POINTER (P1, design; three takes show it). The tooltip after a click on Part 1 is no fault: in both looks a click within 0.4 s of arriving leaves it to show, a later one takes it away for good (14 waits from 0 to 700 ms, both looks the same; meant so, `with_list_row_tooltip`). The other plays differ because sizes differ (another row under the resting pointer, a drag or a click by pixel path) or by one digit in a text. Hover sweeps (eee70cc0f9): NEW-LOOK-TWO-DEAD-GAPS (P3, design); NEW-LOOK-DARK-MENU-NO-HOVER is fixed and closed. Still to read: dark (r4) and 1280 x 800 (small).

**The 05:00 cut of 12-27 (v0.4.118), against v0.4.117** (each check's place and measured time: compat/cut0500-plan.txt)
| when (UTC) | what |
|---|---|
| 22:00 to 23:30 | most lands are queued by 22:00. Round 1 starts on the first green with them: build on spark and both Macs (16 min), then everything below; a fault goes to its owner at once, while a revert still fits |
| 00:15 to 01:00 | bool's Shell fix lands, or waits for the next cut |
| soon after 01:00 | the candidate. Round 2 on that commit: CI (63 min), documents, features, shapes (90 min), picks (50 min), seven knurls, and only the takes and Classic pictures that something landed since round 1 can touch. On main by 02:15 at the latest |
| 04:30 | verdict; whatever wasn't measured is named |
| after the release's build | install and update on Linux, macOS and Windows, below |

What it covers:
- **Ok to Error:** every feature of the 195 documents and of the 252 with times, v0.4.117 against the candidate (bin/okerr.py, bin/featspeed.sh); each one by name with its body checked. Slower only from 20 % and 0.1 s.
- **Against v0.4.117:** mustA 71 and mustB 83 takes, cut0500-new 24, the ten of base117 (their v0.4.117 result first), shapes of 257 documents, Shell, fillet and Move face picks, private documents (vibe2), Classic's 168 takes to the pixel except tooltips (`bin/lookv4.sh <sha>`; the restyled screens and the switch touch all of them).
- **New look and its switch, light and dark:** the 44 newlook takes against Classic by state (newlook/nl.py, diff.py), 13 of them at 1280 x 800; Preferences: switch New and Classic with a part, a drawing and an open menu, no restart, kept after a restart, Classic for a new user, v0.4.117's settings file still opens, a broken theme file gives a message; Fillet menu and a feature's right-click menu: the item under the pointer shows (NEW-LOOK-DARK-MENU-NO-HOVER), and a split button is filled as a whole while its menu is open, not only its arrow (design is fixing it).
- **What landed:** Dimension between parallel sides and pulled ends (d0d76143), psui's eleven (b00932c2), restyled screens (cd9c41bf), ue470 fillet (dcbed055), cube names (710aa3c0). Expected by 22:00 for round 1 (lead 19:15): look switch, split buttons filled as a whole, rail fix, cube pieces, look's pages, edgecoin, swallowed chamfer, BOM (rows, Suppress, Ctrl+Z), perhaps the one-sided fillet foot. bool's Shell fix (df3e6d2128) by 01:00 or not at all, then in round 2. A check for each is in the plan file.
- **Install and update, three systems:** fresh install; update inside the app from v0.4.116 and v0.4.117, filmed; version shown, a document saved in v0.4.117 opens, one part and one drawing drawn, a sketch and an extrude made and opened again; 150 Windows starts and about 130 Windows updates (branch parked/qa-win-starts).

Candidate script: bin/cand1225.sh (bin/lastrel.sh says 0.4.117 since the release); write a new compat/cut-pin for the candidate. First to give way if time runs short: mustB's takes that matched in v0.4.117 and that no land touches.

**Open questions**
- used22 (TAKE-USED-POINTS-STALE): live2 records both takes again, result in relay file live2-c153-0750.md. 24.89: close the row; still 20.09: don't compare the used lines' points from s54 (probe: s53).
- WINDOWS-APP-GONE-AFTER-UPDATE: 1 of 326, crashed or closed not known; log compat/win-lost/job.log, film compat/film-trial/up115-Windows.mp4 (keep both).

**After that, in this order**
1. `bash bin/cmpold116.sh deffe82bc7d957fe1602b6be3768e7d84f24bf88 mustA`: corner-cha, holecall-*, edgebox2, mfoff, mfslab on v0.4.116 (tell the lead its ticket).
2. docs/TESTS.md line for the short edge take once edgeshort's result is in (9092bc31 should miss, 0f18f2f7 passes); edgeshort was cancelled 18:46, queue it again after the cut. The rows of verify116b (suites/main1224/verify2.list, cancelled too) are played on the candidate instead.
3. Worktree qa-bisect stays until the 05:00 cut: the candidate's macOS CLI is built in it on ymini (old CLIs there are deleted, 12 to 8.7 GB); delete it after that here, on vibe2 and on ymini by name. Arm qa-nightly for 12-27; `systemd-run --unit qa-compat-loop … bin/compat-loop3.sh 0.4.117`; baseC again (`sparktakes.sh 7d4b8303 main479a8b79 baseC suites/main1224/baseC.list 1`, then first114.py); spark's loopall.sh and loopplay.sh from their -real.sh; delete branch parked/qa-update-film once its films are done (keep parked/qa-win-starts).

**Rules for takes:** two versions are scored with ONE runner (9291a4b336 reads an edge's middle differently). Every Mac script sources ~/noshape-host/qaenv.sh right after env.sh.

**How to read a take:** a miss counts against a version only if live and the last release agree and it doesn't. An empty result means "not measured". Arrow presses: once lit 40 of 40 or red; right after arriving at least 21 of 40. A new edge check goes into docs/TESTS.md once edgeshort's result is in (9092bc31 should miss, 0f18f2f7 passes).
Known, no hold: sectmid s30, boxout-ps s34, hm1223-edgemid2 t1's tooltip, Classic pictures 1 to 4 pixels off (`python3 bin/classicread.py <part> oldlook-<sha8>`), the exempt picks (store/exempt33.json).
Every script on the Mac needs a time limit: v0.4.116 never ends one move (cf-transform-pattern). ssh cut off by a timeout leaves the remote run going: look for it (`ps`, parent 1). In Bash calls never `rm` with a variable in the path. Take every time from `date -u`.

**Notes that still matter**
- Dark compares: a take's "theme": "dark" leaves the UI kit light; use "config_files": {"preferences.json": {"darkMode": true}} for both builds.
- A replay or slot run's time limit also counts the wait. A take that times out at load over 24 is not measured.
- A build of an old commit on the Mac never goes into agents/qa-bisect's folder from another tree (old file times leave stale code).
- Never source the Mac's env.sh just to look: it takes a ticket. Read ~/noshape-host/slotq and slot1.d/pid.
- spark: ~/bin/slot is for replays, suites, gates and timing; builds go through `cargo` outside it. No private documents.
- If ec116-reedit-swap's miss comes back, keep the run's dump. Looks-only differences aren't filed (docs/DESIGN.md).
- Kept data: vibe2 ~/keep/qa (picks, reopen, compat-v0443, clis, apps, pylib), second copies in /root/qa-scratch/keep-copy.

**Waiting for others, or when there is room**
- hooksnap s629 and s649 (skasm); KNURL-10X71-CP30-FAILS (bool: good v0.4.52, bad v0.4.53); live2's five re-recordings; psui's hovsk3 s354 and slot3 s193.
- The first green with 0a30895930: drop flow 3's rule from uflow-watch.sh. qa-uflow-watch again when vibe2 is calm.
- Assemblies missing in assemblies.log (vibe2 ~/qa-par/models), then the exchange suite, export score, qa-parity1222, SCORE rows.
- The roll (`bin/uip-run.sh <run dir> roll <list> roll`): the takes not run in suites/1208-0625-4c486a54/uip.log, then the oldest.

## Before New becomes the default: the whole-app check (plan, 12-27)
On one release commit; Classic is that commit's own old look, so only the look differs. Lists are in /root/qa-scratch. Every line is one ticket of at most 40 minutes;
its minutes are worked out from earlier runs (classicwide 56 takes twice in 15 to 30 min with 5 apps; nl.py 26 s a play; spark about 11,000 steps an hour with 6 apps).

| Part | Takes and screens | Looks, window | Host, tickets |
|---|---|---|---|
| A. Classic unchanged | Classic's 168 takes (suites/oldlook/order.a, .b: drawings 33, documents and versions 44, assemblies 16, the rest Part Studio, sketch, Feature Studio, Preferences), every pixel against the last release | Classic light, dark; whole window (2480x1200, Documents 2900x1500) | vibe2, 3 + 3 (30 min) |
| B. Same behaviour, every screen | the same 168 and newlook/*.list (75), state by state against Classic (nl.py, diff.py); also what to read in the pictures: cut text and icons, menus leaving the window, dead gaps, lines at a card's edge | New light, New dark, Classic | vibe2, 4 (30 min; nl.py has to play 4 apps side by side first) |
| C. Small window | the 75 of newlook | New light, New dark, Classic; 1280x800 | vibe2, 1 (25 min) |
| D. Everyday work | mustA (71: sketch, features, mates), mustB (83), p17 (111), by state against Classic | New light, Classic | spark, 4 + 3 + 2 (30 to 35 min) |
| E. Screens no take opens | first job: from the menu list (crates/ops/src/coverage.rs) and each ui crate's dialogs, the ones no picture shows, one new take each. To look at first: Variable Studio (one take), material library, company settings, update and recovery messages, first start, Import and question dialogs | New light, New dark, Classic; both window sizes | vibe2, 2 (30 min, worked out again when the list is there) |
| F. The switch | New, Classic and back with a part, an assembly, a drawing, an open dialog and an open menu; kept after a restart; an old settings file; a broken theme file; as the system | light, dark | vibe2, 1 (20 min) |
| G. Speed | opening, orbit, hover, a dialog's first frame, New against Classic in turns, 3 runs: 20 % and 0.1 s slower is a fault | New light, New dark, Classic | ymini2, 1 (40 min, alone) |
| H. macOS and Windows | one part, one assembly, one drawing, Documents, Preferences, all menus of the title bar; install and in-app update from the last release: who had Classic keeps it or gets New as the lead decides | New light, New dark | ymini 1 (30 min), GitHub Windows 1 (30 min) |

**It passes when:** A has 0 pixels unexplained; B, C, D and F have no state that differs from Classic, except those DECISIONS wants, each played again before it counts; nothing cut,
nothing outside the window; no open P0 to P2 of the new look (today NEW-LOOK-DARK-DIMENSION-BUTTON, -TALL-DIALOG-OVER-TABS, -CAMERA-MENU-CUT); G within the bound. The other tickets are named in the verdict.
**Order:** E's list first, then A and D side by side (two hosts), B, C, E, F, and G and H last. 26 tickets, about 7 hours on vibe2 and 5 on spark, side by side: one night with the slots free. A fault goes to its owner the same hour,
and after fixes only the parts they touch and A run again.

## Open rows to verify when their owner names a fix (rerun the takes, mark [x] with the commit)
- psui: PRESELECT-FILLS-FRAME-GROUPS (regression, ft63-preselect), ADDED-ARRAY-ITEM-SUMMARY-AND-FIELDS, ADDED-ARRAY-ITEM-FOCUS,
  FIELD-FOCUS-AND-TAB, CHECKBOX-CLICK-TAKES-FOCUS, UI-SCRIPT-UNLABELLED-DROPDOWN-AND-FLIP (29 takes), UI-SCRIPT-CHIP-X-AND-ARRAY-ITEM,
  CHIP-NAMES-SKETCH-AND-ORIGIN, VERTEX-PICKS-CONSTRAINED-SURFACE, FILLET-VARIABLE-AND-CONIC, EDIT-CURVE-POINT-OVERRIDE.
- core: ADDED-ARRAY-ITEM-EMPTY-QUERY-ERRORS, SPEED-CHAMFER-TANGENT-ARC (still ~15x live), BOUNDARY-SURFACE-MATCH-TANGENT,
  PROJECTED-CURVE-TARGETS, END-CAP-OFFSET-ERROR, BRIDGING-CURVE-VERTEX-TANGENT, LIVE-FAILS-OURS-OK FRAME TRIM AND DRAFT,
  ENCLOSE-ERRORS-AND-EDIT, CONSTRAINED-SURFACE-DEVIATION, TRIM-CURVE-EXTEND-EMPTY-RED (P1; core's 499a87d55a "Trim curve's Extend
  with nothing picked marks only Curves to adjust red" is on main: rerun the tc66 takes and mark it if they match).
- Every rerun's takes and per-take first differences: <suite>/uip.log; compare two runs with
  `python3 bin/uipdiff.py <old>/uip.log <new>/uip.log` (uip.log paths, not dirs).

## Rules that bite
- GO needs the FULL compat (all 67 ticket + authored docs and the private docs, OKERR vs the last release), never only the listed
  docs (lead 12-14 18:2x, after v0.4.99: a 6-doc fast GO missed a Shell Ok->Error). No full compat by the deadline = no GO: say what is missing.
- A killed ui-parity run leaves its Xvfb :<display>0-2 on vibex9 holding ~/qa-speed/qa-slot.lock (inherited fd): the next run
  waits forever on flock. After stopping a unit, `fuser` the lock on vibex9 and kill those exact Xvfb pids (09:1x: a 40-min stall).
- Before restarting any qa unit, read its run.log / output: a "waiting" rerun may already be running (08:29 I killed the
  107-115 rerun mid-part that way). Resume ui-parity runs with UIP_RESUME=1 on the same suite dir.
- Never rewrite a running bash script in place: write <name>.new, `mv -f` it over, `chmod +x`, then restart the unit (it keeps
  the old inode). Units: `systemctl reset-failed X; systemd-run -q --unit X -E HOME=/root -E PATH=$PATH /usr/bin/bash <script>`.
- Stopping a local unit leaves its remote ssh side running: check the host's ps and kill only those exact pids after reading
  their command line. Never kill a process tree from a computed pid; never pkill -f (pgrep -f matches my own shell).
- No glob deletes in shared dirs; delete by exact name. Never Read PNGs (compare by script). No foreground sleep, no land-status
  polling. Times from `date -u`.
- Triggers on a commit: match its subject, never a SHA (land.sh rebases, SHAs change). Old-commit builds need OCCT from that
  commit's own patches.
- Messages: ids only from /root/lead-scratch/roster.md; mcp__motile__agent_status first; skip agents compacting or > 200k
  context (reports to the lead always go). Reports to the lead short. Never ask the user; decisions go to the lead.
- Speed: release builds only; a gap is >= 100 ms AND >= 2x on a user action; P0 regression >= 20 % and >= 100 ms on a
  qatime A/B (>= 5 runs, one host). The compat loop's timings are advisory.
- Private documents (hat8, hat15, hat15b, dock, AppleWatchDock) only as mode-700 copies on vibe2/local: never in live Onshape,
  never on the Mac, never in the repo. Never print the Onshape credentials. No AI attribution. On the Mac: CLI and `open` only,
  write only inside ~/noshape-host.

## Hosts (12-22)
- vibe2 (via ~/bin/slot, land queue first): compat, baselines, ui-parity suites/replays, private docs. ymini/ymini2: A/B timings
  (tlock.py), bisect + macOS CLI builds, mac compat. vibex7/8/9 are gone. spark: replays, T2 (rules above).

## Expected userdocs differences (not regressions)
- dock B Govde 85/206/126 -> 83/200/122 since 61295b96f (Rib Round 1's tori one face each; accepted by the lead 11-20 15:0x;
  cut-verdict.sh skips exactly these two signatures).
- cut-verdict.sh (12-10, lead): any feature Ok in the LAST RELEASE (gh Latest, moves with each cut) and Error now, in ANY document
  (ticket, authored, user), is NO-GO naming the doc and feature, checked first. okerr.py compares compat/rel-<v>-status.jsonl
  (relstatus.sh <v>, once per release; cut-auto check starts it; needs ~/qa-rel/<v>/noshape-cli on vibe2) with
  compat/<sha>-status.jsonl (compat-check.sh via userdocs.py QA_STATUS). Missing statuses: falls back to the 0.4.89 diff lines, named.
  Since 12-23 the file-compat baseline is the last release too (bin/lastrel.sh). Baks *.bak-1210.

## Tools
- userdocs.py <cliA> <tagA> <cliB> <tagB> <doc>...: fresh 600 copies in ~/tmp/qa/ud-<pid>, per Part Studio feature status /
  message and parts (faces, edges, vertices, volume); prints SAME / DIFF. Uses store/sig.py + bin/nscli.py.
- Latency (/root/qa-scratch/lat/hat): mkscen.py <out> <doc> <face x,y,z> <feature> <field> <value> <rounds> <filter>;
  split.py <name> [tabs] (one round per file: the runner's 180 s cap); lat-priv.sh <doc name> <scenario prefix> <open rounds>
  (APP, XD, DOC env; NOSHAPE_FRAME_LOG + NOSHAPE_PERF=1); lat-open.py <dir>; ../lat-steps.py <scenario> <frames log>.
  quitv.sh <runs> <scenario> <app>... (XD, SD env) for crash loops; quit scenarios qa-asm-a / qa-tabs / qa-edit.
- One feature's own result: bin/feat-at.sh <doc> <feature> <cli>... (on a vibe host: later features suppressed on a copy, status, ms, parts).
- A/B: bin/ab-feat.py (2 CLIs), bin/abn-feat.py <runs> <cli,cli,..> (n CLIs; full paths, no ~), bin/ab-sum.py <jsonl> [live-regen.json].
  Since 11-17 10:50 both write "parts_same" (each CLI's final parts on a fresh copy, outside the timed runs; scp sig.py + nscli.py
  beside them, else None). parts_same False = the builds model different geometry: no regression claim from such an A/B.
- Speed: mac/opentime.py, mac/modeltime.py (vibex7 copies in ~/keep/qa), bin/nightly-sum.py, mac/live-regen.json.
- Live's times (live 11-17): bin/livetime.py reads <models>/<doc>/live.jsonl: the last "fresh-copy" line (median of 3
  fresh copies) else "open-sum" (no timing_kind); per_feature_ms by name or featureId, mapped to names. The nightly rebuilds
  mac/live-regen.json from it (its 84-doc set kept; .kinds beside it) and the SCORE row says "live: N of 84 fresh-copy";
  speed-gaps.py uses it too. live is re-timing the ~30 slowest documents, so live's totals move: the knife 408 -> 622 ms.
  livetime.asm_open(<doc dir>): live's "assembly-open-solved" (open_solved_ms, the assembly's tab clicked in the open
  document until the Instances (N) count is final; 5 of 24 at 14:20, e.g. corexy 6125 ms). Ours isn't timed yet: the
  assembly suite saves no documents (NOSHAPE_PARITY_SAVE is Part Studios only); decision asked of the lead 14:20. qa-w7-nightly restarted 11:29 to take it.

