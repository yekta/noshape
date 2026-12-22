# QA handoff (agent qa; current state only, updated 2026-12-22 17:09)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (12-22 18:55 UTC)
Waiter: `bash /root/qa-scratch/bin/wait4.sh` (run_in_background, timeout 7200000; `bash bin/fired.sh <task output>` says what fired and tails the logs; re-arm after each fire; TaskStop
before re-arming after a unit-list edit). Every result and PENDING line: /root/qa-scratch/scores-1212.txt. agent_status right before every message_agent; >200k -> PENDING line / lead relay.
One look at everything: `bash bin/st.sh [alert lines] [log lines]`.
- **v0.4.109 is out, GO given** (tag 45d5a88d12, from 72bd9719ef): installed, updated from v0.4.108 and restarted on all 3 systems (compat/rel-0.4.109-evidence). The user's snapping case matches in the published .deb: steps 120, 126, 327 on both takes,
  648 and 650 of 668 states (v0.4.108: 571 and 573); left: s529 (live varies), s629, s649. Its baseline (unit qa-rel0109, bin/relbase0109.sh) waits until vibe2's load is under 24 or 22:00, then okerr vs v0.4.108, REL0109-DONE.
- A CI run by hand: `gh workflow run ci.yml --ref main -f commit=<full sha>`, never --ref last-green.
- My assembly runner on vibe2 (rest-runs.sh, pid 1196398) is paused (SIGSTOP) since 17:35: when vibe2 is calm `kill -CONT` it and
  rerun **asm-hinge-live** (its ticket was stopped, so it will say NOT FINISHED).
- **vibe2 (lead 18:4x)**: 30 GB, no swap, load about 100 while two lands test (a land was stopped with SIGTERM at 18:12, most likely memory): **no second memory-heavy job of mine there while both land slots test**; new work at nice 19; only
  the 05:00 checks go ahead. Replays look at the load twice and again when their turn comes (uiscore.sh: "HOST BUSY", not measured, tried again). Running there: only the v0.4.109 baseline (nice 19). qa-compat-loop is stopped again (compat/stop-loop); start it after the cut:
  `rm compat/stop-loop; systemd-run -q --unit qa-compat-loop -p WorkingDirectory=/root/qa-scratch -E HOME=/root -E PATH=$PATH /usr/bin/bash bin/compat-loop3.sh 0.4.89`. **~/agents/qa-bisect stays until the candidate's CLI is built, then remove it** (lead).
- **6 apps instead of 3 on spark (lead 18:1x)**: suites/wide6, inside my rest-1 ticket, started 18:51: 12 takes 6 wide, then the same 3 wide as a control. Unit qa-wide6 compares both with the sample's 3-wide result: alert "qa cut wide6", suites/wide6/result.txt.
  **All 12 the same and under 14 GB without cache**: 3 -> 6 in compat/uishards-part.sh's callers (UIP runs: bin/uip-run.sh; spark only), tell skasm (tk.sh, xargs -P3) and psui, and the lead (DECISIONS says at most 3). Any take differs: stay at 3, name it to the lead. At 18:54: 4.3 GB, no build beside it (say so: untested together with a build).
  Then put compat/uishards-part.sh back on spark (the copy there has one extra line at the top that starts the test).
