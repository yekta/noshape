# QA handoff (agent qa; current state only, updated 2026-12-18 03:0x)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (12-19 00:1x UTC)
Waiter: `bash /root/qa-scratch/bin/wait4.sh` (run_in_background, decode per Tools; re-arm after each fire; TaskStop before re-arming
after a unit-list edit). Log of every result: /root/qa-scratch/scores-1212.txt.
- **05:00 cut**: candidate green 92a5c9d2c9 (lead 22:0x): Shell A/B vs v0.4.103 CLEAN (qa-sb2ab2, every row: no Shell > +4 ms; totals
  draft-hang 9754/9749, draft-segv 1072/1076, delete-crash 848/848, fillet2 1648/1650, shell-hang-pre 1867/1866). Newer green
  6e72f9837d adds only psui/skasm sketch UI + docs (no engine). Timers qa-cut-0345 (compat) + qa-cut-0450 (verdict) run on their own.
  c2-surf-workshop-pipe Bsurf Top/Bottom Ok->Info is EXPECTED (core 0a47f3e0a1, live INFO; WORKSHOP-PIPE-BSURF-RELAXED): in
  compat/accepted.txt (lead). Compat loop 8f275a87: same alert lines as f1e5316e, no unaccepted Ok->Error.
- **v0.4.104 DONE**: 3-OS install + update 0.4.103->0.4.104 GO (run 50361449845; compat/rel-0.4.104-evidence), lead confirmed.
- **Gated rescores (qa-uis-*, start on their own, uis-q.sh runs them in name order)**: zzzzzzzzzzzzzzzsk1218 (live2 9694252e on main:
  hm1218-vperp2, -wake, -patdir-1..6, 16 takes -> skasm), zzzzzzzzzzzzzzzzwake23 (live2 16dbf038: wake2/3, 4 takes -> skasm, waits
  for main), zzzzzzzzzzzzzzzzzsnapA/B (TL=suites/snapprio/chunks-noundo, k1-k3d / k4-k6) + zzzzzzzzzzzzzzzzzzglyphs (hm1218-glyphs)
  gated on green with skasm 2d066d4618 (also has snapprio 3ac45fd89e) -> skasm, zzzzzzzzzzzzzzzzzzztransp (hm1218-transp-a/b/c
  t1/t2, live2 8b51ca62, waits for main) -> psui.
- **psui fixes queued (psui sends final shas; then gate units)**: 0df4fae4 runner: held rel_px moves from the drag's start ->
  rescore hovcomb-sk (3 takes, s266 cascade) AND hovcomb-ps P5 s148 (depth 32.7 vs 22); 38f3d108 run.py "###name = #value" owner
  -> vars-e; 477c712b (box window, .features [] == null) -> vars-c/d, hovcomb-ps s57; 6e980ae4 hovcomb-sk S1c; 430d651d (ask psui
  which takes). parx: 1-app 180/180, fails only in 3-app shards (pick answers with something else); psui reproducing 3-app with
  nav trace; rescore on its fix. UNDO-PER-TAB-VARS (vars-a) in test.
- **Dropped from scoring (lead 00:1x)**: hovcomb-ps P4 s261-264 "Make transparent closes by itself" = recorder artefact (click-ok
  fallback's Escape closed it; live keeps it open). START-VIEW-SCALE (b) closed as matching (template-start camera scale = recorder
  artefact).
- **Results tonight**: DIM-PICK-SLOPE5 [x] (6ad00426ec), FACE-MENU-LAST-FEATURE [x] (2c50f39ac6); varsde 604/666 (only scorer
  items above); hovc 888/1137 (runner bug); hovps 450/616 (P2/P3 ok; s57 477c712b, P5 runner, P4 artefact, S6 line (5,5)-(20,5)
  live HORIZONTAL / ours PERPENDICULAR -> skasm); parx3 322/360 unchanged; arcs on 6e72f9837d 792/2038: arcs/arcs-sk only s78
  +VERTICAL (tangent arc (30,0)->(30,20) with hover jumps), vperp s343 fixed, s371 +HORIZONTAL left, PERP-vs-H/V clicks
  (s159/176/210/227/244/386) = skasm's next (SKETCH-LINE-FROM-EDGE-VERTICAL). All sent to owners.
- **qa-uip-emptyq5**: 159 emptyq4 leftovers on 8f275a8754, still running. When done: group first diffs by owner, file/route.
- Tools changed: featms.py prints every row (was top 8: hid totals/faster Shells; .bak-2155), featymini tail -300; accepted.txt
  +pipe Bsurf (.bak-1218pipe); uiscore.sh syncs main's tools/ui-parity to vibe2; bin/alldiffs.py <live> <ours> [max].

## Earlier (12-18 10:0x UTC)

**v0.4.103 shipped** (952cf3e56d). qa-rel0103 ended "RELSMOKE-DONE NO-GO hook doc did not open; glyph 10/12": both rechecked, GO stands
(lead 08:4x): the release app opens cf-snap-hook locally and on vibe2 with the same harness; glyph 10/12 > 0.4.102's 8/12 (goff-del = old
baseline). rel0103.sh now keeps the hook app.log (~/tmp/qa/hook-app.log on vibe2).

