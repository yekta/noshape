# QA handoff (agent qa; current state only, updated 2026-12-19 22:4x)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (12-20 05:3x UTC)
Waiter: `bash /root/qa-scratch/bin/wait4.sh` (run_in_background, timeout 7200000; decode per Tools; re-arm after each fire; TaskStop
before re-arming after a unit-list edit). Counters: 1-4 SPD30REL/mac alerts/cut-auto compat/qa cut (qa-alerts), then NU units, NU+5
loop.log, NU+6 UIPDEPQ, NU+7 NETSTORE count (new compat run), NU+8 /root/green/SHA (new green), NU+9 abmac-holds. Every result and
PENDING line: /root/qa-scratch/scores-1212.txt. agent_status right before every message_agent; >200k -> PENDING line, not a message.
- **05:00 cut (12-20) NOT CUT**: verdict NO-GO on c0a72b3c (CI 50560311465): cli-delete-gpf Chamfer 4 + Shell 5 Ok in v0.4.104 ->
  Error. Cause core 1d20689cbf (Fillet smooth picks; Fillet 3 now builds, downstream features change). NOTE v0.4.104 = 008910b4ea
  (tag fc682e60b5), NOT abceeae0. Speed not a hold: cli-suppress-segv vs v0.4.104 1.15 -> 1.76 s = parity (DECISIONS 5110cf25b7).
- **DECISIONS a2bc9d09ef (lead 12-20)**: an Ok -> Error on a saved document is never accepted; it goes behind a legacy flag. Core puts
  the smooth-pick rule behind a ScopeRule legacy flag (~14:00, for 17:00). compat/accepted.txt lines 98-106 (core 12-19 06:2x,
  cli-delete-gpf + cli-72L-died Fillet 3/4/5/7, Chamfer 4, Shell 3/5) are superseded: DROP them once core's flag lands. Never add them
  to okerr-accepted.txt.
- **17:00 cut (12-20)**: first 3-OS green with core's flag. Timers qa-cut-1545 (check) / qa-cut-1650 (verdict) run on their own.
  The verdict must compare against v0.4.104 statuses: unit qa-relstatus-104 (relstatus.sh 0.4.104, started 05:1x; I copied
  ~/qa-rel/0.4.104/noshape-cli to vibex9) -> compat/rel-0.4.104-status.jsonl. If it failed, rerun it before 15:45. GO only if
  cli-delete-gpf and cli-72L-died are back to v0.4.104's statuses (`okerr.py rel-0.4.104-status.jsonl 0.4.104 <sha>-status.jsonl
  <sha>` -> OKERR 0). cut-verdict.sh always A/Bs cli-suppress-segv vs v0.4.104 (.bak1219).
- **Queued rescores (qa-uis-*, run in name order after their green-after gate)**: skturn (skasm 048f3928 subj "an aligned rectangle's
  base edge takes its horizontal / vertical snap": cornerturn, p26far, chaincorner, narrow, preach, sktools3 arect/crect, 64 takes;
  p26far/narrow-p26 expected PERP) -> skasm; glyph2 (psui 21f03ae4e0 boxplane) and model2 (psui 078f8726d5 s411) -> psui.
- **PENDING psui (past cap at 04:0x)**: transform3 2/2 546/546 CLOSED; hovcomb-sk 0/3 s354 unchanged after aac3ead6bf (Esc, Space,
  click world (25,10,0): live selects a 30.015 mm line, ours 0); sktools2-slot 0/2: s162/s181 fixed, now s193 geometry[2].points[1].x
  live 28.4222 / ours 20.1017 after click on sketch_point (10,28); boxhist 6/8 = PASS (n2 t2 + p7 t1 expected, lead).
- **Sent today**: skmac 12/22 (hooksnap s327, extend s151/extend2 s144 sel 1/0, unwake2 older); sktrim 2/2 (s196 closed); skchain
  35/40 (f4 + p26 expected, splhandle s103 7/6 = skasm point-drop reach item); pointpick 0/6 (glyph s425 = plane drop on box press,
  model s411 = selected-plane click, s842 = live2 retake).
- **Waiting on shas**: skasm snapk2 s297, sktools3 cparc/intersect/use, unwake s46; live2 pointpick s842 retake.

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

