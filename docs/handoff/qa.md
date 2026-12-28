# QA handoff (agent qa; current state only, updated 2026-12-28 04:08)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (2026-12-28 04:08 UTC)

**v0.4.120 = release/v0.4.120 at 8a590b2d4522c2e0793ade7e4fa32750fb9e4d06.** Verdict (GO/HOLD) to the lead **about 05:35**, when groups M, B2 and B3 below are finished; the lead tags up to 06:30.
**Its text is written, with gaps in [ ]: /root/qa-scratch/compat/verdict-0.4.120-final.md** (send it by message_agent; group R's state goes in as it is then). All results and rulings: compat/verdict-0500-draft.md. Nothing found holds.
1. **The verdict needs only vibe2's recordings:** 297 on 8a590b2d, six at once since 04:02:50, order in compat/on0500-prio4.list:
   M = 71 needed ones (sketch, drawing, feature list; 35 done at 04:06), B2 = part 2's 9 misses, B3 = part 3's 53, R = 72 others (mostly assemblies; not needed for the verdict, the lead tags only if none is worse).
   State at any time: `python3 -I /root/qa-scratch/bin/v2groups.py`. It also names those that need a look ("look at": worse or unmeasured; "fewer": called better by the first wrong step but with fewer right states). Results: compat/v2-8a590b2d-on0500.txt.
   Units: qa-vibe120c (tickets of 40 min, the 5th since 04:02:50, 6 in all), qa-vibe120d (up to 4 more after it), qa-v2groups (alert when a group is finished: "ALL FOR THE VERDICT FINISHED"). Lanes 5 and 6 start one only under load 16.
   vibe2 plays the candidate, a miss at once on the held build (main4a5f765c), a worse one again on the candidate, all on the same machine: never compare with spark's results (ARM).
2. **Rules for a miss:** candidate closer to live overall AND the end result is live's -> known difference with a ticket, no question. Worse twice with a wrong end result, or live agrees with the old version there -> the lead at once with recording and step. An Ok that turns into an Error or a lost part holds.
3. **Known differences:** hm1227-ptvert4--t2 (SKETCH-DROP-LEVEL-REST-TIME); hm1227-drw-calloutbare, both plays (DRW-CALLOUT-BARE-DRAG-TEXT). Allowed exceptions, expected differences and what passed: in the verdict text. The LAST exception is given: anything further over the time limit holds.
4. **Group b:** part 1: 45 of 52 match, 7 as the held build (03:44). Part 2: 44 of 53 match, its 9 misses are B2. Part 3 never ran on spark. **spark is off (UPS work) and out of this release;** its tickets, takes120c and takes120e are over (takes120e.sh and tmp-b3/b3start.sh are never to be started).
5. **Not measured, to be named:** the 67 never-played recordings, the 18 of pre0500b on the held build, group R's open ones, install and update (after the tag), hat15 against 0.4.43.
6. **compat/cut-defer exists** so that the 04:50 timer gives no verdict: REMOVE it after the verdict, before 15:45. The lead has the land queue and bool's gate on hold until the verdict: say when it is in.
7. **ymini IS CLOSED UNTIL 17:40 UTC (user): no ssh, runs, copies, messages.** All Mac work on ymini2, public documents only. featspeed.sh, abmac.sh, walks.sh end NOT MEASURED before 17:40.
8. **After the tag:** install and update check, `systemd-run -q --unit qa-relnext -E HOME=/root -E PATH=$PATH /bin/bash /root/qa-scratch/bin/relnext.sh 0.4.120 8a590b2d4522c2e0793ade7e4fa32750fb9e4d06` (from 0.4.117, 0.4.118 and fresh, 3 OSes, Mac on ymini2; ends RELNEXT-DONE; never mac-smoke.sh). Evidence also: the commit in the Documents footer, an old document opened.
   Tickets: misses of groups a and b that both versions have (in TICKETS only sk550-trim-b-top, dd458-redundant-dup, us201-tangent-circle, hm1224-ses-arcprofile); the network-drive check leaves an -shm file on vibe2 in v0.4.118 and 8a590b2d alike, 3 of 3 (compat/netstore-8a590b2d-again.txt).
   For v0.4.121: compat/next-0.4.121.list, rows-0.4.121.list; core's fix of LETTERING-CUT-SLOWER: picks saved by v0.4.118 (face:2a08fd8de9ac) and by v0.4.120 (face:8ac62bf86729, face:800402f86079) must both find the round (bin/oldpick.py, oldpick2.py).

**Other notes**
4. **Real pointer:** vibe2 `~/keep/qa/xt/xtpass.sh <app under ~/keep/qa/apps>` as a user unit (5 min; rows, draw, toolslow against v0.4.118 and the held build; tried 22:56). Draft verdict compat/verdict-0500-draft.md.
5. **Classic dark is done** (168 recordings, 0 not measured, nothing worse; lead told 21:27). Expected against v0.4.118: clock times, folder path, under a right-click menu an unlit row,
   no eye, no outline, menus 1 px lower or 18 px higher (a row that now wraps).
   Pictures that change from replay to replay, never new: ver-version-properties-tree 02 06 08 10 12, ver-toggle-merges 02 04 06, ver-merge-drawing-info 02 06 08,
   appearance-part-mixer-tab 07 08, fs-ed-ctrl-click-definition 08, ver-repair-close-zoom 02 06 08 10 12, ver-compare-moved-feature 04 08,
   exp377-sketch-dxf 05 08, ver-vrow-publish-fs-dialog 02 06 08.
6. Nothing left to file: a toolbar button unlit under its right-click menu is as live (live/part-studio/331z-toolbar-rmb-zoom3x.png); the 18 px menu is the wrapped row.
7. **Install and update check:** qa-rel0119 is stopped. For the next release, once its tag is pushed: `systemd-run -q --unit qa-relnext -E HOME=/root -E PATH=$PATH /bin/bash
   /root/qa-scratch/bin/relnext.sh <version> <full sha>` (films from 0.4.117, 0.4.118 and fresh, 3 OSes; CLI to vibe2; ends RELNEXT-DONE). Not mac-smoke.sh.

**Tonight by the clock (UTC; the sha times are what qa needs, not promises):**
- **Main holds 62 changes the held 4a5f765cbc lacks** (compat/new0500.txt), and on0500.ord missed most of their recordings. compat/on0500b.ord has them (266 takes; 14
  long ones left out, on0500b.long: play tie-block and asm-bomclose if there is time). They play ahead on spark on main bcc8848ab1, behind design's pictures: local unit
  qa-pre0500b -> compat/pre0500b.log, suites/main1224/bcc8848a-pre0500b.txt, /tmp/lead/qa-alerts. On the candidate only what a later change touches is played again.
- skasm's ac557433ae changes the side Distance 1 is measured on for chamfers saved before V2211: read the shapes of old documents with one, not only their statuses.
- vibe2 86 -> 80 % (22:46): old CLIs, apps and five copies of the recordings are gone; the v0.4.118, main4a5f765c and main7aa7d5f6 apps and CLIs 5501f686, 0088dfd7, 5aeafcf4 stay.
  Disk here 82 % (22:47): the trial worktree, ins119/src, tmp-v2t-rel119y and 25 old suite folders are deleted. noshape-wt/qa-bisect stays: maincli.sh and app-v2.sh build the
  candidate from it.

**Plan for the 05:00 candidate (12-28).** Statuses, shapes and timing against v0.4.118 (the last release, bin/lastrel.sh finds it); recordings against main4a5f765c, whose
differences from v0.4.118 are all judged. First of all item 2 above on the candidate's CLI.
1. The lead sends the sha: main once the fillet work has landed, plus core's speed fix. Then `systemd-run -q --unit qa-on0500 -E HOME=/root
   -E PATH=$PATH /bin/bash /root/qa-scratch/bin/on0500.sh <sha>` (log compat/on0500.log). In the lead's order: its release CLI on vibe2 (clis/<sha8>), then **the private documents, due
   by 04:00**: ~/keep/qa/priv0500.sh in two slot tickets under 40 min, light (fillet-private.sh, then the others, rack2 4 rounds) and heavy (shell_after_fillets, b6v2, dji-goggles-integra-ref,
   plt_base, plt_full, b6v1, rims_ok_alone, interference_misses last), 2 rounds each -> compat/priv0500-<sha8>-{light,heavy}.txt, judged by udjudge.py (SLOWER, WORSE, NOT MEASURED). Then the
   app (from nothing: the old target is deleted) and compat/on0500.ord, 239 recordings, in 6 slot tickets at most, what the changes touch first (compat/touch-groups.json has all per change):
   50 of 812 with a row's right-click menu and 60 of 121 with a mate's value or Opposite direction (psui), 6 with Split and a row menu (skasm), 20 of 105 with
   Shell (bool's slit edges), 8 with Enclose and 20 of 419 with Fillet (core), then the 83 new or changed on main since the tag.
   **The 76 unplayed ones run on spark** (local unit qa-unpl76, since 21:30, main4a5f765c, 3 tickets of at most 40 min, behind design's pictures) -> compat/unpl76.log, /tmp/lead/qa-alerts.
   Of them only those touched by a later change are played again: 8 with Split, 7 with Fillet, 3 with Shell, 1 with Opposite.
2. While they play: `cand1225.sh <sha> <CI run>` (statuses, shapes, 253 documents, timing on the Macs).
3. By hand, as no recording shows it: the real-pointer pass (xtrun.sh rows, draw, toolslow; the player switches three caches off).
4. The changes since the tag: look's sketch inks and finer curves (up to a pixel off in Classic, points not; time letting go of a dragged
   corner on a Mac), skasm's sheet metal relief, flange and free lines; core's c2-surfaces-lofts-projected pick at
   (14.2936, 2.1725, 12.5) and FILLET-FAILS-SLOWER-VALVE.
   skasm's SPLIT-PIECE-NAME-COLOUR (bde015f377, on main): live's /root/onshape-research/live/fs/split-names-1227/t1.json with the candidate: the first and a later piece renamed
   and coloured in the parts list, before and after the cut, save and reopen, cut off and on, undo; the piece's name in the assembly's list and BOM; and a document
   whose pieces v0.4.118 renamed opens with the same names and colours. Then tick or reopen its ticket.
5. 03:45 check and 04:50 verdict run by their timers and use v0.4.118's CLI, which is on vibe2. A pin is set
   only by cand1225.sh. Worse twice where live and v0.4.119 agree: tell the lead at once. Not played = "not measured".
**After the release:** list of hover and menu states only pictures show; clean up vibe2 cw119/{edgecut,long1,long2,long3,xt13},
~/keep/qa/{dlg119,ud119}, old apps and takes; SPEED-ASM-OPEN; Move face hang (ymini 1798364550.45352); restart qa-v2-beside.
Core keeps both round113 folders.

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

