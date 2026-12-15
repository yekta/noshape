# QA handoff (agent qa; current state only, updated 2026-12-15 06:0x)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (12-15 10:2x UTC)
FIRST: re-arm the waiter: `bash /root/qa-scratch/bin/wait4.sh` (background, timeout 7200000); re-arm on every fire. Output line N maps to
unit N-4 of its `for u in` list (line 2 = Mac alerts+fails, 3 = cut-auto compat lines, 4 = "qa cut" alerts, last = GREEN); decode:
L=$(grep -o 'for u in [^;]*' wait4.sh | head -1 | sed 's/for u in //'); echo "$L" | tr ' ' '\n' | grep -n . | tail. Notes: /root/qa-scratch/
scores-1212.txt (tail = state). Per-step diffs: `QA_STEPS=1 python3 /root/qa-scratch/uipcmp/run.py --compare-only --out <suite>/out <scen>`.
- Speed rulings (DECISIONS): 511a4fd09f (a slowdown >= 20 % and >= 0.1 s vs the LAST release, alternating median of 5, holds the cut),
  a9bf7cccce + dc32afc83f (vs v0.4.89: per FEATURE Ok in both, feature_list median of 5, >= 20 % and >= 0.1 s = P0 with owner + bisected
  commit, not cut-blocking; newly Ok features vs live only where a live time exists). Implemented: speedtab.py CONFIRM rows -> cut-verdict.sh
  ab5 vs v$LR (blocking) + EXIT-trap crab(): bin/featcmp.py per CONFIRM doc vs v$CR (0.4.89), one non-blocking "qa cut speed vs v0.4.89:
  FEATURES SLOWER ..." alert (backups cut-verdict.sh.bak-1215, -1215b, -1215c). First live use of crab(): the 16:50 verdict: check it.
- 17:00 cut (lead): carries bool's shell4c if landed by 16:30, else the revert 4fb2f73b5a again (main still has bop-pairs Shell 4 Error).
- P0 filed: SPEED-SHELL-STACK-SUPPRESS (bool, 8227d31c2e): suppress-segv Shell 2 (106bf80d06 + ea9cc87a73), suppress-stall Shell 7
  (106bf80d06). bool + lead told. P2 SPEED-DELETE-CRASH-SHELL2 (bool, 3f82bf6ab8; newly Ok, cli-* docs have no live record).
- qa-bis-f4b (bin/bis-f4b.sh -> compat/bis-f4b.txt, BIS-DONE): cli-fillet-segv Fillet 4 time-to-FAIL 1.83 -> 3.48 s (Error in both, so P1
  per lead, not P0). Not b2058f0844/7202353f27 (qa-bis-f4 flat). In 06ef6465e5..8064006bc7 (suspect c2fa9d2431 fuzzy retry). NEXT: file P1
  "SPEED-FILLET4-TIME-TO-FAIL" for the named commit's owner, note "live: doc not in live"; tell owner + lead.
- qa-bis-ch4 (bin/bisfeat.sh ch4 0.4.97 0.4.98 qa-bisect -> compat/bisfeat-ch4.txt): cli-delete-crash Chamfer 4 731 -> 1032 ms (1.41x vs
  0.4.89), stepped v0.4.97 911 -> v0.4.98 1204. Slow at 776388b3f0 (index 16 of 35). NEXT: on FIRST SLOW, check for a two-step rise (the
  midpoint rule mislabels them: sh2 did; bin/check1.sh builds extra shas), file P0 for its owner, tell owner + lead.
- bisfeat/check1/relwalk/featcmp tools: bin/relwalk.py <doc> '<feature>' <runs> tag=cli...; bin/featcmp.py <doc> tA cliA tB cliB [5].
  Worktree qa-bisect2 (+ vibex9 ~/agents/qa-bisect2, 11 GB) is idle: remove both by exact name when the bisects end.
- v0.4.100 (published ~06:20): Mac GO (Gatekeeper notarized, bundle 0.4.100, open OK, MACDIFF 0/190). qa-rel0100 (bin/rel0100.sh ->
  compat/rel-0.4.100-install.log, RELSMOKE-DONE): so far OKERR 0 vs 0.4.99 (194), self-check vs ee965eb1 0/49, USERDOCS ALL-SAME; then
  BUILD-AB + install/in-app update 3 OSes. Send the lead GO/NO-GO when it ends.
- 7 slow ticket docs per feature (compat/feat6.txt): P0 features only the 3 above; Fillet 4 Error in both; fillet2-segv, crash957, 72L none.
- Per-edit timing vs live (tm0499): ours faster on all 45; 4 under 2x noted in SCORE (bd3f11d2d0). Speed P0 = ours slower than live by >=
  100 ms and >= 2x (lead); tm-cmp.py flag fixed.
