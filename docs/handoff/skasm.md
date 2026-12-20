# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-20 10:17 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 12-20 10:17 UTC (newest)
- 30482c778e (came_from + second Escape) queued 09:14; the lead reports the land.
- skasm-chain HEAD "skasm: wip wake (runner floors fractional atExact, walks from it; centre arc end)" over 30482c778e:
  START_WOKE_KEEP_PX dropped; circle-centre pass-over wake dropped; Centre point arc end keeps VERTICAL/HORIZONTAL with
  a point the centre took the same alignment with (centrepass two/rest/walk: 2 VERTICALs; T1
  `a_centre_arcs_end_plumb_with_the_point_its_centre_is_plumb_with_is_vertical`). The PIXEL-CENTRE idea was WRONG and
  is removed: the old point box (from the pixel point, < 7.5) fits once the replay clicks like live.
- ROOT CAUSE (fit-wake 54/58/in/out, wakefirst c/f): camera 0.275365 mm/px, Origin at screen (1082.5, 519). For a
  sketch point with a fractional dpx the recorder gives Chrome round(point)+dpx (= atExact) and Chrome TRUNCATES: L1's
  end clicked (1101, 482), 37.5 px up (live geometry 10.3262 mm), not `at`'s (1101, 483). Checked on start-out (L1 end
  109.0 px from 1191.9) and fit-wake-50 L2 (47.0, 37.5). Live's walk then starts at atExact (hlog mv of 62 from
  (1101.15, 482.7)). Fixes: ui_script `whole` floors a fractional live_exact for rounded sketch points; run.py
  live_pointer_from prefers atExact; ui_script walks from live's exact rest when within a pixel of our pointer. Then:
  50/62 first move 7 px under the end (woken), 54/58/in/out 8 px (not); c 7 px (woken), f 8 (not).
- T1 `the_point_a_line_tools_first_event_lands_on_wakes_at_any_distance` rewritten to live's pixels (floor clicks,
  truncated walk from 482.7). At handoff a run was in flight: scene sketch_mode::, sketch crate, cargo check -p noshape
  (rerun it: `NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh bash -c 'cargo test -p noshape-scene --lib sketch_mode:: ...'`).
- rp138 (pixel-centre build, now obsolete) may still be running on vibex9; wait for "RP132" in ~/tmp/skasm/rp138.log
  before building the app there. Baseline binary (rp137's) at vibex9 ~/agents/skasm-keep/noshape-base.
- NEXT: tests green -> build app on vibex9 -> run ~/tmp/skasm/rp139.sh (rp137 set + sketch-parallel x2 + ev1213-
  sketch-hover + snap, 105 takes; edit nothing) then rp140.sh (rp136 set). The runner changes touch every take with a
  fractional atExact: compare diffs against noshape-base before calling them regressions. Land if clean.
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
