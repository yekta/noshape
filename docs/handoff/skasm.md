# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-20 17:20 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 12-20 17:20 UTC (newest)
- NORMAL landed (36f22848f2); skasm-normal removed. agent/skasm-chain = ONE commit fb49ebcfd8 on main 1edb382d86
  (wake: first event in the snap square wakes at any distance; centre wakes on an event only; centre-arc end keeps
  its centre's H/V; runner floors fractional atExact, walks from/to exact pixels; run.py: a key step's whole-pixel
  pointer keeps the exact click pixel it truncates). Scene sketch_mode:: 533 pass, check -p noshape clean. The old
  debug tip is branch agent/skasm-chain-dbg (SKDBG walk + use prints; never land).
- rp145 (24 wake takes, load 46-52 on vibex9): fit-wake in/out/out-nc now match; 54, in-nc, wakefirst f/f2/f3/g/g2/i
  woken in ours (f/g matched in rp142). The walk is right (54 s26 first move (1106,490), 8 px under). Cause: scene
  POINT_AT_START_REST (250 ms, sketch_mode.rs ~3427) times rests with Instant::now() in pointer_move, so stalled
  replay moves under load wake the tool-start point. rp147 (single lane: f, g, 54, in-nc) queued behind rp146.
  LEAD: if rp147 matches, land; else make that timer use the replay's event times (live's), not the host clock.
- rp146 (20 ev1213 hover takes, walk debug): the one NEW diff vs base (rp142b): ev1213 first-line-start-then-end-
  2-below s26 constraints live 3 / ours 2 (HORIZONTAL missing). All other rp142 diffs are on base too.
- use s70 -> psui (lead relayed): our used line's glyph at (939,433), 10 px up-left of its midpoint (949,443), takes
  the press. snapk2 s297 -> live2 capture SNAPK2 (corner (40,0) beats a nearer sketch point after Escape+undo).
- hooksnap s327 starts at s120 (Point on the slot's end arc r10 at (40.2033,45.0222), click (30,50) at [1191,337],
  0.275365 mm/px, Origin (1082.5,519)): live (31.2488,49.4738), ours (31.3076,49.5902) = foot of the pixel centre
  (x+0.5, y-0.5); foot of the raw pixel is (31.235,49.456). Free clicks fit the pixel centre (snapk2 s271). Lead: get
  more seeds (point-on-curve clicks) before fitting.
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
