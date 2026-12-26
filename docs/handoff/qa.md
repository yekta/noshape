# QA handoff (agent qa; current state only, updated 2026-12-26 14:47)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (2026-12-26 14:47 UTC)

**GO for v0.4.117 given to the lead at 14:29** (main 7aa7d5f6fd, release branch 615040850f, CI 51943602575 green on all three systems); pinned in compat/cut-pin. Numbers: /root/qa-scratch/compat/verdict117-draft.txt; mustA's 42 misses with cause and ticket: compat/mustA-misses.txt. On waking: `date -u`, `tail -n +3390 /tmp/lead/qa-alerts | cut -c1-300`; bin/wait5.sh runs in the background (one at a time; start it again when it has fired).

**v0.4.117's release build has been running since 14:29 (tag on 615040850f) and publishes by itself at about 17:15. Send the lead one line by 16:45: "publish" or "stop"; anything worse than v0.4.116 at once.** Still needed for it: mustB, and the Windows crash question below.
| what | where | result |
|---|---|---|
| compat against v0.4.116: DONE 14:29, user, ticket, own and corpus documents all the same, NETSTORE 7/7 (hat15 differs from v0.4.43 as in earlier releases) | | compat/7aa7d5f6.txt |
| app opens documents saved by v0.4.115: DONE 14:29, 12 of 12 the same | | compat/7aa7d5f6-reopenapp.txt |
| patches: DONE 14:30, clean (16 Boundary surfaces, 0 to look at) | | compat/7aa7d5f6-patches.txt |
| mustB: after skasm's first play, no builds in between, about 15:25 to 16:45 | unit qa-b11takes, spark ...516264, ...516530 | suites/main1224/deffe82b-mustB.txt |
| hm1225-drw-breakdrag t2 and hm1224-thinmass t2 on v0.4.116: DONE, v0.4.117 is better (23 states) and the same | | threeway.py, from spark takes-deffe82b-mustA/src |
| **Windows: v0.4.116 opened after its update from v0.4.115, drew the part and was gone about 4 s later, in 1 of 5 filmed updates** (run 51962217439; Mac and Linux 5 of 5). Cause not known; the lead was told at 14:46. Running: many starts with crash dumps, plain (GitHub run 51963119407) and as after an update (51963269881), v0.4.115 and v0.4.116, 75 each. v0.4.117 the same way once its Windows installer is in the release run's artifacts | branch parked/qa-win-starts, tmp-em/ws | "STARTS" lines in the logs, dumps in the artifacts |
Later: triad and edge checks (qa-takes-7aa7d5f6), verify116b (qa-verify116b).

**Accepted for v0.4.117:** hm1225-holdstart t2 s124 and s208 lost; two slower Move faces in c2-impeller-loft and its copy; the exempt fillet picks; the release-note line "Move face now reports an error where it used to leave an empty or broken part".

**Next, in this order**
1. Read the results above as they come. mustB: `bash bin/cmpnow.sh deffe82b mustB`, bin/twoway.py for each miss.
2. Mac scripts: DONE. ~/noshape-host/qaenv.sh on both Macs sets our own settings and documents folders (~/noshape-host/qa-home) and stops the run if one is missing; nscli.py does the same by itself on a Mac. A new Mac script sources it right after env.sh.
3. The break line take is corrected and two tickets are written (SKETCH-UNSOLVABLE-LINE-STRETCHED, TOOLTIP-AGAIN-AFTER-CLICK), with the film for the update check: queued to land at 14:45 as cf0dee5d.
4. Play hm1225-drw-breakdrag t1/t2 again, with point 5's takes.
5. v0.4.116 not played yet: corner-cha, holecall-*, edgebox2, mfoff, mfslab. After publishing: `bash bin/cmpold116.sh deffe82bc7d957fe1602b6be3768e7d84f24bf88 mustA` plays every miss there (tell the lead its ticket).
6. Classic comparison: DONE. `bin/lookv4.sh <sha>` compares with v0.4.117 (app main7aa7d5f6, pictures vibe2 ~/keep/qa/look-0.4.117, taken from today's run) and leaves out clock times and system details (suites/oldlook/hostv4.py MASKS), counting what it left out.
7. **After publishing:** unit qa-rel0117 (bin/rel0117.sh) waits for the release run, reads its checks, then films the updates from v0.4.115 and v0.4.116 and v0.4.117's own install on Windows, Mac and Linux with a part and a drawing (films in compat/rel-0.4.117-evidence/films), then makes the baseline. By hand: tooltip films on the published app (`bin/tipab.sh`, here, with nothing else running on vibe), relcheck.
8. **For the 05:00 cut of 12-27, on v0.4.117 and the new version:** holdstart t2, slowplane t1 (about 10 minutes a play), tieend t1/t2, unturned2 t1/t2, construction-states and dimension-states (SKETCH-SECOND-LINE-END-NOT-TIED). Also core's rail fix (the rail (-100, 0.0036, 3.1922) out: 61 faces) and MOVE-FACE-SESSION, psui's next3, design's screens, b12. OCCT patch 0048 is on all hosts since 14:27: a like-for-like build of v0.4.117 or older takes `.pre0048`.
9. Worktree qa-bisect: delete it here (2 GB) and on vibe2 (~/agents/qa-bisect, 7 GB) once v0.4.117 is out. Arm qa-nightly for 12-27; `systemd-run --unit qa-compat-loop … bin/compat-loop3.sh 0.4.117`; baseC again (`sparktakes.sh 7d4b8303 main479a8b79 baseC suites/main1224/baseC.list 1`, then first114.py); spark's loopall.sh and loopplay.sh back from their -real.sh. vibe2 ~/keep/qa/apps/rel0.4.115 and rel0415 go after the reopen check; /root/qa-scratch/rel0415 and /root/qa-scratch/pull here.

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

