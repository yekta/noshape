# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-20 08:39 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 12-20 08:39 UTC (newest)
- ec313350 landed. skasm-chain holds 7e7be06a03 (not queued yet: wait for rp136, then land.sh): (1) came_from: a Line
  start is perpendicular to the line it came from only when the first move after `l` keeps that line lit (within
  CURVE_REACH_PX); otherwise the line goes in veered_from, which now also zeroes the 30 px midpoint reach (start-out);
  PERPENDICULAR_CAME_FROM_REACH_PX 44 -> 54 (preach-53: 52.6 px). The old preach T1 used "two moves, first halfway":
  now a 10 px walk (`walk` helper), plus a new zreach T1. (2) A second Escape clears last_line_end (pt2-in, pt3-r9: our
  extra constraint wasn't a snap, it was HORIZONTAL with L2's end from last_line_end; ev1213 used one Escape). New T1.
  Scene 560, sketch lib 64 pass. ALSO RUN `cargo test -p noshape-sketch --test all` before land.sh.
- Point reach: NO CHANGE NEEDED. Our draw-tool square already matches every zreach pt take (d6, r6 coincident; (7,7),
  r9 differ only by the last_line_end alignment above). Tell the lead: the "8 px square catches (7,7)" wasn't the cause.
- rp135 (07:31 app, came_from without the mid-reach change): preach s6-s12, p26far, narrow, chaincorner, cornerturn,
  te150, trimdrag, sk553 and the zreach start/preach/pt-fit takes match except fillet s203 (known), start-out (fixed
  after, by the veered mid reach), wake-in / wake-in-nc (VERTICAL vs our HORIZONTAL: waits on live2's 54/58/62 wake
  takes) and w1280 start .tooltip (harness start state). rp136 (08:32 app, everything) running on vibex9: read
  `grep -v ": match" ~/tmp/skasm/rp136.log`.
- zreach scenarios + live takes (live2's b3604dc0, queued) are in vibex9 ~/agents/skasm-keep/rp133sc (W: prefix in
  the rp13N.sh scripts; scenarios at top, takes in live/). Local copy ~/tmp/skasm/rp133sc.
- use s70: NOT FIXED. Branch skasm-use-wip (028db9feb8, unlanded) maps the hovered used line to its edge
  (used_source) and measures the midpoint reach from the click position. Trace showed hover = the used sketch entity,
  glyph false, edge midpoint on screen (949,443) vs the viewport pointer (904.5,442.5) at both the (12,0) and (20,0)
  clicks; with the click position it still differs, so next print `position` too (is the edge 0..40 in ours?).
- NEXT (lead 09:3x, live2 516306b8 in the relay file under "09:3x live2 -> skasm"; read it first):
  (1) Land 7e7be06a03 after rp136 (`grep -v ": match" ~/tmp/skasm/rp136.log` on vibex9; sketch --test all 244 pass).
  (2) WAKE: distance doesn't decide. A point wakes when a pointer event lands ON it, then stays woken at any distance:
  drop START_WOKE_KEEP_PX 67 (fixes zreach wake-in / wake-in-nc?). (3) CENTRE-PASS: an event on the centre wakes it, a
  single jump over it doesn't (our sk575 pass-over wake): fixes concentric s87 and cparc s109. (4) NORMAL s140 and
  INTERSECT s47 now have live2's answers in the same entry. (5) Point reach: psui was told to replay fit-pt2-in before
  refitting; I did (rp134/rp135): no point-reach change needed, see above.
- Open: normal s140 / intersect s47 wait on live2's NORMAL-VARIANTS / INTERSECT-FACE; concentric s87 + cparc wait on
  CENTRE-PASS.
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
