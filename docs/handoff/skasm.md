# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-22 20:38 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 2026-12-22 20:53 UTC (newest; the 20:38 block below still holds where this one says nothing)
- f2d8545c (lit stack) has passed the queue's tests and is at T0 (lead, 20:5x); 554cc764 (hinge at exactly its limit, 90 deg: lead's relay 17:09) is stacked with it. Landed:
  send f2d8545c's main sha to the lead AND qa; tell qa the hinge is in and replay hm1222-userflow5 s178.
- **ORDER AFTER THE COMPACTION (lead):** 1. the skasm-next replay (tknx, still waiting in spark's slot); 2. the hinge at exactly 90 deg (554cc764: confirm on the take, fix
  what's left); 3. ASM-SLIDER-FILLET-ORIENTATION-BACK (relay 19:50; live2's MATE-TURN-TIE-AXIS: (a), (b), (d) recorded, the answer follows in REQUESTS.md).
- **agent/skasm-next is now at 855bd31644, NOT QUEUED** (worktree skasm-mac), three commits on top of the four below. app-next and tknx don't have these three:
  - 7fb40416c6 Coincident on lines with starts plumb over the Origin: every free end slides back by the nearest start's foot (live2 coinlines-b, -c, -d2, -f; -a as before; all
    to 0.001 mm). -e (line 3's direction wins) NOT coded: one more take asked, COINCIDENT-N-LINES-2. Coincident tests 25 passed on it.
  - 9c8ebd4edf an aligned rectangle's corner dragged beside the one on the Origin (dt157-aligned-rect-drag s26). Solver 66 + 256 passed.
  - 855bd31644 a box drag under Mirror leaves the mirror line selected (sketch-mirror-box-select s26). Mirror tests 17 passed.
  - UNCOMMITTED there: sketch_glyph_feel_tests.rs `an_elliptical_arcs_plumb_end_is_picked_with_show_constraints_on` (ea167-delete s28, pg191-ellarc-delete s32: live picks the
    arc's end, ours nothing; it matched on 12-12, so a regression; cause not found, the 12-19 tile change a93f4c162a is only a suspect). No result yet; two runs were compiling at
    20:53: ~/tmp/skasm/ea-1.log (ymini2), ea-2.log (spark). Red: its message holds the pick dump. Green: the test doesn't reproduce it, replay with NOSHAPE_UIP_DUMP.
  - BEFORE LANDING, on the tip: whole scene suite, clippy, both UI halves (first half passed, 483, only on a tree older than 09966be40f), a new app-next and the takes.
- tk9's differences, read further: ev1213-sketch-drag-line-end-1p5-outside-circle-rim s17: ours wakes the circle just drawn on the walk to the next line's start (7 px off the
  rim at the first step) and adds TANGENT. The recording says `moves: 2`, our replay walks 62 px in 7 moves; not settled whether `moves` counts all of live's: ask live2 or
  read the recorder before touching the rule. Not fitted, one take each: ea167-drag-rim (radii grow unevenly), pg164-ell-drag-rim (0.1 mm), sc183-fillet-drag-arc.
  sn152-near-horizontal s20: ours adds VERTICAL with line 1's end; not read further. snapprio-k5, -k6: the scenarios aren't in skasm-mac's tests/ui-parity.
- Asked of live2: SLOT-RIM-DRAG (added again 20:42, the first copy was lost from REQUESTS.md) and COINCIDENT-N-LINES-2.

### STATE 2026-12-22 20:38 UTC (older)
- ON MAIN: 644abf6a01.
- IN THE LAND QUEUE (in its tests since 20:16, stacked with CORE-VOL): **554cc764**, the hinge exactly at its limit (worktree skasm-uf3, agent/skasm-hinge); landed: tell qa
  (relay 17:09), replay hm1222-userflow5 s178. **f2d8545c**, the lit stack for 05:00 (worktree skasm-mac, branch agent/skasm-lit, 9 commits; it replaced 83122a38): the lit
  rule, the seven waking takes, Midpoint, Coincident on 3+ lines, tangent to an extension, no double constraint. Equal on two circles is main's old rule there, on
  purpose. Landed: its sha to the lead AND qa. Failed: fix it on agent/skasm-lit (skasm-mac now has agent/skasm-next checked out).
- **NEXT STACK: agent/skasm-next** (worktree skasm-mac, on top of f2d8545c, tip 40971fdede, clean, NOT QUEUED), four commits:
  - e638462613 hooksnap s629: the upright's rule (`lives_tangent_arc_drag`) also for a point dragged along with a selection; 8482f3e686 did NOT fix s629 or s649 (qa
    replayed them: my commit message was wrong). Solver test on the take's geometry, fails without it.
  - 72dae78d2c sk547 s14: a block's edge passed over on the way to a Line's start wakes (PERPENDICULAR), and a sketch's first Line keeps it lit however far it starts.
    Live's first lines on the block: 4 of 4 that pass an edge, none of 133 that don't.
  - 09966be40f Equal on two circles: the further left keeps its radius, one centred on the Origin changes (live2 relay 19:44, settled); coinlines-a pinned.
  - 40971fdede hm1218-parx s160: another sketch's upright rested on for 60 ms no longer replaces its slanted line.
  - Passed: scene 616 and clippy on the tip; solver 255 + 66 with the first commit; UI's second half 879 before the last two commits. Its first half (~/tmp/skasm/nx-1.log,
    ymini2, older tree too) had no result yet: let it finish. BEFORE LANDING: both UI halves on the tip, and the ten takes below match. Then land.sh from skasm-mac, once
    f2d8545c has landed (queueing earlier from that worktree restarts it). Missing 05:00 is fine (lead).
