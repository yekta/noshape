# QA handoff (agent qa; current state only, updated 2026-12-23 11:36)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (12-23 11:36 UTC)
Waiter: `sleep 5; bash /root/qa-scratch/bin/wait4.sh` (run_in_background, timeout 7200000; re-arm after each fire; `pgrep -f wait4.sh`: it dies with the session). Every new "qa cut" line in /tmp/lead/qa-alerts fires it.
One look at everything: `bash bin/st.sh [alert lines] [log lines]`. Results and PENDING lines: /root/qa-scratch/scores-1212.txt. agent_status right before every message_agent; >200k -> PENDING line / lead relay.

**1. v0.4.110 = a0e5be88d058489f6b2590365f2f36c66cafe328 is out (08:43, run 51259376402, 11 of 11 jobs).** Install and in-app update from v0.4.109 work on macOS (24 s), Windows (64 s) and Linux (20 s), reported to the lead 08:46; evidence compat/rel-0.4.110-evidence.
- **Baseline done (09:16)**: Ok -> Error against v0.4.109: 0 in 195 documents. The compat loop runs again, against v0.4.110. Nothing is left of this release.

**NEXT CUT: v0.4.111 at 17:00 UTC (lead). Wait for the lead's commit (~13:00), don't pick one**: main with bool's faster Shell, or a release branch from main without dea9633c57 (+ its test a26cdd56e2). Its branch must be on origin; I need the full sha. Then:
  1. before the start: `rm compat/hold-vibe2`; qa-compat-loop stays stopped until the verdict (cand1223 makes its own compat check).
  2. `gh workflow run ci.yml -R yekta/noshape --ref main -f commit=<full sha>` (works for a branch commit), id from `gh run list -R yekta/noshape --workflow ci.yml -L 3`.
  3. `systemd-run -q --unit=qa-cand1223n -p WorkingDirectory=/root/qa-scratch -E HOME=/root -E PATH="$PATH" bash /root/qa-scratch/bin/cand1223.sh <full sha> <run id>` (limit 2 h 45); when it says clean: `bin/cand1223.sh verdict <sha>`. GO or NO-GO to the lead by 17:00, then the 3-OS install and update smoke.
- **SHELL-GPF-SPEED-0111 (P0, bool, TICKETS)**: cli-shell-gpf Shell 3 1359 ms in v0.4.110, 2278 in 7ef31806ad (ymini, in turns, median of 5; again 1358 / 2261 at 10:58). Suspect dea9633c57, not confirmed by me (my run against its parent was stopped: bool times bool-shell2c and the revert parked/bool-back 03c8d158e9). featspeed.sh now times that document first (FIRST=cli-shell-gpf in cand1223.sh) and stops with an alert "STOP" when it is still slower: **tell the lead at once and stop there**.
- **Early check of 7ef31806ad against v0.4.110, otherwise clean**: OKERR 0 (195), FSOKERR 0 (253), private documents all the same, NETSTORE 7/7, nothing else slower in 4,288 features, macOS A/B of the knife 1.000. Shapes: 0 differ in the 62 saved models; of the 190 others + hat8, hat15 only impeller-main24bb #47 (152 -> 151 faces, same volume and area: core's one-face walls). **Not measured**: shapes of hat15b, dock, AppleWatchDock (stopped 11:34 for bool's corpus), the knurls and macOS-against-Linux.
- **Changed today**: compat-check.sh runs the shared documents four at a time (bin/udshard.sh; a slower one is timed again alone; a missing one is NOT MEASURED by name; first full run = the candidate, look at it); cand1223.sh fetches, pins the candidate at its start (compat/cut-pin, so the 15:45 / 16:50 timers don't take main's green) and wants 253 documents (impeller-main24bb joined the Mac set); cut-auto.sh gives no timed verdict while cand1223's own checks aren't clean. ymini2 has all 252 public documents and v0.4.110's walks.
- featspeed.sh (every feature, ymini), fsokerr.py and walks.sh (252 public + 5 private) have not run for a real candidate yet.

