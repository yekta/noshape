# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-21 15:18 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 12-21 18:46 UTC (newest)
- NEXT: USER-FLOW-4 first when live2 lands it. USER-FLOW triage (DECISIONS 828ea13846): one replayer posts the step
  list in lead-scratch/relay/live2-c153-0750.md; claim a step there before fixing it. core replays USER-FLOW-3 t1;
  take its sketch steps from that list.
- QUEUED 960df8d16f (s203, from worktree skasm-mac, branch agent/skasm-filr): solver.rs dimension_edit_options Radius
  branch: the arc's end on the leftmost line stays (the other end if that line is level and dimensioned), light = all
  but the kept point. T1 tools::fillet_radius_change_moves_live_s_rectangle_lines: 13/17 hm1221-filrmoves runs whole;
  none/h BL, w TR, w BR only the centre (live slides one more line: listed, not fitted). sketch 246 + psui 1344 ok (ymini2).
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
  - Also: our s120 Point lands 0.13 mm off live (0.47 px at 0.275 mm/px) and s126's 0.29 mm off, both inside the
    compare tolerance. PTCIRCLE says live = the foot of the pixel centre: check our pointer pixel offset at those clicks.
- rp170: all 10 match on green (zreach fit/in/out start-out t1+t2, intersectface t1/t2, 2, 3): those items are closed.
- rp171 (extend, extend2, splhandle t1+t2) is queued on vibe2: log ~/tmp/skasm/rp171.log, results ~/tmp/skasm/rp171/.
  Then USER-FLOW-4 when it lands.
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
