# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-22 22:12 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 2026-12-22 22:12 UTC (newest)

- **ON MAIN**: a04b011a12 (lit stack), 764ab42bb4 (hinge). Lead and qa told.
- **IN THE LAND QUEUE, FOR 05:00: 609cad5d** (branch agent/skasm-arcend; checking since 21:45, the lead holds the candidate for it until 23:15): a point in the 5 px round a
  constraint's SECOND tile is picked again (ea167-delete s28, pg191-ellarc-delete s32). Broken in v0.4.105 by 9f13c43e8b. When it lands: main sha to the lead AND qa, then replay
  both takes on the first green with it, here: copy /root/green/noshape to ~/tmp/skasm/rel/vgreen/, `bash ~/tmp/skasm/rel/green.sh green 5971 <take>` (one app at a time, about 1 min each).
- **agent/skasm-next, tip 595bfe576f, NOT QUEUED, for 17:00** (worktree skasm-mac, on top of 609cad5d), 11 commits: hooksnap s629; sk547 s14; Equal on two circles; parx s160;
  Coincident on lines with plumb starts, and cases (e), (g2) (the line NEAREST line 1 joins first; free: the plumb line turns both); aligned rectangle's corner; Mirror box drag; a pasted
  text (Construction lit, kept through one empty click); and **d55262396a = 6ee955396a, the fillet frame** (X is world Y on an axis along x, live2 mate-turn-tie-1222).
  The lead wants the frame fix queued APART: it is alone on main in worktree skasm-uf3, branch agent/skasm-frame. Queue it once the mate takes match.
  Tests on the stack: assembly 187, ops 115, connectors 15, scene 623 + 10, solver 66 + 256, clippy clean. UI (par-test on ymini, ~/tmp/skasm/all-ui.log): 6 of 8 parts at 22:12,
  1,028 passed, 0 failed; it ran before 595bfe576f, which touches only noshape-scene.
- **REPLAY tknx** (unit skasm-tknx, waiting in spark's slot since 20:03): 147 takes, among them every fillet / spline / cylinder mate take, 30 other mates, ex135, rp133 (old P2 rows).
  The app is building on spark (~/tmp/skasm/sbm-next2.log); a background watcher then renames app-next2 to app-next and tknx-all.txt to tknx.txt IF tknx hasn't started. Check that it
  did (`ssh spark 'wc -l tmp/skasm/tknx.txt'` = 147), else do it by hand. Results: spark:tmp/skasm/tknx. Then land skasm-next and the frame fix, one after the other.
- **HINGE, hm1222-userflow5 s178: still differs.** On green 49b175a2 ours holds exactly 90 deg, live 89.7217 in both takes; asm433-rev-limits reads exactly 90. No pointer place gives
  89.7217 (a recorded drag is 15 moves, 60 ms apart). Asked live2: HINGE-LIMIT-STEPS. qa told: open, P3, no regression.
- **SETTLED: `moves` in a recording counts the recorder's calls**, not pointer moves; each call walks in steps of 10 px or less, as our replay (live2-scratch/uip/run.mjs:9).
- **TO CODE: SLOT-RIM-DRAG (hooksnap s649), answered by live2** (REQUESTS.md under that name, live/skasm/slot-rim-1222.json): Newton on |centre - Point| - r from the old centre, least
  change with y costing 7 times x: (14.4410, 19.4468) for s648. Exception (e): where x alone can do it, y stays. Only for a level slot: the 7 isn't explained, ask for a take before
  using it on an upright or slanted one.
- **WAITING FOR live2**: HINGE-LIMIT-STEPS, COINCIDENT-N-LINES-3 (could refute the nearest-line reading).
- **tk9's 26 differences, what is left** (~/tmp/skasm/tk9.log; `tk/` also holds logs of an older app: check their times):
  - in the replay: sn152 s20 and ev1213-...-1p5-outside-circle-rim s17 (first move after `l`: should be fixed by the lit stack), dt157, mirror-box, tx161, parx, sk546, sk547.
  - takes to redo or leave: tx186-new-italic, tx187-style-memory (Bold / Italic carried over in live's account), tx186-edit-bold (menu row older than hm1217), ev1211 / ev1212 "Delete 2
    sketch entities" (P3, text seen from below).
  - not fitted: ea167-drag-rim s30, pg164-ell-drag-rim s27 (live scales the ellipse 1.6564, ours 1.6502; no simple reading gives live's), sc183-fillet-drag-arc s37, om190-offset-ellipse.
  - not read: tr171-default-jsdrag-empty s28, text23-off-face s27 (a region reads FACE in live), hm1220-zreach t2 / t1, hm1218-snapprio-k5 s427, -k6 s501.
- LISTED, not fitted: ev1213-sketch-chain-slanted-then-perpendicular-exact s10; session-sketch-heavy s61; psui's session-sketch-2 s139; snapprio-k4 t1 s649.
- THEN: one docs commit closes the tickets whose takes match (qa's rows first: SK-CONSTRAINT-WHICH-MOVES P1, SK-INFER-SAMPLE-1222, SK-CIRCLE-TANGENT-TO-EXTENSION, SPLINE-HANDLE-SAMPLE).
- HOSTS: rb.sh's default for skasm* is ymini2; when another build holds it, `NOSHAPE_RB_HOST=ymini tools/tiers/land.sh` (the precheck took 96 s there, 5 min of waiting on ymini2).
- CLEANUP: ~/tmp/skasm/rel (1 app) after the two takes; worktree skasm-uf3 and its copies after the frame fix lands; on spark
  app-next and tk-next.sh after tknx.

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
