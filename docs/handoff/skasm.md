# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-22 07:21 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 2026-12-22 07:21 UTC (newest)
- ON MAIN: chords, reach, the offset loop rule, s459, the lines hanging on an offset loop, the arc end's reach, s608's box select, LEVELPAR-2, the
  spline handle rule (68fa4462af).
- NOT LANDED: local WIP commit 9e6ecf8dba in worktree skasm-mac (branch agent/skasm-chords, on b57ec3af: rebase first). Split it into four commits:
  1. scene sketch_mode.rs `point_drop_target`: a handle tip lands plumb from 6 px right to 8 px left of the point (SPLHANDLE-PLUMB, live2 06:28).
  2. app ui_script.rs: a replayed left drag rests 200 ms before its first move, as live's recorder, and waits `end_ms` (k3 s529: our quick drag was a click).
  3. sketch fillet_leg.rs + solver.rs + offset_loop.rs `hanging_on`: a fillet's new radius moves a slanted side whole, direction kept (uf4 s198).
  4. scene `remeasure` + part_studio/mod.rs: more than two selected read their total length only once the sketch changes under them: undo, paste, q
     (hooksnap s617; 8 of 8 live cases, ~/tmp/skasm/meas3.py).
- TESTS RUNNING on ymini2 (one after the other): ~/tmp/skasm/htip2.log (scene 591 + 10 ok, UI running), uis.log (app `ui_script`), leg.log (noshape-sketch).
  None has run 3 or 4 yet: leg.log is the first for 3 (new part of `a_loops_new_offset_distance_scales_nothing`); 4 needs scene + UI again
  (`undo_under_three_selected_reads_their_total_length`). rb.sh syncs the worktree at its start: rerun what synced before the last edit.
- SPARK POOL: ~/tmp/skasm/spark-pool.sh (started 06:52, 3 apps, build 6a56f0c5fa: has s608, NOT LEVELPAR-2, the handle rule or the WIP). Output spark
  ~/tmp/skasm/all/<take>.json, run-<take>.log; summary ~/tmp/skasm/pool.log, ends "ALL-DONE". Still running: uf4 t2, hooksnap t2, boxclick t1 (it failed to
  start its app on vibe2: read its log). Killed by the guard: run spark-start.sh again (setsid nohup). No rb.sh to spark from skasm-uf3 until it's done.
  READ: ~/tmp/skasm/pd.sh <take> (fetches to ~/tmp/skasm/u4, prints diffs), see.py / chg.py <take> <from> <to> (geometry live vs ours, what changes at a step).
- RESULTS: k1 t1 231 of 231 (s556 gone); k3d t2 116 of 117 (s104, varies in live); k3 t1 180 of 184 (s465 = k3d s104; s529, s536-538 = the replay tool);
  hooksnap t1 621 of 668; uf4 t1 209 of 534.
- OPEN BY CAUSE (not in the relay yet, post it):
  uf4: s198 fillet R5 -> R2 with a slanted side (WIP 3): the wrong side carries on through s199-s533. Check after it: s249 (live places an ANGLE dimension on
  the slanted side and the bottom, ours none; unexplained), s330 and the Mirror picks s428, s437 (probably misses on the moved lines). No psui or core
  cause seen yet: they'd be hidden behind s198.
  hooksnap: s617-s661 no Length after undo (WIP 4); s528 live ignored a Ctrl+Z (t1 only); s628 and s648, drags with a selection moving along. s648: with
  `drag_with` set live moves the grabbed point by the pointer's own displacement (gap kept), ours puts it on the pointer: fix in `drag_step` (sketch_mode.rs,
  to = handle start + (p - press)); a lone point still goes onto the pointer (drag16-sk-line-length-end). s628: live also keeps the tangent arc's radius
  (20.1) and its other end and turns it, ours keeps its level and shrinks it to 17.9: look at the several-handle solve (`Sketch::drag`).
- NEXT: (1) finish the tests, split, land; build on spark, replay uf4 t1 / t2, hooksnap, k3; (2) biggest cause left in uf4; (3) SPLIT-CROSS; (4) WAKE-JUMP.
- SPLIT-CROSS SETTLED (live/sketch/splitcross.json, relay 07:19). Which: of two lines in reach the one drawn LATER is lit and cut, even with the pointer on
  the older. Where: on the crossing, COINCIDENT to the other line, when in reach (right 6 px yes, 7 no; left 8 yes, 9 no), else at the pointer; the cut
  line's own middle counts too (MIDPOINT, seen 7 px away). An arc crossed by a later line: the ARC is cut, at the crossing. A circle's rim 4-7 px away beats an
  earlier level line; a closed circle needs a second click. Not settled: whether curves always beat lines. Seed: sktools2-split s130.
