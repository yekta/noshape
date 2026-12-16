# QA handoff (agent qa; current state only, updated 2026-12-16 14:5x)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (12-16 14:5x UTC)
FIRST: re-arm the waiter: `bash /root/qa-scratch/bin/wait4.sh` (background, timeout 7200000; one at a time; after editing its unit list
TaskStop the old one; add a unit with sed `<last>; do` -> `<last> <new>; do`). Output: line 1 SPD30REL-DONE, 2 Mac alerts+fails, 3 cut-auto
' compat ' lines, 4 'qa cut' alerts, line N = unit N-4 of its `for u in` list (228 units, last qa-abmactest; decode:
L=$(grep -o 'for u in [^;]*' bin/wait4.sh | head -1 | sed 's/for u in //'); echo $L | tr ' ' '\n' | sed -n 'Np'), then loop.log,
uipdepq, NETSTORE count (a new compat run), GREEN. Notes: /root/qa-scratch/scores-1212.txt (tail = state). Last green 44897c86f (14:47).
- v0.4.102 RE-CUT (next job). Held 06:2x on 3a6b921a26 (bop-pairs-gpf-5267 x1.26). The lead branches from main once bool's offplane
  (3773e4641e, "an inward Shell ignores a slab left uncovered outside the part") passes its gate and lands, and bool's clean test shows
  F29's pick still resolves; the lead sends "<sha> <CI run id>". Then: (1) `echo "<sha> <run>" > compat/recut2-sha` (qa-eqresume waits on
  it); (2) A/B on ymini2 vs v0.4.101: bop-pairs-gpf-5267 + cli-fillet2-segv (bin/abmac.sh <full sha> 0.4.101 ticket <doc>, or a copy of
  bin/aboff.sh); offplane already gave bop x1.008, fillet2 x1.006 (compat/aboff-1216.txt); (3) `compat-check.sh 0.4.89 <sha8>` on vibex9
  (results only; its timings advisory); (4) cut-verdict pinned (CUT_G/CUT_P/CUT_CI/CUT_REL_RUN/CUT_ALERTS). Its CONFIRM A/Bs for ticket/
  corpus/authored docs now run on ymini2 held alone through bin/abmac.sh (lead 14:2x; patch in cut-verdict.sh, bak .bak-1216b; tested OK:
  compat/abmactest.txt); private docs still vibe2. A pinned verdict rebuilds vibex9's Linux CLI when ~/qa-speed/bin/noshape-compat-cli.sha
  != sha (for vibe2): write .sha after compat or expect ~40 min. The Fillet 4 message 'Could not fillet smooth edges.' is intended (lead).
- TIMING RULE (lead 14:0x): no timing on vibex9 (load ~50 from the watcher + builds; 391 ms Shell 3 was that). Time on ymini2 (12 cores,
  load ~2), inside its build slot (source ~/noshape-host/env.sh), host held alone. ymini is the user's (Xcode load ~27): builds only.
  ymini2 dirs: ~/noshape-host/agents/qa-cut/{cli,walk} (abmac.sh), qa-shellhang/{cli,walk}. CLIs on ymini2: v0.4.101 77d78b234b, 3773e4641e.
- emptyq2 rescore STOPPED 14:0x at part 14/30 (lead: vibex9 load). qa-eqresume restarts it (UIP_RESUME=1, uip-emptyq2.sh <dir> 13) after
  the re-cut's compat is COMPAT-DONE and vibex9 5-min load < 12. On "EMPTYQ-DONE ... m of 4449 match": report to the lead.
- Closed today: SPEED-SHELL-STACK-SUPPRESS, SPEED-FILLET4-TIME-TO-FAIL, PVZ-RUST-BOOL (4166b7f126), SHELL-HANG-SPEED (6e1e0d4fa1; Shell 3
  56 ms vs live 40 on ymini2). Filed P0 SHELL-HANG-SHELL5-SPEED (bool, 9e7f9d7078: Shell 5 1.33 s vs live <= 321 ms); bool queued it.
- Open P0/P1 SPEED-FILLET2-SEGV-SLAB-PAIRS (bool): close when a green carries offplane and an A/B on ymini2 (fillet2 + bop-pairs vs v0.4.101)
  holds; bool will send the landed sha.
- CI: a run's real commit is `bin/tested-sha.sh <run>` (scheduled runs check out refs/tags/last-green), never headSha (12-16: I misread
  run 49735214800 as failing on 4841635df; it tested 3e62ad14). compat-loop3 already uses tested-sha.
- 06:56 apt-daily-upgrade restarted ~30 transient units (qa ones were waiters; nothing lost). Check unit start times after such events.
- featall.py fixed 12-16: expands ~ in tag=cli paths (vbool0416 ran empty because of it), cleans with rmtree. sig.py fresh_copy chmods
  copies + sidecars 600 (bak store/sig.py.bak-1216; the a-w qa-keep docs gave "readonly database", false MACDIFF 102).
- ymini qa-keep/docs is chmod -R a-w (restore needs `chmod -R u+w`; bin/maccli0101.sh steps, 190 docs with sidecars). maccompat.sh refuses
  < 190 docs. Mac bisect: bin/bismac.sh; worktree qa-bisect2 (lock qa-scratch/qa-bisect2.lock) builds on ymini; CLIs ymini
  ~/noshape-host/agents/qa-bisect2/cli/<fullsha> (v0.4.100, v0.4.101, 3a6b921a26, 1643526f22, 3773e4641e, ...); walk/ab5.py, sigab.py.
- Worktrees: qa (docs), qa-bisect (cut-verdict's vibex9 CLI), qa-bisect2 (ymini builds, abmac.sh), qa-mac (mac compat), qa-suite (emptyq2),
  qa-uip (depq, redo-bo463) are all in use; qa-speed removed 14:5x (lead: disk 84%).
- PENDING message: psui uipv-psuiaa 8/11 (e994832052: folder rollback F1 row state + second-folder count open, Add appearance focus).
- Open: session-sketch-2 s97 waits on live2 (REQUESTS 12-15 13:44). Verify queue (lead 12-13): qa-v-boolapp, qa-v-matvar,
  qa-v-psuifix2, qa-v-csink; live2 score queue (~52 ev1212 + qa-v-l2c01..14). bin/uip-verify-e.sh unpacks into ~/agents/qa-keep/uipv(2).
- Accepted (da69d11dd5): cli-suppress-segv Shell 2 Ok->Error. v0.4.101 (77d78b234b) is the last release.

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

