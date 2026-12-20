# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-19 22:54 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 12-19 22:54 UTC (newest)
- QUEUED 401e96b4 (skasm-chain, 4 commits: wakefirst, splhandle test, came_from, refit). The refit: START_WOKE_KEEP_PX
  67, measured from the raw pointer (press_at; f's start snaps level with the Origin to 64.9 px); CAME_FROM_MAX_DEG 24;
  inference.rs chain rule PERP when the corner is line 1's end, at x < 0, with line 1 rightward. Scene 542, sketch 242,
  clippy clean. Wakefirst test now at 0.275365 mm/px (the takes' scale), with rows w63, w66, g2.
- QUEUED 77655913 (skasm-trim, trim s196, requeued after 99a3f69b failed): the cross-trim scene tests now count a
  shared line end as the corner's Coincident (shared_line_ends). qa has been told about both shas.
- rp127 (vibex9 ~/tmp/skasm/rp127; scenarios ~/agents/skasm-keep/rp127sc, with starts.json): 34 of 37 chaincorner,
  narrow and wakefirst takes match. Known misses (lead: no fit yet): f4's line 3 PERP to line 2 waits on live2
  CORNER-TURNED; p26 (start 23.7 px, inside the 24.1 px reach) waits on live2 P26-FAR; g2 sleeps in T1, rerun in rp128.
  Older failures are known, not regressions: trimdrag s149, fillet s203, sk553 s35, short-hover s18, wake/wake2/wake3
  PARALLEL s155/s135, unwake2-chain2 s51.
- rp128 (vibex9 ~/tmp/skasm/rp128, chain app 21:55): g and g2 both match on rerun, so g2 in rp127 was event timing.
  First diffs, for the next item: cparc s109 constraints live 2 / ours 3; arect s91 [9] live HORIZONTAL / ours PARALLEL
  (the wake s155 family); crect s83 entities[1] live "construction point" / ours "line"; use s70 entities live 2 /
  ours 1; intersect s47 message: ours "Click a model face that crosses the sketch plane", live null; transform3 s78
  focus.kind live "other" / ours "none" (psui's, probably).
- qa rerun of f5b183d3 (green eefd95b3b7, 12/22): hooksnap now fails at s327, point x live 32.3523 / ours 31.3076 in
  t1 and t2; extend s151 and extend2 s144 differ on selection.count, live 1 / ours 0. unwake2 chain, esc1, esc2,
  toolsw, undo and undol match; chain2 s51, chain3 s55 and ctrl s63 are older diffs. transform3's old s51 diff (an extra
  VERTICAL on the 4th line) is gone; its first diff is now s78.
- live2 hm1219-sktools4 queued 3847f84fdd (13 constraint and Dimension cases x v/t1/t2; rows in the relay under
  "2026-12-20 00:3x"): a refused pair clears the selection with no message; a preselected pair applies at once and the
  tool doesn't stay on; Dimension angle by quadrant 44.6 / 135.0 / 315.0 / 134.6; point to circle measures to the
  near or far edge, as picked. Replay these once the commit lands, after the sktools3 rows.
- NEXT (live2, relay "2026-12-20 01:5x"; the takes land with pointpick): CORNER-TURNED shows the chain rule turns with
  the chain. Only pd (corner at +y, line 1 running downward: f1 turned 90 deg clockwise) gives PERP; pu, nd and nu give
  HORIZONTAL. Fit it in inference.rs square_near's `horizontal` branch: chained from the end lb of a held vertical line,
  with lb.y > 0 and la.y > lb.y, gives PERP. This also covers f4's line 3. Add pd/pu/nd/nu rows to
  a_chains_corner_line_is_perpendicular_only_off_a_rightward_line_ending_at_minus_x and replay pd/pu/nd/nu plus
  chaincorner f4. P26-FAR: d26h and d30h (26 and 30 px out, 26 deg) give VERTICAL, which we already match. p26h (23.7
  px, inside the 24.1 px start reach) gives VERTICAL in live, PERP in ours. Ask the lead whether a heading over 24 deg
  should cancel start reach (the lead said to wait for this capture).
  LEAD RULING: yes. A heading past CAME_FROM_MAX_DEG (24 deg) off the line the tool started on cancels start reach
  (square_near's `seen(to_segment) / px <= reach`) for that line. Pass the refused lines through the inference context,
  e.g. lines_left's on-but-heading-off lines. First check te150-trim-middle's heading is under 24 deg (it gave PERP at
  24.0 px). Checks: P26-FAR (p26h, d26h, d30h) and CORNER-TURNED (f76cdbe5e2). Fit both in one commit, then do the
  sktools4 rows (3847f84fdd), then the sktools3 rows.
- DONE: 401e96b4 and 77655913 landed. qa's reruns on green e10b033831: trim 2/2; chain 35/40 (misses f4 s30, p26 s25,
  splhandle s103).
- Lead (22:3x): no fit for f4's turned rule or p26 until live2's CORNER-TURNED and P26-FAR captures (after sktools4).
- splhandle s103 (qa, green): the unselected tip dropped at (19,9) gets VERTICAL with its own spline end (20,0); live
  adds nothing. The rule is in point_drop_target (arc_end/handle-tip): fit its reach.
- Order after: transform3 + sktools3 (rp128; psui took transform s56), snapk2 (qa: a/b t1/t2 all fail s297 point x live 32.18 / ours 30.58), splhandle selected (s148),
  dimdraw t2 s25, wake s155, sktools2 point/split s27, unwake s46, k1 s556, k3d s104.

## How to run
- Crate tests on the Mac: `cd skasm-mac && touch -c $(git diff --name-only) && NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh
  bash -c "$(cat ~/tmp/skasm/mac-ps.sh)"` (psui menu set; mac-all.sh = model-core interaction::, scene sketch_mode::, psui).
- Replays: scripts in local ~/tmp/skasm/rpNNN.sh, scp to vibex9 ~/tmp/skasm, run detached: `ssh -f vibex9 'cd ~/agents/skasm-mac/src
  && setsid nohup bash -c "bash ~/tmp/skasm/rpNNN.sh" > ~/tmp/skasm/rpNNN.log 2>&1 < /dev/null &'`; wait with pgrep -f "skasm/rpNN[N]".
  Crate tests: `NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh bash -c "$(cat script)"`.
- Older notes (20:40 and before): docs/handoff/archive/skasm.md, "Moved from the handoff 2026-12-10 23:18".
