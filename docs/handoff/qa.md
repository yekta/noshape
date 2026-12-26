# QA handoff (agent qa; current state only, updated 2026-12-26 09:25)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (2026-12-26 09:25 UTC)

**v0.4.116 = e69cb64671 is out (05:48), GO on Linux, macOS and Windows.** Its baselines are complete (`bash bin/start117.sh check` says ready): 195 documents on Linux, 0 Ok to Error against v0.4.115 (done 07:40; bool's gate took vibe2's slot at 07:40).

**Lead's list (07:32, 08:5x; the 17:00 list closes 12:30, the commit is named about 13:00):**
1. **MOVE FACE FIRST: MOVE-FACE-WRONG-BODIES (P0) holds the cut.** core-mf1 (962446099b) and core-mf2 (feab41909a = d8bdeda6) are on main. Core works on the fix since 09:25; not clean by 12:15 = both come out with parked/core-mf-revert (70052ac005). v0.4.116's way goes first; where it hangs, fails or misses the check (valid, a part left, volume) the new way tries; no part or an invalid body = Error; only the volume odd = v0.4.116's body stays, with a ticket by name.
   - **core-mf2 against v0.4.116, 844 faces each:** 0.1 mm three wrong bodies called Ok and a wrong one for an Error; 1 mm two (cli-draft-segv (-60, 19.8202, 6.0473) in, cli-delete-crash (22.6805, 24.2207, 0) out); 3 mm none. No hang left but two at 3 mm that v0.4.116 has too (rust-zero-solid-f197 (1.3322, -38.6931, 19.6261) in, c2-hex-bookcase-derived (4.8706, 90, 3.503) out). Lists compat/mf-d8bd-<mm>-x.txt. scissor-lift and infento are right.
   - **The five Ok to Error at 0.1 mm are meant** (v0.4.116 left no part: draft-pool-hang-b184 and -2133 (-30.4021, -3.3864, z) both ways, cli-draft-segv (-1.233, 19.2015, 1) out): on the release's list of deliberate changes (lead 09:18).
   - **v0.4.116's bodies count as right, except where its volume jumps** (c2-duct-multipart from 1 mm, compat/mf-duct-x.txt). **On the release's list of deliberate changes too, by name, once the final build has them right:** c2-duct-multipart (0, 429.1633, 325) both ways, (-300, 429.1633, 325) out and (-130, 125, 50) both ways from 1 mm, (-600, 332.0365, 378.565) in at 3 mm. **live2 09:3x: the sloping sides do follow at 1 mm, no small walls (6 faces, +1193.886 mm³ on a 1200 mm² top).** So side walls are wrong, and a duct move is right only with its v0.4.116 face count and a volume that goes on from its 0.1 and 0.3 mm results (mf-duct-x.txt); with walls it isn't an improvement, whatever the volume says. motor-mount-jack (0, 0, -3) in: MOVE-FACE-JACK-FOOT, no hold.
   - **Out now (all units here, alerts in /tmp/lead/qa-alerts, read up to line 3272):** qa-mfall-70052ac0 = the revert branch's CLIs (Linux on vibe2 ~/keep/qa/clis/70052ac0, log compat/maincli-70052ac0.log; macOS third in ymini's queue, ticket 1798276775.65275, log compat/abmac-build-70052ac005.log), then the 844 at 1 mm only (compat/mf-rev-1.txt; compare with v116-1: must be the same) and infento (compat/infento/rev-*). As soon as the Linux CLI is there, by hand as a unit: `bin/linshell117.sh /home/ngyekta/keep/qa/clis/70052ac0 /home/ngyekta/qa-rel/0.4.116/noshape-cli` (bool's Linux fix 35bc83985f; compat/linshell117.txt).
     qa-shapes-2c61d0be: waits for ymini2's slot (compat/2c61d0be-shapes-final.txt). qa-verify116b and qa-edgeshort: spark, behind others (suites/main1224/63a93a01-verify116b.txt, tmp-em/edgeshort.txt).
   - **When core names a fix:** build and run it before it lands: `systemd-run --unit qa-mfall-<sha8> … bin/mfall.sh <full sha> <tag>`; then per size `bash bin/mfjudge.sh v116 <tag> <mm> <full sha> | sort` (WORSE, better, faces, volume; a fall in faces counts as worse) and `python3 tmp-prof/mfcmp.py v116-<mm> <tag>-<mm>`. Slower-looking ones at 1 mm alone, with tlock and onepicks.py; c2-housing-draft (0, 0, 0) out was 0.31 -> 0.48 s with core-mf1 (only this one may go in slower, lead 08:5x).
   - On the final commit (about 13:00): the 844 at 1 mm again, with times. If the revert goes in, the hangs are known, as in v0.4.116.
2. **First look at main 2c61d0be87: nothing worse than v0.4.116.** Opens, infento, 1688 Shell picks, fillets, 322 size picks and feature times (253 documents, 0 slower, 0 Ok to Error) are done. Left: qa-shapes-2c61d0be (252 documents, waits for ymini2's slot).
   11d2a5d62a: infento the same as v0.4.116; the other 842 Move faces none worse in result.
   Verified today with v0.4.116's Mac CLI: 25 old speed and suite rows ticked; the November suite lists replaced by MODELS-1222-SHEET-METAL and -CORE. SCORE has the Mac table for v0.4.116 (77 of 84 faster than live).
3. **spark:** qa-verify116 is done (78 of 99 match; 17 rows verified, 9 open with what differs, 97a749f391). qa-verify116b (10 takes: DRW-ESC-ENDS-TOOL, ERR-SEL-RED-ALL-INPUTS; suites/main1224/63a93a01-verify116b.txt) and qa-edgeshort (the short edge take on 9092bc31 = missing, 0f18f2f7 and v0.4.116 = passing; then a line in docs/TESTS.md; tmp-em/edgeshort.txt) wait behind design's compares.
4. **SPEED-GAMMA and SHELL-HANG-SHELL5-SPEED:** done, causes in the rows (d7f24c2d23): gamma's Boolean 2 spends 58 % on merging faces afterwards, Shell 5 and GPF's Shell 3 two thirds in cutting the wall slabs one by one; the impeller 63 % in fillets. Sampling: ymini qa-cut/prof/prof.py and ch.py.

**17:00 cut:** `bash bin/start117.sh check`; `python3 tmp-em/mk117.py; python3 tmp-em/mk117b.py`; `bash bin/start117.sh <sha> <CI>`. It starts everything: samekern, corpora (up to 6 processes), private documents on vibe2, Mac against Linux, times, Shell picks, fillets, loopcheck, triadcheck, tooltips, the whole Classic check, the short edge take, asmopen.
| land | what is checked for it |
|---|---|
| core-regr | Ok to Error over the corpora, fillet picks, never43, sizes |
| skasm-middle | middle117.list (65 takes) and all edgemid takes, in must-117; hm1224-edgemid2: hover and click both take the front edge, also at end points and centres |
| skasm-asmopen | asmopen117.sh: 237 documents and a synthetic one with derived parts, opened cold by both CLIs: placements, masses, times |
| bool's 33 s Shell | Shell picks, shapes, times |
| bool's Linux fix | by hand: linshell117.sh <new cli> <v0.4.116 cli> on vibe2 (three Shells, three times each), Linux times |
| core-mf1, Move face 2 | by hand: bin/mfall.sh <full sha> <tag> |
| psui-land1 | triadcheck (an arrow pressed before it is lit), hm1225-boxout-ps, -drw-orddrag, -balloondrag |
- Takes: must-117 (133, three tickets) first; rest-117 (153 old ones v0.4.116 never played, five tickets) only when must is done before 15:30.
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

