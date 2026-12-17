# QA handoff (agent qa; current state only, updated 2026-12-17 16:52)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (12-17 16:52 UTC)
FIRST: re-arm the waiter: `bash /root/qa-scratch/bin/wait4.sh` (background, timeout 7200000; one at a time; after editing its unit list
TaskStop the old one; add a unit with sed `<last>; do` -> `<last> <new>; do`). Output: line 1 SPD30REL-DONE, 2 Mac alerts+fails, 3 cut-auto
' compat ' lines, 4 'qa cut' alerts, line N = unit N-4 of its `for u in` list (242 units, last qa-flow1217; decode:
L=$(grep -o 'for u in [^;]*' bin/wait4.sh | head -1 | sed 's/for u in //'); echo $L | tr ' ' '\n' | sed -n 'Np'), then loop.log,
uipdepq, NETSTORE count, GREEN. Notes: /root/qa-scratch/scores-1212.txt (tail = state).
- v0.4.102 (eef2f8b13c, published 08:13): release smoke GO sent 10:5x; lead closed it. Logs compat/rel-0.4.102-{install,mac,speed}.txt/.log,
  Windows evidence compat/win102/summary.txt. Smoke scripts: bin/rel0102.sh, mac0102.sh, rel102spd.sh (speed vs the last release on
  ymini2 with both released macOS CLIs, flags A/B'd by abmac.sh: no timing on vibex9), vfui102.sh (app variable follow: vf102 takes in
  suites/vf102/takes; Show dimensions has no recorded state, so a frame compare; + glyph baselines on the last release and green).
  For the next release copy these four with V/P bumped; rel0102 deletes its local download, so later steps re-download.
- 17:00 CUT HELD (lead 16:5x, NO-GO on 800b8f77). Fresh GO -> the lead cuts OFF-TRAIN. Needs: (1) core's fixes for P0
  DOCK-SMOOTH-FILLET-FAILS (dock/AppleWatchDock B - Cakil Tasi › Halka Round + USB Pencere R Ok -> Error vs v0.4.102) and
  DELETE-GPF-CHAMFER-SHELL-OKERR (cli-delete-gpf Chamfer 4, Shell 5; to bool if the batched Shell) landed and green; (2) a clean speed
  A/B (lead: no waiver; quiet host or same-run relative). The 16:50 cut-verdict.sh (pids under qa-cut-1650) runs the A/B itself once
  vibe2's build slot frees (compat/build-ab-800b8f77.log, cut file compat/cut-1217-1650.txt; one-pass 187/196 flagged under vibex9 load
  38). On a new green with the fixes: run `bash bin/cut-auto.sh check` then `bash bin/cut-auto.sh` (verdict) by hand, send GO/NO-GO.
- dim-reshape DONE: SKETCH-DIM-RESHAPE closed (live does the same); hm1217-dr-a/b/d 6/6 on green e2f6f7404c after live2's dr-b retake.
  hm1217-flow (retake 520bfd5c) 0/2 on green 603c0000c1, variable follow matches; psui chasing the rest (rr10 replay).
- psui P1 NORMAL-TO-RECENTRE (`n` re-centres on the sketch box; psui's fix in test), UIP-CLICK-PIXEL-TOL on hold behind it,
  START-VIEW-SCALE P? (4 zoom rows). Rows: vibex9 ~/tmp/qa/clickoff-rows.jsonl, ncam-rows.jsonl (bin/clickoff.py). core P2
  IMPELLER-FILLET-ANSAUG-ERROR (PENDING: tell core after its compaction).
- emptyq2 (qa-uip-emptyq2, vibex9, part 13+, no part 15:50-17:30): on "EMPTYQ-DONE ... m of 4449" report to the lead.
- Glyph takes hm1216-goff-del / -gconc-glyph differ on v0.4.101 and v0.4.102 alike; green 30e6c2004 matches gconc, goff-del at s106
  (skasm's OFF-row work).
- bool's Part 5 live compare: CLOSED (lead skipped delete-crash-topo-1217; bool cuts a minimal repro if ever needed).
- Tonight's nightly timing skipped (its vibe2 slot hold cancelled for rc102; lead OK). SLAB-PAIRS closed (301e8e9396).
- v0.4.102 RE-CUT 2e9ab73274 (release/v0.4.102 from main 99691e406f; CI 49906888530): GO SENT to the lead 23:03 (unit qa-delta102,
  bin/delta102.sh; compat/delta-2e9ab732.txt, compat/2e9ab732.txt, compat/2e9ab732-verdict-alerts). A/Bs vs v0.4.101 on ymini2: 5267 1.21->1.21,
  fillet2-segv 1.66->1.66, delete-crash 1.47->0.87 s. Same 29 DIFF docs as 69c6ca8c; F29 gone; delete-crash Part 5 72/159/92 (bool 2ca95d1513,
  same vol). Private docs as before; NETSTORE 7/7. CI failed on macOS only in kernel_robustness::a_shell_among_tiny_steps... (bool checking):
  a test-only cherry-pick keeps the GO; a new sha = rerun delta102.sh with G changed (compare vs compat/2e9ab732.txt).
- 69c6ca8c final verdict SENT 21:16 (NO-GO only F29, fixed). qa-y2priv stopped before its per-feature pass (superseded).
- SPEED-FILLET2-SEGV-SLAB-PAIRS: ymini2 A/B holds on 2e9ab732; close once a main green carries c7460c7ba9 (3a8a86f7f does not).
- cut timers qa-cut-0345/0450 still run cut-auto on the latest main green.
- RULE (lead 18:5x): release CLIs build on vibe2, never vibex9 (earlyoom SIGTERMed our thin-LTO rustc link at 17:50, 9.9 % mem free);
  compat-check.sh BH default and cut-verdict.sh rebuild now vibe2 (backups .bak-1216 / .bak-1216c), copied to vibex9 with .sha.
- BSURF-TANGENT-SPEED (core) is P1 (562b1ad41e): 84cda66bff 415 -> 1176 ms, live 1370 (live/core/boundary-regen-1216); lead routed it to
  core. qa-bsbis2 stopped (smaller 237 -> 400 step not pursued, below live).
- emptyq2 rescore RESUMED 19:53 at part 14 (qa-uip-emptyq2). On "EMPTYQ-DONE ... m of 4449 match": report to the lead.
- 16:50 auto-verdict timer paused for today; qa-cut-1650-rearm recreates qa-cut-1650 (cut-auto.sh, 16:50 daily) at 17:05. Verify
  `systemctl list-timers 'qa-cut*'` shows qa-cut-1650 again.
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

