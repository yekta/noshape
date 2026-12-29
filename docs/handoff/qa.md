# QA handoff (agent qa; current state only, updated 2026-12-29 03:16)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## START HERE, NEWEST (12-29 03:16)

- **Two separate faults with a feature's arrow. No GO or No-GO yet: the lead decides from the table of waits (below).** Apps: /root/tmp/qa/green3f023043 (newest code; 658adab1 adds docs only) and app-v0.4.120.
  1. **The tick right after letting go loses the arrow's change** (ARROW-LAST-VALUE-LOST-ON-NEXT-FEATURE): custom features and BUILT-IN ones. Tick 0.11 to 0.13 s after letting go, feature edited: Helix height, partial Fillet offset, Draft's flip arrow, both Face blend flips LOST in 2 of 2 on 3f023043, Draft angle 1 of 2; v0.4.120 so far 1 run: the same but Helix kept. After 8 s all saved right (Mutual trim not clean: its two arrows were read the wrong way round, `wait` and `once1` don't count for it). Extrude never loses (12 of 12 edits, reach*.py).
  2. **An EDITED custom feature saves an older arrow value even 25 s later**: dialog 30.3, saved "20 mm", preview stays at 20 (arrowreal.py's edit control, every time, 524fdf32, 3f023043, v0.4.120, also with a fast function). reach3.py: 1 of 4, v0.4.120 showed 30.2 and saved 26.3. With 0.3 s of rest before letting go 6 of 6 right. psui has the files (/root/qa-scratch/for-psui) and steps since 03:00 and is on it.
- **Running by itself:** unit qa-five (v0.4.120 three times, stops after five-v3 and five-vwait), then unit qa-five2 (bin/fiveruns2.sh): both apps side by side, 3 times each, tick after 0.3, 0.6 and 1 s and Enter at once (Helix, Fillet) -> compat/v122/five-<g|v><wait>-<n>.txt; then the arrow turns 2 to 5 -> compat/v122/arrow-real.txt (stops at a loss, alert "ARROW LOST").
  **Table: `python3 /root/qa-scratch/bin/fivetab.py`** (the numbers in [] are the real seconds from letting go to the press). Names: once1-3 = 3f023043, v1-3 = v0.4.120, tick at once.
- **The lead's rule for 0.4.122:** v0.4.120 loses the same after the same waits AND the tick after 0.6 s saves everything = no hold, known limit in the release notes, fix in 0.4.123. 3f023043 loses what v0.4.120 keeps after the same wait = hold. Lost at 0.6 s or later in either version = hold. Mutual trim: "not compared" if it isn't clean once more. **Send the lead the table (feature, wait, version, lost of runs), then go on with the arrow turns.**
- **Arrow turns (new feature or typed size lost?):** 887c98f8 loses in 3 of 4 cases, new and edited (control of the check). Turn 1 of 5: 3f023043 and v0.4.120 8 of 8 kept each. The new feature's control is ok. In edited runs the arrow's own value doesn't count (fault 2), the typed size does if the control keeps it. A lost feature or size on 3f023043 = tell lead and psui at once.
- **Tickets to file or change (psui, 0.4.123), nothing filed yet:** (a) the saved value, P1, "custom features, sometimes", with the numbers above; shared cause with (b) only as a guess; (b) stale preview, P1: the FIRST new custom feature keeps its default 25 mm shape, 30 s long, also with a function that loops once (feature "qa Slider", source in arrow122.py), a second typed value doesn't correct it, the app is idle meanwhile, saved result right; v0.4.120 the same; (c) ARROW-LAST-VALUE: add the built-in features and the table; what a new and what an edited feature keeps.
- Slow sketch: settled (v0.4.120 3 of 3 wrong, 524fdf32 3 of 3 right), ticket is ticked.
- **On 3f023043/658adab1:** lookpick ok but on a shared display (lands122's and at0230's runs both used :171 from 02:30 to 02:39: fields, lookpick and switch from then don't count); unit qa-redo171 repeats fields and lookpick on 658adab1 after run122; if lookpick is ok there, tick LOOK-PICK-NOT-RECORDED. Look at: fields light-560 "3 faults" (same time, probably the shared display); editlate t1 now differs at step 114, the tooltip of Extrude (3 of 3; before it passed 153): design's toolbar change? run122.sh's arrow part now calls arrowreal.py.
- hm1220-edgepick-use-iso t1 s82: 524fdf32 misses in unit qa-tryedge2; v0.4.120 and 9ecc0d7b wait there for load under 16 -> compat/v122/edge-try.txt; new since v0.4.120 = tell lead and psui at once, old = ticket.
- SLOT-CLOSED-PATH-STAYS: a closed path without its own sizes moves in live when the width is typed; no miss until hm1229-sk-closedstay has played.
- Next by themselves: qa-at0230 until 07:00, qa-whole at 05:15 (send the lead each ticket pid). The alert waiter (bin/nextalert.sh) runs again after each firing.
- **0.4.122 is on HOLD until 0057 is on main** (SWEEP-CORNER-TRIM-CRASH: the user's clip crashes at some widths; bool's gate ends 03:00 to 04:00 UTC). bb92f17a landed as 9ecc0d7b. A clean clip run without 0057 doesn't count: the memory damage can stay silent. Verdict about 2 h after the first green with 0057, with the list of what wasn't played and the known differences.
- **Everything is in /root/qa-scratch/compat/checks-0.4.122.md.** items-0.4.122.txt says which commit starts which check; marks122.sh knows design's changes by their code if they land under another subject. On each green by themselves: unit qa-lands122 (from its next restart qa-lands122b) until 02:20, timer qa-at0230 (full run, then each new change until 07:00). Results: compat/v122/lands.log, compat/r122-<sha>/summary.txt.
- **Ready for what still lands:** 0057: clip57 (14 widths, twice, then one width under valgrind). core's Offset: offset, fold (saved by v0.4.120), clover at 5 and 2 mm; tell core and the lead the clover's result. design: toolbar, lookpick (then tick LOOK-PICK-NOT-RECORDED), switch, measure, fields, boxes (small buttons, table lines). look's icon edges: unit qa-iconedge until 04:00. psui: psuirecs.
- **Slots are settled for 0.4.122:** new ones right 17 of 17, the user's own right, those drawn in v0.4.120 right 17 of 17; some changed there stay askew, not worse than v0.4.120 (SLOT-SAVED-ASKEW-BY-A-NEW-RADIUS, P2). slotold therefore ends "26 ok, 8 wrong". Documents: /root/keep/qa/slots120-1229. A closed slot's moving path: SKETCH-SLOT-CLOSED-PATH-MOVES, P2.
- **Memory:** command-line checks here only in a scope of 4 GB without swap, one at a time; apps 9 GB, one at a time, load under 16.

## Before that (12-28 22:12; wins over everything below)
**1. v0.4.121 is out (21:51:26) and passed install and update on all three systems** (told the lead 21:55: update card's Restart 0.4.120 -> 0.4.121, document, part and drawing the same). All three films (from 0.4.118, from 0.4.120, 0.4.121 itself) passed on 3 of 3 systems (22:11). Left, write to the lead only if something is wrong: qa-mac121 (the real Mac mini, waits in ymini2's slot) -> compat/rel-0.4.121-mac.log; the released command line at the end of rel-0.4.121-install.log (unit qa-relnext).
- Verdict 0.4.121, NOT PLAYED: PICK's 4 long ones until ticket j (unit qa-spark121j, 3699982 -> spark-j.txt), 49 SKASM-AROUND-MATE, most of DESIGN-DIALOGS, 19 of RELATED-DRAG, SKETCH's 20 second recordings: from 02:30 on 0.4.122's main.
**2. 0.4.122: verdict to the lead by 04:30 UTC (cut 05:00); earlier only what stops the release.** Rows and results: compat/checks-0.4.122.md. Passed on greens: core's sweep, Replicate numbers, the view behind the toolbar, the update helper on Linux, flat icons by script.
- By themselves: qa-lands122 (until 02:20: each new green gets the checks of the changes it brings, compat/v122/lands.log), then point 5. qa-iconlook (after look's four-icon fix is on a green: pictures at 200 %, light and dark, compat/v122/iconlook-*/): look at the icons, tell look what is cut off or blurred.
- hm1224-ses-editlate: psui plays it five times on spark (psui-scratch/dk/app.log, APP-DONE; branch psui-dimkeep 3289f1d3d0); read it, write it into the checks. No plays of our own.
- Slot: the 44 names are compat/v122/slot44.names (the same as skasm's recs.names on spark); skasm queues them. Sketch Offset (core): offall.sh `<cli> <folder>`; v0.4.120: 55 ok, 16 wrong, 1 refused of 72.
- qa-early122 plays six recordings with new start documents on 104d4734 -> compat/r122-104d4734/early.txt. drw-massnone and -masssub t1 only miss by the assembly's name (TAKE-MASS-ASM-NAME, live2); t2 plays with the name rule put right in my copy. To come there: rigid-more t1/t2, massnone t2, masssub t2.
- The lead's icon order: look once in the running app when 18c5ef7c is on a green. The alert waiter (bin/nextalert.sh) is running; start it again after each firing.
**3. A rule since 22:07:** I deleted /dev/null here by a literal `rm` in a longer command (back within 15 s, told the lead). A delete stands on its own line, names one path under a scratch folder of mine, never one from a variable or an option; a script that writes to an `--out` or log path refuses anything outside my scratch folder.
**4. New against Classic:** the app is still queued on spark (pid 3220539). Unit qa-appwait waits for it and starts qa-whole (12 tickets, light) if that is before 00:20 UTC; else it only alerts, and from 05:15: `systemd-run --unit=qa-whole -E HOME=/root -E PATH=$PATH /bin/bash /root/qa-scratch/bin/wholespark.sh main7200a8fe 12 light`. Send the lead the first pid and each later one. Sorting differences: newlook/whole/plan.md.
- To play again on an app from 956de9be or later: compat/v122/again.names (in the 02:30 run's group NAMED).
**5. 0.4.122's checks start by themselves at 02:30 UTC** (timer qa-at0230 -> bin/at0230.sh, log compat/v122/at0230.log): run122.sh here (clip sweep, icons, look pick, switch rows, Measure, toolbar, view behind it, slots), each check only if its change is in the green main (compat/items-0.4.122.txt, by commit subject: look at NOT IN IT, a subject may have changed), again on later greens until 04:50; recs122.sh on vibe2 (compat/takes-0.4.122.list from bin/list122.py, against v0.4.121, 3 apps, tickets of 40 min), slots, shells and fillets first. Rows by hand: compat/checks-0.4.122.md. Tried end to end with one check on v0.4.120.
- The lead wants there, after slots, shells and fillets: the mates recordings, DESIGN-DIALOGS, the rest of RELATED-DRAG, SKETCH's 20 second recordings. DECISIONS: LOOK-PICK-NOT-RECORDED is ticked when lookpick122.py passes on a build with design's change (not on main at 18:24).
**6. Rules that stay:** heavy private documents only on vibe2 in my own slot ticket, one at a time; one that needs more than about 4 GB waits while less than twice that is free (dji-goggles-integra-ref: 14 GB). Private Shells by hand the same way. Timing that looks slower at a high load: again in turns with RAYON_NUM_THREADS=1 (vibe2 ~/tmp/qa/turns/turnsn.py, ~/keep/qa/featat.py).
**7. Then, for 0.4.122:** drawing loop check, picture of sm-u-hm-long, FILLET-FAILS-SLOWER-2 times, Mac mini by fine mesh (vibe2 ~/tmp/qa/finemesh.py); `p1check.sh mainc5fc685e left-c9994a9c.list left` (unit qa-left); skasm's seven, the 18 and the never-played takes (bin/after-hat15.sh). tworefs/tworefsb: steps 90 and 105 don't count.
- hm1228-drw-masspart has no result: a live-only script picks its material. hm1227-asm-axes-swap2--t1 was cut off: in the 02:30 list.

## Still true from the morning (12-28)
- By hand for the verdict: private Shells (one has 2 edges fewer = a PASS, bool.md A), timing picks of compat/rows-0.4.121.list, core's saved picks (item 8 below), compat/pieces/expected.txt,
  the picture of sm-u-hm-long, install and update (`macinst.sh 0.4.121 0.4.118 0.4.120`, unit qa-mac121, when the lead says published; form: archive).
- run121.sh `<app> [groups] [lanes] [light|dark]` -> compat/v121/<app>-....txt, WORSE-TWICE first. Worktree qa-bisect must stay (CLI and app builds).
- qa-left after the verdict: close or keep MENU-ROW-MATE-MARK (by picture), DRW-SYMBOL-DRAG, TAKE-CFG29-TAB, SKETCH-ARC-PROFILE-DRAG, ASM-BALL-LIMITS-FLIP, PICKS-1223, DIALOG-FIELDS-1223.
- After psui's batch lands (group TK2): the 8 of hm1227-drw-calloutbare and hm1227-asm-insert-esc1/2/3. Part places: 0.01 mm / 0.01 deg at rest, 0.5 mm in a drag.
- Alerts: bin/nextalert.sh in the background, again after each firing. v0.4.120: GO on all three systems (08:25).

## RESUME HERE (2026-12-28 06:10 UTC)

**v0.4.120 is tagged at 898cbef825efd11605fb75b164379ee652d0b30a** (8a590b2d plus the release notes, nothing else); release.yml run 52235374450, publishes by itself around 08:30. GO sent 05:53. Verdict: /root/qa-scratch/compat/verdict-0.4.120-final.md; results and rulings: compat/verdict-0500-draft.md.
2. **Playing:** the 70 left-over recordings (group R) as unit qa-rest70 -> compat/v2-8a590b2d-on0500.txt; state: `python3 -I /root/qa-scratch/bin/v2groups.py`; bin/front.py on vibe2 puts names first in the running queue. A new worse one goes to the lead at once; report when all are done. bool goes first on vibe2's slot; nothing beside its timings.
   Then the 67 never played, then the 18 of pre0500b-again.ord on the held build (main4a5f765c). Judge against the held build on the same machine. Closer to live overall and live's end result: known difference with a ticket, no question.
3. **Install and update check:** v0.4.120 done. Next release: relnext.sh `<version> <sha>` as a unit before it publishes; after it, `systemd-run --unit=qa-mac<n> -E HOME=/root -E PATH=$PATH /bin/bash /root/qa-scratch/bin/macinst.sh <new> <old> <older>` (ymini2), its folder there deleted when GO. Never mac-smoke.sh.
   Evidence also: the version with its commit in the Documents footer, an old document opened, a part and a drawing drawn (the films don't show the first two).
5. **Misses:** all have rows now (TICKETS "qa 12-28: recordings that miss the same step in v0.4.120 and the build before it"; "first" = wrong result or a click that does something else). To do: replay ue470-split-front on vibe2 for the error's words (PATTERN-DIRECTION-FILLETED-EDGE).
   Play again when psui or live2 say theirs is on main: hm1227-asm-chgcfg-large (ee1dba6ee4), -slidersign-facing (if it still differs then, it's a real miss), hm1226-pocket-corner (new recordings; the old two don't count). Never count drag16-asm-revolute and ea167-drag-rim.
6. **ymini IS CLOSED UNTIL 17:40 UTC (user): no ssh, runs, copies, messages.** All Mac work on ymini2, public documents only.
8. **For v0.4.121:** compat/next-0.4.121.list, rows-0.4.121.list; core's fix of LETTERING-CUT-SLOWER: picks saved by v0.4.118 (face:2a08fd8de9ac) and by v0.4.120 (face:8ac62bf86729, face:800402f86079) must both find the round (bin/oldpick.py, oldpick2.py). FILLET-FAILS-SLOWER-2.
9. **Long recordings** (over about 250 states): bin/longrun.py + longgo.sh play them beside my own ticket, both builds at once, not cut at a ticket's end; LOADMAX sets the load limit. Only while the lead gives me the host.

**After the release:** list of hover and menu states only pictures show; clean-up done 12-28 06:09 (about 8 GB; cw119/mrsrc and keep/qa/newlook/src stay: hand-made takes, used per version), left: ~/keep/qa/{dlg119,ud119 except ring.py, ovr.py}; SPEED-ASM-OPEN; Move face hang (ymini 1798364550.45352); restart qa-v2-beside.
Core keeps both round113 folders. skasm's SPLIT-PIECE-NAME-COLOUR (bde015f377): fs/split-names-1227/t1.json on the release (rename and colour the pieces, save, reopen, undo; old documents keep theirs), then tick or reopen its ticket.

**Other notes**
4. **Real pointer:** vibe2 `~/keep/qa/xt/xtpass.sh <app under ~/keep/qa/apps>` as a user unit (5 min; rows, draw, toolslow against v0.4.118 and the held build; tried 22:56). Draft verdict compat/verdict-0500-draft.md.
7. **Install and update check:** qa-rel0119 is stopped. For the next release, once its tag is pushed: `systemd-run -q --unit qa-relnext -E HOME=/root -E PATH=$PATH /bin/bash
   /root/qa-scratch/bin/relnext.sh <version> <full sha>` (films from 0.4.117, 0.4.118 and fresh, 3 OSes; CLI to vibe2; ends RELNEXT-DONE). Not mac-smoke.sh.

**All timings: each version starts first equally often** (the first start is slower). **Both sides must be release builds from CI**: our own build on vibe2 is up to 40 % slower (12-29); the cut's Linux CLI is an artifact of the release run about 50 minutes after the tag.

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

## Before New becomes the default: the whole-app check (plan, 12-28 07:46; replaces 12-27's)
Starts when design's pieces, switch and even are on main and that green is built. New and Classic are the same build, so only the look differs. Scripts and lists:
/root/qa-scratch/newlook/whole. Hours marked * are worked out from 572 earlier plays; the trial (36 recordings, unit qa-wholetrial, trial-results.txt) replaces them.

**What counts as a difference**
1. *Behaviour.* The same recording gives another state in New than in Classic: what is picked or lit, a dialog's fields, values, texts and errors, the feature list, undo, messages, sizes, part places, or a step that
   can't be done. Counted when it comes twice in both looks. Not counted: a place on the screen, and what follows only from another size (another row under a resting pointer): each such case is read, never waved through by rule.
2. *Something missing.* A control, menu item, tooltip, key or state (hover, pressed, picked, disabled, error, in focus) that Classic shows and New doesn't.
3. *Something broken to look at, light and dark.* Cut or overlapping text or icons, anything outside its window, text or icons that can't be read, a dead gap, a click area that isn't where it is drawn.
4. *Slower* by 20 % and 0.1 s, in turns, by processor time.
5. *Classic changed*: any pixel against the last release that isn't explained.
Not a difference: colours, sizes, rounding, icons, shadows, spacing, the light in the 3D view (docs/DESIGN.md). A fault Classic has too is an ordinary ticket and doesn't hold New.

**Which recordings.** All 11,206 once would be about 330 hours* of app time per look. Read by script, they show 10,061 different things (dialog fields and their states, buttons, menu items, keys, messages, kinds of
picks per dialog); **2,326 recordings show every one of them, and every key pressed in each kind of tab** (cover.list; 37 hours*). They are ordered by new things per second: the first 1,204 show 80 % in a quarter of the time, so faults come early.
Each is played in New light against live's recording; a match is done, only the others are played in Classic too (whole.py; twice each before it counts).

| Part | What | Looks | Host, time |
|---|---|---|---|
| A. Behaviour | cover.list | New light; Classic where New is off live | vibe2 6 apps + spark 5 apps: about 5 h* side by side (vibe2 alone 9 h, spark alone 11 h), tickets of 35 min |
| B. Dark | the first 476 (80 % of what three or more recordings show) | New dark, as A | vibe2 or spark, 1 h* |
| C. Pictures | one picture of each of the 393 dialog titles and 56 panels, at the step that first shows it, plus the 168 Classic takes' screens; sheets read by eye, cut text and edges by script | New light, New dark | made during A and B; reading 3 h |
| D. Small window | newlook's 75 | New light, New dark, Classic; 1280x800 | vibe2, 25 min |
| E. Screens no recording opens | 5 of 627 menu items (Reject and Discard of a release, Mark all as read, Install command line tool, Connect to coding agents; gaps.py lists 24, but the other 19 are keys that recordings do press, or internal names), first start, update and recovery messages, company settings; design's 31 scenes nx32 count for theirs | New light, New dark, Classic | write the takes 1 h, vibe2 30 min |
| F. The switch | New, Classic and back with a part, an assembly, a drawing, an open dialog, an open menu; restart; an old settings file; a broken theme file; as the system | all | vibe2, 20 min |
| G. Classic unchanged | the 168 takes to the pixel against the last release (lookv4.sh) | Classic light, dark | vibe2, 3 h (6 parts of 30 min) |
| H. Speed | opening, orbit, hover, a dialog's first frame, 3 turns | New light, Classic | ymini2, 40 min, alone (design's audlook.sh counts if it covers these) |
| I. macOS and Windows | a part, an assembly, a drawing, Documents, Preferences, every title bar menu; install and update: who had Classic gets what the lead decides | New light, New dark | ymini 30 min, GitHub's Windows 30 min |

**Order:** A, F and D first (behaviour), B and G as slots allow, C while they run, E, then H and I. With vibe2 and spark both free: one night, about 8 hours of slots side by side; with vibe2 alone about 15.
A fault goes to its owner the same hour with the recording's name; after a fix its recordings, the ones that touch the same dialog (scan.json) and G run again.
**It passes when** nothing in 1 to 5 is left open at P0 to P2 and every recording is played or named "not measured". P3s are named in the verdict.
**Needed from the lead:** spark for that night; what an update does with people who have Classic.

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

