# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-22 18:55 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 2026-12-22 18:55 UTC (newest; the block below is 17:05, where they differ this one holds)
- ON MAIN: 644abf6a01 (the PARALLEL walk rule and the four fixes with it; sha sent to the lead and qa).
- IN THE LAND QUEUE: 554cc764 (worktree skasm-uf3, branch agent/skasm-hinge, one commit a662869b47): THE HINGE. A drag past a mate's limit that stops up to 1 deg
  / 0.2 mm inside it is solved again with the mate held at the limit (`at_limit` in assembly/eval.rs, through `hold_values`), kept unless the dragged point ends
  farther from the pointer. Exactly the limit now; without it up to 0.0075 deg short in the test. assembly 187, assembly-ui 300 passed. hm1222-userflow5 s178
  itself isn't replayed yet; qa counts those steps as ours being right (relay 17:09).
- FOR THE 05:00 RELEASE, NOT QUEUED YET: **agent/skasm-lit** (worktree skasm-mac, rebased on main, 8 commits). land.sh's precheck refused it at 18:5x (clippy
  type_complexity on two test tables, only there); the last commit names the two types. Its clippy and scene run is ~/tmp/skasm/s9.log (ymini2). Clean: run
  `tools/tiers/land.sh` from skasm-mac in the background (log ~/tmp/skasm/land-lit.log), on main by about 01:00, then its sha to the lead AND qa. It holds:
  - the lit rule (three commits) and steep6's 12 cases;
  - qa's P1 SK-CONSTRAINT-WHICH-MOVES: Equal keeps the circle drawn first unless only its centre is held; Midpoint slides a plumb or level end; Coincident on 3+
    lines keeps the first drawn's heading. And SK-CIRCLE-TANGENT-TO-EXTENSION; a constraint isn't added again picked the other way round;
  - the seven waking takes' fixes (next line).
  - Passed before the type change: UI 483 + 879, scene 614 + 10, solver 254 + 66.
- THE SEVEN WAKING TAKES (ev1213-sketch-second-line-*), settled: one ticket, both apps. All seven differ on 644abf6a01, all seven match on the stack, so the lit
  rule wasn't the cause. Three causes, fixed in the stack's "Line's first move after l" commit, test `a_second_line_after_l_on_the_first_ones_end_takes_what_live_takes`:
  - the tool's first move woke a point through the wider pick square, which live knows one move late (5 px right, 8 px above line 1's end: not woken);
  - a rest on the point's own line, or where the pointer already was at `l`, woke the point under the pointer at `l`; only a rest on other geometry does;
  - a direction crossed an alignment up to 22 px off; now only within a point's reach (the square and a midpoint's plumb 8.8 px off: PERPENDICULAR only). That
    limit rests on this one take, the lines' own crossing limit (combo, 7.5 px) and no failing test.
