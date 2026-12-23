# QA handoff (agent qa; current state only, updated 2026-12-23 02:58)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (12-23 02:58 UTC)
Waiter: `sleep 5; bash /root/qa-scratch/bin/wait4.sh` (run_in_background, timeout 7200000; re-arm after each fire; `pgrep -f wait4.sh`: it dies with the session). Every new "qa cut" line in /tmp/lead/qa-alerts fires it.
One look at everything: `bash bin/st.sh [alert lines] [log lines]`. Results and PENDING lines: /root/qa-scratch/scores-1212.txt. agent_status right before every message_agent; >200k -> PENDING line / lead relay.

**1. The release of 12-23 (v0.4.110): candidate 0c19c020e547d08dd483ef8778f91126bedb5dde** (both of core's fixes and skasm's frame fix c73234283e; on main 02:31)
**Verdict to the lead by about 06:00** (cut about 06:30): `bin/cand1223.sh verdict <full sha>`, then GO / NO-GO with numbers. A sign of a NO-GO goes to the lead at once. Notes: /root/lead-scratch/notes/v0.4.110.md (name a line a check contradicts).

Done, with its result:
- **Our green** holds the candidate (f9aa846dca at 02:34 and later). **CI 51228854660** started 02:31: at 02:58 5 jobs passed, 8 running, none failed. The old run 51215123271 is cancelled.
- **Shapes against v0.4.108** (compat/0c19c020-shapes.txt): 0 lost, the same 20 differences as 0f24611e22, all explained then.
- **Impeller like for like** (compat/ll-0c19c020.txt, `python3 tmp-ll/sum.py <file>`; medians of 3 at 02:55, round 5 of 5 running at 02:58): native part close (44 565 -> 589 ms, 48 187 -> 216); candidate's part imported: only 48 over the limit, 1.62 -> 2.08 s. That is the volume
  check after a blend's Boolean (8215691d13). **Doesn't hold the cut** (DECISIONS 08003bb2be): list it with its number.
- **Knurl's volume query** (compat/vol-0c19c020.txt, ymini2, in turns): 4.62 -> 5.41 s, +17 %, under the limit. List it with both medians; ticket SPEED-KNURL-VOLUME (P2, core) is on main. The knurl feature itself: 110 s in v0.4.109, 10.6 s in 0f24611e22 (one run each).
- **A/B** (compat/abmac-rest-0c19c020.txt.tmp until it ends): c2-hunting-knife 1.06 -> 1.09 s, ok. The others follow.
- **Every feature** (compat/featspeed/0c19c020.txt, not finished): knife Fillet 8 82 -> 165 ms, under 0.1 s: passes, **P2 ticket for core still to file**. Impeller as saved: 41 17 -> 119 ms, 44 565 -> 988 (Error in both), 46 31 -> 169, 47 58 -> 285, 48 189 -> 2160, all 5252 -> 7045 ms: ruled, they don't hold (feature 39
  fails in v0.4.109 and builds now, so they work on another part); 44 is FILLET-FAIL-SPEED-43 (P2). NEAR: impeller 30 Fillet Stevenrohr zum Halter 159 -> 234 ms (+75 ms, under 0.1 s).

