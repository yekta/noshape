# QA handoff (agent qa; current state only, updated 2026-12-30 08:37)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## START HERE (12-30 08:37 UTC)

- **0.4.123 (9b98649263) is out and checked.** /root/qa-scratch/compat/checks-0.4.122.md (newest lines last), verdict-0.4.123.md.
- **0.4.124 (cut 17:00 UTC): the list of changes, their checks and what is open is /root/qa-scratch/compat/verdict-0.4.124.md.** Known, no hold: USE-EDGE-MIDDLE-12PX-BELOW, UPDATE-ALL-NESTED-UNDO, SKETCH-OFFSET-FREE-SHARP-CHAIN, SKETCH-OFFSET-TRIMMED-FREE-END until core's fix.
- **The Shell stack:** 0.4.124 is cut with it only if bool's cures (e31bf1a77a) and the fix for the refusals they made slow are on main by 14:30 UTC; else from the newest green main with only c2c706c3c5 (and the cures) reverted, 9505bc590d stays in (DECISIONS 12-30).
  Times, spark, release builds, before the stack against cures (compat/relfive-r83cfd4*): cli-delete-crash as a whole 4.17 -> 5.10 s, +22 %, allowed up to 25 % in 0.4.124 only, measure once more on the final stack; c2-bottle-split, cli-suppress-stall, neg972 within limits; cli-draft-hang is part b.
  The fallback on main 07752dea83 (spark speed123/rfall0775): 190 documents, 125 Shells, 0 differences to r411669.
  **14:30 UTC:** `bash bin/bothways.sh <newest green> [cures' shas]` (start by 13:50) builds both on spark and runs all 190 documents on each (2 minutes each); then two lines to the lead: the green to release with the stack, and the same main without it. Reminder: unit qa-at1425. Named slow refusals: DECISIONS 12-30 08:15.
- **Running here** (one app each): qa-lane124 plays /root/qa-scratch/lane124.list top first, qa-lane124b every second one of it once qa-low124 has ended; results tmp-dblfix/lane124/results.txt. qa-low124: every dialog in a 560 px high window against 0.4.123, dlg123/ec1c-s1.judge (its start "curves" failed on the display: play it again). Design's 44 dialog recordings in New: done, no new miss.
- **The lead wants messages only for** a decision, a blocker, a finding that touches the release, or a finished table; progress goes here. Spark tickets: qa-sparkpids writes their numbers into /tmp/lead/qa-alerts.
- **When they land:** psui's Origin fix 72deacc3cc (both hm1223-userflow6 takes past s430, bin/orgpx.py path); look's smoother curved surfaces (picking, hovering, STL/OBJ volumes, time, memory); skasm's typed sizes; core's trimmed free end; design's smaller gap under the panels (8 px as at the top) and the reference planes' tint above the tabs.
- **Saved documents:** 190, f197 among them again (DECISIONS F197-IS-OUR-OWN); add Infento 1dc32b (Extrude 15 = 88,707.695 mm3) and /root/keep/qa/ringbore-1230. Volumes that change on purpose: /root/lead-scratch/relay/skasm-volumes-0.4.123.md, DECISIONS 564a5fe0c9.
- **New look:** 603 of 2,293 recordings, no unexplained fault that only New has. The rest on spark (unit qa-whole2; `touch newlook/whole/stop2` ends it).
- One take: `bash bin/lane.sh <unit> <display> <out> <take…>` (own unit, 9 GB); in one look: bin/one124.sh; `python3 bin/restdiff.py <ours json>` lists every later difference.
- **Never count:** drag16-asm-revolute, ea167-drag-rim, hm1227-asm-chgcfg-large, hm1226-pocket-corner, hm1227-ptvert4 s45 and s72. A closed slot path with sizes of its own never moves; without sizes it moves in live too.
- **Memory:** command-line checks here in a scope of 4 GB without swap, apps 9 GB; pause under 6 GB free. vibe2: 3 apps wide, a new ticket only with 8 GB free, stop under 35 GB free disk.
- Private documents: this machine and vibe2 only, mode 700, never edited in place.
- The alert waiter is bin/nextalert.sh in the background, started again after each firing.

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

