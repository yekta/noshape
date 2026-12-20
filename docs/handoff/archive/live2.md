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

## ev1212 batches 4-14 (moved 12-12)
   BATCH 4 (rs24/gen24.py) QUEUED 244eb23a: revolve-partial-{90,flip}, shell-{thickness-outward,hollow}, hole-counterbore
   (Hole type = {"tab":"Counterbore"}, not a dropdown), fl-delete-feature. Hollow needs a part click (Parts to hollow).
   Account now remembers Counterbore.
   BATCH 5 (b25/gen25.py) QUEUED cc5d734d: plane-offset, move-face-offset, draft-angle-flip, part-{rename,hide-undo,appearance}.
   Hide on a part IS an undo step.
   BATCH 6 (b26/gen26.py) QUEUED: sketch-edit-{add-circle,cancel-no-undo}, extrude-edit-undo-in-dialog, fillet-escape-no-undo,
   fl-insert-at-rollback. OPEN: ev1212-fl-copy-paste-feature (row click, mod+c/mod+v) pastes nothing, with CDP keys AND
   real X keys ({"do":"key","os":true}: run.mjs OS-key option, backup uip/run.mjs.bak-oskey; Chrome had X focus); no Copy
   in the feature menu. Lead retry 02:3x: clipboard permissions granted (b26/grant.js), real keys: still nothing; REQUESTS
   "FEATURE-COPY-PASTE" written, closed.
   BATCH 7 (b27/gen27.py) QUEUED e6d150df: part-delete (opens a Delete part 1 dialog, ✓), extrude-depth-{expression,inch},
   extrude-enter-commits (Enter does NOT commit), extrude-edit-cancel-no-undo, fillet-radius-expression.
   BATCH 8 (b28/gen28.py) QUEUED afd1c9bb: fl-roll-to-here, fl-delete-sketch-with-dependents, fillet-edit-remove-edge (row x;
   edge clicks in an edit hit the fillet face), extrude-new-part (a part-face region flips New -> Add), fl-edit-menu-escape.
   Dropped: ev1212-sketch-dimension-edit (d + 2 clicks made no dimension).
   BATCH 9 (b29/gen29.py) QUEUED 69660829 (+ text fix): chamfer-distance-angle (resets type to Equal distance at its end),
   circular-pattern-part, extrude-surface, delete-face-fillet. Dropped extrude-thin (Thin tab kept/cleared the region
   run to run).
   BATCH 10 (b30/gen30.py) QUEUED: fl-sketch-show, part-hide-other-parts, plane-hide (visibility = undo steps),
   plane-offset-from-menu, part-isolate-escape (Isolate panel, no step). Menus (zprobe-menus-b30): sketch row has
   'Copy sketch', part row 'Copy Part 1' + 'Copy here…', plane row 'Offset plane…'/'Hide all planes'.
   BATCH 11 (b31/gen31.py) QUEUED c75158156e: sketch-copy-paste-new-sketch (real ctrl+v pastes in a sketch: at the cursor,
   selected, Transform tool on), part-copy-here (Transform 1, Copy part), part-hide-all-show-all, plane-hide-all-planes,
   sketch-show-all-sketches, boolean-subtract-undo-redo. Lead 12-12: keep going, Part Studio + Boolean seeds, ~6 a batch.
   BATCH 12 (b32/gen32.py) QUEUED ebf9820a34: boolean-union, boolean-intersect, linear-pattern-part, linear-pattern-count-3,
   mirror-part (merges into Part 1). Dropped sketch-copy-paste-line-in-sketch: the line click selected nothing, yet ctrl+c/v
   pasted a whole rectangle (sketch clipboard maybe account-wide); retake with a box select.
   BATCH 13 (b33/gen33.py) QUEUED 54e762bd2b: split-part-by-plane, thicken-face-new (face pick flips New→Add),
   thicken-mid-plane, hole-simple. Dropped transform-by-line (edge in 'Line or points' = 'Missing Edge point', commits
   in error) and the box-select sketch copy retake (selection 0 again, yet ctrl+v pasted a whole rectangle: the sketch
   clipboard persists, maybe account-wide; parked). Probe zprobe-dialogs-b33: Split/Thicken/Transform field labels.
   BATCH 14 (b34/gen34.py) QUEUED de3d4a2fdb: revolve-full, extrude-up-to-face-plane, extrude-remove-up-to-next (Solid
   tab clicked: Extrude had remembered Surface). Chamfer-two-distances held: retake with a Chamfer setup.
   STICKY DIALOGS (lead 12-12): every seed opening Text/Fillet/Chamfer/Hole starts with a reset SETUP (defaults: Text Open
   Sans, Bold/Italic off; Fillet Edge/Circular; Chamfer Equal distance; Hole Simple, default size), shot "setup". Only a ✓
   changes the remembered value (Escape doesn't). l24/cu/setup.py has SETUP_TEXT (Text box, ✓, sketch cancelled); runner
   patch (bak run.mjs.bak-texttoggle): {"checkbox":"Bold|Italic","set":b} works on the Text toggles. SETUP_CHAMFER,
   SETUP_FILLET, SETUP_HOLE also in setup.py (each: values, an edge/point, ✓, mod+z, shot 'setup'; block / hole-sketch start).


# Moved from live2.md 12-12 17:5x UTC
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


### live2 12-14 01:27 Done (moved from handoff)
- Done 12-14: skasm 6 blocking takes (ew/ex): an on-line hover AWAY from the middle wakes PARALLEL (3.99/6.5/~10 deg
  yes, 15.4 no); moving off a 40 px line's end does not; VERTICAL reach left 2.0 yes/2.5 no (right 1.5/1.75);
  HORIZONTAL below 2.0 yes, above 2.0 no (ev "1.78 below" was really ABOVE); drag snap straight left 2.0 yes/2.5 no;
  midpoint-wake point + line = one undo step, a 2nd line reuses the point. psui retakes (c127-c129): empty click
  clears a mixed face+vertex+point selection; Escape with an in-dialog menu closes menu AND dialog; an empty click
  dismisses it keeping the dialog; vertex Section view only with a face selected. Preselection (c124-c126): an
  edge-middle click = MIDPOINT (dropped by every dialog); Fillet/Chamfer take edges+faces, Shell/Extrude faces only,
  Hole takes nothing on the block and lights nothing. Hover (c130/c131, ey/ez): Boolean lights whole parts; picked
  parts/sketch items/labels never hover; a feature/part row selection stops face hover; no hover under an open menu.

## moved from handoff 2026-12-18 02:2x (12-17 state)
- RECORDER (lead 12-17): uip/run.mjs appends each step to <out>/<name>.jsonl (flushed), SIGTERM writes <name>.partial.json,
  RESUME_FROM=k reruns the seed's setup_steps then steps >= k (same .jsonl); c302/merge.py <out>/<name> joins them. Backup /root/live2-scratch/tmp/run.bak-1217.mjs. Verified live (jsonl == json 166/166; SIGTERM partial written).
  offset +30,+30 off the axes; place points <14 px from geometry/axes skipped: a no-dim click + Ctrl+Z undoes GEOMETRY). Readers c271/sweep.py <name|path>,
  geom.py/look2.py (preview px), zlook.py (placed look at a zoom k=1.0595^ticks). Ours: vibe2 ~/agents/live2-keep/rp.sh NAME seeds (slot; green be9353bf),
  outs ~/tmp/live2/<NAME> -> ~/tmp/live/ours/dim1..3. QUEUED (2 takes each, put-*.json): linea, lineb, look, circ, ang, pl, flip. SENT skasm 5 rows
  (+ placed-look addendum; flip via lead, skasm >200k): ang opposite quadrant live 315 reflex vs ours 45; arc+own ends live refuses with message, ours
  valueless LINEAR; point->line past the line live perpendicular, ours nothing; look px (placed: ext gap live 8-9 vs ours 4.5, overshoot 3.6 vs 5.5,
  arrows 7.6 vs 8.5 wide, text 4 px left + darker); flip: live always draws dim line+arrows (never flipped, line runs under the whole text -31..+22 px),
  ours no dim line/arrows at 15-31 px. Matching: line always ALIGNED; pp H above/below x-span, V beside y-span, aligned inside box/corners (ours same).
  ALL 9 dim pairs + rectsel, plx, ibjoin-1/-2/-3, midorg-a/-b QUEUED (put-*.json in c271/c272). IB answer sent (lead relays; ruling: majority
  behaviour on rest, no delay): jump -> MIDPOINT; walk along the line 0.4-1 px off -> Origin usually (3/4); exact hit -> MIDPOINT; rested point beats it.
  rectsel: live tiles always OUTSIDE a small rect, Shift+click top midpoint ADDS the edge (sent skasm). plx: off-axis point->line always made.
  NOW 14:1x 12-17: RECORDER FIX (uip/run.mjs .bak-1217-stale): sketchState reads solved line/point/circle/arc geometry from
  sf.attributes.dragDisplayDataMessage.entityData and a #variable dimension's shown value from its ui element (stored model is stale after a
  var change + reopen). Stale scan l24/c282/scan.py: only dr-b (f3752a14) + flow (520bfd5c) were stale, both retaken; qa told. QUEUED too:
  keysel 95ecb979; skasm 12-15 rows 7cf4cb9c (REQUESTS answered: sc194, follow-ups, jj, hexdrag). TODO: land toolsel (6-tool retake on L2,
  unit l24-l2ts) + sweep-pre t1/t2 (c283; psui via lead). REQUESTS 10640: plate-hole retake now draws the circle (15.05,10.28 r3.97); groove + --chk takes running (l24-r1212, c284): compare, re-land (PUT_OVERWRITE), answer row.
  goff-place/-del/-jump QUEUED 12-17 (c268 gen6/7/8, place2/fit/del/jump.py, put-gpl/-gdel/-gjump.json;
  skasm + lead told). OFF row: after a WALK the nearer glyph centre sits ~40 px (35-42) on the perpendicular to the last move, screen-up side (vertical:
  down->left, up->right), -20..+9 along; after a JUMP mostly ~40 px straight above (3 outliers, history-dependent). Glyph click leaves the selection empty; Delete removes
  that constraint; right-click = glyph menu (Show all … Delete sketch entity); off the row the click takes the circle. QUEUE EMPTY (asked lead 02:1x).
  DONE 00:1x 12-17 USER GLYPH BUG capture queued 8ea52df016 (hm1216-gconc + -gconc-glyph, c268 gen/gen2/an/tab.py; lead relays to skasm): ON glyphs
  fixed left of the circle (outer Concentric, inner Equal), never move with the pointer; OFF hover shows the glyph ~39 px above the pointer. Seed
  lessons: block-boss boss top needs shift+5 first (Front plane covers it) and NO n (n looks from below); draw the Equal partner AFTER the dimension, smaller.
  DONE 23:0x psui probes queued fe4b7d7b2b (hm1216-lkind/-lmid/-lmid2, c267; psui + lead told): a 3D click at a sketch line's midpoint picks its
  midpoint POINT (getType 9; state.js reports EDGE owner null: reader mislabel), elsewhere the line; on a selected line a midpoint click removes the line
  when the pointer comes along it, adds the point when it comes from elsewhere. Live: Escape does not clear a 3D selection; an empty click cleared 1 of 5.
  l24/c262 (gen.py cases -> body.fs; bin/lkapi.mjs REST via lane page). Scratch doc ed7bc3ac (keep until core is done, then delete).

