# QA handoff (agent qa; current state only, updated 2027-01-01 09:15)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## START HERE (2027-01-01 09:15 UTC)

- **0.4.126: GO given 02:27 for eaacedfc81; tagged v0.4.126, release run 53076865795.** Verdict /root/qa-scratch/compat/verdict-0.4.126.md (what ran on which build, what wasn't
  measured), short form go-0.4.126.txt beside it, everything after 0.4.125 in after-go-0.4.125.md (newest last).
- **0.4.126 is published (05:39:58) and its install and update checks are done.** In-app update from 0.4.125 (run 53095997466) and 0.4.124 (53096118093) on Windows,
  Linux and macOS, old downloads gone, the user's files kept; a waiting download survives two restarts on Linux (main 673c1110 against the real feed). Mac install
  (compat/rel-0.4.126-mac.log): Gatekeeper, fresh, over 0.4.124 and 0.4.125 good. Its NO-GO was false: the part's picture had to be the same to the byte.
  - `bin/relopen.py` now compares the body itself and allows 3 of 255 colour steps (lead), with the count of pixels printed; a body 0.01 mm taller and one face in another
    colour were both caught on the Mac.
  - **For look (ao.wgsl, 0.4.125 -> 0.4.126):** a 60 x 40 x 15 mm plate with an 18 mm hole, isometric, 800 x 600, CLI on the Mac: 6943 of 480000 pixels differ, by at most 2 of 255,
    every one brighter in 0.4.126. Pictures: /root/qa-scratch/compat/relopen126/old.png and new.png.
  - The release check fails on a download left behind since ebb9046601.
- **For 0.4.127's checks (lead 01-01):** the waiting download over two restarts with the RELEASE program 0.4.126: `gh workflow run qa-os.yml -f update_from=0.4.126 -f restarts=2`
  (Linux, macOS, Windows; check_restart.py closes and starts the app while the update waits; a second download is a fail). Tried 07:06 from 0.4.125
  (run 53104590137): all three systems download 0.4.126 again after a restart, as they must: the cure f7476dd020 came with 0.4.126. So 0.4.126 has to pass. On Windows
  the app is ended by force (it runs as another account). On main since 08:26 (9d55a982).
