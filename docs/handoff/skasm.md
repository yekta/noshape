# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-21 01:05 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 12-21 01:05 UTC (newest)
- WAKE stack landed on main. On agent/skasm-chain (worktree /root/projects/noshape-wt/skasm-chain), NOT queued yet:
  ec67db0760 SNAPK2 (vertex_over_point rank before reach entry) + 61a57f326d (plane_vertex_snap measured from the
  pointer's pixel CENTRE) + 67bdba2b8e VIEW-FIT-CENTRE. Land the stack with land.sh once both checks below pass.
- SNAPK2 checks: rp155 clean (snapk2 a/b, snapk2o c2-c7, snapprio620 s574 match; ev1213 line-ends-near-model-edge
  s18 and no-tool-select-...-another s20 also fail on green, rp156). Full snapprio overran a 90-min ticket (3893
  steps), so rp159 (vibex9 ~/tmp/skasm/rp159.log, RP132 when done) replays it split: hm1218-snapprioF--t1 (steps
  0-1993, fit c1-c5 incl. s647/649) and snapprioC--t1 (setup 0-81 + 1994-end, live file cut to match) from
  ~/agents/skasm-keep/snapk2o, plus snap590 x3 (old s18 only) and hooksnap t1. Unwake takes (rp157): only the
  known old diffs. LAND when snapprioF/C show nothing new (compare first-diff steps with green if any).
- VIEW-FIT-CENTRE (lead 12-21, psui told not to touch fit_bounds): live frames F and Shift+1-7 identically with a
  feature dialog open (127 cases: en60/en106 Enclose, gu126 Gusset, ec123/fr121 Frame, ev1212 Fillet, Draft,
  view-key-f-in-dialog, USER-FLOW-1 s100/s121/s124 centre (2.5,0,0) = planes' +-75 box with the 80 mm block). Ours
  shifted the centre by the 244 px dialog inset (mod.rs set vp.fit_inset_left). 67bdba2b8e stops passing it (Zoom
  to selection / interference pick keep fit_inset_left(): no data). 8 T1s nav_feel_tests.rs *_frames_as_without_a_
  dialog (fail with the inset back). Full part-studio-ui --lib run was in flight at handoff: rerun it before land.sh
  (filter for these: ui_tests::nav::). Assembly sets its own inset: untouched (no data).
- USER-FLOW-1 (qa ce028be9 run, /root/qa-scratch/suites/zzz...uflow1): sketch side matches (Slot, O20 first-dim
  scaling, typed dims); step-37 "order" is only run.py's sort; s178 dblclick missed because of VIEW-FIT-CENTRE.
  Rerun userflow1 t1 after landing (staged ~/agents/skasm-keep/uf1; rp158.sh). Our state dump lacks arcs' radius.
- NEXT: PTCIRC-REFS (relay, lead 12-21): each H/V snap ties to the NEWEST point at that level, 0 and 90 deg tie to
  the sketch origin, the lit point isn't always the partner. Fit with ptcircref/step (live2 c383 ana.json has the
  pointer per click) + hooksnap s126 T1 (the_point_tools_last_point_snapped_onto_doesnt_wake) + s327. Plan: wake
  Point-tool points beyond the 10 cap; at a level, the newest point there is the partner; AlignBoth (H+V) drops the
  curve's Coincident (180/270/290/330/350 deg). 280 deg took no V to 80 deg 0.43 px off: check against the refs.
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
