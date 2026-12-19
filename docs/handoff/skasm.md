# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-19 20:15 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 12-19 20:15 UTC (newest)
- QUEUED 02004bfe (skasm-mac: hooksnap s126, second-line VERTICAL, unwake; 5ec9c56f1b dropped) and 99a3f69b (skasm-trim:
  trim s196, an unused `l2` fixed). trimdrag s87, fillet s67, backwards short-hover s18 fail identically on green
  (rp125g): not regressions. qa told to rerun hooksnap, extend/extend2, unwake2, trim after the land.
- skasm-chain = dadbbb55fe wakefirst (65 px, lead: bracket midpoints), b77d6ca3ae splhandle test, 295f9a74a4 came_from refit (5ec9's first-move reach +
  heading within 30 deg of the line: preach <= 22 deg PERP, sk553 38 deg V; test covers trimdrag, fillet, sk553 walk).
  scene 541/541, clippy clean, app built 19:44 (vibex9 ~/agents/skasm-chain/target). rp126 (~/tmp/skasm/rp126, log
  rp126.log): trimdrag, fillet, sk553, preach s6/s8/s12/s10-hov/s8-off, backwards short-hover, wakefirst a-i (scenarios
  ~/agents/skasm-keep/wfsc). Clean -> land.sh from skasm-chain.
- Lead: land skasm-chain once rp126 is clean (rp126 binary has 64 px; same results for the takes). Narrowing takes asked
  of live2 after chaincorner e1-e4: wakefirst w63/w66 px, came_from p26/p34 deg (start (40-15cos, -15sin)); refit then.
- chaincorner: live2 3d266002 (j0/j2/w5/k0/j0e) all PERP; 44b42f29 e1 (ev1212 exact) e2 (+x) e3 (d off Origin) e4 (+x,
  leftward) all VERTICAL: Onshape unchanged, only a-c (corner at x -45) give PERP. Asked live2 for f1 (-30..-15), f2
  (a leftward at -x), f3 (corner at x -5), f4 (a raised to y 20) to find the factor. Jump-rule WIP obsolete.
- splhandle s103 (qa, green): the unselected tip dropped at (19,9) gets VERTICAL with its own spline end (20,0), live
  nothing: the arc_end/handle-tip rule in point_drop_target (~7321, live spline-image-1125 (3)): fit its reach.
- came_from refit (checks preach-s10-hov s25 V, sk553 s25 V, trimdrag s87 V, fillet s67 V, preach s6-s12 PERP).
- Order after: snapk2 (qa: a/b t1/t2 all fail s297 point x live 32.18 / ours 30.58), splhandle selected (s148),
  transform3, sktools3 rows (arect s91, cparc s109, crect s83, intersect s47, use s70; psui took transform s56),
  dimdraw t2 s25, wake s155, sktools2 point/split s27, unwake s46, k1 s556, k3d s104.

## How to run
- Crate tests on the Mac: `cd skasm-mac && touch -c $(git diff --name-only) && NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh
  bash -c "$(cat ~/tmp/skasm/mac-ps.sh)"` (psui menu set; mac-all.sh = model-core interaction::, scene sketch_mode::, psui).
- Replays: scripts in local ~/tmp/skasm/rpNNN.sh, scp to vibex9 ~/tmp/skasm, run detached: `ssh -f vibex9 'cd ~/agents/skasm-mac/src
  && setsid nohup bash -c "bash ~/tmp/skasm/rpNNN.sh" > ~/tmp/skasm/rpNNN.log 2>&1 < /dev/null &'`; wait with pgrep -f "skasm/rpNN[N]".
  Crate tests: `NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh bash -c "$(cat script)"`.
- Older notes (20:40 and before): docs/handoff/archive/skasm.md, "Moved from the handoff 2026-12-10 23:18".
