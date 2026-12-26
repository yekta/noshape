# QA handoff (agent qa; current state only, updated 2026-12-26 12:47)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (2026-12-26 12:47 UTC)

**GO or HOLD for v0.4.117 is due at 14:30** (lead), to the lead with message_agent, then `bash bin/cand1223.sh verdict 7aa7d5f6fd794f22516cf8796d64b3585e1dfed6`. Candidate main 7aa7d5f6fd, release branch 615040850f,
CI 51943602575 (green on Mac and Linux at 12:47, two Windows test jobs still running). What hasn't played by then is named; if the rest is clean the lead builds and publishes when the missing part has reported. Draft with all
numbers: /root/qa-scratch/compat/verdict117-draft.txt. First thing on waking: `date -u`, `tail -n +3361 /tmp/lead/qa-alerts | cut -c1-300`, start bin/wait5.sh in the background (none is armed).

**Passed on the candidate or on deffe82b (same parts and sketch code), nothing worse than v0.4.116:**
- Shapes, 252 public documents (deffe82b): 0 change status, 0 lost; c2-impeller-loft #47 differed once under load, not in two replays. Knurls 7 of 7. The private documents' check: all the same.
- Shell picks 1,688: 0 worse, 2 newly Ok; the three that ran out of time are no slower alone (ymini). never43 0 worse. 322 refused fillets at 0.5 and 2 mm: 0 worse, 35 better. Shells on Linux 9 of 9 (v0.4.116 0 of 9).
- Fillet picks 2,447: 11 not Ok any more against v0.4.113, all exempt, all an Error in v0.4.116 too, as are c2-rib-wrap (16.1357, 4.2096, 30.4602) with and without propagation. Still to name: the 3 NOT MEASURED in compat/7aa7d5f6-picks.txt.
- Move face: finished, 240 of 240 as core-mf4; three slower ones accepted by the lead at 12:32 (in MOVE-FACE-SLOWER-SECOND-WAY).
- Timing rows: 12 of 12 ok. First Shells, core14, slow11, 42 single fillets, 238 documents with assemblies, drawing loop, tooltips, triad arrow: ok.
- b11first: 63 of 83 match, 20 differ, none worse than v0.4.116, holdstart still level (18 states off in both, partly other clicks: ours loses s124 and s208, v0.4.116 s138 and s222, both s306). Tickets are filed (a8b8142ecb, e702c816be).

**Still running:**
| what | where | result |
|---|---|---|
| holdstart t2 and slowplane t1, three times on each app | unit qa-x3, spark since 12:42 | suites/main1224/deffe82b-x3.txt |
| mustA, two parts, straight after x3 (last one ends about 14:25) | unit qa-b11takes, spark 1798284447263563301.509095, 1798284450650136838.510095 | suites/main1224/deffe82b-mustA.txt; misses as they come from qa-peekwatch |
| mustB (only stops the publishing) | same unit, parked by the lead: ...3390521638.516264, ...6673376018.516530 | deffe82b-mustB.txt |
| feature times, 253 documents, then MACDIFF | unit qa-mac-7aa7d5f6, ymini since 12:44, expected about 13:45; the first six: 0 slower | compat/featspeed/7aa7d5f6.txt, alert "features 7aa7d5f6: FSOKERR" ; compat/mac/7aa7d5f6*.txt |
| Classic: run1 played, run3 since 12:36, then run2, run4, run5, run6 (about 21 min a part) | unit qa-oldlook-7aa7d5f6, vibe2 in the order of the lead's chain-cut.sh | suites/oldlook/7aa7d5f6.txt; so far only doc-help-menu-system-check 04 and fs-profile-total-badge 14/16, both known |
| shapes of the five private documents | unit qa-shapes-7aa7d5f6, vibe2 1798288572084160007.3996020, parked: the lead was asked at 12:46 to put it after run2 | compat/7aa7d5f6-shapes-final.txt. The unit queues the knurls again afterwards: stop it then |
| app opens saved documents | unit qa-reopen-7aa7d5f6, vibe2 1798286230749255831.3512571 | compat/7aa7d5f6-reopenapp.txt |
| patches | unit qa-patches-7aa7d5f6 | compat/7aa7d5f6-patches.txt |
| triad and edge checks; verify116b | qa-takes-7aa7d5f6 (spark 1798285987963967454.713181), qa-verify116b, at the end | alerts |