Running or queued, and what each wakes me for (every end is a "qa cut" line):
- **qa-cand1223** (log compat/cand1223-0c19c020.log; gives up 05:16; its line "all measured and clean" or the list of what is missing). In it: the compat check (Ok -> Error 0 of 195, NETSTORE 7/7; running in vibe2's slot since 02:50), A/B of the other documents (ymini2), MACDIFF (maccand.sh after compat, needs ymini), the ten full walks
  ("qa cut full shapes": must be **10 of 10** before a GO; six on ymini, four private ones here), then the seven knurls on this server (v0.4.108's times are the saved ones of 12-22, limit 5 GB; about 1 GB needed). qa-maclin-0c19c020 = MACDIFF's Linux half, in vibe2's slot.
  The six on ymini: c2-impeller-loft, c2-impeller-loft-main24bb14c0dc, c2-parting-line-draft-parting-line, c2-rings-loft, cf-spur-gear, cf-surface-pattern. The lead moves tickets on ymini with mac-first.sh: ask, never slot-first.sh.
- **qa-featspeed-new** (ymini): "qa cut features". cand1223 doesn't look at it: read the list by hand, 252 documents, 0 NOT MEASURED, every SLOWER line explained.
- **qa-llmac-0c19** (ymini2): "qa cut like-for-like".
- **Replays on vibe2** wait for a load under 24, twice (it was 55 at 02:58), and repeat after HOST BUSY; "qa cut replay <tag>", results suites/<tag>.log:
  - **qa-calmq-five109**: the five open takes on the **released v0.4.109 app** (from its .deb, /root/tmp/qa/five-0.4.109). Misses there too: old, ticket. **Matches there and misses in cf7: a regression, holds the cut**: the lead and skasm at once.
  - **qa-calmq-cf7**: the seven takes that differed on 0f24611e22, on today's green (HOST BUSY at 02:51).
  - **qa-calmq-tile1223b** (2 takes); **qa-calmq-frame1223** (18 slider / fillet mate takes; joins only after five109 is in the queue).
  - **qa-five0330.timer**: if five109 isn't in vibe2's queue at 03:30 it alerts: tell the lead, who then holds the land queue.
- **qa-v2done**: "qa cut vibe2 jobs": all candidate jobs on vibe2 are through -> tell the lead (bool's gate waits). Until then nothing else of mine starts on vibe2.
- **qa-uflow-watch**: user flow 4 on a green with the candidate (534/534 expected). qa-cut-0345 / -0450 timers are the old automatic checks.
- **To replay by hand if there is time**: takes for psui's 895d89bbf8 (arc's glyph row) and 9cb672443d (a drawing dimension's corner), on main since 0f24611e22; I found no recording by name yet.

The seven takes of 0f24611e22 (suites/candflow1223; 21/28, 1935/2042 states). Five are open: **text23-hover-select** s23 (a click inside a letter selects nothing, live the text; matched there on 12-09: look first; suspect 898a7e0df4, not shown), **sketch-hover-over-a** s39 (Dimension on two points opens no value box),
**sketch-hover-over-d** s65 (Construction lit with three shapes picked, not in live), **ev1215-fillet-corner-order--t1 / --t2** s40 (our tool reads Construction, live Dimension; maybe the same cause as -d). Old: sketch-hover-over-b s74. Expected to match now (094cc4e2d8): frame-feature-menu-update-linked s5.

- **After the release**: import c2-impeller-loft again with vibe2's refs.jsonl of 12-22 19:12 and check #43 119,958.180 -> 119,991.945 mm3 and #47 119,542.004 -> 119,672.931 (core); my copy holds guessed picks for #43. Delete tmp-eye, tmp-ll, rel0109, /root/tmp/qa/five-0.4.109, ymini2's qa-cut/ll and qa-cut/vol
  and spark's ~/agents/qa-cand. genesis and the ~70 other missing models into the Ok -> Error and shapes sets; featspeed into cand1223.sh / cut-verdict.sh. Compat loop is stopped (compat/stop-loop): restart it. 3-OS install and in-app update smoke.
- Named in the verdict: the impeller saved by plain main is slower than in v0.4.108 (5.25 / 7.01 s on ymini, accepted by the lead 12-22 20:47). Look again: cli-suppress-stall 0.73 -> 0.87 s (Chamfer 6), qa-1026-main 0.21 -> 0.25.

**2. Hosts**
- **vibe2**: 30 GB, no swap. No second memory-heavy job of mine while both land slots test; nice 19; only the 05:00 checks go ahead. A run of mine that ends with SIGTERM was stopped by the memory guard: start it again. Paused there: my assembly runner rest-runs.sh (pid 1196398, SIGSTOP); when calm `kill -CONT` it, then rerun **asm-hinge-live**.
- **spark**: replays run 6 apps at a time (DECISIONS ed7cd66965; compat/uishards-part.sh does it by itself there; vibe2 3). A take that differs while a build ran beside it is replayed before it counts. Since 23:50 its lanes take takes from one shared list, longest first, and bin/uip-pack.py puts takes over 1,000 steps in tickets of their own, six side by side (lead); tested with a stand-in runner only: look at the first real part (lit1222 or sample-3).
- **This server** also runs live2's browser: anything of mine that can grow runs as a unit with MemoryMax and MemorySwapMax=0 (19:20: my knurl took 11.6 GB and cost live2 two takes). NOSHAPE_BOOL_FALLBACK=0 keeps OCCT out of a Boolean test.

**3. Running units**
- **The candidate's units**: section 1.
- **lit1222** (done 02:51 on 08003bb2be: 6 of 13, 910/1012; sent to skasm). After the cut: rerun sketch-mirror-box-select and ev1214-sketch-three-lines-selected-toolbar-coincident on the first green with skasm's batch a07643bb, then tick the rows that match. sn152-near-horizontal waits for 6f18f21ee4, the hm1220-zreach preach-36 takes for 8cbd762f69 (rim branch, sha in the relay; their start tooltip is the recording's). hm1222-userflow5 s178 is an open P3.
- **qa-sample-spark / qa-samplerest-spark** (green 5cb14ec2fd; suites/sample-1222/sample.log = 296 sketch takes, rest.log = the 864 others). sample-1 104 of 119, sample-2 141 of 164, rest-1 141 of 160, rest-2 74 of 81 (2262 of 2328 states); sample-3 (14 takes) and rest-3 are next in spark's slot (it moves again since 02:55; a psui replay had hung). Read, with causes in scores-1212.txt (12-23 00:15 to 00:35): sample-2 is skasm's except the outdated recordings; rest-2's four went to psui (overlap-two-parts-menu-rows and rp517-chip-x fixed, not on main yet: replay both; mp410-face-tab and hm1218-thinreach-rb t2 being replayed by psui). hms1215-dim-d--t2 not run. **Outdated recordings don't count against us** (lead 00:3x): suites/sample-1222/outdated.json; retakes asked in REQUESTS (also tx178-rclick, undecided).
  **After each part**: failures by side, cause and owner to the lead, skasm, psui; look at every differing number, not only the first (the slider on a fillet looked like 0.00002 mm and was 126 mm). **After both**: SCORE main row, index row ("sample", rate ± 95 % margin, each area's margin, its green, no comparison with 12-08), land sample/sample-2026-12-22.json.
- **qa-uflow-watch**: USER-FLOW-1 and -4 on each green whose code or takes changed (231/231, 534/534), -5 with its start copied (221/249), -3 only when vibe2 is quiet until psui's 0a30895930 is green (then drop its own rule from uflow-watch.sh), all but 3 per candidate. One loop only. 12-22 23:54: its run on vibe2 was stopped for load 79 (counts as HOST BUSY); it tries again when the load is under 24 twice. 
- **qa-parity1222** (assemblies, exchange, then the export score; PARITY1222-DONE).

**4. Waiting for others**
- **hooksnap s629 / s649**: 8482f3e686 does NOT fix them (green 751cc13dc0: t1 648, t2 650 of 668, as v0.4.109). skasm sends the sha for s629 -> replay both takes; s649 waits for live2's SLOT-RIM-DRAG. Open until my replay matches (lead).
- skasm: e638462613 (hooksnap s629) and 72dae78d2c (sk547 s14) are on skasm-next: replay hooksnap t1, t2 and sk547-line-rubber-hover-mid when they are green.
- psui's three drawing takes (tolerance-max, -min, text-above-below) and its branch fixes 16f6697118, 4f8ceb8d1c, 32bdb6767c: rescore when landed. Also drw-ordinate-reset-menu and drw-revision-table-hide-callouts-ok on a green with c7dcf45f96 and 6558af553c.
- bool: KNURL-10X71-CP30-FAILS (last good v0.4.52, first bad v0.4.53, first suspect 6f2fe7b9e9). skasm: ASM-SLIDER-FILLET-ORIENTATION-BACK. core: #43 / #47 volumes -> walk the saved impeller again (bin/i43shapes.sh <sha>).
- live2: retakes in REQUESTS "qa 12-22 19:48" (check the entry is still there: its save dropped the first one) and the three doubtful sketch recordings; replay each when it lands. Append to REQUESTS with >>, never rewrite it. **KEEP-TOOLS-SEED-STALE**: live2 corrects 13 Boolean takes (its c5566261); replay them when that is on main; until then they aren't counted against us (lead 20:47).
- **Drawing takes**: 414 of 417 scored or matching (the 7 never-scored ones match, 89 of 89 states, four after evening out the tab's name; SCORE not updated for them yet).
- **Before the roll**: suites/parity-1222/roll-first.list (11 ev1212 takes of two old verify units that could never fire; stopped 12-22).
- **Then the roll**: `bin/uip-run.sh <run dir> roll <list> roll` (45 min parts, only when the slot is idle): first the 2,526 "not run" of
  suites/1208-0625-4c486a54/uip.log, then takes without a result, then the oldest (suites/uip-results.json: result, green, time per take).
- **"Not measured" is never a pass** (lead 12-22; docs/TESTS.md; old copies in /root/qa-scratch/bak-1222): the gate scripts hold on anything missing. cut-verdict.sh wants at least 194 (okerr)
  and 190 (macOS) documents: if a document is removed on purpose, lower those counts.
- Delete /root/qa-scratch/tmp-eye (CLIs for the knurl runs) after the candidate's knurls; the eye bolt row is closed.
- **A build of an old commit on the Mac** never goes into agents/qa-bisect's folder from another tree: old file times would leave stale code in the next candidate CLI. Own folder, target cloned
  with `cp -cRp`, both removed after (bin/impab.sh).
- **Queue time and limits**: a time limit around a Mac or vibe2 slot run also counts the wait. uiscore.sh, abmac.sh, abymini.sh, featymini.sh and cand1222b.sh have longer ones now; maccand.sh's build is still 2 h.
- **T2 of 12-22**: every failure triaged by side (ours, the reference, the test) in TICKETS "qa 12-22 05:20"; a ticket says the side before its priority (lead). P1:
  EYE-BOLT-DIN444 (core), SPEED-KNURL-DECLINED (bool). The two Fuse cases, replayed alone on spark, are invalid again (in the ticket).
- **spark** (DECISIONS): ~/bin/slot there is for replays, suites, gates and timing, one at a time; crate tests and builds go through `cargo` directly, outside the slot. No private
  documents, no speed numbers against other hosts. Its tunnel drops at times: start jobs detached there and poll for a file.
- Never source the Mac's ~/noshape-host/env.sh just to look around: it takes a ticket in the build queue and waits. Read ~/noshape-host/slotq and slot1.d/pid instead.
- nightly.sh waits for an active qa-cand* unit until 05:00 before it takes vibe2's slot.
- vibe2 ~/qa-rel keeps 0.4.108, 0.4.107, 0.4.89 (compat reference), 0.4.43 (hat15). ~/agents/qa-bisect was removed 12-22 (lead); a compat check builds its CLI there again.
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
- **Open, waiting on owners (no rerun until asked)**: psui hovsk3 s354 (POINT-ROW-DELAY 5e4014b781 on main), slot3 s193; live2 pointpick s842 retake.
  skasm's (snapk2, sktools3 cparc/intersect/use, unwake) all match on its own spark replay of 21e0728b44's sketch code (t1 each); skasm updates the tickets and replays 97 more sketch takes itself: don't queue those.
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

