# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-20 10:08 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 12-20 10:08 UTC (newest)
- 30482c778e (came_from + second Escape) queued 09:14; the lead reports the land.
- skasm-chain HEAD "skasm: wip wake (pixel centre, centre arc end)" over 30482c778e, plus uncommitted ui_script.rs +
  run.py (walk from live's exact click). Contents: START_WOKE_KEEP_PX dropped; circle-centre pass-over wake dropped;
  POINT SQUARE FROM THE PIXEL CENTRE: InferenceContext.pixel_centre (sketch) <- SketchEditor.pointer_pixel, set by the app
  on each hover move = floor(pos)+0.5 (as pick_pixel_centre); T1s don't set it (old fits unchanged). Live fit: L1's end
  at y 482.5; first walk event in row 489 wakes it (50, 62), row 490 not (54, 58, in, out). Centre point arc: the end's
  VERTICAL/HORIZONTAL with a point the centre took the same alignment with is kept (centrepass two/rest/walk: 2 VERTICALs).
  T1s: `the_point_a_line_tools_first_event_lands_on_wakes_at_any_distance`,
  `a_centre_arcs_end_plumb_with_the_point_its_centre_is_plumb_with_is_vertical`; scene sketch_mode:: 528 pass.
- RUNNER: live's walk after a click starts at its atExact (hlog mv: 62 from (1101.15, 482.7)), ours started at the
  rounded click (1101, 483), so 62's first move fell a row lower. run.py live_pointer_from now prefers atExact;
  ui_script uses it as the walk's start when within a pixel of our pointer (no extra move). Needs an app build.
- rp137 (old wake wip): 39/50; rp138 (pixel centre, old runner, 09:53 app) running: 54 end now unwoken but 62 too (the
  runner issue). Baseline binary (rp137's) kept at vibex9 ~/agents/skasm-keep/noshape-base.
- NEXT: after rp138, commit runner change, build, run ~/tmp/skasm/rp139.sh (rp137 set + sketch-parallel x2 + ev1213-
  sketch-hover + snap, 105 takes) then rp140.sh (rp136 set); land WAKE + CENTRE-PASS + pixel centre + runner if clean.
- fit-wake-54 also differs at its start: live levels L2's start with the Origin 7.5 px below it (pixel point), ours
  doesn't (in_h bottom edge out). Not fitted yet.
- zreach start-out: L2's end walk passes 1 px from L1's midpoint (wakes it in live too); live keeps L2's own VERTICAL,
  ours VERTICAL to a midpoint point (link_woken_mids + MIDPOINT). Check what our end click infers (rp139/140 logs).
- NORMAL (live2 normalvar a = b; c1/c2 nothing moves): line (0,0)-(10.19,5.09) and circle c(25.06,0) r6.06 with
  HORIZONTAL: the line turns to y=0 with its end at (10.79,0), the centre goes to 21.81, and the circle's xDir turns by the
  line's -26.57 deg. Neither min-move nor one Gauss-Newton step on cross/pld gives that. A rotation about the origin
  then a shared x shift of -0.601 does, but nothing explains the shift: NOT FITTED (don't guess; more variants needed).
- INTERSECT s47: INTERSECT_MISSES already exists; s47 is which face the front-top edge pixel picks (front in live, top
  in ours). intersectface takes are in rp137.
- use s70: NOT FIXED, branch skasm-use-wip (028db9feb8): print `position` and check the edge spans 0..40 in ours.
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