- REPLAYS on spark: tk3 was STOPPED at 18:31 (old app; hooksnap t2 s629 differs there, 8482f3e686 fixes it and qa replays it; snapprio-k2 matches; snapprio-k4 s649: live
  COINCIDENT, ours MIDPOINT, not read yet). The rest of it is merged into tk9: 109 takes, app ~/tmp/skasm/app-stack on spark (the lit stack before the rebase), second in the
  slot's queue at 18:53, log ~/tmp/skasm/tk9.log. First come qa's five SK-INFER-SAMPLE-1222 takes, hm1218-parx, then the four that show the P1 / tangent / double constraint
  fixes; hm1219-splhandle--t1 is last. Taken out: the one take qa's sample already has matching. `diffs.sh 9` lists the differences, `ev2.py <take> <from> <to>` compares.
  - sn152-near-horizontal s20 (VERTICAL with line 1's end, under the pointer at `l`) looks like the first of the three causes. sk547-line-rubber-hover-mid s14 is open: live
    PERPENDICULAR to an edge of the block, ours HORIZONTAL.
- ASKED OF live2 (relay 17:43): EQUAL-CIRCLE-KEEP (drawn first or left?), COINCIDENT-N-LINES (the free ends slide back 1.5641 mm: not coded, that take still fails).
- LISTED, not fitted: ev1213-sketch-chain-slanted-then-perpendicular-exact s10; session-sketch-heavy s61; psui's session-sketch-2 s139. Not read yet: the hm1220-zreach takes past
  the start's tooltip (four match only 31 of 46 states), ev1215-probe-offset-click-space-c-polygon-circle-plain--t1 s39 ("caret:Slot is not shown").
- AFTER tk9: one docs commit closes the tickets that match (qa's rows first), then the biggest cause left.
- CLEANUP: worktree skasm-uf3 and its copies on spark once 554cc764 lands; on spark ~/tmp/skasm/app-base now (the seven are done), app-stack after tk9.

### STATE 2026-12-22 17:05 UTC
- Print less per command: cap every listing with head; no code ranges over 60 lines; never print a spline's `curve` or whole states. Context cap 200k.
- ON MAIN: everything to 3c48c01ad9 (the spline handle and arm drags).
- IN THE LAND QUEUE since 16:08: c879338eb4 (5 commits, branch agent/skasm-walkjump2): the walk rule and PARALLEL's reach, a handle picked at its tip, a drawing
  tool started with Construction lit, a click in space places no offset of a polygon. UI 483 + 878, scene 606, solver 254 + 66 passed. If it fails, that comes
  first. When it lands: its sha to the lead AND qa, for the 05:00 cut.
- NEXT TO LAND, on top of it: worktree skasm-mac, branch agent/skasm-lit, 4 commits. LAND IT when c879338e has landed (requeueing from skasm-mac before that
  folds and restarts it); UI halves on ae2178740a: ~/tmp/skasm/wq-1.log and wq-2.log.
  - a30a11c185: THE LIT RULE (`lit_line`, `lit_from`). A pointer move wakes a line when it lands within 7.5 px of it (from the middle of the pointer's pixel)
    with neither its ends nor its midpoint in the 7.5 px square round that (its middle 0.55 px right, 0.45 px down). It replaces the walk rule, its 58 px box and
    60 deg and the 45 px short line. Fits all 102 recorded places and all 833 two-line live takes (~/tmp/skasm/litall.py, litn1.py).
  - c7c1fb7608: the same rule for another shown sketch's line (hm1218-parx s160: SKETCH-PARALLEL-OTHER-SKETCH-WAKE).
  - ae2178740a: a start on a line's midpoint wakes it too (the snap matrix's two perpendicular rows).
  - the commit after it: live2's hm1222-steep6 as test cases, 12 of 12. live2 gives the ends as drawn, half a pixel off the clicked pixels: in those the midpoint
    is 1155, and 8 px before it is dead, 8 px past it wakes. PARALLEL-STEEP is closed.
- REPLAYS on spark: tk1 done, 40 takes match; hm1218-parx (the rule above) and hm1219-unwake2-chain2 / -chain3 t1 + t2 differ (ours adds HORIZONTAL to an
  unrelated line's end 7 px off the start's level: which point stays awake; one setup, listed, not fitted). tk2, tk3 and tk9 wait in the slot (units skasm-tk<n>, logs
  ~/tmp/skasm/tk<n>.log); their app is ae2178740a (worktree skasm-uf3). tk9 is short: hm1218-parx, and the old waking tickets EV1213-SKETCH-HOVER-WOKEN-START,
  EV1214-SKETCH-PARALLEL-5DEG-OFF-WAKES and EV1212-DIMENSION-SECOND-CLICK. tk2 starts with sd385-glyph-parallel, the
  offset takes and the two long sketch sessions.
  - Dropped for now: 85 more waking takes (~/tmp/skasm/w8.txt) and the 165 old skasm takes.
  - tk0 read: splhandle t1 266/266 and 8 below-profile takes match; hooksnap t1 only s529 (live varies). ev1214-session-sketch-2 (s101, s115 coded, s129 the WIP),
    ev1214-session-sketch-heavy and -heavy-mirror-after-trim (s53 coded; s61: Horizontal on a slanted construction line moves the rest 2.08 mm along x in live,
    not in ours: one session, no rule).
  - THEN one docs commit closes the tickets that match (also SKETCH-SPLINE-INSERT-POINT-CONSTRAINTS, SPLINE-ARM-DRAG-RESHAPE, EXPLODE-TRIAD-DRAG,
    SKETCH-TEXT-STYLE-MEMORY, TAKES-CENTER-ARC), and the biggest cause left is next. Replay hm1222-sd385-glyph-parallel t1 / t2 too when on main.
- If ops `e2e::urdf_export_joints_from_mates...` fails a land again: `off_list` (crates/ops/src/registry.rs) hides the export's own error, as URDF isn't in
  export_parts' `format` list. Tell the lead / dx.
- POOL (spark, the code of green 21e0728b44), takes matching / steps:
  - USER-FLOW-4 t1 and t2: 534 of 534, every step (so every look step counts).
  - hooksnap t1 648/668: s529 (live ignored a Ctrl+Z, one take: leave it), s629, s649. t2 650/668: s629, s649 (arc radius: CHAIN-DRAG).
  - all match: boxclick t1, k1, snapk2-a / -b, sktools3 cparc / use / intersect, unwake plain / shift (t1), both sketch-spline-insert-points takes.
  - k3 183/184 (s466) and k3d 116/117 (s104): live varies. extend2 t1 137/157: s130, live varies.
  - sktools2-split t1 / t2 152/171: s152 (ARC-MID-SPLIT). splhandle t1 / t2 148/266: s126, the handle drag with a selection, no rule.
  - ev1214-probe-below-profile-hover 49/122: s47, commit 2 above. ev1214-session-sketch-2 104/169: s101, a spline arm drag with a selection.
  - hm1218-snapprio--t2 s1822 is replay timing: 3 of 3 short runs match.
- CAUSES LEFT PER TAKE: sktools2-split t1 / t2 s152: ARC-MID-SPLIT. hooksnap s629, s649, coded, to confirm by tk3; splhandle s126 confirmed. hooksnap t1 s529, k3 s466, k3d s104, extend2 s130: live varies, leave them.
- NEXT (lead): the biggest cause from the replays; the sketch takes of qa's 1,160-take sample as qa posts them (after each part); then the open sketch rows in
  TICKETS.md, P0 and P1 first.
- Asked of live2, open: hm1222-wakejump6 (which near earlier line stops WAKE-JUMP), PTCIRCLE-LEVEL, DRAGCLICK (a)-(e), (g), MIDSPAN,
  ARC-MID-SPLIT, DIM-INSIDE-LOOP.
- LISTED, not fitted (lead: list, don't fit): WAKE-JUMP's sd385-glyph-parallel; splhandle s125, s171, s197, s223, s249; ptcdist 0-circle-4 / -5; four fillet runs where live slides one more line (none/h BL,
  w TR, w BR); circular pattern of a slot (not measured); PTCIRC 190, 280, 290, 330, 340, 350; hm1218-wake3 and the older rows in the archive.
- qa's DRW-INSERTED-VIEW-SELECTION-KIND: EDGE in 10 takes, VIEW only in drw-insert-view-top-1to1; live2 retake asked through qa. Still VIEW = a real
  rule, code it (drawing_ui_state.rs, commit 4b745c8ad0).
- Don't loosen a test's tolerance without a live capture. In tests use live's own pixels (pointer = pixel + (0.5, -0.5)).
- /featurescript is blocked for our account until about 12-22 21:10 UTC: don't call it.
- spark: only the `noshape` login, one heavy job, never work around its guard (DECISIONS). Replay build tree there: ~/agents/skasm-uf3.
- CLEANUP when the replays are done: local worktree skasm-uf3, ~/tmp/skasm/all-0252, rp174, rp178sc, u4, mini; spark ~/agents/skasm-uf3 and
  ~/tmp/skasm. Keep skasm-mac's copies on the hosts while that worktree is in use.

## How to run
- Crate tests: from worktree skasm-mac, `touch -c` the changed files, then `bash ~/tmp/skasm/mt.sh <ymini | ymini2 | ""> <log> '<cargo commands>'`
  (rb.sh; "" lets it pick the host). Never edit skasm-mac while a run is syncing.
- Replays: spark, `tk.sh <list>` in its ~/tmp/skasm through ~/bin/slot; build with sb.sh from worktree skasm-uf3. Waiting: `waittk.sh <n>`.
- Reading results (~/tmp/skasm): stepdiffs2.py, st.py <take> <a> <b>, newdiff.py <take> <from> <to>, pd.sh <take>, trials.py, splh.py.
- Older notes: docs/handoff/archive/skasm.md.
