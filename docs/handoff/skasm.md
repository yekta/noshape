# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-20 18:27 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 12-20 18:27 UTC (newest)
- agent/skasm-chain on main 1edb382d86: fb49ebcfd8 wake (first event in the snap square wakes at any distance;
  centre wakes on an event only; centre-arc end keeps its centre's H/V; runner floors fractional atExact, walks
  from/to exact pixels; run.py keeps the exact click pixel under a key step's whole-pixel pointer) + 4bc1a19fb8 replay
  clock (scene `advance_replay_clock`, called by the runner's `sleep`; POINT_AT_START_REST timed by scripted waits, not
  Instant::now(), so a loaded host doesn't wake the Line's start point; lead 12-20). Scene 533 pass, check clean.
  Old debug tip: branch agent/skasm-chain-dbg (never land).
- rp147 (single lane, 15:45 build): wakefirst f/g, fit-wake 54/in-nc all match (rp145's diffs were load 46-52 + 3
  lanes). LEAD: land once matched. rp148 (17:36 build with both commits, 71 takes: rp142 set + 24 wake + 20 ev1213
  hover) runs now; local waiter bcqgpsyoh prints it. If no new diff vs rp142b base: land.sh, report.
- ev1213 first-line-start-then-end-2-below s26 (line 3's start not levelled with line 2's end, live is): ALSO on
  main's 16:51 watcher build (rp149), base 09:50 matched -> main regression, not the wake stack. Suspects landed
  09:50-16:51: 505a234663 (mine: perpendicular reach, 2nd Escape forgets last_line_end), psui 016d3f45a6, d5a30fb82e,
  9147985349, 247dc55246. A scratch scene test of the take levels it in every variant, so the app feeds something
  else (extra pointer moves during the 800 ms rest?). rp150 (NOSHAPE_UIP_DUMP=1, vibex9 ~/tmp/skasm/rp150) shows
  `woken` at s24-26.
- NEXT: SNAPK2 (relay 18:3x from live2): the model corner always wins when the pointer jumps in; snapk2 s297's line
  end lit only because the pointer slid in. Fit that (pick order on a jump vs a slide), replay snapk2 a/b.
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
