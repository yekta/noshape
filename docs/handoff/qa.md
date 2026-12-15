# QA handoff (agent qa; current state only, updated 2026-12-15 18:5x)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (12-15 18:5x UTC)
FIRST: re-arm the waiter: `bash /root/qa-scratch/bin/wait4.sh` (background, timeout 7200000; one at a time; after editing its unit list
TaskStop the old one). Output: line 1 SPD30REL-DONE, 2 Mac alerts+fails, 3 cut-auto ' compat ' lines, 4 'qa cut' alerts, line N = unit N-4
of its `for u in` list (decode: L=$(grep -o 'for u in [^;]*' bin/wait4.sh | head -1 | sed 's/for u in //'); echo $L | tr ' ' '\n' |
sed -n 'Np'), then loop.log, uipdepq, NETSTORE count (a new compat run), GREEN. Notes: /root/qa-scratch/scores-1212.txt (tail = state).
- v0.4.101 SMOKE (active; lead wants GO/NO-GO with evidence): tagged 77d78b234b = 296ec557 + revert 4fb2f73b5a + bump (release run
  49614432981). Unit qa-rel0101 (bin/rel0101.sh -> compat/rel-0.4.101-install.log "RELSMOKE-DONE GO|NO-GO", evidence in
  compat/rel-0.4.101-evidence: jobs.txt, restart PREV/WANT must be 0.4.100 -> 0.4.101 on 3 OSes, restart-* shots): Linux app open (Xvfb
  :4100), CLI to vibex9/vibe2 ~/qa-rel/0.4.101, relstatus + okerr vs 0.4.100, self-check vs own cand CLI (~/qa-rel/cand-0.4.101), speed
  userdocs vs 0.4.100 via ~/bin/slot. Unit qa-mac0101 (bin/mac0101.sh, ymini qa-keep/sm4100 -> compat/rel-0.4.101-mac.log MACSMOKE-DONE,
  MACCLI-DONE; MACDIFF compat/mac/rel-0.4.101.txt). Send the lead <= 5 lines.
- 17:00 cut summary: GO 296ec557+revert. rev296 (ymini, bin/rev296.sh, compat/rev296.txt): revert makes bop-pairs Shell 4 Error->Ok
  (= v0.4.98), 9 other Shell docs SAME. abcorp (5 corpus docs vs v0.4.100) all ok. abf2: cli-fillet2-segv v0.4.100 1.69 vs +revert 1.68.
- P0 SPEED-FILLET2-SEGV-SLAB-PAIRS (bool, e4518bae96; rows 28c68a6303, ce1558dc19): main x1.19-1.24 slower than v0.4.100 on
  cli-fillet2-segv (also with shell4c, 7627f6fbf). Blocks the 05:00 cut's speed check unless fixed or reverted again. A/B any bool fix sha
  on ymini with a copy of bin/abf2b.sh (~10 min) -> tell bool + lead.
- cut-verdict.sh patched 17:23 (bak .bak-1215c): corpus CONFIRM docs at vibex9 ~/qa/corpus; a doc with no A/B result now HOLDs ("SPEED NOT
  CHECKED"). 05:00 cut is its first run: check compat/cut-<date>-0450*.txt and /tmp/lead/qa-alerts. 05:00 cut should carry shell4c
  (ce43342567) + core 4d39996937 (SPEED-CHAMFER4-RETRY verified db5fdaa219: Chamfer 4 158 ms on 5d223f909).
- Interaction rescore qa-uip-emptyq2 (bin/uip-emptyq2.sh, suites/1215-1233-296ec557-emptyq, resumed at part 2 of 30): yields the vibex9
  slot to one other ticket between parts (lead 16:5x: one qa ticket, then one psui ticket, never back to back); blackout 15:50-17:30.
  On "EMPTYQ-DONE ... m of 4449 match": report to the lead, route big failure clusters to owners.
- Mac bisect tool: bin/bismac.sh <tag> <doc in walk/> '<feature>' <sha>... (worktree qa-bisect2, ymini ~/noshape-host/agents/qa-bisect2/
  {cli/<sha>,walk}); keep walk/cli-delete-crash.noshape. Built CLIs there: v0.4.100 ee965eb1a3, 296ec557, f6ea6f5180 (local-only
  296ec557+revert), 7627f6fbf, 5d223f909, plus the Chamfer 4 bisect set. bin/ab5 / store/sigab.py (tagA=cliA tagB=cliB doc... -> SAME/DIFF).
- PENDING messages (agents were > 200k): psui uipv-psuiaa 8/11 (e994832052: folder rollback F1 row state + second-folder count still open,
  Add appearance focus unchanged); skasm uipv-skasm4223 2/3 (5c18d78f85: below-profile-hover now s47 TANGENT vs PERPENDICULAR).
- Open: session-sketch-2 s97 waits on live2's answer (REQUESTS 12-15 13:44). Verify queue (lead 12-13): qa-v-boolapp, qa-v-matvar,
  qa-v-psuifix2, qa-v-csink; live2 score queue (~52 ev1212 + qa-v-l2c01..14). bin/uip-verify-e.sh unpacks into ~/agents/qa-keep/uipv(2).
- Filed/closed today: P1 SPEED-FILLET4-TIME-TO-FAIL (bool), P0 SPEED-CHAMFER4-RETRY (core, verified), P0 SPEED-SHELL-STACK-SUPPRESS
  (bool), P2 EV1214-SKETCH-DRIFT-L2EE (skasm), uipv-psuiaa 3 verified, L2EE fillet-glyph-tile verified. Accepted (da69d11dd5):
  cli-suppress-segv Shell 2 Ok->Error under the sliver rule. Compat greens 296ec557/01a65f2b: NETSTORE 7/7, all alerts known.
- v0.4.100 smoke GO 10:5x (OKERR 0/194, self-check 0/49, speed 0/63, update 0.4.99->0.4.100 on 3 OSes).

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
- Private documents (hat8, hat15, hat15b, the dock in ~/lead-private on vibex7/vibex8) only as mode-700 copies on that host,
  never a third host, never in the repo. Never print the Onshape credentials. No AI attribution.

## Hosts (12-03)
- vibex9: qa ui-parity suites and reruns via ~/qa-speed/bin/qaslot (3 apps per slot ticket, parts <= ~90 min); app builds
  copied into ~/agents/qa-uip/target. vibex8: compat (release CLIs ~/qa-rel/<v>, candidate ~/qa-speed/bin/noshape-compat-cli),
  qatime A/Bs (~/qa-speed/bin/qatime holds the host quiet), bool + skasm builds. vibex7: watcher + perf; qa's tab-return A/B and the
  02:00-04:05 speed window only. vibe2: land queue only.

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
- Private documents (hat8, hat15, hat15b, dock in vibe5 / vibex7 ~/lead-private) only as mode-700 copies in ~/tmp/qa on a
  host, deleted after; never in the repo or tickets.