## moved 12-18 09:2x
- DONE 12-18 00:1x: dimslope2 ef7b0b18, hovreach e6ed6281 (hover reach = pick reach; pick+Esc then 1 px stays unlit), selhov+sktface 6350968d
  (psui, qa, lead told; qa scores all via unit qa-uis1218a). Lane docs: 123 leftover take copies deleted (bin/delcopies.mjs, start empty/block/... Copy N).
- DONE 12-18: escdist b431e426 (after Dimension pick+Esc the line stays unlit until the pointer has LEFT its reach; along it never; psui told, =
  its psui-dsq rule). spldrag a-d f744efb4 (end-point drag moves only that point; other fit points + both stored derivatives kept; knots centripetal,
  handles = P0+D0*h1/3, Pn-Dn*hn/3 to 0.001 mm; skasm told; skasm may ask lead for ARM-drag seeds (s101 moved inner points)).
- DONE 12-18 psui 12-17 21:10 row: 2c9c47be95 (ext6 TANGENT r 3.6995; parx PARALLEL; parx-hid1 none) + 2ff71d6197 (parxr routed round: none). Rule: another
  sketch's line is a reference only once hovered. psui told; REQUESTS answered. DONE core impeller #38 (FS evaluate still 429 -> custom feature via REST:
  bin/impfs.mjs + l24/c315/imp-feature.fs, results in the part DESCRIPTION; live/core/impeller-fillet-1218/index.md): step5 13 faces 441301.157 evVolume,
  fillets 6a/6b (overflow off AND on) all FILLET_ADJOINING_EDGE_NOT_FILLETED; answered core.

