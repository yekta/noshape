# live2 handoff archive

## Moved from the handoff 12-12 00:08
00. NEXT: more everyday-sketch seeds (not yet: sketch linear/circular pattern: the tool activates and takes the selection,
   but no DOM panel and no pattern on Enter or drag (probes ev1211-zprobe-pattern-dom{,2}, l24/pat), so the gesture is
   unknown; spline through-point drag: the drag at (15,15) changed nothing (seed dropped)). Gens l24/sk6/gen6/7/8.py; an.py.
   DONE 21:53: ev1211-{equal-two-circles,construction-toggle,centre-point-arc,coincident-point-on-circle,tangent-line-circle,
   perpendicular-two-lines}-undo-redo queued (lane runs 21:3x-22:0x). Earlier: 6 sketch seeds 86f48a16 + mirror 51615dbf.
   lead 21:0x DONE: empty-query look -> live/psui/empty-query-1211.md (an invalid active field now has a red label, (170,37,45);
   only Sketch plane newly invalid; Tools/Faces to remove/Extrude faces were "error" since 12-08 with no look change); lead told.
   lead DONE: dc570-block/plate retaken (repo seeds had no js; live outs re-recorded) landed 2a725e8c98.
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


0000. lead 18:2x TASK DONE 19:28: runner gaps + 6 Part Studio flows. Queued fb4c0a34 (6 psui seeds ev1211-{extrude-up-to-face,
   fillet-edit-from-list,chamfer-two-distances,hole-on-sketch-point,linear-pattern-feature,mirror-part}-undo-redo; offset seed
   replaced by ev1211-offset-side-dim-edit (5 -> -8); trim seed with a 2nd click trim) and cfcb0300 (ev1211-slot-length-dim-undo-redo).
   Findings (live/skasm/everyday-sketch-1211/index.md, live/psui/everyday-ps-1211/index.md): trim/offset failures were clicks on constraint
   tiles (first read as an X-axis band, disproved 20:xx); runner unchanged. Extend dead with real input (no seed).
   Slot: arc centres + centre line never preselect under Dimension; arc to arc works. Hole: click the circle's centre vertex
   (Sketch 2 from the list errors "Missing Vertices"). Feature pattern of the boss needs Reapply features.
   CAMERA: live shipped webgl.7b164b2a… ~19:15 (between 19:05 and 19:20); /root/live-pw/nav2-webgl-url.json col updated 438348 -> 442509 (old copy
   ~/tmp/live/wgl/). Symptom of a stale col: every sketch_point/face/edge step "reading 'camera'". Recompute: index of
   'zoomOnMouseWheelScroll(e){e.preventDefault()' in the bundle (performance resource entries list its URL).
   Then: tell qa ce028be9 (if not yet), report lead. Stray: 17 orphan Chrome mains per lane profile (ppid 1) -> lead only.