- WAKE-JUMP NOT SETTLED (relay 07:19): line 2's START decides, not its length or the middles: PARALLEL when it's within about 56 px of line 1's FIRST point
  (30 to 56.1 taken, none from 61.7; sd385 at 56.2 none). Wait for live2's third take (54-62 px, line 1 drawn the other way) before coding.
- SPLHANDLE-PLUMB (live/sketch/splhandle-plumb.json, relay 06:28): plumb right 6 yes, 7 no; left 8 yes, 9 no; level 6.5 yes, below 7.5 no, above 8.5 no. The
  spline's own first and middle points snap once woken. The same 1 px shift shows in SPLIT-CROSS and the arc end: maybe general, not proven.
- Still asked of live2: PTCIRCLE-LEVEL, DRAGCLICK, MIDSPAN (recording or queued).
- qa's DRW-INSERTED-VIEW-SELECTION-KIND: EDGE holds (10 takes, 11-14 to 12-09), VIEW only in drw-insert-view-top-1to1 (11-15, the only Top at 1:1); qa asks live2 for a
  retake. Still VIEW = a real rule, code it (drawing_ui_state.rs, commit 4b745c8ad0).
- Curve reach unexplained, listed: ptcdist 0-circle-4 / -5 (4.5 px, not lit). In tests use live's own pixels (pointer = pixel + (0.5, -0.5)).
- Lead 02:22: don't loosen a test's tolerance without a live capture. HOOKPICK is final (lead). spark is open for replays (DECISIONS); one heavy job there.
- Waking rule (on main): a jump off a line doesn't wake it (hm1218-wake s154, s182, s346); a short line wakes once a walk along it leaves its middle
  (hm1219-unwake-plain, -shift s45), not from 8 px beside it (0bcd9163c0); the pool's wake and unwake takes all match.
