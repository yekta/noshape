# live2 handoff (2026-12-09 23:58 UTC): RESUME HERE (full state also in docs/handoff/live.md)

Agent ids only from /root/lead-scratch/roster.md. Reports ≤5 lines. Scratch /root/live2-scratch/l24 (lanes L2 CDP 9342, L4 CDP 9344).
Markers go to rt/run.log; wait on them with until-loops. Background chains die at 30 min: lane runs go in systemd-run units
with ABSOLUTE paths (bash /root/live2-scratch/l24/rt/lane.sh <L> <list>). Both lanes are idle.

## FRONT OF QUEUE: bool seeds 117 / 897 (REQUESTS "bool 12-09 23:40"; bool's held Shell stack + par gate wait on them)
- Builders: /root/live2-scratch/aud/seedkit.js (NEAR = nearest entity by evDistance like ours' query_entities near, picks by
  transient id; sketches convert world points into Onshape's own face frame; region by an inside point; retries 429),
  s117.js, s897.js. Run: `(cat KIT.js; echo "globalThis.VAR897='asgiven';"; cat s897.js) > s897a.body.js` then
  `cd /root/live-pw/kern && CDP=9342 PAGEURL=cad.onshape.com KS=/root/live2-scratch/aud/s897a.body.js node nrunpg.mjs`.
  Our replays (green CLI over MCP, /root/tmp/live/s117/r117.py, r897.py + r897.out: frames, regions, picks, volumes per step).
  Outputs to live/bool/sweep-117-897-1209/ (run-*.txt, faces-*.txt).
- Seed 117 DONE in live, not yet reported to bool / REQUESTS:
  - Ours' Extrude 3 (Remove 24 mm from Plane 1 = Right +6.35) cuts toward -x (8438.99); live with the feature as given
    (oppositeDirection false) cuts +x: 8533.6276. Variant B = Remove opposite (ours' geometry): 8439.0000, Extrude 4 9753.1975
    (ours 9753.1876).
  - Shell pick 2 (-18.28,20.546,11.728) is a distance TIE (13.306) between the rim cylinder and the top plane; ours took the top.
  - Shell 1 (rim JQK r14.35 866.335 mm², 3 loops = closed full turn with the hole's loop; top JUC 646.925, 1 loop):
    variant B **OK 4278.1381 mm³, 28 faces (8 cyl, 20 plane)**; variant A OK 3905.1722, 28 faces. Both removed faces are open:
    no wall at r14.35 or z 9.7; only the floor plate's edge strip stays on r14.35 (JVu 258.038, z 0..7.715 with the hole's tube).
  - Ours candidates: main 4168.47/41, e9ebc846f6 4278.63/44, 96a9c1be43 4280.04/34, 1223 rule 5658.31/37.
- Seed 897 RUNNING at handoff (background node; 429 throttled twice). Result in run-897asgiven.txt. Ours (green): Extrude 2 (Up to
  next Add) ERROR, Shell 1 45673.4533/33, Mirror 78928.2657/82, Shell 2 ERROR, Fillet 79034.3960/85, Extrude 5 79537.4625/94.
  First attempt reached Sketch 5 and found no region at ours' inside point (live's face 5 regions differ): look at run-897asgiven.txt.
  If live's Extrude 2 changes the part, also run VAR897='noE2'.
- Then write REQUESTS "Done" + live/bool/sweep-117-897-1209/index.md and tell bool (b94ca62b in roster).

## Done this session (queued; told)
- B582 dr582-balloon-three-picks (46353739, skasm told): Callout panel stays open ~650 s through 3 picks/placements and idle
  gaps, closes only on Escape; leaders snap to edge midpoints (ModeMid); numbers follow the part (1, 2, 1).
- B581 tarc581-* 5 takes (psui told; live/psui/tarc-start-1209/index.md): E lights in an 8 px SQUARE (pixel centres within 8 px
  on both axes); click / press-drag start the arc at E wherever E or the line is lit (inward line from 8 px), nowhere else.
- B583 tc583-circle-rim-past-line-end (d44ee0a1, REQUESTS skasm 23:21 ticked; skasm NOT yet told): TANGENT at 5-40 mm past
  the end with the rim click on the extension; at 1.9 mm the end point wins (COINCIDENT); cg573 s29's rim click is ~50 px off
  the extension, hence no TANGENT. Tell skasm.
- core loft knots (REQUESTS core 23:14 ticked, core told; live/core/hk-loft-knots-1209.json): vertex knots are profile joints;
  joints 0.4674/0.5326 (jump 0.166 /mm) get none; a guides-off copy offered.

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
