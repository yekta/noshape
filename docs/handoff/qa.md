# QA handoff (agent qa; current state only, updated 2027-01-02 14:57)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and edits code only for player fixes the lead orders. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa-docs (detached at origin/main):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## START HERE (2027-01-02 14:57 UTC)

- **RULE FOR EVERY VERDICT (lead 01-02, and 12-14 before that; I missed it for 27fc90e0b0): every saved document, public and private, opened by the candidate AND by the last release, compared by status, missing picks, bodies and places.** `dcheck.py` does NOT do this (it only tests the app's
  own fault list). Nothing may go from Ok to Error. Public: 261 saved + 943 changed sizes (skasm's `opensaved.py`, `o943b.py` in vibe2 ~/keep/skasm/bn), or `cure/patdocs.sh <label> <program>` with LIST=<file of paths> (patterns, mirrors, Derived: cure/pat.lst, 98). Private: `priv129/run.sh <label> <program>` (here only, folder 700).
  All by /root/keep/core/opencheck.py, whose answers of the older program are kept. Also `asm/plrun.sh <program>` (patterns, then a fillet, chamfer or shell; built by the last release, changed on the candidate).
- **Release 0.4.129, 16:57 UTC, commit 518740dbf5 (branch release/v0.4.129, CI run 53305047871). GO or HOLD by 16:30; if more time is needed, say so by 16:00.** Programs: `asm/g9` (CI's own Linux app, stripped), `asm/r9` (skasm's CLI), 0.4.128 `encl/noshape128`.
  Nothing worse than 0.4.128 so far: 98 saved documents with patterns (2 better), the 42 files, 39 private documents (38 same, 1 better), box 41 right (0.4.128: 18), hands.sh 257/0, undo10 40/40, killmid and killnow right, plrun 28/28 and da.py 7 shapes (same as 0.4.128, not by hand),
  tab round New 18/20 and Classic 18/20 (the two known misses each), three documents by hand with mates and dimensions.
  Intended: hunting-knife-7 and -8 Part 1 (solver, skasm), display_mesh_fillet (stub gone, by hand 261.44), cli-72L-died. Still to come: the goggles reference model (needs more than 4 GB in both versions; vibe2 ~/tmp/qa-gog, run.log), bool's comparison (mates, dimensions, names; infento's 257-face Part 19 and
  Part 17's 2 lost faces) and skasm's list of 261 + 943, both by 16:15. Then the install and update check on three systems after 16:57.
- **Memory (lead 01-02 14:21, after the second time it ran out): at most TWO programs of mine here, each with 4 GB and no swap:** `/root/qa-scratch/bin/lim.sh <command…>` (waits for a place, limits, prints the peak). The lead logs the five biggest programs to /tmp/lead/mem.log below 8 GB.
- **Found beside it:** DRW-DIMENSION-TAKES-ANOTHER-EDGE-WHEN-A-PATTERN-SHRINKS (psui, 3 Jan 16:57; `asm/dimj.py`; live asked EP4). In `drawing_get` a dangling dimension has `lost`, `attached` stays true. The bore round (core, 0.4.130): by hand 2.9306, 26.2005, 72.3394 mm3 at 1, 3, 5 mm (`asm/bus.py`, bus2.py; bushing2-0-joshua).
  `query_entities` stops at 200 faces without `limit`. Core's P3: two flat ledges at the vent's blunt corners (`priv129/dmi3.py`).
- **0.4.130 as well:** SKETCH-SLOT-ONE-BAD-PICK-MAKES-NONE (skasm, P1, cure written): take hm0101-sk-slotapart--t1 must match at s87.
- **Undo and kills (01-02):** `undo10.py` (74 chains) and `killmid.py`, `killnow.py` (140 kills) right. An open sketch or dialog is dropped on Quit without a question: QUIT-WITH-A-SKETCH-OPEN-LOSES-IT (design, 03 Jan; live asked OS1 to OS4; `gui/killapp.sh`, `gui/openedit.sh`, `oedump.py`).
- **Dissolve (look, 0.4.130):** right on look's build (dissol, dissol2, diswa, diswb, subx, lvl); again on green. Dissolve can't be undone in live either. After it look's MOVED-SUBASSEMBLY-LEAVES-ITS-PATTERN-AXIS-BEHIND: `patsub.py <program>` must be 0 BAD (7 today); live asked PO1 to PO3. look's import stack for 0.4.130 right too (samename, splitway; US1 asked).
- **Silent faults of 01-02, 11:40 to 12:00 (tickets at the top of TICKETS):** merging branches (`merge1.py` edits, `merge2.py` part data, `merge3.py` things both sides added: psui, P0), two programs at once (`two3.py`, psui), a Derived from another document
  (`linkder.py`, skasm), a renamed or moved document (`reff.py`, skasm), the Agent API and linked parts (`lsub.py`). Right: every way to copy, duplicate, paste, move or restore (`copies.py`, `copyall.py <program> <docs>`), updating to a newer version of a source (`upd.py`).
  Live is asked MP1 to MP6, DP1 to DP3, SP1 to SP3 (REQUESTS). psui's and skasm's fixes come for 03 Jan 16:57: merge2.py and merge3.py must be 0 BAD, reff.py no DIFF.
- **Notes of 0.4.129:** known problems ordered under three headings (lead); the rename line and the merge line are in.
- **Waiting for an answer:** design or live2: what a click beside an open list does in Onshape (ours flips the switch in New's Extrude and Classic's Configurations, as before; a ticket if live only closes the list).
- **0.4.130 (03 Jan 04:57), verdict by 04:00: `bash /root/qa-scratch/asm/family.sh <program> [core look psui skasm]`**, one run at a time, every agent runs its part before it queues, I run all once everything is on main. Rule: DECISIONS
  A-PART-IS-NEVER-SWAPPED-SILENTLY. Owners: core ids of parts one feature makes (also Sweep, Frame) and derived parts; look STEP Update… (assembly first, then parts, then derived of an import); psui drawings and contexts; skasm Group, patterned holes
  in sheet metal, edge lost. Expected to stay BAD there: "pieces of a divided face / edge" (core, the release after) and "one picked line deleted" (owner open). Mirror, then Flange, Hem or Corner break on skasm's holes build first (smo.py, pairs.py,
  hemt2.py): still red = a ticket of its own. Decals and face colours on a part that a Remove cut off (`looks.py`, `faces.py`, "plate cut in three"): judge on core's build. psui: moving an out-of-date drawing tab to another document, or a view to a newer version.