- Older takes not in the repo (~/tmp/skasm/snapk/tests/ui-parity -> snapchunks-stage; run trials.py / stepdiffs2.py from ~/tmp/skasm/snapk): k3d
  s120 is the corner fix above; s104 varies in live (fast drag: k3 joins nothing, k3d the arc's start): not fitted. k1 matches since 12-22.
- ~/tmp/skasm/trials.py <take> <a> <b> [ours.json]: steps with pixels, live hover and constraint differences; tanspan.py: lines tangent to arcs.
- USER-FLOW-4: ignore rows from s515 on until counted on a build with psui's 4039eab1 (lead 00:47).
- ~/tmp/skasm/stepdiffs2.py = stepdiffs without constraint lists, constraint deltas printed where they change.
- DRAGCLICK: after a spline handle drag with something selected the next empty click keeps the selection (12 of 12 in live:
  splhandle s136, s182, s208, s234, s260; sktools2-spline s162), ours clears it. Other drags unknown: don't generalise yet.
- LISTED, not fitted: splhandle s125, s171, s197, s223, s249 (live bends the spline on a handle drag with a selection, ours moves
  it whole; 5 seeds, no rule); extend2 s130 (varies between live's takes).
- CLEANUP when done (vibe2's skasm-uf3 and ~/tmp/skasm are gone): local worktree skasm-uf3 and ~/tmp/skasm/all-0252; spark ~/agents/skasm-uf3 and ~/tmp/skasm; ~/tmp/skasm/wake-jump.patch (shelved, ev1213-sketch-second-line-1deg-off-parallel s16) once WAKE-JUMP is coded; the skasm-mac copies there and on the Macs are in use (land.sh precheck, tests):
  remove them only when the worktree goes (deleting vibe2's cost a 12 min cold clippy). vibex9 is gone for good.
- /featurescript is blocked for our account until about 12-22 21:10 UTC: don't call it.
- Four fillet runs live slides one more line (none/h BL, w TR, w BR): keep listed until a capture explains them.
- fit-wake 50/54/58/62/in: all match on green (rp166): fit-wake-54 is closed, nothing to fit.
- USER-FLOW-3 t1 (core's list, 13:24): no sketch steps.
- USER-FLOW-3 t1 before psui's plane fix: 146/481, s1-41 (spline + tangent arc) match; s111 was the 100 mm plane
  (psui's d4e14e86c1). vibex9 ~/agents/skasm-uf3 (13 GB) to remove when it's back.
- LANDED 7cc0ab61c3 (s1822): held_square_snap, the lit point's 8.5 px square; parked/skasm-s1822 deleted.
- LANDED c151a43965: PTCIRC (Point tool aligns with the points it placed, 30/36 live clicks), s52, s85. qa: USER-FLOW-2
  299/317 on green 1f5aabf8dc, no sketch diffs left (rest psui's; Mirror 1 a ruled known diff). skasm-ptref and its
  copies (vibex9, vibe2, skasm-keep/noshape-pt) removed.
- PTCIRC unexplained (lead: list, don't fit): 190 V170 vs live V180 (tie), 280 ours adds V80 at 0.02 px, 290 H250 vs
  H280, 330 V30 vs V20 (live point landed at 332 deg, AlignBoth off the circle), 340 follows 330, 350 V10 vs V340.
- sktools2-point t1 s153: pre-existing (same on green, rp162): a click at (68,0) on a circle's rightmost point, level
  with points at y=0: live HORIZONTAL only, ours HORIZONTAL + COINCIDENT.
- use s70 -> psui (relayed). hooksnap s327 starts at s120 (Point on the slot arc, ours = foot of the pixel centre,
  0.47 px off live). Seeds (~/tmp/skasm/ptcurve.py, chordfit.py locally): pixel-centre foot fits 4/6 within 0.06 px,
  misses boxclick s148 0.88 / hooksnap s120 0.47; an 18-chord polygon from angle 0 fits all 6 within 0.19 px. One
  parameter on 6 seeds: ask lead for a live2 Point-on-circle angle sweep before fitting.
- rp141 old diffs unchanged: extend s151, extend2 s144, splhandle s103, wake/wake2 s155; dimdraw needs timeout 2400.
- fit-wake-54 also differs at its start: live levels L2's start with the Origin 7.5 px below it (pixel point), ours
  doesn't (in_h bottom edge out). Not fitted yet.
- zreach start-out: L2's end walk passes 1 px from L1's midpoint (wakes it in live too); live keeps L2's own VERTICAL,
  ours VERTICAL to a midpoint point (link_woken_mids + MIDPOINT). Check what our end click infers (rp139/140 logs).
- INTERSECT s47: INTERSECT_MISSES already exists; s47 is which face the front-top edge pixel picks (front in live, top
  in ours). intersectface takes are in rp137.
- Then: use s70; hooksnap s327, extend s151 / extend2 s144, splhandle s103 / s148, k1 s556, k3d s104.
- psui owns the sktools4 refused-pick rows (coincident, parallel, perpendicular, equal, tangent, symmetric).
- Known old diffs (not regressions): trimdrag s149, fillet s203, sk553 s35, short-hover s18, wake/wake2/wake3 PARALLEL
  s155/s135, unwake2-chain2 s51, chain3 s55, ctrl s63; transform3 s78 focus.kind (psui's).
- rp128 outputs kept in vibex9 ~/agents/skasm-keep/rp128; scenarios (with starts.json, cornerturn and p26far takes) in
  ~/agents/skasm-keep/rp127sc; rp131.sh is rp128.sh with a new take list (p26far, narrow, snapk2 now on main).

## How to run
- Crate tests on the Mac: `cd skasm-mac && touch -c $(git diff --name-only) && NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh
  bash -c "$(cat ~/tmp/skasm/mac-ps.sh)"` (psui menu set; mac-all.sh = model-core interaction::, scene sketch_mode::, psui).
- Replays: scripts in local ~/tmp/skasm/rpNNN.sh, scp to vibex9 ~/tmp/skasm, run detached: `ssh -f vibex9 'cd ~/agents/skasm-mac/src
  && setsid nohup bash -c "bash ~/tmp/skasm/rpNNN.sh" > ~/tmp/skasm/rpNNN.log 2>&1 < /dev/null &'`; wait with pgrep -f "skasm/rpNN[N]".
  Crate tests: `NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh bash -c "$(cat script)"`.
- Older notes (20:40 and before): docs/handoff/archive/skasm.md, "Moved from the handoff 2026-12-10 23:18".