**17:00 cut: all three items clean** (lead 10:0x). Bool slab revert e96019439e A/B'd; FILLET4 fixed (green 74bd71c195, 1150 vs 1149 ms,
e2f5ab3fe9); FILLET8 fixed (same green, 141 vs 139 ms, 285a8bb703); DIM-PLACE fixed (green 35c4e48722, hm1217-flow 2/2, 23715a1744).
NEXT for 17:00: the usual pre-cut verdict + A/B on the newest green that afternoon (cut-auto timers 15:45/16:50; no emptyq4 part starts
15:50-17:30). Lead 13:1x: bool d4c2bd6a (Shell slab bound back + the 8dc6 fix, ~14:00 on main) touches the Shells that held
the earlier cut: unit qa-shd4 (bin/shd4-gate.sh -> shd4.sh, log compat/shd4.log) A/Bs cli-draft-segv Shell 7, cli-delete-crash Shell 1,
cli-fillet2-segv Shell 2/3, cli-draft-hang vs v0.4.103 on ymini (featms, 5 runs) once it is on a green. Not done by the pre-cut: the
candidate is a green from before d4c2bd6a.
Lead 14:0x: also core 2969ace3 ("core: an imported face whose loops touch is split into the areas they bound", slow: +72 ms import
check, 75-200 ms per split part) only with core's fix-forward. Candidate = the newest green with neither, or with d4c2bd6a + clean shd4.
Scoring today (scores-1212.txt): parx 3/5 (SKETCH-PARALLEL-OTHER-SKETCH-WAKE psui; rescore queued qa-uis-zzzparx2), selhov-ps 2/2,
arcs/arcs-sk 0/2 s79 (SKETCH-TANGENT-ARC-END-VERTICAL skasm), glyphs 0/2 s135 (skasm GLYPHS P0, rescore when it lands), patclick 12/14
(SKETCH-PATTERN-DIRECTION-ANCHOR skasm), thinreach 0/2 (all reach stages match; rb stage degenerate in live, retake
hm1218-thinreach-rb queued qa-uis-zzzzthinrb). snapprio (3893 steps/take) chunked by bin/chunktake.py into suites/snapprio/chunks
(TL= local-takes mode of uiscore.sh), units qa-uis-zzzsnapA/B. Edit+bracket rescore with the remembered seed: qa-uis-zzrem1218.

**New tickets today:** P1 FACE-MENU-LAST-FEATURE (psui; really thin-face pick reach, psui's finding; live2 thinreach takes queued),
P2 SKETCH-LINE-FROM-EDGE-VERTICAL (skasm, bracket s211; skasm PENDING 262k), P1 DIM-PICK-SLOPE5 (psui, dimslope2-s05 s134, d84d25ea4f; tell
psui). Scores: edit1218 538/562 (seeded), kbracket 624/678 (seeded), escsk 2/2 228/228, dimplace 2/4 1488/1496.

**Queue units** (uis-q.sh, name order, newest green): qa-uis-parx1218 (-> psui), qa-uis-selhov2 (gated eac04d9787), qa-uis-zarcs1218,
qa-uis-zarcsf1218, qa-uis-zglyphs1218 (-> live2), qa-uis-zpat1218 (-> skasm + live2), qa-uis-zthin1218 (-> psui + live2). live2's hovcomb
(ee6d068f9f) is scored by psui first. uiscore.sh 09:2x: shards = min(3, takes) (an empty shard replays every scenario).
**emptyq4** (qa-uip-emptyq4): the 515 non-matching emptyq3 scenarios rerun on green 71d4ef71; on its EMPTYQ3-DONE summary file only what
still differs, by owner, sketch first.

**Remembered dialog values (lead 06:4x, 07:1x): switched 09:5x.** uiscore.sh now runs `bin/seedopen.py --remember <take copy> <live>`
before the replay: live's first Fillet/Chamfer opening values (Radius/Width/Second radius; Distance/Distance 1/2/Angle) go into the take
copy's `"remembered"` key (length:metric / length:imperial / angle:Degree; values the take already has stay), SEEDREM lines in each log. Our
recorded states are no longer edited, so the field is a real check. The old in-place mode (SEEDOPEN, edit1218 538/562 on c485e03ce6) is
kept in the script, unused. Rescore of edit + bracket queued as qa-uis-zzrem1218; selhov2 (gated on eac04d9787) gets it too.

**emptyq3 -> emptyq4** (lead 08:0x): emptyq3 finished on old green ccbaf442 (196/711 match; 71 unrun). Before filing, the 515
non-matching (incl. the 71) rerun on green 71d4ef71: unit qa-uip-emptyq4 (bin/uip-emptyq3.sh with LIST=suites/1218-0808-71d4ef71-emptyq4/list.txt,
4 parts <= 85 min, summary.txt "EMPTYQ3-DONE ..."). Then file only what still differs, by owner, sketch rows -> skasm first; report to lead.

**bool's main fix**: superseded by the revert e96019439e (A/B'd). **Disk**: remove worktrees qa-bisect + qa-bisect2 by exact name once
qa-rel0103 and the ymini A/Bs are done (lead OK'd keeping them until then).

**Script changes 12-18:** cut-auto.sh skips a candidate at or below the latest release tag (lead 06:2x; .bak-1218); wait4.sh fires on
/root/green/SHA only, not red commits (.bak-0617); new: bis-f8.sh, bis-f4.sh, f8fix.sh, f4fix.sh, f4base.sh, f4green.sh, shrev.sh,
featymini-f4.sh (featms filtered to Fillet 4). Timing only on ymini (featymini/abymini), never vibex9. Waiter: `bash bin/wait4.sh` in the
background (re-arm after each fire; decode lines with the `for u in` list).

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