**What decides:** a body or feature Ok in v0.4.116 and not now; a feature 20 % and 0.1 s slower; x3: holdstart's click lost by ours clearly more than by v0.4.116 = HOLD, tell the lead and skasm at once; a mustA miss worse than v0.4.116
in something a user does every day; Classic: any new picture not explained.
- **mustA's first part:** when it ends, `bash bin/cmpnow.sh deffe82b mustA` (compares with main's runner, psui's 47fde21a) and sort the misses as b11first's: worse, the same, only the recording. A miss not known already goes on v0.4.116's app
  (`bash bin/cmpold116.sh deffe82b mustA`, full sha; ticket right after mustA's second part, tell the lead its number); then `python3 bin/cmpold.py <new-now.txt> <old-now.txt>`.
- ymini2: one run of mine at a time beside the slot, 6 threads, nice 19; no times from there. ymini stays reserved until about 14:25.

**v0.4.116 = e69cb64671 is out (05:48), GO on Linux, macOS and Windows.** Its baselines are complete (`bash bin/start117.sh check` says ready).

**The 17:00 list closes 12:30, the lead names the commit about 13:00.**
1. **Move face: done, GO (lead 11:06).** core-mf4 is on main (7fd7f7a8a6, 11:02; the parts code of 848eac7f, which was measured): all four rules hold at 0.1, 1 and 3 mm, the revert isn't needed. Tickets MOVE-FACE-WRONG-BODIES (closed; holds the list of deliberate changes and the line
   for the release notes), MOVE-FACE-SLOWER-SECOND-WAY, MOVE-FACE-HANGS-3MM. **Play the 844 again (bin/mfall.sh <full sha> <tag>, 1 mm) only if the kernel or Move face changes after 7fd7f7a8a6.** core's kernel test for Windows, skasm's b11, look's 3D colours, psui's drawing fixes, perhaps
   design's screens and look's rules still come before 12:30; none should change a body. A later rail-fix CLI and the session fix (MOVE-FACE-SESSION) are for 05:00: the rail (-100, 0.0036, 3.1922) out should have 61 faces and about v0.4.116's time.
2. **First look at main 2c61d0be87: finished, nothing worse than v0.4.116** (shapes too: 252 documents, 18,168 bodies, 0 differ; the private five run with the cut; knurls 7 of 7).
3. **Round on main deffe82b (b11 and core-mf4 in; lead 11:08, 11:21).** spark: unit qa-b11takes queues five tickets once the app is built there: b11first (1), mustA (2), mustB (2); results suites/main1224/deffe82b-<name>.txt. They go right after design's r2.
   **Send the lead the ticket numbers when the alert "b11 takes deffe82b: queued" comes.** b11first and mustA are needed before the tag; mustB only stops the publishing if it finds something serious. The Mac: unit qa-b11shapes builds the CLI and compares the 252 documents' shapes with v0.4.116 (b11 changed the sketch solver); compat/deffe82b-shapes-final.txt.
   The ac1c0d75 round is withdrawn (Classic's parts 1 and 3 found nothing new). The **whole** Classic check runs once, on the named commit, no LOOKOF: order.a (118 takes design and look didn't compare, sketch scenes first), then order.b; about 21 minutes a part, six parts.
