# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-22 01:18 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 2026-12-22 01:18 UTC (newest)
- LANDED: s203, Extend selection + s162, HOOKPICK, LEVELPAR, s178 (tip d18b93d4fe). HOOKPICK is final (lead).
- QUEUED 01:13 as 2359238a (worktree skasm-mac, branch agent/skasm-fitlabels; the lead reports it): fit frames dimension labels (hooksnap
  s131), no join to a Point the drag carries (s588), HOOKPICK on a face seen from behind as a test (live 8 of 8).
- NEXT TO LAND: branch agent/skasm-wake on top of it, 3 commits. The third (a model corner beats a sketch line's end or middle for a
  dragged end, scene set_drag_external; live 12 of 12 drops, the corner on the Origin not, 6 of 6) was made after the halves below started:
  its own tests are in ~/tmp/skasm/corner.log (ymini2, `model_corner model_edge between_a_model`), waiting for the Mac's slot; land it
  only when those pass, and rerun scene. The other two: waking for PARALLEL, and Mirror stays the tool shown with a construction
  mirror line (uf4 s418). Scene and sketch pass. UI tests run in two halves: ~/tmp/skasm/wakeui-a.log (ymini, hover_matrix +
  dialogs) and wakeui-b.log (ymini2, the rest). Both green: land.sh from skasm-mac.
  Waking rule: a jump off a line doesn't wake it (hm1218-wake s154, s182, s346); a short line wakes once a walk along it leaves its
  middle (hm1219-unwake-plain, -shift s45), not from 8 px beside it (0bcd9163c0); a line whose start is level with a woken midpoint
  gets one MIDPOINT (hm1218-wake s202). Only T1s so far: rp177 is the replay.
