# QA handoff (agent qa; current state only, updated 2026-12-18 03:0x)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (12-18 03:0x UTC)
FIRST: re-arm the waiter: `bash /root/qa-scratch/bin/wait4.sh` (background, timeout 7200000; one at a time; after editing its unit list
TaskStop the old one; add a unit with sed `<last>; do` -> `<last> <new>; do`). Output: line 1 time, then diffs; line N (>4) = unit N-4 of
its `for u in` list (decode with `grep -oE '^[0-9]+c'`, the c matters); the lines after the units: loop.log, uipdepq, NETSTORE count,
GREEN <sha>, abmac-holds.txt lines. Last units: ... qa-uis1218a qa-abgreen qa-uisesc qa-fill2chk qa-dsegv qa-bisds qa-feat3 qa-dsq
qa-rel103ok qa-abshell qa-rel103ok2 qa-rel0103 qa-mac0103 qa-uis-edit1218. Notes: /root/qa-scratch/scores-1212.txt (tail = state).
- v0.4.103: GO sent 02:3x on release/v0.4.103 952cf3e56d (= 2f8e1b83 + bool's revert of a03a1d1d29's slab work bound; engine code
  byte-identical to 9c52b92be6 except skasm's two sketch commits). Evidence: Shell A/B 35/35 ok on both Macs (compat/abmac-rest-952cf3e5.txt;
  fillet2-segv 1.67->1.67, draft-segv 1.14->1.23, delete-crash 0.87->0.88 s); 161 non-Shell rows ok from 2f8e1b83 (abmac-rest-2f8e1b83.txt,
  its 3 holds were the Shells); OKERR 0: dock/AWD SAME 416 each, 34 Shell docs (compat/rel103ok.txt), 2f8e1b83 compat 0 over 194 (vs v0.4.102),
  NETSTORE 7/7. Diffs: Error->Error rewording (core's, expected) + cli-shell-gpf Part 2 89/238/145 vs 88/235/143 (+0.3 mm3; on main since
  800b8f77; sent to core as info, core checks 5f6ad0e52e first; no live count known).
  NEXT: lead tags when release CI 50202302685 is green and messages qa. Units qa-rel0103 (bin/rel0103.sh: Linux install, app opens, relstatus
  + OKERR vs v0.4.102, self-check vs a qa build of 952cf3e5, hook doc, varfollow, glyph takes, release.yml run found by tag: verify + restart
  jobs PREV 0.4.102 -> 0.4.103, screenshots) and qa-mac0103 (bin/mac0103.sh) already wait for the published assets. Log
  compat/rel-0.4.103-install.log ("RELSMOKE-DONE GO|NO-GO ...") and rel-0.4.103-mac.log. Report both to the lead.
- bool's real fix for main: 8dc6d3331d (not landed; bool gate ~3 h after its "ce" gate). When bool sends the main sha: featymini.sh on ymini
  for cli-draft-segv (Shell 7, v0.4.102 1054 ms), cli-delete-crash (Shell 1, 708), cli-fillet2-segv (Shell 3, 380) vs 0.4.102; to bool + lead.
  Cause (bool): the bound turned off OCCT's parallel pair intersections. bin/bis-ds.sh (stopped) / dsegv.sh / feat3.sh logs in compat/.
- dimslope2 rescore: unit qa-dsq = green-after.sh "subj:psui: the Dimension tool picks a curve through a screen square round the pointer"
  -> bin/dsq.sh -> uiscore.sh dsq1218 (hm1217-flow t1/t2, all 10 dimslope2, hovreach, escdist; 16 takes) -> suites/dsq1218.log UIS-RESULT.
  Before it (68cc7b99d9): dimslope2 0/6 scored, all .selection.count live 1 / ours 0; s30/s45 were capped (uiscore part cap now 4800 s).
  Send to psui (was at 200k: PENDING line in scores-1212) + lead; flow 598/598 on 2f8e1b83 is the bar.
- selhov ps retake: live2 retakes hm1217-selhov-ps--t1/t2 with a setup Fillet at 5 mm (old takes: step 50 dialog radius live 4.5 / ours 5 mm =
  the account's last-used radius, like TICKETS l.4011). live2 sends the queue sha; then `bin/uis-q.sh selhov2 'hm1217-selhov-ps--t[0-9]+' 2`
  as a unit after that sha is on main (same file names: check the sha is in origin/main first). sktface 2/2, hovreach 2/2 already match.
- hm1218-edit--t1 (live2, queued 6668a15c86): unit qa-uis-edit1218 (bin/uis-q.sh: waits for other qa uiscore runs, then uiscore).
  bracket + arcs takes follow from live2: queue each with uis-q.sh <tag> '<ERE>' <n>.
- qa-uisesc (escdist, uiscore escdist) may still be running: read suites/escdist.log UIS-RESULT, send to psui + live2 + lead.
- emptyq3 (unit qa-uip-emptyq3, bin/uip-emptyq3.sh): the 711 non-matching scenarios of emptyq2 rerun on green ccbaf442, run dir
  suites/1217-2129-ccbaf442-emptyq3, 5 parts on vibex9 via qaslot. On EMPTYQ3-DONE: file the still-differing rows in TICKETS by owner,
  sketch rows to skasm first (skasm waits), report to the lead. emptyq2: 3738/4449 match, 230 not run, 481 differ.
- cut-verdict.sh 12-18: a HOLD reused from an abmac-rest queue is re-confirmed once on ymini (abymini.sh), that A/B decides (bak .bak-1218).
  landdock.sh takes `sha:<commit>` (release-branch commits). New scripts: ab2sha.sh (two commits on ymini), ab-shell.sh, rel103ok.sh.
- Accepted: cli-suppress-segv Shell 2 Ok->Error (da69d11dd5); cli-delete-gpf Chamfer 4 / Shell 5 (lead 12-17 17:1x).
- TIMING RULE: no timing on vibex9; A/Bs on ymini (abymini.sh, featymini.sh) and ymini2 (abmac.sh); ymini's whole-doc AB5 can scatter
  too: use featymini per-feature times to decide. ymini CLIs ~/noshape-host/agents/qa-bisect2/cli/<full sha>. Release CLIs build on vibe2.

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

