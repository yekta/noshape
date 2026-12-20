# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-20 21:30 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 12-20 21:30 UTC (newest)
- QUEUED 42304f81 (wake 69b9f5779a + replay clock): rp148 no new diff vs base; ev1213 first-line-2-below matches
  (was the wall-clock wake under load).
- SNAPK2 on agent/skasm-chain: ec67db0760 (vertex_over_point: rank before reach entry; T1 a_jump_in_takes_a_model_
  vertex_...) + UNCOMMITTED part-studio-ui sketch.rs plane_vertex_snap: reach measured from the pointer's PIXEL
  CENTRE (snapk2-a s281: corner 7.5 px under the pixel point / 6.5 under the centre, live lit it; our app sent no
  vertex on the jump, so the line end lit and held -> s297). rp152/153: snapk2o c2-c7 match (all failed before);
  snapk2 a/b s297 and snapprio s574 (c2 corner 7.8 px over -> live MIDPOINT, ours COINCIDENT) still differed
  before the pixel-centre change. rp155 (local chain b311x1g4q, ~/tmp/skasm/chain155.sh): part-studio-ui sketch
  tests, build, 31 takes (snapk2 a/b, snapprio620 = steps 0-619 in vibex9 ~/agents/skasm-keep/snapk2o, c2-c7,
  unwake-undo, 20 ev1213-face-sketch + ps-undo-redo-keys). LEAD: land only when crowded-snap takes match (snapprio
  k3/k4/k5 s302/s559/s647/s649, snapA = unwake). If rp155 is clean: commit sketch.rs, run full snapprio, land.
- POINT-ON-CIRCLE (live2 1cb568f54b, relay live2-c153-0750.md "20:2x"): ptcircz matches. ptcircref/step s73: live
  ties the 100 deg point HORIZONTAL to the 80 deg one (all Point-tool points stay woken; the newest wins an H/V tie
  over nearer older ones); ours wakes none (Tool::Point commit ~sketch_mode.rs 5720 never calls wake). hooksnap s120
  has no tie: its 0.47 px miss is still open.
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
