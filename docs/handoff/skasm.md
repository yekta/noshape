# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-19 19:20 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 12-19 19:20 UTC (newest)
- skasm-mac (not landed) = 3e0db2369b hooksnap s126, 979de276ca second-line VERTICAL, aab51e3fc6 unwake on a1b1eb837c
  (5ec9c56f1b came_from DROPPED by the lead; backup branch agent/skasm-mac-pre-drop). Lead: land it once trimdrag,
  fillet and backwards-3deg are rerun, then `git rebase --onto agent/skasm-mac 49eaf6ad7c` in skasm-trim and land
  cf6cabce62 (trim s196); tell qa the shas.
- rp124 (vibex9 ~/tmp/skasm/rp124, stack): backwards-3deg first-end + tool-off-on match; short-hover s18 constraints
  live 1 / ours 2; trimdrag s87 and fillet s67 live V / ours PERP (exactly what the dropped 5ec9c56f1b fixed);
  preach-s10-hov, sk553 and green extend/extend2 (rp124g) still running. rp125 (auto after rp124, ~/tmp/skasm/rp125g):
  the same three fails on green. Same on green -> land (not regressions).
- skasm-chain (rebased on skasm-mac, scene 540/540, clippy clean, not landed): 68c12414d7 wakefirst (the point the
  pointer was on at `l`, woken by the first move, sleeps when line 2 starts >= 64 px from it, 54/62 px stay b/c/h, 68
  px sleep f/g/i; or level with its line's other end, a), 18a9d0e42e splhandle unselected test. NOTE the lead's
  "line length" reading is wrong: f and i are 10 mm lines; the walk distance separates. Land after skasm-mac.
- chaincorner: WAITING for live2 takes j0 (jump, no rest), j2 (jump + 150 ms), w5 (walk + 500 ms) of chaincorner a.
  live2: older takes' clicks are walks + 150 ms (V), a's hovers rest 250 ms + settle (PERP), so jump vs walk is likely
  the factor and the 5 broken unit tests simulate walked clicks with jumps (fix them with walks if j0 = PERP, w5 = V).
  The jump-rule code is saved in ~/tmp/skasm/chain-wip (sketch_mode.rs, inference.rs, full.diff; local).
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