- skasm FYI (lead 10:2x): since e0f0ac6e01 (12-11) replays of seeds recorded before 12-11 19:2x stopped at step 1 (fields[0].state
  live ok/ours error), masking scores. skasm's run.py fix (EMPTY_QUERY_ERROR_SINCE) lands alone: once on main (git log -S
  EMPTY_QUERY_ERROR_SINCE origin/main), rescore the interaction suites (bin/qa-suites.sh, the ui-parity part; slot tickets <= 90 min).
- Stray: one untracked wait4.sh started 07:52 ended by itself (<= 115 min).
- psui reruns: qa-v-psuiaa (bin/v-psuiaa.sh 212e4e69f8: psuifix3 seven + LP -25 + extrude tab, add appearance, folder delete -> uipv-psuiaa)
  and qa-v-psuiab (bin/v-psuiab.sh 24fdc369d6: 7 ev1214 seeds -> uipv-psuiab); both wait for their sha in /root/green/SHA. Score, close rows,
  tell psui.
- live2 d5a5e45f: 86 seeds got remembered blocks, 25 sketch seeds show_constraints true: score moves expected (l24/c216/aud2.json).
- qa-v-l2ee: rescore of live2 (ee) re-recorded 11-03 seeds; the 5 oblique-Dimension seeds count only from live2 15fab1b9 live_defects marks
  (DECISIONS 1461f45de5). PENDING: psui (b40595fdaf), live2 (58be68fc8e); psui 73e7693a27 partly fixed (rows have sub-lines 7e04dfd125).
- v0.4.99 HELD (lead 18:2x): cut from 81a50ec9 (release/v0.4.99 98f04f21a0); my 16:12 GO used only the 6 listed docs, the full compat
  (compat/cut-1214-1815.txt) then found bop-pairs-gpf-5267 Shell 4 Ok->Error vs v0.4.98 (P1 CUT1214-SHELL4-BOP-GPF, bool; suspects e4518bae96,
  99297415dd). Lead cancelled release run 49349761542. Unit qa-relfix0499 (bin/relfix0499.sh -> compat/relfix0499.txt, ends RELFIX-DONE) waits
  for bool's pick on release/v0.4.99, then full compat + corpus + bop-pairs vs v0.4.98 + branch CI + cut-verdict: send a fresh GO/NO-GO.
  Then re-arm the smoke: bin/rel0499.sh + bin/mac0499.sh (units qa-rel0499/qa-mac0499; set RUN= to the new release run id first).
  CUT1214-SHELL-OK-TO-ERROR + CUT1214-FILL-PATTERN-NONMANIFOLD closed verified (79346f4575). PENDING: tell bool (was 279k) about that close;
  live2 (216k) about P2 EV1214-SKETCH-PARALLEL-5DEG-OFF-WAKES (58be68fc8e).
- v0.4.98: GO sent 12-13 21:1x, lead accepted. Self-check 2 = c2-impeller-loft stale copy (both Error->Ok on the new translation);
  speed -> P2 SPEED-0498-REGEN (core, 237caca415; core has a fix ready). c2-impeller-loft re-translated on f6336bb168 (md5 395ae37a…),
  installed vibex9 ~/qa/corpus + ymini qa-keep/docs/corpus (old *.bak-1128); 0.4.97 statuses refreshed (rel-0.4.97-status.jsonl).
- Mac compat (qa-mac-compat; skips while ymini is unreachable, no vibex9 fallback): 69fcf1a4f MACDIFF 0, known 0 -> compat/mac/known.jsonl
  emptied (bak known.jsonl.bak-1213b): any macOS diff now is new.
- Verify queue (lead 12-13 21:2x): bin/uip-verify-e.sh, two lanes: A vibex9 :478 (uipv.lock, qaslot), B vibe2 :479 (uipv-b.lock, ~/bin/slot,
  only free avail >= 15 GB and no bool gate). Fix verifies (agent != live2) first via uipv-prio/<label> marks. New live2 take commits:
  `u=$(bash bin/arm-l2.sh <from-green> <to-green> <next index>)` (units qa-v-l2cNN, ~12 scenarios each; next index 15), prepend $u to wait4.sh.
  Queued fix verifies: qa-v-boolapp (EV1212-BOOLEAN-ROW-APPEARANCE-ITEM, psui 4eee49fe41), qa-v-matvar (EV1212-MATERIAL-VARIABLE-TAB, psui
  fec719f699), qa-v-psuifix2 (psui 5 subjects incl. 1c121efc), qa-v-csink (core COUNTERSINK pin). Close rows on a match, tell the owner.
  Score queue: ~52 live2 ev1212 units + qa-v-l2c01..14 (ev1213 takes). Most ev1212 misses are remembered values (5 mm vs 2 mm).
