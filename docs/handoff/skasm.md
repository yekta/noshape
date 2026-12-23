# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-23 01:09 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 2026-12-23 01:09 UTC (newest; where it differs from 23:04 below, this one holds)

On main: **the far text pick, 898a7e0df4** (in the 05:00 candidate). Nothing of mine is in the land queue; the rest waits for the two replays.

**To land, in this order, each on its own:**
1. **agent/skasm-next, tip bf18b2dfa2**, on main of ~23:10 (rebase first). Suites on the tip: UI 1,373 passed, scene + model-core + solver 1,122 passed, 0 failed.
2. **The fillet frame 8aab3904cc**, agent/skasm-frame, worktree skasm-uf3: only if its mate takes match.
3. **The rim drag 9349d18cd0**, agent/skasm-rim (on top of skasm-next, checked out in worktree skasm-nx): UI suite 1,373 passed, 0 failed; scene suite 636 passed;
   clippy clean. The new test wasn't run without the fix.
4. **A selection dragged by its Point on a slot's round end, 1039cafc09** (tip of agent/skasm-rim): hooksnap s649 still differed in tknx because the take drags a selection
   of 3 (two circles and the Point) and `place_slot_by_rim` took a lone Point only. Its new test and the lone Point's pass; the full solver, scene and UI suites and clippy
   have NOT run on it, and neither ticket has it: replay hm1219-hooksnap--t1 / --t2 on a build with it before it counts.
   Law (live2 rim-drag-1222.json, all 56 drags within 2e-5 mm): the drag starts at the third move; H = the rim's point nearest the pointer there;
   T = H + (pointer - press). Radius free: centre stays, r = |T - C|. Radius held: the centre goes straight to or from T until r off it.

