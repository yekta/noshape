# live2 handoff (2026-12-09 23:25 UTC): RESUME HERE (full state also in docs/handoff/live.md)

Agent ids only from /root/lead-scratch/roster.md. Reports ≤5 lines. Scratch /root/live2-scratch/l24 (lanes L2 CDP 9342, L4 CDP 9344).
Markers go to rt/run.log; wait on them with until-loops. Background chains die at 30 min: lane runs go in systemd-run units
with ABSOLUTE paths (bash /root/live2-scratch/l24/rt/lane.sh <L> <list>).

## In flight at handoff (2026-12-09 23:2x; markers in l24/rt/run.log)
- live2-b582-l2c (lanelong.sh, 60 min cap): dr582-balloon-three-picks (skasm 12-09 22:27, dr463 s23) → "B582 L2C DONE". Its first run timed
  out at the 25 min lane cap (drawing state reads ~35 s each); now 33 steps, b582/js/w-*.js poll DRW.dialog every 500 ms. Read the
  w-* js results (panel open/closed timeline after each pick/placement), then notes + land + tell skasm.
- live2-b581-l2s (after B582): tarc581-tool-press-b (diagonals) → "B581 L2S DONE".
- Then run ~/tmp/live/scon.js (sketch batch) and land B581.

## B581 Tangent arc start (psui 12-09 22:15), kit l24/b581 (gen.py, walk.tpl.js, tab.py <take>; crops live/psui/tarc-start-1209/)
- KEY "t" IS THE TANGENT CONSTRAINT, not Tangent arc (sketch-key-t-after-line made no arc). Takes use the arc flyout ▸ Tangent arc;
  js re-picks it after each press (Escape twice). E is read from the sketch model: the line ends at (40.2033, 0), 4.076 px/mm.
- Done (lane 4): tarc581-tool-walk, tarc581-select-walk, tarc581-tool-press-a (+x/-x/+y/-y, k 0..12), tarc581-tool-drag.
  Tool on: E (JFE) lights to 8 px on +x, +y, +x+y and 7 px in the other directions, the same approaching and leaving; inward (-x) the line
  (JFB) from 8 px. A click (or press-drag) starts an arc whenever E or the line is lit: +x and +y 0..8, -y 0..7, -x 0..12 (the same arc
  from E, 498 px); beyond that nothing. Select: E lights to the same 8/7 px; past the end on +x the Front plane's edge (JCC) lights.
  No arcs left in the sketches. Notes still to write (press-b results for the diagonals).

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