- vibe2, one slot: rp176 (ticket 01:07: hooksnap t1 + t2, uf4 t1, then the rest of rp175's takes; ~/tmp/skasm/rp176.log) runs worktree
  skasm-uf3's build: main + the three queued fixes + psui-uf3 4039eab1. A rebuild with the waking commit is waiting (~/tmp/skasm/build177.log);
  when it is done rp177 is started (10 waking takes, marker RP177, results in ~/tmp/skasm/rp176/). Lead: the T2 waits behind it.
- Older takes not in the repo (~/tmp/skasm/snapk/tests/ui-parity -> snapchunks-stage; run trials.py / stepdiffs2.py from ~/tmp/skasm/snapk): k3d
  s120 is the corner fix above; s104 varies in live (fast drag: k3 joins nothing, k3d the arc's start): not fitted. k1 s556 (ours a TANGENT more, to
  an arc 7.8 mm away): the arc stays woken from an earlier contest at its end; not "off the arc's span" (live ev1214-session-sketch-heavy s46 takes
  TANGENT 89 deg off it). Replay k1 on a new build before fitting: the last result is from 12-19.
- ~/tmp/skasm/trials.py <take> <a> <b> [ours.json]: steps with pixels, live hover and constraint differences; tanspan.py: lines tangent to arcs.
- lead 01:13: rp176 keeps its ticket and runs before the T2; its 01:07 build already holds s131 + s588, so it also checks s460 and s569. s327 stays open
  until s120/s126; PTCIRCLE-ZOOM is now first in live2's queue.
- OFFLOOP has NO RULE (live/sketch/offloop.json): the first pick's original moves unless pinned; the other sides differ by which side is
  picked first and in or out (b: o o o c, left1: o c c c, right1: all o). live2 has top1, pb, pr, pt, pl running; I asked OFFLOOP-2
  (REQUESTS.md). Don't code one before those. h and h2 are unusable (the 3 was not taken). uf4 s192-s514 wait for it.
- USER-FLOW-4: ignore rows from s515 on until counted on a build with psui's 4039eab1 (lead 00:47).
- hooksnap t1 + t2 (rp174, HOOKPICK in, the rest not; 571 and 573 of 668): s327 still differs, but not by HOOKPICK: s120/s126 put our left Point 0.13 mm
  off, so it's in reach one 2 px step earlier and is held (live 8.93 px, ours 8.32, reach 8.5). s459: the arc 5.95 px to the
  left in live, 6.02 in ours (limit 6.0), from the view s131 left. s568: the same view. s608: BOXPOINT (asked).
- s120/s126/s459: chords fit, but one seed at R 53 px fits 42, 9, 47 or 14 chords: wait for PTCIRCLE-ZOOM.
- USER-FLOW-4 t1 (rp174, built before 2 and 3): next after s162 is s178, then all of s192-s534 follows from it (fillet
  corners). Live's split of the change over the loop isn't fitted: asked OFFLOOP. psui can't read look diffs before that.
  ~/tmp/skasm/stepdiffs2.py = stepdiffs without constraint lists, constraint deltas printed where they change.
- Asked of live2 (REQUESTS.md): PTCIRCLE-ZOOM (s120/s126), SPLHANDLE-PLUMB (splhandle s103), PTCIRCLE-LEVEL (sktools2-point
  s153), OFFLOOP (uf4 s178), DRAGCLICK, LEVELPAR-2 (two right-to-left lines; how near the Origin's plumb), BOXPOINT (Points just outside a box).
- DRAGCLICK: after a spline handle drag with something selected the next empty click keeps the selection (12 of 12 in live:
  splhandle s136, s182, s208, s234, s260; sktools2-spline s162), ours clears it. Other drags unknown: don't generalise yet.
- LISTED, not fitted: splhandle s125, s171, s197, s223, s249 (live bends the spline on a handle drag with a selection, ours moves
  it whole; 5 seeds, no rule); extend2 s130 (varies between live's takes).
- CLEANUP when done: vibe2 ~/agents/skasm-uf3/target and ~/tmp/skasm/rp175-rp177; the skasm-mac copies there and on the Macs are in use (land.sh precheck, tests):
  remove them only when the worktree goes (deleting vibe2's cost a 12 min cold clippy). vibex9 is gone for good.
- /featurescript is blocked for our account until about 12-22 21:10 UTC: don't call it.
- rp171 done: extend s151 and extend2 s144 = the fix above; splhandle s103: our end handle snaps plumb (VERTICAL) about
  6 px off, live doesn't. Live's one snapped seed was ~1.9 px off. Asked: SPLHANDLE-PLUMB. Don't fit before it.
- Asked of live2, in order: LEVELPAR (levelpar.json), PTCIRCLE-ZOOM (ptcircle-zoom.json), SPLHANDLE-PLUMB
  (splhandle-plumb.json), all in live/sketch/, none in yet.
- s120/s126 (0.13 / 0.29 mm): not the click. The pixel is live's and the origin agrees to ~0.1 px (bounded from 45
  sketch_point targets). The foot on the true circle is what misses. An 18-chord polygon from 0 deg fits both to 0.055 mm
  and boxclick s148, but that is 3 Points and PTCIRCLE-SWEEP fits the true circle: a guess until PTCIRCLE-ZOOM.
- rp170: all 10 match on green (zreach fit/in/out start-out t1+t2, intersectface t1/t2, 2, 3): those items are closed.
- Four fillet runs live slides one more line (none/h BL, w TR, w BR): keep listed until a capture explains them.
- PTCIRCLE-SWEEP answered: model 1 (foot of the pixel centre on the true circle) = ours. hooksnap s120 (0.47 px) and
  boxclick s148 (0.88 px) stay unexplained (list, don't fit); live's a30 next to an arc's start missed 0.093 mm too.
- vibex9 down since ~11:50 (lead): crate tests on ymini2 from skasm-mac; replays on vibe2 via ~/bin/slot, one app,
  with green copied to vibe2 ~/agents/skasm-keep/noshape-green (7cc0ab61c) and the tree in ~/agents/skasm-uf3/src
  (synced by `NOSHAPE_RB_HOST=vibe2 rb.sh true` from worktree skasm-uf3 = origin/main).
- fit-wake 50/54/58/62/in: all match on green (rp166): fit-wake-54 is closed, nothing to fit.
- USER-FLOW-3 t1 (core's list, 13:24): no sketch steps.
- USER-FLOW-3 t1 before psui's plane fix: 146/481, s1-41 (spline + tangent arc) match; s111 was the 100 mm plane
  (psui's d4e14e86c1). vibex9 ~/agents/skasm-uf3 (13 GB) to remove when it's back.
- LANDED 7cc0ab61c3 (s1822): held_square_snap, the lit point's 8.5 px square; parked/skasm-s1822 deleted.
- LANDED c151a43965: PTCIRC (Point tool aligns with the points it placed, 30/36 live clicks), s52, s85. qa: USER-FLOW-2
  299/317 on green 1f5aabf8dc, no sketch diffs left (rest psui's; Mirror 1 a ruled known diff). skasm-ptref and its
  copies (vibex9, vibe2, skasm-keep/noshape-pt) removed.
- PTCIRC unexplained (lead: list, don't fit): 190 V170 vs live V180 (tie), 280 ours adds V80 at 0.02 px, 290 H250 vs
  H280, 330 V30 vs V20 (live point landed at 332 deg, AlignBoth off the circle), 340 follows 330, 350 V10 vs V340.
- sktools2-point t1 s153: pre-existing (same on green, rp162): a click at (68,0) on a circle's rightmost point, level
  with points at y=0: live HORIZONTAL only, ours HORIZONTAL + COINCIDENT.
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
- Then: use s70; hooksnap s327, extend s151 / extend2 s144, splhandle s103 / s148, dimdraw t2 s25,
  sktools2 s27, k1 s556, k3d s104.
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