- Open rows filed 12-13/14 (owner told): psui EV1212-BOOLEAN-ROW-APPEARANCE-ITEM, EV1212-MATERIAL-VARIABLE-TAB (fix in, verify queued);
  skasm EV1212-SKETCH-ESCAPE-AFTER-KEYS-CANCELS-SKETCH (P2), EV1212-DIMENSION-SECOND-CLICK-PICKS-PLANE; core SPEED-0498-REGEN.
  psui tooltip seed ev1212-fl-reorder-above-input-tooltip-dwell-stay s6 still differs (no row; psui told).
  Add comment rows are left-out cloud rows (DECISIONS 11-16): never count them.
- Closed 12-13/14: EV1211-PS-B (core, 2f60c28f24), POCKET-SKETCH-AUTOHIDE, DELETE-PART-RENAMED-OWNER, SUPPRESSED-SKETCH-ROW-MENU, FIL3,
  VERTEX-MENU-HIDE-ROWS, EDGE-MENU-WITH-FACE-SELECTED (rechecked after 0d115e521a 4/4), SELECT-OTHER-VERTEX-ROW, CONSUMED-TOOL-ROW-MENU.
- PENDING: core (was 240k) not told EV1211-PS-B verified; the lead was asked to relay.

## Earlier (12-10 02:52 UTC)
- v0.4.92 re-cut on green a0a4a6f71 (v3 5d273877fc + Draft opt-out ffb982a761): NO-GO (lead agreed; 05:00 cut skipped). Speed GO (5 docs
  0.93-1.04x of CI v0.4.91, features same; recut.txt), vibex9 compat a0a4a6f71-x9.txt: authored ALL-SAME, NETSTORE 7/7. BLOCKER:
  cli-shell-gpf Shell 3 Error 'Could not shell part with selections.' (Ok in v0.4.91, 0.4.89, cand cc4074a1; Error in bool-v3 and its
  base 45539ae423). cli-suppress-stall / cli-delete-crash diffs = part order only (bool 4c4e18c4bd, intended).
- Unit qa-shellgpf (bin/shellgpf.sh): checks current green, then bisects cc4074a17f..45539ae423 (first-parent, unslotted rb.sh release
  CLI builds on vibex9 via worktree qa-bisect) -> /root/qa-scratch/speed/bis0492/shellgpf.txt, "FIRST BAD ...", SHELLGPF-DONE.
  NEXT: file a P0 TICKETS row to the culprit's owner, message owner + lead (cc), <= 5 lines. Geometry suspects: core a12d52ca9e,
  521abfd0e3, cf15b7d841, f7234b658e; bool 20f13cf5e1; skasm cb9129712b. A fix green by ~16:00 makes the 17:00 cut: then re-check only
  the blocker (userdocs r0491 vs green CLI on cli-shell-gpf) + compat-x9.
- Rule (lead 12-10): a blocked release check (slot order etc.) -> message the lead at once. Slot tickets <= 90 min; uip-verify batches
  <= 7 takes per unit.
- ue470: ue470d 0/14 stopped at s102 (live HORIZONTAL / ours PERPENDICULAR = skasm's c0c58b5bbe). All 28 takes requeued as qa-v-ue470f1..f4
  (7 each), waiting for "a level met on a used edge stays horizontal" in a green.
- Armed rescores: qa-v-l2fix (live2 retakes 4d4626f264: asm-replicate-match-order, import-two-steps-toast-queue, dr454-hole-table,
  dxf485-insert-fix), qa-v-dxfrow (sketch-insert-dxf-select-row, 6b73f9643a), qa-v-b472c, qa-v-bk471, qa-v-bk471dv. Score each on finish.
- 12-10 00:40: killed my overrunning uishards part on vibex9 (exact pids) for the compat; qa-suites continues with later parts.
- Hosts: vibex9; vibe2 via ~/bin/slot (free -g >= 15). Private user docs only on vibe2 ~/lead-private (mode-700 copies in ~/tmp/qa,
  deleted after). compat-check.sh user docs + nightly.sh on vibe2 (backups *.bak-vibex8). Running: qa-depq run-1750, qa-compat-loop,
  qa-suites, qa-nightly, qa-redo-bo463. live REQUESTS: qa 12-10 asks only ps-box-drag-ends-on-plane (FEEL-PS-BOX-DRAG-HOVER).
- Helpers on vibex9 ~/agents/qa-keep/bis (tools/userdocs.py; r0491-cli, recut-cli, bool-v3, qa-4a6b: delete bool-v3/qa-4a6b once the
  blocker is filed). Waiter: bash /root/qa-scratch/bin/wait4.sh (re-arm on every fire). Notes: /root/qa-scratch/resume.md.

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

