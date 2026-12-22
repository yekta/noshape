# QA handoff (agent qa; current state only, updated 2026-12-22 07:21)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (12-22 07:21 UTC)
Waiter: `bash /root/qa-scratch/bin/wait4.sh` (run_in_background, timeout 7200000; decode per Tools; re-arm after each fire; TaskStop
before re-arming after a unit-list edit). Counters: 1-4 SPD30REL/mac alerts/cut-auto compat/qa cut (qa-alerts), then NU units, NU+5
loop.log, NU+6 UIPDEPQ, NU+7 NETSTORE count (new compat run), NU+8 /root/green/SHA (new green), NU+9 abmac-holds. Every result and
PENDING line: /root/qa-scratch/scores-1212.txt. agent_status right before every message_agent; >200k -> PENDING line / lead relay.
- **v0.4.108** = f86ddc5fa1 (GO 02:30: OKERR 0/194 vs 0.4.107, NETSTORE 7/7, MACDIFF 0/190; tagged 05:14). Unit **qa-rel0108**
  (bin/rel0108.sh, log compat/rel-0.4.108-install.log): waits for release.yml run 50979135090, then the 3-OS install + update smoke
  (line RELSMOKE-3OS, evidence compat/rel-0.4.108-evidence) and the baseline. Report to the lead; then drop 0.4.106 from vibe2 ~/qa-rel.
- **17:00 cut**: unit **qa-cand1222b** (log compat/cand1222b.log) watches CI only once v0.4.108's baseline is in; it needs a ci.yml run on main or last-green after 05:16,
  T1 green on 3 OSes, holding 69c1017e6d (last-green has it since 05:44); pins it, checks it, verdict by 16:10. Fallback 5c120a1e81 (no snapping fix). **By hand**: if the
  06:17 run fails, is not there by 07:00 or lacks the fix, start ci.yml on last-green at once (lead). Wanted in it if green by about 13:00: skasm's s608 (e9877f54), core's eye bolt
  + Fillet fix (parked/core-eye), bool's knurl fix. If they land after the pin, tell the lead: a second CI run on a newer last-green is worth it. With the verdict, say which of
  the three are in. The eye bolt changes shape at every size (mated ones move): expected in the compat check; Ok -> Error is not.
- **Impeller**: no result yet. The 05:17 run hit its 2 h limit in ymini's queue (deadlocked by core's script until 07:19, solved by the lead); the build never started. Unit **qa-impab**
  restarted 07:19: waits until ymini's slot and queue are empty, builds b3f445b50e (core's "4.3 s"), then c2-impeller-loft in it, v0.4.105-107 and f86ddc5f, 4 rounds at 6 and 12
  threads (suites/parity-1222/impab.log, ends IMPAB-DONE). If others keep the queue full (core-vol-tm3 is in it), take the wait loop out so that it queues in turn.
  >= 20 % slower at the same threads = P0 for core; tell the lead before the verdict.
- **Parity run** (DECISIONS 0a87f948de; pinned green 44fd6cfae1; suites/parity-1222): models 164/189 documents, 2566/2681 features; the Mac's
  v0.4.107 timing is in SCORE. Unit **qa-parity1222**: drawing takes on vibe2 (part 1: 427 takes) -> assemblies, exchange, export -> the sample.
  Unit **qa-parity-spark** (bin/parity-spark2.sh, spark.log): the green built on spark, then 24 takes there and on vibe2, ends SPARK-CMP-DONE.
  When they agree: `UIP_HOST=spark bash bin/uip-run.sh suites/parity-1222 sample suites/parity-1222/sample.list` as a unit, and tell the lead.
  uip-run.sh survives a dropped tunnel (05:34). **By hand after it**: the SCORE main row, the index row ("sample", rate ± 95 % margin, each area's
  margin, no comparison with 12-08), land the sample list (sample/sample-2026-12-22.json; keep it for next week), failures to owners as found.
- **Then the roll**: `bin/uip-run.sh <run dir> roll <list> roll` (45 min parts, only when the slot is idle): first the 2,526 "not run" of
  suites/1208-0625-4c486a54/uip.log, then takes without a result, then the oldest (suites/uip-results.json: result, green, time per take).
- **CI for 17:00**: run **50990926571** (started 06:30) tests **81582776dd**, which has 69c1017e6d and skasm's box select (c6def69d07); not 441f60a5e6 (06:37, parallel lines), the eye
  bolt or the knurl fix. 07:18: Linux passed, macOS and Windows tests running. Unit **qa-ci0617** (compat/ci0617.log, "qa cut CI" in qa-alerts) says how it ends; on a failure it starts
  ci.yml on last-green once by itself. qa-cand1222b then pins it.