- DONE 12-18 10:0x: hovcomb all 6 takes queued: sk t1-t3 + ps t3 ee6d068f9f, ps t1/t2 d2b4ac1bd9 (c325/fixok.py dropped the failed P4 'button ok'
  step in each ps take, backups *.withok; P4 transparent face preselects 10-245 ms). psui scores. hm1218-linelit t1=t2 f05db79580 (c328/gen.py,
  c328/sum.py): under an ACTIVE Line tool no model face lights, mid-chain or after Escape + l (Escape ends the tool); psui changed ours to match.
  REQUESTS rows 06:11, 06:57, 07:24, 07:30, 07:35 answered. Note: a step's sketch tool is state.sketch.tool (not state.sketchTool).
- DONE 12-18 12:4x: hm1218-snapprio t1=t2 9f153b1817 (c329/gen.py, sum2.py, tab.py <out name> = per-cluster table; read-only inference hook
  c329/js/infarm.js + infwrap.js, wraps getInference on the prototype; reads/waits/shots/keys quick (3893 steps ~72 min). Snap reach ~8-10 px; first
  candidate held past the midpoint (~6-7 px at fit); model vertex beats a sketch MIDPOINT; clicks/drops take the lit one. skasm + qa + lead told.
  ta1218-vert a-h,f1-f6 x2 1c2174ca52 (c330/gen.py, vs.py; skasm SKETCH-TANGENT-ARC-END-VERTICAL): VERTICAL kept from (38,8) (any rest), dropped
  via (38,10) (straight or swept); lead relays (skasm >200k). L2 signed out ~10:50 (broke t1 run 1): relogin2.sh 2. closeextra is /root/live2-scratch/bin.

- DONE 12-18 13-14h: ta1218-vert f7-f26 one-take splits (b7c866ef42 9ecb273b53 56250e969a 6d44b125de): VERTICAL kept if 1st move <~19 px or its arc
  sweeps ~87-101.5 deg (skasm has it). thinreach-rb t1+t2 (true 1 mm rebate, c324/genrb.py) in 9ecb273b53. core impeller #31 -> live/core/impeller-ex31-1218
  (c332, FS at rollback). ev1215-probe-config-switch-undo-button-2 retaken (ba74d40dd6; old take hit the tab bug). Recorder docui.js fixed (RECORDER 12-18.1/.2):
  off-screen doc tabs scrolled in; doc_tab 'Part Studio 1' -> the run's copy first (lane 4 doc has its own 'Part Studio 1' tab).

## moved 12-18 19h from live2.md
- DONE 12-18 05:1x: skasm ARM SEEDS 294237b7 (hm1218-armdrag2-*; arm points INTO the curve, tip = end - D/(3(n-1)); arm middle = JFF;
  drag moves end ~10 mm + start/inner points + start derivative; skasm told; REQUESTS l.11034 answered). Old hm1218-armdrag-*/armscan: never land.
  psui 05:01 facelit fd16e1dc (Line tool: faces light only after a line is drawn, jump or walk; lead relayed to psui; REQUESTS answered).
- DONE 12-18 05:46: skasm PATTERN-EMPTY-CLICK-MANY 67335031 (hm1218-patclick-{a..f}--t1/t2, c320/gen.py ONLY=<letters>; t1 = t2 all;
  skasm + qa told (qa-uis-zpat1218); REQUESTS answered). Empty click commits for a rect (nothing / `3` / `3`+Enter) and an L chain; does NOT
  commit for circle + line (`3`+Enter or nothing). Enter never commits. Two disjoint lines untested (offered to skasm).
- DONE 12-18 06:xx: patclick g (two disjoint lines COMMIT) 7b31f79b; skasm rule = a circle in the selection keeps it open. REQUESTS hygiene: 14 live2
  answers tagged ANSWERED + dimslope row answered (backup /root/live2-scratch/REQUESTS.bak-1218). LASTVAL 74ac7ff9 (c323/gen.py, sum.py): Fillet radius +
  Chamfer distance remember the last OK'd value PER ACCOUNT (reload, other doc, other Chrome; cancel not kept); Extrude depth 25 / Shell 2.5 don't. psui
  builds it (app-wide pref), core told. sticky.py: seeds with "sticky_cross_lane": true pass on L2 (lastval otherdoc only; backup sticky.py.bak-1218).
- 12-18 06:5x L4 was signed out (401, runs end in 1 s): bash /root/live2-scratch/bin/relogin2.sh 4 fixed it.

- DONE 12-18 15h: thinreach-rb t1 retaken with hlogs before the right-clicks (qa; wall+step preselect edge JHV); hm1218-mface-menu t1/t2 (psui,
  c334, 94c56a72c4: moved face/edge/top menus all 'Edit Extrude 1…'). Recorder: docui clears __nav2vc on doc_tab (12-18.3, stale camera after a tab trip);
  run.mjs logs per-move times in step.mt (12-18.4, psui).
- DONE 12-18 19h: hm1218-boxwin t1/t2 QUEUED 34eb2b88 + boxwin-corner t1/t2 QUEUED ae7f9dea (psui told; c335 gen.py/gencorner.py/sum.py/js/topo.js).
  Rule: a L->R window takes edges+faces wholly inside, hidden or not; s50's JHh = box corner on its projection. Live Escape keeps the selection: clear with Space.
  First boxwin takes (Escape-only clear) kept in c335/bad/.

- DONE (09:1x 12-18) hm1218-glyphs t1/t2 60f4f5cc90 (qa scoring; skasm replays). hm1218-thinreach t1=t2 8949eff5ad + text fix cc64dca6e2
  (psui: hovered JIB = the outer rim EDGE, not the cone; 'rebate' collapsed: (50,1) snapped to (50,0), Extrude 2 lowered the whole top 1 mm). psui + qa told.
- DONE 12-18 09:2x: bool 34128 case B (c326/b.mjs; live bool/shell-fuzz-1217 "34128 case B"): 83 faces, evVolume 3175.141, spline JFG + offset JGG at
  the hole (20,-20); STEP /root/bool-scratch/live-steps/34128-result.step; bool told. 09:37: psui first-studio row (live view/first-studio-1218, c327):
  Create > Document first studio fits 243.974 mm = added tab; 247.877 = the recorder's doc-new TEMPLATE copy (uip/template.json "live2 uip template mm",
  Top plane +-75 too; cause unknown, psui: not needed); camera hook ruled out (wheel notch undoes exactly). psui fixes replay starts (P3).