- REPLAYS on spark, 6 apps wide (DECISIONS 19:11; tk.sh and tk-next.sh are). Unit skasm-tknx, log ~/tmp/skasm/tknx.log, results spark:tmp/skasm/tknx: 10 takes (hooksnap
  t1, t2; sk547 three; sketch-hover-face; hm1218-linelit t1; parx t1, t2; sk546-drag-equal-circles-rim), waiting in the slot. Its app is app-next; a rebuild with all four
  commits started 20:37 (~/tmp/skasm/sbm-next.log): check that it says BUILT and that the ticket started after it, or run the ticket again. hooksnap still differs at s649.
- **tk9 IS DONE** (109 takes on the lit stack's app, before the Equal change; ~/tmp/skasm/tk9.log, spark:tmp/skasm/tk): 83 match, among them hm1219-splhandle--t1 (266 states),
  ev1213-...-3deg-off-parallel, sd385-glyph-parallel; sketch-mirror-box-select's TANGENT is right. The 26 that differ:
  - fixed on skasm-next, replay to confirm: sk547-line-rubber-hover-mid, hm1218-parx t1 and t2.
  - to read, waking: sn152-near-horizontal s20 (ours adds VERTICAL with line 1's end, under the pointer at `l`; iso view; still there with the stack's fixes), hm1220-zreach
    -w1280-preach-36 t2 and -w1440 t1 (stop at the page's old tooltip: compare their sketches), ev1213-sketch-drag-line-end-1p5-outside-circle-rim s17 (one constraint too many).
  - to read, drags: sk546-drag-equal-circles-rim s45 (r 6.93 / 4.09), hm1218-snapprio-k5 s427, -k6 s501, sc183-fillet-drag-arc s37, dt157-aligned-rect-drag s26, ea167-drag-rim s30,
    pg164-ell-drag-rim s27, om190-offset-ellipse s32 (0.008 mm).
  - to read, selection and text: ea167-delete s28, pg191-ellarc-delete s32, sketch-mirror-box-select s26 (selection 1 / 0), tx186-new-italic, tx187-style-memory, tx186-edit-bold,
    tx161-copy-paste, ev1212-zprobe-text-delete-count, ev1211-text-edit-undo-redo, text23-off-face, tr171-default-jsdrag-empty.
  - Read with `tko.py <take> <from> <to>` (copy the take's json from spark:tmp/skasm/tk to ~/tmp/skasm/tkout first).
- **WAITING FOR live2** (REQUESTS.md): coinlines-d, -e (which line's foot the free ends slide back by; (b), (c) fit 1.5641 mm = line 2's start's foot on line 1, relay 19:52;
  live2: don't code it before); SLOT-RIM-DRAG (hooksnap s649: our slot centre ends 0.45 mm off, no least movement explains either end); MATE-TURN-TIE-AXIS.
- ASM-SLIDER-FILLET-ORIENTATION-BACK (P2, qa): read from the code, not tested: c28e24f63d (12-01) turns a new mate MINUS_Y when the 2nd connector's X lies along the 1st's Z
  (`turn_for_axes`, ops/assembly.rs); measured on flat faces only, live leaves a pin's axis on a fillet's axis at PLUS_X. No change before MATE-TURN-TIE-AXIS.
- LISTED, not fitted: ev1213-sketch-chain-slanted-then-perpendicular-exact s10; session-sketch-heavy s61; psui's session-sketch-2 s139; snapprio-k4 t1 s649 (live COINCIDENT, ours MIDPOINT).
- THEN: one docs commit closes the tickets whose takes match (qa's rows first: SPLINE-HANDLE-SAMPLE does), then the biggest cause left in tk9's list.
- UI TESTS (lead 20:3x): not `ui2.sh` on ymini2, whose first half held the only slot for 45 min on one GPU lock. Use tools/tiers/par-test.py (4 processes) or spark.
- CLEANUP: skasm-uf3 and its copies once 554cc764 lands; on spark ~/tmp/skasm/{seven-base,seven-stack,tk-uf3.sh,tk7s.sh} now, app-stack too, app-next and tk-next.sh after tknx.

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
