# QA handoff (agent qa; current state only, updated 2026-12-26 10:18)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (2026-12-26 10:18 UTC)

**v0.4.116 = e69cb64671 is out (05:48), GO on Linux, macOS and Windows.** Its baselines are complete (`bash bin/start117.sh check` says ready).

**The 17:00 list closes 12:30, the lead names the commit about 13:00.**
1. **MOVE FACE FIRST: core-mf4 decides.** It is core-mf3 + the duct fix (848eac7f, in the land queue, may land about 10:45) + the rail fix (lands separately, no sha yet). **The verdict on core-mf4 counts only for a main that has both;** with 848eac7f alone, build main (bin/mfall.sh) and run it again. Unit qa-mf4 waits for its Mac CLI (ymini qa-bisect/cli/core-mf4) and then runs all by itself: live's drafted block, the 844 at 1, 0.1 and 3 mm, infento and
   scissor-lift, every changed body judged, then what looks slower timed alone (errors in both versions first). Result: **compat/mfrules-mf4.txt**, last line MFRULES-DONE; two alerts, after the bodies and after the times.
   - **The lead's rule (10:17), against v0.4.116; core-mf4 goes in if all hold:** no wrong body as Ok that was right; no Ok to Error unless v0.4.116's part was empty or invalid; no hang and nothing over 5 s to its result or error unless v0.4.116 took
     that long too; no move with a usable body over 1 s slower. An error that comes a little later is accepted, so are the sprockets and the linear rail by name. **One fails = the revert goes in; tell core and the lead at once.**
   - A fall in faces (lines "faces") counts as worse unless core has proven it; read those lines too. bin/mfjudge.sh's "odd" is a guess by volume: a tangent round that moves along makes it more than area times distance (cli-draft-segv (4.2127, 20, 20), right).
   - c2-config-parts-linear-rail (-100, 0.0036, 3.1922) out: core expects 61 faces (v0.4.116 and core-mf3: 49, wrong: the rail's rounds are lost) and about v0.4.116's time.
   - Look by hand at c2-duct-multipart (0, 429.1633, 325) and (-300, 429.1633, 325) out: v0.4.116's bodies are wrong there, core-mf3 had them too, core-mf4 should not. cf-transform-pattern (-56.5983, -60.6661, 12.4381) hung in v0.4.116 and has
     38 faces for 34 now: perhaps small walls, against live's rule; core was asked.
   - **Known slowdowns** all in one ticket, MOVE-FACE-SLOWER-SECOND-WAY, with document, face and both times: add core-mf4's.
   - **Revert parked/core-mf-revert (70052ac005) is clean on Linux:** 844 at 1 mm the same as v0.4.116 (compat/mfv2-rev.txt.diff), bool's Linux fix 9 of 9 Ok, v0.4.116 0 of 9 (compat/linshell117.txt). No Mac build (lead).
   - **Deliberate changes for the release's list, Ok to Error, v0.4.116 left the part empty or invalid** (from core-mf3 at 0.1 and 1 mm; do again with core-mf4 and 3 mm): c2-config-parts-linear-rail: (-50.0, -3.6302, 4.9195) both ways, (-50.0, 3.6302, 4.0805) both ways; c2-housing-draft: (12.3663, -13.1403, -0.32) inwards; c2-surf-workshop-britatap: (0.0, 0.0, 100.0) both ways, (133.7689, 0.0, 318.6671) outwards, (133.8976, 0.0, 317.1289) both ways, (55.7072, 0.0, 291.73) both ways, (85.8475, 16.7821, 312.2797) both ways, (93.9197, 8.2864, 336.272) both ways, (95.5441, -15.4605, 279.4235) both ways; clamp-hms: (55.0, -7.0, 6.5) inwards; cli-72L-died: (-53.1146, -1.1167, 20.0) outwards, (-59.9637, -4.0, 0.0363) inwards, (4.0, 39.9637, 0.0363) inwards; cli-draft-segv: (-1.233, 19.2015, 1.0) both ways, (-60.0, 19.8202, 6.0473) outwards, (20.0, 19.9793, 6.1608) inwards, (4.2127, 20.0, 20.0) inwards; cli-suppress-stall: (30.4687, 39.4959, 0.01) both ways; draft-pool-hang-2133: (-30.4021, -3.3864, 21.33) both ways, (-60.0, -3.9523, 10.231) both ways, (20.0, 19.9466, 10.5572) inwards; draft-pool-hang-b184: (-30.4021, -3.3864, 21.75) both ways, (-60.0, -3.9523, 10.441) both ways, (20.0, 19.9476, 10.7671) inwards; motor-mount-jack: (0.0, 0.0, -3.0) inwards, (0.0, 0.0, 60.4968) inwards.
   - Live (live2, 10:03): neighbours go on in their own surfaces, a swallowed one is gone, never small walls: MOVE-FACE-SWALLOWED-CHAMFER (P2, not new). bin/mfb.sh "<cli> <tag>" plays the block.
   - On the final commit: the 844 at 1 mm again with times (bin/mfall.sh <full sha> <tag>; bin/takecli.sh takes an owner's own build when its sources are the commit's).
2. **First look at main 2c61d0be87: finished, nothing worse than v0.4.116** (shapes too: 252 documents, 18,168 bodies, 0 differ; the private five run with the cut).
3. **Early round on main ac1c0d75** (psui-next2, skasm's store fix; unit qa-early117): the whole Classic check on vibe2 (six tickets; suites/oldlook/ac1c0d75.txt) and must-117 on spark (155 takes, three tickets; suites/main1224/ac1c0d75-must117.txt).
   If nothing after it changes a picture, bin/lookof.sh takes the Classic result for the named commit.
4. **spark:** qa-verify116b (DRW-ESC-ENDS-TOOL, ERR-SEL-RED-ALL-INPUTS; suites/main1224/63a93a01-verify116b.txt) and qa-edgeshort (tmp-em/edgeshort.txt: 9092bc31 should miss, 0f18f2f7 and v0.4.116 pass; then a line in docs/TESTS.md).
5. **Old rows:** done today with v0.4.116: 11 more, the old fillet speed rows measured again (only the impeller's four are left), rings-loft's edits. Next: takes of the open "to verify" rows when spark has room.

The Mac: a move v0.4.116 never ends (cf-transform-pattern) needs a limit in every script; tmp-prof/mfx.py has 90 s now. ssh cut off by a timeout leaves the remote run going: look for it (`ps`, parent 1).

**17:00 cut:** `bash bin/start117.sh check`; `python3 tmp-em/mk117.py; python3 tmp-em/mk117b.py`; `bash bin/start117.sh <sha> <CI>`. It starts everything: samekern, corpora (up to 6 processes), private documents on vibe2, Mac against Linux, times, Shell picks, fillets, loopcheck, triadcheck, tooltips, the whole Classic check, the short edge take, asmopen.
| land | what is checked for it |
|---|---|
| core-regr | Ok to Error over the corpora, fillet picks, never43, sizes |
| skasm-middle | middle117.list (65 takes) and all edgemid takes, in must-117; hm1224-edgemid2: hover and click both take the front edge, also at end points and centres |
| skasm-asmopen | asmopen117.sh: 237 documents and a synthetic one with derived parts, opened cold by both CLIs: placements, masses, times |
| bool's 33 s Shell | Shell picks, shapes, times |
| bool's Linux fix | by hand: linshell117.sh <new cli> <v0.4.116 cli> on vibe2 (three Shells, three times each), Linux times |
| core's Move face | by hand: bin/mfall.sh <full sha> <tag> |
| psui-land1 | triadcheck (an arrow pressed before it is lit), hm1225-boxout-ps, -drw-orddrag, -balloondrag |
- Takes: must-117 (155, three tickets) first; rest-117 (153 old ones v0.4.116 never played, five tickets) only when must is done before 15:30.
- Worktree qa-bisect stays until after the cut: clis112.sh, maccand.sh and app-v2.sh build the candidate from it. Then delete it here (2 GB) and on vibe2 (~/agents/qa-bisect, 7 GB).
- An empty result means "not measured". Arrow presses: once lit 40 of 40 or red; right after arriving at least 21 of 40.
- Known, no hold: sectmid s30, boxout-ps s34, hm1223-edgemid2 t1's tooltip, Classic pictures 1 to 4 pixels off (`python3 bin/classicread.py <part> oldlook-<sha8>`), the exempt picks (store/exempt33.json).
- **Tooltips:** `bin/tipab.sh <old app> <new app> 6 <name>` as a unit, here, with nothing else running on vibe.
- **After the release:** installs and updates on three systems with a part and a drawing (.github/release), always from two versions back; bin/rel0116.sh as the model for the baselines; the two saved looping documents stay in ~/keep/qa.
- **Afterwards:** arm qa-nightly for 12-27; `systemd-run --unit qa-compat-loop … bin/compat-loop3.sh 0.4.116`; baseC again (`sparktakes.sh 7d4b8303 main479a8b79 baseC suites/main1224/baseC.list 1`, then first114.py); spark's loopall.sh and loopplay.sh back from their -real.sh.

The waiter is bin/wait5.sh (in the background, one at a time; alerts /tmp/lead/qa-alerts). In Bash calls never `rm` with a variable in the path. Take every time from `date -u`.

**Notes that still matter**
- Dark compares: a take's "theme": "dark" leaves the UI kit light; use "config_files": {"preferences.json": {"darkMode": true}} for both builds.
- A replay or slot run's time limit also counts the wait. A take that times out at load over 24 is not measured.
- A build of an old commit on the Mac never goes into agents/qa-bisect's folder from another tree (old file times leave stale code).
- Never source the Mac's env.sh just to look: it takes a ticket. Read ~/noshape-host/slotq and slot1.d/pid.
- spark: ~/bin/slot is for replays, suites, gates and timing; builds go through `cargo` outside it. No private documents.
- If ec116-reedit-swap's miss comes back, keep the run's dump. Looks-only differences aren't filed (docs/DESIGN.md).
- Kept data: vibe2 ~/keep/qa (picks, reopen, compat-v0443, clis, apps, pylib), second copies in /root/qa-scratch/keep-copy.

**Waiting for others, or when there is room**
- hooksnap s629 and s649 (skasm); KNURL-10X71-CP30-FAILS (bool: good v0.4.52, bad v0.4.53); live2's five re-recordings; psui's hovsk3 s354 and slot3 s193.
- The first green with 0a30895930: drop flow 3's rule from uflow-watch.sh. qa-uflow-watch again when vibe2 is calm.
- Assemblies missing in assemblies.log (vibe2 ~/qa-par/models), then the exchange suite, export score, qa-parity1222, SCORE rows.
- The roll (`bin/uip-run.sh <run dir> roll <list> roll`): the takes not run in suites/1208-0625-4c486a54/uip.log, then the oldest.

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
  Since 12-23 the file-compat baseline is the last release too (bin/lastrel.sh). Baks *.bak-1210.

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
- Speed: mac/opentime.py, mac/modeltime.py (vibex7 copies in ~/keep/qa), bin/nightly-sum.py, mac/live-regen.json.
- Live's times (live 11-17): bin/livetime.py reads <models>/<doc>/live.jsonl: the last "fresh-copy" line (median of 3
  fresh copies) else "open-sum" (no timing_kind); per_feature_ms by name or featureId, mapped to names. The nightly rebuilds
  mac/live-regen.json from it (its 84-doc set kept; .kinds beside it) and the SCORE row says "live: N of 84 fresh-copy";
  speed-gaps.py uses it too. live is re-timing the ~30 slowest documents, so live's totals move: the knife 408 -> 622 ms.
  livetime.asm_open(<doc dir>): live's "assembly-open-solved" (open_solved_ms, the assembly's tab clicked in the open
  document until the Instances (N) count is final; 5 of 24 at 14:20, e.g. corexy 6125 ms). Ours isn't timed yet: the
  assembly suite saves no documents (NOSHAPE_PARITY_SAVE is Part Studios only); decision asked of the lead 14:20. qa-w7-nightly restarted 11:29 to take it.