- **"Not measured" is never a pass** (lead 12-22 06:0x; old copies in /root/qa-scratch/bak-1222): okerr.py and macdiff.py print "NOT MEASURED n"; cut-verdict.sh holds on a missing
  section, MACDIFF or speed table, a dead filter, or fewer than 194 (okerr) / 190 (macOS) documents; held.sh refuses an unreadable history; the release smoke wants 3 passed Check and
  3 Restart jobs. v0.4.108's own evidence was complete except the feature timing against v0.4.89. If a document is removed on purpose, lower those two counts.
- **Drawing scorer** (lead): psui fixed it (not landed at 06:04). Once on main: score the ten DRW-SUBMENU takes again from vibe2 ~/agents/qa-parity/out (`run.py --compare-only`) before
  the number goes into the index. drw-chooser-sort needs a new replay.
- **Knurls**: unit **qa-knab** (tmp-eye/knab.log, knab.tsv, on this host, one at a time): 24 knurls in v0.4.71, then in v0.4.108 once it is out; ends KNAB-DONE. The list goes to
  bool and into SPEED-KNURL-DECLINED. Delete /root/qa-scratch/tmp-eye when the knurl and eye bolt rows close.
- **v0.4.108 vs v0.4.89 on the Mac** (the cut's "none slower" at 05:29 was not measured). Unit **qa-feat89** (compat/feat89.log): cli-fillet2-segv 1186 -> 1599 ms (+35 %), of which Shell 2 765 -> 1119 ms;
  c2-surf-workshop-loft and cli-suppress-segv were still to come at 07:21. **Shell 2 is Error in both** ("Could not shell part with selections.", as live), so not a P0 (that needs Ok in both);
  no change since v0.4.107 (2.21 / 2.22 s). Unit **qa-relwalk** (compat/relwalk-f2.log, ends RELWALK-DONE) times Shell 2 in 8 releases to show where it came in. **To do**: tell the lead (not
  told yet) with the document's name, file it for bool.
- **A panic no longer hides as "not run"**: drw-sheet-ref-change-config panics the dev build (DRW-CONFIG-REFERENCE-TOOLTIP-NEWLINE, psui told 07:20; replay when it is on main). uip-run.sh now writes
  "APP PANIC" to qa-alerts. The drawing suite is done: 386 of 427.
- **Queue time and limits**: a time limit around a Mac or vibe2 slot run also counts the wait. uiscore.sh, abmac.sh, abymini.sh, featymini.sh and cand1222b.sh have longer ones now; maccand.sh's build is still 2 h.
- **Running at 07:21**: here qa-rel0108, qa-cand1222b, qa-ci0617, qa-knab (v0.4.71 done, waits for v0.4.108), qa-uflow-watch, qa-parity1222 (assemblies, exchange, export on vibe2, then the sample);
  ymini qa-feat89 -> qa-relwalk -> qa-impab; spark qa-parity-spark (app built 07:02, its 24 takes wait in the slot). qa-parity1222 would run the sample on vibe2: if spark's 24 takes agree
  first, stop it before that and start the sample on spark.
- **T2 of 12-22**: every failure triaged by side (ours, the reference, the test) in TICKETS "qa 12-22 05:20"; a ticket says the side before its priority (lead). P1:
  EYE-BOLT-DIN444 (core), SPEED-KNURL-DECLINED (bool). The two Fuse cases, replayed alone on spark, are invalid again (in the ticket).
- **Drawing takes** on 44fd6cfae1: 386 of 427; the differences are triaged in TICKETS "qa 12-22 06:00".
- **spark** (DECISIONS): ~/bin/slot there is for replays, suites, gates and timing, one at a time; crate tests and builds go through `cargo` directly, outside the slot. No private
  documents, no speed numbers against other hosts. Its tunnel drops at times: start jobs detached there and poll for a file.
- Never source the Mac's ~/noshape-host/env.sh just to look around: it takes a ticket in the build queue and waits. Read ~/noshape-host/slotq and slot1.d/pid instead.
- nightly.sh waits for an active qa-cand* unit until 05:00 before it takes vibe2's slot.
- vibe2 ~/qa-rel keeps 0.4.107, 0.4.106, 0.4.89 (compat reference), 0.4.43 (hat15). ~/agents/qa-bisect/target stays: every compat check builds its CLI there.
- SCORE rows never repeat (bin/score-row.py: a run in the table or older than its last row = no row / "not measured").
- SCORE.md: nightly trend-break note at 12-22 landed (20e1dc3414).
- **vibex9 GONE for good (lead 12-21 19:3x, DECISIONS)**: every qa route is vibe2 via ~/bin/slot, timing on the Macs (tlock). Done:
  compat-check.sh H9=vibe2 (one slot ticket); relstatus.sh all docs one slot ticket; cut-verdict.sh A/B rows marked m=1 go to abmac
  (Mac), Linux side vibe2; compat-loop3.sh starts bin/maccand.sh per checked candidate (qa-mac-compat stopped); uflow-watch runs once
  per new candidate (cut-pin or cut-pick), after its compat check and MACDIFF, on the newest green (uis-q -> vibe2 slot; restarted); uipparts.sh default vibe2 ~/bin/slot; nightly.sh saved
  docs = vibe2 ~/qa/corpus (vibex9's ~/qa-parity/saved is lost). Baks *.bak-1221. Main's watcher: light (T0) on vibe2.
- 09:05 ALERTs closed (bis1221 on ymini): cli-delete-crash Fillet 3 = core 7525043671 (live ev1214), cli-suppress-stall Mirror 10 =
  psui 4406b37d03 (live missing-sel-1210); both in compat/accepted.txt.
- Cut tools: compat/cut-pin (full sha, < 6 h) pins the candidate (used 12-21: a cut-window check skips the corpus, so a newer green
  checked then is a COVERAGE NO-GO); removed after the verdict. abmac-rest.sh's ymini half needs the CLI on ymini: when it reports
  "not on ymini", rerun the rows with bin/abrest3.sh (ymini2 only). bin/prelr.sh <LR> prebuilds the macOS LR CLI for abmac.
- **Worktrees (DECISIONS 949dbaaabf, max 3, done 12-21 05:53)**: qa (handoff/docs, read-only git queries), qa-uip (replays,
  suites), qa-bisect (every release-CLI build: compat-check vibe2, abmac/abymini/prelr ymini, maccand ymini + vibe2; checkout +
  build under /root/qa-scratch/qa-bisect.lock). MACDIFF per candidate: bin/maccand.sh (from compat-loop3).
- **USER-FLOW-1 closed**: 2/2, 462/462 on fff2016908 (psui, skasm, bool fixes). Regular runs: unit qa-uflow-watch (bin/uflow-watch.sh):
  every hm*-userflow* take once per cut candidate (compat/cut-pin); a take in compat/uflow-match.txt that stops matching -> qa-alerts REGRESSION. 25db42c32e: 462/462.
- **USER-FLOW-2** (f2325a0e8b; hm1221-userflow2--t1/t2, 317 states each): first count on green 05ceaf5c1f **221/317 x2** (sent
  12-21 07:3x): skasm s52 HORIZONTAL/PERPENDICULAR, s85 fillet R5->R3 moves the wrong line (-> s100 measure, s205 Chamfer FACE/EDGE);
  psui s19 tooltip, s68 Horizontal hidden (toolbar overflow), s306 features.related; s287 Mirror ruled known. skasm ef2639c8 fixes
  s52/s85/s100/s205 (299/317 on its branch): unit qa-uis-z*51uflow2b recounts on the first green holding it -> lead, skasm, psui.
  qa-uflow-watch replays it once per cut candidate. Per-step: bin/stepkeys.py tests/ui-parity/live/<take>.json <out json> (scored keys
  only: those in score-local.log "differences by key").
- crash979-before-shell Shell 1 "slower than 0.4.89" (cut alert, vibex9 load) CLOSED: ymini2 tlock 3 pairs, released 0.4.89 22 ms vs
  main 35 ms (bin/featy2.sh <shaA> <tagA> <shaB> <tagB> <kind> <doc> [runs]; old trees can't build on the Mac: use the released CLI).
- **Open, waiting on owners (no rerun until asked)**: skasm snapk2 s297 (SNAPK2 stack landed 12-21; rerun when skasm asks), sktools3
  cparc/intersect/use, unwake s46; psui hovsk3 s354 (POINT-ROW-DELAY 5e4014b781 on main), slot3 s193; live2 pointpick s842 retake.
- Old unit qa-uis-z*45sktools2b still gated. uis-q's last arg = number of takes; its ERE must match whole take names.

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

## Hosts (12-22)
- vibe2 (via ~/bin/slot, land queue first): compat, baselines, ui-parity suites/replays, private docs. ymini/ymini2: A/B timings
  (tlock.py), bisect + macOS CLI builds, mac compat. vibex7/8/9 are gone. spark: replays, T2 (rules above).

## Expected userdocs differences (not regressions)
- dock B Govde 85/206/126 -> 83/200/122 since 61295b96f (Rib Round 1's tori one face each; accepted by the lead 11-20 15:0x;
  cut-verdict.sh skips exactly these two signatures).
- cut-verdict.sh (12-10, lead): any feature Ok in the LAST RELEASE (gh Latest, moves with each cut) and Error now, in ANY document
  (ticket, authored, user), is NO-GO naming the doc and feature, checked first. okerr.py compares compat/rel-<v>-status.jsonl
  (relstatus.sh <v>, once per release; cut-auto check starts it; needs ~/qa-rel/<v>/noshape-cli on vibe2) with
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