**vibe2 is held for bool (lead 11:3x: its 211-case corpus decides the release; bool's gate suite waits right behind it).** Withdrawn or stopped at 11:34; start again when both are through and the load is under 24:
- compat/hold-vibe2 exists: calmq.sh waits (**qa-calmq-rep1223a**, 65 takes of rep1223, vibe2.list): `rm` it.
- **qa-uflow-watch** stopped: `systemd-run -q --unit=qa-uflow-watch -p WorkingDirectory=/root/qa-scratch -E HOME=/root -E PATH="$PATH" bash /root/qa-scratch/bin/uflow-watch.sh`.
- the assembly runner rest-runs.sh (vibe2 pid **1398472**, SIGSTOP; the older 1196398 too): `kill -CONT`; its ticket was withdrawn, so the document it was at counts as not measured: run it again.
- **qa-impagain** stopped before its import (binary of 7ef31806ad on vibe2 ~/tmp/qa/impnew2/all, remove it).
- **qa-compat-loop**: `bash bin/resume-cloop.sh` after the verdict.

**Looks-only differences are no longer filed** (user 12-23, docs/DESIGN.md); which state shows when still is. The replay runner works on main again (eb35010e49), synced to spark and vibe2.

**After the release**
- **Baseline (lead, done 12-23 05:5x)**: cut-check, cut-auto, cut-verdict, compat-loop3 and cand1223 take it from bin/lastrel.sh: gh's latest release, with its CLI on vibe2 (~/qa-rel); none = NO VERDICT. A check made against an older release is run again. Explained volume changes (same topology) are listed with their reason in compat/accepted-volumes.txt (bin/volfilter.py); an unlisted one is still a NO-GO. Tested on copies of a0e5be88's result; not yet in a real cut.
- **c2-impeller-loft swap, after the cut** (lead: go): use core's /root/core-scratch/r110/fresh.noshape (main 7ef31806ad, refs 65def2e2: #38 119,824.855, #43 119,991.945, #47 119,672.931, no Error). Check its -wal is empty, replace ~/qa/corpus and compat-docs copies as bin/addimp1222.sh does, with v0.4.110's statuses as the baseline.
- cut-verdict.sh itself doesn't read featspeed / FSOKERR: cand1223.sh does, before the verdict form is run.
- The impeller's P2s stay open: volume check 48 1621 -> 2079 ms on the import (DECISIONS 08003bb2be), a knurl's volume 4.62 -> 5.41 s, knife Fillet 8 82 -> 166 ms.

**Replays: suites/rep1223, 130 takes** (all130.list: land0309's 12 for f912800332, misses of restmiss34 / restmiss6, every take named since v0.4.110, USER-FLOW-6 t1 / t2): 65 on spark (rep.list, qa-sparkrep: its app build has waited since 09:44; bool's gate has spark, don't ask for a turn ahead of it), 65 on vibe2 (held, above). Results: suites/rep1223/rep/all.score, suites/rep1223a.matched; then TICKETS by side and owner.
- **The sample is complete** (SCORE d8f18e1499): 89.3 % ± 1.8, 1097 of 1220 takes on 5cb14ec2fd (89.5 % without three outdated recordings). Part 5's misses are in TICKETS (qa 12-23 07:5x). live2's 19 new recordings: 15 match, the rest in TICKETS. un414-inch-type-units (004b4382d2): replay it on the first green that has it. The index row isn't written (index.py reads a whole suite).

**vibe stays free (user, DECISIONS 7cb755fa3f)**: shape walks and knurls = `bin/walks.sh <last release> <full sha>` (public documents and knurls on ymini2, the five private ones on vibe2 as a mode-700 copy; the vibe2 half hasn't run yet: look at its first run). cand1223.sh calls it. shapes.py walk, knurl*.py, volpair.py, featspeed.py and ab5.py refuse to start on vibe; the old scripts are in bin/retired. maccand.sh takes the A/B's macOS CLI instead of building a second one; MACDIFF counts 191 documents.

**2. Hosts**
- **vibe2**: 30 GB, no swap. No second memory-heavy job of mine while both land slots test; nice 19; only the 05:00 checks go ahead. A run of mine that ends with SIGTERM was stopped by the memory guard: start it again. Paused there: my assembly runners (section 1); then rerun **asm-hinge-live**.
- **spark**: replays run 6 apps at a time (DECISIONS ed7cd66965; compat/uishards-part.sh does it by itself there; vibe2 3). A take that differs while a build ran beside it is replayed before it counts. Since 23:50 its lanes take takes from one shared list, longest first, and bin/uip-pack.py puts takes over 1,000 steps in tickets of their own, six side by side (lead); tested with a stand-in runner only: look at the first real part (lit1222 or sample-3).
- **This server** also runs live2's browser: anything of mine that can grow runs as a unit with MemoryMax and MemorySwapMax=0 (19:20: my knurl took 11.6 GB and cost live2 two takes). NOSHAPE_BOOL_FALLBACK=0 keeps OCCT out of a Boolean test.

**3. Running units**
- **The release's units**: section 1.
- **lit1222** (done 02:51 on 08003bb2be: 6 of 13, 910/1012; sent to skasm). After the cut: rerun sketch-mirror-box-select and ev1214-sketch-three-lines-selected-toolbar-coincident on the first green with skasm's batch a07643bb, then tick the rows that match. sn152-near-horizontal waits for 6f18f21ee4, the hm1220-zreach preach-36 takes for 8cbd762f69 (rim branch, sha in the relay; their start tooltip is the recording's). hm1222-userflow5 s178 is an open P3.
- **qa-sample-spark / qa-samplerest-spark**: done (09:34), suites/sample-1222.
- **qa-uflow-watch**: USER-FLOW-1 and -4 on each green whose code or takes changed (231/231, 534/534), -5 with its start copied (221/249), -3 only when vibe2 is quiet until psui's 0a30895930 is green (then drop its own rule from uflow-watch.sh), all but 3 per candidate. One loop only. 12-22 23:54: its run on vibe2 was stopped for load 79 (counts as HOST BUSY); it tries again when the load is under 24 twice. 
- **qa-parity1222** (assemblies, exchange, then the export score; PARITY1222-DONE).

**4. Waiting for others**
- **hooksnap s629 / s649**: 8482f3e686 does NOT fix them (green 751cc13dc0: t1 648, t2 650 of 668, as v0.4.109). skasm sends the sha for s629 -> replay both takes; s649 waits for live2's SLOT-RIM-DRAG. Open until my replay matches (lead).
- skasm: e638462613 (hooksnap s629) and 72dae78d2c (sk547 s14) are on skasm-next: replay hooksnap t1, t2 and sk547-line-rubber-hover-mid when they are green.
- psui's three drawing takes (tolerance-max, -min, text-above-below) and its branch fixes 16f6697118, 4f8ceb8d1c, 32bdb6767c: rescore when landed. Also drw-ordinate-reset-menu and drw-revision-table-hide-callouts-ok on a green with c7dcf45f96 and 6558af553c.
- bool: KNURL-10X71-CP30-FAILS (last good v0.4.52, first bad v0.4.53, first suspect 6f2fe7b9e9). skasm: ASM-SLIDER-FILLET-ORIENTATION-BACK is verified and closed. core: #43 / #47 volumes -> walk the saved impeller again (bin/i43shapes.sh <sha>).
- live2: retakes in REQUESTS "qa 12-22 19:48" (check the entry is still there: its save dropped the first one) and the three doubtful sketch recordings; replay each when it lands. Append to REQUESTS with >>, never rewrite it. **KEEP-TOOLS-SEED-STALE**: live2 corrects 13 Boolean takes (its c5566261); replay them when that is on main; until then they aren't counted against us (lead 20:47).
- **Drawing takes**: 414 of 417 scored or matching (the 7 never-scored ones match, 89 of 89 states, four after evening out the tab's name; SCORE not updated for them yet).
- **Before the roll**: suites/parity-1222/roll-first.list (11 ev1212 takes of two old verify units that could never fire; stopped 12-22).
- **Then the roll**: `bin/uip-run.sh <run dir> roll <list> roll` (45 min parts, only when the slot is idle): first the 2,526 "not run" of
  suites/1208-0625-4c486a54/uip.log, then takes without a result, then the oldest (suites/uip-results.json: result, green, time per take).
- **uiscore.sh** (12-23 03:55): each replay keeps its own copy of its takes on vibe2; before, another run of the same takes ending first removed them ("no scenario file").
- **"Not measured" is never a pass** (lead 12-22; docs/TESTS.md; old copies in /root/qa-scratch/bak-1222): the gate scripts hold on anything missing. cut-verdict.sh wants at least 194 (okerr)
  and 190 (macOS) documents: if a document is removed on purpose, lower those counts.
- **A build of an old commit on the Mac** never goes into agents/qa-bisect's folder from another tree: old file times would leave stale code in the next candidate CLI. Own folder, target cloned
  with `cp -cRp`, both removed after (bin/impab.sh).
- **Queue time and limits**: a time limit around a Mac or vibe2 slot run also counts the wait. uiscore.sh, abmac.sh, abymini.sh, featymini.sh and cand1222b.sh have longer ones now; maccand.sh's build is still 2 h.
- **T2 of 12-22**: every failure triaged by side (ours, the reference, the test) in TICKETS "qa 12-22 05:20"; a ticket says the side before its priority (lead). P1:
  EYE-BOLT-DIN444 (core), SPEED-KNURL-DECLINED (bool). The two Fuse cases, replayed alone on spark, are invalid again (in the ticket).
- **spark** (DECISIONS): ~/bin/slot there is for replays, suites, gates and timing, one at a time; crate tests and builds go through `cargo` directly, outside the slot. No private
  documents, no speed numbers against other hosts. Its tunnel drops at times: start jobs detached there and poll for a file.
- Never source the Mac's ~/noshape-host/env.sh just to look around: it takes a ticket in the build queue and waits. Read ~/noshape-host/slotq and slot1.d/pid instead.
- nightly.sh waits for an active qa-cand* unit until 05:00, then skips the night (12-23 was stopped at 05:32: no row).
- vibe2 ~/qa-rel keeps 0.4.109 (compat reference until v0.4.110 is out), 0.4.108, 0.4.107, 0.4.89, 0.4.43 (hat15). ~/agents/qa-bisect was removed 12-22 (lead); a compat check builds its CLI there again.
- SCORE rows never repeat (bin/score-row.py: a run in the table or older than its last row = no row / "not measured").
- SCORE.md: nightly trend-break note at 12-22 landed (20e1dc3414).
- **vibex9 GONE for good (lead 12-21 19:3x, DECISIONS)**: every qa route is vibe2 via ~/bin/slot, timing on the Macs (tlock). Done:
  compat-check.sh H9=vibe2 (one slot ticket); relstatus.sh all docs one slot ticket; cut-verdict.sh A/B rows marked m=1 go to abmac
  (Mac), Linux side vibe2; compat-loop3.sh starts bin/maccand.sh per checked candidate (qa-mac-compat stopped); uflow-watch runs once
  per new candidate (cut-pin or cut-pick), after its compat check and MACDIFF, on the newest green (uis-q -> vibe2 slot; restarted); uipparts.sh default vibe2 ~/bin/slot; nightly.sh saved
  docs = vibe2 ~/qa/corpus (vibex9's ~/qa-parity/saved is lost). Baks *.bak-1221. Main's watcher: light (T0) on vibe2.
- 09:05 ALERTs closed (bis1221 on ymini): cli-delete-crash Fillet 3 = core 7525043671 (live ev1214), cli-suppress-stall Mirror 10 =
  psui 4406b37d03 (live missing-sel-1210); both in compat/accepted.txt.
- Cut tools: compat/cut-pin (full sha, < 6 h) pins the candidate (used 12-21: a cut-window check skips the corpus, so a newer green
  checked then is a COVERAGE NO-GO); removed after the verdict. abmac-rest.sh's ymini half needs the CLI on ymini: when it reports
  "not on ymini", rerun the rows with bin/abrest3.sh (ymini2 only). bin/prelr.sh <LR> prebuilds the macOS LR CLI for abmac.
- **Worktrees (DECISIONS 949dbaaabf, max 3, done 12-21 05:53)**: qa (handoff/docs, read-only git queries), qa-uip (replays,
  suites), qa-bisect (every release-CLI build: compat-check vibe2, abmac/abymini/prelr ymini, maccand ymini + vibe2; checkout +
  build under /root/qa-scratch/qa-bisect.lock). MACDIFF per candidate: bin/maccand.sh (from compat-loop3).
- **USER-FLOW-1 closed**: 2/2, 462/462 on fff2016908 (psui, skasm, bool fixes). Regular runs: unit qa-uflow-watch (bin/uflow-watch.sh):
  every hm*-userflow* take once per cut candidate (compat/cut-pin); a take in compat/uflow-match.txt that stops matching -> qa-alerts REGRESSION. 25db42c32e: 462/462.
- **USER-FLOW-2** (f2325a0e8b; hm1221-userflow2--t1/t2, 317 states each): first count on green 05ceaf5c1f **221/317 x2** (sent
  12-21 07:3x): skasm s52 HORIZONTAL/PERPENDICULAR, s85 fillet R5->R3 moves the wrong line (-> s100 measure, s205 Chamfer FACE/EDGE);
  psui s19 tooltip, s68 Horizontal hidden (toolbar overflow), s306 features.related; s287 Mirror ruled known. skasm ef2639c8 fixes
  s52/s85/s100/s205 (299/317 on its branch): unit qa-uis-z*51uflow2b recounts on the first green holding it -> lead, skasm, psui.
  qa-uflow-watch replays it once per cut candidate. Per-step: bin/stepkeys.py tests/ui-parity/live/<take>.json <out json> (scored keys
  only: those in score-local.log "differences by key").
- crash979-before-shell Shell 1 "slower than 0.4.89" (cut alert, vibex9 load) CLOSED: ymini2 tlock 3 pairs, released 0.4.89 22 ms vs
  main 35 ms (bin/featy2.sh <shaA> <tagA> <shaB> <tagB> <kind> <doc> [runs]; old trees can't build on the Mac: use the released CLI).
- **Open, waiting on owners (no rerun until asked)**: psui hovsk3 s354 (POINT-ROW-DELAY 5e4014b781 on main), slot3 s193; live2 pointpick s842 retake.
  skasm's (snapk2, sktools3 cparc/intersect/use, unwake) all match on its own spark replay of 21e0728b44's sketch code (t1 each); skasm updates the tickets and replays 97 more sketch takes itself: don't queue those.
- Old unit qa-uis-z*45sktools2b still gated. uis-q's last arg = number of takes; its ERE must match whole take names.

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
- Speed: mac/opentime.py, mac/modeltime.py (vibex7 copies in ~/agents/qa-keep), bin/nightly-sum.py, mac/live-regen.json.
- Live's times (live 11-17): bin/livetime.py reads <models>/<doc>/live.jsonl: the last "fresh-copy" line (median of 3
  fresh copies) else "open-sum" (no timing_kind); per_feature_ms by name or featureId, mapped to names. The nightly rebuilds
  mac/live-regen.json from it (its 84-doc set kept; .kinds beside it) and the SCORE row says "live: N of 84 fresh-copy";
  speed-gaps.py uses it too. live is re-timing the ~30 slowest documents, so live's totals move: the knife 408 -> 622 ms.
  livetime.asm_open(<doc dir>): live's "assembly-open-solved" (open_solved_ms, the assembly's tab clicked in the open
  document until the Instances (N) count is final; 5 of 24 at 14:20, e.g. corexy 6125 ms). Ours isn't timed yet: the
  assembly suite saves no documents (NOSHAPE_PARITY_SAVE is Part Studios only); decision asked of the lead 14:20. qa-w7-nightly restarted 11:29 to take it.

