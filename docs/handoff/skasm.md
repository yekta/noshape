# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-21 21:05 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 12-21 21:05 UTC (newest)
- RESUME HERE (stack in worktree skasm-mac, branch agent/skasm-filr, oldest first):
  1. 512b35e0 s203: in the land queue, being checked since 20:41. If it fails, fix forward there.
  2. 4299038c Extend selection: scene 576, psui 1347 ok. Land it when 1 has landed.
  3. 9fa78e23 = s162 (Offset pick) + s327 (Point rule): sketch + scene tests waiting for or on the Mac slot at 21:05 (log local
     ~/tmp/skasm/hook.log ends in EXIT), psui not run. Split it: s162 can land with 2, the s327 rule is HELD.
  land.sh sends the whole branch and folds an earlier job of the same worktree: don't run it before 1 has landed, nor with
  the s327 rule on the branch.
- HOOKPICK is NOT final (lead + live2): "rightmost wins when two Points come into reach in one jump". P2 was the rightmost
  at s327, measured (below), but also the upper and the newer. hookpick-f (jumps from below, left, right; equal x with the
  lower one newer) decides; if the winner changes with the direction, drop the rule and refit, T1's e5 case too.
- USER-FLOW-4 step list (posted in the relay): s69 PERPENDICULAR vs our VERTICAL; s81, s94, s455 PARALLEL vs our HORIZONTAL
  (both wait for LEVELPAR, which runs after hookpick-f; live2 also runs g/h shifted off the Origin: use those); s162 Offset
  refused, fixed in 3; s173-s534 masked by it, to replay on a build with the fix.
- QUEUED 512b35e0 (s203 again, worktree skasm-mac). 960df8d1 failed at 17:59 on scene's
  a_fillet_using_a_whole_leg_types_smaller (an open L, legs trimmed to 0.001 mm). Fix: a leg whose far end joins nothing
  keeps that end, and the corner point on both lines stays. T1s fillet_radius_change_moves_live_s_rectangle_lines (13/17
  runs whole; none/h BL, w TR, w BR only the centre) and fillet_radius_change_keeps_an_open_corner. scene 575, sketch
  247 + 64, psui 1344 ok (ymini2).
- ON TOP of it in skasm-mac, committed, NOT queued (land.sh when 512b35e0 has landed and psui's tests pass, log local
  ~/tmp/skasm/ext-psui.log): Extend's second click on a curve the end doesn't reach selects that curve (extend s151,
  s165, extend2 s144, both takes). extend2 s130 varies between live's takes (t1 none, t2 the line): listed. scene 576 ok.
- ALSO on top in skasm-mac, committed, tests RUNNING on ymini2 (sketch + scene, log local ~/tmp/skasm/hook.log; psui's
  still to run): (1) s327: inference.rs takes the rightmost of the lone Points in reach (HOOKPICK; the lit one already
  holds on a walk, held_square_snap), T1 the_rightmost_of_two_lone_points_in_reach_is_taken; (2) USER-FLOW-4 s162:
  Offset's pick on a point also counts the curves it's Coincident with, T1 an_offset_pick_on_a_t_joint_takes_the_nearer_curve.
- HOLD (live2 20:58): don't queue the s327 rule before live2's second HOOKPICK take (equal x with the lower one newer; jumps
  from below, left, right). It shares commit 9fa78e2311 with the s162 fix: split them if s162 should land first. s327
  measured in both live takes (origin from 245 targets): P1 (+2.28,+6.54), P2 (+8.10,-2.64) px from the pointer, both
  came into reach in the one jump s321-s322, P2 lit and taken. Confirmed as the cause only when the hooksnap replay passes.
  Live sometimes starts a walk with a point ~20 px off lit (ab bR, ba bR, ba aL, dbR; not repeatable): don't fit it.
- HOOKPICK leftovers, listed: equal x (upper or newer? HOOKPICK-TIE asked, ours the nearer); a rim Point lit at dx -5.86
  (6.36 px from the pixel's centre, ours lets go at 6); a Point 8.7 px below the pixel's centre not lit (ours reaches 9).
- rp173 done (results local ~/tmp/skasm/rp173/): hm1221-userflow4--t1 69/534 on green 7cc0ab61c, list posted in the relay
  20:5x. s69 PERPENDICULAR vs our VERTICAL, s81/s94/s455 PARALLEL vs our HORIZONTAL: wait for LEVELPAR (guess: a level
  line drawn right to left that the pointer CROSSED on its way is the partner, the newest such; dimdraw s37 crosses a
  left-to-right one: HORIZONTAL. uf4 walks its hovers: read `mt`, not `moves`). Our infer() and
  woken_sketch_line_parallel skip level and plumb woken lines on purpose: that's where the fix goes.
  From s173 on all is masked by the refused Offset: replay t1 once (2) is in a build on vibe2 and post the rest; psui
  can't read look diffs before that. Then hooksnap t1/t2 on the same build, to the next diff after s327.
- rp171 done: extend s151 and extend2 s144 = the fix above; splhandle s103: our end handle snaps plumb (VERTICAL) about
  6 px off, live doesn't. Live's one snapped seed was ~1.9 px off. Asked: SPLHANDLE-PLUMB. Don't fit before it.
- Asked of live2, in order: LEVELPAR (levelpar.json), HOOKPICK-TIE (in live2's hookpick-f), PTCIRCLE-ZOOM (ptcircle-zoom.json), SPLHANDLE-PLUMB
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