**Two replays on spark, which one counts for what:**
- **tknx** (202 takes, started 00:28, log ~/tmp/skasm/tknx.log): app-next = 692c2bd71c + the frame fix. It counts for skasm-next's commits up to 2b881fb0e3 and for
  the frame (asm-import-step-slider-pin-on-r4-fillet-ok and the other mates' takes). It does NOT have the commits after 2b881fb0e3, the text fix or the rim drag:
  sp154c-tangent-arcs, sk35-*, hm1217-cpat-c, pg205-ellarc-other-way2, sketch-hover-over-c may differ in it and count from tktip only.
- **tktip** (101 takes, unit skasm-tktip, queued behind it, log ~/tmp/skasm/tktip.log): app-tip = bf18b2dfa2 + frame + text + rim. It counts for the newer commits
  (Min dist, Coincident width, pattern with its direction line, elliptical arc over its centre, tangent run 20 degrees), the text fix (tx161-*, sketch-hover-over-c)
  and the rim drag (sc183-*, circle and arc rims, sketch-drag-*). app-tip was built while tknx ran (00:30-00:32): rerun a tknx take of those minutes before it counts.
- tktip.txt got two more takes (103): hm1217-recttile2-r--t1, hm1219-boxhist-n0--t2.
- **tknx at 01:03: 18 match, 31 differ** (about a quarter through; other agents' builds ran beside it, load 35). Read, none a regression from skasm-next or the frame:
  - same on green: zreach preach / wake-nc, recttile2-r, drag16-sk-glyph-horizontal, te150d-perp-p1, sn152 s20, asm433-rev-drag-undo (same numbers) and -animate-play.
    asm433-rev-drag-spin has -drag-undo's numbers.
  - the recording or listed: snap590, tx178-rclick, sk36-offset-rect s41, boxhist-n0 t2 (live's takes disagree), hooksnap t1 s529, recttile2-t2, te150e-r2b, arc-ends-on-circle-rim.
  - hm1218-vperp2 s428: live's pointer is 8.1 px off the line, outside the 7.5 px reach; ours probably lands inside it by whole-pixel rounding (its dump not read). Listed.
  - fixed by later commits, count from tktip: sp154c, tx161-copy-paste and -follow. sk35 is in tktip too.
  - **to read**: sk546-drag-equal-circles-rim s44 (radius live 6.93, ours 4.09; perhaps the rim law, not in tktip), snapprio-k5 t1 s426, -k6 t1 s500,
    ev1214-probe-sketch-mirror-construction-line s86 (its green replay gave no result line).
  - **recttile2-r and sn152 were expected to match** with skasm-next's 22c899bb72 and the lit stack, and don't: find out why before saying they are fixed.

**Open rows, ours:**
- **zreach in the 1440 and 1280 windows, a real miss** (live alike at every zoom and window): preach-36 / -53 are PERPENDICULAR in live, VERTICAL in ours; wake-in-nc / -out-nc
  get one HORIZONTAL too many (L2's end level with L1's). The one full-size take replayed, fit-preach-36 t1, matches. Same walk, same pixels; only the place of the Origin inside its
  pixel differs (fit 836.0, 443.5; w1440 596.5, 354.0). The app's dump: line 1 is awake at the start click in fit, not in w1440. Cause not found. A scene test that walks
  both is in ~/tmp/skasm/dbg-preach.patch (uncommitted in skasm-mac, never land it); its run on ymini writes ~/tmp/skasm/dbgpre.log (waiting for the Mac at 01:09).
- **te150d-perp-p1 s20** (live PERPENDICULAR, ours VERTICAL): `lines_left` (sketch_mode.rs) measures CAME_FROM_MAX_DEG = 24 in the sketch plane. This view is tilted: 45
  degrees in the plane, 24.1 on screen. Measuring on screen needs a limit just over 24.1 (the live bracket is 22 to 26). Not coded or tried; p3 is alike, p2 and p4 (a hover elsewhere
  first) are VERTICAL. Live walks to the start in 2 moves, the first 10 px off the line, ours in 5, so the reach check in the same function may matter too.
- **drag16-sk-glyph-horizontal s10**: a drag from px (1361, 543) up 60 px: live selects nothing, ours 1 item. The press is about 20 px below the line in the iso view
  and no tile shows in ours; a guess: ours box-selects the line the drag crosses.
- **pg205-ipoly-q-side2 s30**: not the tile's margin. Live takes the construction circle 1.6 px off over the polygon's side under the pointer. Asked of live2 as CIRCLE-OVER-SIDE.
- **HINGE, hm1222-userflow5 s178** (P3): live's pointer turns the part to 89.72, ours gets to 90. live/skasm/hinge-limit-1222.json has the angle per move; the pointer on the
  part's plane, the nearest on screen and one fixed arm don't fit (2.5 degrees off at best): ~/tmp/skasm/hinge.py. Nothing turns in the first two moves.
- PTCIRCLE-LEVEL is answered (level with the Origin only, 0.068 mm off the circle), not acted on. POINT-TOOL-JUMP-SNAP (P3) stays.
- qa's sample-2 is read; sample-3 and the new rest have no .score yet (spark:~/agents/qa-parity).
- **live2**: only CIRCLE-OVER-SIDE, DRAGCLICK (e) to (i), hm1222-wakejump6, MIDSPAN, ARC-MID-SPLIT, DIM-INSIDE-LOOP are open.

- **Worktrees**: skasm-mac is on a detached test stack (5cca32a88d = tip + frame + text + rim, what app-tip is); plus the uncommitted debug test; its branch agent/skasm-text has landed and can go.
- **Scripts**: `bash ~/tmp/skasm/mt.sh <host> <log> "<cmds>"`; rimfit.py checks the rim law; loc.sh <display> <take> replays one take here on green.
- **To clean up after landing**: worktrees skasm-nx and skasm-uf3 with their copies on ymini, ymini2 and spark, branch agent/skasm-next-pre, spark's app-next, app-tip, tk-next.sh,
  tk-tip.sh, rp178sc, ~/tmp/skasm/s2, textfix*.patch.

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
