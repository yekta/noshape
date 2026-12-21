# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-21 03:40 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 12-21 03:40 UTC (newest)
- SNAPK2 + pixel-centre vertex reach + VIEW-FIT-CENTRE LANDED (649b5c4f). skasm-chain / skasm-green removed (local,
  vibex9, vibe2). qa's USER-FLOW-1 396/462 was on 045ec804ae (before it): asked qa to rerun on the first green after.
- s1822 (OPEN, after PTCIRC): snapprioF s1822, a Line jump-in to 1.8 px from the Origin (block corner there) and
  4.7 px from a line's end (1.0666, 1.1555) walked out to (-4,4) px: live starts on the line end, ours on the Origin,
  green too. Against "a line end before the Origin". rp160 (vibex9 ~/tmp/skasm/rp160.sh, now cd's to
  ~/agents/skasm-ptref/src; green binary ~/agents/skasm-keep/noshape-base on snapprioF/C) timed out in the slot
  queue behind T2 without running: requeue (timeout 9000) to confirm s1822 and snapprioC s86 (undo.redo, likely the
  cut) are on green.
- PTCIRC-REFS (in progress, worktree skasm-ptref, WIP uncommitted; its base is the pre-rebase chain: rebase onto
  origin/main first, the 3 chain commits drop as already applied). live2 hm1221-ptcircref2 (commit 32e169d03e,
  copies /root/skasm-scratch/ptref; bin/ptrefs.py partners, bin/ptlit.py lit ids): live2's lit mapping was off by
  one; remapped, the lit point IS the partner at all 36 clicks. Green ties 4 H/V (origin only), live 27.
  WIP: SketchEditor.tool_points (points the Point tool placed off other points, uncapped, cleared in set_tool)
  chained into the inference ctx woken; a point placed onto a point (CoincidentPoint auto) drops that point from
  tool_points and woken (hooksnap s126). Sweep with it (scratch test zz_ptcirc_sweep_dump, live click pixels,
  1 jump per click) matches live at 0,10,30-70,90,110-150,170,200-260,280,300-320. Differs:
  20 / 80: V10 / H70 with the circle lands ON that point (circle x alignment line ~17 px off; live COIN only) and
  100 then misses H80 (80 sits on 70); 180: ours H0+COIN, live H0+V170 (no COIN); 270: ours V90+COIN, live
  H260+V90; 340: ours H200+COIN, live H200+V332 -> two-snap (AlignBoth) should beat level+curve here.
  Expected/unexplained (lead: fit only if they fall out): 190 V170 vs live V180 (tie), 290 H250 vs H280, 330 V30
  vs V20, 350 V10 vs V340.
  Scene lib: 569/1, points_aligned_with_the_origin_add_no_origin_point (sketch_mode.rs ~18851) FAILS: look first.
  Delete scratch tests zz_ptcirc_sweep_dump / zz_s1822 before commit; turn the sweep into a T1 of the fitted clicks.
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
