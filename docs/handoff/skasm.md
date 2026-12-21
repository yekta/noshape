# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-21 03:40 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 12-21 06:58 UTC (newest)
- QUEUED ef2639c8 from worktree skasm-ptref (3 commits): PTCIRC (Point tool: placed points are wake candidates,
  tool_points; origin_woken tie; two alignments within INFERENCE_PX*0.5 beat one on a curve; a crossing on its own
  partner is skipped; T1 the_point_tool_aligns_with_the_points_it_placed, 30/36 live clicks), s52 (a line started on
  the Origin is Horizontal across a vertical through it, inference.rs square_near), s85 (solver.rs
  dimension_edit_options: a fillet's new radius moves the line coming INTO the corner, the one going out stays; both
  coming in (corner rectangle) -> the arc start's). When it lands: remove skasm-ptref locally + vibex9
  ~/agents/skasm-ptref and ~/agents/skasm-keep/noshape-pt.
- PTCIRC unexplained (lead: list, don't fit): 190 V170 vs live V180 (tie), 280 ours adds V80 at 0.02 px, 290 H250 vs
  H280, 330 V30 vs V20 (live point landed at 332 deg, AlignBoth off the circle), 340 follows 330, 350 V10 vs V340.
- USER-FLOW-2 replay on ef2639c8's build (rp163, vibex9 ~/tmp/skasm/rp163.sh): t1 = t2 = 299/317 (psui had 221);
  s52/s85/s100/s205 match. Left, not sketch (reported to lead): s19 tooltip long text, .features related x11,
  Mirror 1 error in live s287-290 (ours ok), s68 hover tool:Horizontal not shown.
- sktools2-point t1 s153: pre-existing (same on green, rp162): a click at (68,0) on a circle's rightmost point, level
  with points at y=0: live HORIZONTAL only, ours HORIZONTAL + COINCIDENT.
- s1822 (NEXT): snapprioF s1822, a Line jump-in 1.8 px from the Origin (block corner there) and 4.7 px from a line's
  end (1.0666, 1.1555) walked out to (-4,4) px: live starts on the line end, ours on the Origin. Against "a line end
  before the Origin" (lead: take it, confirm with rp160). rp160 on green (01:39 build) ran: snapprioF 447/454 first
  diff s574 (fixed by SNAPK2), snapprioC 388/437 s86 undo.redo; geometry diverged before s1822, so it can't confirm.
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
