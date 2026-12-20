# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-20 09:22 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 12-20 09:15 UTC (newest)
- came_from + second-Escape commit (was 7e7be06a03, rebased cf718cb3b8) sent to land.sh 09:14 after rp136: 49 match;
  only use t1/t2 s70 (known) and zreach start-out differ. start-out is no longer PERPENDICULAR: ours now adds a point at
  line 1's midpoint (MIDPOINT + VERTICAL, live only VERTICAL). The L2 end walk (10 px steps) crosses L1 1.6 px off its
  midpoint. A T1 copy of the path gives PERPENDICULAR instead (k2 of the start walk lands OnCurve 7.4 px off L1), so
  trace it in the app (NOSHAPE_UIP_LOGS stderr has only clicks).
- WAKE + CENTRE-PASS on branch skasm-wake-wip (commit "skasm: wip wake", one above cf718cb3b8; cherry-pick onto
  skasm-chain after the land rebase, then rename the commit): START_WOKE_KEEP_PX and its `far` test dropped (the level
  rule stays); the circle-centre pass-over wake dropped (an event must land on it; the ellipse-quadrant pass stays). T1s:
  sk575 test reworked (via the centre wakes, one jump doesn't), trim f5e3c128 setup moves onto the centre first, the
  wakefirst T1 replaced by fit-wake 50/54/58/62 + e140 + a. That T1 FAILS at 54: the sketch crate's point box
  (`in_point` box_len < 7.5 from the exact pointer) takes (5.16, 7.37). Live's hlog: the first event after `l` decides
  (50 (4.78,6.83) and 62 (5.08,7.26) JFE woken; 54 (5.16,7.37), 58 (5.54,7.92) JFB not); live's pixel rows 489 vs 490,
  dy from the pixel centre 6.8 vs 7.8, so 7.2 from the pixel centre fits. The app sends pixel + (0.5,-0.5)
  (pointer_pixel_point) and the harness rounds; rp137 decides whether the app already matches. If it does, feed the T1
  pixel points; else measure that box from the pixel centre (check the sketch-crate snap fits).
- rp137 (09:12 app = cf718cb3b8 + wake wip; 50 takes: fit-wake 50/54/58/62/in/out(-nc), wakekeep e66-e140/l50,
  centrepass x5, wakefirst a-i2, narrow-w63/66, sk575 x3, sktools4-concentric, sktools3-cparc, intersectface x3,
  normalvar a/c1, cc153, rim590 x2, cparc-clockwise) running on vibex9: `grep -v ": match" ~/tmp/skasm/rp137.log`.
- rp137 first results (09:20): fit-wake 50, 62 match; 54, 58, wake-in, wake-in-nc still differ (ours wakes L1's end:
  HORIZONTAL, or 54's start y -2.07 vs live 0). So the app's first event still lands on the end at 54/58: the point
  box must be live's (pixel-centre, ~7.2) for this snap. Check the app's path events (in-process, fractional?) before
  choosing the convention: 54 and 62 differ only by row 490 vs 489 (floor of 490.07 / 489.96). Read the rest of rp137.
- land.sh for cf718cb3b8 was still running at 09:22 (background); the lead reports the result.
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