4. **At the very end on spark:** verify116b again (DRW-ESC-ENDS-TOOL, ERR-SEL-RED-ALL-INPUTS): `bin/sparktakes.sh 63a93a012b main5f8c9be3 verify116b suites/main1224/verify2.list 1`. The short edge take is played by lastround117.sh (9092bc31 should miss, 0f18f2f7 passes; then a line in docs/TESTS.md).
5. **Old rows:** done today with v0.4.116: 11 more, the old fillet speed rows measured again (only the impeller's four are left), rings-loft's edits. Next: takes of the open "to verify" rows when spark has room.

The Mac: a move v0.4.116 never ends (cf-transform-pattern) needs a limit in every script; tmp-prof/mfx.py has 90 s now. ssh cut off by a timeout leaves the remote run going: look for it (`ps`, parent 1).

**17:00 cut:** one command: `DRY=1 MUST=all bash bin/go117.sh <full sha>` shows what changed since deffe82b, then `MUST=all|none|drw bash bin/go117.sh <full sha> <CI>` (none = must-117 of deffe82b counts, only look, design or tests landed since; drw = the drawing takes again). By hand: linshell117.sh, the private documents, mfall.sh if it says the parts code changed there. It starts everything: samekern, corpora (up to 6 processes), private documents on vibe2, Mac against Linux, times, Shell picks, fillets, loopcheck, triadcheck, tooltips, the whole Classic check, the short edge take, asmopen.
| land | what is checked for it |
|---|---|
| core-regr | Ok to Error over the corpora, fillet picks, never43, sizes |
| skasm-middle | middle117.list (65 takes) and all edgemid takes, in must-117; hm1224-edgemid2: hover and click both take the front edge, also at end points and centres |
| skasm-asmopen | asmopen117.sh: 237 documents and a synthetic one with derived parts, opened cold by both CLIs: placements, masses, times |
| bool's 33 s Shell | Shell picks, shapes, times |
| bool's Linux fix | by hand: linshell117.sh <new cli> <v0.4.116 cli> on vibe2 (three Shells, three times each), Linux times |
| core's Move face | by hand: bin/mfall.sh <full sha> <tag> |
| psui-land1 | triadcheck (an arrow pressed before it is lit), hm1225-boxout-ps, -drw-orddrag, -balloondrag |
- Takes: must-117 (155, three tickets) first; rest-117 (153 old ones v0.4.116 never played, five tickets) only when must is done before 15:30.
- Worktree qa-bisect stays until after the cut: clis112.sh, maccand.sh and app-v2.sh build the candidate from it. Then delete it here (2 GB) and on vibe2 (~/agents/qa-bisect, 7 GB).
- An empty result means "not measured". Arrow presses: once lit 40 of 40 or red; right after arriving at least 21 of 40.
- Known, no hold: sectmid s30, boxout-ps s34, hm1223-edgemid2 t1's tooltip, hm1225-holdstart t2 s124 and s208 (v0.4.117 only, SKETCH-CLICK-LOST-AFTER-HELD-DRAG), Classic pictures 1 to 4 pixels off (`python3 bin/classicread.py <part> oldlook-<sha8>`), the exempt picks (store/exempt33.json).
- **Tooltips:** `bin/tipab.sh <old app> <new app> 6 <name>` as a unit, here, with nothing else running on vibe.
- **After the release:** installs and updates on three systems with a part and a drawing (.github/release), always from two versions back; bin/rel0116.sh as the model for the baselines; the two saved looping documents stay in ~/keep/qa.
- **Afterwards:** arm qa-nightly for 12-27; `systemd-run --unit qa-compat-loop … bin/compat-loop3.sh 0.4.116`; baseC again (`sparktakes.sh 7d4b8303 main479a8b79 baseC suites/main1224/baseC.list 1`, then first114.py); spark's loopall.sh and loopplay.sh back from their -real.sh.

The waiter is bin/wait5.sh (in the background, one at a time; alerts /tmp/lead/qa-alerts). In Bash calls never `rm` with a variable in the path. Take every time from `date -u`.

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

