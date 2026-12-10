# live2 handoff (2026-12-10 05:35 UTC): RESUME HERE (full state also in docs/handoff/live.md)

Agent ids only from /root/lead-scratch/roster.md. Reports ≤5 lines. Scratch /root/live2-scratch/l24 (lanes L2 CDP 9342, L4 CDP 9344).
Markers go to rt/run.log; wait on them with until-loops. Background chains die at 30 min: lane runs go in systemd-run units
with ABSOLUTE paths (bash /root/live2-scratch/l24/rt/lane.sh <L> <list>). Lanes: see NEXT 1.

## NEXT (state 05:35 UTC; reports <=5 lines)
1. IN FLIGHT (lane 2, unit live2-b595-2): psui used-mid-1210: used595-mid-priority (js probe l24/b595/js/mid.js: dimension/Line/Select x 13 offsets x 3,
   preselection ids IK vs JHV, then a click at offset 0) + sketch-hover-used-states re-record (dimension click (12,0,10)); gen l24/b595/gen.py.
   Then: write live/psui/used-mid-1210/index.md + probe json, and LAND (psui 05:3x) in worktree 776dfea9 one commit on top of 320a6616:
   live/ of sketch-hover-construction-states, -spline-states, -over-a, -over-c replaced by the 12-10 re-runs (ALREADY WRITTEN, uncommitted, scenarios
   unchanged) + sketch-hover-used-states scenario step 32 -> world (12,0,10) and its live/ from rt/out/sketch-hover-used-states.json (scenario = name).
   land.sh from 776dfea9 folds the queued 320a6616 job. NEVER git reset there.
   IN FLIGHT (lane 4, unit live2-b596-4): qa bk471-sketch-extrude retake (b500/js/skplane-front.js was missing; copied from b471). Convert with
   conv49 + scmeta and land with the above; tell qa.
   Stale sweep: 1 (b593) 22 -> 3 stale; 2 (b594, 04:45-05:25) 22 -> 5 stale (psui 4 hover-*, skasm sk28-trim-drag-through-undo). REQUESTS 05:26,
   owners + lead told. index: live/stale-sweep-1210/index.md (cmp2.json). Sweep 3 next: rest of the 73 candidates in l24/stale-sel.json
   (copy gen pattern from l24/b594/gen.py; compare with b593/cmp.py, copy cmp.json per sweep).
2. QUEUED 04:09 320a6616 (worktree 776dfea9, branch live-takes3-1126): batches 590-592 (15 takes) + the tc586b re-conversion. B585/B587/B586-588
   are on main. NEVER `git reset --hard origin/main` in 776dfea9 while a land is queued (done twice today and restored from the reflog).
   l24/rimfix.py runs before conv49: rim js clicks → {"px"} clicks.
3. DONE 04:15: core approx-knots → live/core/approx-knots-1210/ (knots uniform in a weighted arc length, arcs ×~2.15; core told).
   DONE 03:54: revolve copy-dirs → live/core/revolve-copy-dirs-1210/. Delete the 4 rev591 studios (lane-2 doc 644517511b64134f38edd2ae:
   2cf8ba67, d5ad19d6, 6636d84a, 625bb64e) once core has nothing more.
4. DONE: skasm rim reach (b590 + b592): ~7.5-8 px from the touch point at any radius.
5. Cleanup when bool needs nothing more: in scratch doc 1d70931a, the "bool seed1703 dialog fn/od", "bool sweep 897 dialog/asgiven" and 117 A/B
   studios; the lane-2 "start s*" studios.

## DONE (state 02:15 UTC; lead's queue empty, asked for the next task)
1. DONE: core groups 3/4/6, bool group 5, core loft-direction (00:32) and Mirror dialog (01:11) requests; interaction-feel has no live gaps.
2. DONE: psui top-3 batch 587 (5 takes) and skasm top-3 586/586b plus Mirror batch 588 (6 takes), queued to land 02:0x/02:1x.
   Don't land the stale takes tc586-endpoint-vs-tangent and tc586-rim-offset-from-line (an earlier sketch's snaps spoiled them).
3. Ruling 8e80335d71: build seeds and parity captures through the dialog, or set what its editing logic would (Remove flip, the
   Mirror/Pattern boolean step). Older REST seeds are bannered: bool seed1703, seed1473, shell-2732, sweep-117-897.
OCCT-on-STEP volumes are only a cross-check (30 mm³ off on Replace face 1, 0.17 on curve-pattern Part 8).
Kit (FS-free, FS still 429 at 01:22):
- /root/live2-scratch/aud/g3/cap.js CAPDOC([d,w,e,tag,[targets]]): copy, roll back, and capture the bars before/after
  (globalThis.CAPBASE = output dir). Body = core1210/copykit.js + stepkit.js + cap.js + job; run with nrunpg on CDP 9344.
- g3/py/summ.py <dir> <targets…>: summary.json/md (faces matched to STEP surfaces by box, new/gone faces).
- g3/py/occvol.py: exact volumes = OCCT on live's STEP via `/root/green/noshape batch` (document_create, import_files,
  tab_activate, query_mass_properties). g3/py/probe_summ.py and ldir.js: the loft-direction probe (edit a feature by REST POST).

