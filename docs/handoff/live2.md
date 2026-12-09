# live2 handoff (2026-12-09 22:13 UTC): RESUME HERE (full state also in docs/handoff/live.md)

Agent ids only from /root/lead-scratch/roster.md. Reports ≤5 lines. Scratch /root/live2-scratch/l24 (lanes L2 CDP 9342, L4 CDP 9344).
Markers go to rt/run.log; wait on them with until-loops. Background chains die at 30 min: lane runs go in systemd-run units
with ABSOLUTE paths (bash /root/live2-scratch/l24/rt/lane.sh <L> <list>).

## In flight at handoff (systemd units, markers in rt/run.log)
- live2-b579-l4y: hd579-extrude-{field,field-measure,nofield,nofield-measure} (start two-blocks, doc_tab Part Studio 1 first) → "B579 L4Y DONE".
- live2-b579-l2m: hd579-fillet-{field,nofield}-measure redone → "B579 L2M DONE"; then live2-b578-l2c: import-two-steps-toast-queue
  with a 60 s notice poll → "B578 L2C DONE".
- Done and good (not landed yet): asm-replicate-match-order (B578 retake), hd579-fillet-field, hd579-fillet-nofield.

## To finish B578 + B579 (then land, tell qa + psui)
1. python3 l24/b579/ana.py <take> per hd579 take (crops in live/psui/hover-dialog-1209/<take>/: <cell>-rest/-hov.png, lit ids, width at the
   centre, focus). Measure takes: mpdump js steps say if the panel is open.
2. Notes: write b578/notes.json + b579/notes.json, python3 l24/b212/apply.py <notes> (never rerun gen.py after that), then from worktree
   776dfea9: conv49.py <takes>, scmeta.py <takes>, commit, NOSHAPE_LAND_QUEUE_HOST=vibe2 land.sh. Write live/psui/hover-dialog-1209/index.md.
3. Tell qa (ce028be9 via roster): asm-replicate-match-order retaken (Match faces in parts; live has no "Match edges on face"); the DXF row
   pick is covered by the landed dxf485-insert-fix (select-item row dx-fix.dxf, ✓, 5 curves); the toast take result; dr454-hole-table
   retake landed in 7e20007068. Then psui: the hover-in-dialog findings.

## Results so far
- Replicate (pin-block-holes, Match faces in parts, Parts to find match in = Part 1): Replicate 1 OK; Part 2 <2> at hole y 20,
  <3> at y 40 (numbered outward); Mate features: Revolute 1 only.
- Import of two STEP files (15 s poll from OK): no notice at all; only the 9+ badge animates, the imported tab opens ~9 s in.
  The 60 s retake decides whether a notice comes later.
- Hover in a dialog (Fillet on block, radius 0.5): field focused, Radius focused and (old run) Measure give IDENTICAL crops.
  Opening Fillet keeps only the preselected face in the field: the preselected edge and vertex drop out of the selection, and hover on
  them looks like an unselected hover (#ffc685 band, ~4-5 px at the centre). Hovering anything picked (in the field) changes nothing.
  A vertex hovered in Fillet lights an edge (id of an edge, not the vertex). Opening a feature dialog CLOSES the Measure panel
  (open with 3 chips before, closed after); the redone measure takes press [ again inside the dialog.
- Extrude: a second non-parallel face makes the dialog red (all lines #bd3039), so the Extrude takes moved to two-blocks (both tops).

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
