# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-22 23:45 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 2026-12-22 23:45 UTC (newest; where it differs from 23:04 below, this one holds)

Three things to land for 17:00, each on its own; nothing of mine is in the land queue.

1. **The text picked 70 px away: fixed, 57de14a19c**, branch agent/skasm-text, worktree **skasm-mac**, alone on main of ~23:25. Cause: over
   any line the GPU picked, a text's box line within `in_sketch_reach` won, and that returns true for every text line at any distance. Now the
   box line must be no farther than the picked line + 0.5 px. The new test fails without the fix (the whole text gets selected), passes
   with it; the 42 text tests pass. The full UI suite runs on ymini2: ~/tmp/skasm/uitxt.log (513 passed, 0 failed so far, clippy after it). When green:
   `git diff --stat origin/main...HEAD`, land.sh in the background from skasm-mac. Not replayed yet: on the first green with it, replay
   sketch-hover-over-c and the tx*/text* takes (tx161-horizontal-mixed above all, the take the old rule came from).
2. **agent/skasm-next, tip bf18b2dfa2**, worktree **skasm-nx** (skasm-mac holds the text fix), rebased on main of ~23:10, the frame fix dropped from it.
   - Up to 2b881fb0e3 (= the old tip 692c2bd71c rebased): UI suite 1,373 passed, scene + solver 956 passed, 0 failed. tknx replays this content (its
     app-next also holds the frame fix). The old tip is kept as branch agent/skasm-next-pre.
   - New on top, NOT in tknx: bd3af0f552 (Min dist before Max dist for arcs joined in a solved sketch, model-core measure.rs, sp154c-tangent-arcs s43; its
     test has not run), a9c7fb0c5b (Coincident on lines by the nearest plumb line's width, live2's 17 takes; a linear pattern goes with its deleted direction
     line, hm1217-cpat-c s49; an elliptical arc over its centre goes counter-clockwise, pg205-ellarc-other-way2 s21; a tangent arc's first run ends at a 20
     degree turn, sk35 s23), bf18b2dfa2 (the ellipse arc again: places within 1 px of the centre are skipped).
   - The scene suite at a9c7fb0c5b: one failure, the new test an_elliptical_arc_walked_over_its_centre_goes_counter_clockwise. bf18b2dfa2 is meant to fix it; its
     run is ~/tmp/skasm/arc1.log (ymini, arc tests + clippy), not read. Then: full scene suite, noshape-model-core's tests, UI suite on the tip.
   - Either land up to 2b881fb0e3 once tknx is read and the four new ones after, or replay the new ones' takes first. sk35's cause is reasoned from the
     dump (a start half a pixel off turns 26 degrees, under the old 30), not shown by a replay; the new half-pixel test wasn't run against the old limit.
3. **The fillet frame: 8aab3904cc** (was 6ee955396a), agent/skasm-frame, worktree skasm-uf3, rebased, not queued: waits for the mate takes in tknx.

- **tknx** (171 takes, log ~/tmp/skasm/tknx.log): still waiting on spark at 23:45, next after qa's rest-2. A background watcher waits for DONE; it may be lost.
- **qa's sample-2: all sketch misses read**, posted in the relay. Open and ours: pg205-ipoly-q-side2 s30 (the click falls in a constraint tile's 3 px margin,
  live takes the circle). rev591-spline-down s77 is a click's place (psui's UIP-CLICK-PIXEL-TOL); sketch-line-menu-planes-section s41 looks like an older live dialog (both
  versions occur for the same action, dates not proven).
- **live2**: COINCIDENT-N-LINES-3 closed (coded above). HINGE-LIMIT-STEPS (c): asm433 goes to exactly 90 at the first move past the maximum, in 15 and 40
  moves; userflow5's hinge is recording. RIM-DRAG-PATH half read ((c): a 4 px move and then a 40 px jump starts no drag). DRAGCLICK (a) to (d): the first click
  after a drag keeps the selection, the second clears it; (e) to (i) being redrawn.
