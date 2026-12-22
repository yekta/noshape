# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-22 02:53 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 2026-12-22 02:53 UTC (newest)
- NEXT STEP 1: read vibe2 ~/tmp/skasm/pool.log (ends ALL-DONE; per take `run-<take>.log` and json in ~/tmp/skasm/all/) and tell the lead hooksnap's count on t1 and
  t2 (rp174: 571 and 573 of 668), with s120, s126, s327, s460, s569. Then USER-FLOW-4 t1's sketch steps: post them in the relay, claim, fix.
- The pool: ONE ticket (01:07) now runs all 41 takes 3 apps at a time (lead 02:50); my other four tickets are withdrawn. The ticket's command was
  fixed, so vibe2's copy of tools/ui-parity/run.py is a small wrapper that starts ~/tmp/skasm/pool.sh (list: pool.txt) and waits; the real one is
  run_real.py beside it. DON'T run rb.sh from worktree skasm-uf3 until ALL-DONE: the sync puts run.py back, deletes run_real.py and changes the
  binary. Limit 4300 s. It was first in the queue behind psui's uf3g at 02:52. rp176.sh's second ticket (sktools2) is then redundant: with the
  wrapper still there it returns at once.
- Its binary (02:52, ~/tmp/skasm/build183.log): main + psui 4039eab1 + chords + reach + the offset loop rule below.
- QUEUED 02:47: 7cece9dd (agent/skasm-chords, 3 commits: chords, reach, the rounding at a line's end). Sketch 66 + 248, scene 585 + 10, UI 981 + 369,
  all 0 failed. If it fails: fix forward from worktree skasm-mac.
- NEXT STEP 2: land the OFFSET LOOP commit efac76a6f7 (worktree skasm-mac, on top of 7cece9dd's commits) once ~/tmp/skasm/off-scene.log, off-uib.log (ymini2) and
  off-uia.log (ymini) are green; the sketch tests are (66 + 250, 0 failed). crates/sketch/src/offset_loop.rs, called from `scale_for_edit`:
  a free level rectangle by live2's table (bottom, right, top, left; o original, c copy: outside ocoo, right first oooo; inside cocc,
  right first coco, left first ccco), and a loop with its bottom left corner on the Origin, bottom picked first, as measured (OFFLOOP a, c, d, e, f, h3,
  userflow4 s178, every corner within 1 um). Any other loop (free slanted, other corners, dimensioned) keeps the old rule: the copies move. The lines
  that hang on the loop (userflow4's other lines) are the solver's: check s178 in the pool's result. Regeneration doesn't use the rule.
- What the three commits do: a click on a circle or arc lands by live's 5 deg chords (`closest_on_chords`; a click that also takes a level doesn't);
  `curve_in_reach`: a circle, an arc or a line beside it within 7.5 px of half a pixel right of and below the pointer; past a line's end 7.5 px from the
  pointer (live 590). Past an ARC's end the old reach (6 px to the left), not measured: asked live2 in the relay at 02:21. Ellipses and splines: old
  rule. Unexplained, listed: ptcdist 0-circle-4 / -5 (4.5 px, not lit). In tests use live's own pixels (pointer = pixel + (0.5, -0.5)).
- Lead 02:22: don't loosen a test's tolerance without a live capture. live2 02:43: LEVELPAR-2 comes next for me.
- LANDED: s203, Extend selection + s162, HOOKPICK, LEVELPAR, s178 (tip d18b93d4fe). HOOKPICK is final (lead).
- LANDED on main (tip ccba957c95, was 446f6af5, branch agent/skasm-wake, 6 commits; it held and replaces 2359238a): fit
  frames dimension labels (hooksnap s131), no join to a Point the drag carries (s588), the back-face HOOKPICK test (live 8 of 8), waking
  for PARALLEL, Mirror stays the tool shown with a construction mirror line (uf4 s418), a model corner beats a sketch line's end or
  middle for a dragged end (scene set_drag_external; live 12 of 12, the corner on the Origin not, 6 of 6). UI 1349, drag 49, scene 584 + 10 pass.
  Waking rule: a jump off a line doesn't wake it (hm1218-wake s154, s182, s346); a short line wakes once a walk along it leaves its
  middle (hm1219-unwake-plain, -shift s45), not from 8 px beside it (0bcd9163c0); a line whose start is level with a woken midpoint
  gets one MIDPOINT (hm1218-wake s202). Only T1s so far: rp177 is the replay.
- dimdraw t2 s25: our VERTICAL comes and goes between runs of the same take (12-19 06:39 matched, 13:40 not): don't fit before rp178.
  sktools2 s27: seen only on a 12-19 15:20 build; rp162 no longer had it for point; rp176's split confirms.
- Older takes not in the repo (~/tmp/skasm/snapk/tests/ui-parity -> snapchunks-stage; run trials.py / stepdiffs2.py from ~/tmp/skasm/snapk): k3d
  s120 is the corner fix above; s104 varies in live (fast drag: k3 joins nothing, k3d the arc's start): not fitted. k1 s556 (ours a TANGENT more, to
  an arc 7.8 mm away): the arc stays woken from an earlier contest at its end; not "off the arc's span" (live ev1214-session-sketch-heavy s46 takes
  TANGENT 89 deg off it). Replay k1 on a new build before fitting: the last result is from 12-19.
- ~/tmp/skasm/trials.py <take> <a> <b> [ours.json]: steps with pixels, live hover and constraint differences; tanspan.py: lines tangent to arcs.
- USER-FLOW-4: ignore rows from s515 on until counted on a build with psui's 4039eab1 (lead 00:47).
- hooksnap t1 + t2 (rp174, HOOKPICK in, the rest not; 571 and 573 of 668): s327 still differs, but not by HOOKPICK: s120/s126 put our left Point 0.13 mm
  off, so it's in reach one 2 px step earlier and is held (live 8.93 px, ours 8.32, reach 8.5). s459: the arc 5.95 px to the
  left in live, 6.02 in ours (limit 6.0), from the view s131 left. s568: the same view. s608: BOXPOINT (asked).
- USER-FLOW-4 t1 (rp174, built before 2 and 3): next after s162 is s178, then all of s192-s534 follows from it (fillet
  corners). Live's split of the change over the loop isn't fitted: asked OFFLOOP. psui can't read look diffs before that.
  ~/tmp/skasm/stepdiffs2.py = stepdiffs without constraint lists, constraint deltas printed where they change.
- Asked of live2 (REQUESTS.md): SPLHANDLE-PLUMB (splhandle s103), PTCIRCLE-LEVEL (sktools2-point
  s153), OFFLOOP (uf4 s178), DRAGCLICK, LEVELPAR-2 (two right-to-left lines; how near the Origin's plumb), BOXPOINT (Points just outside a box).
- DRAGCLICK: after a spline handle drag with something selected the next empty click keeps the selection (12 of 12 in live:
  splhandle s136, s182, s208, s234, s260; sktools2-spline s162), ours clears it. Other drags unknown: don't generalise yet.
- LISTED, not fitted: splhandle s125, s171, s197, s223, s249 (live bends the spline on a handle drag with a selection, ours moves
  it whole; 5 seeds, no rule); extend2 s130 (varies between live's takes).
- CLEANUP when done: vibe2 ~/agents/skasm-uf3/target and ~/tmp/skasm/rp176-rp180, rp178sc; the skasm-mac copies there and on the Macs are in use (land.sh precheck, tests):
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
- Then: use s70; hooksnap s327, extend s151 / extend2 s144, splhandle s103 / s148, k1 s556, k3d s104.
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