- **Older releases' files (done 01-02):** `oldmix.py <old program> <program>` (30 kinds of feature), `oldbox.py <old> <program> box|gear`, `olddrw.sh <version...>` with `cmpg.py`, `ctx.py make|look`; programs in asm/old (`old/get.sh <version...>`; the disk guard deletes
  programs dated over a week ago, so unpack with today's date). 0.4.92 to 0.4.120 right; 0.4.91 and before swap a cut part's pieces: OLD-FILE-CUT-PIECES-SWAP-ON-OPENING (core, after 0.4.130).
- **Ordinary features by hand: `bash /root/qa-scratch/asm/hands.sh <program>`** (30 s, for every release): Move face, Thicken, Shell, Draft, Chamfer, Fillet, Scale, Hole, patterns, Mirror, Booleans, Extrude, Sweep, Loft, Split, masses, Measure, 16 exports read back: 198 right, 0 BAD on 9d23e77f5e.
  Found beside it: `suboff.py`, `suboff2.py` (SUBTRACT-OFFSET-DROPPED, core: a plain pin inwards), `open2.py` (ribs, twisted thin sweeps, core); these three are in family.sh as KNOWN OPEN and stay BAD for 0.4.130.
- **Silent faults, where it was right:** regs.py (regions), holes.py, skref.py (sketches on model faces), spairs.py, sm1.py, exp.py, famundo.py. **Wrong, with tickets of 01-02 at the top of TICKETS:** topf.py/tope.py, many.py, lost1.py, hid.py, stale.py, vars2.py. Live is asked:
  REQUESTS C9 to C11, E, F, G1, I, J, K, L1 to L5. C9/C10: if live moves the parts without a tilt, ASM-MATED-COPY-DRAG-TURNS becomes P1 (psui); C11: if live moves the other part, P1 too. To judge against live: regs.py's three "(to judge)" lines.
- **Still running:** qa-drags (waitdrag.log, DRAGS-DONE, then rsync to rel127/dragold and `bin/drag3.py`; any worse than in 0.4.126 go to the lead at once), qa-p117 (same/p117.log, then the same on a5/7697412b/noshape, `bin/abcmp.py`; the 100 others
  count as not measured). Player repair is on main (dec2f2e3f4): replay hm1228-drw-tworefsb whole once psui's 079f39be60 and aecb1e5495 are in, remove worktree qa-scripts.
- **Waiting for a cure:** skasm's hook cure -> `cure/picks2.py <program>` (59 and 66, 30 and 45 in 0.4.127); core's drill tip -> `cone1.py drill,cbtip,cone,dent`; bool's patterns -> `dd.py`, c3.py, c4.py. cure/own/mv.py for 84955a5eac.
- **Later:** infento-1dc32b-1230 translated again by core: old and new side by side (Extrude 52 joined 162,695.979 mm3, 385 faces, 1,322 edges, Transform 15 Ok). ue470-split-front, -front-mid, -right (step 186).
  SKETCH-TEXT-OF-A-TEXT-VARIABLE-REFUSED waits for live's V1. Keep rel127/screws until bool is done. New look parts B to I: below.
- **Standing:** two local checks at most (`bash bin/one.sh <command>`), long jobs as units (`bin/unit.sh <name> <log> '<command>'`). The Classic resize run was declined by the user: not measured, by no other route.
  App runs by hand with a USER of their own. vibe2 ~/agents/qa-keep is a LINK to ~/keep/qa: never delete through it. No bool gate from main's tools/bool/gate.sh before dd3088588f is on main.
- **Never count:** drag16-asm-revolute, ea167-drag-rim, hm1227-asm-chgcfg-large, hm1226-pocket-corner, hm1227-ptvert4 s45 and s72, SKETCH-BEHINDDRAG-END t1 s149-153.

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

