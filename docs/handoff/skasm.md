# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-21 22:09 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 12-21 22:09 UTC (newest)
- s203 LANDED (c51ff81ebb). QUEUED 9251dad1 from worktree skasm-mac: Extend selection + s162 (Offset pick on a point);
  psui 1347 ok. If it fails, fix forward there.
- NEXT, FIRST: change HOOKPICK's rule, then land it (lead, after live2 turned the view 180 deg about its normal: the winner
  swapped sides, 12 of 12). Commit 73e2e78963, on top of 9251dad1 in skasm-mac (agent/skasm-filr), NOT queued, orders by the
  SCREEN: wrong. Order lone Points by the SKETCH's x (greatest wins), then the sketch's y (greatest wins).
  1. crates/scene/src/sketch_mode.rs live_point_pick: compare i.position.x, then .y, not plane_to_screen; fix its comment.
  2. T1 the_rightmost_of_two_lone_points_in_reach_is_taken: rename, add live2's turned contests (raw: hookpick.json in
     live/sketch or live2's relay note), screen_map turned 180 deg (ex, ey negated).
  3. scene tests on ymini2, psui tests, land. Don't wait for live2's next take (the reach box may turn with the sketch
     too: that would be a fix forward).
  The same commit has the hold: a lone Point the last hover levelled or plumbed with keeps the pick (lit_points, T1
  a_point_lit_by_its_level_before_the_jump_keeps_the_pick). The rule sits in live_point_pick because that step (first
  point the jump's path reaches) overrides infer()'s order; nothing is in inference.rs.
- s327 checked: P2 (+8.10,-2.64) px was the rightmost, P1 (+2.28,+6.54); neither lit before (s320 lit only the slot's arc,
  both takes). Confirmed as the cause only when the hooksnap replay passes.
- RUNNING (logs local ~/tmp/skasm): psui tests of 73e2e78963 on ymini (hook-psui2.log, ends in EXIT; rerun after the rule
  change). vibe2, waiting for its slot behind bool's knurls: rp174 (builds ~/agents/skasm-uf3/src = 73e2e78963, then
  hm1221-userflow4--t1, hm1219-hooksnap--t1 + t2; end marker RP174 in rp174.log), then rp175 (13 older takes on that build:
  wake, unwake, snapk2, sktools2; marker RP175). Those views aren't turned, so the screen order gives the same picks.
- After rp174: post USER-FLOW-4 t1's list s69-s534 in the relay (psui waits for its look diffs), take the sketch steps
  (claim first); hooksnap to its next diff after s327. After rp175: see which listed diffs are left.
- USER-FLOW-4 claimed: s69 PERPENDICULAR vs our VERTICAL; s81, s94, s455 PARALLEL vs our HORIZONTAL: wait for LEVELPAR
  (live2 is running it). s162 fixed (queued). s173-s534 can't be read before rp174.
- sktools2-point s153 (both takes): a Point on a circle's rightmost point, level with placed Points: live HORIZONTAL only,
  0.07 mm off the circle; ours adds COINCIDENT. Asked PTCIRCLE-LEVEL (last in line); don't fit before it.
- extend2 s130 varies between live's takes (t1 none, t2 the line): listed.
- CLEANUP when done: vibe2 ~/agents/skasm-uf3/target, ~/agents/skasm-mac (2.4 GB, look first), ~/tmp/skasm/rp171-rp175;
  ymini ~/noshape-host/agents/skasm-mac. vibex9 is gone for good.
- /featurescript is blocked for our account until about 12-22 21:10 UTC: don't call it.
- rp173 done (results local ~/tmp/skasm/rp173/): hm1221-userflow4--t1 69/534 on green 7cc0ab61c, list posted in the relay
  20:5x. s69 PERPENDICULAR vs our VERTICAL, s81/s94/s455 PARALLEL vs our HORIZONTAL: wait for LEVELPAR (guess: a level
  line drawn right to left that the pointer CROSSED on its way is the partner, the newest such; dimdraw s37 crosses a
  left-to-right one: HORIZONTAL. uf4 walks its hovers: read `mt`, not `moves`). Our infer() and
  woken_sketch_line_parallel skip level and plumb woken lines on purpose: that's where the fix goes.
  From s173 on all is masked by the refused Offset: replay t1 once (2) is in a build on vibe2 and post the rest; psui
  can't read look diffs before that. Then hooksnap t1/t2 on the same build, to the next diff after s327.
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
- Then: use s70; hooksnap s327, extend s151 / extend2 s144, snapk2 s297, splhandle s103 / s148, dimdraw t2 s25, wake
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