- **For the 05:00 cut of 12-23 (lead 12:0x):**
  - **By about 23:00: start a CI run by hand on the newest last-green's exact commit**, full checks after (pattern bin/cand1222d.sh with 195 documents). Green at 18:43: 6ac18a55f3, 4995e1ad80, 1061e08ee5, 3c48c01ad9, 37ec3617b1, skasm 644abf6a01 (its five changes: scores-1212.txt).
    Expected by then: core-vol, psui 351ba29f and its eight commits, maybe skasm's next stack and core's #43. **If skasm's stack is green by 01:00, start a second run on that green**; the newer one is released if its CI and my checks both finish in time. The verdict lists what it has that v0.4.109 doesn't, in plain words.
  - **The candidate gets, besides cand1222d.sh's checks**: `bin/shapes-run.sh 0.4.108 <sha8>`, the seven knurls again with volume and time (bin/knurl2.py; list below), c2-impeller-loft in compat/speed-parity.txt (4.98 -> 6.65 s).
  - **177824d958's full check is clean** (18:50): no Ok -> Error in two separate runs, no new slow document (cli-fillet2-segv and c2-surf-workshop-loft were already over in v0.4.109; the loft is 25 -> 33 ms on ymini, 7 of it a feature that failed before: no row).
  - **core's #43 (4473e627fa, parked/core-i43)**: core's parity log on ymini still shows #43 as an Error. Unit **qa-i43** builds that commit's CLI on ymini and measures the saved impeller after every feature: alert "qa cut impeller #43", compat/i43-shapes.txt.
    Send core and the lead #43 and #47 (live adds +33.75 and +130.98; ours without #43 adds 0 and +97.25). I asked the lead to keep #43 out of 05:00 until this is explained.
  - **ba70dc6466 is checked** (17:59): v0.4.108 (b79734155e) against 177824d958, 195 documents, 4,540 features, no Ok -> Error; only #38 on the saved impeller changed, Error -> Ok. The lead lifted the hold; the three impeller commits stay in.
  - **Shapes (lead 18:0x)**: every feature whose volume or face count differs from v0.4.108's goes in the report. On 177824d958 only the saved impeller (expected; #38-#42 within 1.6 mm3 of live) and britatap's Fillet 1 (+29 mm3, nearer to live; TICKETS "shapes after every feature").
    For the candidate expect also CORE-VOL's ten volumes and maybe #43; **anything else to the lead**. bin/shapes.py walks the rollback bar; bodies slower than 3 s are measured every 10th feature and at the end (NOSKIP=1: all). It needs that sha's CLI as vibe2's compat CLI and about 20 min on the local host.
  - core's impeller fix (queued as 7e4501a7): #38 and #47 get live's volume; only the impeller's #38-#47 differ from main, all closer to live. **Known slowdown, accepted by the lead, no hold**:
    4.98 -> 6.65 s in the release parity run on ymini2 (live 2.57 s); core works on the speed. After today's cut add `c2-impeller-loft|...` with these numbers to compat/speed-parity.txt (not
    before: it would also hide a slowdown in today's candidates) and name it in the verdict.
  - **Knurls**: on 177824d958 all seven bad ones are Ok with v0.4.71's volumes and face counts: tooth/helix R x H, s (v0.4.108): 45/30 12.5x10 CP30 15.5 (118); 25x50 CP12: 15/30 23 (254), 15/45 40 (failed), 15/15 9 (88), 30/30 24 (238), 30/15 15 (130);
    45/45 12.5x25 CP20 24.7 (411); this host was busy. Unit qa-knurls1222b still runs the 24th (R5 x 71 80/30 CP30, fails in every version) and repeats rows over 1.2x: suites/knurls-new-1222.txt, alert "qa cut knurls", KNEW-DONE. Then close
    SPEED-KNURL-DECLINED (or keep what's left), delete /root/qa-scratch/tmp-eye if the eye bolt row is closed too; bool only hears of it if one fails, differs or is slow.
  - USER-FLOW-5: 221/249 on both takes on green 02cc9b976f (17:29; causes in psui's handoff). USER-FLOW-1 not measured on 93e254d995 (vibe2's load was 88, both takes reached the time limit); qa-uflow-watch replays it on the next green.
  - USER-FLOW-4: 534/534 on both takes on green 8482f3e686 (SCORE updated). Unit qa-uflow-watch (bin/uflow-watch.sh, log compat/uflow-watch.log), rules of 12-22 15:3x (lead): USER-FLOW-1 and
    -4 on each green whose code or takes changed; every flow but 3 for each new candidate; USER-FLOW-3 only while vibe2 is quiet, once per candidate, until psui raises the time limit
    (UI-SCRIPT-WATCHDOG-LONG-TAKES: psui's 0a30895930, 3 s a step; on the first green with it drop `quiet` and flow 3's own rule from uflow-watch.sh). Alerts "qa uflow REGRESSION" / "NOT MEASURED" (a take that hits the limit is not measured, never a miss). Keep it one loop: two delete each other's takes on vibe2.
  - The user's snapping case (hm1219-hooksnap, reported steps 120, 126, 327) is replayed in the released Linux app from its .deb: units qa-snaprel-04108 (a trial and a comparison) and
    qa-snaprel-04109 (bin/snaprel.sh <version>, log compat/snap-<version>.log). Unit **qa-calmreplay** (bin/calmreplay1222.sh; only when vibe2's load is under 24) replays it on the green, which has skasm's arc radius fix 8482f3e686 (s629, s649), then the 7 drawing takes never scored: alerts "qa cut replay hooksnap1222 / drwk1222": tell the lead and skasm if that confirms it.
- **psui's fixes rescored** on green 3fa713d494 (13:08, suites/drwsort1222): drw-chooser-sort 21/21 (DRW-CHOOSER-SORT-ESCAPE closed), drw-sheet-ref-change-config 6/6; -config-caret 7/23 is the test.
  To rescore: drw-ordinate-reset-menu (7/12) and drw-revision-table-hide-callouts-ok on a green with c7dcf45f96 and 6558af553c (bin/uis-q.sh <tag> '<takes>' <n>).
- **Drawing takes**: 407 of 417, 4279 of 4312 states (suites/parity-1222/drw/all.score, less the ten drw-vprops-*-ok, whose recordings are wrong: live/drawing/misplaced-sheet-1222.json). The 10 left (TICKETS "qa 12-22 08:0x"):
  3 ours (tolerance-max, -min, text-above-below), 6 wait for live2's retakes (24 queued with the repaired recorder; replay them when they land), 1 is the test. The 7 misplaced-sheet takes that were never scored (their run was stopped 17:35 for vibe2's load) are in unit qa-calmreplay:
  doc-tab-menu-change-to-version, dr441-export-dxf, dr441-export-empty-drawing, dr441-insert-above-below, dr441-insert-diagonal, dr441-insert-esc-before-place, tm446-tab-menu-empty-then-view. psui sends the landed commit for its 3.
- **Done**: impeller (SPEED-IMPELLER, core), v0.4.108 vs v0.4.89 (FILLET2-SEGV-SHELL2-FAILS-SLOWER P2, bool takes it after the knurls and fuse cases; no further bisecting).
- **Parity run** (DECISIONS 0a87f948de; pinned green 44fd6cfae1; suites/parity-1222): models 164/189 documents, 2566/2681 features; the Mac's v0.4.107 timing is in SCORE. Unit
  **qa-parity1222** (bin/parity1222c.sh, run.log): assemblies (27, one slot ticket each) and exchange on vibe2, then the export score, ends PARITY1222-DONE.
- **Sample** (sample-1 read: 104 of 119, TICKETS "qa 12-22 17:40"; its 3 doubtful recordings are asked in REQUESTS and count as misses until live2 confirms; skasm's 451cdeb42b, not landed, fixes 4: replay those first when it's green; 1,160 takes): the "only when idle" run of 09:29 never started a take, spark's slot is never idle. Since 13:46 it runs in **ordinary slot tickets** (about 60 min each) on
  green **5cb14ec2fd** (not the parity run's 44fd6cfae1: owners get failures of today's code, d7b85d34a8's drag fix included). bin/sample1222.sh, units **qa-sample-spark** (own build first, about 90 min) and
  qa-sample-vibe2 (stopped 17:35: spark only). Two phases (lead 14:4x): suites/sample-1222/sample.log = the 296 sketch takes, rest.log = the 864 others
  (unit **qa-samplerest-spark**), one ticket each on spark; all.list = the whole sample. "fail"/"NEW" lines per part, end "sample DONE" / "rest DONE". wait4.sh fires on each part.
  **After each part**: failures by owner and cause to the lead, skasm, psui (lead 13:4x: their next work comes from it). **By hand after it**: the SCORE main row, the index row ("sample", rate ± 95 % margin, each area's
  margin, its green, no comparison with 12-08), land the sample list (sample/sample-2026-12-22.json; keep it for next week).
- **Before the roll**: suites/parity-1222/roll-first.list (11 ev1212 takes of two old verify units that could never fire; stopped 12-22).
- **Then the roll**: `bin/uip-run.sh <run dir> roll <list> roll` (45 min parts, only when the slot is idle): first the 2,526 "not run" of
  suites/1208-0625-4c486a54/uip.log, then takes without a result, then the oldest (suites/uip-results.json: result, green, time per take).
- **"Not measured" is never a pass** (lead 12-22; docs/TESTS.md; old copies in /root/qa-scratch/bak-1222): the gate scripts hold on anything missing. cut-verdict.sh wants at least 194 (okerr)
  and 190 (macOS) documents: if a document is removed on purpose, lower those counts.
- **Knurls**: done, the list is in SPEED-KNURL-DECLINED (7 of 24 much worse in v0.4.108, one of them fails). When bool's fix is on main, run those 7 on a green with bin/knurl2.py (first number is the
  RADIUS). Delete /root/qa-scratch/tmp-eye when the knurl and eye bolt rows close.
- **A build of an old commit on the Mac** never goes into agents/qa-bisect's folder from another tree: old file times would leave stale code in the next candidate CLI. Own folder, target cloned
  with `cp -cRp`, both removed after (bin/impab.sh).
- **Queue time and limits**: a time limit around a Mac or vibe2 slot run also counts the wait. uiscore.sh, abmac.sh, abymini.sh, featymini.sh and cand1222b.sh have longer ones now; maccand.sh's build is still 2 h.
- **T2 of 12-22**: every failure triaged by side (ours, the reference, the test) in TICKETS "qa 12-22 05:20"; a ticket says the side before its priority (lead). P1:
  EYE-BOLT-DIN444 (core), SPEED-KNURL-DECLINED (bool). The two Fuse cases, replayed alone on spark, are invalid again (in the ticket).
- **spark** (DECISIONS): ~/bin/slot there is for replays, suites, gates and timing, one at a time; crate tests and builds go through `cargo` directly, outside the slot. No private
  documents, no speed numbers against other hosts. Its tunnel drops at times: start jobs detached there and poll for a file.
- Never source the Mac's ~/noshape-host/env.sh just to look around: it takes a ticket in the build queue and waits. Read ~/noshape-host/slotq and slot1.d/pid instead.
- nightly.sh waits for an active qa-cand* unit until 05:00 before it takes vibe2's slot.
- vibe2 ~/qa-rel keeps 0.4.108, 0.4.107, 0.4.89 (compat reference), 0.4.43 (hat15). ~/agents/qa-bisect/target stays: every compat check builds its CLI there.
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
  0.4.89 stays the file-compat baseline. Baks *.bak-1210.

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

