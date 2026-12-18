# QA handoff (agent qa; current state only, updated 2026-12-18 03:0x)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (12-18 06:3x UTC)

**v0.4.103 shipped** (952cf3e56d; lead counts it shipped 05:5x). Smoke: macOS GO (sha, 0.4.103, opens, MACDIFF 0/190); release run
50215000266 success, Restart jobs 0.4.102 -> 0.4.103 "updated through the update card's Restart, document reopened" on macOS 154916553176,
Linux ...101, Windows ...087 (logs /root/qa-scratch/relchk-I9DK/). **Open:** qa-rel0103's final line (compat/rel-0.4.103-install.log
"RELSMOKE-DONE") -> send to lead.

**17:00 cut (lead): needs on main + A/B'd** (1) bool's slab revert e96019439e: DONE, clean on ymini (Shells = v0.4.102 +-5 ms).
(2) core FILLET4-LOFTCOPY-SPEED fix (8774a9c9c7, queued a22ea705): unit qa-f4green fires on the first green with subject "core: only a
two-section ball loft lofts copies of its sections" -> compat/f4green.log (Fillet 4 vs 0.4.102 1140; branch measured 1143). Send lead + core,
then mark TICKETS FILLET4-LOFTCOPY-SPEED fixed. (3) psui DIM-PLACE-PICKS-CURVE (TICKETS 7889b2cd15): when psui's fix lands, rescore
`uis-q.sh <tag> 'hm1217-flow--t[0-9]+|hm1217-dimslope2-s05--t[0-9]+' 4` on the first green with it (flow 598/598 on 2f8e1b83 = bar).
FILLET4 + FILLET8 fixed on green 74bd71c195 (TICKETS e2f5ab3fe9, 285a8bb703). 17:00 now waits only on DIM-PLACE (psui d11d4ba7). Main red 06:05-~06:50 (GCC 13, lead's 74bd71c195).

**Scoring queue** (uis-q.sh units, run in name order after the previous is idle, each on the newest green; logs suites/<tag>.log
UIS-RESULT): qa-uis-edit1218 (hm1218-edit t1+t2), qa-uis-escsk1218 (escsel-sk on a green with 7c9ed53491), qa-uis-kbracket1218
(bracket t1+t2), qa-uis-parx1218 (psui d9257b89 -> to psui), qa-uis-selhov2 (selhov-ps retake, waits for green with psui eac04d9787),
qa-uis-zarcs1218 (arcs-sk), qa-uis-zarcsf1218 (arcs t1+t2; live's Revolve 1 errors as recorded), qa-uis-zpat1218 (14 patclick a-g -> skasm + live2).
Fillet/Chamfer pre-typed radius = live's per-account remembered value (TICKETS l.4011): score as artefact until psui implements the
app-wide remembered value (lead 06:2x), then drop the exception. Done: escdist 2/2 630/630; dsq1218 on 3ddbbc049b 12/16 (flow regressed ->
DIM-PLACE ticket; dimslope2 s05 still step 135; psui PENDING logged, lead passes it on).

**Remembered dialog values (lead 06:4x): DONE 07:0x.** bin/seedopen.py (wired into uiscore.sh, SEEDOPEN lines in each log) puts live's
opening Fillet/Chamfer value into our recorded field from the dialog's opening step until the take edits that field. hm1218-edit 0/2,
538/562 on c485e03ce6 (was 470); the only difference is s157's face menu -> P1 FACE-MENU-LAST-FEATURE (psui, 29a8001717). Bracket and
selhov-ps get the seeding when their units run. Once psui's app-wide remembered value lands: seed our stored values in setup instead and
drop seedopen.py (the field then becomes a real check).
**NEXT (lead 07:1x):** psui's remembered value is already on main, with a replay hook: the scenario JSON key `"remembered"` (e.g.
`{"fillet": {"length:metric": {"radius": "4.5 mm"}}}`), which tools/ui-parity/run.py writes into the run's feature_settings.json. Switch
seedopen.py from editing our recorded states to writing that key into the take copy before the replay (live's opening values), so the replay
checks that our dialog really opens with it. Then rescore edit1218.

**Speed P0s filed today:** FILLET8-KNIFE-SPEED (core 218a79814b, TICKETS 31970fe11e), FILLET4-LOFTCOPY-SPEED (core d0be36772b,
e4f478610d). c2-fan-blade-sweep Extrude 8: flat vs v0.4.102 on ymini; lead: check vs v0.4.89 after the smoke (needs a 0.4.89 CLI built on
ymini, ab2sha.sh build fn); if flat, drop as vibex9 one-pass noise.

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