- **The 44 dialogs in New (dab6101274; newlook/dsg/a125-new.txt): 33 match live, the other 11 gone through 01-01.**
  - Tickets: doc-tab-manager-search (TAB-MANAGER-S-OPENS-TOOLS-NEW-LOOK, P3 design), cl100-picked-frames (PLAYER-CUT-LIST-TOOL-TAKES-THE-STRIP-BUTTON-NEW-LOOK, P3 psui:
    46 takes that start from frame-l say nothing about New until the player is fixed).
  - Match live when compared by hand (live's file wasn't in the folder used): tg110-reedit-standard, tg216-frame-ok, ver-search-history.
  - Same in Classic: sketch-insert-dxf-select-row (ticket closed by psui 12-26), asm-standard-content-edit-instance (our first standard part is another than
    live's: known, TICKETS "Standard content, first item inserted"; the one difference of New alone is a click of the recording at an empty place 20 px beside).
  - The recording points at fixed window pixels, where New's panel or menu has another row: drw-gtol-type-list, drw-weld-panel-lists, drw-sheet-properties-custom-zones,
    asm-section-view-edit (only the row lit under the resting pointer). Classic matches in all four. Not seen in New: custom-zones' tooltip and its
    Include border; needs a take that names them.
- **Cleared 01-01:** vibe2 ~/agents/qa-cand; here the builds 21f3f770, 805e3e19, 9b986492, dab61012. **vibe2 ~/agents/qa-keep is a LINK to ~/keep/qa: never
  delete through it.** qa-dbllane now takes green 673c1110 as main (its first 11 pairs were on 21f3f770). Kept: a5/eaacedfc (0.4.126), a5/eeacf2ae (0.4.125), cand126.
- **On spark, nothing of it holds the release:** the rest of the 122 drag recordings (unit qa-dragfollow,
  list recut/drag-eaacedfc.txt), New part A (unit qa-whole2). `dropturns-1.sh` there plays two versions in turns with the load written down.
- **SKETCH-DROP-LEVEL-MISSED-ON-ARM (P2 skasm):** 30 plays in turns on spark: 13 of 90 drops missed, the same in 0.4.125 and 0.4.126, always a Vertical, always the same five drops
  (`cand126/dropturns.py`). Left: the same plays with the new player once skasm-rest is on main.
- **New look on 673c1110, four differences looked into, none is New's fault, no tickets:** rigid-more s32 and nplock2 s59 are the same in Classic; bomrows4 s31: live's click lay outside
  its window; bracket-variables: Classic matches all 292 steps, in New the free line lands one pixel off, so the list sorted by value swaps until s127.
- **userflow6 s549-s561:** the player's fault, PLAYER-PART-STUDIO-STATE-HOLDS-THE-ASSEMBLY (P3 psui); hm1227-bom-mass s95 has the same pattern, not a miss of the app.
- **0.4.120's split and trimmed offset copies:** all 25 right in the published 0.4.126 (bin/offtrim.py, compat/offtrim126.txt); seen fixed in TICKETS.
- **The lead's order of 01-01 04:5x, in this order:**
  1. The test player's Cut list button in New: branch agent/qa-cutlist (worktree noshape-wt/qa-cutlist, crates/app/src/ui_script.rs, one unit test), on skasm's
     agent/skasm-rest. `/root/qa-scratch/cutlist/t.sh` runs the test without and with the fix, then clippy. skasm sends its new sha before it lands: rebase on that,
     land after it (e7f4f2606b, tests and clippy green 06:07). Then some Classic takes as well (tools are matched to buttons earlier than before), `bin/afterplayer.sh <sha8> 46x cut` (the 46 recordings in New, about an hour), and tick the ticket.
  2. Fold groups: done on b4f47ced59's code (before its last rebase, same patch): 0 of 30 folded, twice (0.4.125: 14 of 30); in the ticket, closed.
     Left: `bin/afterplayer.sh <sha8> 46x perp` once skasm-rest is on main (sk552 and hs442, three times each, New and Classic; f0818dd1 shows sk552's and
     cl100-qty's fault in New only, as known). skasm ticks that ticket from my results.
  3. Slot-end drags: done. 0 faults in 70 on main 673c1110, 0 in 90 on 0.4.125, 5 in 90 on f0818dd1 (the last with the fault); ticked by skasm (4b15eb6a42).
  4. Done: the "same miss in both" list is sorted, 11 new tickets for skasm and a note at SKETCH-POINT-PLUMB-WITH-CORNER (aab0ec8416).
- **After skasm-pair is on main:** count over the 261 double-clicks and 8 plays at (-32, 48).
- **design's part F:** New look whole-app check on the first green that holds dce96f44c1, light and dark; only what is wrong in New alone.
- **The crash runs of 0.4.126 are done (vibe2, 07:48:52 to 08:48:27, ~/keep/qa/crash59/hn1.log):** 10 of 10 runs clean (644 to 835 s), one cut at 542 s by the 3 GB stop and not
  counted; 0.4.124 beside it crashed 2 of 2 (751 and 848 s). Load 98 on average, over 100 in 89 of 247 readings. The other 9 are not needed: 0.4.124 crashed in 14 of 19 runs at a load
  of 60 or more, 3 of 5 at 80 or more, 8 of 8 in this same setup. Should it ever run again (the lead): two lanes, 10 GB free before each run, room for the land checks' own load,
  and tell the lead when the ticket is next.
- **skasm's recordings (Classic, this machine, one at a time by one.sh):**
  - Sketch, on main 5190c57c: `same/skrest-a`, `same/skrest-b` (bin/takes.sh, each ends TAKES-END), then hm1230-sk-ofsorder t1. So far ofsd3all t1 and userflow4 t1 match; slotgrab t1,
    slotgrabsep t1 and dimsigntyped t1 lose live's path at a value that stays shut on a double-click (not measured from there; again once skasm-pair is on main).
  - Tangent for standing pins (6db1f1e5d7), on green 0d53f01f: `bin/tan.sh` (28 recordings, same/tan/new; 0.4.125 in same/tan/0125 only for what differs; ends TAN-END). Send skasm the names of
    any that differ from live or are worse than 0.4.125, except half round pins and the end faces of a Revolve or a Sweep. hm1228-asm-tangent-half has no live recording: not measured.
- **New look 47 on f0818dd1 (cand126/look-f0818dd1.txt):** 46 of 47 played, nothing wrong in New alone. Six are the same in both looks and run on main and 0.4.125 (bin/both6.sh, same/both6-*),
  with hm1224-rare-level t1, which spark didn't play.
- **Thin pads in a pattern (lead's check):** 6 of 8 as live; PATTERN-HANGING-BOSS-COPIES-FILL-DOWN (P1 core).
- **The other 46 New-look differences on main 673c1110 (light): done, nothing wrong in New alone** (newseven/, told design, whose line 11 stays open until the whole-app check is done light
  and dark). `bin/newalone.py newseven/673c1110` lists what differs in New and not in Classic. Don't file, design has them fixed on branches: NEW-LOOK-SECTION-POPUP,
  -SEE-THROUGH-PART-EDGES, -SMALL-DIALOG-FAULTS, -REVISION-TEMPLATE-SWITCH-ROW, -ASM-HOVERED-FACE-OUTLINE-COVERED, TAB-MANAGER-S-OPENS-TOOLS-NEW-LOOK.
- **The 22:54 alert "roundf eaacedfc: spark build FAILED" was false.** It was the spark release build of eaacedfc81 itself: built at 22:48:01 (program sha256
  3c2d4adb679a); my follower copied only the last 25 lines of the build log and looked for the BUILT line there. Every spark result for eaacedfc in the
  0.4.126 verdict comes from that program; no line of the verdict rests on the alert.
- **Standing checks that proved nothing (gone through 12-31 and 01-01).** Each repair was seen catching a planted fault; tests in /root/qa-scratch/blind/t-*.sh.
  - Stopped: qa-tabwatch (last real number 12-07; tabret.py by hand per release), qa-index-daily (last row 12-08, no full suite since),
    qa-cut-0450/-1650 (could only say NO VERDICT: the script behind expects vibex9 and qa-bisect; verdicts are given by hand), qa-chainwatch (followed two
    ticket chains that had ended).
  - Repaired 12-31: round126 (ends with roundcheck126.py: short, empty or absent = ROUND NOT COMPLETE; early exits send an alert), bigalert (wakes for
    NOT MEASURED, NOT COMPLETE, NO-GO, verdicts), cut-auto (refuses a named commit), dblcmp.py ("COMPARED n of 70").
  - Repaired 01-01: roundf3 (asks spark for the BUILT line in the whole log and for the program; no answer = NOT MEASURED), dragfollow (20 silent answers, or
    its limit before the end = an alert), macinst and updfrom (waited for ever, silently, for a release that isn't published; now an alert after 3 h),
    play126u (a recording that isn't there ended like a played one; now it stops with NOT MEASURED).
  - Tested 01-01, already right: the end lines of whole2 (missing or double results), updfolder (one system missing or not updated), macinst (checksum,
    Gatekeeper, opening, commit, saved document).
- **Loop region:** live's 3906.4 mm2 is the outline of both round ends joined; ours left the overlap as a region of its own. That is
  SKETCH-SLOT-ENDS-OVERLAP, cured on main by b3a310b35c; to be seen there with the loop, U and saved-slot checks (slotgap/play.sh, chk.py).
- **70 takes whose double-click the player skipped** (dblskip/takes; it plays them since 9e568b7aba): unit `qa-dbllane` replays them on 0.4.124 and main
  in turns (stopped at 11 of 70 pairs); `python3 bin/dblcmp.py` compares both with live. An app before 9e568b7aba and one after don't compare on them otherwise.
- **After this:** the rest of New as default (table below; first the seven recordings design fixed, then the other 29); restart
  qa-hold124b when the load here is under 14; main's times once smooth surfaces are off (look, after a7a2feaf44).
- **Alerts:** bin/bigalert.sh in the background, one only, started again after each firing.
- **Classic after resizing:** declined by the user, not measured, by no other route.
- **One check at a time on this machine:** `bash bin/one.sh <command>`; no output means not measured. vibe2: private documents only inside my slot
  ticket, one at a time. spark: no private documents, release work first (the lead's ~/lead/order1231.txt).
- **The lead wants messages only for** a decision, a blocker, a finding that touches the release, or a finished table; progress goes here.
- **Never count:** drag16-asm-revolute, ea167-drag-rim, hm1227-asm-chgcfg-large, hm1226-pocket-corner, hm1227-ptvert4 s45 and s72;
  hm1229-asm-ballreorientc is played as qa-ballreorientc.
- One take: `bash bin/lane.sh <unit> <display> <out> <take>`; every difference: `python3 bin/fullcmp.py <ours dir> [0.4.124's dir]`.

## Before New becomes the default: the whole-app check (plan, 12-28 07:46; replaces 12-27's)
Starts when design's pieces, switch and even are on main and that green is built. New and Classic are the same build, so only the look differs. Scripts and lists:
/root/qa-scratch/newlook/whole. Hours marked * are worked out from 572 earlier plays; the trial (36 recordings, unit qa-wholetrial, trial-results.txt) replaces them.

**What counts as a difference**
1. *Behaviour.* The same recording gives another state in New than in Classic: what is picked or lit, a dialog's fields, values, texts and errors, the feature list, undo, messages, sizes, part places, or a step that
   can't be done. Counted when it comes twice in both looks. Not counted: a place on the screen, and what follows only from another size (another row under a resting pointer): each such case is read, never waved through by rule.
2. *Something missing.* A control, menu item, tooltip, key or state (hover, pressed, picked, disabled, error, in focus) that Classic shows and New doesn't.
3. *Something broken to look at, light and dark.* Cut or overlapping text or icons, anything outside its window, text or icons that can't be read, a dead gap, a click area that isn't where it is drawn.
4. *Slower* by 20 % and 0.1 s, in turns, by processor time.
5. *Classic changed*: any pixel against the last release that isn't explained.
Not a difference: colours, sizes, rounding, icons, shadows, spacing, the light in the 3D view (docs/DESIGN.md). A fault Classic has too is an ordinary ticket and doesn't hold New.

**Which recordings.** All 11,206 once would be about 330 hours* of app time per look. Read by script, they show 10,061 different things (dialog fields and their states, buttons, menu items, keys, messages, kinds of
picks per dialog); **2,326 recordings show every one of them, and every key pressed in each kind of tab** (cover.list; 37 hours*). They are ordered by new things per second: the first 1,204 show 80 % in a quarter of the time, so faults come early.
Each is played in New light against live's recording; a match is done, only the others are played in Classic too (whole.py; twice each before it counts).

| Part | What | Looks | Host, time |
|---|---|---|---|
| A. Behaviour | cover.list | New light; Classic where New is off live | vibe2 6 apps + spark 5 apps: about 5 h* side by side (vibe2 alone 9 h, spark alone 11 h), tickets of 35 min |
| B. Dark | the first 476 (80 % of what three or more recordings show) | New dark, as A | vibe2 or spark, 1 h* |
| C. Pictures | one picture of each of the 393 dialog titles and 56 panels, at the step that first shows it, plus the 168 Classic takes' screens; sheets read by eye, cut text and edges by script | New light, New dark | made during A and B; reading 3 h |
| D. Small window | newlook's 75 | New light, New dark, Classic; 1280x800 | vibe2, 25 min |
| E. Screens no recording opens | 5 of 627 menu items (Reject and Discard of a release, Mark all as read, Install command line tool, Connect to coding agents; gaps.py lists 24, but the other 19 are keys that recordings do press, or internal names), first start, update and recovery messages, company settings; design's 31 scenes nx32 count for theirs | New light, New dark, Classic | write the takes 1 h, vibe2 30 min |
| F. The switch | New, Classic and back with a part, an assembly, a drawing, an open dialog, an open menu; restart; an old settings file; a broken theme file; as the system | all | vibe2, 20 min |
| G. Classic unchanged | the 168 takes to the pixel against the last release (lookv4.sh) | Classic light, dark | vibe2, 3 h (6 parts of 30 min) |
| H. Speed | opening, orbit, hover, a dialog's first frame, 3 turns | New light, Classic | ymini2, 40 min, alone (design's audlook.sh counts if it covers these) |
| I. macOS and Windows | a part, an assembly, a drawing, Documents, Preferences, every title bar menu; install and update: who had Classic gets what the lead decides | New light, New dark | ymini 30 min, GitHub's Windows 30 min |

**Order:** A, F and D first (behaviour), B and G as slots allow, C while they run, E, then H and I. With vibe2 and spark both free: one night, about 8 hours of slots side by side; with vibe2 alone about 15.
A fault goes to its owner the same hour with the recording's name; after a fix its recordings, the ones that touch the same dialog (scan.json) and G run again.
**It passes when** nothing in 1 to 5 is left open at P0 to P2 and every recording is played or named "not measured". P3s are named in the verdict.
**Needed from the lead:** spark for that night; what an update does with people who have Classic.

**Where it stands (12-31 09:16)**

| Part | State |
|---|---|
| A. Behaviour | 674 of 2,293 played on spark (main e6575cd4b): 604 as live, 26 the same in both looks, 8 looks only, 36 differ. Design fixed seven (ver-merge-version, doc-copy-version, ver-open-version-tab-missing, ver-view-version-properties, ver-filter-reset, mass-properties-face-tab, asm-hover-hidden-instance-row) and finds no fault in the other 29: all 36 are replayed on today's main first, then the rest goes on |
| B. Dark | not started |
| C. Pictures | not started |
| D. Small window | not started |
| E. Screens no recording opens | not started |
| F. The switch | partly; design adds tests for "as the system" and a switch with a menu open, then all four cases once in the real app, light and dark |
| G. Classic unchanged | partly |
| H. Speed | hover and a dialog's first frame done; opening and orbit wait behind design's Mac run on ymini2 |
| I. macOS and Windows | not started |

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
- Messages: ids only from /root/lead-scratch/roster.md; mcp__motile__agent_status first; skip agents that are compacting
  (reports to the lead always go). Reports to the lead short. Never ask the user; decisions go to the lead.
- Speed: release builds only; a gap is >= 100 ms AND >= 2x on a user action; P0 regression >= 20 % and >= 100 ms on a
  qatime A/B (>= 5 runs, one host). The compat loop's timings are advisory.
- Private documents (hat8, hat15, hat15b, dock, AppleWatchDock) only as mode-700 copies on vibe2/local: never in live Onshape,
  never on the Mac, never in the repo. Never print the Onshape credentials. No AI attribution. On the Mac: CLI and `open` only,
  write only inside ~/noshape-host.

## Hosts (12-22)
- (12-29: vibex hosts are gone; ymini2 is the Mac, one slot by env.sh; spark builds with cargo outside the slot.)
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

