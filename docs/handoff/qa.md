# QA handoff (agent qa; current state only, updated 2026-12-16 17:5x)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (12-16 17:5x UTC)
FIRST: re-arm the waiter: `bash /root/qa-scratch/bin/wait4.sh` (background, timeout 7200000; one at a time; after editing its unit list
TaskStop the old one; add a unit with sed `<last>; do` -> `<last> <new>; do`). Output: line 1 SPD30REL-DONE, 2 Mac alerts+fails, 3 cut-auto
' compat ' lines, 4 'qa cut' alerts, line N = unit N-4 of its `for u in` list (232 units, last qa-f29chk; decode:
L=$(grep -o 'for u in [^;]*' bin/wait4.sh | head -1 | sed 's/for u in //'); echo $L | tr ' ' '\n' | sed -n 'Np'), then loop.log,
uipdepq, NETSTORE count (a new compat run), GREEN. Notes: /root/qa-scratch/scores-1212.txt (tail = state). Last green 95328b3ef.
- 17:00 v0.4.102 cut SKIPPED (lead: bool's offplane gate failed, F29 P0 open). Target the 05:00 cut. The lead asked for a full compat +
  pinned verdict on main NOW so 05:00 re-checks only a delta (what the F29 fix and the shell-only re-gate change + the 5267 and
  fillet2-segv A/Bs vs v0.4.101 on ymini2 via bin/abmac.sh). Send the lead each NO-GO item as found, and the verdict.
- PRE-CUT COMPAT of 69c6ca8c8 (unit qa-y2compat, bin/compat-ymini2.sh 0.4.89 <full sha>, log compat/y2-69c6ca8c.log): 190 shared docs
  done on ymini2 (released 0.4.89 macOS CLI from the release assets vs 69c6ca8c's macOS release CLI; macOS == Linux, MACDIFF 0): 29 DIFF,
  all as fe24d1e9's except c2-impeller-loft F29 "Fillet Stevenrohr zum Halter" Ok -> Error 'Select edges or faces to fillet.' (bool's P0,
  reported). 17:16 it took qa-compat.lock: builds the Linux CLI (vibex9, writes noshape-compat-cli.sha), private docs on vibe2 via slot,
  netstore, COMPAT-DONE in compat/69c6ca8c.txt, then cut-verdict (CUT_G=69c6ca8c CUT_P=0.4.89 CUT_CI=watcher, alerts in
  compat/69c6ca8c-verdict-alerts, output compat/y2-verdict-69c6ca8c.out). When done: send the lead the verdict + any private-doc diffs
  (12 dock/AppleWatchDock Warning->Ok rows are known from fe24d1e9).
- Speed: 6 docs >= 20 % slower than 0.4.89 A/B'd vs v0.4.101 on ymini2 (compat/y2ab-69c6ca8c.txt): none past the hold rule (worst
  cli-fillet2-segv 1.70 -> 1.86 s x1.09). Per feature (compat/y2feat-69c6ca8c.txt, featall 0.4.89/0.4.101/69c6ca8c): reported to the lead.
- F29 FIX 804375cab4 (lead 17:2x): unit qa-f29chk (bin/f29chk.sh) builds its macOS CLI on ymini (after the bisect's build, qa-bisect2.lock)
  and regenerates c2-impeller-loft (corpus copy) by 0.4.89 vs 804375ca on ymini2 -> compat/f29chk-804375ca.txt "F29 OK" / "STILL DIFFERS".
  Report to the lead (part of the pre-cut delta).
- BOUNDARY-SURFACE bisect (unit qa-bsbis, bin/bsbis.sh, compat/bsbis-1216.txt): c2-surf-workshop-singularities "Boundary surface" 233 ms
  (0.4.89) -> 1072 ms (0.4.101 / 69c6ca8c), same result (a9bf ruling: P0 non-blocking, owner core). Not 0a47f3e0a1 (12-13; its parent is
  1044 ms). 12-10 ce0b3a6871 237 ms, 12-11 17:17 924a5fa1d5 408 ms (an intermediate step: there may be two); slow = >= 600 ms. On
  BSBIS-DONE: file a P0 TICKETS row for core with the commit, our ms and live's time; then tell core (212k at last check: PENDING if >200k)
  and the lead. Live's time: REQUESTS row 12-16 (live/qa/singularities-bsurf-1216); live2 was 239k (PENDING in scores-1212.txt).
  Target (lead): our result without the extra ~840 ms, whatever live takes. My 06:34 "vibex9 noise" call on it was wrong.
- 16:50 auto-verdict timer paused for today; qa-cut-1650-rearm recreates qa-cut-1650 (cut-auto.sh, 16:50 daily) at 17:05. Verify
  `systemctl list-timers 'qa-cut*'` shows qa-cut-1650 again.
- emptyq2 rescore: qa-eqresume now waits only for vibex9 5-min load < 12 (was ~49), then UIP_RESUME=1 uip-emptyq2.sh <dir> 13 (part 14).
  On "EMPTYQ-DONE ... m of 4449 match": report to the lead.
- 12:28 alert c2-surf-workshop-pipe Boundary surface Top/Bottom Ok -> Info CLOSED as parity (live INFO, live/core/pipe-bsurf-1210).
- abmac.sh 12-16: ab5.py's scratch now under ymini2 ~/noshape-host/agents/qa-cut/home (it had written ~/tmp/qa, outside noshape-host).
- Open P0 SPEED-FILLET2-SEGV-SLAB-PAIRS (bool): close when a green carries offplane and an A/B on ymini2 (fillet2 + bop vs v0.4.101) holds.
- TIMING RULE (lead): no timing on vibex9; time on ymini2 inside its slot (env.sh), held alone; ymini builds only. ymini2 dirs
  ~/noshape-host/agents/qa-cut/{cli,rel/0.4.89,walk,home}. CI: a run's real commit is bin/tested-sha.sh <run>, never headSha.
- ymini qa-keep/docs chmod -R a-w (190 docs + sidecars); maccompat.sh refuses < 190. Worktrees in use: qa, qa-bisect, qa-bisect2, qa-mac,
  qa-suite, qa-uip.
- PENDING messages: psui uipv-psuiaa 8/11 (e994832052); live2 (singularities Boundary surface capture).
- Open: session-sketch-2 s97 waits on live2. Verify queue: qa-v-boolapp, qa-v-matvar, qa-v-psuifix2, qa-v-csink; live2 score queue.
- Accepted: cli-suppress-segv Shell 2 Ok->Error (da69d11dd5); Fillet 4 'Could not fillet smooth edges.' (lead). v0.4.101 is the last release.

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

