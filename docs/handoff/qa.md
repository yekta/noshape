# QA handoff (agent qa; current state only, updated 2026-12-08 00:1x)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (12-09 10:28 UTC)
- P0 v0.4.92 SPEED BISECT (tag held). Facts, vibex9, CI-built binaries, 2 alternate runs: CI v0.4.91 = CI 0.4.89 on all 3 docs (0.97-1.02x);
  CI release/v0.4.92 4a6bdea173 vs 0.4.89: delete-crash 5.7->9.1 s (1.57x), fillet-hang 4.3->6.5 s (1.49x), draft-segv 9.0->16.0 s (1.76x).
  Ruled out: OCCT 0041 (a5961307 vs pre0041 TopAlgo 1.00x), host load (same at load 7-17 and RAYON_NUM_THREADS=1), window 7eda2b2e..a5961307
  (flat). qa Linux builds track CI (qa a5961307 = CI 4a6bdea173 on delete-crash/fillet-hang 0.99x); qa MAC builds do NOT (qa b1134a7e8b ~2.1 s
  vs CI v0.4.91 1.2 s on fillet-hang): never bisect speed with qa Mac builds. Open: CI 4a6b draft-segv 16 s vs qa a5961307 9 s.
- Units: qa-bis4a6b (confound: qa vibex9 build of 4a6bdea173 on draft-segv vs qa a5961307 and CI 4a6b; '4a6b' lines + QA4A6B-DONE in
  /root/qa-scratch/speed/bis0492/results.txt; ~9 s = CI build gap, ~16 s = code). Then qa-bisx9 (bin/bisx9.sh): vibex9 search of the 48 crates
  commits b1134a7e8b (v0.4.91 base)..4a6bdea173, all 3 docs per build, ratio >= 1.25 = slow; results /root/qa-scratch/speed/bis0492/bisx9.txt
  ('FIRST SLOW <doc>: <sha> <author> <subject>' + BISX9-DONE). Report commit + feature per doc to the lead (<= 5 lines).
- HELD for the bisect (lead 09:0x), restart after it: qa-hold-slot (ssh flock on vibex9 qa-slot.lock: systemctl stop it); qa-compat-loop
  (stopped; 8ee39525 check dropped mid-build, rerun; restart cmd in resume.md); ui-parity suites part 15 (queued behind the hold);
  qa-v-b472c verify (stopped; re-arm bin/v-b472c.sh); qa-depq (stopped; vibex8 rejects our key: run-0747 91 takes and run-0958 47 takes
  scored 0 = not run, rerun both). vibex8: new host key + key rejected until the user restores it; qa-cut0492r waits on it.
- Done today: cc4074a1 vibex9 sections: corpus same 6 DIFF rows as a5961307/36f203f0 (expected), no corpus model slower; authored ALL-SAME;
  NETSTORE 7/7.

## Earlier (12-09 08:1x)
- P0 SPEED BISECT (lead 08:3x; v0.4.92 tag held on it): cli-delete-crash 5.8->9.2 s, cli-fillet-hang 4.0->6.3 s, cli-draft-segv 10.3->17.4 s since a5961307 (7eda2b2e flat). Unit qa-bis0492 (qa-scratch/bin/bis0492.sh) writes /root/qa-scratch/speed/bis0492/results.txt: Mac release CLIs of the 11 crates commits 7eda2b2e..a5961307, each timed vs 7eda2b2e (2 runs), then vibex9 a5961307 linked with /opt/occt vs the pre0041 libTKTopAlgo.a. On BIS-DONE name the commit + slowed feature to the lead.
- v0.4.92 on cc4074a1: PARTIAL GO on rows (08:1x, vibex9 sections). vibex8 down since ~05:4x: qa-cut0492r reruns the full check (user docs) when it answers; qa-cx9-cc40 finishes corpus + network volume (compat/cc4074a1-x9.txt).
- vibex8 down: uip-verify-d.sh now runs on vibex9 (UIPV_HOST; .bak-vibex8). Depth loop (uipparts.sh) still defaults to vibex8: run-0747 (91 takes on ea5130565) all not run, rerun when back.
- Armed verifies: qa-v-ue470d/e (28 ue470 takes; wait core 435e53b0 + skasm f15ffb2893), qa-v-b472c, qa-v-bk471 (+drawing-probe), qa-v-bk471dv (B502), qa-v-cd458. Waiter: bash /root/qa-scratch/bin/wait4.sh (run_in_background, re-arm on every fire).
- 12-09 lands: f427d0706b (offset-face pick VERIFIED, ASM-453 HUD part), 6faa86b3de (chamfer too-big 25/25), ea51305657 (P2 SKT-CPARC-END-ON-ORIGIN, skasm told).