- DONE 12-18 10-12h: hovcomb (ee6d068f9f, d2b4ac1bd9), linelit f05db79580, snapprio 9f153b1817 (c329: tab.py, infarm/infwrap read-only
  getInference hook; quick reads), ta1218-vert a-h,f1-f6 1c2174ca52 (c330/gen.py, vs.py). L2 sign-out: relogin2.sh 2; closeextra in live2-scratch/bin.
- DONE 12-18 18h: hm1218-vars a-e t1/t2 QUEUED ab5b3dba (with a/b/c; t1=t2). d: 2 sketches share VS #w (box 0..80x0..200.55 -> 85 wide). e: bar above #w:
  row menu 7 rows (no Rename), dblclick no dialog, '#w' in a sketch above it offers only 'New variable…', dim keeps 39.928; qa queued scoring (varsA/B).
- DONE 12-18 21h: hm1218-vperp2 + hm1218-wake + hm1218-patdir-1..6 QUEUED 9694252e (t1=t2; c337/c338/c339 gen+sum+put.json; skasm, qa, lead told).
  vperp2: PERP iff start edge lit at the end: first line after opening a sketch (live doesn't clear the hover) or end <=9.9 px from the edge;
  else V/H (camera, length, in/out don't matter). Lines <7 px make none; mod+z with nothing to undo drops the sketch plane (c337/bad v1).
  wake: 1 move + 400 ms rest doesn't wake A (no PARALLEL); passing over A (f) does. patdir: direction from leftmost point, tie lowest, 25 mm +x.
- DONE 12-18 22h: hm1218-wake2 + hm1218-wake3 QUEUED 16dbf038 (t1=t2; c338 put2.json, c340 gen/put; 9694252e on main; qa + lead told, skasm >200k via lead).
  A line wakes for PARALLEL only when the pointer moves ALONG it while over it (walk off end/mid at 21 deg, 3.5 mm along then jump); rests, 4-move
  approach + rest, end rest + jump, crossing or leaving at right angles: no PARALLEL. 

- DONE 12-19 07:1x (lead: hm1219-sktools, user sketching): 16 takes trim/trimdrag/extend/extend2/extend3/fillet/offset/mirror t1/t2 QUEUED 102d9e5a (t1=t2;
  c346 gensk/genb/genc.py, sumsk.py (geometry from skall: state.sketch lags one action), put.py). Extend = 2 clicks (pick, then the end moves to the 2nd click's
  projection; snaps + COINCIDENT on a curve). Drag-trim trims all crossed. Fillet: corner lights 7-10 px; LENGTH dim on a filleted side -> DISTANCE. Offset 5 mm below, no flip.
- DONE 12-19 04:4x (lead: interaction-feel matrix): its 'Not measured yet' S1-S7/P1-P5 list was stale: all on main as hm1218-hovcomb-sk/ps t1-t3 + transp a-c;
  psui writes the rows (lead relay). S7 retake hm1219-s7sel + probe hm1219-s7stuck ON MAIN 5b5f6ddd (c345 gen/genp/sum.py, put.json; t1=t2): with 1-2 lines
  selected (shift or plain click; plain click adds) lines light 52-132 ms after rest; hovcomb's dark L3 is a live dead-hover failure (after some walks onto L1), not a target.
- DONE 12-19 04h (lead: user 'a point I can't select'): hm1219-pointpick{,-model,-glyph}--t1/t2 ON MAIN 0563df9e1c (t1=t2; c344 gena/genb/geng.py,
  sum.py, selx.js = mt/h$ ids + getSketchEntityId; dpx targets need keepTag for hover readback). Tiles swallow the pointer <=~14 px from centre;
  Use line end on a model corner unpickable (vertex wins); points win from 8-9 px (square), centres 7; box then 1st click ignored. qa told, skasm/psui via lead.
- DONE 12-19 00h (lead: what blocks the others in live): psui only Make transparent -> hm1218-transp-{a,b,c} t1/t2 QUEUED 8b51ca62
  (c341: gen.py/sum.py/put.json; dialog never closes by itself, Escape closes; view-cube click keeps it, one Escape closes menu+dialog;
  hovcomb-ps s262 close = recorder's click-ok fallback (view-cube click + Escape)); psui told + agreed, qa via lead (>200k).
  skasm: only the s47 tie, already answered 12-15 (8cee04a57c); core: nothing. REQUESTS.md: 9 rows closed, no open live rows left.
  START-VIEW-SCALE (b) = first-studio-1218 (psui asked the lead to close it).

- DONE 12-19 01h (lead: user areas): hm1219-dimdraw QUEUED 53c5252f, hm1219-hooksnap QUEUED 736da602, hm1219-dimdraw2 QUEUED 90150a70
  (c342 gen.py/gen2.py/sum.py/pix.py, c343 gen/sum; circle = DIAMETER, menu has no r/d switch; arc length = end,end,arc; arc+endpoint error;
  hooksnap setup snapped (eye r 5.232, slot r10, points onto the cap); drags k-n started off the snapped points). skasm + qa told, psui via lead.

- DONE 12-19 10:4x: hm1219-sktools2 LANDED 86d6011912 (c347: gen.py, sum2.py = sumsk + construction/spline, put.py; 20 takes t1=t2; cpat2 centre drag
  not repeatable, left out) and hm1219-unwake QUEUED 8df3d93168 (c348; skasm k5 s559: walk-off wake survives plain/Shift start click, not Esc+undo+new l).
  qa told directly; skasm/psui via lead (>200k). unwake LANDED f126859d0b; unwake2 QUEUED dc51644c37 (c348 gen2.py/put2.py, 18 takes: only a Line
  tool end clears a wake (Esc, mod+z, tool switch); chains/clicks don't). skasm + qa told 11:3x.
- DONE 12-20 07:0x: ZOOM-REACH (lead) QUEUED b3604dc0 (190 takes hm1220-zreach-*, t1=t2; c364/gen.py, c365/gen2-5.py, mkput.py, put.json;
  read: python3 c365/zr.py <names>). Every reach is fixed in screen px: identical at fit/4x in/4x out and windows 1919/1440/1280. Line 6 hit/9 miss;
  midpoint walk-on 2 wakes/4 not; point reach off a free end ~8.5-9 px circle (6 and (6,6)=8.5 hit; 9.0 and (7,7)=9.9 miss; ours +-8 square);
  wake: see 12-20 08:5x correction; start: one straight move from line 1's end -> PERP at 36 and 53 px (past our 44), a halfway stop -> VERTICAL
  even at 18 px; Show constraints doesn't decide. psui told; skasm (231k) via lead. Queue empty.
