# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-22 00:48 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 2026-12-22 00:48 UTC (newest)
- LANDED: s203, Extend selection + s162, and HOOKPICK, LEVELPAR, s178 (tip d18b93d4fe). HOOKPICK is final (lead).
- FIRST STEP after a resume: `grep -E 'FAILED|test result' ~/tmp/skasm/dropmoved-ui.log` (part-studio-ui `sketch` on ymini2 with both
  fixes; 706 of about 1282 passed, no failure at 00:47). Green: land.sh from worktree skasm-mac (branch agent/skasm-fitlabels, on
  d18b93d4fe; commits b27751ea57 and f33aa431d2). Not queued yet.
  1. FITLABELS: Zoom to fit in a sketch frames its dimension labels (part-studio-ui with_dimension_labels). hooksnap s131: a
     slot's width label (live REST labelRatio 4, labelAngle 90 deg) is the top of live's view; ours now gives live's centre 5.011,
     height 168.023 and 0.189643 mm/px. No recorded fit speaks against it (~/tmp/skasm/fitdims.py, 16 fits with dimensions).
  2. DROPMOVED: a Point the drag carries along is no drop target (sketch_mode.rs point_drop_target; replaces the plumb/level
     exception). hooksnap s588; 5 of 5 in the recordings (~/tmp/skasm/dropmoved.py).
     Curves keep the old plumb/level exception: no recording of a moved curve.
  Tests: scene 582 + 10 and sketch 248 + 64 pass with both; the new drop T1 fails with its rule off. part-studio-ui 1349 pass with 1.
- THEN: OFFLOOP is in (live/sketch/offloop.json, 00:4x, not read yet): fit how a loop's sides share a distance change (solver.rs
  scale_for_edit; s178's split is under USER-FLOW-4 below), T1s, then the USER-FLOW-4 replay.
- USER-FLOW-4: ignore rows from s515 on until counted on a build with psui's 4039eab1 (the driver opened "Edit sketch appearance..."
  instead of "Edit"; lead 00:47).
- hooksnap t1 + t2 (rp174, HOOKPICK in, the rest not): s327 still differs, but not by HOOKPICK: s120/s126 put our left Point 0.13 mm
  off, so it's in reach one 2 px step earlier and is held (live 8.93 px, ours 8.32, reach 8.5). s459: the arc 5.95 px to the
  left in live, 6.02 in ours (limit 6.0), from the view s131 left. s568: the same view. s608: BOXPOINT (asked).
- s120/s126/s459: chords fit, but one seed at R 53 px fits 42, 9, 47 or 14 chords: wait for PTCIRCLE-ZOOM.
- USER-FLOW-4 t1 (rp174, built before 2 and 3): next after s162 is s178, then all of s192-s534 follows from it (fillet
  corners). Live's split of the change over the loop isn't fitted: asked OFFLOOP. psui can't read look diffs before that.
  ~/tmp/skasm/stepdiffs2.py = stepdiffs without constraint lists, constraint deltas printed where they change.
- vibe2: rp175 (13 older takes, old build, marker RP175) is running: unwake-undo, snapk2-a, snapk2-b match (snapk2 s297 closed); wake s155,
  s183, s347 (ours PARALLEL to a line only jumped to for 0.4 s) and s203 (ours a MIDPOINT more); unwake-plain and -shift s46 (live
  PARALLEL to the line whose END was rested on 0.9 s and that the walk lit again, ours none). Fit these together, not one by one.
- After RP175: sync the replay tree (worktree skasm-uf3: checkout the new main or f33aa431d2, `NOSHAPE_RB_HOST=vibe2 rb.sh true`), then
  scp and start ~/tmp/skasm/rp176.sh (local; builds, hooksnap t1 + t2, USER-FLOW-4 t1; marker RP176). It must hold psui's 4039eab1.
- Asked of live2 (REQUESTS.md): PTCIRCLE-ZOOM (s120/s126), SPLHANDLE-PLUMB (splhandle s103), PTCIRCLE-LEVEL (sktools2-point
  s153), OFFLOOP (uf4 s178), DRAGCLICK, LEVELPAR-2 (two right-to-left lines; how near the Origin's plumb), BOXPOINT (Points just outside a box).
- DRAGCLICK: after a spline handle drag with something selected the next empty click keeps the selection (12 of 12 in live:
  splhandle s136, s182, s208, s234, s260; sktools2-spline s162), ours clears it. Other drags unknown: don't generalise yet.
- LISTED, not fitted: splhandle s125, s171, s197, s223, s249 (live bends the spline on a handle drag with a selection, ours moves
  it whole; 5 seeds, no rule); extend2 s130 (varies between live's takes).
- CLEANUP when done: vibe2 ~/agents/skasm-uf3/target, ~/agents/skasm-mac (2.4 GB, look first), ~/tmp/skasm/rp171-rp175;
  ymini ~/noshape-host/agents/skasm-mac. vibex9 is gone for good.
- /featurescript is blocked for our account until about 12-22 21:10 UTC: don't call it.
- rp171 done: extend s151 and extend2 s144 = the fix above; splhandle s103: our end handle snaps plumb (VERTICAL) about
  6 px off, live doesn't. Live's one snapped seed was ~1.9 px off. Asked: SPLHANDLE-PLUMB. Don't fit before it.
- Asked of live2, in order: LEVELPAR (levelpar.json), PTCIRCLE-ZOOM (ptcircle-zoom.json), SPLHANDLE-PLUMB
  (splhandle-plumb.json), all in live/sketch/, none in yet.
- s120/s126 (0.13 / 0.29 mm): not the click. The pixel is live's and the origin agrees to ~0.1 px (bounded from 45
  sketch_point targets). The foot on the true circle is what misses. An 18-chord polygon from 0 deg fits both to 0.055 mm
  and boxclick s148, but that is 3 Points and PTCIRCLE-SWEEP fits the true circle: a guess until PTCIRCLE-ZOOM.
- rp170: all 10 match on green (zreach fit/in/out start-out t1+t2, intersectface t1/t2, 2, 3): those items are closed.
- Four fillet runs live slides one more line (none/h BL, w TR, w BR): keep listed until a capture explains them.
- PTCIRCLE-SWEEP answered: model 1 (foot of the pixel centre on the true circle) = ours. hooksnap s120 (0.47 px) and
  boxclick s148 (0.88 px) stay unexplained (list, don't fit); live's a30 next to an arc's start missed 0.093 mm too.
- vibex9 down since ~11:50 (lead): crate tests on ymini2 from skasm-mac; replays on vibe2 via ~/bin/slot, one app,
  with green copied to vibe2 ~/agents/skasm-keep/noshape-green (7cc0ab61c) and the tree in ~/agents/skasm-uf3/src
  (synced by `NOSHAPE_RB_HOST=vibe2 rb.sh true` from worktree skasm-uf3 = origin/main).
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
- Then: use s70; hooksnap s327, extend s151 / extend2 s144, splhandle s103 / s148, dimdraw t2 s25, wake
  s155, sktools2 s27, unwake s46, k1 s556, k3d s104.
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
