# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-22 09:32 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 2026-12-22 09:32 UTC (newest)
- Print less per command: cap every listing with head; no code ranges over 60 lines, see.py 2 steps at most.
- ON MAIN since 08:5x: the seven commits, last one 4ec269a6c8 (fillet leg, handle reach, remeasured Length, a Point after one on a circle's centre, a point
  dragged with a selection, SPLIT-CROSS, the replayer's rests). The lead and qa have the sha; they go into the 17:00 cut if last-green has them by 13:00.
- NOT LANDED: 4 commits, worktree skasm-mac, branch agent/skasm-wakejump, HEAD 0699e1ec88 (on main of 09:27):
  1. 8e91a65fc3 WAKE-JUMP; 2. 4b6292230f an ANGLE placed inside the closed loop its lines bound is made (uf4 s249; bk471's refusal now only for the
  distance of two parallel lines); 3. 1cd4588a27 Mirror copies a loop's last side though both its ends are mirrored already (uf4 s437); 4. 0699e1ec88 a
  patterned slot's copies keep their 4 corners COINCIDENT (uf4 s497; linear pattern only, circular not measured).
  GREEN before the rebase: sketch 66 + 250, scene 598 + 10, clippy both. UI: all 1352 with commit 1 only; the dim filter (69) with 1-2; the mirror filter
  (10) with 1-3. RUNNING: UI filters pattern and slot on ymini2 (~/tmp/skasm/patui.log). A background script lands the stack if they pass
  (~/tmp/skasm/land4.log ends QUEUED or NOT LANDED); the queue runs the full UI tests.
- SPARK: sb.sh rebuilds the pool's app from 0699e1ec88 (worktree skasm-uf3, log sb.log): main plus these 4, so the counts are main's once they land. The
  build runs beside the slot's job.
- POOL: my ticket is parked behind bool's gate and comes back by itself (11:30 at the latest): don't restart it. 13 takes (pool.txt on spark: uf4 t1 / t2,
  hooksnap t1 / t2, boxclick t1, k1, k3, k3d, sktools2-split t1 / t2, splhandle t1 / t2, extend2 t1); output all/, pool.log ends ALL-DONE; a background wait
  tells me until about 10:05, start another after that. Next version: 3 tickets of about 30 min each (lead).
  THEN: post the uf4 score of t1 and t2 with the first step that differs, tell psui which look steps after s248 are valid, read pd.sh <take>.
- WAKE-JUMP as coded: the sketch's ONLY line; the pointer goes in one jump from its last point to within 58 px (x and y) of its first; the jump runs within
  60 deg of its direction (48 took it, 72 not); the next line is STARTED where the jump landed. Test: 28 of live2's cases, a level start, an earlier line.
  hm1218-wake3 g passes (it lands elsewhere before the click). sk537 / sk544 were never against it: 5.63 px/mm, their starts are outside the square.
  STILL OPEN, listed, not fitted: sd385-glyph-parallel (start 56 px plumb above, live none; live2's replay queued) and ev1213-sketch-selected-line-
  hover-its-end-and-other-line (55 px plumb above, line 2 aimed 5.3 deg clockwise, live none): both probably differ with the rule on. "Only line" rests on
  one take (third-line-3deg-off-second): asked live2 for a case with an earlier line (relay 09:07).
- uf4 WITHOUT the replay: s330 and the rest to s345 only followed s249; s428 was a click 5.2 px off the side s198 moved. No other new cause up to s514 in
  the 06:52 results. ~/tmp/skasm/newdiff.py <take> <from> <to> lists where a state field starts to differ (not coordinates).
- Asked of live2 at 09:07: DIM-INSIDE-LOOP (bk471-sketch-extrude s112 made the distance that four takes of the same sketch refused).
- SPLIT-CROSS: s151 differs still: live splits an arc at its middle, te150-split-arc didn't: ARC-MID-SPLIT asked.
- LEFT WINDOW (lead's question): "1-2 px wider on the left" is 7.5 px from one pixel right of the pointer, already used for the arc end, the handle and
  Split. It explains none of the steps still open.
- LEFT in hooksnap: s628: also the tangent arc keeps its radius and far end in live: one shape only, CHAIN-DRAG asked. hooksnap t1 s528: live ignored a Ctrl+Z.
- SPLHANDLE-PLUMB (live/sketch/splhandle-plumb.json, relay 06:28): plumb right 6 yes, 7 no; left 8 yes, 9 no; level 6.5 yes, below 7.5 no, above 8.5 no. The
  spline's own first and middle points snap once woken. The same 1 px shift shows in SPLIT-CROSS and the arc end: maybe general, not proven.
- Still asked of live2: PTCIRCLE-LEVEL, DRAGCLICK, MIDSPAN, CHAIN-DRAG, ARC-MID-SPLIT, DIM-INSIDE-LOOP, the WAKE-JUMP leftovers.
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
