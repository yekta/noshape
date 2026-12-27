# QA handoff (agent qa; current state only, updated 2026-12-27 03:28)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (2026-12-27 03:28 UTC)

**The verdict on v0.4.118 is due 04:30, GO or HOLD for each of two builds, to the lead by message_agent (fresh agent_status first).**
- Candidate: **fa3c322697** (release/v0.4.118; fa3c322697af8daf40b9d19912c50176f6390582), CI 52035356107 green on all three systems. Fallback: **cc7216173e**, CI 52023523832, green. fa3c322697 = the same code and the corner fix.
- What was measured on 1729fc2c75 and 6f548acc counts for both. compat/cut-pin and cut-first hold 1729fc2c, so that the 03:45 and 04:50 timers don't repeat the document check; decide before changing them.
- **Nothing found holds either build: GO for both, unless something below brings a fault.** Draft: /root/qa-scratch/compat/verdict-0.4.118.md; running notes: scores-1212.txt (lines 02:21 on).

**To put into the verdict file still**
- Classic's whole window: parts 1 and 2 through (112 takes, 0 not measured, 554 pictures the same). The rest: version text, the run's folder name, the text cursor, 1 px in the tab manager and in mistake-hole-no-point, the longer Preferences page, looks that change within one version (ver-compare). Then parts 3 and 4.
- Every feature Ok in any of 27 releases (v0.4.91 to v0.4.117), 195 documents and 8 private ones: only four accepted Shells are errors now (bin/okerr-all.py). Shell picks since 0.4.111: 0 lost (bin/picks-all.py). 1 mm matrix: 11 lost, all exempt; two on c2-rib-wrap were Ok only in b1e3f689, no release (bin/matrix-all.py).
- Goggles files, v0.4.113 against 1729fc2c: 12 of 19 compared, the same; the rest as gog/py/cmp.py says. Known fault: FILLET-R3-REFUSED-SINCE-113 (P0, core), refused in v0.4.117 too. The two that came 03:07 (rims_ok_alone_fail_together, edge_fillet_over_scoops_slow) the lead checked: neither is new.
- Correct the line on picks timed in turns: parts 1 and 2 (31 picks), 0 slower; the two flagged ones are timed again in part 3.
- Large and question dialogs are 16, to be 12 with look-after in the next release (the question dialogs' 12 isn't confirmed by the lead); reopen pixel 0 in 9 of 9.
- **By name, not measured:** mustB 83 takes; what is left of new118 (54), mustA (71) and ue470; 24 Shell picks on ymini2 (sprockets 1 mm 16, screws 1 mm 8) and 21 outward Shells, all memory; on ymini sprockets 13, screws 7 (memory), linear rail 6, c2-rib-wrap 2 (400 s limit); picks of parts 3 and 4 that weren't timed (part 4: 101); Boundary surfaces and the shape walks of 6f548acc (they waited behind the Shell picks); v0.4.117's BOM list not finished.