## Earlier (12-09 00:4x)

- Cut 12-08 17:00: GO 16:11 on b1134a7e; its full vibex8 check (16:51) matched 9cee5626's triage, no timing gap (TRIAGE 16:51).
  7eda2b2e compat 19:27: TRIAGE EXPECTED 19:28 (rows as b1134a7e, corpus as 9cee5626). Write a TRIAGE line for every new ALERT
  batch; only changed counts or Ok->Error need an owner. Timers qa-cut-0345/0450/1545/1650 (never stop transient timers).
- Hosts: qa UI runs on vibex8 through qaslot (one qa job at a time); suite 1208-0625-4c486a54 on vibex9.
- Waiter: bash /root/qa-scratch/bin/wait4.sh (run_in_background, timeout 7200000; re-arm after every fire; after adding a unit to
  its list, TaskStop the running waiter and re-arm). Armed units (uip-verify-d.sh <agent> <subject> <since> <label> <takes>):
  - qa-v-ue470c: the 9 part-a ue470 takes retaken by live2 (d8815952 + point-on-front 9681249266, seeds restored there), waits for
    my queued seed "qa: ui-parity: the ue470 takes' Hole seed starts in Metric" (land #2 at 21:20). Send skasm the first divergence
    left (row UE470-SKETCH-CLICK-PICKS-RIGHT-PLANE is TO RESCORE: ue470a scored the old takes on 9f9f8efd).
  - qa-v-ch472: mistake-chamfer-too-big-some-edges with my seed (5526f561d4, remembered chamfer width 1 mm) -> MISTAKES-ROWS.
  - qa-v-b472c: core 6e409ca5 (landed f08cf4d22f, B472 rim blend): fillet + chamfer too-big-some-edges.
  - qa-v-sk1a51: skasm 1a514020 (416cd82bdf) + e59a692a (ffde2a0ef4): of468-offset-face/-drag/-typed/-preselect (OFFSET-FACE-PICK
    Measure readout + preselect o) and asm453-hud-commit-then-drag (ASM-453).
  - qa-v-cd458: live2 9e4ce6cb "live-only reader steps (js) dropped" -> cd458-arc-end-hover.
  - qa-v-bk471: live2's B500 retake of bk471 (grep "bk471"; re-arm if the subject lacks it): 4 bk471 takes (second Dimension
    without hovers in the old takes). 23 takes with page-acting js steps get retaken by live2 (bu486/488/489, sp490, dr454/481/483/
    487, dxf485, gt477, gt479-click).
  - qa-redo-bo463 (psui keepTools seed), qa-depq (depth loop; run-2257 1/6 sent to live), qa-suites.
- Filed 12-08 evening (owners told): 3cc3ad6ee1 (batch 472 3/6: VB-PLACE-LENGTH verified, new SKT-CPARC-END-VERTICAL, Fillet
  too-big tooltip stays after OK), ffca3a8dde (skasm 13 takes 7/13: MIRROR-ABOUT-POINT, ARC-CENTRE s38 verified; OFFSET-FACE
  Measure missing), 3176e7fe6c (core 3d9f817a2d 2/6; core was over cap, lead told), 76ea82730d + 71e30e83c5 (ue470 rows),
  0524de302f (ue470 part b on ff830064: s81 passes, new P1 UE470-LINE-PERPENDICULAR s95).
- Waiting on live: dr454-hole-table retake commit (DEPTH-2021-SKETCH-DRAWING), asm-replicate-match-order retake.
- skasm still open: cp465 s60, ta466 s25, sf468 (focus after fillet), sketch-hover-over-a s54.
- Disk 12-08 23:0x: qa-scratch 14 -> 5.8 GB (lead's ask); kept the active and latest suite runs and every cited folder.
- Notes: /root/qa-scratch/resume.md (running log).

## Done 12-03 (reported)
- 11:3x UI-DUMP-SKETCH-MEASURE-PANEL to psui (3dabb3f07b); full suites dead since 12-02 15:12 found and fixed (lead told).
- 10:1x tc66 verify: core 499a87d55a fixes TRIM-CURVE-EXTEND-EMPTY-RED ([x] 9338f706a8); next diffs to psui CHIP-NAMES-CURVE-VERTEX, PRESELECT-TRIM-CURVE, core TRIM-CURVE-FAIL-FIELD.
- 09:3x depth 107-115 first run 72/108 (2680/3042): TICKETS 1bed3bfd17 (psui 20 takes, core 16); psui, core, lead told.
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

