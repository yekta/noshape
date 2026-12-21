# QA handoff (agent qa; current state only, updated 2026-12-20 19:5x)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (12-21 15:1x UTC)
Waiter: `bash /root/qa-scratch/bin/wait4.sh` (run_in_background, timeout 7200000; decode per Tools; re-arm after each fire; TaskStop
before re-arming after a unit-list edit). Counters: 1-4 SPD30REL/mac alerts/cut-auto compat/qa cut (qa-alerts), then NU units, NU+5
loop.log, NU+6 UIPDEPQ, NU+7 NETSTORE count (new compat run), NU+8 /root/green/SHA (new green), NU+9 abmac-holds. Every result and
PENDING line: /root/qa-scratch/scores-1212.txt. agent_status right before every message_agent; >200k -> PENDING line / lead relay.
- **17:00 CUT 12-21 (vibex9 DOWN since ~11:50; no watcher, no new /root/green)**. Lead rulings: a candidate = scheduled CI run green on
  all 3 OSes with EVERY test job on one sha (bin/tested-sha.sh now checks all jobs; CI fix 3ac862af from 15:17) + landed via queue.
  Candidate: **7cc0ab61** (CI 50800415966, all 15 jobs) IF its compat check (vibe2, started 14:05, full corpus) gives OKERR 0/194 vs
  0.4.106 by 15:45, else **25db42c3** (CI 50744575588; OKERR 0/194 vs 0.4.106, NETSTORE 7/7, MACDIFF 0/190 via bin/maccand.sh 14:17).
  7cc0ab61: MACDIFF 0/190 (vibex9 11:21) counts; NETSTORE 7/7. Unit **qa-cutab** (bin/cutab.sh, log compat/cutab-1221.log) writes
  compat/cut-pin at 15:45 (or when the check is done) and pre-runs the Mac A/Bs (abmac.sh on ymini2, now under tlock.py; CONFIRM rows
  from speedtab + cli-suppress-segv) into compat/abmac-rest-<sha8>.txt, which cut-verdict reuses. Hold only >= 20 % AND >= 0.1 s.
  16:50 timer runs cut-verdict on the pin (compat/cut-1221-1650.txt): send the lead GO/NO-GO naming the sha. macOS CLIs of v0.4.106 +
  25db42c3 prebuilt on ymini2 (bin/precut.sh). If cut-verdict stalls on vibex9 scp (crab, post-verdict, advisory), ignore it.
- **vibex9 outage handling**: compat-check.sh runs vibex9's part on vibe2 inside the same slot ticket when vibex9 is unreachable (auto
  revert); vibe2 ~/qa/corpus synced (127, md5 = ymini; c2-impeller-loft was stale, fixed). uflow-watch idles until vibex9 (lead: no
  replays on vibe2 meanwhile; core replays USER-FLOW-3). maccompat follows the watcher: use bin/maccand.sh <sha> for a candidate.
- **v0.4.106 out, GO 12-21 08:22** (cut from bb9200876c; 05:00 verdict GO on cd4a1cca, compat/cut-1221-0450.txt): 3-OS install
  3/3 + in-app Restart update 0.4.105 -> 0.4.106 3/3, document reopened (compat/rel-0.4.106-evidence). Baseline set: ~/qa-rel/0.4.106
  on vibex9 + vibe2, compat/rel-0.4.106-status.jsonl (195 docs), OKERR 0/194 vs 0.4.105. **17:00 cut: LR = 0.4.106** (15:45 check,
  16:50 verdict; mind the no-corpus window, use cut-pin).
- Cut tools: compat/cut-pin (full sha, < 6 h) pins the candidate (used 12-21: a cut-window check skips the corpus, so a newer green
  checked then is a COVERAGE NO-GO); removed after the verdict. abmac-rest.sh's ymini half needs the CLI on ymini: when it reports
  "not on ymini", rerun the rows with bin/abrest3.sh (ymini2 only). bin/prelr.sh <LR> prebuilds the macOS LR CLI for abmac.
- **Worktrees (DECISIONS 949dbaaabf, max 3, done 12-21 05:53)**: qa (handoff/docs, read-only git queries), qa-uip (replays,
  suites), qa-bisect (every release-CLI build: compat-check vibe2, abmac/abymini/prelr ymini, maccompat ymini + vibex9; checkout +
  build under /root/qa-scratch/qa-bisect.lock). qa-mac-compat runs maccompat.sh on qa-bisect (MACDIFF 0/190 on fff2016908).
- **USER-FLOW-1 closed**: 2/2, 462/462 on fff2016908 (psui, skasm, bool fixes). Regular runs: unit qa-uflow-watch (bin/uflow-watch.sh):
  every hm*-userflow* take on each new green (<= 3-hourly); a take in compat/uflow-match.txt that stops matching -> qa-alerts REGRESSION. 25db42c32e: 462/462.
- **USER-FLOW-2** (f2325a0e8b; hm1221-userflow2--t1/t2, 317 states each): first count on green 05ceaf5c1f **221/317 x2** (sent
  12-21 07:3x): skasm s52 HORIZONTAL/PERPENDICULAR, s85 fillet R5->R3 moves the wrong line (-> s100 measure, s205 Chamfer FACE/EDGE);
  psui s19 tooltip, s68 Horizontal hidden (toolbar overflow), s306 features.related; s287 Mirror ruled known. skasm ef2639c8 fixes
  s52/s85/s100/s205 (299/317 on its branch): unit qa-uis-z*51uflow2b recounts on the first green holding it -> lead, skasm, psui.
  qa-uflow-watch replays it on every green too. Per-step: bin/stepkeys.py tests/ui-parity/live/<take>.json <out json> (scored keys
  only: those in score-local.log "differences by key").
- crash979-before-shell Shell 1 "slower than 0.4.89" (cut alert, vibex9 load) CLOSED: ymini2 tlock 3 pairs, released 0.4.89 22 ms vs
  main 35 ms (bin/featy2.sh <shaA> <tagA> <shaB> <tagB> <kind> <doc> [runs]; old trees can't build on the Mac: use the released CLI).
- **Open, waiting on owners (no rerun until asked)**: skasm snapk2 s297 (SNAPK2 stack landed 12-21; rerun when skasm asks), sktools3
  cparc/intersect/use, unwake s46; psui hovsk3 s354 (POINT-ROW-DELAY 5e4014b781 on main), slot3 s193; live2 pointpick s842 retake.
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

## Hosts (12-16)
- vibex9: qa ui-parity suites, reruns, compat (release CLIs ~/qa-rel/<v>) via ~/qa-speed/bin/qaslot (parts <= 90 min, alternate
  with psui). ymini (12 cores): A/B timings + bisect builds (qa-bisect2), mac compat (qa-keep). vibe2: land queue (+ private docs).
  vibex7/vibex8 are gone.

## Expected userdocs differences (not regressions)
- dock B Govde 85/206/126 -> 83/200/122 since 61295b96f (Rib Round 1's tori one face each; accepted by the lead 11-20 15:0x;
  cut-verdict.sh skips exactly these two signatures).
- cut-verdict.sh (12-10, lead): any feature Ok in the LAST RELEASE (gh Latest, moves with each cut) and Error now, in ANY document
  (ticket, authored, user), is NO-GO naming the doc and feature, checked first. okerr.py compares compat/rel-<v>-status.jsonl
  (relstatus.sh <v>, once per release; cut-auto check starts it; needs ~/qa-rel/<v>/noshape-cli on vibex9 + vibe2) with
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