**Running** (alerts in /tmp/lead/qa-alerts; paths under /root/qa-scratch)
| unit | what, where | result |
|---|---|---|
| qa-classicwide | vibe2: part 3 since 03:21 (56 takes, 25 to 30 minutes). A REAL beyond the list above goes to the lead at once | vibe2 ~/agents/qa-parity/classicwide/host3.log; `python3 reg.py out3 <take>.light` there says where pictures differ (PYTHONPATH=~/keep/qa/pylib) |
| none | vibe2 ticket 1164775 (run4.sh), next: the takes whose window runs off the screen, at 2900x1500. No alert: read it by hand | same folder, host4.log, done4, out4 |
| qa-v2-ue470 | vibe2 2559341 2559831, after run4 | takes-1729fc2c-v2-ue470 |
| qa-round113 | vibe2 788443, once the takes are done (lead; bool's gate waits until about 04:50): 3 mm rounds, v0.4.113 against 1729fc2c, part 1 | compat/round113-1.txt |
| qa-round113w | ymini2 ticket 59226 (in slotq.aside at 03:26): part 2, agents/qa-cut/round113, 3 lanes, at most 40 minutes; no private documents in it | compat/round113-2.txt |
| qa-fpslow2 | ymini 78386, first in the queue, by about 03:57: the nine that looked slower come first in p3.list, old and new in turns, then 51 more | ymini agents/qa-cut/fp/p3.out, r2/fslow/p3.sum |
| qa-sp-on117, -new118b, -mustA | spark: on117-new118b (v0.4.117's side of strip-face t2 and secondend t1) since 03:23, then 588046 588741, 858048 858373 858977. One or two end by 04:30; the order is right as it is | suites/main1224/<sha8>-<tag>.txt |
| qa-gog113b | here, one CLI: v0.4.113 on the goggles' last files (b6v1, b6v2 done; plt_*, the model) | gog/r113.log, `python3 gog/py/cmp.py` |
| qa-late-, qa-shapes-6f548acc | ymini2 37381 40177: Shell picks alone, bodies, then shapes | macpicks/, compat/ |

- **Lead's orders 03:23:** every Ok that became an Error in the 3 mm rounds goes straight to core with document, feature and error text; only a round v0.4.117 still built holds tonight's release. On ymini two of the user's own `noshape batch` runs are busy: no single timing counts; if they still run, the nine are "not timed", no hold (each gives v0.4.117's body).
- A miss on spark counts only once it is replayed elsewhere and v0.4.117 is right. This machine: one CLI or one app at a time.
- Untracked tests/ui-parity/qa-r3-*.json are in /root/projects/noshape-wt/qa: never `git add -A`; delete them by exact name when the plays are done.
- To delete after use: /root/qa-scratch/gog (a private folder), vibe2 ~/tmp/qa/{cand-cli,round113,hs.png,edge.py,reg.py}, ymini2 agents/qa-cut/round113.
- On waking: `date -u`, `tail -n 5 /tmp/lead/qa-alerts | cut -c1-240`, both order files; keep one `bash /root/qa-scratch/bin/wait5.sh qa-fpslow2 qa-gog113b` waiting.

**After the verdict:** install and update on the three systems once the release is built (rel0117.sh is the template, update from two versions back); keep bin/okerr-all.py, picks-all.py and matrix-all.py in every cut's check.

**Through, nothing worse than v0.4.117**
- On the candidate itself: private documents, ticket, authored and corpus documents all the same, network drive 7 of 7 (hat15 against 0.4.43 differs exactly as v0.4.117 did); 238 documents with assemblies; tooltips; macOS CLI on both Macs; the BOM table by hand.
- BOM takes: 14 of 20 match live; the six others (dr463-balloon-second-pick, hm1225-drw-balloondrag t1 t2, hm1225-asm-bomclose t1 t2, hm1226-asm-bomrows4 t1) are explained and not new. Tickets: ASM-INSERT-SECOND-COPY-APART (P1 psui, next cut), DRW-CALLOUT-EDGE-NOT-LIT, DRW-CALLOUT-CLOSES-AFTER-SECOND, UIP-ASM-SKETCH-POINT.
- Round 1 on 6f548acc (adds nothing but the BOM change to compare): 4288 features of 253 documents, 0 slower, 0 Ok to Error; 42 single fillets; 2473 fillet and Shell picks in 55 documents, 0 differ; triad, sizes, refusals, drawing loop, clippy, planes; Classic parts 1 and 2.
- Hover and click disagree within half a pixel of an edge (36 of 207 clicks, Shell, Extrude, Move face): the same 36 in v0.4.117 (compat/hover207), known fault, psui's fix is in the next cut, no ticket.
- Not tried: 28 fillet and Shell picks on ymini (sprockets 13, screws 7: memory guard; linear rail 6, c2-rib-wrap 2: the check's 400 s limit; five of these are the "not measured" ones: linear rail (-50, 3.6302, 4.0805) both ways and (-50, 4.3, 6.3) inwards, c2-rib-wrap (55.8168, 3.222, 15) both ways) and 21 outward Shells over 5 GB (macpicks/nomem.json; 17 of them still to be tried on v0.4.117, one at a time, own ticket on ymini2).
- Expected in Classic: prefs-shortcuts-tabs (8 pictures), prefs-export-rule-edit (12), prefs-shortcut-edit-confirm (page longer by the Look choice), doc-tm-sort-type and the tab manager (type filter, list view) 1 px, vs-insert-version-graph dark 1 px.

**Left to do:** what comes in above; page takes by picture (cut text, a dividing line touching a card, menus leaving the window); CI green; the verdict file with every known difference and its reason. After the release's build: install and update on three systems, 150 Windows starts, about 130 Windows updates.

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
4. Cleanup by exact names: rel117/zip and rel117/app after the published version is checked.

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

