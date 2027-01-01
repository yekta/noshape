# QA handoff (agent qa; current state only, updated 2027-01-01 21:15)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and edits code only for player fixes the lead orders. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa-docs (detached at origin/main):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## START HERE (2027-01-01 21:15 UTC)

- **0.4.127: GO given for df1e8d9e's code; tagged 7697412bf7, release.yml run 53188414697, expected out about 23:30.** Verdict /root/qa-scratch/compat/verdict-0.4.127.md, short form
  go-0.4.127.txt beside it. 0.4.126's story: archive.
- **As soon as it is published, before anything else:** `gh workflow run qa-os.yml -R yekta/noshape -f update_from=0.4.126 -f restarts=2`, and the same with `update_from=0.4.125`
  (fresh install, in-app update with pictures, a waiting download over two restarts on macOS and Windows, a document opened on 0.4.126 in a fresh folder and again after the update).
  Test documents only. `bash /root/qa-scratch/rel127/pub.sh` says when it is out.
- **Cut 04:57 with 68b4cb8662 (cand/no-slit: 0.4.127's sketch solver and Extrude on main; cd18c118e3 is on hold). Report to the lead due 22:45**, private documents by about 03:00.
  Every opening check compares statuses AND each body's volume and position, in the first report; any difference from 0.4.127 is a finding. Solids that aren't closed are named.
  - Done: nine Infento files the same as 0.4.127; a pattern of an overhanging boss 7 of 8 as live (the eighth as known); pattern of 13 on 450 holes 3.1 -> 2.3 s (CLI, loaded machine);
    tabs moved together good (DOC-MOVE-TABS-BREAK-REFERENCES, by op).
  - Running (results in /root/qa-scratch/cure): this PC's 701 files (x86nos.log, XNOS-END), Spark's 943 (spark recut/noslit.log, NOSLIT-END), 30 private ones and goggles on vibe2
    (~/keep/qa/rel127/cure/priv-nos.log, PRIVNOS-END), the tilted pin (tilt-a.txt, tilt-b.txt), a press beside an open dialog (dlg/new, dlg/old, DLG-END).
  - May be added: look's solder joints and a faster STL export (meshes only): picture check and STL comparison on the new commit (`bin/stlclose.py cmp`).
- **Waiting for others:** core sends its cure's CLI: `cure/nine.py <label>=<program> [lanes]` under systemd-run 4G. skasm sends the sha of its solver fix: the 42 again (cure/new42.txt), against
  0.4.126 and 0.4.127. core translates infento-1dc32b-1230 again: then Sketch 28 and Extrude 52 (live: 162,695.979 mm3, 385 faces, 1,322 edges).
- **Tickets to file:** IMPELLER-LOFT-1-DIFFERS-X86-ARM (P1 core; draft cure/ticket-impeller.md, waits for Spark's cure/imp4-spark.txt), STL-EXPORT-SLOW-PART-NO-GAIN P3 -> P1 in the same commit.
  After the release one P2 for core: 32 of live's 78 bodies in infento-1dc32b differ, grouped by the first feature that differs (cure/livecmp.txt; live's bodies /root/core-scratch/inf/live.jsonl).
- **The test player stops when it is older than a recording needs, or skips a step (the lead's order):** d6c33e2c, queued to land. Then tell live2 (`python3 tools/ui-parity/scripts.py` after
  recording with a new script), psui (crates/part-studio-ui take_player_tests.rs passes over scripts silently) and the lead: 217 of 12,069 recordings stop with today's player
  (rel127/playerstops.json); earlier rounds played past them, known for sure 10 of df1e8d9e, 1 of 5b319c77, 1 of a5def4eb, 4 of eeacf2ae, 3 of f0818dd1. Before 1f3a983553 (12-31 09:44)
  every value double-click was passed over. cand126/uip126 is the OLD player; rel127/uip126s the right one.
- **After the release, in this order:** Spark's drag recordings (tick127.sh `num df1e8d9e` if any are left; count only a wrong result, a crash, lost data, or 20 % and 0.1 s in most turns);
  New look (`look df1e8d9e`); core's ue470-split-front, -front-mid, -right (step 186) for PATTERN-DIRECTION-FILLETED-EDGE; screws of 3.1 and 3.3 mm once bool is done (keep rel127/screws).
- **skasm's replays on an app from a1a4e72221 on:** `bin/fix.sh` (22 recordings, same/fix, FIX-END), then the rest of the 28 Tangent ones (`bin/tan.sh`, `bin/tanjudge.py`): t1 of
  hm1228-asm-tangent-{picks,raised,tilted,tilted2,walls,walls2,walls3} and hm0101 walls2. One message after the release. Open: ASM-TANGENT-HALF-ROUND. Match so far: mate-pin-side,
  -propagation, -open-escape, asm41-tangent, walls t2, walls3 t2, raised t2, tilted t2, tilted2 t2; main right where 0.4.125 was wrong: hm0101 ends, ends2, walls2 t2.
- **Sketch recordings on main 5190c57c:** left `bin/takes.sh 5190c57c 461 skrest-b hm1221-userflow4--t2 hm1228-sk-slotbreak5--t2`; slotgrab, slotgrabsep, dimsigntyped, the 261 double-clicks and
  8 plays at (-32, 48) after agent/skasm-pair. Draft P3 SKETCH-CONSTRUCTION-MODE-STAYS-ON-O: compat/rows-0101.md.
- **Cut list button in New (branch agent/qa-cutlist, worktree noshape-wt/qa-cutlist, e7f4f2606b):** waits for agent/skasm-rest's new sha: rebase, land, `bin/afterplayer.sh <sha8> 46x cut`, tick
  PLAYER-CUT-LIST-TOOL-TAKES-THE-STRIP-BUTTON-NEW-LOOK; then `... perp` (sk552, hs442 three times each).
- **design's part F:** whole-app check of New on a green holding dce96f44c1, light and dark; only what is wrong in New alone. Fixed on design's branches, don't file: NEW-LOOK-SECTION-POPUP,
  -SEE-THROUGH-PART-EDGES, -SMALL-DIALOG-FAULTS, -REVISION-TEMPLATE-SWITCH-ROW, -ASM-HOVERED-FACE-OUTLINE-COVERED, TAB-MANAGER-S-OPENS-TOOLS-NEW-LOOK.
- **My open tickets:** SWEEP-UNION-LOSES-A-PART-WIDE-PATH P2 core, SPLIT-FACE-HEX-OUTSIDE-THE-HEAD-HANGS P1 bool, DRW-NEW-VIEW-TAKES-THE-OLD-VERSION P2, SKETCH-VALUE-DOUBLE-CLICK-DOESNT-OPEN,
  DRW-STATE-WELD-NOT-LISTED, PLAYER-DRW-INSERT-BUTTON-UNNAMED, DRW-SHEETS-ROW-TOOLTIP-CHECKBOX, PLAYER-PART-STUDIO-STATE-HOLDS-THE-ASSEMBLY, WIN-CLOSED-DOCUMENT-FILE-STAYS-IN-USE, 11 sketch
  tickets (aab0ec8416).
- **Standing:** two local checks at most (`bash bin/one.sh <command>`; no output means not measured). Classic after resizing: declined by the user, not measured, by no other route.
  SLOT_FIRST on Spark only when the lead says so. Messages to the lead only for a decision, a blocker, a finding that touches the release, or a finished table.
  vibe2 ~/agents/qa-keep is a LINK to ~/keep/qa: never delete through it. Never start a bool gate from main's tools/bool/gate.sh before dd3088588f is on main.
- **Never count:** drag16-asm-revolute, ea167-drag-rim, hm1227-asm-chgcfg-large, hm1226-pocket-corner, hm1227-ptvert4 s45 and s72, SKETCH-BEHINDDRAG-END t1 s149-153;
  hm1229-asm-ballreorientc is played as qa-ballreorientc. Shut values are "not measured" (SKETCH-SLOT-CLOSED-WIDTH-VALUE-PLACE).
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

## Hosts (01-01)
- vibe2 (the user's own server, no swap; ~/bin/slot, land queue first): private documents, builds of qa-cand by rb.sh. Spark (the user's production machine; only ~/bin/slot, 5 apps): recordings,
  opening checks, no private documents. ymini/ymini2: CLI only, inside ~/noshape-host, one slot. All vibex hosts are gone.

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