## /featurescript answers 429 for the account since 12-09 23:59 (still at 00:42). Ping: ~/tmp/live/fsping2.js via nrunpg (CDP 9344)
Lead order 00:3x: don't wait. Use the UI or REST GET/POST (no FS) and ping every ~5 min. FS-free recipes:
- Edge direction: tessellatededges?partId=<id> (per part from GET /api/parts/...). WRONG (12-10, core): point order is NOT the edge direction; use a Bridging curve's edge parameter (revdir.tpl.js). Old note: The point order IS evEdgeTangentLine's
  direction (checked on hunting-knife's 6 edges). Rollback: copy the doc (POST /documents/<d>/workspaces/<w>/copy) and
  delete the features after the bar. rollbackBarIndex is ignored by GET endpoints. Kit: /root/live2-scratch/aud/core1210/copykit.js
  (COPYAT, TE).
- B-spline poles and knots: STEP export via translations (core1210/stepkit.js, parser core1210/py/stepbs.py + dev.py for
  deviations); sketch geometry via GET /sketches?includeGeometry=true.
- Seed builds: /root/live2-scratch/aud/seednofs.js (QC = qClosestTo picks, regions = qContainsPoint, frames from /sketches
  transformMatrix; SKETCH2), e.g. s897r.js.

## Done 12-10 (REQUESTS ticked; told)
- bool seeds 117 + 897 (bool told; live/bool/sweep-117-897-1209/index.md). 117: Shell 4278.1381/28 (ours' Remove direction).
  897: Extrude 1-4 equal ours; Shell 1 45640.2075/18 (6 cylinders, 12 planes) vs ours 45673.45/33; live's Mirror PART defaults
  to NEW (two bodies; ours merges); Shell 2 OK 66771.29; Fillet + Extrude 5 ERROR.
- core 12-09 23:59 revolve edge dirs (live/core/revolve-edge-dirs-1209/): live's JGd runs top -> bottom like ours. Relayed via the
  lead (core was over 200k).
- core 12-10 00:0x approx poles (live/core/approx-poles-1210/): Edit curve 2 d3 6 poles (deviation 0.404 mm); cov2 Curve 5 d3 15 poles
  (0.0124 mm); both at the pole cap.
- skasm told s29 (tc583, d44ee0a1). B581/B582 done earlier (psui/skasm told).
- skasm 12-06 16:04 thin sweep side (live/skasm/sweep-thin-side-1206/): +Y inside 2827.43, -Y outside 3455.75, matching ours'
  rule; live's Thin sweep takes the region in wallShape. skasm told.
- core 12-06 07:29 3D-path sweep surface (live/core/sweep-3dpath-surface-1206/, cpcurves Sweep 6): rational bicubic 7x30, v knots
  doubled every 1/16 up to .75 then .875, v runs against the path. Relay to core via the lead (core over 200k).
- B585 (queued 6b73f9643a): ks585-s-toolbar-pointer (psui told: S at pointer +10/-30 everywhere; with Fillet open one Esc
  closes both) and sketch-insert-dxf-select-row (qa told: the row pick and ✓ insert 5 entities). scon.js read OFF.
- B581/B582 REQUESTS rows got their Done lines (psui 22:15, skasm 22:27).

## Next
- REQUESTS: every row is answered (scan 01:0x). Keep pinging FS; nothing waits on it now. Delete the scratch studio "bool sweep 897 asgiven"
  and the 117 A/B studios in scratch doc 1d70931a6c3412ae5a4ec58a when bool needs nothing more from them.
## Landed / queued since 752a6bf377
- 4d4626f264 B578-B580 (11 takes, qa + psui told): Fillet keeps preselected faces/edges, drops vertices and edge points (the earlier
  "edge dropped" was an Edge point); hover in dialogs = boundary lines #ffc685, field items change nothing, focus and Measure change
  nothing (Measure closes when a dialog opens; [ doesn't reopen it); imports: one notice at a time (14.0 s, 18.9 s, gone 23.9 s).

## Open REQUESTS (scan 22:0x)
- Every row since 12-08 18:00 is ANSWERED (sf468 retake 12-08 15:25, bool seed 18 12-08 18:19, the handoff listed them by mistake).
- qa 12-08 08:2x: all takes exist; the last three are the B578 items above.

## Landed / queued this session (land.sh queue; the lead reports results)
- 6db8cbf8 B574 dc574-dbl-selected-unselected (psui told): press 1 then the double-click: unselected face → selected → nothing;
  selected face → deselected → nothing; unselected edge → selected → nothing; selected edge → deselected → selected again.
- 6c7d30e5 B575 sk575-* (skasm 17:38): the line start snaps to the circle centre only on the centre's row/column on the far
  side from the rim; a rim on the row is neither needed nor enough.
- B573 constraint-glyph takes, runner steps only (kit l24/b573/gen.py: `real`, `z4lines`; scenes off the origin's row/column,
  endpoints ≥2.5 mm apart, points in one Point tool run): cg573-place-{lines,curves,points}, cg573-act-{hover,click,shift,
  delete,rclick} (aimed by live px + ours_on constraint_glyph), cg573-stack, cg573-lines-z4-collision (PAR/PERP tiles overlap).
  A stack at z4 shows no collision (all glyphs on L1): dropped.
- B576 Helix geometry: 13 hx496 takes retaken, notes + docs/parity/helix-depth-live-1202.json carry the REST curve.

## How to read live geometry while /featurescript answers 429
- Wires (helix, curves): GET /api/parts/d/w/e?includeWireBodies=true lists them (bodyType wire); then
  /api/partstudios/d/w/e/tessellatededges?chordTolerance=0.000001&angleTolerance=0.01&partId=<id>. bodydetails and plain
  tessellatededges leave wires out. Reader: l24/b565/js/helixrest2.js.
- Solids: bodydetails + massproperties (seed 30 pattern, live/bool/seed30-chamfer-1209/b30.js).

## Account settings
- Ticking Show constraints inside a take persists to the account: it read ON at 21:38 and was reset OFF (~/tmp/live/scon.js
  via nrunpg.mjs CDP=9342). Run scon.js after every sketch batch (ruling 76ad9cf2ae).
