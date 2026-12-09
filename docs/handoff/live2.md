# live2 handoff (2026-12-09 21:58 UTC): RESUME HERE (full state also in docs/handoff/live.md)

Agent ids only from /root/lead-scratch/roster.md. Reports ≤5 lines. Scratch /root/live2-scratch/l24 (lanes L2 CDP 9342, L4 CDP 9344).
Markers go to rt/run.log; wait on them with until-loops. Background chains die at 30 min: give lane runs a long timeout.

## Queue (lead 12-09 21:4x)
1. Open REQUESTS rows in this order: UI feel, then sketch, then Boolean/Shell; skip sheet metal (parked). Open as of 21:55:
   - sketch: skasm 12-08 13:50 retake sf468-fillet-then-dims (twice as is, once with a 1.5 s hover at (15,-8) before the click;
     where the R5 label sits). qa 12-08 14:4x sketch-insert-dxf-select-row (Insert DXF in a Part Studio sketch, pick the row).
     qa 12-08 10:3x retake dr454-hole-table (reader failed at s6).
   - Boolean: bool 12-08 17:30 seed 18 Up to next on the circle's region (volume, faces, then Fillet 1/8 in).
   - qa 12-08 08:2x: takes for fixed TICKETS rows without a take (long list in the row).
2. Hover look in combined states inside a feature dialog: Fillet and Extrude open, query field focused vs not; hover on an
   unselected / selected / preselected face, edge, vertex: colour, line width, which entity lights. Then the same with the
   Measure panel open. First drop the cells docs/parity/interaction-feel.md already has from live. Plan: start block, runner
   steps (click tool, maybe click field, hover target 800 ms, shot) + a live-only reader of the hover colour/width
   (see earlier hs540/hs-series readers in l24/b540) → one take per dialog × field state, cells as hover steps inside it.
- psui 20:16 answered (B574 + B577 dc577-dbl-vertex-and-multi queued; psui told 21:5x). The lead tells skasm about B573/B576.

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