- **Scripts**: ~/tmp/skasm/mt.sh isn't executable: `bash ~/tmp/skasm/mt.sh <host> <log> "<cmds>"`. `cmp.py <take> <step> [back]` compares ours (~/tmp/skasm/s2/) with live.
- **To clean up after landing**: worktrees skasm-nx and skasm-uf3 with their copies on ymini and spark, branch agent/skasm-next-pre, ~/tmp/skasm/s2, textfix*.patch.

### STATE 2026-12-22 23:04 UTC

- **ON MAIN**: a04b011a12 (lit stack), 764ab42bb4 (hinge), 0bbdc72ae2 (a point beside a constraint's second tile; in green ce23b55d47, ea167-delete and pg191-ellarc-delete match).
- **agent/skasm-next, tip 692c2bd71c, clean, NOT QUEUED, for 17:00** (worktree skasm-mac; still on top of 609cad5d38, on main as 0bbdc72ae2: a rebase drops it). The 11 commits of
  595bfe576f (hooksnap s629, sk547 s14, Equal on circles, parx, Coincident on lines, aligned rectangle, Mirror box drag, pasted text, clippy, the frame fix) and, new:
  - **4efbf8bb15 SLOT-RIM-DRAG, coded** (`place_slot_by_rim`, solver.rs): a Point dragged on a level, sized slot's round end places the whole slot (x alone where it reaches, else
    least change with y 7 times x), then the solve confirms it on a copy. The three slotrim2 cases and hooksnap s649's numbers are its test. An upright or slanted slot keeps the old drag.
  - 22c899bb72 an upright line's tile beside the walk onto it (hm1217-recttile2-r s45); e6c743a64a the replay opens the Slot / Offset group under either name (10 takes);
    692c2bd71c a test only (sk35: passes with and without the stack's changes tried, so it doesn't explain the take, which still differs on green cb76678f66).
  Tests: at 4efbf8bb15 solver 66 + 257, scene 623 + 10, clippy clean on both, UI 1,372 passed, 0 failed. After it only the 47 tile tests, app clippy and the sk35 test ran: rerun
  the scene and UI suites on the tip before queueing. Drop d55262396a from the stack if the frame lands first.
- **The fillet frame, 6ee955396a** (worktree skasm-uf3, branch agent/skasm-frame), alone, NOT QUEUED: queue it when the mate takes in tknx match.
- **REPLAY tknx** (unit skasm-tknx, third in spark's queue at 23:00, not started): 171 takes now. Its app-next was replaced at 22:59 by a build of 692c2bd71c plus one debug field
  (`linesDBG` in the UI-DUMP; not committed). Added: snapprio k5 / k6, zreach wake-nc and preach, and qa's sample-2 sketch misses (sk35, te150d-perp-p1, vperp2, drag16-sk-glyph-horizontal,
  recttile2-r / -t2 and others). `hv` in it is my own variant of sketch-hover-over-c, always "differs": read its linesDBG only. Log ~/tmp/skasm/tknx.log, results spark:tmp/skasm/tknx.
- **OPEN, a real bug: a text picked 70 px away from itself** (sketch-hover-over-c s33: two texts "HH", iso view; the click at (10,48), 1.4 px from the rectangle's top line, picks entity 26,
  a box line of the second text; live picks the line). Next: read `linesDBG` of step 33 in spark:tmp/skasm/tknx/hv.json.stderr, or ~/tmp/skasm/dbgtext.log (the same sketch built in a test).
- **qa's sample-2** (app of 14:07): my reading of its sketch misses is in the relay (23:0x). Open there: recttile2-t2 s74 (row after a jump, no rule known).
- **HINGE, hm1222-userflow5 s178**: ours 90, live 89.7217, both takes. Open, P3.
- **SETTLED: `moves` in a recording counts the recorder's calls**, not pointer moves (live2-scratch/uip/run.mjs:9).
- **WAITING FOR live2**: HINGE-LIMIT-STEPS, COINCIDENT-N-LINES-3, RIM-DRAG-PATH (new, P2: a fillet's or slot's arc pulled without a Point; the centre after each move).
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
