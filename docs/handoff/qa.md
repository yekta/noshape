# QA handoff (agent qa; current state only, updated 2026-12-03 11:4x)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (12-03 13:0x)
**STATE 12-06 16:0x** (pinned account; scratch log /root/qa-scratch/state.md). Waiter: `bash /root/qa-scratch/bin/wait4.sh`
(run_in_background, timeout 7200000; re-arm after EVERY fire or session restart). It prints a diff of: line 2 cut-auto "compat", 3 "qa
cut" in qa-alerts, 4-6 units qa-depq/qa-v-07fd/qa-relbase, 8 UIPDEPQ-RUN count (a depth run ended: score it), 9 NETSTORE lines in
compat/*.txt (a compat loop check ended: read compat/<sha>.txt).
- 17:00 cut: the 15:45 check picked beb9d452 (compat already done 15:20 vs 0.4.87: user docs SAME, NETSTORE 7/7). Verdict line at 16:50
  in /tmp/lead/qa-alerts (cut-auto.sh -> cut-verdict.sh). Baseline is 0.4.87 (rel-baseline.sh fixed: the vibex9 install now runs after
  the download). The NETSTORE known-fail exception is GONE from cut-verdict.sh (core 881051cf39 verified 7/7): any NETSTORE fail holds.
- Compat split: compat-check.sh runs user docs + SPEED on vibex8 (qatime in 02-05 / 14-17, else qaslot), tickets/authored/corpus +
  NETSTORE on vibex9 (COMPAT_HOST). Private docs never leave vibex8 / local.
- Depth loop qa-depq (bin/uipdepq.sh, every 30 min): batches 137-399 that have a live recording (takes() filters on
  tests/ui-parity/live/<take>.json) and are not in suites/uipdepq-1204/done.txt. Scored and filed today: run-2326 (3bbfbee855), run-1108
  (8c67b316ed; 189 takes lacked recordings: live told, removed from done.txt, list norec-1108.txt), run-1449 (ad1c627a7f). Score a run:
  grep "^[a-z]+[0-9]+-...: step" uip.log, bin/uipwhy.py <run> <take>, bin/uipat.py <run> <take> <step> <key>; file one section per run.
- qa-redo-417 (bin/redo-417.sh): live's batch 417 re-records 19 takes under the same names (dg390 x6, er387 x2, exp377-sketch-dxf,
  ks374-fillet x8, hs363 x2; leftover Fillet radius); once in a green it drops them from done.txt so qa-depq replays them.
- qa-v-07fd (bin/v-07fd.sh): once qa's wr212-ushift/vshift take fix (queued from worktree qa) and core 07fd7061 are in a green, re-takes
  sp209-face-extends, -face-two-tools, -split-twice, wr212-target-top, -ushift-5, -vshift-5 on vibex8 -> suites/uipv-07fd-1206.out;
  mark FEATURES-208-215 / WRAP-212 parts, tell core.
- Verify backlog: WRAP-POSITION-FIELDS (wr83, core 925fbec04b) and SKETCH-TEXT-STYLE-MEMORY (tx186/187) were not in run-2326; then the
  ~280 TICKETS "to verify" rows, newest first. Nightly speed window: qa-nightly (bin/nightly.sh) on vibex8 02:00 with x8-hold.sh.

Re-arm the waiter first: `bash /root/qa-scratch/bin/wait4.sh` with run_in_background, timeout 7200000. It exits on a change in
SPD30REL-DONE, ' compat ' lines in the loop log, 'qa cut' lines in /tmp/lead/qa-alerts, the state of units qa-cutfix / qa-mmcheck2, or suites/loop.log's line count;
re-arm after every fire (stop it first, then re-arm, before changing its unit list).

0. **Measure check**: rerun 2 (21:17, green 68d2e78bc) 19/20 (mm/cmp.txt; run 1 mm/cmp-1449.txt 17/20). Only mmq-07 is left: the
   runner (Parts list row "Part 1" not wheeled in; psui RUNNER-ROW-SCROLL-SHELL, c2f2cf6fdb). Once psui names the fix: rerun
   bin/mmrun2.sh as a unit (change has() to its subject) for 20/20.
1. **Depth 123-124 DONE** 18:2x: ec123 0/11 (all on FRAME-PROFILE-NAME s3, raised P1), sh124 9/13; TICKETS 1e88dad9bc, lead told
   (psui told 19:5x). **Depth 125-126 DONE** 19:5x: oc125 5/13, gu126 13/15; TICKETS edb6384c0b (core 4, psui runner row), told.
   127-132 not on main at 19:5x: once green has them, `systemd-run --unit=qa-dep125b -E HOME=/root -E PATH=$PATH bash
   bin/uipdep125.sh` after changing S= to suites/uipdep127-<date> (the takes regex covers 125-132; drop 125/126 from it).
   Cut: bool's fix 9bed2cb07a is queued. Unit qa-cutfix (bin/cutfix.sh) waits for the compat loop's first checked green that has
   it, re-runs featroll and ab-feat against 0.4.83, and ends with CUTFIX-DONE in compat/cutfix.txt. Then send the lead the v0.4.84 GO/NO-GO.
2. **Sketch pick matrix DONE 13:56** (30/30 vs live; bin/pmhit.py infers live's per-click hits, its empty click doesn't clear): TICKETS
   2fd80bb58d + a6368a1279, section "qa 12-03 12:5x: sketch pick matrix" (psui: PS midpoint reach, PS arc 7 px, face over hidden
   edge; skasm took CIRCLE-REACH-7PX, widened to ellipse + line, and OPEN-PART-POINT-PICK). Lead + skasm told. When an owner names
   a fix: rerun qa-pm (bin/pmrun.sh) and compare pm/sum.txt with pmhit.py.
2b. **Core fixes rerun DONE** 18:1x: 38/48, 21 up, 11 rows [x], 5 new (4 psui Tag, 1 core); TICKETS b8a9b54980, core + lead told.
3. **Compat loop** (qa-compat-loop = bin/compat-loop3.sh 0.4.83 since 11:15, out compat/loop3-0483.out; v0.4.83 published 10:23): every 5 min it picks the newest
   main commit whose ci.yml run is T1-green on all 3 OSes, builds its release CLI on vibex8 (bin/compat-check.sh, qa-bisect
   worktree, ~/qa-speed/bin/noshape-compat-cli, under qa-scratch/qa-compat.lock) and checks user docs, hat15, ticket docs,
   authored docs and the corpus against vibex8 ~/qa-rel/0.4.83/noshape-cli. Output compat/<sha8>.txt (COMPAT-DONE), last
   compat/last-checked = e46739b2. CI 72fc9ceff (03:33) FAILED, so nothing newer is checked yet. Feature changes alert to
   /tmp/lead/qa-alerts unless listed in compat/accepted.txt. Its timing is ADVISORY: no speed alert without a qatime A/B.
   New release: bin/rel-baseline.sh <v> (downloads the CLI, SHA256, restarts the loop on it); confirm the release on the
   ticket docs the lead names.
4. **Cut timers** qa-cut-1545 (check) / qa-cut-1650 (verdict) today, qa-cut-0345 / -0450 tomorrow: bin/cut-auto.sh picks the
   newest 3-platform green (compat/cut-pick), runs its compat check, then cut-verdict.sh writes one "HH:MM qa cut verdict:
   GO/NO-GO ..." line to /tmp/lead/qa-alerts (log compat/cut-auto.log, table compat/cut-<date>-<hhmm>.txt). The waiter fires
   on it: read compat/<sha>.txt, then send the lead one line (GO/NO-GO, commit vs release, speed, anything non-blocking).
   Corpus differences don't block; check them against core/bool commits since the release (git log -- crates/brep crates/kernel
   crates/model-core/src/regen patches). Last: v0.4.84 GO on 6e52fe552d (12-04 15:4x, compat/6e52fe55.txt + sweepfix.txt).
   Both blockers bisect to bool's 0d546991f3 (bool fixing forward, told 17:1x): bop-pairs-cli-segv-152 Shell 3 6.8 -> 30.2 s
   (P0 speed; vibex8 ~/tmp/qa/ab-bop.jsonl) and cli-suppress-segv Draft 10 Part 1 71803.6 -> 70955.9 mm3 (bin/bisect-draft.sh,
   bin/featroll.py). cli-shell-gpf 112 -> 91 faces is intended (992bd44165). NEXT: GO/NO-GO on the first 3-platform green
   with bool's fix (re-run featroll + ab-feat.py on both docs).
5. **qa-tabwatch** (bin/tabwatch.sh, guard for the fixed P0 DOCK-TAB-SWITCH-TRAILING-FRAMES): lead 12-03 07:2x: triggers only on
   psui commits on main since 07:27 touching crates/app/src/tab_thumbs.rs, crates/app/src/workspace.rs, crates/app-core/src/
   {tab_thumbnail,start_thumbnail,ui}.rs, once green holds them -> bin/tabrel.sh <green> (release build, A/B vs v0.4.53 on
   vibex7 display :672, private dock copy). Alert line "qa dock tab return ..." per run. Last: 601dbed6 89-92.5 ms median vs
   v0.4.53 93-93.5 ms; live's tab switch 2.3-2.7 s. Report only a regression (>= 20 % and >= 100 ms over v0.4.53).
6. Other units left running (not mine to touch without a reason): qa-suites (bin/qa-suites-loop2.sh: full suites every 4 h,
   yields to active depth reruns; stop with touch suites/stop; next 13:29 (QA_FIRST). 11:3x: it had not run since 12-02 15:12
   (an interrupted checkout in qa-suite; fixed with checkout -f); a run that does not finish now writes "ABORTED <why>" to
   loop.log and qa-alerts), qa-w7-nightly, qa-index-daily, qa-xvfb110 (12-06 16:4x: the two 11-20 waiters stopped; uipparts.sh and
   uip-verify-d.sh stop their Xvfb displays and shards by trap on exit, DECISIONS bb26bfe85b).

## Done 12-03 (reported)
- 11:3x UI-DUMP-SKETCH-MEASURE-PANEL to psui (3dabb3f07b); full suites dead since 12-02 15:12 found and fixed (lead told).
- 10:1x tc66 verify: core 499a87d55a fixes TRIM-CURVE-EXTEND-EMPTY-RED ([x] 9338f706a8); next diffs to psui CHIP-NAMES-CURVE-VERTEX, PRESELECT-TRIM-CURVE, core TRIM-CURVE-FAIL-FIELD.
- 09:3x depth 107-115 first run 72/108 (2680/3042): TICKETS 1bed3bfd17 (psui 20 takes, core 16); psui, core, lead told.
- 04:50 cut verdict GO e46739b2 vs 0.4.82 (user/ticket/authored SAME, SPEED OK). 03:45 check c814637e: corpus britatap
  12/21/11 -> 14/25/13 = core's intended 0dbd7a4e26.
- Add-button rerun (24 takes, app 601dbed6c, suites/uipaddbtn-1202): psui 1bac57294f verified, 2/24, 388/740 states; TICKETS
  0d15289dd2 (psui ADDED-ARRAY-ITEM-SUMMARY-AND-FIELDS, ADDED-ARRAY-ITEM-FOCUS; core ADDED-ARRAY-ITEM-EMPTY-QUERY-ERRORS).
- Re-times on 601dbed6c's release CLI vs 0.4.82 (qatime 5x A/B vibex8; bin/retime601.sh, ch3time601.sh, cptime601.sh,
  cpretime601.sh; compat/ch3time.txt, cptime.txt; TICKETS c749ac96a4): crash957 Chamfer 4 110 vs 203 ms (live 7); c2-curve-
  pattern-composite Curve pattern 1 852 vs 4418 ms (live 318), Replace face 1 18.5 vs 223 ms. The cp document is kept in
  vibex8 ~/agents/qa-keep/cp/src.noshape (~/tmp is pruned after 12 h: keep re-used inputs in ~/agents/qa-keep).
- 01:0x depth 96-106 + reseeded takes: 143/240, TICKETS ebf7f92de5. Disk: qa-scratch 15 -> 5.8 GB by exact name.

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
- Private documents (hat8, hat15, hat15b, the dock in ~/lead-private on vibex7/vibex8) only as mode-700 copies on that host,
  never a third host, never in the repo. Never print the Onshape credentials. No AI attribution.

## Hosts (12-03)
- vibex9: qa ui-parity suites and reruns via ~/qa-speed/bin/qaslot (3 apps per slot ticket, parts <= ~90 min); app builds
  copied into ~/agents/qa-uip/target. vibex8: compat (release CLIs ~/qa-rel/<v>, candidate ~/qa-speed/bin/noshape-compat-cli),
  qatime A/Bs (~/qa-speed/bin/qatime holds the host quiet), bool + skasm builds. vibex7: watcher + perf; qa's tab-return A/B and the
  02:00-04:05 speed window only. vibe2: land queue only.

## Expected userdocs differences (not regressions)
- dock B Govde 85/206/126 -> 83/200/122 since 61295b96f (Rib Round 1's tori one face each; accepted by the lead 11-20 15:0x;
  cut-verdict.sh skips exactly these two signatures). hat15 vs 0.4.43 always DIFFs (Fan Riser +5.83 mm³, STEP reference 51188.66 -> .65): known.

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
- Private documents (hat8, hat15, hat15b, dock in vibe5 / vibex7 ~/lead-private) only as mode-700 copies in ~/tmp/qa on a
  host, deleted after; never in the repo or tickets.

