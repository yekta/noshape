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


0000. lead 23:0x everyday sketch seeds DONE (gens l24/sk11/gen11-15,18 + inline; an.py prints shots' state):
   B1 LANDED e7ea8db85c: ev1211-{dim-label-drag,dim-dblclick-edit,dim-driven,angle-dim-two-lines,trim-circle,
      offset-one-side-of-triangle}-undo-redo + boundary-surface-new-edit-reedit retake (s4: V profiles focused).
   B2 QUEUED 3f38aa60: ev1211-{offset-closed-loop,extend-to-line,split-line,use-edge,spline-interior-point-reedit-drag,
      text-edit}-undo-redo. B3 QUEUED 4eee1655 (stacked on B2): ev1211-transform-{move,rotate}-undo-redo. qa told B1/B2.
   Live facts: a dim label move is its own undo step; undo after a typed angle leaves the dim unvalued; Offset adds one
      side per click (Enter = picks, default 5 mm; a typed 3 before Enter ignored); spline interior fit point drags ONLY
      after ✓ + re-edit (same session: nothing, no handles); text reopens via right-click > Edit text (dblclick: nothing);
      account Text remembers Tinos/Bold/Italic. Transform (n view, line (5,5)-..): triad at the line start px (1101,501),
      y shaft (1101,462), scale handle ~(1166,436) (NOT rotation), ring on X axis 29.7 mm out px (1209,501); drags only
      preview; the empty click / Enter don't apply in n view; the sketch ✓ does; Part Studio undo removes the new sketch.
      Re-editing a sketch changes the view (zoom), so handle px from a fresh sketch don't hold there.
   NEXT: more sketch seeds; new REQUESTS as they come.

## moved from live2.md 12-12 02:0x
000. lead 22:5x TASKS DONE 23:01:
   1. Sketch patterns LANDED 769b4af13e: ev1211-sketch-{linear,circular}-pattern-count-undo-redo + spline end-point drag.
      The gesture: select, tool, then double-click a canvas label, type, Enter (still a preview); a click on empty canvas
      (px 700,250) commits. Linear: labels dir-1 count (1256,595), spacing (1130,558), dir-2 count (1149,396). Default 3 x 25 mm
      along x; 5 = 5 circles + a construction line, 5 constraints. Circular: count label (1196,511), default 3 about the origin;
      6 = 6 circles + a construction centre point. sc194: a click on the seed selects only the seed; an instance click adds
      that instance alone. Escape didn't clear the sketch selection there. Gens l24/sk6/gen10.py, probes l24/pat2.
   2. skasm REQUESTS all Done: SKETCH-HOVER-STATE-GAPS -> live/skasm/sketch-hover-state-gaps-1211 (kit l24/hg, normal view
      needed: in iso the VERTICAL tile ate the (46,20)/(50,10) clicks); DIM-LABEL-BOX-ISO -> dim-label-box-iso-1211 (pixel
      hover scans l24/dl); LINE-THROUGH-ORIGIN -> line-through-origin-1211 (live draws it 3/3); TX466 retaken, queued.
   3. Spline through-point drag still unexplained (not retried this round). NEXT: more sketch seeds; new REQUESTS as they come.
0. lead 20:3x TILE TASK DONE 20:45: 13 seeds ev1211-tile-* queued 3a85debc (gen l24/tile/gen4.py+gen5.py, live.py = about texts);
   table live/skasm/everyday-sketch-1211/tile-1211.md. Pick box = drawn 20x19 tile + 5 px each side; tile beats line/point
   under it with no tool, Trim, Offset (click selects it, no trim/offset), Line (lights, click starts nothing); tile drag
   moves it (no undo step); entity drag hides tiles while held, view rotate does not. skasm was >200k: routed via lead.

000. lead 19:4x TASK DONE 19:48: (1) 30 orphan Chromes stopped by exact pid (lane browsers kept: prof2 2483700 = 127.0.0.1:9342,
   prof4 2483705 = :9344; their tabs = .tab2/.tab4). (2) "axis band" DISPROVED: no band (live/skasm/everyday-sketch-1211/band-1211.md);
   dead spots are constraint tiles (~20 px) over a line in sketch edit only; numbers sent to skasm. (3) 6 Boolean/solid seeds
   ev1211-{bool-union,bool-subtract-keep,bool-intersect,split-part-by-plane,shell-two-faces,extrude-remove-up-to-next}-undo-redo
   queued bcec7a32 (gen /root/live2-scratch/l24/bool/gen3.py; shots live/bool/everyday-bool-1211); qa + bool told.

## moved from live2.md 12-12 03:xx
0000. DONE 12:10: capture round 12-10 11:1x (all told, REQUESTS Done lines; pi193 already answered, skipped per lead).
   - core: live/core/loft-knot-rule-1210/ (kr.body.js; poles.txt from ~/tmp/live/kr/poles.py), fill-plate-scale-1210/ (fa.py/grid21.py
     copies), isocline-list-1210/ (ui.body.js; its restore click failed: rollback restored by REST rollbackIndex 16 = end). Then
     core's LOFT-T2P-FIELD → live/core/loft-t2p-field-1210/ (field.body.js rewrites sketches #108/#109 via REST on a doc copy; 3 cases).
   - bool: live/bool/shell-gate-1210/faces-1210b.md (+ topo.py, arclen.py: true CIRCLE/ELLIPSE arc lengths from the EDGE_CURVE sense).
   - skasm: live/skasm/batch-1210b/ (l24/sk1210b gen.py, gen3.py, summ.py). Text box: click lines away from end vertices (JIY/JIc snap).
   - qa: live/qa/caps-1210/ (l24/qa1210: gen.py adds reads after every action; js/rest.js = in-page REST incl. wire bodies;
     js/draglog.js = a held drag logged per move). Live's sketch Transform drag is preview only (model changes after commit).
   - Unit live2-lk4-2 ended 10:04 after 5x 429; restarted 11:2x (same command, 5 tries every 30 min).
   - psui (12:46, REQUESTS Done; psui >200k so not messaged): live/psui/sel27-order-1210b/ (l24/sel1210b), live/psui/elevate-range-1210/
     (l24/ec1210: Target degree accepts 2..15; after one Edit curve the toolbar split button reads "Edit curve", not Helix's menu).
   Next: ask the lead; cf-spur-gear re-time on 12-13.
000. DONE 11:10: psui x4 (REQUESTS 11:10; psui + lead told):
   - live/psui/face-under-edge-1210/ (l24/hd1210/gen.py + summ.py; takes hd1210-*). Rule: the face drawn at the cursor pixel;
     Fillet: a vertex click toggles the visible edge at the pixel. Two-blocks/block starts: no doc_tab click for block (it opens a different
     "Part Studio 1"). run.mjs: dpx targets take keepTag:true to read the hover ids (opt-in; backup ~/tmp/live/hd/run.mjs.bak).
   - live/psui/rotate-rate-1210/ (rot1210-free-rates, rot1210-diag): 0.5705 deg/px both ways, screen-space trackball.
   - live/psui/note-ruler-1210/: ours via tools/ui-parity/run.py --app /root/green/noshape on own Xvfb :131 + import every 2 s (app ignores
     "shot"); ~/tmp/live/nr/run.sh. Live = the 11-19 montage top. Measured by script (no PNG reads).
   - live/psui/sel27-order-1210/ (sel1210-other-rows + pre.js: hover each Select other row, read the preselection).
   - qa (11:0x): live-regen.json keeps the faster live time; re-time cf-spur-gear about 12-13 (958 ms custom feature: std change or load?).
00. DONE 09:59: live speed refresh → live/speed/refresh-1210/ (33 slower-than-live docs of the 12-09 nightly; median of 3 fresh copies,
   rt1210.mjs via unit live2-spd1210 on lane 4, cmp.py → table.md/refresh.json). >15 %: cf-spur-gear 720→2196, pulley02-maxwell 32→42,
   c2-helical-sweep 40→50; bool, qa, lead told; REQUESTS Done. qa's five skipped: cli-* have no live copy; hat8/hat15/hat15b/dock are the
   user's private docs: NEVER upload/open them in Onshape or copy them beyond vibe2/local (lead 12-10). Next: ask the lead.
0. DONE 09:06: capture round 12-10 (core, bool, skasm, 3 each; all told, REQUESTS Done lines).
   - core: live/core/loft-t2p-1210/ (REST copy of the transform doc, #110 as-is / end Free / start Free), fill-algo-1210/grid21.json
     (grid21.py), FILL-SURFINTRO = group4-1210 (already there).
   - bool: live/bool/shell-gate-1210/ (STEP import + Shell via REST in a scratch doc, deleted; shell.body.js). Note: live has no seam edges.
     STEP upload through nrunpg must build FormData inside the page (__page.evaluate); a Node FormData gives 415.
   - skasm: live/skasm/batch601-1210/ (lane 4 takes b601-*). skcons.js (js step) reads the constraint refs from
     sf.attributes.featureMsg.constraints (the in-page constraint objects carry no refs).
   - Unit live2-lk4-2 (loft-knot FS retry, lane 2 REST, every 30 min) still runs; restart it if it ends on 429. Lane 2 = REST, lane 4 = UI.
1. DONE 08:08 (lead's 07:5x list; asked the lead for the next item):
   - core FILL-ALGO parts 1+2 → live/core/fill-algo-1210/ (STEP-only kit in l24/fill1210: build*.js + fa.py/fa2.py, scratch docs deleted).
     4-sided G0 = exact Coons, else trimmed d3x3 plate. G1/guides → plate (live warns at incompatible corners). Holes on a cylinder → exact cylinder.
   - psui sphere readout → live/psui/sphere-readout-1210/ (takes sph1210-*, l24/sph1210). Exact sphere reads Radius, hemisphere Diameter;
     msr400 (axis 4.5 nm off the centre) reads Area. psui is past 200k, so it has the REQUESTS line only. In-take REST needs Accept
     application/vnd.onshape.v2+json (plain json → 400 "Error processing json").
2. WAITING: core LOFT-MID-KNOT (REQUESTS 06:00): /featurescript 429 since 06:28. Unit live2-lk4-2 retries every 30 min (lane 2, doc 060c0461,
   cfg l24/core1210lk/lk.cfg.json -> lofts.json). On success: index.md with v knots/areas per case to live/core/loft-mid-knot-1210/ + gen.py, cfg;
   REQUESTS Done; tell core. Don't REST lane 2 while a batch drives it.
3. QUEUED a66d83b8 (worktree 776dfea9, carries 2a7ca76c7e): re-pins of construction/spline/over-a/over-c/dimension-states/hover-face/used-states
   (psui), sk28-trim-drag-through-undo + sk36-trim-dimensioned-line (skasm), bk471-sketch-extrude (qa). NEVER git reset in 776dfea9 while queued.
4. DONE: stale sweeps 1-4 (live/stale-sweep-1210/, cmp*.json): 85 re-run, 10 end-state changes + 2 hover-only (sk35-tangent-arc-drag-arc,
   sk36-trim-circle-diameter, offered to skasm as re-pins; runs in rt/out/st-<name>.json). Cause: the 12-08.10 recorder's walked path
   (ruling 7eda2b2e77); psui/skasm replays walk too. Sweeping stopped (lead 12-10).
   Lanes signed out at 06:27: re-login with `bash /root/live2-scratch/bin/relogin2.sh <2|4>`; check tabs on /signin before trusting a run.
5. (DONE 12-11 02:23) Cleanup: the 4 rev591 studios (lane-2 doc 644517511b64134f38edd2ae: 2cf8ba67, d5ad19d6, 6636d84a, 625bb64e) once core is done; bool scratch
   (doc 1d70931a seed/sweep/A-B studios) when bool needs nothing more.

