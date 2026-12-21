# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-21 20:44 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 12-21 20:44 UTC (newest)
- QUEUED 512b35e0 (s203 again, worktree skasm-mac). 960df8d1 failed at 17:59 on scene's
  a_fillet_using_a_whole_leg_types_smaller (an open L, legs trimmed to 0.001 mm). Fix: a leg whose far end joins nothing
  keeps that end, and the corner point on both lines stays. T1s fillet_radius_change_moves_live_s_rectangle_lines (13/17
  runs whole; none/h BL, w TR, w BR only the centre) and fillet_radius_change_keeps_an_open_corner. scene 575, sketch
  247 + 64, psui 1344 ok (ymini2).
- ON TOP of it in skasm-mac, committed, NOT queued (land.sh when 512b35e0 has landed and psui's tests pass, log local
  ~/tmp/skasm/ext-psui.log): Extend's second click on a curve the end doesn't reach selects that curve (extend s151,
  s165, extend2 s144, both takes). extend2 s130 varies between live's takes (t1 none, t2 the line): listed. scene 576 ok.
- RUNNING rp173 on vibe2 since 20:36: hm1221-userflow4--t1 on green 7cc0ab61c (log ~/tmp/skasm/rp173.log ends in RP173,
  results ~/tmp/skasm/rp173/). I'm the USER-FLOW-4 replayer: post step, area, first diff in
  lead-scratch/relay/live2-c153-0750.md; psui takes the look diffs, I take the sketch steps (claim each first).
- rp171 done: extend s151 and extend2 s144 = the fix above; splhandle s103: our end handle snaps plumb (VERTICAL) about
  6 px off, live doesn't. Live's one snapped seed was ~1.9 px off. Asked: SPLHANDLE-PLUMB. Don't fit before it.
- Asked of live2, in order: HOOKPICK (hookpick.json), PTCIRCLE-ZOOM (ptcircle-zoom.json), SPLHANDLE-PLUMB
  (splhandle-plumb.json), all in live/sketch/, none in yet.
- s120/s126 (0.13 / 0.29 mm): not the click. The pixel is live's and the origin agrees to ~0.1 px (bounded from 45
  sketch_point targets). The foot on the true circle is what misses. An 18-chord polygon from 0 deg fits both to 0.055 mm
  and boxclick s148, but that is 3 Points and PTCIRCLE-SWEEP fits the true circle: a guess until PTCIRCLE-ZOOM.
- NEXT hooksnap (lead 17:4x: the user's "snapping glitches, a point I can't select"; find the first differing frame,
  name the cause, fix). rp172 (green 7cc0ab61c, vibe2): t1 571/668, t2 573/668, first diff s327 in both. Results copied
  to local ~/tmp/skasm/rp172/. Findings:
  - s327 (Line tool end click at px (1245,278), 0.189643 mm/px): live ends on P2 = the s126 Point (32.3523,51.2158),
    ours on P1 = the s120 Point (31.3076,49.5902), which has the s123 Point stacked on it. Offsets from the pointer
    (live coordinates): P1 (+2.4,+6.5) px, 6.9 px away; P2 (+8.2,-2.7) px, 8.6 px. Both are inside our lone Point
    square (inference.rs LONE_POINT_SQUARE, half 9 px), and ours ranks by distance.
  - live hlog (s324): at (1243,276) it lights JFh = arc A (centre (40.2033,45.0222), R10; identified from the s457
    walk); at (1245,278) it lights KFwB = P2. Ids KFoB/KFsB/KFwB = the s120/s123/s126 Points.
  - Cause: priority between two Points inside the square. Candidates: the newest wins; a stacked Point is skipped;
    something tied to the lit arc. HOOKPICK (REQUESTS 18:45, synthetic) settles it; then fix the ranking in
    inference.rs and add a T1.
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
