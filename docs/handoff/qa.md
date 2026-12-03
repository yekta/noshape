# QA handoff (agent qa; current state only, updated 2026-12-03 08:3x)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (12-03 08:3x, moving to a fresh thread)
Re-arm the waiter first: `bash /root/qa-scratch/bin/wait4.sh` with run_in_background, timeout 7200000. It exits on a change in
SPD30REL-DONE, ' compat ' lines in the loop log, 'qa cut' lines in /tmp/lead/qa-alerts, or the state of unit qa-dep107115;
re-arm after every fire (stop it first, then re-arm, before changing its unit list).

1. **Depth 107-115 rerun RUNNING** (unit qa-dep107115, bin/uipdep107115r.sh, suites/uipdep107115-1203, tree + app 96bd52e65).
   It started 07:58 as qa-dep107112 (bin/uipdep107112.sh) and was 78/108 takes in when I restarted that unit by mistake at 08:29.
   The resume (UIP_RESUME=1) runs the last 33 takes 3-wide from 08:29, then scores all 108 and writes UIPDEP107115-DONE to run.log.
   This is the first run of these batches: fs107 3D fit spline, ic108 Intersection curve, mf109 Modify fillet, tg110 Tag,
   hx111 Helix, et112 External thread, fa113 Face appearance, tc114 Trim curve, lf115 Loft (check the prefixes in out/).
   When done: score per batch, sort first differences by owner with `python3 bin/uipshow.py <suite> <take> <step>`, file a
   TICKETS section "qa 12-03 HH:MMx: depth batches 107-115", tell psui/core/live (only rows they own) and the lead.
   qa-dep107112 is stopped; leave it.
2. **Batch 116** (ec116-* Edit curve, live queued d7995f9b) is not in the run: make the next depth rerun once it is on main.
   Copy bin/uipdep107112.sh: wait 6 x 300 s for the batch's subject ("depth batch 116:") on main and in /root/green/SHA, then
   bin/uipparts.sh <green> <display> <name> <suite dir> <takes>. Name the suite dir uipdep<N>-<date> and the unit qa-dep<N>
   with the same <N>: qa-suites-loop2.sh's pending() maps one to the other to wait for the rerun.
3. **Compat loop** (qa-compat-loop = bin/compat-loop3.sh 0.4.82, out compat/loop3-0482.out): every 5 min it picks the newest
   main commit whose ci.yml run is T1-green on all 3 OSes, builds its release CLI on vibex8 (bin/compat-check.sh, qa-bisect
   worktree, ~/qa-speed/bin/noshape-compat-cli, under qa-scratch/qa-compat.lock) and checks user docs, hat15, ticket docs,
   authored docs and the corpus against vibex8 ~/qa-rel/0.4.82/noshape-cli. Output compat/<sha8>.txt (COMPAT-DONE), last
   compat/last-checked = e46739b2. CI 72fc9ceff (03:33) FAILED, so nothing newer is checked yet. Feature changes alert to
   /tmp/lead/qa-alerts unless listed in compat/accepted.txt. Its timing is ADVISORY: no speed alert without a qatime A/B.
   New release: bin/rel-baseline.sh <v> (downloads the CLI, SHA256, restarts the loop on it); confirm the release on the
   ticket docs the lead names.
4. **Cut timers** qa-cut-1545 (check) / qa-cut-1650 (verdict) today, qa-cut-0345 / -0450 tomorrow: bin/cut-auto.sh picks the
   newest 3-platform green (compat/cut-pick), runs its compat check, then cut-verdict.sh writes one "HH:MM qa cut verdict:
   GO/NO-GO ..." line to /tmp/lead/qa-alerts (log compat/cut-auto.log, table compat/cut-<date>-<hhmm>.txt). The waiter fires
   on it: read compat/<sha>.txt, then send the lead one line (GO/NO-GO, commit vs release, speed, anything non-blocking).
   Corpus differences don't block; check them against core/bool commits since the release (git log -- crates/brep crates/kernel
   crates/model-core/src/regen patches). Last: 04:50 GO e46739b2 vs 0.4.82 (compat/cut-1203-0450.txt).
5. **qa-tabwatch** (bin/tabwatch.sh, guard for the fixed P0 DOCK-TAB-SWITCH-TRAILING-FRAMES): lead 12-03 07:2x: triggers only on
   psui commits on main since 07:27 touching crates/app/src/tab_thumbs.rs, crates/app/src/workspace.rs, crates/app-core/src/
   {tab_thumbnail,start_thumbnail,ui}.rs, once green holds them -> bin/tabrel.sh <green> (release build, A/B vs v0.4.53 on
   vibex7 display :672, private dock copy). Alert line "qa dock tab return ..." per run. Last: 601dbed6 89-92.5 ms median vs
   v0.4.53 93-93.5 ms; live's tab switch 2.3-2.7 s. Report only a regression (>= 20 % and >= 100 ms over v0.4.53).
6. Other units left running (not mine to touch without a reason): qa-suites (bin/qa-suites-loop2.sh: full suites every 4 h,
   yields to active depth reruns; stop with touch suites/stop), qa-w7-nightly, qa-index-daily, qa-xvfb110, and two old
   waiters from 11-20 (qa-wait-psui-readout, qa-wait-studios-drwdlg).

## Done 12-03 (reported)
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

