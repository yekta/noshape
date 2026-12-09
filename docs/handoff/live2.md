# live2 handoff (2026-12-09 19:43 UTC): RESUME HERE (full state also in docs/handoff/live.md)

Agent ids only from /root/lead-scratch/roster.md. Reports ≤5 lines. Scratch /root/live2-scratch/l24 (lanes L2 CDP 9342, L4 CDP 9344).

## Lead order 12-09 ~18:5x (in order)
1. Show-constraints glyphs, every type, for skasm (batch 572, kit l24/b572). DONE (takes, data in hand):
   - Scans (REST-built sketch via js/mk.tpl.js, Accept v2 header required; dblclick Sketch 1; Show constraints ticked in take):
     cg572-{lines,curves,points,stack}-z1, {lines,curves,stack}-z2 (3 wheel notches out). All analysed:
     /root/onshape-research/live/skasm/constraint-glyphs-1209/cg572-*.txt (python3 l24/b572/ana.py <take>), raw scan/act json there.
   - Actions: cg572-act-{lines-z1,lines-z2,curves-z1,stack-z1} (act.json copied there).
   - RUNNING at handoff: B572Z = cg572-curves-z3 (L2), cg572-stack-z3 + cg572-lines-z3 (L4), 10 notches out, for collisions
     (z1/z2 scenes had no overlapping glyphs). Markers "B572Z L2 DONE" / "B572Z L4 DONE" in rt/run.log. Then ana.py them.
   - LEFT: write live/skasm/constraint-glyphs-1209/index.md, tick REQUESTS (no skasm row: lead's order; add one answered), tell
     skasm; notes.json + apply + conv49 + l24/scmeta.py (config_files show_constraints false) + doc
     docs/parity/constraint-glyphs-depth-live-1209.json + land (take set: the 7 z1/z2 scans + 4 act + z3).
   - Findings so far: a constraint's glyph is drawn once, on its FIRST entity's indicator (localFirst; point constraints on
     the first point's tile; endpoint coincidences on the shared point). Anchors: line midpoint, circle leftmost point, arc
     midpoint, point itself. Offsets (px, y down): point tile up-left 17.5 (1 icon), 22.5 (2), 27 (3); horizontal line 20 below,
     vertical 20 right, slanted line along its lower-right normal at 10+10(|nx|+|ny|) px (= 20*leaderOffset); circle 20 left;
     arc 20 outward at its midpoint. Row: creation order of the sketch's constraints (not the indicator list order), 22 px
     pitch, centred. Same px at both zooms. Hit area icon+5 px square (30x30). Hover lights the constraint's entities;
     hovering an entity flags its glyphs. Click: glyph selected (iconData.selected 2, orange ~(242,177,4)), model selection
     empty; Shift+click another glyph REPLACES (one selected); Escape does not clear it; Delete removes that constraint only
     (entities kept); right-click goes through to the plane under it (plain sketch menu "Confirm Sketch 1, Hide Top plane,
     ...", no constraint menu). Midpoint glyph solveStatus 2 (REST sketch feature state WARNING in all scenes).
2. bool's Boolean seeds waiting on a live capture: asked bool 18:5x for the list (doc, feature, rollback, what to compare); no
   reply yet. bool's REQUESTS seeds 30 and 79 are the ones the lead names: capture face types/areas/counts via bodydetails
   (~/tmp/live/th37.js pattern: /api/partstudios/d/../w/../e/../bodydetails?includeSurfaces=true&rollbackBarIndex=N, via
   nrunpg.mjs KS=<body> CDP=9342 when lane 2 is idle).
3. Helix: curvedef still 429 at 18:40 (hx496-revs-5, chain l24/b565/chainhx2.sh on L4). Retry.

## Show constraints (ruling 76ad9cf2ae)
Account setting OFF since 18:04 (~/tmp/live/scon.js reads/resets over REST). Takes tick the box inside; check scon.js after a
batch that accepts a sketch. Each take records it (show_constraints_account + config_files via l24/scmeta.py).

## Landed / queued
B571 fillet glyphs queued c06350ab (answer live/skasm/fillet-glyphs-1209, skasm told). B555-B570 on main.
