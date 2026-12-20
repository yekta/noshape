# QA handoff (agent qa; current state only, updated 2026-12-20 19:5x)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (12-20 19:5x UTC)
Waiter: `bash /root/qa-scratch/bin/wait4.sh` (run_in_background, timeout 7200000; decode per Tools; re-arm after each fire; TaskStop
before re-arming after a unit-list edit). Counters: 1-4 SPD30REL/mac alerts/cut-auto compat/qa cut (qa-alerts), then NU units, NU+5
loop.log, NU+6 UIPDEPQ, NU+7 NETSTORE count (new compat run), NU+8 /root/green/SHA (new green), NU+9 abmac-holds. Every result and
PENDING line: /root/qa-scratch/scores-1212.txt. agent_status right before every message_agent; >200k -> PENDING line, not a message.
- **v0.4.105 released** (17:00 cut, late): tag 867b040d81 = ab770a9570 (f8d948bf + 2 handoffs). Verdict GO on f8d948bf: OKERR 0 vs
  v0.4.104 over all 194 docs (cut-window compat skips the corpus: `bin/corpus-st.sh <sha8>` adds it, needs vibex9
  ~/qa-speed/bin/noshape-<sha8>-cli); A/B ymini2 cli-fillet2-segv 1.71 -> 1.70 s, cli-suppress-segv 1.19 -> 1.20 s (the parity
  slowdown is gone under core's flag 207903e771). Smoke (bin/rel0105.sh): release.yml 50659362821 11/11 success, Restart-into x3
  0.4.104 -> 0.4.105 document reopened, evidence compat/rel-0.4.105-evidence. Baseline: compat/rel-0.4.105-status.jsonl (195 docs,
  OKERR 0 vs 0.4.104); ~/qa-rel/0.4.105/noshape-cli on vibex9 + vibe2. Release-branch CI 50659352349 failed only on the macOS
  hover_matrix test-helper race fixed on main by c4734949 (lead: not a block).
- **05:00 cut (12-21)**: timers qa-cut-0345 (check) / qa-cut-0450 (verdict) run on their own; LR = gh Latest = 0.4.105, so OKERR is
  measured against rel-0.4.105-status.jsonl. Send the lead GO / NO-GO (<= 5 lines). Fixed today (both .bak-1220): cut-auto.sh falls
  back to the check's pick when the newest green's compat is not DONE even if it is running (16:50 picked an unchecked f8d948bf);
  cut-verdict.sh adds a COVERAGE NO-GO line when okerr reports release-only > 0 (partial coverage, e.g. corpus skipped).
- **DECISIONS a2bc9d09ef**: an Ok -> Error on a saved document is never accepted; it goes behind a legacy flag. core's smooth-pick
  flag = ScopeRule 24 legacy_smooth_picks, 207903e771. compat/accepted.txt: the 12-19 smooth-mix block dropped (.bak-1220b); kept the
  gpf/72L Fillet 5/7 + gpf Fillet 4 rows with v0.4.104's own 'Could not fillet smooth edges.' (pre-1d20689cbf, saved docs keep it).
- **Closed today**: skasm skturn 59/64 (cornerturn 8/8, chaincorner 34/34, preach 9/9, arect/crect 4/4) then 11-take rescore 7/11
  (p26far x5 + narrow p26/p34 match); psui model2 2/2 (s411), glyph4 2/2 (s431 by 016d3f45a6), transform3 2/2, boxhist 6/8 PASS.
- **Open, waiting on owners (no rerun until asked)**: skasm snapk2 s297 = start-click snap (live model corner (40,0), ours sketch line
  end (39.108,1.155); live2 3c136a235c notes; skasm rp139); psui hovsk3 s354 (held for live2 POINT-ROW-DELAY), slot3 s193
  (geometry[2].points[1].x live 28.4222 / ours 20.1017; psui 25cda76a32 slot arc cw may touch it); skasm sktools3 cparc/intersect/use,
  unwake s46; live2 pointpick s842 retake. psui results go through the lead's relay file while psui is past 200k.
- Old unit qa-uis-zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzsktools2b is still gated (in the waiter list). Rescore units: uis-q's
  last arg is the minimum take count: set it to the number of takes (12-20: 60 for 11/2 takes stalled two runs 2.5 h).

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

