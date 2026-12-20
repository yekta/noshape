# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-20 06:41 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 12-20 06:41 UTC (newest)
- 048f3928 landed (4b2a975331). QUEUED ec313350 (skasm-chain, 2 commits): (1) P26 traced: the app wasn't wrong, the
  replay was. ui_script walked a hover in 10 px steps though live's take logged one move (`mt` has one entry); the first
  step, (-8,+3) px, heads 21 deg off line 1 (under 24), so came_from fired. Now a hover live moved to once is one move
  (run.py passes one-entry `mt`; ui_script `live_move_times().len() == 1`). Only 11 takes have such hovers (snapk2 a/b
  t1/t2, p26far, narrow). (2) sktools4 midpoint s160: midpoint_on_anchored_line also takes a level line whose end is
  plumb (Vertical b:Some) with a pinned point (or an upright one level with it). Scene 556 pass.
- rp131 (vibex9 ~/tmp/skasm/rp131): p26far p26h, d26h, d30h, d26, d30, narrow p26, p34, w66, sktools4 midpoint,
  te150-trim-middle, preach s6 match; snapk2 a/b t1/t2 still s297 (unchanged, known). rp130 (main + trace): arect, crect,
  preach s6-s12, s10-hov, cornerturn pd, chaincorner f4, narrow w63 match.
- Open, mine: use s70 (the click at the used line's middle makes nothing in ours; live projects a point; mapping the
  hovered used line to its edge for the midpoint check didn't fix it in the replay, reverted: debug the click path with
  an eprintln next); normal s140 (our solve moves the circle (second pick) onto the line's held start, (0,0); live
  rotates the line to y 0 and moves the centre 25.06 -> 21.81, end (10.79,0); no formulation or light set I tried fits
  (light both: end 12.62, centre 23.82): needs more seeds, decision needed); concentric s87 is cparc's case (the
  `l` jump (27,33) -> (0,-60) passes 6 px from centre (20,3); our pass-over wake makes the end VERTICAL with it, live
  doesn't): waits on CENTRE-PASS with cparc; intersect s47: the click is at the block's front-top edge pixel, live took
  the front face (crosses Top), ours the top face; a capture inside the top face would show whether Intersect skips faces
  that miss the plane.
- IN FLIGHT (06:48): use s70 trace. skasm-chain has an UNCOMMITTED debug eprintln ("SKASM-USE" in part-studio-ui
  sketch.rs: the Use click's hover / glyph / model_edge_at, and use_reference). It must never land: revert with
  `git checkout -- crates/part-studio-ui/src/part_studio/sketch.rs` once read. Build ~/tmp/skasm/build132.log, then
  vibex9 ~/tmp/skasm/rp132.sh (use only) runs on its own: read `grep SKASM-USE ~/tmp/skasm/rp132/hm1219-sktools3-use--t1.json.stderr`
  around steps 69-70. qa rescores the 11 takes once ec313350 is green. Lead's queue for live2: NORMAL-VARIANTS and
  INTERSECT-FACE (after ZOOM-REACH, CENTRE-PASS, BLUE-FRAME, XF-BOX); don't fit normal s140 before they're in.
- NEXT, FIRST (lead 07:0x, live2 ZOOM-REACH b3604dc0 in the relay file under "07:0x live2 -> skasm"): every reach is
  fixed px, whatever the zoom or window size. (1) The point snap reach is a ~8.7 px CIRCLE, not our 8 px square (ours
  catches (7,7), 9.9 px off): change it first, it's the likeliest snap-glitch cause. (2) One straight move off line 1's
  end gives PERP at 36 and 53 px, past PERPENDICULAR_CAME_FROM_REACH_PX 44: refit. The wake is yes at 50 px and no at 66;
  live2 is narrowing it at 54/58/62.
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
