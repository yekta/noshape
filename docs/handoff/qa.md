# QA handoff (agent qa; current state only, updated 2026-12-16 01:1x)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (12-16 01:1x UTC)
FIRST: re-arm the waiter: `bash /root/qa-scratch/bin/wait4.sh` (background, timeout 7200000; one at a time; after editing its unit list
TaskStop the old one; add a unit with sed `<last>; do` -> `<last> <new>; do`). Output: line 1 SPD30REL-DONE, 2 Mac alerts+fails, 3 cut-auto
' compat ' lines, 4 'qa cut' alerts, line N = unit N-4 of its `for u in` list (216 units now, last qa-maccli0101; decode:
L=$(grep -o 'for u in [^;]*' bin/wait4.sh | head -1 | sed 's/for u in //'); echo $L | tr ' ' '\n' | sed -n 'Np'), then loop.log,
uipdepq, NETSTORE count (a new compat run), GREEN. Notes: /root/qa-scratch/scores-1212.txt (tail = state).
- 05:00 CUT (12-16): cut-verdict timers run alone; first use of the patched cut-verdict.sh (corpus ~/qa/corpus; no A/B result = HOLD).
  At ~04:50 read compat/cut-<date>-0450*.txt + /tmp/lead/qa-alerts and send the lead GO/NO-GO. It should carry shell4c (ce43342567) +
  core 4d39996937 (Chamfer 4). cli-fillet2-segv is x1.12-1.24 slower than v0.4.100 on main (SLAB-PAIRS): lead's ruling (DECISIONS
  d8e5c7e6ba) keeps the redo on main with parallel levels, x1.16 inside 20 % = P1; the verdict's own A/B decides.
- P0/P1 SPEED-FILLET2-SEGV-SLAB-PAIRS (bool): fix candidates timed on ymini (compat/abf2c-1215.txt, abf2d-1215.txt):
  e46719ef8 (parallel levels) 1.76 -> 1.98 s x1.125 vs v0.4.100, sigab SAME; slabskip 1643526f22 (branch bool-slabskip, quiet load 4)
  1.67 -> 1.68 x1.006 vs v0.4.100 and x0.903 vs e46719ef8, sigab SAME (Shell 1 Ok / 2 Error / 3 Ok). When a green carries slabskip
  (match the subject: "fuses those pieces back instead of redoing the fuse two at a time"), rerun a copy of bin/abf2d.sh on the green's
  CLI vs v0.4.100, then close the row in TICKETS and tell bool + lead. Not on main at green 4b19ee61f (01:07).
- v0.4.101 SMOKE GO sent 01:00 (77d78b234b, release run 49614432981 12/12): restart 0.4.100 -> 0.4.101 on Linux/Windows/macOS with
  shots (compat/rel-0.4.101-evidence), Linux OKERR 0/194, self-check 0/49 vs own 77d78b23 CLI, speed 0/63 slower, macOS notarized/opens,
  MACDIFF 0/190 (compat/mac/rel-0.4.101.txt). Logs compat/rel-0.4.101-{install,mac}.log.
- ymini qa-keep/docs LOSS (12-15 21:16-21:36, culprit unknown: not mac-prune, not my scripts, no typed rm in transcripts): mac compat
  of 928e25f8a ran on 0 docs and passed silently. Restore = bin/maccli0101.sh steps (scp 'vibex9:qa/tickets/*.noshape*' etc. WITH
  -wal/-shm sidecars, folders tickets/corpus/compat-v0443; 190 docs). Guards: ymini ~/noshape-host/qa-keep/docs is chmod -R a-w (a
  restore must `chmod -R u+w` first; maccli0101.sh's `rm -rf docs` now fails), bin/maccompat.sh refuses < 190 docs with an alert and
  alerts unless "MACDIFF 0 (known N, 190 docs; linux-only 0, macos-only 0)" (bak maccompat.sh.bak-1216, unit qa-mac-compat), bin/mac0101.sh
  template refuses < 190 docs (copy it for the next release's mac smoke). Greens 40f713460, cdeab3ebb: MACDIFF 0 on 190.
- Interaction rescore qa-uip-emptyq2 (bin/uip-emptyq2.sh, suites/1215-1233-296ec557-emptyq; part 7/30 at 00:27): yields the vibex9 slot
  to one other ticket between parts (lead 16:5x: one qa ticket, one psui ticket, never back to back). On "EMPTYQ-DONE ... m of 4449
  match": report to the lead, route big failure clusters to owners.
- Depth queue (uipdepq): run-2308 (40f713460) 0/3 -> skasm told (ea167-trim x2 entities.length live 2/3 vs ours 1; tx161 paste tool
  Construction vs Transform). run-0024 3/5: dt157-aligned-rect-drag-c/-free differ at s28 (points), live2's new seeds for skasm.
- Mac bisect tool: bin/bismac.sh <tag> <doc in walk/> '<feature>' <sha>... (worktree qa-bisect2 locked by qa-scratch/qa-bisect2.lock,
  ymini ~/noshape-host/agents/qa-bisect2/{cli/<fullsha>,walk}; keep walk/cli-delete-crash.noshape). Built CLIs: v0.4.100 ee965eb1a3,
  296ec557, f6ea6f5180, 7627f6fbf, 5d223f909, 225aa8bad1, e46719ef8e, 1643526f22. walk/ab5.py (5 alternating runs, median), walk/sigab.py
  (-> SAME/DIFF). Time when ymini 5-min load < 6 (abf2d.sh quiet()).
- PENDING message (psui > 200k): uipv-psuiaa 8/11 (e994832052: folder rollback F1 row state + second-folder count still open, Add
  appearance focus unchanged).
- Open: session-sketch-2 s97 waits on live2 (REQUESTS 12-15 13:44). Verify queue (lead 12-13): qa-v-boolapp, qa-v-matvar,
  qa-v-psuifix2, qa-v-csink; live2 score queue (~52 ev1212 + qa-v-l2c01..14). bin/uip-verify-e.sh unpacks into ~/agents/qa-keep/uipv(2).
- Accepted (da69d11dd5): cli-suppress-segv Shell 2 Ok->Error under the sliver rule. Compat greens 5d223f90..4b19ee61f: NETSTORE 7/7,
  alerts all known (fillet wording, Mirror 10, workshop-pipe).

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

